//! Reads what people paste: a bare record, a quoted one, or lines from a zone file, `dig` or
//! `nslookup`.
use crate::tags::{is_known, show};

pub struct Record {
    /// Owner name in front of the record, as written.
    pub name: Option<String>,
    pub text: String,
    /// Length of each quoted string; empty for a record without quotes.
    pub strings: Vec<usize>,
    /// Byte offsets in `text` where two quoted strings were joined.
    pub joins: Vec<usize>,
    /// The word TXT was in front of the record, as in a zone file.
    pub typed: bool,
    /// Lines that were joined because the break was next to a separator.
    pub wrapped: usize,
    /// `\;` was read as `;`.
    pub unescaped: bool,
}

/// What the owner name says about the record.
#[derive(Clone, PartialEq, Debug)]
pub enum Place {
    /// `_dmarc.<domain>`; `None` if only `_dmarc` was given.
    Policy(Option<String>),
    /// `<domain>._report._dmarc.<receiver>`, which allows reports about another domain.
    Authorization { about: String, receiver: Option<String> },
    /// A name without `_dmarc`.
    Wrong(String),
}

pub fn blank(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

fn wsp(s: &str) -> &str {
    s.trim_matches([' ', '\t'])
}

/// Value of the `v` tag if it is the first one.
pub fn version(text: &str) -> Option<&str> {
    let first = text.split(';').next().unwrap_or("");
    let (name, value) = first.split_once('=')?;
    wsp(name).eq_ignore_ascii_case("v").then(|| wsp(value))
}

/// RFC 9989, section 4.7: first tag, and the value is case-sensitive.
pub fn has_version(text: &str) -> bool {
    !text.starts_with([' ', '\t']) && version(text) == Some("DMARC1")
}

/// A record that was meant for DMARC, even if receivers would ignore it.
fn resembles_dmarc(text: &str) -> bool {
    match version(text) {
        Some(v) => v.get(..5).is_some_and(|v| v.eq_ignore_ascii_case("dmarc")) || v == "1",
        None => has_known_tag(text),
    }
}

fn has_known_tag(text: &str) -> bool {
    text.split(';').any(|part| part.split_once('=').is_some_and(|(name, _)| is_known(&wsp(name).to_ascii_lowercase())))
}

fn starts_with_tag(line: &str) -> bool {
    line.split(';').next().is_some_and(has_known_tag)
}

/// Where `v=DMARC` (or `v = DMARC`) starts as a word of its own.
fn find_version(line: &str) -> Option<usize> {
    let lower = line.to_ascii_lowercase();
    let found = lower.match_indices('v').map(|(i, _)| i).find(|&i| {
        let before = lower.get(..i).unwrap_or("");
        let after = lower.get(i + 1..).unwrap_or("").trim_start_matches([' ', '\t']);
        (before.is_empty() || before.ends_with(blank)) && after.strip_prefix('=').is_some_and(|v| v.trim_start_matches([' ', '\t']).starts_with("dmarc"))
    });
    found
}

enum Line {
    Record(Record),
    /// No quotes and no version: a wrapped line, or something else entirely.
    Loose(String),
}

fn bare(name: Option<String>, text: &str, typed: bool) -> Record {
    let unescaped = text.contains("\\;");
    Record { name, text: text.replace("\\;", ";"), strings: vec![], joins: vec![], typed, wrapped: 0, unescaped }
}

fn lines(text: &str) -> Result<Vec<Line>, String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut out: Vec<Line> = Vec::new();
    let mut rest = text.as_str();
    loop {
        rest = rest.trim_start_matches(blank);
        if rest.is_empty() {
            return Ok(out);
        }
        let end = rest.find('\n').unwrap_or(rest.len());
        let line = rest[..end].trim_end_matches(blank);
        let starts_record = find_version(line) == Some(0) || starts_with_tag(line);
        if let Some(Line::Record(r)) = out.last_mut().filter(|_| find_version(line).is_none() && !line.contains('"')) {
            // Next to a separator, a line break means the same as a space or as nothing.
            if r.strings.is_empty() && (r.text.ends_with([';', ',']) || line.starts_with([';', ','])) && !line.starts_with(";;") {
                r.unescaped |= line.contains("\\;");
                r.text.push(' ');
                r.text.push_str(&line.replace("\\;", ";"));
                r.wrapped += 1;
                rest = &rest[end..];
                continue;
            }
        }
        if line.starts_with(';') || is_nslookup_header(line) {
            rest = &rest[end..];
        } else if starts_record {
            if line.contains('"') {
                return Err(format!("There are quotation marks inside the record {}. Remove them, or put the whole record in one pair of quotes.", show(line)));
            }
            out.push(Line::Record(bare(None, line, false)));
            rest = &rest[end..];
        } else {
            let (record, used) = zone_line(rest)?;
            out.push(record);
            rest = &rest[used..];
        }
    }
}

fn is_nslookup_header(line: &str) -> bool {
    !line.contains('"') && ["server:", "address:", "non-authoritative answer:"].iter().any(|h| line.get(..h.len()).is_some_and(|l| l.eq_ignore_ascii_case(h)))
}

/// `[name] [ttl] [class] [TXT] "string" "string"`, also over several lines in parentheses.
/// Returns the number of bytes read.
fn zone_line(text: &str) -> Result<(Line, usize), String> {
    let (mut prefix, mut strings) = (String::new(), Vec::<String>::new());
    let (mut quoted, mut open, mut closed, mut used) = (false, false, false, 0);
    while let Some(c) = text[used..].chars().next() {
        // nslookup on Windows puts the text on the line after `text =`.
        if c == '\n' && !quoted && !open && !(strings.is_empty() && ends_with_text(&prefix)) {
            break;
        }
        used += c.len_utf8();
        if quoted {
            let current = strings.last_mut().expect("a string was opened");
            match c {
                '"' => quoted = false,
                '\n' => return Err("A quoted string goes over a line break. Put each quoted string on one line; it is not clear whether the break stands for a space.".into()),
                '\\' => {
                    let Some(next) = text[used..].chars().next() else { break };
                    if next.is_ascii_digit() {
                        let code: String = text[used..].chars().take(3).collect();
                        let byte = if code.len() == 3 { code.parse::<u8>().ok() } else { None };
                        current.push(byte.ok_or_else(|| format!("\\{} is not a valid escape. In a zone file a backslash is followed by one character or by three digits up to 255.", code.escape_default()))? as char);
                        used += code.len();
                    } else {
                        current.push(next);
                        used += next.len_utf8();
                    }
                }
                _ => current.push(c),
            }
            continue;
        }
        match c {
            '"' => {
                quoted = true;
                strings.push(String::new());
            }
            '(' if !open && !closed && (prefix.is_empty() || prefix.ends_with(blank)) => open = true,
            ')' if open => (open, closed) = (false, true),
            // A comment, up to the end of the line.
            ';' if !strings.is_empty() || open || closed => used += text[used..].find('\n').unwrap_or(text.len() - used),
            _ if open && strings.is_empty() && !blank(c) => return Err("The text in parentheses has no quotes. In a zone file everything after a semicolon would then be a comment. Put the record in quotes, or paste only the record itself.".into()),
            _ if strings.is_empty() => prefix.push(c),
            _ if blank(c) => {}
            _ => return Err(format!("There is text outside the quotes after {}. Put the whole record in quotes, or use no quotes at all.", show(strings.last().map_or("", |s| s)))),
        }
    }
    if quoted {
        return Err("A quotation mark is not closed. Put the whole record in one pair of quotes, or use no quotes at all.".into());
    }
    if open {
        return Err("A parenthesis is not closed. Paste the whole entry, or only the record itself.".into());
    }
    if strings.is_empty() {
        let line = prefix.trim_end_matches(blank);
        let Some(at) = find_version(line) else { return Ok((Line::Loose(line.into()), used)) };
        let (name, typed) = owner(&line[..at])?;
        return Ok((Line::Record(bare(name, &line[at..], typed)), used));
    }
    let (name, typed) = owner(&prefix)?;
    let (mut text, mut joins) = (String::new(), Vec::new());
    for s in &strings {
        if !text.is_empty() {
            joins.push(text.len());
        }
        text.push_str(s);
    }
    Ok((Line::Record(Record { name, text, strings: strings.iter().map(|s| s.chars().count()).collect(), joins, typed, wrapped: 0, unescaped: false }), used))
}

fn ends_with_text(prefix: &str) -> bool {
    prefix.trim_end_matches(blank).strip_suffix('=').is_some_and(|p| p.trim_end_matches(blank).to_ascii_lowercase().ends_with("text"))
}

/// The part in front of the record: name, TTL, class and type in any order, all optional.
fn owner(prefix: &str) -> Result<(Option<String>, bool), String> {
    let (mut typed, mut class, mut ttl, mut names) = (false, false, false, Vec::new());
    for word in prefix.split(blank).filter(|w| !w.is_empty() && *w != "=") {
        let is = |w: &str| word.trim_end_matches([':', '=']).eq_ignore_ascii_case(w);
        let digits = word.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        if !typed && is("TXT") {
            typed = true;
        } else if !class && is("IN") {
            class = true;
        } else if !ttl && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            ttl = true;
        } else if !is("descriptive") && !is("text") {
            names.push(word.trim_end_matches([':', '=']));
        }
    }
    match names[..] {
        [] => Ok((None, typed)),
        [name] if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || "-_.*@".contains(c)) => Ok((Some(name.into()), typed)),
        _ => Err(format!("The text {} in front of the record cannot be read. Paste only the record, which starts with v=DMARC1.", show(prefix.trim_matches(blank)))),
    }
}

/// The one DMARC record in the input, and the texts of other records that were left out.
pub fn main_record(text: &str) -> Result<(Record, Vec<String>), String> {
    let (mut good, mut bad, mut other, mut loose) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for line in lines(text)? {
        match line {
            Line::Record(r) if has_version(&r.text) => good.push(r),
            // Quoted and without a version, it can also be the second part of the record.
            Line::Record(r) if resembles_dmarc(&r.text) && (version(&r.text).is_some() || r.strings.is_empty()) => bad.push(r),
            Line::Record(r) => other.push(r),
            Line::Loose(l) => loose.push(l),
        }
    }
    if good.len() > 1 {
        return Err(format!("There are {} DMARC records here. If they belong to the same name, receivers discard all of them, and the domain has no DMARC policy: keep only one. If they belong to different names, check them one at a time.", good.len()));
    }
    if good.is_empty() && bad.is_empty() {
        if let Some(at) = other.iter().position(|r| has_known_tag(&r.text) && version(&r.text).is_none()) {
            bad.push(other.remove(at));
        }
    }
    let (mut ignored, mut tags): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let record = match (good.pop(), bad.len()) {
        (Some(r), _) => {
            let (rest, records): (Vec<Record>, Vec<Record>) = bad.into_iter().partition(|r| version(&r.text).is_none());
            tags.extend(rest.into_iter().map(|r| r.text));
            ignored.extend(records.into_iter().map(|r| r.text));
            r
        }
        (None, 1) => bad.remove(0),
        (None, 0) => {
            let first = loose.first().map(String::as_str).or(other.first().map(|r| r.text.as_str())).unwrap_or("");
            return Err(not_dmarc(first));
        }
        (None, n) => return Err(format!("None of the {n} records starts with exactly v=DMARC1. Check them one at a time.")),
    };
    // `v=DMARC1; p=none`, and on the next line `rua=...`.
    let wrapped = tags.first().or(loose.first());
    if let Some(l) = wrapped {
        return Err(format!("The line {} does not belong to a record. If the record was wrapped, write it on one line, with a semicolon between the tags: it is not clear whether the line break stands for a space. Otherwise remove that line.", show(l)));
    }
    if let Some(r) = other.iter().find(|r| r.name.is_none() && version(&r.text).is_none() && (has_known_tag(&r.text) || r.text.trim_start().get(..7).is_some_and(|m| m.eq_ignore_ascii_case("mailto:")))) {
        return Err(format!("The line {} could be the second part of the DMARC record or a different TXT record. If it is a part, write all quoted parts on one line. Otherwise remove it.", show(&r.text)));
    }
    ignored.extend(other.into_iter().map(|r| r.text));
    Ok((record, ignored))
}

fn not_dmarc(first: &str) -> String {
    let lower = first.trim_start().to_ascii_lowercase();
    let version = version(&lower).unwrap_or("");
    let what = if first.is_empty() {
        return "Enter a DMARC record, such as v=DMARC1; p=none; rua=mailto:dmarc@example.com".into();
    } else if version.starts_with("spf1") {
        "This is an SPF record, not a DMARC record."
    } else if version == "dkim1" {
        "This is a DKIM record, not a DMARC record."
    } else if version == "bimi1" {
        "This is a BIMI record, not a DMARC record."
    } else {
        "This is not a DMARC record, and receivers would ignore it."
    };
    let odd = first.chars().find(|c| !c.is_ascii()).map(|c| format!(" It contains {}.", crate::tags::char_name(c))).unwrap_or_default();
    let query = match domain(first) {
        Ok(Place::Policy(Some(d))) => format!(" You can look it up with: dig +short TXT _dmarc.{d}"),
        _ => String::new(),
    };
    format!("{what} A DMARC record starts with exactly v=DMARC1; the input starts with {}.{odd} A domain name alone is not enough: this tool does not query DNS, so paste the text of the record.{query}", show(first))
}

/// Splits an owner name. `None` if it is not a possible host name.
fn place(name: &str) -> Option<Place> {
    let name = name.strip_suffix('.').unwrap_or(name).to_ascii_lowercase();
    if name == "@" {
        return Some(Place::Wrong(name));
    }
    let labels: Vec<&str> = name.split('.').collect();
    let ok = name.len() <= 253 && labels.iter().enumerate().all(|(i, l)| is_label(l) || i == 0 && *l == "*");
    if !ok {
        return None;
    }
    let after = |at: usize| labels.get(at..).filter(|l| !l.is_empty()).map(|l| l.join("."));
    Some(match labels.iter().position(|l| *l == "_dmarc") {
        Some(0) => Place::Policy(after(1)),
        Some(at) if at >= 2 && labels[at - 1] == "_report" => Place::Authorization { about: labels[..at - 1].join("."), receiver: after(at + 1) },
        _ => Place::Wrong(name),
    })
}

pub fn is_label(l: &str) -> bool {
    (1..=63).contains(&l.len()) && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The name in front of the record.
pub fn record_place(name: &str) -> Result<Place, String> {
    place(name).ok_or_else(|| format!("The name {} in front of the record is not a possible DNS name. A DMARC record has a name such as _dmarc.example.com.", show(name)))
}

/// The `domain` parameter: a plain domain, or the name of the record.
pub fn domain(text: &str) -> Result<Place, String> {
    let text = text.trim();
    let fail = |why: &str| Err(format!("domain: {} {why} Enter the domain that the record is for, such as example.com.", show(text)));
    if text.contains('@') {
        return fail("is an email address.");
    }
    if text.contains("://") || text.contains('/') {
        return fail("is a web address.");
    }
    if !text.is_ascii() {
        return fail("has characters outside ASCII. Write international domain names in their xn-- form.");
    }
    match place(text) {
        Some(Place::Wrong(d)) if d.contains('.') && !d.starts_with('*') => Ok(Place::Policy(Some(d))),
        Some(Place::Wrong(_)) | None => fail("is not a full domain name."),
        Some(Place::Policy(None)) => fail("has no domain after _dmarc."),
        Some(p) => Ok(p),
    }
}
