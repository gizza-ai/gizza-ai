//! Browser-facing wasm-bindgen wrapper for /tools/mailto-link-generate/.
use gizza_ai_mailto_link_generate_core::{generate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml. JSON for page/custom.js, or nothing
/// while the form is empty.
#[wasm_bindgen]
pub fn run(to: &str, cc: &str, bcc: &str, subject: &str, body: &str, link_text: &str) -> Result<String, JsValue> {
    if [to, cc, bcc, subject, body].iter().all(|text| text.trim().is_empty()) {
        return Ok(String::new());
    }
    let link = generate(&Input { to, cc, bcc, subject, body, link_text }).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&link).map_err(|e| JsValue::from_str(&e.to_string()))
}
