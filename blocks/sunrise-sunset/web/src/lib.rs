//! Browser-facing wasm-bindgen wrapper for /tools/sunrise-sunset/.
use gizza_ai_sunrise_sunset_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml. The page sends the days as a number, or as text
/// if the field is empty or not a number.
#[wasm_bindgen]
pub fn run(latitude: &str, longitude: &str, date: &str, time_zone: &str, days: JsValue) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if [latitude, longitude, date].iter().any(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    let days = match days.as_string() {
        Some(s) if s.trim().is_empty() => None,
        // Not a number becomes NaN, which core refuses.
        Some(s) => Some(s.trim().parse().unwrap_or(f64::NAN)),
        None => days.as_f64(),
    };
    // The page has no std clock; js-sys reads the browser's.
    let now = (js_sys::Date::now() / 1000.0).floor() as i64;
    calculate(&Input { latitude, longitude, date, time_zone, days }, Some(now))
        .map(|sun| sun.report())
        .map_err(|e| JsValue::from_str(&e))
}
