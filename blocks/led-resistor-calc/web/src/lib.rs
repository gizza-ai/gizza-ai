//! Browser-facing wasm-bindgen wrapper for /tools/led-resistor-calc/.
use gizza_ai_led_resistor_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(supply: &str, forward_voltage: &str, current: &str, leds: &str, e_series: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if [supply, forward_voltage, current].iter().any(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&Input { supply, forward_voltage, current, leds, e_series }).map(|s| s.report().to_string()).map_err(|e| JsValue::from_str(&e))
}
