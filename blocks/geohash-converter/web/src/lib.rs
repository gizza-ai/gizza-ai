//! Browser-facing wasm-bindgen wrapper for /tools/geohash-converter/.
use gizza_ai_geohash_converter_core::{convert, Input};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(locations: &str, precision: &str, order: &str, related: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if locations.trim().is_empty() {
        return Ok(String::new());
    }
    convert(&Input { locations, precision, order, related }).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
