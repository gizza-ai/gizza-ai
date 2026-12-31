//! Browser-facing wasm-bindgen wrapper for /tools/line-equation-calculator/.
use gizza_ai_line_equation_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Messages name parameters in quotes; visitors see the labels of page/meta.toml.
fn labels(text: &str) -> String {
    [
        ("\"point\"", "“Point”"),
        ("\"point2\"", "“Second point”"),
        ("\"slope\"", "“Slope”"),
        ("\"intercept\"", "“y-intercept”"),
        ("\"equation\"", "“Equation”"),
        ("\"through\"", "“Parallel and perpendicular through”"),
    ]
    .iter()
    .fold(text.to_string(), |text, (name, label)| text.replace(name, label))
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(equation: &str, point: &str, point2: &str, slope: &str, intercept: &str, through: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if [equation, point, point2, slope, intercept, through].iter().all(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&Input { point, point2, slope, intercept, equation, through }).map(|a| a.report()).map_err(|e| JsValue::from_str(&labels(&e)))
}
