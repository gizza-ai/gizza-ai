//! Browser-facing wasm-bindgen wrapper for /tools/plus-code/.
use gizza_ai_plus_code_core::{convert, Input};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(location: &str, reference: &str, digits: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if location.trim().is_empty() {
        return Ok(String::new());
    }
    convert(&Input { location, reference, digits }).map(|p| p.report()).map_err(|e| JsValue::from_str(&e))
}
