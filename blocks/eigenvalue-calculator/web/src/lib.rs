//! Browser-facing wasm-bindgen wrapper for /tools/eigenvalue-calculator/.
use gizza_ai_eigenvalue_calculator_core::{eigen, report};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(matrix: &str, eigenvectors: &str, digits: &str) -> Result<String, JsValue> {
    let digits = match digits.trim() {
        "" => None,
        // Anything that is not a number is outside the range, which the core reports.
        text => Some(text.parse().unwrap_or(f64::NAN)),
    };
    eigen(matrix, eigenvectors, digits).map(|r| report(&r)).map_err(|e| JsValue::from_str(&e))
}
