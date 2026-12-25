//! Browser-facing wasm-bindgen wrapper for /tools/number-base-convert/.
use gizza_ai_number_base_convert_core::{convert, Input};
use wasm_bindgen::prelude::*;

/// Empty means the default. Text that is not a number is outside the range, which the core reports.
fn number(text: &str) -> Option<f64> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.parse().unwrap_or(f64::NAN))
}

fn on(text: &str) -> bool {
    matches!(text, "true" | "1" | "on" | "yes")
}

/// The fields in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(
    number_text: &str,
    from_base: &str,
    to_base: &str,
    fraction_digits: &str,
    twos_complement: &str,
    bits: &str,
    group_digits: &str,
    steps: &str,
) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if number_text.trim().is_empty() {
        return Ok(String::new());
    }
    convert(&Input {
        number: number_text,
        from_base,
        to_base,
        fraction_digits: number(fraction_digits),
        twos_complement,
        bits: number(bits),
        group_digits: on(group_digits),
        steps: on(steps),
    })
    .map(|c| c.report())
    .map_err(|e| JsValue::from_str(&e))
}
