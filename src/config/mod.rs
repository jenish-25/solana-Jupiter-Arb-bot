use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub name: String,
    pub symbol: String,
    pub mint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenConfig {
    pub tokens: Vec<Token>,
    pub wsol_mint: String,
    pub wsol_name: String,
    pub wsol_symbol: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub rpc_url: String,
    pub wallet_pubkey: String,
    pub private_key: String,  // Base58 encoded private key
    pub token_config: TokenConfig,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        dotenv::dotenv().ok();
        
        let wallet_pubkey = std::env::var("WALLET_PUBKEY")
            .expect("WALLET_PUBKEY must be set");
        let private_key = std::env::var("PRIVATE_KEY")
            .expect("PRIVATE_KEY must be set");
        let rpc_url = std::env::var("RPC_URL")
            .expect("RPC_URL must be set");
        let base_url = std::env::var("BASE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());

        let token_config = Self::load_token_config()?;

        Ok(Config {
            wallet_pubkey,
            private_key,
            rpc_url,
            base_url,
            token_config,
        })
    }

    fn load_token_config() -> anyhow::Result<TokenConfig> {
        let config_path = Path::new("src/config/tokens.json");
        let config_content = fs::read_to_string(config_path)?;
        let token_config: TokenConfig = serde_json::from_str(&config_content)?;
        Ok(token_config)
    }

    pub fn get_wsol_mint(&self) -> &str {
        &self.token_config.wsol_mint
    }

    pub fn get_token_by_mint(&self, mint: &str) -> Option<&Token> {
        self.token_config.tokens.iter().find(|token| token.mint == mint)
    }

    pub fn get_all_tokens(&self) -> &[Token] {
        &self.token_config.tokens
    }

    pub fn get_tokens(&self) -> &Vec<Token> {
        &self.token_config.tokens
    }
} 