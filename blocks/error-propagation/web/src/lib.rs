//! Browser-facing wasm-bindgen wrapper for /tools/error-propagation/.
use gizza_ai_error_propagation_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(formula: &str, values: &str, angle_unit: &str, digits: &str, correlations: &str, coverage_factor: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if formula.trim().is_empty() || values.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&Input { formula, values, correlations, angle_unit, digits, coverage_factor }).map(|r| r.report()).map_err(|e| JsValue::from_str(&e))
}
