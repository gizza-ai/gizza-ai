//! Browser-facing wasm-bindgen wrapper for /tools/spf-record-validator/.
use gizza_ai_spf_record_validator_core::check;
use wasm_bindgen::prelude::*;

/// Both fields as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(record: &str, included_records: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if record.trim().is_empty() {
        return Ok(String::new());
    }
    check(record, included_records).map(|r| r.text()).map_err(|e| JsValue::from_str(&e))
}
