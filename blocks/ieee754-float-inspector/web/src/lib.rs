//! Browser-facing wasm-bindgen wrapper for /tools/ieee754-float-inspector/.
use gizza_ai_ieee754_float_inspector_core::inspect;
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(value: &str, format: &str, byte_order: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if value.trim().is_empty() {
        return Ok(String::new());
    }
    inspect(value, format, byte_order).map(|i| i.report()).map_err(|e| JsValue::from_str(&e))
}
