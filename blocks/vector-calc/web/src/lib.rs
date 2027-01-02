//! Browser-facing wasm-bindgen wrapper for /tools/vector-calc/.
use gizza_ai_vector_calc_core as core;
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(error: &str) -> String {
    for (name, label) in [("a", "Vector a"), ("b", "Vector b"), ("c", "Vector c"), ("scalar", "Scalar"), ("operation", "Operation")] {
        if let Some(rest) = error.strip_prefix(name).filter(|r| r.starts_with(':')) {
            return format!("{label}{rest}");
        }
    }
    error.to_string()
}

fn page(a: &str, b: &str, operation: &str, c: &str, scalar: &str) -> Result<String, String> {
    // Nothing filled in yet is not an error.
    if [a, b, c].iter().all(|t| t.trim().is_empty()) {
        return Ok(String::new());
    }
    core::run(operation, a, b, c, scalar).map(|r| r.text()).map_err(|e| labels(&e))
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(a: &str, b: &str, operation: &str, c: &str, scalar: &str) -> Result<String, JsValue> {
    page(a, b, operation, c, scalar).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        assert_eq!(page("", " ", "dot", "", ""), Ok(String::new()));
        assert!(page("1 2", "", "dot", "", "").unwrap_err().starts_with("Vector b: Enter a vector"));
        assert!(page("1 2", "", "scale", "", "").unwrap_err().starts_with("Scalar: Enter the number"));
        assert!(page("1 2", "3 4", "dot", "", "").unwrap().contains("a · b = 11"));
    }
}
