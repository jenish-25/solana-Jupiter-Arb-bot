mod config;
mod types;
mod utils;
mod services;

use anyhow::Result;
use tracing::{info, error};
use tracing_subscriber;
use crate::config::Config;
use crate::services::QuoteService;
use crate::utils::profit_calculator::{
    calculate_arbitrage_profit, is_profitable,
};
use crate::utils::quote_merger::merge_quote_responses;
use crate::utils::lamports_to_wsol;
use rand::Rng;
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    info!("Starting Solana Arbitrage Bot...");

    // Load configuration
    let config = Config::load()?;
    info!("Configuration loaded successfully");

    // Initialize quote service
    let quote_service = QuoteService::new(config.clone());
    info!("Quote service initialized");

    // Get tokens to scan
    let tokens = config.get_tokens();
    info!("Loaded {} tokens for scanning", tokens.len());

    info!("Starting arbitrage scanning...");
    info!("Minimum profit threshold: 0.00001 SOL");
    info!("Jito tip: 10% of actual profit amount");

    loop {
        for token in tokens {
            let total_start_time = Instant::now();
            let quote_start_time = Instant::now();

            // Generate random WSOL amount between 0.001 and 0.01 SOL
            let random_amount = rand::thread_rng().gen_range(110000000..310000000); // lamports
            let random_amount_str = random_amount.to_string();

            // Step 1: Fetch quotes
            match quote_service
                .fetch_arbitrage_quotes_raw(&token.mint, &random_amount_str)
                .await
            {
                Ok(((forward_quote, forward_raw), (backward_quote, backward_raw))) => {
                    let quote_time = quote_start_time.elapsed().as_millis();
                    
                    // Step 2: Calculate profit
                    let profit_start_time = Instant::now();
                    let initial_wsol_amount = random_amount as f64 / 1_000_000_000.0; // Convert to SOL
                    
                    match calculate_arbitrage_profit(
                        &token.mint,
                        &token.name,
                        &token.symbol,
                        &forward_quote,
                        &backward_quote,
                        initial_wsol_amount,
                    ) {
                        Ok(opportunity) => {
                            let profit_time = profit_start_time.elapsed().as_millis();

                            if is_profitable(opportunity.profit_amount) {
                                info!("Profitable opportunity found for {}", token.symbol);

                                // Calculate Jito tip (10% of actual profit amount)
                                let jito_tip_lamports = (opportunity.profit_amount * 0.1 * 1_000_000_000.0) as u64;

                                // Step 3: Get swap instructions
                                let swap_instructions_start_time = Instant::now();
                                match quote_service
                                    .get_swap_instructions(&merge_quote_responses(
                                        &forward_raw,
                                        &backward_raw,
                                        random_amount,
                                        jito_tip_lamports,
                                    ))
                                    .await
                                {
                                    Ok(swap_instructions) => {
                                        let swap_instructions_time = swap_instructions_start_time.elapsed().as_millis();
                                        
                                        // Step 4: Build transaction with tip instruction
                                        let build_tx_start_time = Instant::now();
                                        match quote_service.build_v0_transaction_with_tip(&swap_instructions, jito_tip_lamports, "ny").await {
                                            Ok(transaction) => {
                                                let build_tx_time = build_tx_start_time.elapsed().as_millis();
                                                // Step 5: Send transaction as a JITO bundle
                                                let send_tx_start_time = Instant::now();
                                                match quote_service.send_single_transaction_bundle(&transaction, "ny").await {
                                                    Ok(bundle_id) => {
                                                        let send_tx_time = send_tx_start_time.elapsed().as_millis();
                                                        let total_time = total_start_time.elapsed().as_millis();
                                                        // Print comprehensive timing breakdown
                                                        println!("🎯 PROFITABLE OPPORTUNITY FOUND!");
                                                        println!("══════════════════════════════════════════════════════════════════════");
                                                        println!("Token: {} ({})", opportunity.token_symbol, opportunity.token_mint);
                                                        println!("Initial amount: {:.9} SOL", opportunity.initial_amount);
                                                        println!("Final amount: {:.9} SOL", lamports_to_wsol(&opportunity.backward_quote.outAmount).unwrap());
                                                        println!("Profit: {:.9} SOL", opportunity.profit_amount);
                                                        println!("Jito Tip (10%): {:.9} SOL", opportunity.profit_amount * 0.1);
                                                        println!();
                                                        println!("⏱️  TIMING BREAKDOWN:");
                                                        println!("├── Quote fetching: {}ms", quote_time);
                                                        println!("├── Profit calculation: {}ms", profit_time);
                                                        println!("├── Swap instructions: {}ms", swap_instructions_time);
                                                        println!("├── Transaction building: {}ms", build_tx_time);
                                                        println!("├── Bundle sending: {}ms", send_tx_time);
                                                        println!("└── TOTAL EXECUTION TIME: {}ms", total_time);
                                                        println!();
                                                        println!("✅ BUNDLE SENT SUCCESSFULLY!");
                                                        println!("Bundle ID: {}", bundle_id);
                                                        println!("Tip Amount: {:.9} SOL", jito_tip_lamports as f64 / 1_000_000_000.0);
                                                        println!("══════════════════════════════════════════════════════════════════════");
                                                    }
                                                    Err(e) => {
                                                        let send_tx_time = send_tx_start_time.elapsed().as_millis();
                                                        let total_time = total_start_time.elapsed().as_millis();
                                                        error!("Failed to send bundle: {}", e);
                                                        println!("❌ FAILED TO SEND BUNDLE: {}", e);
                                                        println!("⏱️  TIMING (before failure):");
                                                        println!("├── Quote fetching: {}ms", quote_time);
                                                        println!("├── Profit calculation: {}ms", profit_time);
                                                        println!("├── Swap instructions: {}ms", swap_instructions_time);
                                                        println!("├── Transaction building: {}ms", build_tx_time);
                                                        println!("├── Bundle sending: {}ms", send_tx_time);
                                                        println!("└── TOTAL TIME: {}ms", total_time);
                                                        println!();
                                                    }
                                                }
                                            }
                                            Err(e) => {
                                                let build_tx_time = build_tx_start_time.elapsed().as_millis();
                                                let total_time = total_start_time.elapsed().as_millis();
                                                error!("Failed to build transaction: {}", e);
                                                println!("❌ FAILED TO BUILD TRANSACTION: {}", e);
                                                println!("⏱️  TIMING (before failure):");
                                                println!("├── Quote fetching: {}ms", quote_time);
                                                println!("├── Profit calculation: {}ms", profit_time);
                                                println!("├── Swap instructions: {}ms", swap_instructions_time);
                                                println!("├── Transaction building: {}ms", build_tx_time);
                                                println!("└── TOTAL TIME: {}ms", total_time);
                                                println!();
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        let swap_instructions_time = swap_instructions_start_time.elapsed().as_millis();
                                        let total_time = total_start_time.elapsed().as_millis();
                                        error!("Failed to get swap instructions for {}: {}", token.symbol, e);
                                        println!("✅ Profitable: {} | Profit: {:.9} SOL", token.symbol, opportunity.profit_amount);
                                        println!("⏱️  TIMING (before failure):");
                                        println!("├── Quote fetching: {}ms", quote_time);
                                        println!("├── Profit calculation: {}ms", profit_time);
                                        println!("├── Swap instructions: {}ms", swap_instructions_time);
                                        println!("└── TOTAL TIME: {}ms", total_time);
                                        println!("Error: {}", e);
                                    }
                                }
                            } else {
                                // let total_time = total_start_time.elapsed().as_millis();
                                println!("❌ Non-profitable: {} | Loss: {:.9} SOL", token.symbol, opportunity.profit_amount);
                                // println!("⏱️  TIMING:");
                                // println!("├── Quote fetching: {}ms", quote_time);
                                // println!("├── Profit calculation: {}ms", profit_time);
                                // println!("└── TOTAL TIME: {}ms", total_time);
                            }
                        }
                        Err(e) => {
                            let total_time = total_start_time.elapsed().as_millis();
                            error!("Failed to calculate profit for {}: {}", token.symbol, e);
                            println!("❌ Error: {} | Time: {}ms | Error: {}", token.symbol, total_time, e);
                        }
                    }
                }
                Err(e) => {
                    let total_time = total_start_time.elapsed().as_millis();
                    error!("Failed to fetch quotes for {}: {}", token.symbol, e);
                    println!("❌ Error: {} | Time: {}ms | Error: {}", token.symbol, total_time, e);
                }
            }

            // Small delay between requests to avoid rate limiting
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        }

        info!("Completed one full scan cycle. Starting next cycle...");
        
        // Delay between cycles
        tokio::time::sleep(tokio::time::Duration::from_secs(0)).await;
    }
}
