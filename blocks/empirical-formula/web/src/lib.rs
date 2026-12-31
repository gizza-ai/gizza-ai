//! Browser-facing wasm-bindgen wrapper for /tools/empirical-formula/.
use gizza_ai_empirical_formula_core::{calculate, DEFAULT_TOLERANCE};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(composition: &str, molar_mass: &str, tolerance: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if composition.trim().is_empty() {
        return Ok(String::new());
    }
    let tolerance = match tolerance.trim() {
        "" => DEFAULT_TOLERANCE,
        t => t.parse().map_err(|_| JsValue::from_str("tolerance must be a number, such as 0.4."))?,
    };
    calculate(composition, molar_mass, tolerance).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
