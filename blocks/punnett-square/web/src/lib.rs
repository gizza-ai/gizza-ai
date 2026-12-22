//! Browser-facing wasm-bindgen wrapper for /tools/punnett-square/.
//! The page passes every field as a string, in the order of page/meta.toml.
use gizza_ai_punnett_square_core::{cross, dominance, format, Cross};
use wasm_bindgen::prelude::*;

fn calculate(parent1: &str, parent2: &str, traits: &str, mode: &str) -> Result<Cross, String> {
    cross(parent1, parent2, dominance(mode)?, traits)
}

#[wasm_bindgen]
pub fn run(parent1: &str, parent2: &str, traits: &str, dominance: &str, format_name: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if parent1.trim().is_empty() || parent2.trim().is_empty() {
        return Ok(String::new());
    }
    let report = || Ok(calculate(parent1, parent2, traits, dominance)?.report(format(format_name)?));
    report().map_err(|e: String| JsValue::from_str(&e))
}

/// The square as SVG, for page/custom.js.
#[wasm_bindgen]
pub fn picture(parent1: &str, parent2: &str, traits: &str, dominance: &str) -> Result<String, JsValue> {
    calculate(parent1, parent2, traits, dominance).map(|c| c.svg()).map_err(|e| JsValue::from_str(&e))
}
