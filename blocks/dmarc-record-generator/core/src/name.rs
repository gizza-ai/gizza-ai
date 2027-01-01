//! Domain names: cleaning, the xn-- form, and who owns them.

/// Longest DNS name, written without the final dot.
pub const MAX_NAME: usize = 253;

/// Input as part of a message: short, and with invisible characters made visible.
pub fn show(s: &str) -> String {
    let mut out: String = s.chars().take(80).map(|c| if c.is_control() || matches!(c, '\u{a0}' | '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}' | '\u{feff}') { c.escape_unicode().to_string() } else { c.to_string() }).collect();
    if s.chars().nth(80).is_some() {
        out.push_str("...");
    }
    format!("`{out}`")
}

/// The domain in lower case and in ASCII, without a dot at the end. The error is the end of a
/// sentence that starts with the name.
pub fn ascii(text: &str, notes: &mut Vec<String>) -> Result<String, String> {
    // Before the conversion, whose time grows faster than the length.
    if text.chars().nth(MAX_NAME + 1).is_some() {
        return Err(format!("is longer than the {MAX_NAME} characters that a domain name can have."));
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
            return Err("starts with a dot or has two dots in a row.".into());
        }
        if let Some(c) = label.chars().find(|c| !c.is_ascii_alphanumeric() && *c != '-') {
            return Err(format!("has the character {}. A domain name has only letters, digits, hyphens and dots.", show(&c.to_string())));
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err("has a part that starts or ends with a hyphen.".into());
        }
        if label.len() > 63 {
            return Err("has a part with more than 63 characters between two dots.".into());
        }
    }
    if name.rsplit('.').next().is_some_and(|l| l.bytes().all(|b| b.is_ascii_digit())) {
        return Err("ends in a number, like an IP address. DMARC works with domain names.".into());
    }
    if !name.contains('.') {
        return Err("is not a full domain name: the ending is missing, as in example.com.".into());
    }
    if !text.is_ascii() {
        let mut note = format!("{} is written as {name} in DNS.", show(text));
        // IDNA 2003 and 2008 differ on these letters, so there can be two different domains.
        if text.contains(['ß', 'ẞ', 'ς']) {
            if let Ok(old) = idna::domain_to_ascii(&text.replace(['ß', 'ẞ'], "ss").replace('ς', "σ")) {
                note.push_str(&format!(" Old software reads it as {}, which is a different domain. If that is yours, enter that one.", old.trim_end_matches('.')));
            }
        }
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    Ok(name)
}

/// The part that one owner registered: example.co.uk for mail.example.co.uk, and me.github.io
/// for a page there. `None` for a name that is itself such a suffix.
pub fn organization(name: &str) -> Option<&str> {
    psl::domain_str(name)
}

pub fn same_owner(a: &str, b: &str) -> bool {
    a == b || organization(a).is_some_and(|o| organization(b) == Some(o))
}

/// Whether `name` lies below `parent`.
pub fn is_below(name: &str, parent: &str) -> bool {
    name.strip_suffix(parent).is_some_and(|rest| rest.ends_with('.'))
}
