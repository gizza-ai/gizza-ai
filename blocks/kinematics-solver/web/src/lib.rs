//! Browser-facing wasm-bindgen wrapper for /tools/kinematics-solver/.
use gizza_ai_kinematics_solver_core::{calculate, Problem};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(displacement: &str, initial_velocity: &str, final_velocity: &str, acceleration: &str, time: &str) -> Result<String, JsValue> {
    let fields = [displacement, initial_velocity, final_velocity, acceleration, time];
    if fields.iter().all(|f| f.trim().is_empty()) {
        return Ok(String::new());
    }
    match calculate(fields) {
        Ok(a) => Ok(a.report()),
        // The fields are still being filled in: say what comes next, but not as an error.
        Err(Problem::Missing(m)) => Ok(m),
        Err(Problem::Invalid(m)) => Err(JsValue::from_str(&m)),
    }
}
