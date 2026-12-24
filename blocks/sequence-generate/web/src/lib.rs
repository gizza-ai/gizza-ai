//! Browser-facing wasm-bindgen wrapper for /tools/sequence-generate/.
use gizza_ai_sequence_generate_core::{generate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    [
        ("first_term", "\"First term\""),
        ("start_index", "\"Start at term number\""),
        (" an up_to", " a \"Stop at this value\""),
        ("up_to", "\"Stop at this value\""),
        ("use count", "use \"How many terms\""),
        ("Use count", "Use \"How many terms\""),
        ("set count", "set \"How many terms\""),
        ("count must", "\"How many terms\" must"),
        ("count = ", ""),
        ("change type", "choose another sequence"),
    ]
    .iter()
    .fold(text.to_string(), |s, (name, label)| s.replace(name, label))
}

/// A number, or text the page could not read as one; blank means the default.
fn number(value: &JsValue) -> Option<f64> {
    match (value.as_f64(), value.as_string()) {
        (Some(n), _) => Some(n),
        (None, Some(s)) if !s.trim().is_empty() => Some(s.trim().parse().unwrap_or(f64::NAN)),
        _ => None,
    }
}

fn text(value: &JsValue) -> String {
    value.as_string().or_else(|| value.as_f64().map(|n| n.to_string())).unwrap_or_default()
}

/// In the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(
    kind: &str,
    first_term: JsValue,
    difference: JsValue,
    ratio: JsValue,
    count: JsValue,
    up_to: JsValue,
    start_index: JsValue,
    separator: &str,
) -> Result<String, JsValue> {
    let [first_term, difference, ratio, up_to] = [&first_term, &difference, &ratio, &up_to].map(text);
    let blank = |s: &str| s.trim().is_empty();
    // Just chosen and not filled in yet: a hint instead of an error.
    let hint = match kind {
        "arithmetic" if blank(&ratio) && (blank(&first_term) || blank(&difference)) => "common difference, such as 3 and 5",
        "geometric" if blank(&difference) && (blank(&first_term) || blank(&ratio)) => "common ratio, such as 3 and 2",
        _ => "",
    };
    if !hint.is_empty() {
        return Ok(format!("Fill in the first term and the {hint}."));
    }
    let input = Input {
        kind,
        count: number(&count),
        first_term: &first_term,
        difference: &difference,
        ratio: &ratio,
        up_to: &up_to,
        start_index: number(&start_index),
        separator,
    };
    generate(&input).map(|s| labels(&s.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}
