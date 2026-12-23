//! Browser-facing wasm-bindgen wrapper for /tools/polynomial-roots/.
use gizza_ai_polynomial_roots_core::{report, solve};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(polynomial: &str, order: &str, digits: &str) -> Result<String, JsValue> {
    let digits = match digits.trim() {
        "" => None,
        // Anything that is not a number is outside the range, which the core reports.
        text => Some(text.parse().unwrap_or(f64::NAN)),
    };
    solve(polynomial, order, digits).map(|s| report(&s)).map_err(|e| JsValue::from_str(&e))
}
