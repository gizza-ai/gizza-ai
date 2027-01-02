//! Browser-facing wasm-bindgen wrapper for /tools/triangle-solver/.
use gizza_ai_triangle_solver_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml. A checkbox arrives as "true" or "false", and
/// decimals as a number, or as text if the field is empty or has something else in it.
#[wasm_bindgen]
pub fn run(known: &str, right_triangle: &str, angle_unit: &str, decimals: &JsValue) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if known.trim().is_empty() {
        return Ok(String::new());
    }
    let decimals = match decimals.as_string() {
        Some(text) if text.trim().is_empty() => 4.0,
        Some(text) => text.trim().parse().unwrap_or(f64::NAN),
        None => decimals.as_f64().unwrap_or(f64::NAN),
    };
    calculate(&Input { known, right_triangle: right_triangle == "true", angle_unit, decimals }).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
