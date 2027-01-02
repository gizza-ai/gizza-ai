//! Browser-facing wasm-bindgen wrapper for /tools/decibel-calc/.
use gizza_ai_decibel_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(expression: &str, kind: &str, combine: &str, impedance: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if expression.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&Input { expression, kind, combine, impedance }).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
