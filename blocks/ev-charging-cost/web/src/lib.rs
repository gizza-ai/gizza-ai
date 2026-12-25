//! Browser-facing wasm-bindgen wrapper for /tools/ev-charging-cost/.
use gizza_ai_ev_charging_cost_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    battery: &str,
    start: &str,
    target: &str,
    price: &str,
    charger_power: &str,
    car_max_power: &str,
    consumption: &str,
    consumption_unit: &str,
    consumption_includes_losses: &str,
    charging_efficiency: &str,
    session_fee: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if battery.trim().is_empty() {
        return Ok(String::new());
    }
    let consumption_includes_losses = matches!(consumption_includes_losses, "true" | "1" | "on" | "yes");
    let input = Input {
        battery,
        start,
        target,
        price,
        charger_power,
        car_max_power,
        consumption,
        consumption_unit,
        consumption_includes_losses,
        charging_efficiency,
        session_fee,
    };
    calculate(&input).map(|r| r.report()).map_err(|e| JsValue::from_str(&e))
}
