//! Browser-facing wasm-bindgen wrapper for /tools/linear-system-solver/.
use gizza_ai_linear_system_solver_core::{report, solve};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(system: &str, b: &str, digits: &str, steps: &str) -> Result<String, JsValue> {
    let digits = match digits.trim() {
        "" => None,
        // Anything that is not a number is outside the range, which the core reports.
        text => Some(text.parse().unwrap_or(f64::NAN)),
    };
    let steps = matches!(steps.trim(), "true" | "1" | "on" | "yes");
    solve(system, Some(b), digits, steps).map(|r| report(&r)).map_err(|e| JsValue::from_str(&e))
}
