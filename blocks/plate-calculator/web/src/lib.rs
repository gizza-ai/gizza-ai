//! Browser-facing wasm-bindgen wrapper for /tools/plate-calculator/.
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(target: &str, loaded: &str, bar: &str, collars: &str, plates: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if target.trim().is_empty() && loaded.trim().is_empty() {
        return Ok(String::new());
    }
    let input = gizza_ai_plate_calculator_core::Input { target, loaded, bar, collars, plates };
    gizza_ai_plate_calculator_core::calculate(&input).map(|o| o.text).map_err(|e| JsValue::from_str(&e))
}
