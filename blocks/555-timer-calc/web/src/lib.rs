//! Browser-facing wasm-bindgen wrapper for /tools/555-timer-calc/.
use gizza_ai_555_timer_calc_core::{calculate, is_empty, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(c: &str, mode: &str, r1: &str, r2: &str, frequency: &str, duty: &str, pulse_width: &str, e_series: &str, r_tolerance: &str, c_tolerance: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if is_empty(c) || [r1, r2, frequency, duty, pulse_width].iter().all(|s| is_empty(s)) {
        return Ok(String::new());
    }
    calculate(&Input { mode, r1, r2, c, frequency, duty, pulse_width, e_series, r_tolerance, c_tolerance }).map(|s| s.report()).map_err(|e| JsValue::from_str(&e))
}
