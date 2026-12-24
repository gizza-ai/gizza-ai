//! Browser-facing wasm-bindgen wrapper for /tools/beam-deflection-calculator/.
//! The page passes every field as a string, in the order of page/meta.toml.
use gizza_ai_beam_deflection_calculator_core::{solve, Input, Solution};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(span: &str, loads: &str, support: &str, overhang: &str, elastic_modulus: &str, section: &str, depth: &str, limit: &str, position: &str, units: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if span.trim().is_empty() || loads.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&Input { support, span, loads, elastic_modulus, section, depth, overhang, limit, position, units }).map(|s| s.report())
}

/// The diagrams as SVG, for page/custom.js.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn picture(span: &str, loads: &str, support: &str, overhang: &str, elastic_modulus: &str, section: &str, units: &str) -> Result<String, JsValue> {
    calculate(&Input { support, span, loads, elastic_modulus, section, overhang, units, ..Input::default() }).map(|s| s.svg())
}

fn calculate(input: &Input) -> Result<Solution, JsValue> {
    solve(input).map_err(|e| JsValue::from_str(&e))
}
