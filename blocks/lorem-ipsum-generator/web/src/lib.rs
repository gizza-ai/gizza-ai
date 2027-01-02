//! Browser-facing wasm-bindgen wrapper for /tools/lorem-ipsum-generator/.
use gizza_ai_lorem_ipsum_generator_core::{generate, whole_number, Generated, DEFAULT_SEED};
use wasm_bindgen::prelude::*;

fn from_fields(count: &str, unit: &str, start: &str, format: &str, seed: &str) -> Result<Generated, String> {
    let count = whole_number("count", count)?;
    let seed = if seed.trim().is_empty() { DEFAULT_SEED } else { whole_number("seed", seed)? };
    generate(count, unit, start, format, seed)
}

/// The text alone, so that Copy and Download give nothing else.
#[wasm_bindgen]
pub fn run(count: &str, unit: &str, start: &str, format: &str, seed: &str) -> Result<String, JsValue> {
    from_fields(count, unit, start, format, seed).map(|g| g.text).map_err(|e| JsValue::from_str(&e))
}

/// The counts and the notes for the same fields, one per line. Empty if they give an error.
#[wasm_bindgen]
pub fn about(count: &str, unit: &str, start: &str, format: &str, seed: &str) -> String {
    let Ok(g) = from_fields(count, unit, start, format, seed) else { return String::new() };
    let c = g.counts;
    let some = |n: usize, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
    let mut lines = vec![format!(
        "{}, {}, {}, {} ({} without spaces)",
        some(c.paragraphs, "paragraph"),
        some(c.sentences, "sentence"),
        some(c.words, "word"),
        some(c.characters, "character"),
        c.characters_without_spaces
    )];
    lines.extend(g.notes);
    lines.join("\n")
}
