//! Browser-facing wasm-bindgen wrapper for /tools/odds-ratio-calculator/.
//! Arguments in the order of page/meta.toml.
use gizza_ai_odds_ratio_calculator_core::{calculate, DEFAULT_CONFIDENCE};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(table: &str, groups_in: &str, confidence: f64) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if table.trim().is_empty() {
        return Ok(String::new());
    }
    // An empty field arrives as NaN.
    let confidence = if confidence.is_nan() { DEFAULT_CONFIDENCE } else { confidence };
    // Errors and notes name the parameter; visitors see its label.
    let label = |e: String| e.replace("Set groups_in to \"rows\"", "Set \"The groups are in\" to Rows").replace("Set groups_in to \"columns\"", "Set \"The groups are in\" to Columns");
    calculate(table, groups_in, confidence).map(|r| label(r.report)).map_err(|e| JsValue::from_str(&label(e)))
}
