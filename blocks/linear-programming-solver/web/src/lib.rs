//! Browser-facing wasm-bindgen wrapper for /tools/linear-programming-solver/.
use gizza_ai_linear_programming_solver_core::{report, solve};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(problem: &str, variables: &str) -> Result<String, JsValue> {
    solve(problem, variables).map(|s| report(&s)).map_err(|e| JsValue::from_str(&e))
}
