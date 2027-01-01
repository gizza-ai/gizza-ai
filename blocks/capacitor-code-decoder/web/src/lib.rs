//! Browser-facing wasm-bindgen wrapper for /tools/capacitor-code-decoder/.
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(marking: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if marking.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_capacitor_code_decoder_core::calculate(marking).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
