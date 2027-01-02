//! Browser-facing wasm-bindgen wrapper for /tools/mulch-calculator/.
use gizza_ai_mulch_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    for (start, label) in [("bed: ", "Beds: "), ("bed is ", "Beds: this is "), ("depth: ", "Depth: "), ("depth is ", "Depth: this is "), ("bag_size: ", "Bag size: "), ("bag_size is ", "Bag size: this is "), ("price: ", "Price: "), ("price is ", "Price: this is "), ("density: ", "Density: "), ("density is ", "Density: this is ")] {
        if let Some(rest) = text.strip_prefix(start) {
            return format!("{label}{}", rest.replace("the field for it (depth)", "the Depth field").replace("its own field (depth)", "its own field"));
        }
    }
    text.to_string()
}

fn page(input: &Input) -> Result<String, String> {
    // Not filled in yet: show nothing instead of an error.
    if input.bed.trim().is_empty() && input.depth.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(input).map(|r| r.report().to_string()).map_err(|e| labels(&e))
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(bed: &str, depth: &str, bag_size: &str, price: &str, density: &str) -> Result<String, JsValue> {
    page(&Input { bed, depth, bag_size, price, density }).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        let base = Input { bed: "10 ft x 20 ft", depth: "3 in", ..Input::default() };
        assert_eq!(page(&Input::default()), Ok(String::new()));
        assert!(page(&base).unwrap().starts_with("1.85 cu yd, or 25 bags of 2 cu ft\n"));
        let long = "x".repeat(3000);
        for (input, start) in [
            (Input { bed: "", ..base }, "Beds: this is missing. Enter"),
            (Input { depth: "", ..base }, "Depth: this is missing. Enter"),
            (Input { bed: &long, ..base }, "Beds: this is too long."),
            (Input { bag_size: &long, ..base }, "Bag size: this is too long."),
            (Input { bag_size: "40 lb", ..base }, "Bag size: \"40 lb\" is a weight"),
            (Input { price: "4", ..base }, "Price: \"4\" does not say"),
            (Input { density: "4", ..base }, "Density: \"4\" has no unit"),
            (Input { bed: "10 ft x 20 ft x 3 in", ..base }, "Beds: \"10 ft x 20 ft x 3 in\" has 3 measurements, but a bed has 2. Enter the depth in the Depth field"),
            (Input { bed: "10 ft", ..base }, "Beds: \"10 ft\" is only one length."),
        ] {
            let text = page(&input).unwrap_err();
            assert!(text.starts_with(start) && !text.contains('_') && !text.contains("(depth)"), "{text}");
        }
    }
}
