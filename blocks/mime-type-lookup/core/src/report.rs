//! The result as text for the page.
use crate::{Answer, OtherType};

fn dotted(extensions: &[&str]) -> String {
    extensions.iter().map(|e| format!(".{e}")).collect::<Vec<_>>().join(", ")
}

fn typed(types: &[&OtherType]) -> String {
    types.iter().map(|t| t.format.map_or(t.content_type.to_string(), |f| format!("{} ({f})", t.content_type))).collect::<Vec<_>>().join(", ")
}

fn iana(status: &str) -> &'static str {
    match status {
        "registered" => "registered",
        "obsolete" => "obsolete",
        _ => "not registered, but in use",
    }
}

fn matching(a: &Answer) -> String {
    a.matching_types.iter().map(|t| format!("{} → {}\n", t.content_type, dotted(&t.extensions))).collect()
}

/// The left and right side of the main line.
fn headline(a: &Answer) -> (String, String) {
    let extension = a.extension.map_or("no usual extension".to_string(), |e| format!(".{e}"));
    match a.content_type {
        _ if a.error.is_some() => (a.input.clone(), "not found".into()),
        None => (a.input.clone(), if a.matching_types.is_empty() { "see the note".into() } else { format!("{} types", a.matching_types.len()) }),
        Some(t) if a.from_type => (t.into(), extension),
        Some(t) => (extension, t.into()),
    }
}

fn single(a: &Answer) -> String {
    let mut out = match a.content_type {
        Some(_) => {
            let (left, right) = headline(a);
            format!("{left} → {right}\n\n")
        }
        None => String::new(),
    };
    let mut line = |label: &str, text: String| out.push_str(&format!("- {label}: {text}\n"));
    if let Some(format) = a.format {
        line("Format", format.into());
    }
    if a.extensions.len() > 1 {
        line("All extensions", dotted(&a.extensions));
    }
    if let Some(status) = a.iana {
        line("IANA registry", iana(status).into());
    }
    let (same, other): (Vec<&OtherType>, Vec<&OtherType>) = a.other_types.iter().partition(|t| t.same_format);
    if !same.is_empty() {
        line("Other names", typed(&same));
    }
    if let (false, Some(ext)) = (other.is_empty(), a.extension) {
        line(&format!("Also used for .{ext}"), typed(&other));
    }
    for note in &a.notes {
        line("Note", note.clone());
    }
    if !a.matching_types.is_empty() {
        out.push('\n');
        out.push_str(&matching(a));
    }
    out.trim_end().to_string()
}

pub fn report(answers: &[Answer]) -> String {
    if let [one] = answers {
        return single(one);
    }
    let lines: Vec<(String, String)> = answers
        .iter()
        .map(|a| {
            let (left, right) = headline(a);
            // Show the file name that was entered, not only its extension.
            (if a.from_type || a.error.is_some() { left } else { a.input.clone() }, right)
        })
        .collect();
    let mut out: String = lines.iter().map(|(left, right)| format!("{left} → {right}\n")).collect();
    let mut notes: Vec<String> = Vec::new();
    for (a, (left, _)) in answers.iter().zip(&lines) {
        for text in a.notes.iter().chain(&a.error) {
            let note = if text.starts_with(left.as_str()) { format!("- {text}\n") } else { format!("- {left}: {text}\n") };
            if !notes.contains(&note) {
                notes.push(note);
            }
        }
    }
    if !notes.is_empty() {
        out.push_str("\nNotes\n");
        out.extend(notes);
    }
    for a in answers.iter().filter(|a| !a.matching_types.is_empty()) {
        out.push_str(&format!("\n{}\n{}", a.input, matching(a)));
    }
    out.trim_end().to_string()
}
