//! Browser-facing wasm-bindgen wrapper for /tools/tire-size-compare/.
use gizza_ai_tire_size_compare_core::{compare, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(original_size: &str, new_size: &str, speed: &str, speed_unit: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if original_size.trim().is_empty() || new_size.trim().is_empty() {
        return Ok(String::new());
    }
    compare(&Input { original_size, new_size, speed, speed_unit }).map(|c| c.report()).map_err(|e| JsValue::from_str(&e))
}
