//! Browser-facing wasm-bindgen wrapper for /tools/running-pace/.
use gizza_ai_running_pace_core::{calculate, report};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(pace: &str, distance: &str, time: &str, splits: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if [distance, time, pace].iter().all(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(distance, time, pace, splits).map(|a| report(&a)).map_err(|e| JsValue::from_str(&e))
}
