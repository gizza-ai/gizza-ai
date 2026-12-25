//! Browser-facing wasm-bindgen wrapper for /tools/dilution-calc/.
use gizza_ai_dilution_calc_core::{calculate, Input, NEED_MORE};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(stock_concentration: &str, stock_volume: &str, final_concentration: &str, final_volume: &str) -> Result<String, JsValue> {
    let input = Input { stock_concentration, stock_volume, final_concentration, final_volume };
    // Not filled in yet: show nothing instead of an error.
    if input.filled() < 2 {
        return Ok(String::new());
    }
    match calculate(&input) {
        Ok(d) => Ok(d.report().to_string()),
        // Still being filled in: a hint, not an error.
        Err(e) if e.starts_with(NEED_MORE) => Ok(e),
        Err(e) => Err(JsValue::from_str(&e)),
    }
}
