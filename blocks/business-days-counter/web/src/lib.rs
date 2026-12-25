//! Browser-facing wasm-bindgen wrapper for /tools/business-days-counter/.
use chrono::NaiveDate;
use gizza_ai_business_days_counter_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(
    start_date: &str,
    end_date: &str,
    include_dates: &str,
    weekend_days: &str,
    custom_weekend: &str,
    holidays: &str,
) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if start_date.trim().is_empty() && end_date.trim().is_empty() {
        return Ok(String::new());
    }
    // The date on this device; JavaScript counts months from 0.
    let now = js_sys::Date::new_0();
    let today = NaiveDate::from_ymd_opt(now.get_full_year() as i32, now.get_month() + 1, now.get_date());
    calculate(&Input { start_date, end_date, include_dates, weekend_days, custom_weekend, holidays }, today)
        .map(|count| count.report())
        .map_err(|e| JsValue::from_str(&e))
}
