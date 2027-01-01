//! mailto-link-generate core: a mailto: URI (RFC 6068) from recipients, subject and body, with
//! the same link as an HTML anchor and as Markdown. No I/O.
//!
//! Subject and body are encoded down to the unreserved characters of RFC 3986, as Python's
//! `quote(text, safe="")` does, so the URI has no character that ends an HTML attribute, a
//! Markdown destination or a query field. In `to`, `+` stays as it is; in cc and bcc it becomes
//! %2B, because some web mail reads the query like a form, where `+` is a space.
mod address;
#[cfg(test)]
mod tests;

use address::Address;
use serde::Serialize;
use std::collections::HashSet;
use std::fmt::Write;

/// Longest field accepted, and longest link produced.
pub const MAX_LINK: usize = 32_000;
/// Above this the link may be cut or ignored; reported by users, not in any standard.
pub const LONG_LINK: usize = 2000;
pub const DEFAULT_TEXT: &str = "Send email";

/// Everything as typed. Empty means absent.
#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub to: &'a str,
    pub cc: &'a str,
    pub bcc: &'a str,
    pub subject: &'a str,
    pub body: &'a str,
    pub link_text: &'a str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Link {
    pub uri: String,
    pub html: String,
    pub markdown: String,
    /// Characters in `uri`.
    pub length: usize,
    /// The addresses as they were read, to check against.
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub notes: Vec<String>,
}

pub fn generate(input: &Input) -> Result<Link, String> {
    for (field, text) in [
        ("to", input.to),
        ("cc", input.cc),
        ("bcc", input.bcc),
        ("subject", input.subject),
        ("body", input.body),
        ("link_text", input.link_text),
    ] {
        // Counting stops early for very long text.
        if text.chars().nth(MAX_LINK).is_some() {
            return Err(format!("{field} is too long: at most {MAX_LINK} characters. Most email programs accept far less; keep the link below {LONG_LINK}."));
        }
    }
    let mut notes = Vec::new();
    let mut seen = HashSet::new();
    let mut lists = Vec::new();
    for (field, text) in [("to", input.to), ("cc", input.cc), ("bcc", input.bcc)] {
        let mut list = address::parse(field, text, &mut notes)?;
        let mut repeated = Vec::new();
        list.retain(|a| {
            let new = seen.insert(a.key.clone());
            if !new {
                repeated.push(a.shown.clone());
            }
            new
        });
        if !repeated.is_empty() {
            notes.push(format!("Left out of {field}, because the link already has it: {}.", some(&repeated)));
        }
        lists.push(list);
    }

    one_line("subject", input.subject)?;
    one_line("link_text", input.link_text)?;
    let subject = if input.subject.trim().is_empty() { "" } else { input.subject };
    let body = if input.body.trim().is_empty() { String::new() } else { crlf(input.body)? };
    if lists.iter().all(Vec::is_empty) && subject.is_empty() && body.is_empty() {
        return Err("Nothing to put in the link. Enter at least one of to, cc, bcc, subject or body, for example to: jane@example.com.".into());
    }
    text_notes(subject, &body, input.link_text, &mut notes);
    if !lists[2].is_empty() {
        notes.push("bcc is not secret here: everyone who has the link can read these addresses in it.".into());
    }

    let mut uri = String::from("mailto:");
    uri.push_str(&join(&lists[0], |a| a.uri.clone()));
    let mut separator = '?';
    let query = |a: &Address| a.uri.replace('+', "%2B");
    for (name, value) in [("cc", join(&lists[1], query)), ("bcc", join(&lists[2], query)), ("subject", encode(subject, "")), ("body", encode(&body, ""))] {
        if !value.is_empty() {
            let _ = write!(uri, "{separator}{name}={value}");
            separator = '&';
        }
    }
    let length = uri.len();
    if length > MAX_LINK {
        return Err(format!("The link would have {length} characters; at most {MAX_LINK} are allowed. Shorten the body or remove recipients. In a link a space takes 3 characters, a line break or an accented letter 6, and an emoji 12 or more."));
    }
    if length > LONG_LINK {
        notes.push(format!("The link has {length} characters. No standard sets a limit, but links above about {LONG_LINK} characters are reported to be cut off or to do nothing in some browsers and email programs, mainly on Windows. Shorten it, or test it where it will be used."));
    }

    let text = match (input.link_text.trim(), lists[0].as_slice()) {
        ("", [only]) => &only.shown,
        ("", _) => DEFAULT_TEXT,
        (typed, _) => typed,
    };
    let html = format!("<a href=\"{}\">{}</a>", escape_html(&uri), escape_html(text));
    let markdown = format!("[{}]({uri})", escape_markdown(text));
    let mut shown = lists.into_iter().map(|list| list.into_iter().map(|a| a.shown).collect());
    let mut next = || shown.next().unwrap_or_default();
    Ok(Link { length, html, markdown, to: next(), cc: next(), bcc: next(), notes, uri })
}

fn join(list: &[Address], f: impl Fn(&Address) -> String) -> String {
    list.iter().map(f).collect::<Vec<_>>().join(",")
}

/// Percent-encodes the UTF-8 bytes of everything except unreserved characters and `keep`.
fn encode(text: &str, keep: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) || keep.as_bytes().contains(&b) {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;")
}

/// A backslash before ASCII punctuation makes it plain text in CommonMark. Only characters that
/// can start something inside a link text get one.
fn escape_markdown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if "\\`*_[]<>&~|!$".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

fn control(field: &str, c: char) -> String {
    format!("{field} contains a control character (U+{:04X}). Remove it.", c as u32)
}

/// No line breaks: in a mail header they could start another header.
fn one_line(field: &str, text: &str) -> Result<(), String> {
    match text.chars().find(|c| c.is_control() || is_line_break(*c)) {
        Some(c) if is_line_break(c) => Err(format!("{field} contains a line break, which is only allowed in body. Write {field} on one line.")),
        Some('\t') => Err(format!("{field} contains a tab. Use a space instead.")),
        Some(c) => Err(control(field, c)),
        None => Ok(()),
    }
}

/// Every kind of line break as CR LF, as RFC 6068 section 5 requires.
fn crlf(body: &str) -> Result<String, String> {
    let mut out = String::with_capacity(body.len());
    let mut previous = '\0';
    for c in body.chars() {
        match c {
            '\n' if previous == '\r' => {}
            c if is_line_break(c) => out.push_str("\r\n"),
            c if c.is_control() && c != '\t' => return Err(control("body", c)),
            c => out.push(c),
        }
        previous = c;
    }
    Ok(out)
}

/// The first `%` with two hex digits, as in text that was encoded before.
fn escaped_byte(text: &str) -> Option<&str> {
    text.char_indices().filter(|(_, c)| *c == '%').find_map(|(i, _)| text.get(i..i + 3).filter(|s| s.bytes().skip(1).all(|b| b.is_ascii_hexdigit())))
}

const TAGS: [&str; 19] = ["a", "b", "br", "code", "div", "em", "font", "h1", "h2", "h3", "hr", "html", "i", "img", "li", "p", "span", "strong", "ul"];
const ENTITIES: [&str; 6] = ["&amp;", "&lt;", "&gt;", "&quot;", "&nbsp;", "&#39;"];

/// An HTML tag or entity in the text, as typed. `<jane@example.com>` is not one.
fn html_in(text: &str) -> Option<&str> {
    let tag = text.match_indices('<').find_map(|(i, _)| {
        let rest = &text[i + 1..];
        let name = rest.strip_prefix('/').unwrap_or(rest);
        let end = name.find(|c: char| !c.is_ascii_alphanumeric())?;
        // Only the start: an attribute can be long.
        let known = TAGS.iter().any(|t| t.eq_ignore_ascii_case(&name[..end])) && name[end..].starts_with(['>', ' ', '/']);
        known.then(|| &text[i..text.len() - name.len() + end])
    });
    tag.or_else(|| ENTITIES.into_iter().find(|e| text.contains(e)))
}

/// Text that is kept as typed although it may have been meant as code.
fn text_notes(subject: &str, body: &str, link_text: &str, notes: &mut Vec<String>) {
    for (field, text) in [("subject", subject), ("body", body)] {
        if let Some(found) = escaped_byte(text) {
            notes.push(format!("{field} contains {found}, and the reader will see exactly that. If {field} was already percent-encoded, enter the plain text instead."));
        }
    }
    for (field, text) in [("subject", subject), ("body", body)] {
        if text.contains("\\n") {
            notes.push(format!("{field} contains a backslash followed by n, which is kept as these two characters. For a new line enter a real line break in body."));
        }
    }
    for (field, text) in [("subject", subject), ("body", body), ("link_text", link_text)] {
        if let Some(found) = html_in(text) {
            notes.push(format!("{field} is plain text: the HTML in it ({found}) will be shown as typed."));
        }
    }
}

/// At most three entries, then a count.
fn some(items: &[String]) -> String {
    let first = items.iter().take(3).map(|s| clip(s)).collect::<Vec<_>>().join(", ");
    match items.len() {
        0..=3 => first,
        n => format!("{first} and {} more", n - 3),
    }
}

/// Text for a message, shortened.
fn clip(text: &str) -> String {
    match text.char_indices().nth(80) {
        Some((i, _)) => format!("{}...", &text[..i]),
        None => text.to_string(),
    }
}
