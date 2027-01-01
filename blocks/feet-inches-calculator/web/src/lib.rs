//! Browser-facing wasm-bindgen wrapper for /tools/feet-inches-calculator/.
use gizza_ai_feet_inches_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(a: &str, operation: &str, b: &str, c: &str, round_to: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if [a, b, c].iter().all(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&Input { a, operation, b, c, round_to }).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
