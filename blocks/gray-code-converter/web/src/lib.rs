//! Browser-facing wasm-bindgen wrapper for /tools/gray-code-converter/.
use gizza_ai_gray_code_converter_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(values: &str, mode: &str, base: &str, bits: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if values.trim().is_empty() && mode != "sequence" {
        return Ok(String::new());
    }
    let bits = bits.trim();
    // Text that is not a number is out of range, which the core reports.
    let bits = (!bits.is_empty()).then(|| bits.parse().unwrap_or(f64::NAN));
    calculate(&Input { values, mode, base, bits }).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
