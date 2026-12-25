//! Browser-facing wasm-bindgen wrapper for /tools/moon-phase/.
use gizza_ai_moon_phase_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml. The page sends the count as a number, or as
/// text if it is empty or not a number.
#[wasm_bindgen]
pub fn run(date: &str, time: &str, time_zone: &str, list: &str, count: JsValue) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if date.trim().is_empty() {
        return Ok(String::new());
    }
    let count = match count.as_string() {
        Some(s) if s.trim().is_empty() => None,
        // Not a number becomes NaN, which core refuses.
        Some(s) => Some(s.trim().parse().unwrap_or(f64::NAN)),
        None => count.as_f64(),
    };
    // The page has no std clock; js-sys reads the browser's.
    let now = (js_sys::Date::now() / 1000.0).floor() as i64;
    calculate(&Input { date, time, time_zone, list, count }, Some(now))
        .map(|moon| moon.report())
        .map_err(|e| JsValue::from_str(&e))
}
