//! Browser-facing wasm-bindgen wrapper for /tools/half-life-calc/.
use gizza_ai_half_life_calc_core::{calculate, Input, NEED_MORE};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(start_amount: &str, remaining_amount: &str, elapsed_time: &str, half_life: &str) -> Result<String, JsValue> {
    let input = Input { start_amount, remaining_amount, elapsed_time, half_life };
    if input.filled() == 0 {
        return Ok(String::new());
    }
    match calculate(&input) {
        Ok(d) => Ok(d.report().to_string()),
        // Still being filled in: a hint, not an error.
        Err(e) if e.starts_with(NEED_MORE) => Ok(e),
        Err(e) => Err(JsValue::from_str(&e)),
    }
}
