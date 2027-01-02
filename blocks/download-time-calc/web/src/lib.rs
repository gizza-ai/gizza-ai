//! Browser-facing wasm-bindgen wrapper for /tools/download-time-calc/.
use gizza_ai_download_time_calc_core::answer_for;
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(error: &str) -> String {
    for (name, label) in [("size", "Size"), ("speed", "Speed"), ("time", "Time")] {
        if let Some(rest) = error.strip_prefix(name).filter(|r| r.starts_with(':')) {
            return format!("{label}{rest}");
        }
    }
    error.to_string()
}

fn page(size: &str, speed: &str, time: &str) -> Result<String, String> {
    // Not filled in yet: say what is missing instead of an error.
    match [size, speed, time].map(|t| !t.trim().is_empty()) {
        [false, false, false] => Ok(String::new()),
        [false, true, false] | [false, false, true] => Ok("Fill in one more field. The one that stays empty is calculated.".into()),
        _ => answer_for(size, speed, time).map(|o| o.report()).map_err(|e| labels(&e)),
    }
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(size: &str, speed: &str, time: &str) -> Result<String, JsValue> {
    page(size, speed, time).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        assert_eq!(page("", " ", ""), Ok(String::new()));
        assert!(page("", "50 MB/s", "").unwrap().starts_with("Fill in one more field"));
        assert!(page("50", "1 Mbit/s", "").unwrap_err().starts_with("Size: \"50\" has no unit"));
        assert!(page("1 B", "1 B/s", "1").unwrap_err().starts_with("Time: \"1\" has no unit"));
    }
}
