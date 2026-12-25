//! Browser-facing wasm-bindgen wrapper for /tools/meeting-cost-calc/.
use gizza_ai_meeting_cost_calc_core::{calculate, missing, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    attendees: &str,
    rate: &str,
    duration: &str,
    other_attendees: &str,
    frequency: &str,
    meetings_per_year: &str,
    overhead: &str,
    prep_time: &str,
    extra_costs: &str,
    hours_per_year: &str,
) -> Result<String, JsValue> {
    // Nothing filled in yet: show nothing.
    if [attendees, rate, duration].iter().all(|t| t.trim().is_empty()) {
        return Ok(String::new());
    }
    let input = Input { attendees, rate, duration, other_attendees, overhead, prep_time, extra_costs, frequency, meetings_per_year, hours_per_year };
    // Half filled in is not an error yet.
    if let Some(text) = missing(&input) {
        return Ok(text);
    }
    calculate(&input).map(|r| r.report()).map_err(|e| JsValue::from_str(&e))
}
