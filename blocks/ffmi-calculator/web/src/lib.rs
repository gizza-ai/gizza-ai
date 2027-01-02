//! Browser-facing wasm-bindgen wrapper for /tools/ffmi-calculator/.
use gizza_ai_ffmi_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// In the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(weight: &str, height: &str, body_fat: &str, sex: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if weight.trim().is_empty() || height.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&Input { weight, height, body_fat, sex }).map(|r| r.report()).map_err(|e| JsValue::from_str(&e))
}
