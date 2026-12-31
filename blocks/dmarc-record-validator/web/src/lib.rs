//! Browser-facing wasm-bindgen wrapper for /tools/dmarc-record-validator/.
use gizza_ai_dmarc_record_validator_core::check;
use wasm_bindgen::prelude::*;

/// Both fields as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(record: &str, domain: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if record.trim().is_empty() {
        return Ok(String::new());
    }
    check(record, domain).map(|r| r.text()).map_err(|e| JsValue::from_str(&e))
}
