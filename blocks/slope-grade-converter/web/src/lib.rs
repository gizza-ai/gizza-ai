//! Browser-facing wasm-bindgen wrapper for /tools/slope-grade-converter/.
use gizza_ai_slope_grade_converter_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    let mut text = text.to_string();
    for (name, label) in [
        ("but ratio_order is run_to_rise", "but Order of a ratio is set to Horizontal to vertical"),
        ("change ratio_order to rise_to_run", "change it to Rise to run"),
        ("set ratio_order to run_to_rise", "choose Horizontal to vertical as Order of a ratio"),
        ("set ratio_order to rise_to_run", "choose Rise to run as Order of a ratio"),
        ("ratio_order was", "Order of a ratio was"),
        ("Set grade_basis to run", "Choose Horizontal run in the last list"),
        ("slope_length", "slope length"),
    ] {
        text = text.replace(name, label);
    }
    match text.get(..1) {
        Some(first) => first.to_uppercase() + &text[1..],
        None => text,
    }
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(slope: &str, ratio_order: &str, rise: &str, run: &str, slope_length: &str, grade_basis: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if [slope, rise, run, slope_length].iter().all(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&Input { slope, ratio_order, grade_basis, rise, run, slope_length }).map(|r| labels(r.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}
