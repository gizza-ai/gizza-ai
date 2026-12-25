//! Browser-facing wasm-bindgen wrapper for /tools/xirr-calculator/.
use gizza_ai_xirr_calculator_core::calculate;
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    text.replace("Set date_format to day_first or month_first", "Choose the order under \"Dates such as 03/04/2024\"")
        .replace("the chosen date_format", "the chosen date order")
        .replace("change date_format", "change the date order")
}

#[wasm_bindgen]
pub fn run(cash_flows: &str, date_format: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if cash_flows.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(cash_flows, date_format).map(|r| r.report().to_string()).map_err(|e| JsValue::from_str(&labels(&e)))
}
