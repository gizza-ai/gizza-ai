//! Browser-facing wasm-bindgen wrapper for /tools/expense-splitter/.
use gizza_ai_expense_splitter_core::split;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(expenses: &str) -> Result<String, JsValue> {
    if expenses.trim().is_empty() {
        return Ok(String::new());
    }
    split(expenses).map(|s| s.report()).map_err(|e| JsValue::from_str(&e))
}
