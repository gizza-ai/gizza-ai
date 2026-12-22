//! Browser-facing wasm-bindgen wrapper for /tools/truth-table-generator/.
use gizza_ai_truth_table_generator_core::{report, truth_table, Options};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(expression: &str, variables: &str, steps: &str, values: &str, order: &str, format: &str) -> Result<String, JsValue> {
    let steps = matches!(steps, "true" | "1" | "on" | "yes");
    truth_table(expression, &Options { variables, values, order, format, steps })
        .map(|t| report(&t))
        .map_err(|e| JsValue::from_str(&e))
}
