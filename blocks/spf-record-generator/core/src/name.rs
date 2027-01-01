//! Domain names: cleaning what people type, and the xn-- form.
use gizza_ai_spf_record_validator_core::{check, Severity};

/// Longest DNS name, written without the final dot.
pub const MAX_NAME: usize = 253;

/// Input as part of a message: short, and with invisible characters made visible.
pub fn show(s: &str) -> String {
    let hidden = |c: char| c.is_control() || matches!(c, '\u{a0}' | '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}' | '\u{feff}');
    let mut out: String = s.chars().take(80).map(|c| if hidden(c) { c.escape_unicode().to_string() } else { c.to_string() }).collect();
    if s.chars().nth(80).is_some() {
        out.push_str("...");
    }
    format!("`{out}`")
}

pub fn note(notes: &mut Vec<String>, text: String) {
    if !notes.contains(&text) {
        notes.push(text);
    }
}

/// The host of a web address, with a note. Text without `://` stays as it is.
pub fn without_url(text: &str, notes: &mut Vec<String>) -> String {
    let Some((_, rest)) = text.split_once("://") else { return text.into() };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    note(notes, format!("The web address {} was read as the domain {}.", show(text), show(host)));
    host.into()
}

/// The domain in lower case and in ASCII, without a dot at the end. The error is the end of a
/// sentence that starts with the name.
pub fn ascii(text: &str, notes: &mut Vec<String>) -> Result<String, String> {
    // Before the conversion, whose time grows faster than the length.
    if text.chars().nth(MAX_NAME + 1).is_some() {
        return Err(format!("is longer than the {MAX_NAME} characters that a domain name can have."));
    }
    if text.contains('@') {
        return Err("is an email address. Write only a domain.".into());
    }
    if text.contains('/') {
        return Err("has a slash. Write only the name, without a path or a prefix length.".into());
    }
    if text.contains(':') {
        return Err("has a colon. Write only the name, without a port or a mechanism.".into());
    }
    if let Some(wild) = text.strip_prefix("*.") {
        return Err(format!("has a wildcard. Write the name itself, such as {}.", show(wild)));
    }
    let lower = text.to_ascii_lowercase();
    let mut name = if text.is_ascii() && !lower.split('.').any(|l| l.starts_with("xn--")) {
        lower
    } else {
        idna::domain_to_ascii(text).map_err(|_| "is not a possible international domain name.".to_string())?
    };
    if name.ends_with('.') {
        name.pop();
    }
    if name.len() > MAX_NAME {
        return Err(format!("is longer than {MAX_NAME} characters in its xn-- form."));
    }
    for label in name.split('.') {
        if label.is_empty() {
            return Err("has an empty part: it starts with a dot or has two dots in a row.".into());
        }
        if let Some(c) = label.chars().find(|c| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_')) {
            return Err(format!("has the character {}. A domain name has only letters, digits, hyphens, underscores and dots.", show(&c.to_string())));
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err("has a part that starts or ends with a hyphen.".into());
        }
        if label.len() > 63 {
            return Err("has a part with more than 63 characters between two dots.".into());
        }
    }
    let last = name.rsplit('.').next().unwrap_or("");
    if last.bytes().all(|b| b.is_ascii_digit()) {
        return Err("ends in a number, like an IP address.".into());
    }
    if !name.contains('.') {
        return Err("is not a full domain name: the ending is missing, as in example.com.".into());
    }
    if last.contains('_') {
        return Err("has an underscore in its last part.".into());
    }
    if !text.is_ascii() {
        let mut text_note = format!("{} is written as {name} in DNS.", show(text));
        // IDNA 2003 and 2008 differ on these letters, so there can be two different domains.
        if text.contains(['ß', 'ẞ', 'ς']) {
            if let Ok(old) = idna::domain_to_ascii(&text.replace(['ß', 'ẞ'], "ss").replace('ς', "σ")) {
                text_note.push_str(&format!(" Old software reads it as {}, which is a different domain. If that is yours, enter that one.", old.trim_end_matches('.')));
            }
        }
        note(notes, text_note);
    }
    Ok(name)
}

/// The domain of an include or redirect. Macros such as %{i} are checked and passed on.
pub fn target(text: &str, term: &str, notes: &mut Vec<String>) -> Result<String, String> {
    if !text.contains('%') {
        return ascii(&without_url(text, notes), notes);
    }
    let report = check(&format!("v=spf1 {term}{text}"), "").map_err(|e| format!("cannot be used. {e}"))?;
    match report.findings.iter().find(|f| f.severity == Severity::Error) {
        Some(f) => Err(format!("cannot be used. {}", f.message)),
        None if text.contains(['"', '\\']) => Err("has a quotation mark or a backslash.".into()),
        None => Ok(text.into()),
    }
}

/// Whether `name` lies below `parent`.
pub fn is_below(name: &str, parent: &str) -> bool {
    name.strip_suffix(parent).is_some_and(|rest| rest.ends_with('.'))
}
