//! Browser-facing wasm-bindgen wrapper for /tools/grade-calc/.
use gizza_ai_grade_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml. Number fields arrive as numbers,
/// or as "" if they are blank.
#[wasm_bindgen]
pub fn run(
    categories: &str,
    current: &str,
    final_weight: &str,
    target: &str,
    final_points: JsValue,
    weights_total: JsValue,
    max_grade: JsValue,
) -> Result<String, JsValue> {
    let blank = |s: &str| s.trim().is_empty();
    // Not filled in yet: show nothing instead of an error.
    if blank(categories) && (blank(current) || blank(final_weight)) {
        return Ok(String::new());
    }
    let text = |v: JsValue| v.as_string().or_else(|| v.as_f64().map(|n| n.to_string())).unwrap_or_default();
    let (final_points, weights_total, max_grade) = (text(final_points), text(weights_total), text(max_grade));
    calculate(&Input {
        current,
        final_weight,
        target,
        categories,
        final_points: &final_points,
        max_grade: &max_grade,
        weights_total: &weights_total,
    })
    .map(|g| g.report())
    .map_err(|e| JsValue::from_str(&e))
}
