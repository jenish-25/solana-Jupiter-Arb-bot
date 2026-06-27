use serde::{Deserialize, Serialize, Deserializer};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteResponse {
    pub inputMint: String,
    pub inAmount: String,
    pub outputMint: String,
    pub outAmount: String,
    pub otherAmountThreshold: String,
    pub swapMode: String,
    pub slippageBps: f64,
    pub platformFee: Option<PlatformFee>,
    pub priceImpactPct: String,
    pub routePlan: Vec<RoutePlan>,
    pub contextSlot: f64,
    pub timeTaken: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformFee {
    pub feeBps: f64,
    pub feeAccounts: FeeAccounts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeeAccounts {
    pub associatedTokenAccount: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutePlan {
    pub swapInfo: SwapInfo,
    pub percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapInfo {
    pub ammLabel: Option<String>,
    pub inputMint: String,
    pub outputMint: String,
    pub inAmount: String,
    pub outAmount: String,
    pub feeAmount: String,
    pub feeMint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArbitrageOpportunity {
    pub token_mint: String,
    pub token_name: String,
    pub token_symbol: String,
    pub forward_quote: QuoteResponse,
    pub backward_quote: QuoteResponse,
    pub profit_amount: f64,
    pub profit_percentage: f64,
    pub initial_amount: f64,
}

// Jupiter API response structs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JupiterInstruction {
    pub programId: String,
    pub accounts: Vec<JupiterAccountMeta>,
    pub data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JupiterAccountMeta {
    pub pubkey: String,
    pub isSigner: bool,
    pub isWritable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapInstructionsResponse {
    pub swapInstruction: JupiterInstruction,
    pub addressLookupTableAddresses: Vec<String>,
    pub setupInstructions: Option<Vec<JupiterInstruction>>,
    pub computeBudgetInstructions: Option<Vec<JupiterInstruction>>,
    pub cleanupInstruction: Option<JupiterInstruction>,
    pub tokenLedgerInstruction: Option<JupiterInstruction>,
    pub computeUnitLimit: Option<u32>,
    pub prioritizationFeeLamports: Option<u64>,
}

fn deserialize_price_impact<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    match value {
        serde_json::Value::String(s) => s.parse::<f64>().map_err(serde::de::Error::custom),
        serde_json::Value::Number(n) => n.as_f64().ok_or(serde::de::Error::custom("Invalid number")),
        _ => Err(serde::de::Error::custom("Expected string or number")),
    }
} 