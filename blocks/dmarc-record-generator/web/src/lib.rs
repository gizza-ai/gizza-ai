//! Browser-facing wasm-bindgen wrapper for /tools/dmarc-record-generator/. The result is JSON;
//! page/custom.js puts it on the page.
use gizza_ai_dmarc_record_generator_core::{generate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
const LABELS: [(&str, &str); 6] = [
    ("domain: ", "Domain: "),
    ("aggregate_reports: ", "Addresses for aggregate reports: "),
    ("failure_reports: ", "Addresses for failure reports: "),
    ("percentage: ", "Older pct tag: "),
    ("failure_options: ", "When to send failure reports: "),
    ("policy: ", "Policy: "),
];

fn labelled(message: &str) -> String {
    LABELS.iter().find_map(|(name, label)| message.strip_prefix(name).map(|rest| format!("{label}{rest}"))).unwrap_or_else(|| message.to_string())
}

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    domain: &str,
    policy: &str,
    aggregate_reports: &str,
    subdomain_policy: &str,
    nonexistent_subdomain_policy: &str,
    dkim_alignment: &str,
    spf_alignment: &str,
    failure_reports: &str,
    failure_options: &str,
    test_mode: &str,
    percentage: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if domain.trim().is_empty() {
        return Ok(String::new());
    }
    let input = Input { domain, policy, subdomain_policy, nonexistent_subdomain_policy, aggregate_reports, failure_reports, dkim_alignment, spf_alignment, failure_options, test_mode, percentage };
    let output = generate(&input).map_err(|e| JsValue::from_str(&labelled(&e)))?;
    serde_json::to_string(&output).map_err(|e| JsValue::from_str(&e.to_string()))
}
