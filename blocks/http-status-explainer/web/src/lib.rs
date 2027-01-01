//! Browser-facing wasm-bindgen wrapper for /tools/http-status-explainer/.
use gizza_ai_http_status_explainer_core::{lookup, report};
use wasm_bindgen::prelude::*;

/// An empty field lists all codes.
#[wasm_bindgen]
pub fn run(query: &str) -> Result<String, JsValue> {
    lookup(query).map(|reply| report(&reply)).map_err(|e| JsValue::from_str(&e))
}
