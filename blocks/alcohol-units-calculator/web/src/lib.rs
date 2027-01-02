//! Browser-facing wasm-bindgen wrapper for /tools/alcohol-units-calculator/.
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(drinks: &str, country: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if drinks.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_alcohol_units_calculator_core::calculate(drinks, country).map(|o| o.text).map_err(|e| JsValue::from_str(&e))
}
