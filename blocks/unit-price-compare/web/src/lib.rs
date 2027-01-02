//! Browser-facing wasm-bindgen wrapper for /tools/unit-price-compare/.
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(offers: &str, weight_per: &str, volume_per: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if offers.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_unit_price_compare_core::calculate(offers, weight_per, volume_per).map(|o| o.text).map_err(|e| JsValue::from_str(&e))
}
