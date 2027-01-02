//! Lines and their words.

use std::borrow::Cow;

use crate::entry::looks_like_entry;
use crate::ip::{address, clip, digits};

/// Most words on one line; more would not fit in the memory of a block.
pub const MAX_WORDS: usize = 200_000;
/// Words are cut after this many characters. No entry is that long.
const MAX_WORD: usize = 200;

#[derive(Debug)]
pub struct Word {
    pub text: String,
    /// Behind a comma, semicolon or bar.
    pub comma: bool,
    /// Behind an arrow such as `->` or `>`, which points from one address to another.
    pub arrow: bool,
    /// Behind `=`, `:`, `[`, `{` or `(`, which begin a list.
    pub opens: bool,
    /// Number of the brace or parenthesis it is in; 0 is outside.
    pub group: usize,
    /// Written as ip4:… or ip6:…, as in an SPF record.
    pub spf: bool,
}

/// One kind of line end and hyphen, without invisible characters.
pub fn tidy(text: &str) -> Cow<'_, str> {
    if text.is_ascii() && !text.contains(['\r', '\\']) {
        return text.into();
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                chars.next_if_eq(&'\n');
                out.push('\n');
            }
            '\u{85}' | '\u{2028}' | '\u{2029}' => out.push('\n'),
            '\u{feff}' | '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{ad}' => {}
            '\u{2010}'..='\u{2015}' | '−' | '－' => out.push('-'),
            _ => out.push(c),
        }
    }
    // "a\nb" typed on a command line.
    if !out.contains('\n') && out.contains("\\n") {
        out = out.replace("\\r\\n", "\n").replace("\\n", "\n");
    }
    out.into()
}

pub fn is_comment(line: &str) -> bool {
    line.starts_with(['#', ';']) || line.starts_with("//") || line == "!" || line.strip_prefix('!').is_some_and(|r| r.starts_with(char::is_whitespace))
}

/// The line without a comment at its end, and whether there was one.
pub fn cut_comment(line: &str) -> (&str, bool) {
    let hash = line.find('#');
    let slashes = line.match_indices("//").map(|(i, _)| i).find(|&i| line[..i].ends_with(char::is_whitespace));
    match hash.into_iter().chain(slashes).min() {
        Some(i) => (&line[..i], !line[i..].trim_matches(['#', '/', ' ']).is_empty()),
        None => (line, false),
    }
}

pub fn split(line: &str) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    let (mut comma, mut opens, mut arrow, mut group, mut groups) = (false, false, false, 0, 0);
    // Inside <...>, and behind the `<` of an arrow such as `<-`.
    let (mut angle, mut tail) = (false, false);
    let mut start = None;
    for (i, c) in line.char_indices().chain([(line.len(), ' ')]) {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | ':' | '/') {
            tail = false;
            start.get_or_insert(i);
            continue;
        }
        if out.len() > MAX_WORDS {
            break;
        }
        if tail && c == '-' {
            continue;
        }
        tail = false;
        let comma_like = matches!(c, ',' | ';' | '|' | '，' | '、' | '；');
        let arrow_sign = matches!(c, '\u{2190}'..='\u{21ff}' | '\u{2794}'..='\u{27be}' | '\u{27f0}'..='\u{27ff}');
        let edge = c.is_whitespace() || comma_like || arrow_sign || "\"'`“”‘’„«»<>(){}=\\•·".contains(c);
        if !edge {
            start.get_or_insert(i);
            continue;
        }
        if let Some(s) = start.take() {
            // The dashes of an arrow are no range: 10.0.0.1 -> 10.0.0.9
            let word = if c == '>' { line[s..i].trim_end_matches('-') } else { &line[s..i] };
            push(word, &mut out, &mut comma, &mut opens, &mut arrow, group);
        }
        match c {
            _ if comma_like => comma = true,
            _ if arrow_sign => arrow = true,
            '<' if line[i + 1..].starts_with(['-', '=']) => (arrow, tail) = (true, true),
            '<' => angle = true,
            '>' => {
                // The > of <10.0.0.1> or of a tag is no arrow.
                arrow |= !angle || line[..i].ends_with(['-', '=']);
                angle = false;
            }
            '=' => opens = true,
            '(' | '{' => {
                groups += 1;
                (group, opens) = (groups, true);
            }
            ')' | '}' => group = 0,
            _ => {}
        }
    }
    out
}

fn push(raw: &str, out: &mut Vec<Word>, comma: &mut bool, opens: &mut bool, arrow: &mut bool, group: usize) {
    let mut w = raw;
    // [a, b] as a list; [::1]:443 keeps its brackets.
    if w.starts_with('[') && !w.contains(']') {
        w = w.trim_start_matches('[');
        *opens = true;
    }
    if w.ends_with(']') && !w.contains('[') {
        w = w.trim_end_matches(']');
    }
    if w.is_empty() {
        return;
    }
    let mut text = clip(w, MAX_WORD);
    if text.contains('[') {
        text = text.replace("[.]", ".").replace("[:]", ":");
    }
    // +10.0.0.0/8 in a patch.
    if let Some(rest) = text.strip_prefix('+').filter(|r| !r.is_empty()) {
        text = rest.to_string();
    }
    let mut spf = false;
    if let Some((key, rest)) = text.split_once(':') {
        let ip_key = ["ip4", "ip6", "ipv4", "ipv6", "ip"].iter().any(|k| key.eq_ignore_ascii_case(k));
        let v4_start = rest.starts_with(|c: char| c.is_ascii_digit()) && !rest.contains(':') && looks_like_entry(rest);
        if !rest.is_empty() && !key.is_empty() && (ip_key || v4_start && key.chars().all(|c| c.is_ascii_alphabetic() || c == '_')) {
            spf = ip_key;
            text = rest.to_string();
        }
    }
    // A full stop or colon behind an address.
    if let Some(s) = text.strip_suffix(['.', ':']) {
        let a = s.split(['/', '-']).next().unwrap_or("");
        if !s.ends_with(':') && address(a).is_ok() && (text.ends_with('.') || s.contains('/') || !s.contains(':')) {
            text = s.to_string();
        }
    }
    let ends_with_colon = raw.ends_with(':');
    out.push(Word { text, comma: std::mem::take(comma), arrow: std::mem::take(arrow), opens: std::mem::take(opens), group, spf });
    *opens = ends_with_colon;
}

/// Words that say nothing: marks, and joining words.
pub fn is_neutral(w: &str) -> bool {
    !w.chars().any(char::is_alphanumeric) || ["and", "or", "plus"].iter().any(|k| w.eq_ignore_ascii_case(k))
}

/// `1.` or `2)` at the start of a numbered list.
pub fn is_list_number(w: &str) -> bool {
    w.strip_suffix(['.', ')', ':']).is_some_and(digits)
}
