//! Browser-facing wasm-bindgen wrapper for /tools/net-run-rate/.
use gizza_ai_net_run_rate_core::{calculate, Problem};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml. An empty number field arrives as 0.
#[wasm_bindgen]
pub fn run(matches: &str, overs_per_innings: f64) -> Result<String, JsValue> {
    if matches.trim().is_empty() {
        return Ok(String::new());
    }
    match calculate(matches, overs_per_innings) {
        Ok(a) => Ok(a.report()),
        // The form is still being filled in: say what comes next, but not as an error.
        Err(Problem::Missing(m)) => Ok(m),
        Err(Problem::Invalid(m)) => Err(JsValue::from_str(&m)),
    }
}
