use serde_json::{Value, json};

pub fn merge_quote_responses(
    quote0_resp: &serde_json::Value,
    quote1_resp: &serde_json::Value,
    quote0_params_amount: u64,
    jito_tip: u64,
) -> serde_json::Value {
    // Start with the forward quote's data
    let mut merged_quote_resp = quote0_resp.clone();

    // Overwrite outputMint with backward quote's outputMint
    merged_quote_resp["outputMint"] = quote1_resp["outputMint"].clone();

    // Calculate outAmount and otherAmountThreshold
    let out_amount = quote0_params_amount + jito_tip;
    let out_amount_str = out_amount.to_string();
    merged_quote_resp["outAmount"] = Value::String(out_amount_str.clone());
    merged_quote_resp["otherAmountThreshold"] = Value::String(out_amount_str);

    // Set priceImpactPct to "0"
    merged_quote_resp["priceImpactPct"] = Value::String("0".to_string());

    // Merge routePlan arrays
    let mut route_plan = Vec::new();
    if let Some(route0) = quote0_resp["routePlan"].as_array() {
        route_plan.extend_from_slice(route0);
    }
    if let Some(route1) = quote1_resp["routePlan"].as_array() {
        route_plan.extend_from_slice(route1);
    }
    merged_quote_resp["routePlan"] = Value::Array(route_plan);

    // Return as { "quoteResponse": ... }
    json!({ "quoteResponse": merged_quote_resp })
}

pub fn print_merged_quote(merged_quote: &serde_json::Value) {
    println!("📋 MERGED QUOTE RESPONSE:");
    println!("══════════════════════════════════════════════════════════════════════");
    println!("{}", serde_json::to_string_pretty(merged_quote).unwrap());
    println!("══════════════════════════════════════════════════════════════════════");
} 