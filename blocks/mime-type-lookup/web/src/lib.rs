//! Browser-facing wasm-bindgen wrapper for /tools/mime-type-lookup/.
use gizza_ai_mime_type_lookup_core::{lookup, report};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(query: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if query.trim().is_empty() {
        return Ok(String::new());
    }
    lookup(query).map(|answers| report(&answers)).map_err(|e| JsValue::from_str(&e))
}
