//! Browser-facing wasm-bindgen wrapper for /tools/one-rep-max/.
use gizza_ai_one_rep_max_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Number fields arrive as a number, or as text the page could not read as one; a plain
/// f64 would turn a blank field into 0.
fn text(v: &JsValue) -> String {
    match v.as_f64() {
        Some(n) => n.to_string(),
        None => v.as_string().unwrap_or_default(),
    }
}

/// In the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(weight: &str, reps: JsValue, formula: &str, round_to: JsValue, percentages: &str) -> Result<String, JsValue> {
    let (reps, round_to) = (text(&reps), text(&round_to));
    // Not filled in yet: show nothing instead of an error.
    if weight.trim().is_empty() || reps.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&Input { weight, weight_is_number: false, reps: &reps, formula, round_to: &round_to, percentages })
        .map(|r| r.report())
        .map_err(|e| JsValue::from_str(&e))
}
