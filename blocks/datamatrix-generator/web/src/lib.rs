//! Browser-facing wasm-bindgen wrapper for /tools/datamatrix-generator/.
use base64::{engine::general_purpose::STANDARD, Engine as _};
use gizza_ai_datamatrix_generator_core::{generate, Options, MAX_MODULE_SIZE, MAX_QUIET_ZONE};
use wasm_bindgen::prelude::*;

/// An empty field means the default. Text that is not a number becomes an error.
fn number(value: &str, default: u32, name: &str, range: &str) -> Result<u32, JsValue> {
    match value.trim() {
        "" => Ok(default),
        v => v.parse().map_err(|_| JsValue::from_str(&format!("{name} must be a whole number {range}."))),
    }
}

fn or(value: &str, default: String) -> String {
    if value.trim().is_empty() { default } else { value.to_string() }
}

/// Three lines or more: file name, data URL, report. custom.js shows them.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(
    data: &str,
    input_type: &str,
    size: &str,
    charset: &str,
    format: &str,
    module_size: &str,
    quiet_zone: &str,
    dark_color: &str,
    light_color: &str,
) -> Result<String, JsValue> {
    if data.is_empty() {
        return Ok(String::new());
    }
    let d = Options::default();
    let options = Options {
        input_type: or(input_type, d.input_type),
        charset: or(charset, d.charset),
        size: or(size, d.size),
        format: or(format, d.format),
        module_size: number(module_size, d.module_size, "Module size", &format!("from 1 to {MAX_MODULE_SIZE} pixels"))?,
        quiet_zone: number(quiet_zone, d.quiet_zone, "Quiet zone", &format!("from 0 to {MAX_QUIET_ZONE} modules"))?,
        dark_color: or(dark_color, d.dark_color),
        light_color: or(light_color, d.light_color),
    };
    let o = generate(data, &options).map_err(|e| JsValue::from_str(&e))?;
    Ok(format!("{}\ndata:{};base64,{}\n{}", o.filename, o.mime, STANDARD.encode(&o.image), o.report))
}
