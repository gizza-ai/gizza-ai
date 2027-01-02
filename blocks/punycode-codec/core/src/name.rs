//! One item of the list: find the host, convert it label by label, check the whole name.
use crate::input::{self, Kind, Parts};
use crate::label::{self, problem, Problem};
use crate::uni::{self, quote};
use crate::Direction;
use idna::punycode;
use serde::Serialize;

pub const MAX_NAME: usize = 253;
/// No valid name is longer, even with decomposed letters. Keeps the work per name small.
pub const MAX_HOST_CHARS: usize = 1_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Label {
    pub input: String,
    /// How the label was written: ascii, unicode or punycode (xn--).
    pub form: &'static str,
    pub unicode: Option<String>,
    pub ascii: Option<String>,
    pub scripts: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Name {
    pub input: String,
    pub kind: Kind,
    pub host: String,
    pub valid: bool,
    /// What `result` is: to_ascii, to_unicode, or none if the name is all ASCII without xn--.
    pub direction: &'static str,
    pub result: Option<String>,
    pub unicode: Option<String>,
    pub ascii: Option<String>,
    /// The whole URL or address with the host replaced by `result`.
    pub full: Option<String>,
    pub error: Option<Problem>,
    pub idna2008_valid: bool,
    pub idna2008_reason: Option<String>,
    pub idna2003_ascii: Option<String>,
    pub labels: Vec<Label>,
    pub notes: Vec<String>,
}

pub fn convert(item: &str, direction: Direction) -> Name {
    let parts = input::parts(item);
    let mut notes = Vec::new();
    let mut host = parts.host.to_string();
    if let Some(decoded) = input::percent_decode(&host) {
        notes.push(format!("The percent-encoded host {} was read as {}.", quote(&host), quote(&decoded)));
        host = decoded;
    }
    let mut name = Name {
        input: item.into(),
        kind: parts.kind,
        host: host.clone(),
        valid: false,
        direction: "none",
        result: None,
        unicode: None,
        ascii: None,
        full: None,
        error: None,
        idna2008_valid: false,
        idna2008_reason: None,
        idna2003_ascii: None,
        labels: Vec::new(),
        notes,
    };
    match fill(&mut name, &host, direction) {
        Ok(()) => {
            name.valid = true;
            extra_notes(&mut name, &parts, &host);
        }
        Err(e) => {
            if e.code != "ip_address" {
                part_note(&mut name.notes, &parts);
            }
            name.error = Some(e);
        }
    }
    name
}

fn fill(name: &mut Name, host: &str, direction: Direction) -> Result<(), Problem> {
    if host.is_empty() {
        return Err(problem("no_host", format!("{} has no host name", quote(&name.input))));
    }
    if input::is_ipv6(host) {
        return Err(problem("ip_address", format!("{} is an IPv6 address, not a domain name; there is nothing to convert", quote(host))));
    }
    if input::has_entity(host) {
        return Err(problem("html_entity", format!("{} contains an HTML entity. Write the character itself, such as ü for &uuml;", quote(host))));
    }
    let count = host.chars().count();
    if count > MAX_HOST_CHARS {
        return Err(problem("name_too_long", format!("the name has {count} characters; a domain name has at most {MAX_NAME} in ASCII form")));
    }
    // Without the dot of the DNS root at the end.
    let trimmed = host.strip_suffix(input::DOTS).filter(|t| !t.is_empty()).unwrap_or(host);
    let mapped = uni::map(trimmed);
    let mapped: Vec<String> = mapped.split('.').map(String::from).collect();
    // UTS 46 maps exactly the characters in DOTS to a full stop, so both lists have the same length.
    let raw: Vec<String> = input::labels(trimmed).into_iter().map(String::from).collect();
    let mut first_error = None;
    for (r, m) in raw.iter().zip(&mapped) {
        let form = if m.starts_with("xn--") {
            "punycode"
        } else if r.is_ascii() {
            "ascii"
        } else {
            "unicode"
        };
        let (unicode, ascii, error) = match label::convert(r, m) {
            Ok((u, a)) => (Some(u), Some(a), None),
            Err(p) => {
                let message = p.message.clone();
                first_error.get_or_insert(p);
                (None, None, Some(message))
            }
        };
        if let (Some(note), None) = (input::mapping_note(r, m), &error) {
            name.notes.push(note);
        }
        let scripts = uni::scripts(unicode.as_deref().unwrap_or(m));
        name.labels.push(Label { input: r.clone(), form, unicode, ascii, scripts, error });
    }
    if let Some(p) = first_error {
        return Err(p);
    }
    let (Some(ascii), Some(unicode)) = (label::to_ascii(host), label::to_unicode(host)) else {
        // Each label is fine by itself, so the Bidi rule for the whole name is the reason.
        let labels: Vec<String> = name.labels.iter().filter_map(|l| l.unicode.clone()).collect();
        return Err(label::explain_bidi(&labels).unwrap_or_else(|| problem("refused", format!("{} breaks a rule of UTS 46", quote(host)))));
    };
    let length = ascii.trim_end_matches('.').len();
    if length > MAX_NAME {
        return Err(problem("name_too_long", format!("the name has {length} bytes in ASCII form; the DNS allows at most {MAX_NAME}")));
    }
    let encoded = name.labels.iter().any(|l| l.form == "punycode");
    let to_unicode = match direction {
        Direction::ToAscii => false,
        Direction::ToUnicode => true,
        Direction::Auto => encoded && host.is_ascii(),
    };
    if direction == Direction::Auto && encoded && !host.is_ascii() {
        name.notes.push("The name has both xn-- labels and Unicode labels. The result is the ASCII form; for the Unicode form, set direction to to_unicode.".into());
    }
    if ascii != unicode {
        name.direction = if to_unicode { "to_unicode" } else { "to_ascii" };
    }
    name.result = Some(if to_unicode { unicode.clone() } else { ascii.clone() });
    name.idna2003_ascii = label::transitional(&unicode).filter(|t| *t != ascii);
    name.idna2008_reason = name.labels.iter().filter_map(|l| l.unicode.as_deref()).find_map(label::strict_reason);
    name.idna2008_valid = name.idna2008_reason.is_none();
    name.unicode = Some(unicode);
    name.ascii = Some(ascii);
    Ok(())
}

fn part_note(notes: &mut Vec<String>, parts: &Parts) {
    match parts.kind {
        Kind::Domain => {}
        Kind::Email => {
            let mut note = "Only the domain of the e-mail address was converted, not the part before the @.".to_string();
            if !parts.before.is_ascii() {
                note.push_str(" That part has non-ASCII characters and no Punycode form; it works only with mail servers that support SMTPUTF8 (RFC 6531).");
            }
            notes.push(note);
        }
        Kind::Url => {
            let mut note = "Only the host of the URL was converted; the rest was not changed.".to_string();
            if parts.after.contains([',', ';', '\u{3001}', '\u{FF0C}', '\u{FF1B}']) {
                note.push_str(" The comma or semicolon after the host was read as part of the URL; put other names on their own lines.");
            }
            if parts.before.ends_with('@') {
                note.push_str(" The part before the @ is a user name, not the host.");
            }
            notes.push(note);
        }
    }
}

fn extra_notes(name: &mut Name, parts: &Parts, host: &str) {
    if let (Some(result), true) = (&name.result, parts.kind != Kind::Domain) {
        name.full = Some(format!("{}{result}{}", parts.before, parts.after));
    }
    part_note(&mut name.notes, parts);
    let ascii = name.ascii.clone().unwrap_or_default();
    if let Some(dot) = host.chars().find(|c| input::DOTS[1..].contains(c)) {
        name.notes.push(format!("The full stop {} separates labels like an ordinary dot.", uni::show(dot)));
    }
    if ascii.ends_with('.') {
        name.notes.push("The dot at the end stands for the DNS root and was kept.".into());
    }
    if input::is_ipv4(ascii.trim_end_matches('.')) {
        name.notes.push("This is an IPv4 address, not a domain name; there is nothing to convert.".into());
    } else if name.labels.last().and_then(|l| l.ascii.as_deref()).is_some_and(|l| l.bytes().all(|b| b.is_ascii_digit())) {
        name.notes.push("The last label is a number. Browsers read such a host as an IPv4 address and refuse it if it is not a complete one.".into());
    }
    if let Some(old) = &name.idna2003_ascii {
        let unicode = name.unicode.as_deref().unwrap_or("");
        let which: Vec<String> = ['ß', 'ς', '\u{200C}', '\u{200D}'].into_iter().filter(|&c| unicode.contains(c)).map(uni::show).collect();
        name.notes.push(format!(
            "Two standards differ on {}. Current browsers use {} (non-transitional); software with the older rules (IDNA 2003 or transitional, such as the built-in idna codec of Python) turns the Unicode form into {}, which is a different name.",
            which.join(" and "), quote(&ascii), quote(old)
        ));
    }
    for l in &name.labels {
        if let Some(note) = l.unicode.as_deref().and_then(|u| script_note(u, &l.scripts)) {
            name.notes.push(note);
        }
    }
    if let ([only], Kind::Domain) = (name.labels.as_slice(), parts.kind) {
        if let Some(decoded) = only.ascii.as_deref().filter(|_| only.form == "ascii").and_then(missing_prefix) {
            name.notes.push(format!(
                "{} has no xn-- prefix, so it was read as a plain name. If it is raw Punycode, it stands for {}: add xn-- in front, or use mode raw.",
                quote(&only.input), quote(&decoded)
            ));
        }
    }
}

/// bcher-kva may be Punycode without its prefix: a few accented Latin letters in an ASCII word.
fn missing_prefix(label: &str) -> Option<String> {
    if !label.contains('-') {
        return None;
    }
    let decoded = punycode::decode_to_string(label)?;
    let latin = decoded.chars().filter(|c| !c.is_ascii()).all(|c| uni::own_script(c).as_deref() == Some("Latin"));
    let canonical = label::to_ascii(&decoded).is_some_and(|a| a.strip_prefix("xn--") == Some(label));
    (latin && canonical).then_some(decoded)
}

/// More than one script in a label, stated as a fact with the characters of each.
fn script_note(label: &str, scripts: &[String]) -> Option<String> {
    if scripts.len() < 2 {
        return None;
    }
    let listed: Vec<String> = scripts
        .iter()
        .map(|s| {
            let mut chars: Vec<char> = Vec::new();
            for c in label.chars().filter(|&c| uni::own_script(c).as_deref() == Some(s)) {
                if !chars.contains(&c) {
                    chars.push(c);
                }
            }
            let more = if chars.len() > 8 { ", ..." } else { "" };
            let shown: Vec<String> = chars.iter().take(8).map(|c| format!("{c} U+{:04X}", *c as u32)).collect();
            format!("{s} ({}{more})", shown.join(", "))
        })
        .collect();
    let all_in = |set: &[&str]| scripts.iter().all(|s| set.contains(&s.as_str()));
    let usual = if all_in(&["Han", "Hiragana", "Katakana", "Latin"]) && scripts.iter().any(|s| s.ends_with("kana") || s == "Hiragana") {
        " Japanese is normally written with such a mix."
    } else if all_in(&["Han", "Hangul", "Latin"]) && scripts.iter().any(|s| s == "Hangul") {
        " This mix is common in Korean."
    } else {
        ""
    };
    Some(format!("The label {} has characters of {} scripts: {}.{usual}", quote(label), scripts.len(), listed.join(", ")))
}
