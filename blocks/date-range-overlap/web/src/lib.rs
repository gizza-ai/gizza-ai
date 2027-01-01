//! Browser-facing wasm-bindgen wrapper for /tools/date-range-overlap/.
use gizza_ai_date_range_overlap_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(ranges: &str, end: &str, date_order: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if ranges.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&Input { ranges, end, date_order }).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
