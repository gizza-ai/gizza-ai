//! Browser-facing wasm-bindgen wrapper for /tools/ohms-law/.
use gizza_ai_ohms_law_core::{calculate, is_unknown, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(voltage: &str, current: &str, resistance: &str, power: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if [voltage, current, resistance, power].iter().filter(|s| !is_unknown(s)).count() < 2 {
        return Ok(String::new());
    }
    calculate(&Input { voltage, current, resistance, power }).map(|s| s.report()).map_err(|e| JsValue::from_str(&e))
}
