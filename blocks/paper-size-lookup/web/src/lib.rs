//! Browser-facing wasm-bindgen wrapper for /tools/paper-size-lookup/.
use wasm_bindgen::prelude::*;

fn page(paper: &str, dpi: &str) -> Result<String, String> {
    // Not filled in yet: show nothing instead of an error.
    if paper.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_paper_size_lookup_core::lookup(paper, dpi).map(|r| r.report())
}

/// Both fields as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(paper: &str, dpi: &str) -> Result<String, JsValue> {
    page(paper, dpi).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_filled() {
        assert_eq!(page(" ", ""), Ok(String::new()));
        assert!(page("A4", "96").unwrap().contains("794 × 1123 px"));
        assert!(page("A4", "x").unwrap_err().starts_with("DPI: "));
    }
}
