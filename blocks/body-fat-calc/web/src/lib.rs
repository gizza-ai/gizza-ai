//! Browser-facing wasm-bindgen wrapper for /tools/body-fat-calc/.
use gizza_ai_body_fat_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// In the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(sex: &str, units: &str, height: &str, neck: &str, waist: &str, hip: &str, weight: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if [height, neck, waist].iter().any(|v| v.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&Input { sex, height, neck, waist, hip, weight, units }).map(|r| r.report()).map_err(|e| JsValue::from_str(&e))
}
