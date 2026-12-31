//! Browser-facing wasm-bindgen wrapper for /tools/swim-pace/.
use gizza_ai_swim_pace_core::{calculate, report, Input};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(pace: &str, distance: &str, time: &str, pool: &str, splits: &str, time_400: &str, time_200: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if [pace, distance, time, time_400, time_200].iter().all(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&Input { pace, distance, time, pool, splits, time_400, time_200 }).map(|a| report(&a)).map_err(|e| JsValue::from_str(&e))
}
