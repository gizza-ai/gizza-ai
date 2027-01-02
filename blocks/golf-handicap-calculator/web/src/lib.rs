//! Browser-facing wasm-bindgen wrapper for /tools/golf-handicap-calculator/.
use wasm_bindgen::prelude::*;

fn page(rounds: &str, differentials: &str, order: &str) -> Result<String, String> {
    // Not filled in yet: show nothing instead of an error.
    if rounds.trim().is_empty() && differentials.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_golf_handicap_calculator_core::calculate(rounds, differentials, order).map(|o| o.report())
}

/// The messages name parameters; visitors see labels.
fn labels(error: String) -> String {
    let mut error = error;
    for (name, label) in [("rounds: ", ""), ("differentials: ", "Ready differentials: "), ("order: ", "")] {
        if let Some(rest) = error.strip_prefix(name) {
            error = format!("{label}{rest}");
            break;
        }
    }
    for (name, label) in [
        ("in the field differentials", "in the field \"Ready differentials\""),
        ("in the field rounds", "in the field \"Rounds\""),
        ("Set the order to oldest-first or newest-first", "Choose \"Oldest round first\" or \"Newest round first\""),
    ] {
        error = error.replace(name, label);
    }
    error
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(rounds: &str, differentials: &str, order: &str) -> Result<String, JsValue> {
    page(rounds, differentials, order).map_err(|e| JsValue::from_str(&labels(e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        assert_eq!(page(" ", "", "not-given"), Ok(String::new()));
        assert!(page("", "11.9, 14.2, 9.8", "").unwrap().starts_with("Handicap Index: 7.8\n"));
        assert!(labels(page("", &"1 ".repeat(21), "").unwrap_err()).contains("Choose \"Oldest round first\""));
        assert!(labels(page("11.9, 14.2, 9.8", "", "").unwrap_err()).ends_with("in the field \"Ready differentials\"."));
        assert!(labels(page("", "11,9", "").unwrap_err()).starts_with("Ready differentials: In"));
    }
}
