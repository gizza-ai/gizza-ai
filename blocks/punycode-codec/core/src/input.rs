//! Splitting the input into items, and finding the host in a URL or e-mail address.
use crate::uni;
use std::net::{Ipv4Addr, Ipv6Addr};

/// The full stops that separate labels (UTS 46, RFC 3490 section 3.1).
pub const DOTS: [char; 4] = ['.', '\u{3002}', '\u{FF0E}', '\u{FF61}'];

/// Commas and semicolons between names, with their East Asian forms.
fn is_separator(c: char) -> bool {
    matches!(c, ',' | ';' | '\u{FF0C}' | '\u{FF1B}' | '\u{3001}')
}

/// True if the text ends in the start of an HTML entity, such as "b&uuml".
fn ends_in_entity(s: &str) -> bool {
    s.rfind('&').and_then(|i| s.get(i + 1..)).is_some_and(|e| {
        let name = e.strip_prefix('#').unwrap_or(e);
        !name.is_empty() && name.len() <= 10 && name.chars().all(|c| c.is_ascii_alphanumeric())
    })
}

pub fn has_entity(s: &str) -> bool {
    s.match_indices(';').any(|(i, _)| ends_in_entity(s.get(..i).unwrap_or("")))
}

/// Names on separate lines, or separated by commas, semicolons or spaces.
pub fn items(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.split(['\n', '\r']) {
        let (mut start, mut slash) = (0, false);
        for (i, c) in line.char_indices() {
            if c == '/' {
                slash = true;
            } else if c.is_whitespace() {
                slash = false;
            } else if is_separator(c) {
                let rest = line.get(i + c.len_utf8()..).unwrap_or("");
                let next = rest.split(|c: char| c.is_whitespace() || is_separator(c)).next().unwrap_or("");
                // A URL may have commas and semicolons of its own.
                let inside_url = slash && !next.is_empty() && !next.contains("://");
                let current = line.get(start..i).unwrap_or("");
                if !inside_url && !(c == ';' && ends_in_entity(current)) {
                    push_piece(current, &mut out);
                    start = i + c.len_utf8();
                    slash = false;
                }
            }
        }
        push_piece(line.get(start..).unwrap_or(""), &mut out);
    }
    out
}

/// A piece with spaces is several names only if each part looks like one.
fn push_piece(piece: &str, out: &mut Vec<String>) {
    let piece = piece.trim();
    if piece.is_empty() {
        return;
    }
    let looks_like_name = |p: &str| p.trim_matches(DOTS).contains(DOTS) || p.get(..4).is_some_and(|x| x.eq_ignore_ascii_case("xn--"));
    let angle = piece.ends_with('>') && piece.contains('<');
    if !angle && piece.contains(char::is_whitespace) && piece.split_whitespace().all(looks_like_name) {
        out.extend(piece.split_whitespace().map(String::from));
    } else {
        out.push(piece.into());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Domain,
    Url,
    Email,
}

/// An item, taken apart: `before` + `host` + `after` is the item without its quotes.
pub struct Parts<'a> {
    pub kind: Kind,
    pub before: &'a str,
    pub host: &'a str,
    pub after: &'a str,
}

fn unquote(s: &str) -> &str {
    for (open, close) in [('"', '"'), ('\'', '\''), ('`', '`'), ('\u{201C}', '\u{201D}'), ('<', '>'), ('(', ')')] {
        if let Some(inner) = s.strip_prefix(open).and_then(|r| r.strip_suffix(close)) {
            return inner.trim();
        }
    }
    s
}

pub fn parts(item: &str) -> Parts<'_> {
    let mut s = unquote(item);
    // Jörg <joerg@bücher.de>
    if let (Some(i), true) = (s.rfind('<'), s.ends_with('>')) {
        let inner = s.get(i + 1..s.len() - 1).unwrap_or("").trim();
        if !inner.is_empty() {
            s = inner;
        }
    }
    let scheme = s.find("://").filter(|&i| {
        let name = s.get(..i).unwrap_or("");
        name.starts_with(|c: char| c.is_ascii_alphabetic()) && name.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    });
    // Browsers accept any number of slashes here, also https:/ and https:///.
    let web = s.find(':').filter(|&i| ["http", "https", "ftp", "ws", "wss"].iter().any(|n| s.get(..i).is_some_and(|p| p.eq_ignore_ascii_case(n)))).and_then(|i| {
        let rest = s.get(i + 1..)?;
        let host = rest.trim_start_matches(['/', '\\']);
        (host.len() < rest.len()).then_some(s.len() - host.len())
    });
    let mailto = s.get(..7).is_some_and(|p| p.eq_ignore_ascii_case("mailto:"));
    let (mut start, ends): (usize, &[char]) = match scheme {
        _ if web.is_some() => (web.unwrap_or(0), &['/', '?', '#', '\\']),
        // Only on the web is a backslash the same as a slash.
        Some(i) => (i + 3, &['/', '?', '#']),
        None if s.starts_with("//") => (2, &['/', '?', '#', '\\']),
        None if mailto => (7, &['?']),
        // Without a scheme, "?" is more often a damaged letter than a query.
        None => (0, &['/']),
    };
    let mut is_url = start > 0 && !mailto;
    let authority = s.get(start..).unwrap_or("");
    let mut end = start + authority.find(ends).unwrap_or(authority.len());
    is_url |= end < s.len() && !mailto;
    let mut is_email = mailto;
    if let Some(at) = s.get(start..end).and_then(|a| a.rfind('@')) {
        start += at + 1;
        is_email |= !is_url;
    }
    let host = s.get(start..end).unwrap_or("");
    if let Some((name, port)) = host.rsplit_once(':') {
        let bracketed = name.starts_with('[') && name.ends_with(']');
        if port.chars().all(|c| c.is_ascii_digit()) && !name.is_empty() && (bracketed || !name.contains(':')) {
            end = start + name.len();
            is_url |= !is_email;
        }
    }
    let kind = if is_email {
        Kind::Email
    } else if is_url {
        Kind::Url
    } else {
        Kind::Domain
    };
    Parts { kind, before: s.get(..start).unwrap_or(""), host: s.get(start..end).unwrap_or(""), after: s.get(end..).unwrap_or("") }
}

/// b%C3%BCcher.de as bücher.de; None if there is nothing to decode or it is not UTF-8.
pub fn percent_decode(s: &str) -> Option<String> {
    if !s.contains('%') {
        return None;
    }
    let mut bytes = Vec::with_capacity(s.len());
    let mut rest = s.as_bytes();
    while let [first, tail @ ..] = rest {
        if *first == b'%' {
            let hex = tail.get(..2).filter(|h| h.iter().all(u8::is_ascii_hexdigit))?;
            bytes.push(u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()?);
            rest = tail.get(2..)?;
        } else {
            bytes.push(*first);
            rest = tail;
        }
    }
    String::from_utf8(bytes).ok()
}

pub fn is_ipv6(host: &str) -> bool {
    let inner = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
    inner.parse::<Ipv6Addr>().is_ok()
}

pub fn is_ipv4(host: &str) -> bool {
    host.parse::<Ipv4Addr>().is_ok()
}

/// The labels of a host as written.
pub fn labels(host: &str) -> Vec<&str> {
    host.split(DOTS).collect()
}

/// What the UTS 46 mapping did to a label, as a sentence; None if it did nothing.
pub fn mapping_note(raw: &str, mapped: &str) -> Option<String> {
    if raw == mapped {
        return None;
    }
    let mut did: Vec<&str> = Vec::new();
    let mut add = |s| {
        if !did.contains(&s) {
            did.push(s)
        }
    };
    let mut mapped_alone = String::new();
    for c in raw.chars() {
        let to = uni::map_char(c);
        if to.is_empty() {
            add("invisible characters were removed");
        } else if to != c.to_string() {
            if c.to_lowercase().eq(to.chars()) {
                add("capitals became lower case");
            } else if uni::nfc(&c.to_lowercase().to_string()) != to {
                add("compatibility characters were replaced by their plain forms");
            }
        }
        mapped_alone.push_str(&to);
    }
    if mapped_alone != mapped {
        add("letters and their separate accents or parts were joined (NFC)");
    }
    if did.is_empty() {
        did.push("characters were normalised");
    }
    Some(format!("{} was read as {}: {}.", uni::quote(raw), uni::quote(mapped), did.join(", ")))
}
