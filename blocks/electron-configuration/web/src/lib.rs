//! Browser-facing wasm-bindgen wrapper for /tools/electron-configuration/.
use gizza_ai_electron_configuration_core::configure;
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(element: &str, charge: &str, order: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if element.trim().is_empty() {
        return Ok(String::new());
    }
    configure(element, charge, order).map(|a| a.report()).map_err(|e| JsValue::from_str(&e))
}
