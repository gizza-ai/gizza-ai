//! Browser-facing wasm-bindgen wrapper for /tools/battery-life-calc/.
use gizza_ai_battery_life_calc_core::{calculate, filled, Input, Problem};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(capacity: &str, load: &str, voltage: &str, runtime: &str, usable: &str, efficiency: &str, sleep_load: &str, active_share: &str) -> Result<String, JsValue> {
    if [capacity, load, voltage, sleep_load, active_share, runtime].iter().all(|s| !filled(s)) {
        return Ok(String::new());
    }
    match calculate(&Input { capacity, load, voltage, usable, efficiency, sleep_load, active_share, runtime }) {
        Ok(a) => Ok(a.report()),
        // The fields are still being filled in: say what comes next, but not as an error.
        Err(Problem::Missing(m)) => Ok(m),
        Err(Problem::Invalid(m)) => Err(JsValue::from_str(&m)),
    }
}
