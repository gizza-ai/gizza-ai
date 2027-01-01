//! Browser-facing wasm-bindgen wrapper for /tools/semver-range-parser/.
use gizza_ai_semver_range_parser_core::{analyze, Input};
use wasm_bindgen::prelude::*;

/// The messages start with the name of a parameter; visitors see labels.
const LABELS: [(&str, &str); 4] = [
    ("range: ", "Version range: "),
    ("versions: ", "Versions: "),
    ("dialect: ", "Dialect: "),
    ("include_prerelease: ", "Include prereleases: "),
];

fn labels(text: &str) -> String {
    let named = LABELS.iter().find_map(|(name, label)| text.strip_prefix(name).map(|rest| format!("{label}{rest}")));
    named.unwrap_or_else(|| text.to_string())
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(range: &str, versions: &str, dialect: &str, include_prerelease: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing. An empty range with versions is a real range (*).
    if range.trim().is_empty() && versions.trim().is_empty() {
        return Ok(String::new());
    }
    let include_prerelease = matches!(include_prerelease, "true" | "1" | "on" | "yes");
    analyze(&Input { range, versions, dialect, include_prerelease })
        .map(|a| a.report().replace("Turn on include_prerelease to", "Tick \"Include prereleases\" to"))
        .map_err(|e| JsValue::from_str(&labels(&e)))
}
