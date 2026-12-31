//! Browser-facing wasm-bindgen wrapper around `gizza-ai-calculator-core`.
//! Compiled with wasm-pack for the standalone /tools/calculator/ page.

use wasm_bindgen::prelude::*;

/// Evaluate an arithmetic expression. Throws a JS error string on failure.
///
/// Returns text, not a number: tool.js rounds a number to 12 decimals, which
/// showed 0 for 1e-13, but shows text as it is.
#[wasm_bindgen]
pub fn evaluate(expr: &str) -> Result<String, JsValue> {
    gizza_ai_calculator_core::calculate(expr)
        .map(|a| a.text)
        .map_err(|e| JsValue::from_str(&e))
}
