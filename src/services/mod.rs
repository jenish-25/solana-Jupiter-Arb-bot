use crate::config::Config;
use crate::types::{QuoteResponse, SwapInstructionsResponse, JupiterInstruction};
use anyhow::Result;
use reqwest::Client;
use serde_json::json;
use tracing::error;
use std::str::FromStr;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_client::rpc_request::RpcRequest;
use solana_sdk::{
    transaction::VersionedTransaction,
    instruction::Instruction,
    pubkey::Pubkey,
    instruction::AccountMeta,
    message::v0::Message,
    signature::{Keypair, Signer},
    address_lookup_table_account::AddressLookupTableAccount,
    system_instruction,
};
use solana_address_lookup_table_program::state::AddressLookupTable;
use base64::{Engine as _, engine::general_purpose};
use std::sync::Arc;
use futures::future::join_all;

pub struct QuoteService {
    client: Client,
    config: Config,
    rpc_client: Arc<RpcClient>,
    bundle_rpc_client: Arc<RpcClient>, // Separate RPC client for JITO bundle operations
    keypair: Keypair,
}

impl QuoteService {
    pub fn new(config: Config) -> Self {
        let rpc_client = Arc::new(RpcClient::new(config.rpc_url.clone()));
        
        // Create separate RPC client for JITO bundle operations
        let bundle_rpc_url = "https://virulent-neat-uranium.solana-mainnet.quiknode.pro/34c341f57c26494a7a3422a6a42291e9e6589be5/";
        let bundle_rpc_client = Arc::new(RpcClient::new(bundle_rpc_url.to_string()));
        
        // Parse the private key from base58 string
        let keypair = if config.private_key.starts_with('[') {
            // Array format [1,2,3,...]
            let bytes: Vec<u8> = serde_json::from_str(&config.private_key)
                .expect("Invalid private key array format");
            Keypair::from_bytes(&bytes)
                .expect("Invalid private key bytes")
        } else {
            // Base58 format
            bs58::decode(&config.private_key)
                .into_vec()
                .map(|bytes| Keypair::from_bytes(&bytes))
                .expect("Invalid private key base58 format")
                .expect("Invalid private key bytes")
        };
        
        Self {
            client: Client::new(),
            config,
            rpc_client,
            bundle_rpc_client,
            keypair,
        }
    }

    pub async fn fetch_quote(
        &self,
        input_mint: &str,
        output_mint: &str,
        amount: &str,
    ) -> Result<QuoteResponse> {
        let quote_url = format!("{}/quote", self.config.base_url);
        
        let params = [
            ("inputMint", input_mint),
            ("outputMint", output_mint),
            ("amount", amount),
            ("slippageBps", "0"),
            ("onlyDirectRoutes", "true"),
            ("maxAccounts", "20"),
        ];

        let response = self
            .client
            .get(&quote_url)
            .query(&params)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            error!("Quote API error: {}", error_text);
            return Err(anyhow::anyhow!("Quote API returned error: {}", error_text));
        }

        // Get the raw response text for debugging
        let response_text = response.text().await?;
        
        // Try to parse the JSON
        match serde_json::from_str::<QuoteResponse>(&response_text) {
            Ok(quote_response) => {
                Ok(quote_response)
            }
            Err(e) => {
                error!("Failed to parse quote response: {}", e);
                // Log just the first 1000 characters to avoid overwhelming logs
                let preview = if response_text.len() > 1000 {
                    format!("{}...", &response_text[..1000])
                } else {
                    response_text.clone()
                };
                error!("Response preview: {}", preview);
                Err(anyhow::anyhow!("Failed to parse quote response: {}", e))
            }
        }
    }

    pub async fn fetch_quote_raw(
        &self,
        input_mint: &str,
        output_mint: &str,
        amount: &str,
    ) -> Result<(QuoteResponse, serde_json::Value)> {
        let quote_url = format!("{}/quote", self.config.base_url);
        
        let params = [
            ("inputMint", input_mint),
            ("outputMint", output_mint),
            ("amount", amount),
            ("slippageBps", "0"),
            ("onlyDirectRoutes", "true"),
            ("maxAccounts", "20"),
        ];

        let response = self
            .client
            .get(&quote_url)
            .query(&params)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            error!("Quote API error: {}", error_text);
            return Err(anyhow::anyhow!("Quote API returned error: {}", error_text));
        }

        // Get the raw response text
        let response_text = response.text().await?;
        
        // Parse both the raw JSON and the structured response
        let raw_json: serde_json::Value = serde_json::from_str(&response_text)?;
        let quote_response: QuoteResponse = serde_json::from_str(&response_text)?;

        Ok((quote_response, raw_json))
    }

    pub async fn fetch_arbitrage_quotes(
        &self,
        token_mint: &str,
        initial_wsol_amount_lamports: &str,
    ) -> Result<(QuoteResponse, QuoteResponse)> {
        // Forward quote: WSOL -> Token
        let forward_quote = self
            .fetch_quote(
                self.config.get_wsol_mint(),
                token_mint,
                initial_wsol_amount_lamports,
            )
            .await?;

        // Backward quote: Token -> WSOL (using the output amount from forward quote)
        let backward_quote = self
            .fetch_quote(
                token_mint,
                self.config.get_wsol_mint(),
                &forward_quote.outAmount,
            )
            .await?;

        Ok((forward_quote, backward_quote))
    }

    pub async fn fetch_arbitrage_quotes_raw(
        &self,
        token_mint: &str,
        initial_wsol_amount_lamports: &str,
    ) -> Result<((QuoteResponse, serde_json::Value), (QuoteResponse, serde_json::Value))> {
        // Forward quote: WSOL -> Token
        let (forward_quote, forward_raw) = self
            .fetch_quote_raw(
                self.config.get_wsol_mint(),
                token_mint,
                initial_wsol_amount_lamports,
            )
            .await?;

        // Backward quote: Token -> WSOL (using the output amount from forward quote)
        let (backward_quote, backward_raw) = self
            .fetch_quote_raw(
                token_mint,
                self.config.get_wsol_mint(),
                &forward_quote.outAmount,
            )
            .await?;

        Ok(((forward_quote, forward_raw), (backward_quote, backward_raw)))
    }

    pub async fn get_swap_instructions(
        &self,
        merged_quote: &serde_json::Value,
    ) -> Result<SwapInstructionsResponse> {
        let swap_instructions_url = format!("{}/swap-instructions", self.config.base_url);
        
        // Build the JSON request body
        let request_body = json!({
            "userPublicKey": self.config.wallet_pubkey,
            "wrapAndUnwrapSol": false,
            "useSharedAccounts": false,
            "computeUnitPriceMicroLamports": 1,
            "dynamicComputeUnitLimit": true,
            "skipUserAccountsRpcCalls": true,
            "quoteResponse": merged_quote["quoteResponse"]
        });

        let response = self
            .client
            .post(&swap_instructions_url)
            .json(&request_body)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            error!("Swap Instructions API error: {}", error_text);
            return Err(anyhow::anyhow!("Swap Instructions API returned error: {}", error_text));
        }

        let response_body: SwapInstructionsResponse = response.json().await?;
        Ok(response_body)
    }

    pub async fn build_v0_transaction_with_tip(
        &self,
        swap_instructions: &SwapInstructionsResponse,
        tip_amount_lamports: u64,
        region: &str,
    ) -> Result<VersionedTransaction> {
        // 1. Fetch tip account
        let tip_accounts = self.get_tip_accounts(region).await?;
        if tip_accounts.is_empty() {
            return Err(anyhow::anyhow!("No tip accounts found for region: {}", region));
        }
        let tip_account_pubkey = Pubkey::from_str(&tip_accounts[0])?;

        // 2. Create tip instruction
        let tip_instruction = system_instruction::transfer(
            &self.keypair.pubkey(),
            &tip_account_pubkey,
            tip_amount_lamports,
        );

        // 3. Convert Jupiter instructions to Solana instructions
        let mut instructions = Vec::new();
        instructions.push(tip_instruction);
        if let Some(setup_instructions) = &swap_instructions.setupInstructions {
            for setup_instruction in setup_instructions {
                instructions.push(self.convert_jupiter_instruction(setup_instruction));
            }
        }
        if let Some(compute_budget_instructions) = &swap_instructions.computeBudgetInstructions {
            for compute_instruction in compute_budget_instructions {
                instructions.push(self.convert_jupiter_instruction(compute_instruction));
            }
        }
        instructions.push(self.convert_jupiter_instruction(&swap_instructions.swapInstruction));
        if let Some(cleanup_instruction) = &swap_instructions.cleanupInstruction {
            instructions.push(self.convert_jupiter_instruction(cleanup_instruction));
        }
        if let Some(token_ledger_instruction) = &swap_instructions.tokenLedgerInstruction {
            instructions.push(self.convert_jupiter_instruction(token_ledger_instruction));
        }

        // 4. Fetch address lookup table accounts
        let lut_accounts = self.fetch_lut_accounts(&swap_instructions.addressLookupTableAddresses).await?;

        // 5. Build V0 message
        let message = Message::try_compile(
            &self.keypair.pubkey(),
            &instructions,
            &lut_accounts,
            self.rpc_client.get_latest_blockhash().await?,
        )?;

        // 6. Create and sign transaction
        let transaction = VersionedTransaction::try_new(
            solana_sdk::message::VersionedMessage::V0(message),
            &[&self.keypair]
        )?;

        Ok(transaction)
    }

    fn convert_jupiter_instruction(&self, jupiter_instruction: &JupiterInstruction) -> Instruction {
        let accounts: Vec<AccountMeta> = jupiter_instruction
            .accounts
            .iter()
            .map(|account| AccountMeta {
                pubkey: Pubkey::from_str(&account.pubkey).unwrap(),
                is_signer: account.isSigner,
                is_writable: account.isWritable,
            })
            .collect();

        let program_id = Pubkey::from_str(&jupiter_instruction.programId).unwrap();
        let data = general_purpose::STANDARD.decode(&jupiter_instruction.data).unwrap();

        Instruction {
            program_id,
            accounts,
            data,
        }
    }

    async fn fetch_lut_accounts(
        &self,
        addresses: &[String],
    ) -> Result<Vec<AddressLookupTableAccount>> {
        let futs = addresses.iter().map(|address| {
            let rpc = Arc::clone(&self.rpc_client);
            let address = address.clone();
            async move {
                let pubkey = Pubkey::from_str(&address).ok()?;
                let account = rpc.get_account(&pubkey).await.ok()?;
                let state = AddressLookupTable::deserialize(&account.data).ok()?;
                Some(AddressLookupTableAccount {
                    key: pubkey,
                    addresses: state.addresses.into_owned(),
                })
            }
        });

        // Run all in parallel and collect only successful ones
        let results = join_all(futs).await;
        let luts: Vec<_> = results.into_iter().flatten().collect();

        Ok(luts)
    }

    pub async fn send_transaction(&self, transaction: &VersionedTransaction) -> Result<String> {
        // Send transaction
        let signature = self.rpc_client.send_transaction(transaction).await?;
        
        Ok(signature.to_string())
    }

    pub async fn get_tip_accounts(&self, region: &str) -> Result<Vec<String>> {
        let response = self.bundle_rpc_client.send::<serde_json::Value>(
            RpcRequest::Custom {
                method: "getTipAccounts",
            },
            serde_json::json!([region]),
        ).await?;

        match response {
            serde_json::Value::Array(accounts) => {
                let tip_accounts: Vec<String> = accounts
                    .into_iter()
                    .filter_map(|account| account.as_str().map(|s| s.to_string()))
                    .collect();
                Ok(tip_accounts)
            }
            _ => Err(anyhow::anyhow!("Invalid response format for getTipAccounts")),
        }
    }

    pub async fn send_single_transaction_bundle(
        &self,
        transaction: &VersionedTransaction,
        region: &str,
    ) -> Result<String> {
        // Serialize and encode to base64
        let serialized = bincode::serialize(transaction)
            .map_err(|e| anyhow::anyhow!("Failed to serialize transaction: {}", e))?;
        let base64_tx = base64::encode(serialized);
        let bundle = vec![base64_tx];
        let params = serde_json::json!([bundle, region]);
        let response = self.bundle_rpc_client.send::<serde_json::Value>(
            RpcRequest::Custom { method: "sendBundle" },
            params,
        ).await?;
        match response {
            serde_json::Value::String(bundle_id) => Ok(bundle_id),
            _ => Err(anyhow::anyhow!("Invalid response format for sendBundle")),
        }
    }
} 