//! Browser-facing wasm-bindgen wrapper for /tools/fuel-cost/.
use gizza_ai_fuel_cost_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    distance: &str,
    distance_unit: &str,
    efficiency: &str,
    efficiency_unit: &str,
    price: &str,
    price_unit: &str,
    round_trip: &str,
    trips: &str,
    people: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if distance.trim().is_empty() || efficiency.trim().is_empty() {
        return Ok(String::new());
    }
    let round_trip = matches!(round_trip, "true" | "1" | "on" | "yes");
    let input = Input { distance, distance_unit, efficiency, efficiency_unit, price, price_unit, round_trip, trips, people };
    calculate(&input).map(|r| r.report()).map_err(|e| JsValue::from_str(&e))
}
