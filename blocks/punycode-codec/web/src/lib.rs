//! Browser-facing wasm-bindgen wrapper for /tools/punycode-codec/.
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(input: &str, direction: &str, mode: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_punycode_codec_core::calculate(input, mode, direction).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
