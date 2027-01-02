//! Browser-facing wasm-bindgen wrapper for /tools/cidr-merge/.
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// What page/custom.js draws: the list on its own, so that it can be copied without the remarks.
#[derive(Serialize)]
struct Page {
    summary: String,
    list: String,
    details: String,
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(networks: &str, subtract: &str, format: &str, show_supernet: &str) -> Result<String, JsValue> {
    if networks.trim().is_empty() {
        // Not filled in yet: no error.
        return Ok(String::new());
    }
    let mut o = gizza_ai_cidr_merge_core::calculate(networks, subtract, format, show_supernet.trim() == "true").map_err(|e| JsValue::from_str(&e))?;
    let page = Page { details: o.details(), list: std::mem::take(&mut o.list).join("\n"), summary: o.text };
    serde_json::to_string(&page).map_err(|e| JsValue::from_str(&e.to_string()))
}
