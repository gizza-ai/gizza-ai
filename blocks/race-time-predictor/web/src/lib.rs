//! Browser-facing wasm-bindgen wrapper for /tools/race-time-predictor/.
use gizza_ai_race_time_predictor_core::{exponent as read_exponent, predict, EXPONENT};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    let text = text.replace("The finish time goes in time.", "The finish time has its own field.");
    for (name, label) in [("distance: ", "Race distance: "), ("time: ", "Finish time: "), ("target: ", "Other distance: "), ("exponent: ", "Riegel exponent: ")] {
        if let Some(rest) = text.strip_prefix(name) {
            return format!("{label}{rest}");
        }
    }
    text
}

/// The fields in the order of page/meta.toml. The exponent arrives as a number, or as
/// text if it is empty or not a number.
#[wasm_bindgen]
pub fn run(distance: &str, time: &str, target: &str, exponent: JsValue) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if distance.trim().is_empty() && time.trim().is_empty() {
        return Ok(String::new());
    }
    let exponent = match (exponent.as_f64(), exponent.as_string()) {
        (Some(n), _) => Ok(n),
        (None, Some(text)) => read_exponent(&text),
        _ => Ok(EXPONENT),
    };
    exponent
        .and_then(|k| predict(distance, time, target, k))
        .map(|mut a| {
            a.notes = a.notes.iter().map(|n| labels(n)).collect();
            a.report()
        })
        .map_err(|e| JsValue::from_str(&labels(&e)))
}
