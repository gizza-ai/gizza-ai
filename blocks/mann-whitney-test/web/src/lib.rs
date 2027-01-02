//! Browser-facing wasm-bindgen wrapper for /tools/mann-whitney-test/.
use gizza_ai_mann_whitney_test_core::{test, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(data: &str, data2: &str, alternative: &str, method: &str, continuity: &str, alpha: &str, layout: &str, comma: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if data.trim().is_empty() && data2.trim().is_empty() {
        return Ok(String::new());
    }
    test(&Input { data, data2, alternative, method, continuity, alpha, layout, comma }).map(|o| o.text).map_err(|e| JsValue::from_str(&e))
}
