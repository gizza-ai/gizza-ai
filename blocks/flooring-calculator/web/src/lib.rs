//! Browser-facing wasm-bindgen wrapper for /tools/flooring-calculator/.
use gizza_ai_flooring_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    let mut text = text.to_string();
    for (start, label) in [("room: ", "Room: "), ("room is missing", "Room is missing"), ("minus: ", "Parts to leave out: "), ("price: ", "Price: ")] {
        if let Some(rest) = text.strip_prefix(start) {
            text = format!("{label}{rest}");
        }
    }
    for (name, label) in [
        ("tile_size: ", "Tile or plank size: "),
        ("waste_percent: ", "Waste: "),
        ("pieces_per_box: ", "Pieces per box: "),
        ("box_coverage: ", "Area per box: "),
        ("areas to leave out in minus", "areas to leave out in the field for that"),
        ("sizes and units in minus", "sizes and units of the parts to leave out"),
        ("this tile_size", "this tile size"),
        ("times tile_size", "times the tile size"),
        ("tile_size", "the tile size"),
        ("pieces_per_box", "the pieces per box"),
        ("box_coverage", "the area per box"),
    ] {
        text = text.replace(name, label);
    }
    text
}

fn page(input: &Input) -> Result<String, String> {
    // Not filled in yet: show nothing instead of an error.
    if input.room.trim().is_empty() {
        return Ok(String::new());
    }
    match calculate(input) {
        Ok(r) => Ok(r.report().lines().map(labels_of_note).collect::<Vec<_>>().join("\n")),
        Err(e) => Err(labels(&e)),
    }
}

fn labels_of_note(line: &str) -> String {
    line.strip_prefix("- ").map_or_else(|| line.to_string(), |note| format!("- {}", labels(note)))
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(room: &str, minus: &str, tile_size: &str, waste_percent: &str, pieces_per_box: &str, box_coverage: &str, price: &str) -> Result<String, JsValue> {
    page(&Input { room, minus, tile_size, waste_percent, pieces_per_box, box_coverage, price }).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        let empty = Input::default();
        let base = Input { room: "12 ft x 15 ft", ..empty };
        assert_eq!(page(&empty), Ok(String::new()));
        assert!(page(&Input { box_coverage: "22.5 sq ft", ..base }).unwrap().starts_with("Buy 9 boxes\n\nFloor: 180 sq ft (16.72 m²)\n"));
        for input in [
            base,
            Input { tile_size: "12 x 24", ..base },
            Input { tile_size: "2 sq ft", ..base },
            Input { pieces_per_box: "8", ..base },
            Input { pieces_per_box: "16 sq ft", ..base },
            Input { waste_percent: "x", ..base },
            Input { box_coverage: "15.5 sq ft", tile_size: "12 x 24 in", ..base },
            Input { box_coverage: "15.5 sq ft", tile_size: "12 x 24 in", pieces_per_box: "8", ..base },
            Input { price: "5 per box", ..base },
            Input { minus: "100 sq ft", ..base },
            Input { minus: "200 sq ft", ..base },
            Input { room: "12 ft 3 ft", ..base },
        ] {
            let text = page(&input).unwrap_or_else(|e| e);
            assert!(!text.contains('_') && !text.contains("minus:") && !text.contains("in minus") && !text.starts_with("room"), "{text}");
        }
    }
}
