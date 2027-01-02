//! The result as text for the page.
use crate::{class, Answer, ListItem, Reply, Retry};

fn retry_word(retry: Retry) -> &'static str {
    match retry {
        Retry::Yes => "Yes",
        Retry::IfIdempotent => "Yes, if sending it twice does no harm",
        Retry::AfterChange => "Only after a change",
        Retry::No => "No",
        Retry::NotNeeded => "Not needed",
        Retry::Redirect => "Follow the redirect instead",
    }
}

/// Without "Yes. Yes, ..." when the advice starts with the same word.
fn retry_text(retry: Retry, advice: &str) -> String {
    let word = retry_word(retry);
    if advice.get(..word.len()).is_some_and(|start| start.eq_ignore_ascii_case(word)) {
        advice.into()
    } else {
        format!("{word}. {advice}")
    }
}

fn registry(a: &Answer) -> String {
    match (a.registration.unwrap_or_default(), a.used_by) {
        ("unofficial", Some(by)) => format!("not an official code; used by {by}"),
        ("unassigned", _) => "not assigned".into(),
        ("invalid", _) => "not possible, the number is outside 100 to 599".into(),
        ("reserved", _) => "listed as unused".into(),
        ("temporary", _) => "registered temporarily".into(),
        ("obsolete", _) => "registered, marked as obsolete".into(),
        _ => "registered".into(),
    }
}

fn title(a: &Answer) -> String {
    match (a.code, a.name, a.other_names.first()) {
        (Some(code), Some("(Unused)"), Some(other)) => format!("{code} (Unused), known as \"{other}\""),
        (Some(code), Some(name), _) => format!("{code} {name}"),
        (Some(code), None, _) => format!("{code} (no standard meaning)"),
        _ => format!("{}: not understood", a.input),
    }
}

fn section(a: &Answer) -> String {
    let mut out = title(a) + "\n";
    let mut line = |label: &str, text: &str| {
        let space = if text.starts_with('\n') { "" } else { " " };
        out.push_str(&format!("- {label}:{space}{text}\n"));
    };
    if let Some(error) = &a.error {
        line("Error", error);
        return out;
    }
    for note in &a.input_notes {
        line("Your input", note);
    }
    if let Some(meaning) = &a.meaning {
        line("Meaning", meaning);
    }
    for note in &a.notes {
        line("Note", note);
    }
    // Not twice, if the input named the vendor.
    for other in a.also_used_for.iter().filter(|o| !a.input_notes.iter().any(|n| n.contains(o.meaning))) {
        line("Other meaning", &format!("{} (with {}): {}", other.name, other.used_by, other.meaning));
    }
    match a.causes.as_slice() {
        [] => {}
        [one] => line("Usual cause", one),
        many => line("Usual causes", &many.iter().map(|c| format!("\n   • {c}")).collect::<String>()),
    }
    if let (Some(retry), Some(advice)) = (a.retry, &a.retry_advice) {
        line("Try again", &retry_text(retry, advice));
    }
    if !a.headers.is_empty() {
        line("Headers", &a.headers.iter().map(|h| format!("\n   • {} ({}): {}", h.name, h.sent_in, h.purpose)).collect::<String>());
    }
    if let Some(cache) = a.cacheable {
        line("Cache", match cache {
            "by_default" => "may be stored, unless a header forbids it",
            "never" => "must not be stored",
            _ => "may be stored only if a header such as Cache-Control allows it",
        });
    }
    if let Some(class) = a.class {
        line("Class", class);
    }
    if a.name != Some("(Unused)") && !a.other_names.is_empty() {
        line("Older or other names", &a.other_names.join(", "));
    }
    line("IANA registry", &registry(a));
    if let Some(t) = a.treated_as.as_ref().filter(|_| a.name.is_some()) {
        line("A client that does not know it", &format!("treats it as {} {}", t.code, t.name));
    }
    if let Some(r) = &a.reference {
        line("Source", &format!("{}, {}", r.title, r.url));
    }
    out
}

fn listing(list: &[ListItem]) -> String {
    let mut out = String::new();
    let mut last = 0;
    for i in list {
        if i.code / 100 != last {
            last = i.code / 100;
            let blank = if out.is_empty() { "" } else { "\n" };
            out.push_str(&format!("{blank}{}\n", class(i.code).unwrap_or_default()));
        }
        let mark = match (i.registration, i.used_by) {
            ("unofficial", Some(by)) => format!(" [unofficial: {by}]"),
            ("temporary", _) => " [temporary]".into(),
            ("obsolete", _) => " [obsolete]".into(),
            _ => String::new(),
        };
        let known = if i.code == 418 { ", known as \"I'm a teapot\"" } else { "" };
        out.push_str(&format!("{} {}{known}{mark}\n", i.code, i.name));
    }
    out
}

pub fn report(reply: &Reply) -> String {
    let mut parts: Vec<String> = reply.answers.iter().map(section).collect();
    if !reply.notes.is_empty() {
        parts.push(reply.notes.join("\n") + "\n");
    }
    if !reply.list.is_empty() {
        parts.push(listing(&reply.list));
    }
    parts.push(format!("IANA registry as of {}.", reply.registry_updated));
    parts.join("\n")
}
