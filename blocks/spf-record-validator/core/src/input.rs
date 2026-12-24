//! Reads what people paste: a bare record, a quoted one, or lines from a zone file or `dig`.
use crate::terms::{looks_like_term, show};

pub struct Record {
    /// Owner name in front of the record, in lower case and without the final dot.
    pub name: Option<String>,
    pub text: String,
    /// Length of each quoted string; empty for a record without quotes.
    pub strings: Vec<usize>,
    /// Byte offsets in `text` where two quoted strings were joined.
    pub joins: Vec<usize>,
    pub kind: Option<Type>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Type {
    Txt,
    Spf,
}

pub enum Line {
    Record(Record),
    /// No quotes and no `v=spf`: a wrapped line, or something else entirely.
    Loose(String),
}

fn blank(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

pub fn has_version(text: &str) -> bool {
    text.split(' ').next().is_some_and(|v| v.eq_ignore_ascii_case("v=spf1"))
}

pub fn starts_like_spf(text: &str) -> bool {
    text.trim_start_matches(blank).get(..5).is_some_and(|v| v.eq_ignore_ascii_case("v=spf"))
}

/// Where `v=spf` starts as a word of its own.
fn find_version(line: &str) -> Option<usize> {
    let lower = line.to_ascii_lowercase();
    let found = lower.match_indices("v=spf").map(|(i, _)| i).find(|&i| lower.get(..i).is_some_and(|before| before.is_empty() || before.ends_with(blank)));
    found
}

pub fn lines(text: &str) -> Result<Vec<Line>, String> {
    let text = text.replace("\r\n", "\n");
    let mut out = Vec::new();
    let mut rest = text.as_str();
    while !rest.is_empty() {
        rest = rest.trim_start_matches(blank);
        let end = rest.find('\n').unwrap_or(rest.len());
        let line = rest[..end].trim_end_matches(blank);
        if line.is_empty() || line.starts_with(';') {
            rest = &rest[end..];
        } else if starts_like_spf(line) {
            if line.contains('"') {
                return Err(format!("There are quotation marks inside the record {}. Remove them, or put the whole record in one pair of quotes.", show(line)));
            }
            out.push(Line::Record(Record { name: None, text: line.into(), strings: vec![], joins: vec![], kind: None }));
            rest = &rest[end..];
        } else {
            let (record, used) = zone_line(rest)?;
            out.push(record);
            rest = &rest[used..];
        }
    }
    Ok(out)
}

/// `[name] [ttl] [class] [TXT] "string" "string"`, also over several lines in parentheses.
/// Returns the number of bytes read.
fn zone_line(text: &str) -> Result<(Line, usize), String> {
    let (mut prefix, mut strings) = (String::new(), Vec::<String>::new());
    let (mut quoted, mut open, mut used) = (false, false, 0);
    while let Some(c) = text[used..].chars().next() {
        if c == '\n' && !quoted && !open {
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
                        current.push(byte.ok_or_else(|| format!("\\{} is not a valid escape. In a zone file a backslash is followed by one character or by three digits up to 255.", show(&code)))? as char);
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
            '(' if !open && (prefix.is_empty() || prefix.ends_with(blank)) => open = true,
            ')' if open => open = false,
            // A comment, up to the end of the line.
            ';' if !strings.is_empty() || open => used += text[used..].find('\n').unwrap_or(text.len() - used),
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
        let (name, kind) = owner(&line[..at])?;
        return Ok((Line::Record(Record { name, text: line[at..].into(), strings: vec![], joins: vec![], kind }), used));
    }
    let (name, kind) = owner(&prefix)?;
    let (mut text, mut joins) = (String::new(), Vec::new());
    for s in &strings {
        if !text.is_empty() {
            joins.push(text.len());
        }
        text.push_str(s);
    }
    Ok((Line::Record(Record { name, text, strings: strings.iter().map(|s| s.chars().count()).collect(), joins, kind }), used))
}

/// The part in front of the record: name, TTL, class and type, all optional.
fn owner(prefix: &str) -> Result<(Option<String>, Option<Type>), String> {
    let mut words: Vec<&str> = prefix.split(blank).filter(|w| !w.is_empty()).collect();
    let mut kind = None;
    let last_is = |words: &[&str], w: &str| words.last().is_some_and(|l| l.trim_end_matches([':', '=']).eq_ignore_ascii_case(w));
    if words.last() == Some(&"=") {
        words.pop();
    }
    if last_is(&words, "TXT") || last_is(&words, "text") {
        kind = Some(Type::Txt);
        words.pop();
    } else if last_is(&words, "SPF") {
        kind = Some(Type::Spf);
        words.pop();
    }
    if last_is(&words, "IN") {
        words.pop();
    }
    if words.last().is_some_and(|w| w.starts_with(|c: char| c.is_ascii_digit()) && w.trim_end_matches(|c: char| c.is_ascii_alphabetic()).bytes().all(|b| b.is_ascii_digit())) {
        words.pop();
    }
    if last_is(&words, "IN") {
        words.pop();
    }
    match words[..] {
        [] | ["@"] => Ok((None, kind)),
        [name] if name.chars().all(|c| c.is_ascii_alphanumeric() || "-_.*:=".contains(c)) => Ok((Some(domain_key(name.trim_end_matches([':', '=']))), kind)),
        _ => Err(format!("The text {} in front of the record cannot be read. Paste only the record, which starts with v=spf1.", show(prefix.trim_matches(blank)))),
    }
}

pub fn domain_key(name: &str) -> String {
    name.strip_suffix('.').unwrap_or(name).to_ascii_lowercase()
}

/// The one SPF record in the input, and how many other TXT records were left out.
pub fn main_record(text: &str) -> Result<(Record, usize), String> {
    let (mut good, mut bad, mut other, mut loose) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for line in lines(text)? {
        match line {
            Line::Record(r) if has_version(&r.text) => good.push(r),
            Line::Record(r) if starts_like_spf(&r.text) => bad.push(r),
            Line::Record(r) => other.push(r),
            Line::Loose(l) => loose.push(l),
        }
    }
    if good.len() > 1 {
        return Err(format!("There are {} SPF records here. If they belong to the same domain, every check fails with permerror, because a domain may have only one: merge them into one record. If they belong to different domains, check them one at a time.", good.len()));
    }
    // RFC 7208, section 4.5: records with another version are left out.
    let ignored = other.len() + if good.is_empty() { 0 } else { bad.len() };
    let record = match (good.pop(), bad.len()) {
        (Some(r), _) => r,
        (None, 1) => bad.remove(0),
        (None, 0) => {
            let first = loose.first().map(String::as_str).or(other.first().map(|r| r.text.as_str())).unwrap_or("");
            return Err(not_spf(first));
        }
        (None, n) => return Err(format!("None of the {n} records starts with exactly v=spf1 and a space. Check them one at a time.")),
    };
    if let Some(l) = loose.first() {
        return Err(format!("The line {} does not belong to a record. If the record was wrapped, write it on one line: it is not clear whether the line break stands for a space. Otherwise remove that line.", show(l)));
    }
    if let Some(r) = other.iter().find(|r| r.name.is_none() && r.text.split(' ').any(looks_like_term)) {
        return Err(format!("The line {} could be the second part of the SPF record or a different TXT record. If it is a part, write all quoted parts on one line. Otherwise remove it.", show(&r.text)));
    }
    Ok((record, ignored))
}

fn not_spf(first: &str) -> String {
    let lower = first.to_ascii_lowercase();
    let what = if first.is_empty() {
        return "Enter an SPF record, such as v=spf1 include:_spf.example.com ~all".into();
    } else if lower.starts_with("v=dmarc1") {
        "This is a DMARC record, not an SPF record."
    } else if lower.starts_with("v=dkim1") {
        "This is a DKIM record, not an SPF record."
    } else {
        "This is not an SPF record, and receivers would ignore it."
    };
    let odd = first.chars().find(|c| !c.is_ascii()).map(|c| format!(" It contains {}.", crate::terms::char_name(c))).unwrap_or_default();
    format!("{what} An SPF record starts with exactly v=spf1 and a space; the input starts with {}.{odd} A domain name alone is not enough: this tool does not query DNS, so paste the text of the record.", show(first))
}

/// The records behind include and redirect, each with its domain.
pub fn included(text: &str) -> Result<Vec<(String, Record)>, String> {
    let mut out: Vec<(String, Record)> = Vec::new();
    let mut names = std::collections::HashSet::new();
    for line in lines(text)? {
        let record = match line {
            Line::Record(r) => r,
            Line::Loose(l) => return Err(format!("included_records: the line {} has no SPF record. Write one per line: the domain, a space and its record, such as _spf.example.com v=spf1 ip4:192.0.2.0/24 ~all", show(&l))),
        };
        if !has_version(&record.text) {
            if record.name.is_some() && !starts_like_spf(&record.text) {
                continue; // Another TXT record of that domain.
            }
            return Err(format!("included_records: {} is not an SPF record: it must start with exactly v=spf1 and a space.", show(&record.text)));
        }
        let Some(name) = record.name.clone() else {
            return Err(format!("included_records: the domain is missing in front of {}. Write one per line: the domain, a space and its record.", show(&record.text)));
        };
        if !names.insert(name.clone()) {
            return Err(format!("included_records: there are two SPF records for {}. A domain may have only one; with two, receivers return permerror.", show(&name)));
        }
        out.push((name, record));
    }
    Ok(out)
}
