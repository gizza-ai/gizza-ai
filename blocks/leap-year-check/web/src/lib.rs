//! Browser-facing wasm-bindgen wrapper for /tools/leap-year-check/.
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(years: &str, calendar: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if years.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_leap_year_check_core::calculate(years, calendar).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
