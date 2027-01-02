//! Numbers and results as text.
use crate::{Output, Quantity};
use gizza_ai_number_text::{group, plain};

/// Short numbers, such as most input, are shown in full: 1.0000001. Others are rounded.
fn in_full(v: f64) -> Option<String> {
    let text = plain(v, 15);
    (text.len() <= 12).then(|| group(&text))
}

/// Six digits; very large and small numbers as 1e-13.
pub fn linear(v: f64) -> String {
    if let Some(t) = in_full(v).filter(|_| v == 0.0 || (1e-4..1e7).contains(&v.abs())) {
        return t;
    }
    if v == 0.0 || (1e-4..1e7).contains(&v.abs()) {
        return group(&plain(v, 6));
    }
    let text = format!("{v:.5e}");
    match text.split_once('e') {
        Some((m, e)) if m.contains('.') => format!("{}e{e}", m.trim_end_matches('0').trim_end_matches('.')),
        _ => text,
    }
}

/// Decibels with four decimals, or five digits below 1.
pub fn db(v: f64) -> String {
    if let Some(t) = in_full(v).filter(|_| v == 0.0 || v.abs() >= 1e-4) {
        return t;
    }
    let whole = match v.abs() {
        a if a >= 1000.0 => 8,
        a if a >= 100.0 => 7,
        a if a >= 10.0 => 6,
        _ => 5,
    };
    if v != 0.0 && v.abs() < 1e-4 { linear(v) } else { group(&plain(v, whole)) }
}

/// A value in W, V, Pa or A, with a prefix added if the number is awkward.
pub fn base(v: f64, unit: &str) -> String {
    let text = format!("{} {unit}", linear(v));
    if (0.1..1e4).contains(&v) {
        return text;
    }
    let prefixes = [(1e12, "T"), (1e9, "G"), (1e6, "M"), (1e3, "k"), (1e-3, "m"), (1e-6, "µ"), (1e-9, "n"), (1e-12, "p"), (1e-15, "f")];
    match prefixes.iter().find(|(f, _)| (1.0 - 1e-9..1000.0).contains(&(v / f))) {
        Some((f, p)) => format!("{text} ({} {p}{unit})", linear(v / f)),
        None => text,
    }
}

/// For the JSON: without floating-point noise.
pub fn clean(v: f64) -> f64 {
    let text = format!("{v:.11e}");
    text.parse().unwrap_or(v)
}

pub fn kind_text(kind: &str) -> &'static str {
    match kind {
        "power" => "power quantity, 10 × log10",
        "gain" => "sum of decibels, for power and field quantities alike",
        "field" => "field quantity (voltage, current, sound pressure), 20 × log10",
        _ => "power (10 × log10) and field quantity (voltage, 20 × log10), linked by the impedance",
    }
}

fn join(q: &[Quantity]) -> String {
    q.iter().map(|q| q.text.as_str()).collect::<Vec<_>>().join(", ")
}

pub fn sentence(o: &Output) -> String {
    let parts: Vec<String> = o.answers.iter().map(|a| if a.reading.is_empty() { a.quantity.text.clone() } else { format!("{} {}", a.quantity.text, a.reading) }).collect();
    let mut s = format!("{} = {}", o.read_as, parts.join("; or "));
    s.push('.');
    if let [a] = o.answers.as_slice() {
        s += &format!(" Kind: {}.", kind_text(&a.kind));
    }
    s
}

pub fn report(o: &Output) -> String {
    let mut lines = Vec::new();
    for a in &o.answers {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        let reading = if a.reading.is_empty() { String::new() } else { format!(" {}", a.reading) };
        lines.push(format!("{} = {}{reading}", o.read_as, a.quantity.text));
        lines.push(format!("Kind: {}", kind_text(&a.kind)));
        lines.push(format!("Formula: {}", a.formula));
        if !a.related.is_empty() {
            lines.push(format!("Same value: {}", join(&a.related)));
        }
    }
    if !o.notes.is_empty() {
        lines.push(String::new());
        lines.extend(o.notes.iter().cloned());
    }
    lines.join("\n")
}
