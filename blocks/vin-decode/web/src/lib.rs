//! Browser-facing wasm-bindgen wrapper for /tools/vin-decode/. One field: vin.
use gizza_ai_vin_decode_core::{decode, report, year_from_unix};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(vin: &str) -> Result<String, JsValue> {
    let year = year_from_unix((js_sys::Date::now() / 1000.0) as u64);
    decode(vin, year).map(|d| report(&d)).map_err(|e| JsValue::from_str(&e))
}
