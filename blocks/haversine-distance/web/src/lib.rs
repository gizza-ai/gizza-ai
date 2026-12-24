//! Browser-facing wasm-bindgen wrapper for /tools/haversine-distance/.
use gizza_ai_haversine_distance_core::{calculate, radius, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(from: &str, to: &str, unit: &str, radius_km: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if from.trim().is_empty() || to.trim().is_empty() {
        return Ok(String::new());
    }
    radius(radius_km).and_then(|radius_km| calculate(&Input { from, to, unit, radius_km })).map(|r| r.report()).map_err(|e| JsValue::from_str(&e))
}
