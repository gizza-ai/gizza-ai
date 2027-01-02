//! Browser-facing wasm-bindgen wrapper for /tools/parallel-resistor-calc/.
use gizza_ai_parallel_resistor_calc_core::{calculate, Problem};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(values: &str, component: &str, connection: &str, target: &str) -> Result<String, JsValue> {
    if values.trim().is_empty() && target.trim().is_empty() {
        return Ok(String::new());
    }
    match calculate(values, component, connection, target) {
        Ok(a) => Ok(a.report()),
        // The list is still being typed: say what comes next, but not as an error.
        Err(Problem::Missing(m)) => Ok(m),
        Err(Problem::Invalid(m)) => Err(JsValue::from_str(&m)),
    }
}
