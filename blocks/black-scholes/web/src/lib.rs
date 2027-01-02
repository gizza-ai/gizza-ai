//! Browser-facing wasm-bindgen wrapper for /tools/black-scholes/.
use gizza_ai_black_scholes_core::{calculate, Input, Names};
use wasm_bindgen::prelude::*;

const LABELS: Names = [
    "Asset price", "Strike price", "Time to expiry", "\"Time is in\"", "\"Days are\"", "Interest rate", "Dividend yield", "Volatility", "Market price", "\"The market price is for a\"",
];

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    spot: &str,
    strike: &str,
    time: &str,
    time_unit: &str,
    rate: &str,
    volatility: &str,
    market_price: &str,
    option_type: &str,
    dividend_yield: &str,
    day_count: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if [spot, strike].iter().any(|v| v.trim().is_empty()) {
        return Ok(String::new());
    }
    let input = Input { spot, strike, time, time_unit, day_count, rate, dividend_yield, volatility, market_price, option_type };
    calculate(&input, &LABELS).map(|q| q.report()).map_err(|e| JsValue::from_str(&e))
}
