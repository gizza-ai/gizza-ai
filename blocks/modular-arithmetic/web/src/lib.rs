//! Browser-facing wasm-bindgen wrapper for /tools/modular-arithmetic/.
use gizza_ai_modular_arithmetic_core::{report, solve, Request};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(operation: &str, numbers: &str, exponent: &str, modulus: &str) -> Result<String, JsValue> {
    solve(&Request { operation, numbers, exponent, modulus }).map(|s| report(&s)).map_err(|e| JsValue::from_str(&e))
}
