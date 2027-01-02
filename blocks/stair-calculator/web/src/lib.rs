//! Browser-facing wasm-bindgen wrapper for /tools/stair-calculator/.
use gizza_ai_stair_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    let mut text = text.replace("max_riser", "Maximum riser").replace("min_going", "Minimum going").replace("add Maximum riser or risers, and going or run", "fill in the maximum riser or the number of risers, and the going or the available run").replace("risers = 2", "2 as the number of risers");
    for (name, label) in [("rise", "Total rise"), ("risers", "Number of risers"), ("going", "Going"), ("run", "Available run")] {
        for start in ["", "- "] {
            for end in [": ", " is empty"] {
                let (from, to) = (format!("\n{start}{name}{end}"), format!("\n{start}{label}{end}"));
                text = format!("\n{text}").replace(&from, &to)[1..].to_string();
            }
        }
    }
    text
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(rise: &str, max_riser: &str, risers: &str, going: &str, run: &str, min_going: &str, top_step: &str, units: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if rise.trim().is_empty() {
        return Ok(String::new());
    }
    let input = Input { rise, max_riser, risers, going, run, min_going, top_step, units };
    calculate(&input).map(|s| labels(s.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_use_labels() {
        assert_eq!(labels("max_riser: 1 m is"), "Maximum riser: 1 m is");
        assert_eq!(labels("Notes\n- rise: read\n- risers: x"), "Notes\n- Total rise: read\n- Number of risers: x");
        assert_eq!(labels("Total rise: 2700 mm\nRisers: 15"), "Total rise: 2700 mm\nRisers: 15");
    }
}
