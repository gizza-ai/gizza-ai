//! Browser-facing wasm-bindgen wrapper for /tools/screen-size-calculator/.
use gizza_ai_screen_size_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(error: &str) -> String {
    let mut text = error.to_string();
    for (name, label) in [
        ("aspect_ratio_2", "\"Screen 2: aspect ratio\""),
        ("resolution_2", "\"Screen 2: resolution\""),
        ("diagonal_2", "\"Screen 2: diagonal\""),
        ("aspect_ratio", "\"Aspect ratio\""),
    ] {
        text = text.replace(name, label);
    }
    for (name, label) in [("diagonal: ", "Diagonal: "), ("width: ", "Width: "), ("height: ", "Height: "), ("resolution: ", "Resolution: "), ("width ", "Width "), ("height ", "Height ")] {
        if let Some(rest) = text.strip_prefix(name) {
            return format!("{label}{rest}");
        }
    }
    text
}

fn page(i: &Input) -> Result<String, String> {
    let all = [i.diagonal, i.width, i.height, i.diagonal_2, i.resolution, i.aspect_ratio_2, i.resolution_2];
    // Not filled in yet: show nothing instead of an error.
    if all.iter().all(|t| t.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(i).map(|o| o.report()).map_err(|e| labels(&e))
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(diagonal: &str, aspect_ratio: &str, resolution: &str, width: &str, height: &str, diagonal_2: &str, aspect_ratio_2: &str, resolution_2: &str) -> Result<String, JsValue> {
    page(&Input { diagonal, aspect_ratio, resolution, width, height, diagonal_2, aspect_ratio_2, resolution_2 }).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        assert_eq!(page(&Input { aspect_ratio: "16:9", ..Input::default() }), Ok(String::new()));
        let e = page(&Input { diagonal: "139", ..Input::default() }).unwrap_err();
        assert!(e.starts_with("Diagonal: 139 has no unit"), "{e}");
        let e = page(&Input { diagonal: "34 in", aspect_ratio: "21:9", diagonal_2: "27 in", ..Input::default() }).unwrap_err();
        assert!(e.ends_with("Give \"Screen 2: aspect ratio\", such as 16:9, or \"Screen 2: resolution\"."), "{e}");
    }
}
