//! Browser-facing wasm-bindgen wrapper for /tools/feels-like-temperature/.
use gizza_ai_feels_like_temperature_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(temperature: &str, humidity: &str, dew_point: &str, wind: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if [temperature, humidity, dew_point, wind].iter().all(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&Input { temperature, humidity, dew_point, wind }).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
