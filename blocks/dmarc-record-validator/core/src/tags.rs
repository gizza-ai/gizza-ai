//! The tags of a record and their values: RFC 9989, sections 4.7 and 4.8, and for the
//! dropped tags pct, rf and ri RFC 7489, sections 6.3 and 6.4.
use crate::input::is_label;

/// Tags that RFC 9989 defines, and the ones that only RFC 7489 has.
pub const CURRENT: [&str; 11] = ["v", "p", "sp", "np", "rua", "ruf", "adkim", "aspf", "fo", "t", "psd"];
pub const DROPPED: [&str; 3] = ["pct", "rf", "ri"];

pub fn is_known(name: &str) -> bool {
    CURRENT.contains(&name) || DROPPED.contains(&name)
}

/// Input as part of a message: short, and with invisible characters made visible.
fn plain(s: &str) -> String {
    let mut out: String = s.chars().take(80).map(|c| if (' '..='~').contains(&c) { c.to_string() } else { c.escape_unicode().to_string() }).collect();
    if s.chars().nth(80).is_some() {
        out.push_str("...");
    }
    out
}

pub fn show(s: &str) -> String {
    format!("`{}`", plain(s))
}

pub fn char_name(c: char) -> String {
    let name = match c {
        '\t' => "a tab",
        '\r' | '\n' => "a line break",
        '\u{a0}' => "a no-break space",
        '\u{ad}' => "a soft hyphen",
        '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}' | '\u{feff}' => "an invisible character",
        '\u{2010}'..='\u{2015}' | '\u{2212}' => "a long dash instead of a hyphen",
        '\u{2018}' | '\u{2019}' | '\u{201c}'..='\u{201e}' => "a curly quotation mark",
        c if c.is_control() => "a control character",
        _ => "a character outside ASCII",
    };
    format!("{name} (U+{:04X})", c as u32)
}

#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Debug)]
pub enum Policy {
    None,
    Quarantine,
    Reject,
}

impl Policy {
    pub fn parse(value: &str) -> Option<Policy> {
        [Policy::None, Policy::Quarantine, Policy::Reject].into_iter().find(|p| value.eq_ignore_ascii_case(p.name()))
    }

    pub fn name(self) -> &'static str {
        match self {
            Policy::None => "none",
            Policy::Quarantine => "quarantine",
            Policy::Reject => "reject",
        }
    }

    /// With `t=y`, one level lower (RFC 9989, section 4.7).
    pub fn lower(self) -> Policy {
        match self {
            Policy::Reject => Policy::Quarantine,
            _ => Policy::None,
        }
    }

    pub fn meaning(self) -> &'static str {
        match self {
            Policy::None => "no action asked for, only monitoring",
            Policy::Quarantine => "treat as suspicious, for example put in the spam folder",
            Policy::Reject => "refuse the message",
        }
    }
}

fn edits(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let new = (last + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            last = std::mem::replace(&mut row[j + 1], new);
        }
    }
    row[b.len()]
}

/// The tag that an unknown name was probably meant to be.
pub fn similar_tag(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    match name.as_str() {
        "policy" => return Some("p"),
        "dkim" => return Some("adkim"),
        "spf" => return Some("aspf"),
        "percent" | "percentage" => return Some("pct"),
        "test" | "testing" => return Some("t"),
        "version" => return Some("v"),
        _ if !(2..=12).contains(&name.len()) => return None,
        _ => {}
    }
    let mut letters: Vec<char> = name.chars().collect();
    letters.sort_unstable();
    let swapped = |t: &str| {
        let mut l: Vec<char> = t.chars().collect();
        l.sort_unstable();
        l == letters
    };
    let long = || CURRENT.into_iter().chain(DROPPED).filter(|t| t.len() >= 3);
    long().find(|t| swapped(t)).or_else(|| long().find(|t| edits(&name, t) == 1))
}

/// A known tag that starts inside a value, because the semicolon in front of it is missing.
pub fn swallowed(value: &str) -> Option<&'static str> {
    let bytes = value.as_bytes();
    let word_start = |i: usize| i > 0 && matches!(bytes[i - 1], b' ' | b'\t' | b',');
    CURRENT.into_iter().chain(DROPPED).find(|tag| {
        value.match_indices('=').any(|(at, _)| {
            let before = value.get(..at).unwrap_or("").trim_end_matches([' ', '\t']);
            before.len() >= tag.len() && before.get(before.len() - tag.len()..).is_some_and(|t| t.eq_ignore_ascii_case(tag)) && word_start(before.len() - tag.len())
        })
    })
}

pub struct Choice {
    pub value: &'static str,
    pub meaning: &'static str,
    /// What people write instead.
    slips: &'static [&'static str],
}

const fn c(value: &'static str, meaning: &'static str, slips: &'static [&'static str]) -> Choice {
    Choice { value, meaning, slips }
}

const POLICIES: &[Choice] = &[
    c("none", "no action asked for, only monitoring", &["monitor", "monitoring", "off", "no"]),
    c("quarantine", "treat as suspicious, for example put in the spam folder", &["spam", "junk"]),
    c("reject", "refuse the message", &["block", "deny", "fail", "refuse"]),
];
const DKIM: &[Choice] = &[
    c("r", "relaxed: the DKIM domain and the From domain may be different subdomains of one organization", &["relaxed", "relax"]),
    c("s", "strict: the DKIM domain must be exactly the From domain", &["strict"]),
];
const SPF: &[Choice] = &[
    c("r", "relaxed: the SPF domain and the From domain may be different subdomains of one organization", &["relaxed", "relax"]),
    c("s", "strict: the SPF domain must be exactly the From domain", &["strict"]),
];
const TEST: &[Choice] = &[
    c("y", "test mode: the policy applied is one level lower than the one asked for", &["yes", "true", "1", "on"]),
    c("n", "no test mode: the policy is applied as written", &["no", "false", "off"]),
];
const PSD: &[Choice] = &[
    c("y", "this is a public suffix, a domain under which others register names", &["yes", "true"]),
    c("n", "this is the main domain of an organization, for itself and its subdomains", &["no", "false"]),
    c("u", "not a public suffix; receivers find the main domain with DNS queries", &["unknown", "undefined"]),
];

pub fn choices(tag: &str) -> Option<&'static [Choice]> {
    match tag {
        "p" | "sp" | "np" => Some(POLICIES),
        "adkim" => Some(DKIM),
        "aspf" => Some(SPF),
        "t" => Some(TEST),
        "psd" => Some(PSD),
        _ => None,
    }
}

/// The choice that a value stands for, or why it is none. The grammar ignores case here.
pub fn choose(tag: &str, value: &str) -> Result<&'static Choice, String> {
    let all = choices(tag).unwrap_or(&[]);
    if let Some(found) = all.iter().find(|c| value.eq_ignore_ascii_case(c.value)) {
        return Ok(found);
    }
    let lower = value.to_ascii_lowercase();
    let guess = all.iter().find(|c| c.slips.contains(&lower.as_str()) || c.value.len() > 1 && lower.len() <= 20 && ((2..c.value.len()).contains(&lower.len()) && c.value.starts_with(&lower) || edits(&lower, c.value) <= 2));
    let names: Vec<&str> = all.iter().map(|c| c.value).collect();
    let (last, first) = names.split_last().unwrap_or((&"", &[]));
    Err(format!("The value must be {} or {last}.{}", first.join(", "), guess.map(|g| format!(" Did you mean {tag}={}?", g.value)).unwrap_or_default()))
}

pub fn fo_meaning(option: &str) -> Option<&'static str> {
    Some(match option {
        "0" => "a report if neither SPF nor DKIM gives an aligned pass",
        "1" => "a report if SPF or DKIM gives no aligned pass",
        "d" => "a report if a DKIM signature fails",
        "s" => "a report if SPF fails",
        _ => return None,
    })
}

/// Meaning of an `fo` value. RFC 9989 allows each option once, and not 0 together with 1.
pub fn failure_options(value: &str) -> Result<String, String> {
    let lower = value.to_ascii_lowercase();
    let options: Vec<&str> = lower.split(':').collect();
    if let Some(bad) = options.iter().find(|o| fo_meaning(o).is_none()) {
        let hint = match bad.trim() {
            _ if value.contains(',') => " Separate the options with a colon, not a comma.",
            "" => " There is a colon too many.",
            b if fo_meaning(b).is_some() => " There must be no spaces around the colon.",
            b if b.len() <= 4 && b.chars().all(|c| "01ds".contains(c)) => " Separate the options with a colon, as in fo=1:d:s.",
            _ => "",
        };
        return Err(format!("The value is a list of 0, 1, d and s, separated by colons.{hint}"));
    }
    if options.contains(&"0") && options.contains(&"1") {
        return Err("The options 0 and 1 exclude each other. Keep 1 to get a report for every failure, or 0 to get one only if both SPF and DKIM fail.".into());
    }
    if (1..options.len()).any(|i| options[..i].contains(&options[i])) {
        return Err("Each option may be there only once.".into());
    }
    Ok(options.iter().filter_map(|o| fo_meaning(o)).collect::<Vec<_>>().join("; "))
}

/// `pct`: a whole number from 0 to 100 with at most three digits (RFC 7489, section 6.4).
pub fn percentage(value: &str) -> Result<u32, String> {
    const RULE: &str = "The value must be a whole number from 0 to 100, without a percent sign.";
    let number = value.strip_suffix('%').unwrap_or(value).trim_end();
    let digits = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    let parsed = number.parse::<u32>().ok().filter(|n| *n <= 100);
    match parsed.filter(|_| digits) {
        Some(n) if value.len() != number.len() => Err(format!("{RULE} Write pct={n}.")),
        Some(n) if number.len() > 3 => Err(format!("{RULE} It may have at most three digits: write pct={n}.")),
        Some(n) => Ok(n),
        None if number.starts_with(['0', '.']) && number.contains(['.', ',']) => Err(format!("{RULE} Fractions are not possible: if a share such as 0.5 was meant as 50 percent, write pct=50.")),
        None => Err(RULE.into()),
    }
}

/// `ri`: seconds as a 32-bit number without a sign (RFC 7489, section 6.3).
pub fn interval(value: &str) -> Result<u32, String> {
    const RULE: &str = "The value must be a whole number of seconds, at most 4294967295, without a unit or separators.";
    if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) {
        return value.parse().map_err(|_| RULE.into());
    }
    Err(format!("{RULE} One day is ri=86400."))
}

pub struct Address {
    pub uri: String,
    /// Mailbox of a mailto address, without a size limit; empty for other schemes.
    pub mailbox: String,
    pub host: Option<String>,
    pub warnings: Vec<String>,
}

fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// `10m` as text: units are powers of two (RFC 7489, section 6.4).
fn size_limit(suffix: &str) -> Option<String> {
    let digits = suffix.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let unit = suffix.get(digits.len()..)?.to_ascii_lowercase();
    let power = match unit.as_str() {
        "" => 0,
        "k" => 1,
        "m" => 2,
        "g" => 3,
        "t" => 4,
        _ => return None,
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let bytes = digits.parse::<u64>().ok().and_then(|n| n.checked_mul(1 << (10 * power)));
    Some(bytes.map_or("more bytes than a 64-bit number can hold".into(), |b| format!("{} byte{}", grouped(b), if b == 1 { "" } else { "s" })))
}

/// One address of `rua` or `ruf`, already without the blanks around it.
pub fn address(uri: &str) -> Result<Address, String> {
    if uri.is_empty() {
        return Err("has an empty address. Remove the comma that is too many.".into());
    }
    let name = show(uri);
    if uri.contains([' ', '\t']) {
        let fix = match uri.split([' ', '\t']).filter(|w| w.contains('@')).count() {
            0 | 1 => "Remove the space.",
            _ => "Separate two addresses with a comma.",
        };
        return Err(format!("has a space inside {name}. {fix}"));
    }
    let scheme = uri.split_once(':').filter(|(s, _)| s.starts_with(|c: char| c.is_ascii_alphabetic()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b)));
    let Some((scheme, rest)) = scheme else {
        let rest = uri.get(..7).filter(|s| s.eq_ignore_ascii_case("mailto=")).and_then(|_| uri.get(7..)).unwrap_or(uri);
        return Err(if rest.contains('@') { format!("has {name}, which is not a URI. Write {}", show(&format!("mailto:{rest}"))) } else { format!("has {name}, which is not a URI. Write an address such as mailto:dmarc@example.com") });
    };
    let (rest, suffix) = match rest.split_once('!') {
        Some((r, s)) => (r, Some(s)),
        None => (rest, None),
    };
    let mut warnings = Vec::new();
    if let Some(s) = suffix {
        let size = size_limit(s).ok_or_else(|| format!("has {name}. After an exclamation mark comes a size limit: a whole number and at most one letter k, m, g or t, as in !10m. An exclamation mark that is part of the address is written %21."))?;
        let small = if s.bytes().all(|b| b.is_ascii_digit()) { " Without a letter the number counts bytes; !10m would be megabytes." } else { "" };
        warnings.push(format!("has the size limit !{} ({size}) at {}. RFC 9989 dropped size limits: newer receivers ignore it, and older ones may not send larger reports. Remove it.{small}", plain(s), show(uri.split('!').next().unwrap_or(""))));
    }
    if let Some(ch) = rest.chars().find(|c| !c.is_ascii_alphanumeric() && !"-._~:/?#[]@$&'()*+;=%".contains(*c)) {
        return Err(format!("has {} in {name}, which is not allowed in a URI.", if ch.is_ascii_graphic() { format!("the character {ch}") } else { char_name(ch) }));
    }
    let escapes_ok = rest.split('%').skip(1).all(|e| e.get(..2).is_some_and(|h| h.bytes().all(|b| b.is_ascii_hexdigit())));
    if !escapes_ok {
        return Err(format!("has a percent sign without two hexadecimal digits in {name}. A percent sign itself is written %25."));
    }
    if !scheme.eq_ignore_ascii_case("mailto") {
        let hint = if rest.contains('@') && !rest.starts_with("//") { " For an email address, write mailto: in front." } else { "" };
        warnings.push(format!("has the address {name}. Receivers only have to support mailto:, and ignore addresses that they do not support.{hint}"));
        return Ok(Address { uri: uri.into(), mailbox: String::new(), host: None, warnings });
    }
    if let Some(r) = rest.strip_prefix("//") {
        return Err(format!("has {name}. An email address has no slashes: write {}", show(&format!("mailto:{r}"))));
    }
    let (mailbox, headers) = match rest.split_once('?') {
        Some((m, _)) => (m, true),
        None => (rest, false),
    };
    if headers {
        warnings.push(format!("has fields after a question mark in {name}. Receivers may ignore them. Use only the address."));
    }
    let Some((local, host)) = mailbox.split_once('@').filter(|(l, h)| !l.is_empty() && !h.is_empty() && !h.contains('@')) else {
        return Err(format!("has {name}, which is not an email address. Write it as mailto:name@example.com"));
    };
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") || local.contains(['(', ')', '[', ']', ':', ';']) {
        return Err(format!("has {name}, where the part before the @ is not possible in an email address."));
    }
    let host = host.to_ascii_lowercase();
    if host.len() > 253 || !host.split('.').all(is_label) {
        return Err(format!("has {name}, where the part after the @ is not a domain name."));
    }
    if !host.contains('.') {
        warnings.push(format!("has {name}, where {} is not a full domain name. Mail from the internet will not reach it.", show(&host)));
    }
    Ok(Address { uri: uri.into(), mailbox: mailbox.into(), host: Some(host), warnings })
}
