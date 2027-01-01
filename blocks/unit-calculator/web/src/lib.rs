//! Browser-facing wasm-bindgen wrapper for /tools/unit-calculator/.
use gizza_ai_unit_calculator_core::{report, solve, Request, MAX_DIGITS};
use wasm_bindgen::prelude::*;

/// `digits` is the text of the field; empty means automatic.
#[wasm_bindgen]
pub fn run(expression: &str, to: &str, measures: &str, digits: &str) -> Result<String, JsValue> {
    let digits = match digits.trim() {
        "" => Ok(None),
        text => text.parse::<u32>().ok().filter(|d| (1..=MAX_DIGITS).contains(d)).map(Some).ok_or_else(|| format!("digits must be a whole number from 1 to {MAX_DIGITS}")),
    };
    digits
        .and_then(|digits| solve(&Request { expression, to, measures, digits }))
        .map(|s| report(&s))
        .map_err(|e| JsValue::from_str(&e))
}
