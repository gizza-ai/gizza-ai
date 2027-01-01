//! Browser-facing wasm-bindgen wrapper for /tools/cron-expression-parser/.
use gizza_ai_cron_expression_parser_core::{explain, report};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(expression: &str, clock: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if expression.trim().is_empty() {
        return Ok(String::new());
    }
    explain(expression, clock).map(|e| report(&e)).map_err(|e| JsValue::from_str(&e))
}
