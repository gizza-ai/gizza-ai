//! Browser-facing wasm-bindgen wrapper for /tools/macro-calculator/.
use gizza_ai_macro_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

fn page(mut i: Input) -> Result<String, String> {
    // page/custom.js hides the fields that a mode does not use; what is left in them does not count.
    match i.mode {
        "body-weight" => (i.carbs, i.alcohol) = ("", ""),
        "grams" => (i.calories, i.weight) = ("", ""),
        _ => (i.weight, i.alcohol) = ("", ""),
    }
    // Not filled in yet: show nothing instead of an error.
    if [i.calories, i.weight, i.carbs, i.protein, i.fat, i.alcohol].iter().all(|v| v.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&i).map(|a| a.report())
}

/// The messages name parameters and modes; visitors see labels.
fn labels(error: String) -> String {
    let mut error = error;
    for (name, label) in [("calories: ", "Calories: "), ("weight: ", "Body weight: "), ("carbs: ", "Carbohydrate: "), ("protein: ", "Protein: "), ("fat: ", "Fat: "), ("alcohol: ", "Alcohol: "), ("meals: ", "Meals: ")] {
        if let Some(rest) = error.strip_prefix(name) {
            error = format!("{label}{rest}");
            break;
        }
    }
    for (mode, label) in [
        ("se mode \"percentages\"", "se \"Grams from calories and percentages\""),
        ("se mode \"body-weight\"", "se \"Grams from calories and body weight\""),
        ("se mode \"grams\"", "se \"Calories from grams\""),
    ] {
        error = error.replace(mode, label);
    }
    error
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(mode: &str, calories: &str, weight: &str, carbs: &str, protein: &str, fat: &str, alcohol: &str, meals: &str) -> Result<String, JsValue> {
    page(Input { mode, calories, carbs, protein, fat, alcohol, weight, meals }).map_err(|e| JsValue::from_str(&labels(e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        let empty = Input { mode: "percentages", weight: "80 kg", meals: "3", ..Default::default() };
        assert_eq!(page(empty), Ok(String::new()));
        let i = Input { calories: "2000", carbs: "40", protein: "30", fat: "30", ..empty };
        assert!(page(i).unwrap().starts_with("2,000 kcal a day: 200 g carbohydrate"));
        let e = labels(page(Input { protein: "2 g/kg", ..i }).unwrap_err());
        assert!(e.starts_with("Protein: \"2 g/kg\"") && e.contains("Use \"Grams from calories and body weight\" for that"), "{e}");
    }
}
