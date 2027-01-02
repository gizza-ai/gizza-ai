//! Browser-facing wasm-bindgen wrapper for /tools/stoichiometry-calculator/.
use gizza_ai_stoichiometry_calculator_core as core;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(equation: &str, amounts: &str, actual_yield: &str, gas_temperature: &str, gas_pressure: &str) -> Result<String, JsValue> {
    core::calculate(&core::Input { equation, amounts, actual_yield, gas_temperature, gas_pressure })
        .map(|a| core::report(&a))
        .map_err(|e| JsValue::from_str(&e))
}
