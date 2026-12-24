//! Browser-facing wasm-bindgen wrapper for /tools/calendar-link-generate/.
use gizza_ai_calendar_link_generate_core::{generate, Input, Links};
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// What page/custom.js draws.
#[derive(Serialize)]
struct Shown<'a> {
    when: &'a str,
    notes: &'a [String],
    links: Vec<Link<'a>>,
    html: String,
}

#[derive(Serialize)]
struct Link<'a> {
    name: &'a str,
    url: &'a str,
}

fn shown(links: &Links) -> Shown<'_> {
    Shown {
        when: &links.when,
        notes: &links.notes,
        links: links.named().into_iter().map(|(name, url)| Link { name, url }).collect(),
        html: links.html(),
    }
}

/// Every field as text, in the order of page/meta.toml. JSON, or nothing while the form is
/// not filled in.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(title: &str, start: &str, end: &str, duration_minutes: &str, all_day: &str, timezone: &str, location: &str, description: &str) -> Result<String, JsValue> {
    if title.trim().is_empty() || start.trim().is_empty() {
        return Ok(String::new());
    }
    let all_day = matches!(all_day, "true" | "1" | "on" | "yes");
    let input = Input { title, start, end, duration_minutes, all_day, timezone, location, description };
    let links = generate(&input).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&shown(&links)).map_err(|e| JsValue::from_str(&e.to_string()))
}
