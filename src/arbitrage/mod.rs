use crate::config::Config;
use crate::services::QuoteService;
use crate::types::ArbitrageOpportunity;
use crate::utils::{generate_random_wsol_amount, wsol_to_lamports};
use crate::utils::profit_calculator::{calculate_arbitrage_profit, is_profitable, print_arbitrage_opportunity, print_arbitrage_opportunity_with_merged_quote, print_arbitrage_opportunity_with_swap_instructions, print_arbitrage_opportunity_with_v0_transaction};
use anyhow::Result;
use tracing::{info, warn, error};
use std::time::Instant;

pub struct ArbitrageBot {
    config: Config,
    quote_service: QuoteService,
}

impl ArbitrageBot {
    pub fn new(config: Config) -> Self {
        let quote_service = QuoteService::new(config.clone());
        Self {
            config,
            quote_service,
        }
    }

    pub async fn scan_for_opportunities(&self) -> Result<Vec<ArbitrageOpportunity>> {
        let mut opportunities = Vec::new();
        
        for token in &self.config.token_config.tokens {
            let start_time = Instant::now();
            
            // Generate random WSOL amount
            let wsol_amount = generate_random_wsol_amount();
            let wsol_amount_lamports_str = wsol_to_lamports(wsol_amount);
            let wsol_amount_lamports: u64 = wsol_amount_lamports_str.parse().unwrap();
            
            // Fetch both forward and backward quotes with raw responses
            match self.quote_service.fetch_arbitrage_quotes_raw(
                &token.mint,
                &wsol_amount_lamports_str,
            ).await {
                Ok(((forward_quote, forward_raw), (backward_quote, backward_raw))) => {
                    // Calculate profit
                    match calculate_arbitrage_profit(
                        &token.mint,
                        &token.name,
                        &token.symbol,
                        &forward_quote,
                        &backward_quote,
                        wsol_amount,
                    ) {
                        Ok(opportunity) => {
                            let processing_time = start_time.elapsed().as_millis();
                            
                            if is_profitable(opportunity.profit_amount) {
                                // Calculate Jito tip (10% of profit)
                                let jito_tip_lamports = (opportunity.profit_amount * 0.25 * 1_000_000_000.0) as u64;
                                
                                // Merge quotes for swap instructions
                                let merged_quote = crate::utils::quote_merger::merge_quote_responses(
                                    &forward_raw,
                                    &backward_raw,
                                    wsol_amount_lamports,
                                    jito_tip_lamports,
                                );
                                
                                // Fetch swap instructions
                                match self.quote_service.get_swap_instructions(&merged_quote).await {
                                    Ok(swap_instructions) => {
                                        // Build V0 transaction
                                        match self.quote_service.build_v0_transaction(&swap_instructions).await {
                                            Ok(v0_transaction) => {
                                                // Print detailed information with V0 transaction
                                                print_arbitrage_opportunity_with_v0_transaction(
                                                    &opportunity,
                                                    processing_time,
                                                    &forward_raw,
                                                    &backward_raw,
                                                    wsol_amount_lamports,
                                                    jito_tip_lamports,
                                                    &swap_instructions,
                                                    &v0_transaction,
                                                );
                                            }
                                            Err(e) => {
                                                error!("Error building V0 transaction for {}: {}", token.symbol, e);
                                                // Fall back to printing without V0 transaction
                                                print_arbitrage_opportunity_with_swap_instructions(
                                                    &opportunity,
                                                    processing_time,
                                                    &forward_raw,
                                                    &backward_raw,
                                                    wsol_amount_lamports,
                                                    jito_tip_lamports,
                                                    &swap_instructions,
                                                );
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        error!("Error fetching swap instructions for {}: {}", token.symbol, e);
                                        // Fall back to printing without swap instructions
                                        print_arbitrage_opportunity_with_merged_quote(
                                            &opportunity,
                                            processing_time,
                                            &forward_raw,
                                            &backward_raw,
                                            wsol_amount_lamports,
                                            jito_tip_lamports,
                                        );
                                    }
                                }
                                
                                opportunities.push(opportunity);
                            } else {
                                println!("❌ {}: {:.6} WSOL profit (below threshold)", 
                                    token.symbol, opportunity.profit_amount);
                            }
                        }
                        Err(e) => {
                            error!("Error calculating profit for {}: {}", token.symbol, e);
                        }
                    }
                }
                Err(e) => {
                    error!("Error fetching quotes for {}: {}", token.symbol, e);
                }
            }
        }
        
        Ok(opportunities)
    }

    pub async fn run_continuous_scan(&self, interval_seconds: u64) -> Result<()> {
        info!("Starting infinite arbitrage scanning...");
        
        loop {
            info!("Starting arbitrage scan for {} tokens", self.config.token_config.tokens.len());
            
            match self.scan_for_opportunities().await {
                Ok(opportunities) => {
                    if opportunities.is_empty() {
                        info!("No profitable opportunities found in this scan");
                    } else {
                        info!("Found {} profitable opportunities in this scan", opportunities.len());
                    }
                }
                Err(e) => {
                    error!("Error during arbitrage scan: {}", e);
                }
            }
            
            // Wait before next scan
            tokio::time::sleep(tokio::time::Duration::from_secs(interval_seconds)).await;
        }
    }

    pub async fn run_infinite_scan(&self) -> Result<()> {
        info!("Starting infinite arbitrage scanning...");
        
        loop {
            match self.scan_for_opportunities().await {
                Ok(opportunities) => {
                    if !opportunities.is_empty() {
                        // Opportunities are already printed in check_token_opportunity
                        info!("Found {} profitable opportunities in this scan", opportunities.len());
                    }
                }
                Err(e) => {
                    error!("Error during arbitrage scan: {}", e);
                }
            }

            // No delay - continuous scanning
        }
    }
} 