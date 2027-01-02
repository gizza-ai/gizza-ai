//! Browser-facing wasm-bindgen wrapper for /tools/betting-odds-parser/.
use gizza_ai_betting_odds_parser_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters and their values; visitors see labels.
const LABELS: [(&str, &str); 13] = [
    ("set odds_format to auto or american", "choose Automatic or American"),
    ("Set odds_format to american", "Choose American"),
    ("set odds_format to hong_kong", "choose Hong Kong"),
    ("set odds_format to indonesian", "choose Indonesian"),
    ("set odds_format to decimal", "choose Decimal"),
    ("Set odds_format to hong_kong, malay or probability", "Choose Hong Kong, Malay or Probability"),
    ("set odds_format (", "choose its form ("),
    ("odds_format is hong_kong", "Hong Kong is chosen"),
    ("odds_format is ", "the chosen form is "),
    ("set mode to convert", "choose \"Convert each value\""),
    ("odds is missing", "No odds were entered"),
    ("odds, value ", "Value "),
    ("odds_format", "the form"),
];

fn labels(text: &str) -> String {
    let text = LABELS.iter().fold(text.to_string(), |t, (name, label)| t.replace(name, label));
    for (name, label) in [("odds: ", "Odds: "), ("stake: ", "Stake: ")] {
        if let Some(rest) = text.strip_prefix(name) {
            return format!("{label}{rest}");
        }
    }
    text.replace("\n- stake: ", "\n- Stake: ")
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(odds: &str, odds_format: &str, mode: &str, stake: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if odds.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&Input { odds, odds_format, mode, stake }).map(|r| labels(&r.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}
