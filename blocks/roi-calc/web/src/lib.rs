//! Browser-facing wasm-bindgen wrapper for /tools/roi-calc/.
use gizza_ai_roi_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    [
        ("set returned_is to profit", "choose \"Only the profit or loss\" in the list"),
        ("set returned_is to total", "choose \"Everything I got back\" in the list"),
        ("instead of period_unit", "instead of"),
        ("start_date", "The day you invested"),
        ("end_date", "The day you sold"),
    ]
    .iter()
    .fold(text.to_string(), |s, (name, label)| s.replace(name, label))
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(
    cost: &str,
    returned: &str,
    returned_is: &str,
    period: &str,
    period_unit: &str,
    start_date: &str,
    end_date: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if cost.trim().is_empty() || returned.trim().is_empty() {
        return Ok(String::new());
    }
    let input = Input { cost, returned, returned_is, period, period_unit, start_date, end_date };
    calculate(&input).map(|r| labels(r.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}
