//! Browser-facing wasm-bindgen wrapper for /tools/sample-size-calc/.
use gizza_ai_sample_size_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
const PHRASES: [(&str, &str); 14] = [
    ("set study to compare_percentages or compare_averages", "choose an A/B test in the first list"),
    ("set study to compare_percentages", "choose \"A/B test: two percentages\" in the first list"),
    ("set study to compare_averages", "choose \"A/B test: two averages\" in the first list"),
    ("set study to survey_percentage", "choose \"Survey: a percentage\" in the first list"),
    ("set study to survey_average", "choose \"Survey: an average\" in the first list"),
    ("for study survey_percentage", "for a survey of a percentage"),
    ("for study survey_average", "for a survey of an average"),
    ("for study compare_percentages", "for an A/B test"),
    ("for study compare_averages", "for an A/B test"),
    ("you want to detect as difference", "you want to detect"),
    ("or set difference_type", "or choose which of the two you mean in the list"),
    ("difference_type cannot be", "The difference cannot be"),
    ("but difference_type is", "but in the list you chose"),
    ("difference_type is", "The way the difference is written is"),
];
const LABELS: [(&str, &str); 6] = [
    ("expected_percentage", "Expected or current percentage"),
    ("standard_deviation", "Standard deviation"),
    ("margin_of_error", "Margin of error"),
    ("sample_size", "Number of people you have"),
    ("response_rate", "Response rate"),
    ("sides is", "One-sided is"),
];
/// Also ordinary words, so only at the start of a message or note.
const WORDS: [(&str, &str); 4] =
    [("difference", "Difference"), ("population", "Population"), ("confidence", "Confidence level"), ("power", "Power")];

fn labels(text: &str) -> String {
    let mut text = text.to_string();
    for (name, label) in PHRASES.iter().chain(&LABELS) {
        text = text.replace(name, label);
    }
    let lines = text.split('\n').map(|line| {
        let (dash, rest) = line.strip_prefix("- ").map_or(("", line), |r| ("- ", r));
        let named = WORDS.iter().find_map(|(name, label)| rest.strip_prefix(name).map(|r| format!("{dash}{label}{r}")));
        named.unwrap_or_else(|| line.to_string())
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(
    study: &str,
    expected_percentage: &str,
    standard_deviation: &str,
    margin_of_error: &str,
    difference: &str,
    difference_type: &str,
    sample_size: &str,
    population: &str,
    response_rate: &str,
    confidence: &str,
    power: &str,
    sides: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    let main = [expected_percentage, standard_deviation, margin_of_error, difference, sample_size, population, response_rate];
    if main.iter().all(|t| t.trim().is_empty()) {
        return Ok(String::new());
    }
    let input = Input {
        study, margin_of_error, sample_size, expected_percentage, standard_deviation, difference, difference_type,
        population, response_rate, confidence, power, sides,
    };
    calculate(&input).map(|r| labels(r.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}
