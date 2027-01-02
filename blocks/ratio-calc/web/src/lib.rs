//! Browser-facing wasm-bindgen wrapper for /tools/ratio-calc/.
use gizza_ai_ratio_calc_core::{report, solve, Request};
use wasm_bindgen::prelude::*;

/// Anything that is not a number is outside the range, which the core reports.
fn number(text: &str) -> Option<f64> {
    match text.trim() {
        "" => None,
        text => Some(text.parse().unwrap_or(f64::NAN)),
    }
}

#[wasm_bindgen]
pub fn run(ratio: &str, split: &str, decimals: &str, scale_to: &str, scale_term: &str) -> Result<String, JsValue> {
    let request = Request { ratio, split: Some(split), decimals: number(decimals), scale_to: Some(scale_to), scale_term: number(scale_term) };
    solve(&request).map(|s| report(&s)).map_err(|e| JsValue::from_str(&e))
}
