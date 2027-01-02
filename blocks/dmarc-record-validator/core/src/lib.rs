//! Checks the text of a DMARC record against RFC 9989, without DNS.
mod input;
mod tags;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use input::{Place, Record};
use serde::Serialize;
use tags::{show, Address, Policy};

pub const MAX_RECORD_CHARS: usize = 10_000;
pub const MAX_LISTED_TAGS: usize = 50;
pub const MAX_LISTED_FINDINGS: usize = 50;
pub const MAX_LISTED_ADDRESSES: usize = 20;
/// RFC 1035, section 3.3: one string of a TXT record.
pub const MAX_STRING: usize = 255;
/// Longest DNS name, written without the final dot.
const MAX_NAME: usize = 253;

pub const RULES: &str = "RFC 9989 (May 2026), which replaced RFC 7489. The older tags pct, rf and ri are checked by RFC 7489.";
pub const NOT_CHECKED: &str = "DNS is not queried. Not checked: whether a domain publishes this record, whether other DMARC records exist at the same name, whether the report addresses work, and SPF or DKIM.";

#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}
use Severity::{Error, Info, Warning};

#[derive(Debug, Serialize)]
pub struct Finding {
    pub severity: Severity,
    pub message: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct PolicyRow {
    /// Policy written in the record, or taken over from another tag.
    pub requested: &'static str,
    /// Policy after t=y and after the fallback for a faulty record.
    pub applied: &'static str,
    /// The tag it comes from.
    pub from: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Effect {
    /// applied, treated_as_none, no_dmarc, unclear or report_authorization
    pub status: &'static str,
    pub explanation: String,
    /// The three policies are null unless the status is applied or treated_as_none.
    pub domain: Option<PolicyRow>,
    pub subdomains: Option<PolicyRow>,
    pub nonexistent_subdomains: Option<PolicyRow>,
}

#[derive(Debug, Serialize)]
pub struct TagRow {
    pub tag: String,
    pub value: String,
    pub meaning: String,
    /// False for a default that the record does not mention.
    pub in_record: bool,
}

#[derive(Debug, Serialize)]
pub struct AddressRow {
    pub tag: &'static str,
    pub address: String,
    /// own, external, unclear, or unknown if the domain of the record is not known
    pub destination: &'static str,
    /// Name of the TXT record with v=DMARC1; that the receiving domain needs if it is another
    /// organization.
    pub authorization_record: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub valid: bool,
    pub summary: String,
    pub record: String,
    pub length: usize,
    /// policy or report_authorization
    pub record_type: &'static str,
    pub domain: Option<String>,
    /// Name at which the record must be published, if the domain is known.
    pub publish_at: Option<String>,
    pub effect: Effect,
    pub findings: Vec<Finding>,
    pub tags: Vec<TagRow>,
    pub report_addresses: Vec<AddressRow>,
    pub rules: &'static str,
    pub not_checked: &'static str,
}

struct Findings {
    list: Vec<Finding>,
    seen: HashSet<String>,
}

impl Findings {
    fn add(&mut self, severity: Severity, message: String) {
        if self.seen.insert(message.clone()) {
            self.list.push(Finding { severity, message });
        }
    }
}

/// What the tags of a record say, as far as they can be read.
#[derive(Default)]
struct Read {
    rows: Vec<TagRow>,
    /// Value of each known tag, `None` if it is not valid.
    values: HashMap<&'static str, Option<String>>,
    addresses: Vec<(&'static str, Address)>,
    duplicate: bool,
}

impl Read {
    fn policy(&self, tag: &str) -> Option<Policy> {
        self.values.get(tag)?.as_deref().and_then(Policy::parse)
    }

    fn has(&self, tag: &str) -> bool {
        self.values.contains_key(tag)
    }

    fn is(&self, tag: &str, value: &str) -> bool {
        self.values.get(tag).and_then(|v| v.as_deref()).is_some_and(|v| v.eq_ignore_ascii_case(value))
    }

    fn reports(&self, tag: &str) -> bool {
        self.addresses.iter().any(|(t, _)| *t == tag)
    }
}

fn s(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// `Err` is for input that is not one readable DMARC record; faults inside a record are findings.
/// `domain` is the domain that the record is for, or empty.
pub fn check(record: &str, domain: &str) -> Result<Report, String> {
    let n = record.chars().count();
    if n > MAX_RECORD_CHARS {
        return Err(format!("The input has {n} characters; at most {MAX_RECORD_CHARS} are allowed."));
    }
    if domain.chars().count() > 1000 {
        return Err("domain: this is too long for a domain name.".into());
    }
    let given = if domain.trim().is_empty() { None } else { Some(input::domain(domain)?) };
    let (rec, ignored) = input::main_record(record)?;
    let mut f = Findings { list: vec![], seen: HashSet::new() };
    let written = rec.name.as_deref().map(input::record_place).transpose()?;
    let place = settle(written, given, rec.name.as_deref().unwrap_or(""), rec.typed, &mut f)?;
    let authorization = matches!(place, Place::Authorization { .. });

    for text in ignored.iter().take(3) {
        f.add(Info, format!("Another TXT record in the input was left out: {}. If it is a part of the DMARC record, write all quoted parts on one line.", show(text)));
    }
    if ignored.len() > 3 {
        f.add(Info, format!("{} more TXT records were left out.", ignored.len() - 3));
    }
    layout(&rec, &mut f);

    let usable = input::has_version(&rec.text);
    if !usable {
        f.add(Error, version_fault(&rec.text));
    }
    let read = read_tags(&rec.text, usable, authorization, &mut f);
    // `v=DMARC1 p=none`: the tags behind it are not separate, so nothing more is known about them.
    let merged = !usable && input::version(&rec.text).is_some_and(|v| v.contains([' ', '\t', ',']));
    let wrong_place = matches!(place, Place::Wrong(_));
    let rows = addresses(&read, &place, &mut f);
    let effect = if let Place::Authorization { about, receiver } = &place {
        authorization_effect(about, receiver.as_deref(), &read, usable, &mut f)
    } else {
        policy_effect(&read, usable && !wrong_place, merged, &mut f)
    };
    if !authorization && !merged && !read.duplicate {
        advice(&read, &place, &mut f);
    }
    Ok(finish(rec, place, read, rows, effect, f))
}

/// Combines the name in front of the record with the `domain` parameter.
fn settle(written: Option<Place>, given: Option<Place>, name: &str, typed: bool, f: &mut Findings) -> Result<Place, String> {
    match (written, given) {
        (Some(Place::Wrong(n)), g) => {
            let right = match (&g, n.strip_prefix("dmarc.")) {
                (Some(Place::Policy(Some(d))), _) => format!("_dmarc.{d}"),
                (_, Some(d)) if d.contains('.') => format!("_dmarc.{d}"),
                _ if n == "@" => "_dmarc".into(),
                _ => format!("_dmarc.{}", n.strip_prefix("*.").unwrap_or(&n)),
            };
            f.add(Error, format!("The record is at the name {}, where receivers do not look for it. It belongs at {}, with the underscore.", show(&n), show(&right)));
            Ok(Place::Wrong(n))
        }
        (Some(w), Some(g)) if w != g && w != Place::Policy(None) => {
            // `_dmarc.shop` in the zone file of example.com is `_dmarc.shop.example.com`.
            let relative = !name.ends_with('.') && matches!((&w, &g), (Place::Policy(Some(w)), Place::Policy(Some(g))) if g.starts_with(&format!("{w}.")));
            if relative { Ok(g) } else { Err(format!("The record is at the name {}, but domain says something else. Correct one of the two, or leave domain empty.", show(name))) }
        }
        (Some(Place::Policy(None)), Some(Place::Authorization { .. })) => Err("The record is at the name _dmarc, but domain is the name of a record that authorizes reports. Correct one of the two, or leave domain empty.".into()),
        (Some(Place::Policy(None)) | None, Some(g)) => Ok(g),
        (Some(w), _) => {
            if typed && !name.ends_with('.') && w != Place::Policy(None) {
                f.add(Info, format!("The name {} has no dot at the end and was read as the full name. In a zone file, the name of the zone would be added to it: write the dot, or only the part in front of the zone name.", show(name)));
            }
            Ok(w)
        }
        (None, None) => Ok(Place::Policy(None)),
    }
}

/// Quotes, line breaks, escapes and lengths.
fn layout(rec: &Record, f: &mut Findings) {
    let length = rec.text.chars().count();
    if let Some(n) = rec.strings.iter().find(|n| **n > MAX_STRING) {
        f.add(Warning, format!("A quoted string has {n} characters, but one string of a TXT record holds at most {MAX_STRING}. Split it into several quoted strings, unless your DNS provider does that for you."));
    } else if rec.strings.is_empty() && length > MAX_STRING {
        f.add(Warning, format!("The record has {length} characters. In DNS it must be split into strings of at most {MAX_STRING}. Many providers do that for you; in a zone file you write \"part one\" \"part two\"."));
    }
    if rec.typed && rec.strings.is_empty() {
        f.add(Warning, "The text after TXT has no quotes. In a zone file, everything after the first semicolon would be a comment, which leaves only v=DMARC1. It was checked as if it had quotes.".into());
    }
    if rec.unescaped {
        f.add(Warning, "The record has a backslash in front of a semicolon. It was read as a plain semicolon, as in a zone file. In the web form of a DNS provider, leave the backslash out: there it can become part of the record and break it.".into());
    }
    if rec.wrapped > 0 {
        f.add(Info, format!("{} line break{} next to a semicolon or comma {} read as a space. Publish the record as one line.", rec.wrapped, s(rec.wrapped), if rec.wrapped == 1 { "was" } else { "were" }));
    }
    for &at in &rec.joins {
        let (left, right) = rec.text.split_at(at);
        let name = right.split('=').next().unwrap_or("").trim();
        if right.contains('=') && !left.trim_end_matches([' ', '\t']).ends_with(';') && tags::is_known(&name.to_ascii_lowercase()) {
            f.add(Warning, format!("Quoted strings are joined without anything in between, so {} and {} become one tag. Put a semicolon inside the quotes, at the end of the first one.", show(left.rsplit(';').next().unwrap_or("").trim()), show(right.split(';').next().unwrap_or(""))));
        }
    }
}

fn version_fault(text: &str) -> String {
    let why = match input::version(text) {
        Some("DMARC1") => "There is a space in front of v=DMARC1.".into(),
        Some(v) if v.eq_ignore_ascii_case("DMARC1") => format!("The version is written {}, but DMARC1 is case-sensitive.", show(v)),
        Some(v) if v.get(..6).is_some_and(|d| d.eq_ignore_ascii_case("DMARC1")) => match v.chars().nth(6) {
            Some(',') => "After v=DMARC1 comes a comma instead of a semicolon.".into(),
            Some(' ' | '\t') => "There is no semicolon after v=DMARC1.".into(),
            Some(c) if !c.is_ascii() => format!("After v=DMARC1 comes {}.", tags::char_name(c)),
            _ => format!("The version is {}.", show(v)),
        },
        Some(v) => format!("The version is {}.", show(v)),
        None if text.split(';').skip(1).any(|t| input::version(t).is_some()) => "v=DMARC1 is not the first tag.".into(),
        None => "There is no v=DMARC1.".into(),
    };
    format!("{why} The record must start with exactly v=DMARC1 and a semicolon; otherwise receivers ignore all of it.")
}

fn read_tags(text: &str, usable: bool, authorization: bool, f: &mut Findings) -> Read {
    let mut read = Read::default();
    let mut names: HashSet<String> = HashSet::new();
    let parts: Vec<&str> = text.split(';').collect();
    for (i, part) in parts.iter().enumerate() {
        let part = part.trim_matches([' ', '\t']);
        if part.is_empty() {
            if i + 1 < parts.len() {
                f.add(Error, "There is nothing between two semicolons. The format does not allow that, although many receivers skip it. Remove one of them.".into());
            }
            continue;
        }
        let Some((name, value)) = part.split_once('=').map(|(n, v)| (n.trim_end_matches([' ', '\t']), v.trim_start_matches([' ', '\t']))) else {
            f.add(Error, format!("{} is not a tag: there is no equals sign.{} Receivers skip it.", show(part), no_equals_hint(part)));
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if !names.insert(lower.clone()) {
            read.duplicate = true;
            f.add(Error, format!("The tag {} is there more than once. That makes the whole record invalid, and receivers differ in what they do. Keep only one.", show(&lower)));
            read.rows.push(TagRow { tag: lower, value: value.into(), meaning: "not valid: the tag is repeated".into(), in_record: true });
            continue;
        }
        let known = tags::CURRENT.into_iter().chain(tags::DROPPED).find(|t| *t == lower);
        let result = tag(known, name, value, usable, authorization, &mut read, f);
        if let Some(k) = known {
            read.values.insert(k, result.is_ok().then(|| value.into()));
        }
        let meaning = result.unwrap_or_else(|e| {
            f.add(Error, format!("{} {}{}", show(part), if e.starts_with(char::is_uppercase) { "is not valid. " } else { "" }, e));
            if known.is_some() { "not valid".into() } else { "not a valid tag, ignored".into() }
        });
        read.rows.push(TagRow { tag: known.map_or_else(|| name.into(), String::from), value: value.into(), meaning, in_record: true });
    }
    read
}

fn no_equals_hint(part: &str) -> String {
    if part.get(..7).is_some_and(|m| m.eq_ignore_ascii_case("mailto:")) {
        return " Several addresses in one tag are separated by a comma, not by a semicolon.".into();
    }
    match part.split_once([':', ' ']) {
        Some((n, v)) if tags::is_known(&n.to_ascii_lowercase()) => format!(" Write {}.", show(&format!("{}={}", n.to_ascii_lowercase(), v.trim()))),
        _ => String::new(),
    }
}

/// Checks one tag. Returns its meaning, or why it is not valid.
fn tag(known: Option<&'static str>, name: &str, value: &str, usable: bool, authorization: bool, read: &mut Read, f: &mut Findings) -> Result<String, String> {
    // Around the commas of an address list a tab is allowed.
    let list = matches!(known, Some("rua" | "ruf"));
    let odd = |text: &str| text.chars().find(|c| !(' '..='~').contains(c) && !(list && *c == '\t'));
    if let Some(ch) = odd(name).or(odd(value)) {
        let fix = match ch {
            '\t' | '\u{a0}' => "Use plain spaces.",
            '\u{2010}'..='\u{2015}' | '\u{2212}' => "Type a plain hyphen.",
            '\u{2018}' | '\u{2019}' | '\u{201c}'..='\u{201e}' => "Remove the quotation marks.",
            c if c.is_alphabetic() => "Write international domain names in their xn-- form.",
            _ => "Retype this part.",
        };
        return Err(format!("It contains {}. A record may only have visible ASCII characters and spaces. {fix}", tags::char_name(ch)));
    }
    let Some(known) = known else {
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphabetic()) {
            return Err("is not a valid tag: a tag name has only letters. Receivers skip it.".into());
        }
        if value.is_empty() {
            return Err("is not a valid tag: it has no value. Receivers skip it.".into());
        }
        if let Some(t) = tags::swallowed(value) {
            return Err(format!("has no semicolon in front of {t}=. Separate the tags with semicolons."));
        }
        let hint = tags::similar_tag(name).map(|t| format!(" Did you mean {t}=?")).unwrap_or_default();
        f.add(Warning, format!("{} is not a DMARC tag, so receivers ignore it.{hint}", show(&format!("{name}={value}"))));
        return Ok("unknown tag, ignored".into());
    };
    if name != known {
        f.add(Warning, format!("The tag {} has capital letters. It was read as {known}, but some receivers may not recognize it. Write it in lower case.", show(name)));
    }
    if value.is_empty() {
        return Err("It has no value. Remove the tag, or give it a value.".into());
    }
    let missing = tags::swallowed(value);
    let with_hint = |e: String| match missing {
        Some(t) => format!("There is no semicolon in front of {t}=. Separate the tags with semicolons."),
        None if value.contains(['"', '\'']) => format!("{e} Remove the quotation marks."),
        None => e,
    };
    if authorization && !matches!(known, "v" | "rua" | "ruf") {
        f.add(Info, format!("{known}= has no meaning in a record that authorizes reports, and is ignored."));
        return Ok("not used in this kind of record".into());
    }
    match known {
        "v" => return if usable { Ok("DMARC version 1".into()) } else { Ok("not usable".into()) },
        "rua" | "ruf" => return uris(known, value, missing, read, f),
        "fo" => return tags::failure_options(value).map_err(with_hint),
        "pct" => return tags::percentage(value).map_err(with_hint).map(|n| format!("older receivers apply the policy to {n}% of the failing mail; dropped by RFC 9989")),
        "ri" => {
            let n = tags::interval(value).map_err(with_hint)?;
            let short = if n < 3600 { " The value is in seconds: one day is 86400." } else { "" };
            f.add(if n < 3600 { Warning } else { Info }, format!("RFC 9989 dropped ri: newer receivers ignore it, and normally send one report a day. You can remove it.{short}"));
            return Ok(format!("older receivers: one report every {n} seconds; dropped by RFC 9989"));
        }
        "rf" => {
            if value.split(':').any(|x| !x.trim().eq_ignore_ascii_case("afrf")) {
                return Err(with_hint("The only report format is afrf.".into()));
            }
            f.add(Info, "RFC 9989 dropped rf: newer receivers ignore it, and afrf is the only format anyway. You can remove it.".into());
            return Ok("format of failure reports; dropped by RFC 9989".into());
        }
        _ => {}
    }
    let choice = tags::choose(known, value).map_err(with_hint)?;
    Ok(choice.meaning.into())
}

fn uris(tag: &'static str, value: &str, missing: Option<&str>, read: &mut Read, f: &mut Findings) -> Result<String, String> {
    if let Some(t) = missing {
        return Err(format!("There is no semicolon in front of {t}=. Separate the tags with semicolons."));
    }
    let (mut good, mut errors, mut seen) = (0, 0, HashSet::new());
    for uri in value.split(',').map(|u| u.trim_matches([' ', '\t'])) {
        match tags::address(uri) {
            Ok(a) => {
                a.warnings.iter().for_each(|w| f.add(Warning, format!("{tag} {w}")));
                if !seen.insert(if a.host.is_some() { a.mailbox.to_ascii_lowercase() } else { a.uri.clone() }) {
                    f.add(Warning, format!("{tag} has the address {} twice. Remove one.", show(&a.uri)));
                }
                good += 1;
                read.addresses.push((tag, a));
            }
            Err(e) => {
                errors += 1;
                f.add(Error, format!("{tag} {e}"));
            }
        }
    }
    if good > 2 {
        f.add(Info, format!("{tag} has {good} addresses. Under the older RFC 7489, receivers only have to support two."));
    }
    let what = if tag == "rua" { "aggregate reports (statistics)" } else { "failure reports (single messages)" };
    Ok(match (good, errors) {
        (0, _) => "not valid: no usable address".into(),
        (_, 0) => format!("{what} go to {good} address{}", if good == 1 { "" } else { "es" }),
        _ => format!("{what} go to {good} address{}; {errors} not valid", if good == 1 { "" } else { "es" }),
    })
}

/// Whether a report address belongs to the organization of the record. Without DNS this is only
/// certain if one name contains the other, or if they share nothing but the top-level domain.
fn destination(domain: &str, host: &str, suffix: bool) -> &'static str {
    let inside = |a: &str, b: &str| a.strip_suffix(b).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'));
    if domain == host {
        return "own";
    }
    if suffix {
        return "unclear";
    }
    if inside(domain, host) && host.contains('.') || inside(host, domain) {
        return "own";
    }
    let shared = domain.rsplit('.').zip(host.rsplit('.')).take_while(|(a, b)| a == b).count();
    if shared >= 2 { "unclear" } else { "external" }
}

fn addresses(read: &Read, place: &Place, f: &mut Findings) -> Vec<AddressRow> {
    let domain = match place {
        Place::Policy(d) => d.as_deref(),
        _ => None,
    };
    let mut foreign: Vec<String> = Vec::new();
    let mut hosts: Vec<&str> = Vec::new();
    let mut rows = Vec::new();
    for (tag, a) in &read.addresses {
        let mut row = AddressRow { tag, address: a.uri.clone(), destination: "unknown", authorization_record: None };
        if let (Some(host), Place::Policy(_)) = (&a.host, place) {
            if !hosts.contains(&host.as_str()) && hosts.len() < MAX_LISTED_ADDRESSES {
                hosts.push(host);
            }
            if let Some(d) = domain {
                row.destination = destination(d, host, read.is("psd", "y"));
                if row.destination != "own" {
                    let name = format!("{d}._report._dmarc.{host}");
                    if name.len() > MAX_NAME {
                        f.add(Warning, format!("Reports to {} are not possible: the name of the record that would allow them is longer than {MAX_NAME} characters.", show(host)));
                    } else {
                        let condition = if row.destination == "unclear" { format!("If {host} belongs to another organization than {d}, reports") } else { format!("{host} is outside {d}. Reports") };
                        let message = format!("{condition} are only sent there if {host} allows it with a TXT record at {name} with the value v=DMARC1; (a wildcard at *._report._dmarc.{host} also works). Report services normally have this record.");
                        if !foreign.contains(&message) && foreign.len() < 5 {
                            foreign.push(message);
                        }
                        row.authorization_record = Some(name);
                    }
                }
            }
        }
        rows.push(row);
    }
    foreign.into_iter().for_each(|m| f.add(Info, m));
    if domain.is_none() && matches!(place, Place::Policy(_)) && !hosts.is_empty() {
        let list = hosts.iter().take(5).map(|h| show(h)).collect::<Vec<_>>().join(", ");
        let more = if hosts.len() > 5 { " and others" } else { "" };
        f.add(Info, format!("Reports go to addresses at {list}{more}. If the record is for a domain of another organization, the receiving domain must allow that with its own DNS record. Enter the domain of the record to see the name of that record."));
    }
    rows
}

const NO_POLICY: (Option<PolicyRow>, Option<PolicyRow>, Option<PolicyRow>) = (None, None, None);

fn effect(status: &'static str, explanation: String, (domain, subdomains, nonexistent_subdomains): (Option<PolicyRow>, Option<PolicyRow>, Option<PolicyRow>)) -> Effect {
    Effect { status, explanation, domain, subdomains, nonexistent_subdomains }
}

/// RFC 9989, section 4.10.1.
fn policy_effect(read: &Read, usable: bool, merged: bool, f: &mut Findings) -> Effect {
    if !merged && !read.has("p") {
        if read.reports("rua") {
            f.add(Warning, "There is no p tag. RFC 9989 then assumes p=none, so failing mail is not stopped, and the older RFC 7489 requires the tag. Add p=none, p=quarantine or p=reject right after v=DMARC1.".into());
        } else {
            f.add(Error, "There is no p tag and no usable rua address, so receivers do not apply DMARC at all. Add p=none, p=quarantine or p=reject right after v=DMARC1.".into());
        }
    }
    if !usable {
        return effect("no_dmarc", "Receivers ignore this record, so it has no effect.".into(), NO_POLICY);
    }
    if read.duplicate {
        return effect("unclear", "A repeated tag makes the whole record invalid. Some receivers ignore the record, others use one of the values.".into(), NO_POLICY);
    }
    let faulty: Vec<&str> = ["p", "sp", "np"].into_iter().filter(|t| read.values.get(t).map_or(*t == "p", |v| v.is_none())).collect();
    if !faulty.is_empty() {
        let why = if read.has(faulty[0]) { format!("{} {} not valid", faulty.join(" and "), if faulty.len() == 1 { "is" } else { "are" }) } else { "p is missing".into() };
        if !read.reports("rua") {
            return effect("no_dmarc", format!("Because {why} and there is no usable rua address, receivers do not apply DMARC at all."), NO_POLICY);
        }
        let none = |tag: &'static str| Some(PolicyRow { requested: read.policy(tag).map_or("none", Policy::name), applied: "none", from: tag });
        let row = |tag: &'static str| if read.policy(tag).is_some() { none(tag) } else { Some(PolicyRow { requested: "none", applied: "none", from: "default" }) };
        return effect("treated_as_none", format!("Because {why}, receivers act as if the record had only p=none, and still send reports."), (row("p"), row("sp"), row("np")));
    }
    let test = read.is("t", "y");
    let row = |order: &[&'static str]| {
        let (from, policy) = order.iter().find_map(|t| read.policy(t).map(|p| (*t, p)))?;
        Some(PolicyRow { requested: policy.name(), applied: if test { policy.lower() } else { policy }.name(), from })
    };
    let explanation = if test { "Test mode (t=y): receivers apply a policy one level lower than the one asked for." } else { "Receivers apply the policy as written. The final decision about a message is always up to them." };
    effect("applied", explanation.into(), (row(&["p"]), row(&["sp", "p"]), row(&["np", "sp", "p"])))
}

/// RFC 9990, section 4.
fn authorization_effect(about: &str, receiver: Option<&str>, read: &Read, usable: bool, f: &mut Findings) -> Effect {
    let to = receiver.unwrap_or("the domain of this zone");
    if !usable {
        return effect("no_dmarc", format!("Receivers ignore this record, so reports about {about} are not sent to {to}."), NO_POLICY);
    }
    if let Some(r) = receiver {
        for (tag, a) in &read.addresses {
            if a.host.as_deref().is_some_and(|h| h != r) {
                f.add(Error, format!("{tag} has the address {}. An address in this record replaces the one in the record of {about}, but it must be at exactly {r}; otherwise no report is sent at all.", show(&a.uri)));
            }
        }
    }
    let who = if about == "*" { "any domain".into() } else { about.to_string() };
    effect("report_authorization", format!("{to} accepts DMARC reports about {who}. The record sets no policy."), NO_POLICY)
}

/// Settings that are valid but risky or without effect.
fn advice(read: &Read, place: &Place, f: &mut Findings) {
    let (p, sp, np) = (read.policy("p"), read.policy("sp"), read.policy("np"));
    let subdomains = sp.or(p);
    let enforced = [p, sp, np].into_iter().flatten().any(|x| x != Policy::None);
    if p == Some(Policy::None) {
        if read.reports("rua") {
            f.add(Info, "p=none only monitors: mail that fails DMARC is still delivered. When the reports show that your own mail passes, move to quarantine or reject.".into());
        } else {
            f.add(Warning, "p=none only monitors, and there is no rua address for the reports, so the record does nothing. Add rua=mailto: with your address, or a stricter policy.".into());
        }
    } else if p.is_some() && !read.reports("rua") {
        f.add(Info, "There is no rua address, so you get no reports and will not see if your own mail fails.".into());
    }
    if p == Some(Policy::Reject) {
        f.add(Info, "RFC 9989 advises against p=reject for domains whose users post to mailing lists, because such mail can be refused.".into());
    }
    if let (Some(p), Some(sp)) = (p, sp) {
        if sp < p {
            f.add(Warning, format!("Subdomains are less protected than the domain: sp={} next to p={}. Forged mail can use a subdomain instead.", sp.name(), p.name()));
        }
    }
    if let (Some(np), Some(sub)) = (np, subdomains) {
        if np < sub {
            f.add(Warning, format!("np={} is weaker than the policy for real subdomains ({}). Nobody sends real mail from a subdomain that does not exist, so np can be as strict as you like.", np.name(), sub.name()));
        }
    }
    let test = read.is("t", "y");
    if test && enforced {
        f.add(Warning, "t=y is test mode: reject becomes quarantine, and quarantine becomes none. Receivers that still follow RFC 7489 ignore t and apply the full policy.".into());
    } else if test {
        f.add(Info, "t=y has no effect, because no policy is stricter than none.".into());
    }
    if let Some(Some(pct)) = read.values.get("pct") {
        let n = tags::percentage(pct).unwrap_or(100);
        let what = "RFC 9989 dropped pct";
        match n {
            100 => f.add(Info, format!("{what}. pct=100 is the same as leaving it out. You can remove it.")),
            _ if !enforced => f.add(Info, format!("{what}, and with p=none it has no effect. You can remove it.")),
            0 if test => f.add(Info, format!("{what}. Next to t=y it gives receivers that follow RFC 7489 nearly the same instruction.")),
            0 => f.add(Warning, format!("{what}: newer receivers ignore pct=0 and apply the full policy. For test mode, add t=y.")),
            _ => f.add(Warning, format!("{what}: newer receivers ignore pct={n} and apply the policy to all failing mail, older ones to about {n}% of it. There is no replacement for a share; t=y lowers the policy for all mail.")),
        }
    }
    if read.has("fo") && !read.has("ruf") {
        f.add(Info, "fo has no effect without ruf, the address for failure reports.".into());
    }
    if read.reports("ruf") {
        f.add(Info, "Most receivers never send failure reports (ruf), for privacy reasons.".into());
    }
    if read.is("psd", "y") {
        f.add(Warning, "psd=y is only for operators of a public suffix, a domain such as co.uk under which others register names. All other domains leave psd out.".into());
        if read.has("ruf") {
            f.add(Warning, "A public suffix that is shared by several organizations must not ask for failure reports (ruf).".into());
        }
    }
    if let Place::Policy(Some(d)) = place {
        if d.split('.').count() > 2 && (read.has("sp") || read.has("np")) {
            f.add(Info, format!("If {} is a subdomain of your main domain, receivers ignore sp and np here. They only count in the record of the main domain.", show(d)));
        }
    }
    let position = read.rows.iter().position(|r| r.tag == "p");
    if position.is_some_and(|i| i > 1) && read.rows.first().is_some_and(|r| r.tag == "v") {
        f.add(Warning, "p does not come right after v=DMARC1. RFC 9989 allows any order, but RFC 7489 requires p in second place, and older receivers may ignore the record.".into());
    }
}

fn finish(rec: Record, place: Place, mut read: Read, mut report_addresses: Vec<AddressRow>, effect: Effect, f: Findings) -> Report {
    let mut findings = f.list;
    let authorization = matches!(place, Place::Authorization { .. });
    let (domain, publish_at) = match place {
        Place::Policy(Some(d)) => (Some(d.clone()), Some(format!("_dmarc.{d}"))),
        Place::Authorization { about, receiver } => {
            let at = receiver.map(|r| format!("{about}._report._dmarc.{r}"));
            (Some(about), at)
        }
        _ => (None, None),
    };
    // Defaults that are in force although the record does not mention them.
    if effect.status == "applied" {
        for (tag, value) in [("adkim", "r"), ("aspf", "r"), ("fo", "0"), ("t", "n"), ("psd", "u")] {
            let state = read.values.get(tag);
            if (tag == "fo" && !read.has("ruf")) || matches!(state, Some(Some(_))) {
                continue;
            }
            let meaning = if tag == "fo" { tags::fo_meaning(value).unwrap_or("").into() } else { tags::choose(tag, value).map(|c| c.meaning.to_string()).unwrap_or_default() };
            let note = if state.is_some() { " (used because the value in the record is not valid)" } else { "" };
            read.rows.push(TagRow { tag: tag.into(), value: value.into(), meaning: format!("{meaning}{note}"), in_record: false });
        }
    }
    findings.sort_by_key(|f| f.severity);
    let count = |s| findings.iter().filter(|f| f.severity == s).count();
    let (errors, warnings) = (count(Error), count(Warning));
    let kind = if authorization { "DMARC report authorization record" } else { "DMARC record" };
    let mut summary = match (errors, warnings) {
        (0, 0) => format!("Valid {kind}."),
        (0, w) => format!("Valid {kind}, with {w} warning{}.", s(w)),
        (e, _) => format!("Not valid: {e} error{}.", s(e)),
    };
    summary.push(' ');
    match (&effect.domain, &effect.subdomains, &effect.nonexistent_subdomains) {
        (Some(d), Some(sub), Some(np)) if effect.status == "applied" => {
            summary.push_str(&format!("Policy for mail that fails DMARC: {}", d.applied));
            match (sub.applied, np.applied) {
                (a, b) if a == d.applied && b == d.applied => {}
                (a, b) if a == b => summary.push_str(&format!(", for subdomains {a}")),
                (a, b) => summary.push_str(&format!(", for subdomains {a}, for subdomains that do not exist {b}")),
            }
            if read.is("t", "y") && d.applied != d.requested {
                summary.push_str(&format!(" (test mode, instead of {})", d.requested));
            }
            summary.push('.');
        }
        _ => summary.push_str(&effect.explanation),
    }
    cut(&mut findings, MAX_LISTED_FINDINGS, |n| Finding { severity: Info, message: format!("{n} more findings are not listed.") });
    for (len, max, what) in [(read.rows.len(), MAX_LISTED_TAGS, "tags"), (report_addresses.len(), MAX_LISTED_ADDRESSES, "report addresses")] {
        if len > max {
            findings.push(Finding { severity: Info, message: format!("{} more {what} were checked but are not listed.", len - max) });
        }
    }
    read.rows.truncate(MAX_LISTED_TAGS);
    report_addresses.truncate(MAX_LISTED_ADDRESSES);
    Report {
        valid: errors == 0,
        summary,
        length: rec.text.chars().count(),
        record: rec.text,
        record_type: if authorization { "report_authorization" } else { "policy" },
        domain,
        publish_at,
        effect,
        findings,
        tags: read.rows,
        report_addresses,
        rules: RULES,
        not_checked: NOT_CHECKED,
    }
}

fn cut<T>(list: &mut Vec<T>, max: usize, rest: impl Fn(usize) -> T) {
    if list.len() > max {
        let more = list.len() - max;
        list.truncate(max);
        list.push(rest(more));
    }
}

impl Report {
    /// The page output.
    pub fn text(&self) -> String {
        let mut out = vec![self.summary.clone()];
        if !self.findings.is_empty() {
            out.push(String::new());
            out.extend(self.findings.iter().map(|f| {
                let label = match f.severity {
                    Error => "Error",
                    Warning => "Warning",
                    Info => "Note",
                };
                format!("{label}: {}", f.message)
            }));
        }
        let policies = [("this domain", &self.effect.domain), ("subdomains", &self.effect.subdomains), ("subdomains that do not exist", &self.effect.nonexistent_subdomains)];
        if policies.iter().any(|(_, p)| p.is_some()) {
            out.extend([String::new(), "What receivers are asked to do with mail that fails DMARC:".into()]);
            out.extend(policies.iter().filter_map(|(who, p)| {
                let p = p.as_ref()?;
                let meaning = Policy::parse(p.applied).map_or("", Policy::meaning);
                let from = match p.from {
                    "default" => "not set".into(),
                    tag => format!("{tag}={}", p.requested),
                };
                Some(format!("{who} = {}: {meaning} [{from}]", p.applied))
            }));
        }
        if !self.tags.is_empty() {
            out.extend([String::new(), format!("Tags ({} characters in total):", self.length)]);
            out.extend(self.tags.iter().map(|t| format!("{}: {}{}", show(&format!("{}={}", t.tag, t.value)).trim_matches('`'), t.meaning, if t.in_record { "" } else { " [default]" })));
        }
        if let Some(at) = &self.publish_at {
            out.extend([String::new(), format!("Publish it as a TXT record at {at}")]);
        }
        out.extend([String::new(), format!("Rules: {}", self.rules), self.not_checked.into()]);
        out.join("\n")
    }
}
