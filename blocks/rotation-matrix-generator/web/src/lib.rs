//! Browser-facing wasm-bindgen wrapper for /tools/rotation-matrix-generator/.
use gizza_ai_rotation_matrix_generator_core::{calculate, report, Input};
use wasm_bindgen::prelude::*;

/// Messages name parameters in quotes; visitors see the labels of page/meta.toml.
fn labels(text: &str) -> String {
    [
        ("\"angle\"", "“Angle”"),
        ("\"axis\"", "“Axis”"),
        ("\"sequence\"", "“Sequence”"),
        ("\"frame\"", "“Euler axes”"),
        ("\"point\"", "“Point”"),
        ("\"decimals\"", "“Decimals”"),
    ]
    .iter()
    .fold(text.to_string(), |text, (name, label)| text.replace(name, label))
}

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(angle: &str, unit: &str, axis: &str, sequence: &str, frame: &str, point: &str, convention: &str, decimals: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if angle.trim().is_empty() && axis.trim().is_empty() && point.trim().is_empty() {
        return Ok(String::new());
    }
    // Anything that is not a number is outside the range, which the core reports.
    let decimals = Some(decimals.trim()).filter(|t| !t.is_empty()).map(|t| t.parse().unwrap_or(f64::NAN));
    calculate(&Input { angle, axis, sequence, frame, point, unit, convention, decimals }).map(|r| report(&r)).map_err(|e| JsValue::from_str(&labels(&e)))
}
