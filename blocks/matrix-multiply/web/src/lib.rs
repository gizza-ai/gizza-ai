//! Browser-facing wasm-bindgen wrapper for /tools/matrix-multiply/.
use gizza_ai_matrix_multiply_core::{multiply, report, Transpose};
use wasm_bindgen::prelude::*;

/// Empty means not given. Anything that is not a number is outside the range, which the core reports.
fn number(text: &str) -> Option<f64> {
    Some(text.trim()).filter(|t| !t.is_empty()).map(|t| t.parse().unwrap_or(f64::NAN))
}

#[wasm_bindgen]
pub fn run(a: &str, b: &str, transpose: &str, power: &str, digits: &str, steps: &str) -> Result<String, JsValue> {
    let steps = matches!(steps.trim(), "true" | "1" | "on" | "yes");
    Transpose::parse(transpose)
        .and_then(|t| multiply(a, Some(b), t, number(power), number(digits), steps))
        .map(|r| report(&r))
        .map_err(|e| JsValue::from_str(&e))
}
