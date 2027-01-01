//! Browser-facing wasm-bindgen wrapper for /tools/tvm-calculator/.
use gizza_ai_tvm_calculator_core::{calculate, missing, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
const LABELS: [(&str, &str); 9] = [
    (" (present_value)", ""),
    (" (payment)", ""),
    (" (future_value)", ""),
    (" (rate)", ""),
    (" (periods)", ""),
    ("payments_per_year", "\"Payments per year\""),
    ("compounds_per_year", "\"Interest is added\""),
    ("solve_for", "\"Calculate\""),
    ("Solve for periods", "Calculate N"),
];

fn labels(text: &str) -> String {
    LABELS.iter().fold(text.to_string(), |t, (name, label)| t.replace(name, label))
}

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    solve_for: &str,
    mode: &str,
    periods: &str,
    rate: &str,
    present_value: &str,
    payment: &str,
    future_value: &str,
    payments_per_year: &str,
    timing: &str,
    compounds_per_year: &str,
) -> Result<String, JsValue> {
    let input = Input { solve_for, mode, periods, rate, present_value, payment, future_value, payments_per_year, timing, compounds_per_year };
    // Not filled in yet: a hint instead of an error.
    if let Some(hint) = missing(&input) {
        return Ok(hint);
    }
    calculate(&input).map(|s| labels(s.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}
