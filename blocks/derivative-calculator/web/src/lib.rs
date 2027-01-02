//! Browser-facing wasm-bindgen wrapper for /tools/derivative-calculator/.
use gizza_ai_derivative_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(expression: &str, variable: &str, order: &str, at: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if expression.trim().is_empty() {
        return Ok(String::new());
    }
    // 0 is refused by the core, with the message for the order.
    let order = if order.trim().is_empty() { 1 } else { order.trim().parse().unwrap_or(0) };
    calculate(&Input { expression, variable, order, at }).map(|a| a.report()).map_err(|e| JsValue::from_str(&e))
}
