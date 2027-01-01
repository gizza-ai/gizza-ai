//! Browser-facing wasm-bindgen wrapper for /tools/awg-wire/.
use gizza_ai_awg_wire_core::{calculate, is_find, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(wire: &str, metal: &str, temperature: &str, system: &str, length: &str, current: &str, voltage: &str, max_drop: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if is_find(wire) && [length, current, voltage].iter().all(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&Input { wire, metal, temperature, system, length, current, voltage, max_drop }).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
