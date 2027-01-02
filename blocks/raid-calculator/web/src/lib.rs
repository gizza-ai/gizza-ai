//! Browser-facing wasm-bindgen wrapper for /tools/raid-calculator/.
use gizza_ai_raid_calculator_core::{calculate, read_groups};
use wasm_bindgen::prelude::*;

fn page(disks: &str, level: &str, groups: &str) -> Result<String, String> {
    // Not filled in yet: show nothing instead of an error.
    if disks.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(level, disks, read_groups(groups)?).map(|a| a.report())
}

/// The messages name parameters; visitors see labels.
fn labels(error: String) -> String {
    for (name, label) in [("disks: ", "Disks: "), ("level: ", "RAID level: "), ("groups: ", "Number of groups: ")] {
        if let Some(rest) = error.strip_prefix(name) {
            return format!("{label}{rest}");
        }
    }
    error
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(disks: &str, level: &str, groups: &str) -> Result<String, JsValue> {
    page(disks, level, groups).map_err(|e| JsValue::from_str(&labels(e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        assert_eq!(page(" ", "6", ""), Ok(String::new()));
        assert!(page("6x4TB", "6", "").unwrap().starts_with("Usable capacity: 16 TB = 14.55 TiB\n"));
        assert!(labels(page("6x4", "6", "").unwrap_err()).starts_with("Disks: \"6x4\" has no unit"));
        assert!(labels(page("6x4TB", "50", "2.5").unwrap_err()).starts_with("Number of groups: \"2.5\""));
    }
}
