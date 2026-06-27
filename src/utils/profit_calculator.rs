use crate::types::{QuoteResponse, ArbitrageOpportunity, SwapInstructionsResponse};
use crate::utils::{lamports_to_wsol, calculate_profit_percentage};
use crate::utils::quote_merger::{merge_quote_responses, print_merged_quote};

const MIN_PROFIT_THRESHOLD_WSOL: f64 = 0.00001; // 0.00001 WSOL minimum profit

pub fn calculate_arbitrage_profit(
    token_mint: &str,
    token_name: &str,
    token_symbol: &str,
    forward_quote: &QuoteResponse,
    backward_quote: &QuoteResponse,
    initial_wsol_amount: f64,
) -> anyhow::Result<ArbitrageOpportunity> {
    // Convert lamports to WSOL for calculations
    let _forward_output_wsol = lamports_to_wsol(&forward_quote.outAmount)?;
    let backward_output_wsol = lamports_to_wsol(&backward_quote.outAmount)?;
    
    // Calculate profit
    let profit_amount = backward_output_wsol - initial_wsol_amount;
    let profit_percentage = calculate_profit_percentage(initial_wsol_amount, backward_output_wsol);
    
    Ok(ArbitrageOpportunity {
        token_mint: token_mint.to_string(),
        token_name: token_name.to_string(),
        token_symbol: token_symbol.to_string(),
        forward_quote: forward_quote.clone(),
        backward_quote: backward_quote.clone(),
        profit_amount,
        profit_percentage,
        initial_amount: initial_wsol_amount,
    })
}

pub fn is_profitable(profit_amount: f64) -> bool {
    profit_amount >= MIN_PROFIT_THRESHOLD_WSOL
}

pub fn print_arbitrage_opportunity(opportunity: &ArbitrageOpportunity, processing_time_ms: u128) {
    println!("🎯 PROFITABLE OPPORTUNITY FOUND!");
    println!("══════════════════════════════════════════════════════════════════════");
    println!("Token: {} ({})", opportunity.token_symbol, opportunity.token_mint);
    println!("Initial amount: {:.9} SOL", opportunity.initial_amount);
    println!("Final amount: {:.9} SOL", opportunity.backward_quote.outAmount.parse::<f64>().unwrap() / 1e9);
    println!("Profit: {:.9} SOL", opportunity.profit_amount);
    println!("Jito Tip (10%): {:.9} SOL", opportunity.profit_amount * 0.1);
    println!("total processing : {} ms", processing_time_ms);
    println!("══════════════════════════════════════════════════════════════════════");
}

pub fn print_arbitrage_opportunity_with_merged_quote(
    opportunity: &ArbitrageOpportunity, 
    processing_time_ms: u128,
    forward_quote_raw: &serde_json::Value,
    backward_quote_raw: &serde_json::Value,
    quote0_params_amount: u64,
    jito_tip: u64,
) {
    // Print the basic opportunity info
    print_arbitrage_opportunity(opportunity, processing_time_ms);
    
    // Merge and print the merged quote response
    let merged_quote = merge_quote_responses(
        forward_quote_raw,
        backward_quote_raw,
        quote0_params_amount,
        jito_tip,
    );
    print_merged_quote(&merged_quote);
}

pub fn print_arbitrage_opportunity_with_swap_instructions(
    opportunity: &ArbitrageOpportunity, 
    processing_time_ms: u128,
    forward_quote_raw: &serde_json::Value,
    backward_quote_raw: &serde_json::Value,
    quote0_params_amount: u64,
    jito_tip: u64,
    swap_instructions: &SwapInstructionsResponse,
) {
    // Print the basic opportunity info
    print_arbitrage_opportunity(opportunity, processing_time_ms);
    
    // Merge and print the merged quote response
    let merged_quote = merge_quote_responses(
        forward_quote_raw,
        backward_quote_raw,
        quote0_params_amount,
        jito_tip,
    );
    print_merged_quote(&merged_quote);
    
    // Print swap instructions
    println!("🔧 SWAP INSTRUCTIONS:");
    println!("══════════════════════════════════════════════════════════════════════");
    println!("{}", serde_json::to_string_pretty(swap_instructions).unwrap());
    println!("══════════════════════════════════════════════════════════════════════");
}



pub fn get_min_profit_threshold() -> f64 {
    MIN_PROFIT_THRESHOLD_WSOL
} 