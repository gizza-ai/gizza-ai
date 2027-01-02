//! Reads the record, or the records, that the domain has now.
use gizza_ai_spf_record_validator_core::{check, Report, Severity, MAX_RECORD_CHARS};

use crate::name::{note, show};
use crate::net;
use crate::Item;

const MECHANISMS: [&str; 8] = ["all", "include", "a", "mx", "ptr", "ip4", "ip6", "exists"];

#[derive(Default)]
pub struct Existing {
    pub items: Vec<Item>,
    /// The qualifiers of `all`, each once. Two records can have different ones.
    pub ends: Vec<char>,
    pub redirects: Vec<String>,
    /// exp= and unknown modifiers, which go to the end of the record.
    pub modifiers: Vec<String>,
    pub records: usize,
}

/// The name in front of a record in a zone file or in the output of dig.
pub fn owner(text: &str) -> Option<String> {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with(';'))?;
    let word = line.split_whitespace().next()?;
    let name = word.strip_suffix('.').unwrap_or(word);
    (name.contains('.') && !name.contains(['"', '=', ':'])).then(|| name.to_ascii_lowercase())
}

/// One report for each record. More than one is normal here: that is a reason to merge.
fn reports(text: &str) -> Result<Vec<(Report, Option<String>)>, String> {
    let first = match check(text, "") {
        Ok(r) => return Ok(vec![(r, owner(text))]),
        Err(e) => e,
    };
    let (mut out, mut rest) = (Vec::new(), 0);
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';')) {
        if line.to_ascii_lowercase().contains("v=spf1") {
            out.push((check(line, "").map_err(|e| format!("<existing_record>: {e}"))?, owner(line)));
        } else if !line.contains('"') {
            rest += 1;
        }
    }
    if out.len() < 2 || rest > 0 { Err(format!("<existing_record>: {first}")) } else { Ok(out) }
}

pub fn read(text: &str, domain: &str, notes: &mut Vec<String>, warnings: &mut Vec<String>) -> Result<Existing, String> {
    let mut out = Existing::default();
    if text.trim().is_empty() {
        return Ok(out);
    }
    if text.chars().count() > MAX_RECORD_CHARS {
        return Err(format!("<existing_record>: more than {MAX_RECORD_CHARS} characters. Paste only the SPF record."));
    }
    let reports = reports(text)?;
    out.records = reports.len();
    let mut names: Vec<&String> = reports.iter().filter_map(|(_, o)| o.as_ref()).collect();
    names.dedup();
    if names.len() > 1 {
        return Err(format!("<existing_record>: the records belong to different names, {} and {}. Merge only records of one domain.", show(names[0]), show(names[1])));
    }
    if let Some(name) = names.first().filter(|n| domain != crate::ZONE && **n != domain) {
        warnings.push(format!("The existing record belongs to {}, but the new one is for {domain}. Terms such as a and mx then mean other servers. Check that this is what you want.", show(name)));
    }
    for (report, _) in &reports {
        let errors: Vec<&str> = report.findings.iter().filter(|f| f.severity == Severity::Error).take(3).map(|f| f.message.as_str()).collect();
        if !errors.is_empty() {
            return Err(format!("<existing_record>: the record is not valid, so it cannot be merged. Correct this first: {}", errors.join(" ")));
        }
        notes.extend(report.findings.iter().filter(|f| f.severity == Severity::Info && f.message.contains("left out")).map(|f| f.message.clone()));
        one(report, domain, &mut out, notes)?;
    }
    if out.records > 1 {
        if let Some(i) = out.items.iter().find(|i| i.qualifier != '+') {
            return Err(format!("<existing_record>: one of the {} records has {}, which is not a plain pass. The order of the terms then decides the result, and it is not clear which record comes first. Merge them by hand and enter one record.", out.records, show(&i.text())));
        }
    }
    Ok(out)
}

fn one(report: &Report, domain: &str, out: &mut Existing, notes: &mut Vec<String>) -> Result<(), String> {
    let terms: Vec<&str> = report.record.split(' ').skip(1).filter(|t| !t.is_empty()).collect();
    if terms.len() > report.terms.len() {
        return Err(format!("<existing_record>: the record has {} terms, more than this tool can merge.", terms.len()));
    }
    let (mut all, mut redirect): (Option<&str>, Option<String>) = (None, None);
    for term in terms {
        if term.contains(['"', '\\']) {
            return Err(format!("<existing_record>: {} has a quotation mark or a backslash, which this tool cannot write into a zone file safely.", show(term)));
        }
        let name_end = term.find([':', '/', '=']).unwrap_or(term.len());
        let (name, rest) = term.split_at(name_end);
        let lower = name.to_ascii_lowercase();
        if let Some(value) = rest.strip_prefix('=') {
            match lower.as_str() {
                "redirect" => {
                    redirect = Some(value.strip_suffix('.').filter(|v| !v.contains('%')).unwrap_or(value).to_string());
                }
                "v" => return Err(format!("<existing_record>: {} is in the middle of the record. If these are two records, write each on its own line, and they will be merged.", show(term))),
                n if MECHANISMS.contains(&n) => return Err(format!("<existing_record>: {} has \"=\" instead of a colon, so receivers ignore it today. Write {n}:{value} if it should count, or remove it.", show(term))),
                _ if out.modifiers.iter().any(|m| m == term) => {}
                "exp" if out.modifiers.iter().any(|m| m.to_ascii_lowercase().starts_with("exp=")) => return Err("<existing_record>: the records have different exp= terms. Keep only one.".into()),
                _ => out.modifiers.push(term.into()),
            }
            continue;
        }
        if let Some(all) = all {
            return Err(format!("<existing_record>: {} comes after {all}, so it has no effect today. It is not clear whether it should count: move it in front of {all} if it should, or remove it.", show(term)));
        }
        let (qualifier, bare) = match term.chars().next() {
            Some(c @ ('+' | '-' | '~' | '?')) => (c, term.get(1..).unwrap_or("")),
            _ => ('+', term),
        };
        if bare.eq_ignore_ascii_case("all") {
            all = Some(term);
            if !out.ends.contains(&qualifier) {
                out.ends.push(qualifier);
            }
            continue;
        }
        let item = item(bare, qualifier, domain, notes);
        if item.net.is_some_and(|n| n.prefix == 0 && qualifier == '+') {
            return Err(format!("<existing_record>: {} lets every server in the world send as your domain. Remove it.", show(term)));
        }
        if out.items.iter().any(|i| i.key == item.key) {
            note(notes, format!("{} tests the same as an earlier term of the existing record, so it was left out.", show(term)));
        } else {
            out.items.push(item);
        }
    }
    match redirect {
        Some(r) if all.is_some() => notes.push(format!("redirect={r} was left out: receivers ignore it, because the existing record also has all.")),
        Some(r) if !out.redirects.iter().any(|o| o.eq_ignore_ascii_case(&r)) => out.redirects.push(r),
        _ => {}
    }
    Ok(())
}

/// A term that the validator has accepted.
fn item(bare: &str, qualifier: char, domain: &str, notes: &mut Vec<String>) -> Item {
    let end = bare.find([':', '/']).unwrap_or(bare.len());
    let (name, rest) = bare.split_at(end);
    let name = name.to_ascii_lowercase();
    if let Some((net, changed)) = rest.strip_prefix(':').filter(|_| name.starts_with("ip")).and_then(net::known) {
        if changed {
            let ip = rest.trim_start_matches(':').split('/').next().unwrap_or("");
            note(notes, net::normalized(bare, &net, ip));
        }
        return Item::net(net, qualifier, false);
    }
    Item::new(format!("{name}{rest}"), qualifier, domain, false)
}
