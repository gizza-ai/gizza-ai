//! Browser-facing wasm-bindgen wrapper for /tools/easter-date/.
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(years: &str, church: &str, day: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if years.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_easter_date_core::calculate(years, church, day).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
