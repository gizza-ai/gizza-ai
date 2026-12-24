//! Browser-facing wasm-bindgen wrapper for /tools/fraction-calculator/.
use gizza_ai_fraction_calculator_core::{calculate, report};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(expression: &str, digits: &str, steps: &str) -> Result<String, JsValue> {
    let digits = match digits.trim() {
        "" => None,
        // Anything that is not a number is outside the range, which the core reports.
        text => Some(text.parse().unwrap_or(f64::NAN)),
    };
    let steps = matches!(steps, "true" | "1" | "on" | "yes");
    calculate(expression, digits).map(|s| report(&s, steps)).map_err(|e| JsValue::from_str(&e))
}
