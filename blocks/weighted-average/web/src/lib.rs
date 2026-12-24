//! Browser-facing wasm-bindgen wrapper for /tools/weighted-average/.
use gizza_ai_weighted_average_core::{report, weighted_average, Options};
use wasm_bindgen::prelude::*;

/// `decimals` arrives as a number, or as text the page could not read as one; a blank
/// field is "" and means automatic. A plain f64 would turn "" into 0.
#[wasm_bindgen]
pub fn run(data: &str, order: &str, comma: &str, decimals: JsValue) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if data.trim().is_empty() {
        return Ok(String::new());
    }
    let decimals = match (decimals.as_f64(), decimals.as_string()) {
        (Some(n), _) => Some(n),
        (None, Some(s)) if !s.trim().is_empty() => Some(s.trim().parse().unwrap_or(f64::NAN)),
        _ => None,
    };
    Options::new(order, comma, decimals)
        .and_then(|options| weighted_average(data, options))
        .map(|a| report(&a))
        .map_err(|e| JsValue::from_str(&e))
}
