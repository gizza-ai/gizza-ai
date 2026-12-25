//! Browser-facing wasm-bindgen wrapper for /tools/cvss-calculator/.
use gizza_ai_cvss_calculator_core as core;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(vector: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if vector.trim().is_empty() {
        return Ok(String::new());
    }
    core::calculate(vector).map(|s| s.report()).map_err(|e| JsValue::from_str(&e))
}

/// Metrics and values for the picker in page/custom.js.
#[wasm_bindgen]
pub fn choices() -> String {
    core::choices()
}
