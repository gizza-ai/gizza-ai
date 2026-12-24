//! Checks the text of an SPF record against RFC 7208, without DNS.
mod input;
mod terms;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use terms::{parse, show, Kind, Term};

pub const MAX_RECORD_CHARS: usize = 10_000;
pub const MAX_INCLUDED_CHARS: usize = 50_000;
pub const MAX_LOOKUPS: u32 = 10;
/// From here on the lookup count is a warning.
pub const CLOSE_LOOKUPS: u32 = 8;
/// Counting stops here, so that records that include each other do not take forever.
pub const COUNT_CAP: u32 = 100;
pub const MAX_LISTED_TERMS: usize = 100;
pub const MAX_LISTED_FINDINGS: usize = 50;
/// RFC 1035, section 3.3: one string of a TXT record.
pub const MAX_STRING: usize = 255;
/// RFC 7208, section 3.4.
pub const MAX_COMFORTABLE: usize = 450;

pub const NOT_CHECKED: &str = "DNS is not queried. Not checked: whether the domains exist, whether they have records, and whether this is the record your domain publishes. More than 2 lookups without an answer also give permerror, and so does an mx with more than 10 mail servers.";

#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Serialize)]
pub struct Finding {
    pub severity: Severity,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct Lookups {
    /// Lookups found so far. With `complete: false` the real number can be higher.
    pub count: u32,
    pub limit: u32,
    /// Lookups caused by terms of this record itself.
    pub in_record: u32,
    pub complete: bool,
    /// Domains of include and redirect whose record was not given.
    pub not_followed: Vec<String>,
    /// within_limit, exceeded, incomplete or not_checked
    pub status: &'static str,
}

#[derive(Debug, Serialize)]
pub struct TermRow {
    pub term: String,
    pub meaning: String,
    /// The lookups of this term and of the records behind it, as far as they were given.
    pub lookups: u32,
    /// False if a record behind this term was not given, so that there can be more lookups.
    pub lookups_complete: bool,
    /// False for terms that are not valid or that receivers skip.
    pub used: bool,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub valid: bool,
    pub summary: String,
    pub record: String,
    pub length: usize,
    pub lookups: Lookups,
    /// Result for senders that no mechanism matches; permerror if the record is not valid.
    pub other_senders: String,
    pub findings: Vec<Finding>,
    pub terms: Vec<TermRow>,
    pub not_checked: &'static str,
}

struct Parsed {
    terms: Vec<Term>,
    /// Position of the first `all`.
    all: Option<usize>,
}

impl Parsed {
    fn new(text: &str) -> Self {
        let terms: Vec<Term> = text.split(' ').skip(1).filter(|t| !t.is_empty()).map(parse).collect();
        let all = terms.iter().position(|t| t.kind == Kind::All);
        Parsed { terms, all }
    }

    /// Mechanisms after `all` are never reached, and `all` switches `redirect` off.
    fn used(&self, i: usize) -> bool {
        let t = &self.terms[i];
        match self.all {
            _ if matches!(t.kind, Kind::Invalid | Kind::OtherModifier) => false,
            Some(all) if t.is_mechanism() => i <= all,
            Some(_) => t.kind != Kind::Redirect,
            None => true,
        }
    }

    /// `+all` without earlier terms that keep somebody out (as in RFC 7208, appendix A.4).
    fn passes_everyone(&self) -> bool {
        self.all.is_some_and(|all| self.terms[..=all].iter().all(|t| !t.is_mechanism() || t.qualifier == '+'))
    }

    /// The terms with a lookup, in the order in which they are evaluated: redirect comes last.
    fn lookups(&self) -> Vec<usize> {
        let mut found: Vec<usize> = (0..self.terms.len()).filter(|&i| self.used(i) && self.terms[i].needs_lookup()).collect();
        found.sort_by_key(|&i| self.terms[i].kind == Kind::Redirect);
        found
    }
}

struct Counter<'a> {
    records: &'a HashMap<String, Parsed>,
    count: u32,
    not_followed: Vec<String>,
    /// Set when a record is missing or counting stopped.
    open: bool,
    visited: HashSet<String>,
    looped: Option<String>,
}

impl Counter<'_> {
    fn term(&mut self, t: &Term, path: &mut Vec<String>) {
        if self.count >= COUNT_CAP {
            self.open = true;
            return;
        }
        self.count += 1;
        let Some(target) = t.domain.as_deref().filter(|_| matches!(t.kind, Kind::Include | Kind::Redirect)) else { return };
        let key = input::domain_key(target);
        // %{d} is the domain of the record that has the term.
        if path.contains(&key) || key == "%{d}" {
            self.open = true;
            self.looped.get_or_insert(target.into());
        } else if let Some(record) = self.records.get(&key) {
            self.visited.insert(key.clone());
            path.push(key);
            for i in record.lookups() {
                self.term(&record.terms[i], path);
            }
            path.pop();
        } else {
            self.open = true;
            if !self.not_followed.contains(&key) {
                self.not_followed.push(key);
            }
        }
    }
}

fn too_long(what: &str, text: &str, max: usize) -> Result<(), String> {
    match text.chars().count() {
        n if n > max => Err(format!("{what} has {n} characters; at most {max} are allowed.")),
        _ => Ok(()),
    }
}

/// `Err` is for input that is not one readable SPF record; faults inside a record are findings.
pub fn check(record: &str, included_records: &str) -> Result<Report, String> {
    too_long("The input", record, MAX_RECORD_CHARS)?;
    too_long("included_records", included_records, MAX_INCLUDED_CHARS)?;
    let (rec, ignored) = input::main_record(record)?;
    let included = input::included(included_records)?;
    let mut f = Vec::new();
    let mut add = |severity, message: String| f.push(Finding { severity, message });
    use Severity::{Error, Info, Warning};

    if ignored > 0 {
        add(Info, format!("{ignored} other TXT record{} in the input {} left out.", s(ignored), if ignored == 1 { "was" } else { "were" }));
    }
    let length = rec.text.chars().count();
    size(&rec, length, &mut add);
    if !input::has_version(&rec.text) {
        add(Error, version_fault(&rec));
        return Ok(finish(rec.text, length, f, None));
    }

    let parsed = Parsed::new(&rec.text);
    for &at in &rec.joins {
        let (left, right) = rec.text.split_at(at);
        let word = right.split(' ').next().unwrap_or("");
        if !left.ends_with([' ', ':', '=', '/', '+', '-', '~', '?']) && terms::looks_like_term(word) {
            add(Warning, format!("Quoted strings are joined without a space, so {} and {} become one word. If they are two terms, put a space inside the quotes.", show(left.rsplit(' ').next().unwrap_or("")), show(word)));
        }
    }
    let records: HashMap<String, Parsed> = included.iter().map(|(name, r)| (name.clone(), Parsed::new(&r.text))).collect();
    let mut counter = Counter { records: &records, count: 0, not_followed: vec![], open: false, visited: HashSet::new(), looped: None };
    let mut path: Vec<String> = rec.name.iter().cloned().collect();
    let mut per_term = vec![(0, true); parsed.terms.len()];
    // The lookups of a term that cannot be read are not known.
    let unread = |p: &Parsed| p.terms.iter().any(|t| t.kind == Kind::Invalid);
    let mut open = unread(&parsed);
    for i in parsed.lookups() {
        let before = counter.count;
        counter.open = false;
        counter.term(&parsed.terms[i], &mut path);
        per_term[i] = (counter.count - before, !counter.open);
        open |= counter.open;
    }

    open |= counter.visited.iter().any(|name| unread(&records[name]));

    let mut seen = HashMap::new();
    for (i, t) in parsed.terms.iter().enumerate() {
        let name = show(&t.text);
        if let Some(e) = &t.error {
            add(Error, format!("{name} {e}"));
            continue;
        }
        if !parsed.used(i) && t.kind != Kind::OtherModifier {
            add(Warning, if t.kind == Kind::Redirect {
                format!("{name} is ignored because the record has an all mechanism. Remove one of the two. Its lookup is not counted here, but some checkers do count it.")
            } else {
                format!("{name} comes after {}, so it is never reached. Move it in front, or remove it. {}", show(&parsed.terms[parsed.all.unwrap_or(0)].text), if t.needs_lookup() { "Its lookup is not counted." } else { "" }).trim_end().into()
            });
            continue;
        }
        t.warnings.iter().for_each(|w| add(Warning, format!("{name} {w}")));
        t.infos.iter().for_each(|w| add(Info, format!("{name} {w}")));
        if t.is_mechanism() && seen.insert(t.key(), i).is_some() {
            add(Warning, format!("{name} tests the same as an earlier term, so it has no effect{}. Remove it.", if t.needs_lookup() { ", but it counts as another lookup" } else { "" }));
        }
    }
    for kind in [Kind::Redirect, Kind::Exp] {
        let n = parsed.terms.iter().filter(|t| t.kind == kind).count();
        if n > 1 {
            add(Error, format!("{} is there {n} times. It may be there only once.", if kind == Kind::Redirect { "redirect=" } else { "exp=" }));
        }
    }

    for (name, _) in &included {
        let r = &records[name];
        if !counter.visited.contains(name) {
            add(Info, format!("The record given for {} was not used: no include or redirect that receivers follow leads to it.", show(name)));
            continue;
        }
        let bad = r.terms.iter().find_map(|t| t.error.as_ref().map(|e| (t, e)));
        if let Some((t, e)) = bad {
            add(Error, format!("The record given for {} is not valid, which makes this one fail too: {} {e}", show(name), show(&t.text)));
        } else if [Kind::Redirect, Kind::Exp].iter().any(|k| r.terms.iter().filter(|t| t.kind == *k).count() > 1) {
            add(Error, format!("The record given for {} is not valid, which makes this one fail too: redirect= and exp= may be there only once.", show(name)));
        }
        if r.passes_everyone() {
            add(Warning, format!("The record given for {} has +all, so it passes every sender on the internet.", show(name)));
        }
    }

    let (all, redirect) = (parsed.all.map(|i| &parsed.terms[i]), parsed.terms.iter().find(|t| t.kind == Kind::Redirect));
    let other_senders = match (all, redirect) {
        (Some(t), _) => format!("{} ({})", t.result(), plain_all(t)),
        (None, Some(t)) => format!("decided by the record of {}", t.domain.as_deref().unwrap_or("")),
        (None, None) => "neutral (no all or redirect)".into(),
    };
    match all.map(|t| t.qualifier) {
        Some('+') if parsed.passes_everyone() => add(Warning, "+all lets every server on the internet send as this domain. Use ~all or -all.".into()),
        Some('+') => add(Warning, "+all gives pass to every sender that no earlier term matched. That is only safe if the earlier terms keep out everybody else. Most records end with ~all or -all.".into()),
        Some('?') => add(Warning, "?all makes no statement about other senders, so the record does not protect against forged mail. Use ~all or -all.".into()),
        None if redirect.is_none() && parsed.terms.iter().all(|t| t.error.is_none()) => add(Warning, "There is no all mechanism and no redirect, so other senders get neutral. End the record with ~all or -all.".into()),
        _ => {}
    }

    let lookups = count_findings(&counter, !open, parsed.lookups().len() as u32, &mut add);
    let rows = parsed.terms.iter().enumerate().map(|(i, t)| TermRow { term: t.text.clone(), meaning: t.meaning.clone(), lookups: per_term[i].0, lookups_complete: per_term[i].1, used: parsed.used(i) }).collect();
    Ok(finish(rec.text, length, f, Some((lookups, other_senders, rows))))
}

fn plain_all(t: &Term) -> String {
    format!("{}all", t.qualifier)
}

fn s(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

fn size(rec: &input::Record, length: usize, add: &mut impl FnMut(Severity, String)) {
    if let Some(n) = rec.strings.iter().find(|n| **n > MAX_STRING) {
        add(Severity::Error, format!("A quoted string has {n} characters. One string of a TXT record holds at most {MAX_STRING}, so split it into several quoted strings."));
    } else if rec.strings.is_empty() && length > MAX_STRING {
        add(Severity::Warning, format!("The record has {length} characters. In DNS it must be split into strings of at most {MAX_STRING}. Many providers do that for you; in a zone file you write \"part one\" \"part two\"."));
    }
    if length > MAX_COMFORTABLE {
        add(Severity::Warning, format!("The record has {length} characters. RFC 7208 advises staying under {MAX_COMFORTABLE} for the name and all TXT records of the domain together, because larger DNS answers can get lost."));
    }
    if rec.kind == Some(input::Type::Spf) {
        add(Severity::Warning, "The record has the DNS type SPF, which receivers no longer query. Publish it as type TXT.".into());
    }
    if rec.kind.is_some() && rec.strings.is_empty() {
        add(Severity::Warning, "The text after the record type has no quotes. In a zone file, every word would become a string of its own, and they are joined without spaces, which breaks the record. It was checked as if it had quotes.".into());
    }
}

fn version_fault(rec: &input::Record) -> String {
    let text = rec.text.as_str();
    let lower = text.to_ascii_lowercase();
    let after = lower.strip_prefix("v=spf1").and_then(|r| r.chars().next());
    let why = match after {
        _ if text.starts_with([' ', '\t']) => "There is a space in front of v=spf1.".into(),
        Some(c) if c.is_ascii_digit() || c == '.' => "The version is not 1.".into(),
        Some(c) if !(' '..='~').contains(&c) => format!("After v=spf1 comes {}. Retype the space.", terms::char_name(c)),
        Some(_) if !rec.joins.is_empty() => "There is no space after v=spf1. Quoted strings are joined without a space, so put one inside the quotes.".into(),
        Some(_) => "There is no space after v=spf1.".into(),
        None if lower.starts_with("v=spf2") => "This is a Sender ID record (spf2.0), which is obsolete.".into(),
        None => "The version is not v=spf1.".into(),
    };
    format!("{why} The record must start with exactly v=spf1 and a space; otherwise receivers ignore it, as if the domain had no SPF record. The rest was not checked.")
}

fn count_findings(c: &Counter, complete: bool, in_record: u32, add: &mut impl FnMut(Severity, String)) -> Lookups {
    use Severity::{Error, Info, Warning};
    let exceeded = c.count > MAX_LOOKUPS || c.looped.is_some();
    let at_least = if complete { "" } else { "at least " };
    if let Some(d) = &c.looped {
        add(Error, format!("The records include each other in a loop, back to {}. Receivers stop at {MAX_LOOKUPS} lookups and return permerror.", show(d)));
    } else if exceeded {
        add(Error, format!("The record needs {at_least}{} DNS lookups, but only {MAX_LOOKUPS} are allowed. Senders matched by an earlier term still get their result; all others get permerror. Remove unused include, a and mx terms, or replace a and mx with ip4 and ip6.", c.count));
    }
    let names = c.not_followed.iter().take(5).map(|d| show(d)).collect::<Vec<_>>().join(", ");
    let more = if c.not_followed.len() > 5 { format!(" and {} more", c.not_followed.len() - 5) } else { String::new() };
    if !exceeded && !c.not_followed.is_empty() {
        let severity = if c.count >= CLOSE_LOOKUPS { Warning } else { Info };
        let left = match MAX_LOOKUPS - c.count {
            0 => "Any lookup in them breaks the limit".into(),
            n => format!("They may cause at most {n} more"),
        };
        add(severity, format!("The lookup count is not complete: {} of {MAX_LOOKUPS} are known, and the records of {names}{more} can add their own. {left}. Paste those records into included_records to count them.", c.count));
    } else if !exceeded && c.count >= CLOSE_LOOKUPS {
        add(Warning, format!("The record uses {} of {MAX_LOOKUPS} DNS lookups. If a provider adds lookups to its own record, this one can break without a change on your side.", c.count));
    }
    Lookups {
        count: c.count,
        limit: MAX_LOOKUPS,
        in_record,
        complete,
        not_followed: c.not_followed.clone(),
        status: if exceeded { "exceeded" } else if complete { "within_limit" } else { "incomplete" },
    }
}

fn finish(record: String, length: usize, mut findings: Vec<Finding>, checked: Option<(Lookups, String, Vec<TermRow>)>) -> Report {
    findings.sort_by_key(|f| f.severity);
    let count = |s| findings.iter().filter(|f| f.severity == s).count();
    let (errors, warnings) = (count(Severity::Error), count(Severity::Warning));
    let mut summary = match (errors, warnings) {
        (0, 0) => "Valid SPF record.".to_string(),
        (0, w) => format!("Valid SPF record, with {w} warning{}.", s(w)),
        (1, _) if checked.as_ref().is_some_and(|c| c.0.status == "exceeded") => format!("Not valid: over the limit of {MAX_LOOKUPS} DNS lookups. Receivers return permerror for every sender that is not matched before the limit."),
        (e, _) if checked.is_some() => format!("Not valid: {e} error{}. Receivers return permerror.", s(e)),
        _ => "Not valid: receivers ignore this record.".into(),
    };
    if findings.len() > MAX_LISTED_FINDINGS {
        let more = findings.len() - MAX_LISTED_FINDINGS;
        findings.truncate(MAX_LISTED_FINDINGS);
        findings.push(Finding { severity: Severity::Info, message: format!("{more} more findings are not listed.") });
    }
    let (lookups, mut other_senders, mut terms) = checked.unwrap_or_else(|| (Lookups { count: 0, limit: MAX_LOOKUPS, in_record: 0, complete: false, not_followed: vec![], status: "not_checked" }, "not checked".into(), vec![]));
    if lookups.status != "not_checked" {
        summary.push_str(&format!(" DNS lookups: {} of {MAX_LOOKUPS}.", lookups.shown()));
        if errors > 0 {
            other_senders = "permerror".into();
        } else {
            summary.push_str(&format!(" Other senders: {other_senders}."));
        }
    }
    if terms.len() > MAX_LISTED_TERMS {
        let more = terms.len() - MAX_LISTED_TERMS;
        terms.truncate(MAX_LISTED_TERMS);
        findings.push(Finding { severity: Severity::Info, message: format!("{more} more terms were checked but are not listed.") });
    }
    Report { valid: errors == 0, summary, record, length, lookups, other_senders, findings, terms, not_checked: NOT_CHECKED }
}

impl Lookups {
    fn shown(&self) -> String {
        if self.complete { self.count.to_string() } else { format!("at least {}", self.count) }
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
                    Severity::Error => "Error",
                    Severity::Warning => "Warning",
                    Severity::Info => "Note",
                };
                format!("{label}: {}", f.message)
            }));
        }
        if !self.terms.is_empty() {
            out.extend([String::new(), format!("Terms, in order ({} characters in total):", self.length)]);
            out.extend(self.terms.iter().map(|t| {
                let lookups = match t.lookups {
                    0 => String::new(),
                    n => format!(" [{}{n} lookup{}]", if t.lookups_complete { "" } else { "at least " }, s(n as usize)),
                };
                let skipped = if t.used || t.meaning.starts_with("not valid") || t.meaning.contains("ignored") { "" } else { " (never used)" };
                format!("{} = {}{skipped}{lookups}", show(&t.term).trim_matches('`'), t.meaning)
            }));
        }
        out.extend([String::new(), self.not_checked.into()]);
        out.join("\n")
    }
}
