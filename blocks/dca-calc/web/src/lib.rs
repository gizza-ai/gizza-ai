//! Browser-facing wasm-bindgen wrapper for /tools/dca-calc/.
use gizza_ai_dca_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters and their values; visitors see labels. Longer names first.
const LABELS: [(&str, &str); 10] = [
    ("set duration_unit to purchases", "choose \"Purchases\" next to the duration"),
    ("Set duration_unit to purchases", "Choose \"Purchases\" next to the duration"),
    ("duration_unit", "\"Duration is in\""),
    ("annual_return", "\"Assumed return per year\""),
    ("cash_return", "\"Interest on waiting money\""),
    ("current_price", "\"Price now\""),
    ("amount_is total", "\"The total\""),
    ("amount_is", "\"This amount is\""),
    ("with frequency", "with \"How often\""),
    ("frequency:", "\"How often\":"),
];
/// Only at the start of a message.
const STARTS: [(&str, &str); 6] =
    [("prices", "Prices"), ("duration", "Duration"), ("amount ", "Amount "), ("amount:", "Amount:"), ("timing", "Timing"), ("show_table", "The table")];

fn labels(text: &str) -> String {
    let text = LABELS.iter().fold(text.to_string(), |t, (name, label)| t.replace(name, label));
    STARTS.iter().fold(text, |t, (name, label)| match t.strip_prefix(name) {
        Some(rest) => format!("{label}{rest}"),
        None => t.replace(&format!("\n- {name}"), &format!("\n- {label}")),
    })
}

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    amount: &str,
    amount_is: &str,
    frequency: &str,
    duration: &str,
    duration_unit: &str,
    annual_return: &str,
    timing: &str,
    return_type: &str,
    cash_return: &str,
    prices: &str,
    current_price: &str,
    show_table: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if amount.trim().is_empty() {
        return Ok(String::new());
    }
    let input = Input { amount, amount_is, frequency, duration, duration_unit, annual_return, return_type, timing, cash_return, prices, current_price, show_table };
    calculate(&input).map(|r| labels(r.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}
