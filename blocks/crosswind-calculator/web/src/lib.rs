//! Browser-facing wasm-bindgen wrapper for /tools/crosswind-calculator/.
use gizza_ai_crosswind_calculator_core::{calculate, filled, Problem};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(wind: &str, runway: &str, heading: &str) -> Result<String, JsValue> {
    if [wind, runway, heading].iter().all(|s| !filled(s)) {
        return Ok(String::new());
    }
    match calculate(wind, runway, heading) {
        Ok(a) => Ok(a.report()),
        // The fields are still being filled in: say what comes next, but not as an error.
        Err(Problem::Missing(m)) => Ok(m),
        Err(Problem::Invalid(m)) => Err(JsValue::from_str(&m)),
    }
}
