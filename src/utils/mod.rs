use rand::Rng;

pub mod profit_calculator;
pub mod random_amount;
pub mod quote_merger;

pub fn generate_random_wsol_amount() -> f64 {
    let mut rng = rand::thread_rng();
    rng.gen_range(0.31..=0.51)
}

pub fn wsol_to_lamports(wsol_amount: f64) -> String {
    // 1 WSOL = 1_000_000_000 lamports
    let lamports = (wsol_amount * 1_000_000_000.0) as u64;
    lamports.to_string()
}

pub fn calculate_profit_percentage(initial_amount: f64, final_amount: f64) -> f64 {
    if initial_amount == 0.0 {
        return 0.0;
    }
    ((final_amount - initial_amount) / initial_amount) * 100.0
}

pub fn parse_amount_string(amount_str: &str) -> anyhow::Result<f64> {
    amount_str.parse::<f64>().map_err(|e| {
        anyhow::anyhow!("Failed to parse amount string '{}': {}", amount_str, e)
    })
}

pub fn lamports_to_wsol(lamports: &str) -> anyhow::Result<f64> {
    let lamports_num = lamports.parse::<f64>()?;
    Ok(lamports_num / 1_000_000_000.0)
} 