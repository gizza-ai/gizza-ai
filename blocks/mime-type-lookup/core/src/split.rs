//! Splits the input into entries: extensions, file names and content types.
use crate::{is_known_type, table::EXTENSIONS};

pub struct Entry {
    pub text: String,
    pub note: Option<String>,
}

fn entry(text: &str) -> Entry {
    Entry { text: text.trim().to_string(), note: None }
}

pub fn starts_with_ignore_case(s: &str, prefix: &str) -> bool {
    s.get(..prefix.len()).is_some_and(|p| p.eq_ignore_ascii_case(prefix))
}

pub fn unquoted(s: &str) -> Option<&str> {
    let s = s.trim();
    [('"', '"'), ('\'', '\''), ('`', '`'), ('“', '”')]
        .iter()
        .find_map(|&(open, close)| s.strip_prefix(open)?.strip_suffix(close).filter(|inner| !inner.contains([open, close])))
}

/// The part after the last dot, if there is a dot.
pub fn after_dot(s: &str) -> Option<String> {
    s.rsplit_once('.').map(|(_, ext)| ext.trim().to_lowercase())
}

fn is_extension(s: &str) -> bool {
    let s = s.strip_prefix("*.").or_else(|| s.strip_prefix('.')).unwrap_or(s);
    !s.contains('.') && EXTENSIONS.contains_key(s.to_lowercase().as_str())
}

fn is_file_name(s: &str) -> bool {
    !s.starts_with('.') && !s.starts_with("*.") && after_dot(s).is_some_and(|e| EXTENSIONS.contains_key(e.as_str()))
}

/// Splits at the separators that are not inside double quotes, as in codecs="a, b".
fn split_outside_quotes(s: &str, separators: &[char]) -> Vec<String> {
    let balanced = s.matches('"').count() % 2 == 0;
    let (mut parts, mut quoted) = (vec![String::new()], false);
    for c in s.chars() {
        quoted ^= c == '"' && balanced;
        if !quoted && separators.contains(&c) {
            parts.push(String::new());
        } else if let Some(last) = parts.last_mut() {
            last.push(c);
        }
    }
    parts.iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}

fn split_words(part: &str) -> Vec<Entry> {
    let words: Vec<&str> = part.split_whitespace().collect();
    if words.len() < 2 || part.contains(['"', ';']) {
        return vec![entry(part)];
    }
    let is_type = |w: &&str| is_known_type(w);
    if words.iter().all(|w| is_extension(w) || is_type(w)) {
        return words.into_iter().map(entry).collect();
    }
    if words.iter().all(|w| is_file_name(w) && !w.contains(['/', '\\'])) {
        let mut entries: Vec<Entry> = words.into_iter().map(entry).collect();
        entries[0].note = Some(format!("Read as {} file names. If it is one name with spaces, put it in quotes.", entries.len()));
        return entries;
    }
    vec![entry(part)]
}

pub fn split(input: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let line = ["content-type:", "accept:"].iter().find(|p| starts_with_ignore_case(line, p)).map_or(line, |p| line.get(p.len()..).unwrap_or(line).trim());
        if unquoted(line).is_some() || starts_with_ignore_case(line, "data:") {
            entries.push(entry(line));
            continue;
        }
        if line.contains("://") {
            entries.extend(line.split_whitespace().map(|w| entry(w.trim_end_matches([',', ';']))));
            continue;
        }
        // "*.jpg;*.png" is a list, but the ; of "text/html; charset=utf-8" belongs to the type.
        let separators: &[char] = if line.contains('/') { &[','] } else { &[',', ';'] };
        let parts = split_outside_quotes(line, separators);
        if parts.len() < 2 {
            entries.extend(parts.iter().flat_map(|p| split_words(p)));
            continue;
        }
        let known = |p: &String| is_extension(p) || is_file_name(p) || p.contains('/') || p.starts_with(['.', '*']) || unquoted(p).is_some();
        let (last, first) = (&parts[parts.len() - 1], &parts[..parts.len() - 1]);
        if is_file_name(last) && !line.contains('/') && !first.iter().any(known) {
            entries.push(Entry { text: line.to_string(), note: Some("Read as one file name with a comma or semicolon in it. If these are separate names, put each on its own line.".into()) });
            continue;
        }
        let mixed = is_file_name(last) && first.iter().all(|p| is_extension(p) && !p.starts_with(['.', '*']));
        let start = entries.len();
        entries.extend(parts.iter().flat_map(|p| split_words(p)));
        if mixed {
            entries[start].note = Some("Read as separate entries. If it is one file name with a comma or semicolon in it, put it in quotes.".into());
        }
    }
    entries
}
