//! Browser-facing wasm-bindgen wrapper for /tools/voltage-divider-calc/.
use gizza_ai_voltage_divider_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(vin: &str, r1: &str, r2: &str, vout: &str, load: &str) -> Result<String, JsValue> {
    let filled = |s: &str| !matches!(s.trim().to_lowercase().as_str(), "" | "?" | "solve");
    let count = [vin, r1, r2, vout].iter().filter(|s| filled(s)).count();
    // Not filled in yet: show nothing instead of an error. With both voltages, the
    // message about the missing resistors helps.
    if count < 3 && !(count == 2 && filled(vin) && filled(vout)) {
        return Ok(String::new());
    }
    calculate(&Input { vin, r1, r2, vout, load }).map(|s| s.report().to_string()).map_err(|e| JsValue::from_str(&e))
}
