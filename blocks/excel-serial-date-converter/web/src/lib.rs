//! Browser-facing wasm-bindgen wrapper for /tools/excel-serial-date-converter/.
use gizza_ai_excel_serial_date_converter_core::{convert, report, Options};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(input: &str, date_system: &str, date_order: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let run = || {
        let options = Options::new(date_system, date_order)?;
        Ok(report(&convert(input, options)?, options))
    };
    run().map_err(|e: String| JsValue::from_str(&e))
}
