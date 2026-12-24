//! Browser-facing wasm-bindgen wrapper for /tools/break-even/.
use gizza_ai_break_even_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(fixed_costs: &str, price: &str, variable_cost: &str, target_profit: &str, expected_units: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if [fixed_costs, price, variable_cost].iter().any(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&Input { fixed_costs, price, variable_cost, target_profit, expected_units }).map(|r| r.report().to_string()).map_err(|e| JsValue::from_str(&e))
}
