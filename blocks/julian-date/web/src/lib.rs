//! Browser-facing wasm-bindgen wrapper for /tools/julian-date/.
use gizza_ai_julian_date_core::{convert, report, Options};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(input: &str, number_type: &str, calendar: &str, date_order: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let run = || {
        let options = Options::new(number_type, calendar, date_order)?;
        // The page has no std clock; js-sys reads the browser's.
        Ok(report(&convert(input, options, Some(js_sys::Date::now() as i64))?))
    };
    run().map_err(|e: String| JsValue::from_str(&e))
}
