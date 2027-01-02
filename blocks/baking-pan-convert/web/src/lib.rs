//! Browser-facing wasm-bindgen wrapper for /tools/baking-pan-convert/.
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(from: &str, to: &str, amounts: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if from.trim().is_empty() && to.trim().is_empty() && amounts.trim().is_empty() {
        return Ok(String::new());
    }
    let input = gizza_ai_baking_pan_convert_core::Input { from, to, amounts };
    gizza_ai_baking_pan_convert_core::calculate(&input).map(|o| o.text).map_err(|e| JsValue::from_str(&e))
}
