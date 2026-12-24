//! Browser-facing wasm-bindgen wrapper for /tools/sales-tax-calc/.
use gizza_ai_sales_tax_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// In the order of page/meta.toml. `decimals` arrives as a number, or as text the page
/// could not read as one; a plain f64 would turn a blank field into 0.
#[wasm_bindgen]
pub fn run(amount: &str, rate: &str, mode: &str, rounding: &str, decimals: JsValue) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if amount.trim().is_empty() || rate.trim().is_empty() {
        return Ok(String::new());
    }
    let decimals = match decimals.as_f64() {
        Some(n) => n.to_string(),
        None => decimals.as_string().unwrap_or_default(),
    };
    calculate(&Input { amount, rate, mode, rounding, decimals: &decimals, ..Input::default() })
        .map(|t| t.report().to_string())
        .map_err(|e| JsValue::from_str(&e))
}
