//! Browser-facing wasm-bindgen wrapper for /tools/molarity-calc/.
use gizza_ai_molarity_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(molarity: &str, mass: &str, volume: &str, molar_mass: &str) -> Result<String, JsValue> {
    let filled = [molarity, mass, volume].iter().filter(|s| !matches!(s.trim(), "" | "solve")).count();
    // Not filled in yet: show nothing instead of an error.
    if filled < 2 {
        return Ok(String::new());
    }
    calculate(&Input { molarity, mass, volume, molar_mass }).map(|s| s.report().to_string()).map_err(|e| JsValue::from_str(&e))
}
