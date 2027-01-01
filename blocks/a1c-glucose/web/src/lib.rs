//! Browser-facing wasm-bindgen wrapper for /tools/a1c-glucose/.
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(value: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if value.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_a1c_glucose_core::convert(value).map(|c| c.report()).map_err(|e| JsValue::from_str(&e))
}
