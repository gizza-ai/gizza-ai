//! Browser-facing wasm-bindgen wrapper for /tools/dice-probability-calculator/.
use gizza_ai_dice_probability_calculator_core::calculate;
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(dice: &str, target: &str, max_rows: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if dice.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(dice, target, max_rows).map(|s| s.report()).map_err(|e| JsValue::from_str(&e))
}
