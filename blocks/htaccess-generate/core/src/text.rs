//! Reads lines, words and addresses, and writes them so that Apache reads them back the same.

use crate::MAX_BYTES;

/// User text for a message: in quotes if it has spaces, at most 60 characters.
pub(crate) fn shown(text: &str) -> String {
    let mut s: String = text.chars().take(60).map(|c| if c.is_control() || invisible(c) { '\u{fffd}' } else { c }).collect();
    if text.chars().nth(60).is_some() {
        s.push_str("...");
    }
    if s.contains(char::is_whitespace) { format!("\"{s}\"") } else { s }
}

/// At most five examples.
pub(crate) fn list<T: AsRef<str>>(items: &[T]) -> String {
    let mut text = items.iter().take(5).map(AsRef::as_ref).collect::<Vec<_>>().join(", ");
    if items.len() > 5 {
        text.push_str(&format!(" and {} more", items.len() - 5));
    }
    text
}

fn invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
}

/// Control and invisible characters break a directive or hide in it.
pub(crate) fn no_invisible(text: &str, at: &str) -> Result<(), String> {
    match text.chars().find(|&c| (c.is_control() && c != '\t') || invisible(c)) {
        Some('\n' | '\r') => Err(format!("{at}: must be a single line.")),
        Some(c) => Err(format!("{at}: contains an invisible character (U+{:04X}), often from copying. Type it again.", u32::from(c))),
        None => Ok(()),
    }
}

/// The lines with content, numbered from 1. A # at the start or after a space begins a comment;
/// the texts that were left out behind an entry are added to `cut`.
pub(crate) fn field_lines<'a>(text: &'a str, name: &str, max: usize, cut: &mut Vec<String>) -> Result<Vec<(usize, &'a str)>, String> {
    if text.len() > MAX_BYTES {
        return Err(format!("{name}: at most {MAX_BYTES} bytes, this has {}.", text.len()));
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = Vec::new();
    let raw = text.split('\n').flat_map(|l| l.strip_suffix('\r').unwrap_or(l).split('\r'));
    for (i, whole) in raw.enumerate() {
        let mut before = ' ';
        let comment = whole.char_indices().find(|&(_, c)| {
            let starts = c == '#' && before.is_whitespace();
            before = c;
            starts
        });
        let (line, rest) = whole.split_at(comment.map_or(whole.len(), |(at, _)| at));
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        no_invisible(line, &format!("{name}, line {}", i + 1))?;
        if !rest.is_empty() {
            cut.push(shown(rest));
        }
        lines.push((i + 1, line));
        if lines.len() > max {
            return Err(format!("{name}: at most {max} lines."));
        }
    }
    Ok(lines)
}

/// Splits at spaces; "a b" and 'a b' stay one word.
pub(crate) fn words(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut rest = line.trim_start();
    while let Some(first) = rest.chars().next() {
        if first == '"' || first == '\'' {
            let inner = rest.strip_prefix(first).unwrap_or(rest);
            let (word, after) = inner.split_once(first).ok_or("a quote is opened but not closed")?;
            if !after.is_empty() && !after.starts_with(char::is_whitespace) {
                return Err("put a space after the closing quote".into());
            }
            out.push(word.to_string());
            rest = after.trim_start();
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let (word, after) = rest.split_at(end);
            out.push(word.to_string());
            rest = after.trim_start();
        }
    }
    Ok(out)
}

fn hex(b: Option<&u8>) -> Option<u8> {
    b.and_then(|&b| char::from(b).to_digit(16)).and_then(|d| u8::try_from(d).ok())
}

/// %-decoded text. Apache compares the old address of a redirect in this form.
pub(crate) fn decode(text: &str) -> Result<String, String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let (Some(a), Some(b)) = (hex(bytes.get(i + 1)), hex(bytes.get(i + 2))) else {
                return Err("a % must be followed by two hexadecimal digits; write %25 for a percent sign".into());
            };
            out.push(a * 16 + b);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| "the %-codes are not UTF-8 text; write the letters themselves, such as é".into())
}

/// Percent-encodes what may not stand in an address; existing %-codes stay.
pub(crate) fn encode(text: &str) -> Result<String, String> {
    decode(text)?;
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"%-._~!$&'()*+,;=:@/?#".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    Ok(out)
}

/// A regular expression that matches exactly this text.
pub(crate) fn escape_regex(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if ".+*?()[]{}|^$\\".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

const FILE_ENDINGS: [&str; 34] = [
    "html", "htm", "xhtml", "shtml", "php", "php3", "php4", "php5", "phtml", "asp", "aspx", "jsp", "do", "cgi", "pl", "py", "cfm", "txt", "xml",
    "json", "pdf", "jpg", "jpeg", "png", "gif", "webp", "svg", "ico", "css", "js", "zip", "doc", "docx", "rss",
];

/// Whether the last part of the path is a file such as page.html, not a folder or a page without ending.
pub(crate) fn is_file(path: &str) -> bool {
    let last = path.rsplit('/').next().unwrap_or("");
    last.rsplit_once('.').is_some_and(|(name, end)| !name.is_empty() && FILE_ENDINGS.contains(&end.to_ascii_lowercase().as_str()))
}

/// An http or https address, taken apart.
pub(crate) struct Url<'a> {
    pub https: bool,
    /// Lower case, with the port if there is one.
    pub host: String,
    /// "" or from the first "/", "?" or "#".
    pub rest: &'a str,
}

pub(crate) fn split_url(text: &str) -> Option<Result<Url<'_>, String>> {
    let (scheme, after) = text.split_once("://")?;
    // "/go?to=https://example.com" is a path.
    if scheme.contains(['/', '?', '#']) {
        return None;
    }
    let https = scheme.eq_ignore_ascii_case("https");
    if !https && !scheme.eq_ignore_ascii_case("http") {
        return Some(Err("a full address must start with https:// or http://".into()));
    }
    let (host, rest) = after.split_at(after.find(['/', '?', '#']).unwrap_or(after.len()));
    if host.contains('@') {
        return Some(Err("leave the user name and password out of the address; anyone could read them".into()));
    }
    let name = match host.rsplit_once(':') {
        Some((name, port)) if port.parse::<u16>().is_ok_and(|p| p > 0) && !port.starts_with('+') => name,
        Some(_) => return Some(Err(format!("{} is not a domain with an optional port", shown(host)))),
        None => host,
    };
    Some(check_host(name).map(|()| Url { https, host: host.to_ascii_lowercase(), rest }))
}

pub(crate) fn check_host(name: &str) -> Result<(), String> {
    if !name.is_ascii() {
        return Err(format!("write the domain {} in its ASCII form, which starts with xn--", shown(name)));
    }
    let good = |l: &str| !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if name.len() > 253 || !name.split('.').all(good) {
        return Err(format!("{} is not a domain name", if name.is_empty() { "an empty text".into() } else { shown(name) }));
    }
    Ok(())
}

/// Reads a path on this site as "/...". `slashed` collects those that got their first slash here.
pub(crate) fn local_path(text: &str, slashed: &mut Vec<String>) -> Result<String, String> {
    if text.is_empty() {
        return Err("an address is empty".into());
    }
    if text.starts_with("//") {
        return Err(format!("{} starts with two slashes; write https:// for another site, or one slash for a path", shown(text)));
    }
    if text.contains('\\') {
        return Err(format!("{} has a backslash; paths on the web use /", shown(text)));
    }
    let path_end = text.find(['?', '#']).unwrap_or(text.len());
    let path = text.get(..path_end).unwrap_or(text);
    if path.split('/').any(|part| part == ".." || part == ".") {
        return Err(format!("{} has a . or .. part; write the full path from the root of the site", shown(text)));
    }
    if text.starts_with('/') {
        return Ok(text.to_string());
    }
    if ["mailto:", "tel:", "javascript:", "data:", "http:", "https:"].iter().any(|s| text.get(..s.len()).is_some_and(|t| t.eq_ignore_ascii_case(s))) {
        return Err(format!("{} is not a path such as /page or an address such as https://example.com/page", shown(text)));
    }
    let first = path.split('/').next().unwrap_or("");
    if first.is_empty() || (first.contains('.') && !is_file(first)) || first.contains(':') {
        return Err(format!("{} can be a domain or a path. Write https:// in front of a domain, or / in front of a path", shown(text)));
    }
    let path = format!("/{text}");
    slashed.push(shown(&path));
    Ok(path)
}
