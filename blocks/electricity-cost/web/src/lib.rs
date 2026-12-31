//! Browser-facing wasm-bindgen wrapper for /tools/electricity-cost/.
use gizza_ai_electricity_cost_core::{calculate, missing, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(power: &str, hours_per_day: &str, price: &str, quantity: &str, days_of_use: &str, duty_cycle: &str, more_appliances: &str) -> Result<String, JsValue> {
    // Nothing filled in yet: show nothing.
    if [power, hours_per_day, price, more_appliances].iter().all(|t| t.trim().is_empty()) {
        return Ok(String::new());
    }
    let input = Input { power, hours_per_day, price, quantity, days_of_use, duty_cycle, more_appliances };
    // Half filled in is not an error yet.
    if let Some(text) = missing(&input) {
        return Ok(text);
    }
    calculate(&input).map(|r| r.report()).map_err(|e| JsValue::from_str(&e))
}
