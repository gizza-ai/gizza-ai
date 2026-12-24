//! Browser-facing wasm-bindgen wrapper for /tools/discord-timestamp/.
use wasm_bindgen::prelude::*;

/// The result as JSON; page/custom.js turns it into the table of codes.
#[wasm_bindgen]
pub fn run(datetime: &str, timezone: &str, style: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if datetime.trim().is_empty() {
        return Ok(String::new());
    }
    // The page has no std clock; js-sys reads the browser's.
    let now = (js_sys::Date::now() / 1000.0).floor() as i64;
    let stamp = gizza_ai_discord_timestamp_core::convert(datetime, timezone, style, now).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&stamp).map_err(|e| JsValue::from_str(&e.to_string()))
}
