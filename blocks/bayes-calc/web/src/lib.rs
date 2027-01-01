//! Browser-facing wasm-bindgen wrapper for /tools/bayes-calc/.
use gizza_ai_bayes_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    let mut text = text.to_string();
    for (name, label) in [
        ("Or set normalize to true to scale them to 100%.", "Or tick \"Scale the priors\"."),
        ("false_positive_rate", "false positive rate"),
        ("likelihood_ratio", "likelihood ratio"),
    ] {
        text = text.replace(name, label);
    }
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => text,
    }
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(prior: &str, sensitivity: &str, specificity: &str, false_positive_rate: &str, results: &str, likelihood_ratio: &str, hypotheses: &str, normalize: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if [prior, sensitivity, specificity, false_positive_rate, results, likelihood_ratio, hypotheses].iter().all(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    let normalize = matches!(normalize, "true" | "1" | "on" | "yes");
    calculate(&Input { prior, sensitivity, specificity, false_positive_rate, results, likelihood_ratio, hypotheses, normalize }).map(|a| a.report()).map_err(|e| JsValue::from_str(&labels(&e)))
}
