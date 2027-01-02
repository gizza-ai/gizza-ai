//! Browser-facing wasm-bindgen wrapper for /tools/asset-depreciation-calculator/.
use gizza_ai_asset_depreciation_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters and their values; visitors see labels.
const LABELS: [(&str, &str); 15] = [
    ("Use one of: straight_line, declining_balance, sum_of_years_digits, units_of_production, macrs, excel_db", "Choose one from the list"),
    ("Set switch_to_straight_line to true", "Tick \"Switch to straight line\""),
    ("switch_to_straight_line", "\"Switch to straight line\""),
    ("salvage_value", "\"Salvage value\""),
    ("useful_life", "\"Useful life\""),
    ("recovery_period", "\"Recovery period\""),
    ("total_units", "\"Total units\""),
    ("units_per_year", "\"Units per year\""),
    ("first_year_months", "\"Months in use in the first year\""),
    ("start_year", "\"First calendar year\""),
    ("straight_line", "straight line"),
    ("declining_balance", "declining balance"),
    ("the macrs method", "the MACRS method"),
    ("- cost: ", "- \"Cost\": "),
    ("- factor: ", "- \"Factor\": "),
];
/// Only at the start of a message.
const STARTS: [(&str, &str); 3] = [("cost: ", "\"Cost\": "), ("factor: ", "\"Factor\": "), ("method: ", "\"Method\": ")];

fn labels(text: &str) -> String {
    let text = LABELS.iter().fold(text.to_string(), |t, (name, label)| t.replace(name, label));
    match STARTS.iter().find_map(|(name, label)| text.strip_prefix(name).map(|rest| format!("{label}{rest}"))) {
        Some(t) => t,
        None => text,
    }
}

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    cost: &str,
    salvage_value: &str,
    method: &str,
    useful_life: &str,
    factor: &str,
    switch_to_straight_line: &str,
    recovery_period: &str,
    total_units: &str,
    units_per_year: &str,
    first_year_months: &str,
    start_year: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if cost.trim().is_empty() {
        return Ok(String::new());
    }
    let input = Input { cost, salvage_value, method, useful_life, factor, switch_to_straight_line, recovery_period, total_units, units_per_year, first_year_months, start_year };
    calculate(&input).map(|r| labels(r.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}
