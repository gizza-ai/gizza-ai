//! Browser-facing wasm-bindgen wrapper for /tools/pregnancy-due-date/.
use gizza_ai_pregnancy_due_date_core::{calculate, Day, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(date: &str, method: &str, cycle_length: &str, as_of: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if date.trim().is_empty() {
        return Ok(String::new());
    }
    // The page fills in today, so a blank field was cleared, or the link had a date
    // that the date picker does not take. Using today then would be a silent guess.
    if as_of.trim().is_empty() {
        return Err(JsValue::from_str("Choose the date for the gestational age, or press Reset for today. In a link, write as_of as YYYY-MM-DD, such as 2026-12-24."));
    }
    // The page has no std clock; js-sys reads the browser's, in local time.
    let now = js_sys::Date::new_0();
    let today = Day::new(now.get_full_year().into(), i64::from(now.get_month()) + 1, now.get_date().into())
        .ok_or_else(|| JsValue::from_str("The clock of this device cannot be read."))?;
    calculate(&Input { date, method, cycle_length, as_of }, today).map(|e| e.report(today)).map_err(|e| JsValue::from_str(&e))
}
