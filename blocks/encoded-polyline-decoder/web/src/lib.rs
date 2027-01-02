//! Browser-facing wasm-bindgen wrapper for /tools/encoded-polyline-decoder/.
use gizza_ai_encoded_polyline_decoder_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml. Returns JSON for page/custom.js.
#[wasm_bindgen]
pub fn run(input: &str, precision: &str, format: &str, order: &str, escaped: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let outcome = calculate(&Input { input, precision, format, order, escaped }).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&outcome).map_err(|e| JsValue::from_str(&e.to_string()))
}
