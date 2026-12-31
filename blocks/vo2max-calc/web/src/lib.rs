//! Browser-facing wasm-bindgen wrapper for /tools/vo2max-calc/.
use gizza_ai_vo2max_calc_core::{calculate, missing, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(distance: &str, test: &str, time: &str, heart_rate: &str, weight: &str, age: &str, sex: &str) -> Result<String, JsValue> {
    // Nothing filled in yet: show nothing.
    if [distance, time, heart_rate, weight, age].iter().all(|t| t.trim().is_empty()) {
        return Ok(String::new());
    }
    let input = Input { test, distance, time, age, sex, weight, heart_rate };
    let result = || {
        // Half filled in is not an error yet.
        if let Some(text) = missing(&input)? {
            return Ok(text);
        }
        calculate(&input).map(|r| r.report())
    };
    result().map_err(|e: String| JsValue::from_str(&e))
}
