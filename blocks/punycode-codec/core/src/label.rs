//! One label: its two forms, or the reason why it is refused. The idna crate decides; the
//! code here only finds the words for its refusal.
use crate::uni::{self, map_char, quote, show, Property};
use icu_properties::props::{BidiClass as B, JoiningType as J};
use idna::punycode;
use idna::uts46::{AsciiDenyList, DnsLength, Hyphens, Uts46};
use serde::Serialize;

pub const MAX_LABEL: usize = 63;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub code: &'static str,
    pub message: String,
}

pub fn problem(code: &'static str, message: String) -> Problem {
    Problem { code, message }
}

/// UTS 46 ToASCII with the flags of the URL Standard, without its length check.
pub fn to_ascii(name: &str) -> Option<String> {
    Uts46::new().to_ascii(name.as_bytes(), AsciiDenyList::URL, Hyphens::Allow, DnsLength::Ignore).ok().map(|s| s.into_owned())
}

pub fn to_unicode(name: &str) -> Option<String> {
    let (s, status) = Uts46::new().to_unicode(name.as_bytes(), AsciiDenyList::URL, Hyphens::Allow);
    status.ok().map(|()| s.into_owned())
}

/// The older reading: IDNA 2003, or UTS 46 with transitional processing.
pub fn transitional(unicode: &str) -> Option<String> {
    let mut mapped = String::with_capacity(unicode.len());
    for c in unicode.chars() {
        match c {
            'ß' | 'ẞ' => mapped.push_str("ss"),
            'ς' => mapped.push('σ'),
            '\u{200C}' | '\u{200D}' => {}
            c => mapped.push(c),
        }
    }
    (mapped != unicode).then(|| to_ascii(&mapped)).flatten()
}

/// Both forms (Unicode, ASCII) of a label. `raw` is the label as written, `mapped` after UTS 46.
pub fn convert(raw: &str, mapped: &str) -> Result<(String, String), Problem> {
    if mapped.is_empty() {
        let why = if raw.is_empty() { "" } else { ": it has only invisible characters, which are removed" };
        return Err(problem("empty_label", format!("there is an empty label{why}. Remove the extra dot, or write the missing part")));
    }
    let (Some(ascii), Some(unicode)) = (to_ascii(mapped), to_unicode(mapped)) else {
        return Err(explain(raw, mapped));
    };
    // UTS 46 validity criterion 4, which the idna crate does not check.
    if unicode.starts_with("xn--") {
        return Err(problem(
            "punycode_invalid",
            format!("{} decodes to {}, which again starts with xn--. UTS 46 does not allow that", quote(raw), quote(&unicode)),
        ));
    }
    if ascii.len() > MAX_LABEL {
        return Err(problem(
            "label_too_long",
            format!("the label {} has {} bytes in ASCII form; the DNS allows at most {MAX_LABEL}", quote(raw), ascii.len()),
        ));
    }
    Ok((unicode, ascii))
}

/// The ASCII characters that the URL Standard forbids in a host.
fn forbidden(c: char) -> bool {
    c <= ' ' || c == '\u{7F}' || "%#/:<>?@[\\]^|".contains(c)
}

fn explain(raw: &str, mapped: &str) -> Problem {
    if let Some(p) = bad_character(raw, mapped) {
        return p;
    }
    if let Some(rest) = mapped.strip_prefix("xn--") {
        return explain_punycode(raw, mapped, rest);
    }
    explain_rules(raw, mapped)
}

fn bad_character(raw: &str, mapped: &str) -> Option<Problem> {
    if !mapped.contains(|c| c == '\u{FFFD}' || forbidden(c)) {
        return None;
    }
    let q = quote(raw);
    for c in raw.chars() {
        let to = map_char(c);
        if c == '\u{FFFD}' {
            return Some(problem(
                "disallowed_character",
                format!("{q} contains U+FFFD, the sign for a character that was lost when the text was copied or opened with the wrong encoding"),
            ));
        }
        if to.contains('\u{FFFD}') {
            return Some(problem("disallowed_character", format!("{q} contains {}, which UTS 46 does not allow in a domain name", show(c))));
        }
        if forbidden(c) {
            let advice = match c {
                c if c.is_whitespace() => ". If these are separate names, put each on its own line",
                '?' => ". If it stands for a letter that was lost, write that letter; for a URL, start with https://",
                '#' => ". For a URL, start with https://",
                ':' => ". For a URL, write https:// and the host",
                '\\' => ". Write the character itself, not an escape such as \\u00fc",
                '%' => ". Percent-encoding here must be valid UTF-8, such as b%C3%BCcher.de",
                _ => "",
            };
            return Some(problem("forbidden_character", format!("{q} contains {}, which is not allowed in a host name{advice}", show(c))));
        }
        if let Some(f) = to.chars().find(|&f| forbidden(f)) {
            return Some(problem(
                "forbidden_character",
                format!("{q} contains {}, which UTS 46 maps to {}, and {} is not allowed in a host name", show(c), quote(&to), show(f)),
            ));
        }
    }
    Some(problem("disallowed_character", format!("{q} contains a character that UTS 46 does not allow in a domain name")))
}

fn explain_punycode(raw: &str, mapped: &str, rest: &str) -> Problem {
    let q = quote(raw);
    if let Some(c) = rest.chars().find(|c| !c.is_ascii()) {
        return problem(
            "punycode_invalid",
            format!("{q} starts with xn--, so the rest must be Punycode in ASCII, but it contains {}. Remove xn-- if this is the Unicode form", show(c)),
        );
    }
    if rest.is_empty() {
        return problem("punycode_invalid", format!("{q} has nothing after xn--"));
    }
    let Some(decoded) = punycode::decode_to_string(rest) else {
        return problem("punycode_invalid", format!("{q} starts with xn--, but {} is not valid Punycode, so there is no Unicode form", quote(rest)));
    };
    if decoded.is_ascii() {
        return problem(
            "punycode_ascii",
            format!("{q} decodes to {}, which is plain ASCII. Such a label must not have the xn-- form", quote(&decoded)),
        );
    }
    let normal = uni::map(&decoded);
    match to_ascii(&decoded) {
        Some(again) if again != mapped => problem(
            "punycode_not_canonical",
            format!(
                "{q} decodes to {}, but that is encoded as {}, not as this label (UTS 46 reads it as {}). Labels like this are refused because they can imitate another name",
                quote(&decoded), quote(&again), quote(&normal)
            ),
        ),
        None if normal != decoded && !normal.contains(|c| c == '\u{FFFD}' || forbidden(c)) => problem(
            "punycode_not_canonical",
            format!(
                "{q} decodes to {}, but UTS 46 changes that to {}, so no name is encoded as this label. Labels like this are refused because they can imitate another name",
                quote(&decoded), quote(&normal)
            ),
        ),
        _ => {
            let inner = bad_character(&decoded, &normal).unwrap_or_else(|| explain_rules(&decoded, &normal));
            problem(inner.code, format!("{q} decodes to {}, and that is refused: {}", quote(&decoded), inner.message))
        }
    }
}

fn explain_rules(raw: &str, mapped: &str) -> Problem {
    let q = quote(raw);
    let chars: Vec<char> = mapped.chars().collect();
    if let Some(&c) = chars.first().filter(|&&c| uni::is_mark(c)) {
        return problem("leading_mark", format!("{q} starts with {}, a combining mark. A mark needs a letter before it", show(c)));
    }
    if let Some(c) = bad_joiner(&chars) {
        let (name, rule) = if c == '\u{200D}' { ("zero-width joiner", "A.2") } else { ("zero-width non-joiner", "A.1") };
        let emoji = if chars.iter().any(|&c| uni::is_symbol(c)) { ". Emoji that are joined from several parts cannot be used" } else { "" };
        return problem(
            "joiner_context",
            format!("{q} contains the {name} (U+{:04X}) in a place where RFC 5892 appendix {rule} does not allow it{emoji}", c as u32),
        );
    }
    if let Some(p) = explain_bidi(&[mapped.to_string()]) {
        return p;
    }
    if chars.len() > 1000 {
        return problem("label_too_long", format!("the label {q} has {} characters; the DNS allows at most {MAX_LABEL} bytes", chars.len()));
    }
    problem("refused", format!("{q} breaks a rule of UTS 46"))
}

/// The first joiner that breaks RFC 5892 appendix A.1 or A.2.
fn bad_joiner(chars: &[char]) -> Option<char> {
    let joins = |mut it: Box<dyn Iterator<Item = &char> + '_>, side: J| {
        it.find(|&&c| uni::joining(c) != J::Transparent).is_some_and(|&c| [side, J::DualJoining].contains(&uni::joining(c)))
    };
    chars.iter().enumerate().find_map(|(i, &c)| {
        if c != '\u{200C}' && c != '\u{200D}' {
            return None;
        }
        let (before, after) = (chars.get(..i).unwrap_or(&[]), chars.get(i + 1..).unwrap_or(&[]));
        let virama = before.last().is_some_and(|&p| uni::is_virama(p));
        let cursive = c == '\u{200C}' && joins(Box::new(before.iter().rev()), J::LeftJoining) && joins(Box::new(after.iter()), J::RightJoining);
        (!virama && !cursive).then_some(c)
    })
}

/// The Bidi rule of RFC 5893 over the labels of a name; None if it holds.
pub fn explain_bidi(labels: &[String]) -> Option<Problem> {
    let rtl = |c: char| matches!(uni::bidi(c), B::RightToLeft | B::ArabicLetter | B::ArabicNumber);
    if !labels.iter().any(|l| l.chars().any(rtl)) {
        return None;
    }
    let say = |label: &str, what: String| {
        Some(problem("bidi", format!("{} {what}. This is the Bidi rule (RFC 5893) for names with right-to-left letters", quote(label))))
    };
    for label in labels {
        let chars: Vec<char> = label.chars().collect();
        let Some(&first) = chars.first() else { continue };
        let ltr = match uni::bidi(first) {
            B::LeftToRight => true,
            B::RightToLeft | B::ArabicLetter => false,
            _ => return say(label, format!("starts with {}, but each label of such a name must start with a letter", show(first))),
        };
        let neutral = |c: char| {
            matches!(
                uni::bidi(c),
                B::EuropeanNumber | B::EuropeanSeparator | B::CommonSeparator | B::EuropeanTerminator | B::OtherNeutral | B::BoundaryNeutral | B::NonspacingMark
            )
        };
        let (own, other) = if ltr { ("left-to-right", "right-to-left") } else { ("right-to-left", "left-to-right") };
        if let Some(&c) = chars.iter().find(|&&c| !neutral(c) && (if ltr { uni::bidi(c) != B::LeftToRight } else { !rtl(c) })) {
            return say(label, format!("starts with a {own} letter but also contains the {other} character {}", show(c)));
        }
        let last = chars.iter().rev().find(|&&c| uni::bidi(c) != B::NonspacingMark);
        if let Some(&c) = last.filter(|&&c| uni::bidi(c) != B::EuropeanNumber && (if ltr { uni::bidi(c) != B::LeftToRight } else { !rtl(c) })) {
            return say(label, format!("ends with {}, but must end with a letter or digit", show(c)));
        }
        let has = |class: B| chars.iter().any(|&c| uni::bidi(c) == class);
        if !ltr && has(B::EuropeanNumber) && has(B::ArabicNumber) {
            return say(label, "mixes European digits and Arabic-Indic digits".into());
        }
    }
    None
}

/// Why strict IDNA 2008 refuses a label that UTS 46 accepts; None if it accepts it too.
pub fn strict_reason(label: &str) -> Option<String> {
    let chars: Vec<char> = label.chars().collect();
    let q = quote(label);
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii() {
            if !c.is_ascii_alphanumeric() && c != '-' {
                return Some(format!("{q} contains {}; strict host names have only letters, digits and hyphens (RFC 5890, LDH rule)", show(c)));
            }
            continue;
        }
        match uni::property(c) {
            Property::Valid | Property::ContextJ => {}
            Property::Unassigned => return Some(format!("{q} contains {}, which is not assigned in Unicode (RFC 5892)", show(c))),
            Property::Disallowed if uni::is_symbol(c) => {
                return Some(format!("{q} contains {}, a symbol. RFC 5892 allows letters, marks and digits, not symbols or emoji; a few zones register emoji names all the same", show(c)))
            }
            Property::Disallowed => return Some(format!("{q} contains {}, which RFC 5892 disallows", show(c))),
            Property::ContextO => {
                if let Some(rule) = context_o(&chars, i, c) {
                    return Some(format!("{q} contains {}, which is allowed only {rule}", show(c)));
                }
            }
        }
    }
    if chars.first() == Some(&'-') || chars.last() == Some(&'-') {
        return Some(format!("{q} starts or ends with a hyphen (RFC 5891, section 4.2.3.1)"));
    }
    if chars.get(2..4) == Some(&['-', '-']) {
        return Some(format!("{q} has hyphens in positions 3 and 4, which are reserved for prefixes such as xn-- (RFC 5891, section 4.2.3.1)"));
    }
    None
}

/// RFC 5892 appendix A.3 to A.9: the broken rule in words.
fn context_o(chars: &[char], i: usize, c: char) -> Option<&'static str> {
    let before = i.checked_sub(1).and_then(|p| chars.get(p)).copied();
    let after = chars.get(i + 1).copied();
    let of = |c: Option<char>, name: &str| c.and_then(uni::own_script).as_deref() == Some(name);
    let (ok, rule) = match c {
        '\u{B7}' => (before == Some('l') && after == Some('l'), "between two l, as in Catalan (RFC 5892, appendix A.3)"),
        '\u{375}' => (of(after, "Greek"), "before a Greek letter (RFC 5892, appendix A.4)"),
        '\u{5F3}' | '\u{5F4}' => (of(before, "Hebrew"), "after a Hebrew letter (RFC 5892, appendices A.5 and A.6)"),
        '\u{30FB}' => (
            chars.iter().any(|&c| ["Hiragana", "Katakana", "Han"].iter().any(|s| of(Some(c), s))),
            "in a label with Hiragana, Katakana or Han (RFC 5892, appendix A.7)",
        ),
        '\u{660}'..='\u{669}' => (!chars.iter().any(|c| ('\u{6F0}'..='\u{6F9}').contains(c)), "without extended Arabic-Indic digits (RFC 5892, appendix A.8)"),
        _ => (!chars.iter().any(|c| ('\u{660}'..='\u{669}').contains(c)), "without Arabic-Indic digits (RFC 5892, appendix A.9)"),
    };
    (!ok).then_some(rule)
}
