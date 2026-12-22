//! Browser-facing wasm-bindgen wrapper for /tools/confidence-interval-calculator/.
//! The page passes every field as a string, in the order of page/meta.toml.
use gizza_ai_confidence_interval_calculator_core::{calculate, report, Input};
use wasm_bindgen::prelude::*;

fn number(name: &str, text: &str) -> Result<Option<f64>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    text.parse().map(Some).map_err(|_| format!("{name} must be a plain number, such as 12.5."))
}

#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(
    data: &str,
    kind: &str,
    n: &str,
    mean: &str,
    sd: &str,
    population_sd: &str,
    successes: &str,
    percent: &str,
    confidence: &str,
    side: &str,
    proportion_method: &str,
    decimals: &str,
) -> Result<String, JsValue> {
    let run = || {
        calculate(&Input {
            kind: kind.into(),
            data: data.into(),
            n: number("n", n)?,
            mean: number("mean", mean)?,
            sd: number("sd", sd)?,
            population_sd: number("population_sd", population_sd)?,
            successes: number("successes", successes)?,
            percent: number("percent", percent)?,
            confidence: number("confidence", confidence)?,
            side: side.into(),
            proportion_method: proportion_method.into(),
            decimals: number("decimals", decimals)?,
        })
    };
    run().map(|r| report(&r)).map_err(|e: String| JsValue::from_str(&e))
}
