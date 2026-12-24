//! Browser-facing wasm-bindgen wrapper for /tools/ph-calc/.
use gizza_ai_ph_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(from: &str, value: &str, constant: &str, ions: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if value.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&Input { from, value, constant, ions }).map(|s| s.report()).map_err(|e| JsValue::from_str(&e))
}
