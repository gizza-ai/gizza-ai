//! Browser-facing wasm-bindgen wrapper for /tools/chem-equation-balancer/.
use gizza_ai_chem_equation_balancer_core::{balance, report};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(equation: &str, medium: &str) -> Result<String, JsValue> {
    balance(equation, medium).map(|b| report(&b)).map_err(|e| JsValue::from_str(&e))
}
