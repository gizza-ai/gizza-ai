//! Browser-facing wasm-bindgen wrapper for /tools/ab-test-significance/.
use gizza_ai_ab_test_significance_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages start with the name of a parameter; visitors see labels.
const LABELS: [(&str, &str); 5] = [
    ("groups: ", "Groups: "),
    ("control: ", "Control: "),
    ("confidence: ", "Confidence level: "),
    ("sides: ", "Question: "),
    ("planned_split: ", "Planned traffic split: "),
];

fn labels(text: &str) -> String {
    let text = text.replace("enter it as planned_split", "enter it under \"Planned traffic split\"");
    let lines = text.split('\n').map(|line| {
        let (dash, rest) = line.strip_prefix("- ").map_or(("", line), |r| ("- ", r));
        let named = LABELS.iter().find_map(|(name, label)| rest.strip_prefix(name).map(|r| format!("{dash}{label}{r}")));
        named.unwrap_or_else(|| line.to_string())
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(groups: &str, control: &str, confidence: &str, sides: &str, correction: &str, planned_split: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if groups.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&Input { groups, control, confidence, sides, correction, planned_split })
        .map(|r| labels(r.report()))
        .map_err(|e| JsValue::from_str(&labels(&e)))
}
