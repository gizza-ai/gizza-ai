//! Browser-facing wasm-bindgen wrapper for /tools/ideal-gas-law/.
use gizza_ai_ideal_gas_law_core::{calculate, is_solve, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(pressure: &str, volume: &str, amount: &str, temperature: &str, molar_mass: &str) -> Result<String, JsValue> {
    let filled = [pressure, volume, amount, temperature].iter().filter(|s| !s.trim().is_empty() && !is_solve(s)).count();
    // Not filled in yet: show nothing instead of an error.
    if filled < 3 {
        return Ok(String::new());
    }
    calculate(&Input { pressure, volume, amount, temperature, molar_mass }).map(|s| s.report().to_string()).map_err(|e| JsValue::from_str(&e))
}
