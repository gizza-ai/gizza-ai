//! Browser-facing wasm-bindgen wrapper for /tools/iso8601-duration-calculator/.
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(durations: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if durations.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_iso8601_duration_calculator_core::calculate(durations).map(|o| o.text).map_err(|e| JsValue::from_str(&e))
}
