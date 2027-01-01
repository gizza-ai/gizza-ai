//! Builds a DMARC record by RFC 9989, without DNS. The tag set is that of the validator in
//! blocks/dmarc-record-validator, and the tests pass every kind of record through it.
mod address;
mod name;
#[cfg(test)]
mod tests;

use address::{addresses, Address};
pub use address::{MAX_ADDRESSES, MAX_LIST_CHARS};
use name::{ascii, is_below, organization, same_owner, show};
pub use name::MAX_NAME;
use serde::Serialize;

pub const POLICIES: [&str; 3] = ["none", "quarantine", "reject"];
pub const SUB_POLICIES: [&str; 4] = ["inherit", "none", "quarantine", "reject"];
pub const ALIGNMENTS: [&str; 2] = ["relaxed", "strict"];
/// All sets that RFC 9989, section 4.8 allows: 0 and 1 exclude each other.
pub const FAILURE_OPTIONS: [&str; 11] = ["0", "1", "d", "s", "d:s", "0:d", "0:s", "0:d:s", "1:d", "1:s", "1:d:s"];
pub const TTL: u32 = 3600;
/// RFC 1035, section 3.3: one string of a TXT record.
pub const MAX_STRING: usize = 255;
/// Longer answers do not fit in one usual UDP packet.
const LONG_RECORD: usize = 1000;

/// Mailbox providers without a record that allows reports about other domains. Looked up for
/// example.com on 2027-01-01; yahoo.com has one and is not in the list.
const NO_REPORTS: [&str; 22] = [
    "gmail.com", "googlemail.com", "outlook.com", "hotmail.com", "live.com", "msn.com", "icloud.com", "me.com", "aol.com", "proton.me", "protonmail.com", "gmx.com", "gmx.de", "gmx.net", "web.de",
    "mail.com", "zoho.com", "yandex.com", "yandex.ru", "qq.com", "163.com", "fastmail.com",
];

pub const ALIGNMENT_NOTE: &str = "DMARC does nothing on its own. A message passes only if SPF or DKIM passes for the domain in its From address (or, if relaxed, for a domain of the same organization). Set up both before you use quarantine or reject.";

/// All fields as text; an empty one means the default.
#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub domain: &'a str,
    pub policy: &'a str,
    pub subdomain_policy: &'a str,
    pub nonexistent_subdomain_policy: &'a str,
    pub aggregate_reports: &'a str,
    pub failure_reports: &'a str,
    pub dkim_alignment: &'a str,
    pub spf_alignment: &'a str,
    pub failure_options: &'a str,
    pub test_mode: &'a str,
    pub percentage: &'a str,
}

#[derive(Debug, Serialize)]
pub struct Tag {
    pub tag: &'static str,
    pub value: String,
    pub meaning: String,
    /// False for a default that the record does not mention.
    pub in_record: bool,
}

#[derive(Debug, Serialize)]
pub struct Authorization {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub value: &'static str,
    pub zone_line: String,
    /// The domain whose owner must publish it.
    pub publisher: String,
    pub explanation: String,
}

#[derive(Debug, Serialize)]
pub struct Step {
    pub step: usize,
    pub policy: &'static str,
    pub value: String,
    /// The record that was asked for, apart from test mode and percentage.
    pub chosen: bool,
    /// What to do and to look for before this record is published.
    pub before: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Output {
    pub summary: String,
    /// Full name of the TXT record.
    pub name: String,
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub value: String,
    pub zone_line: String,
    pub where_to_publish: String,
    /// Records that other domains must publish so that they get the reports.
    pub authorization_records: Vec<Authorization>,
    pub warnings: Vec<String>,
    pub notes: Vec<String>,
    pub tags: Vec<Tag>,
    pub rollout: Vec<Step>,
}

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
enum Policy {
    None,
    Quarantine,
    Reject,
}
use Policy::{Quarantine, Reject};

const LEVELS: [Policy; 3] = [Policy::None, Quarantine, Reject];

impl Policy {
    fn name(self) -> &'static str {
        POLICIES[self as usize]
    }

    /// With `t=y`, one level lower (RFC 9989, section 4.7).
    fn lower(self) -> Policy {
        if self == Reject { Quarantine } else { Policy::None }
    }

    fn meaning(self) -> &'static str {
        match self {
            Policy::None => "only monitor: receivers are not asked to do anything with mail that fails",
            Quarantine => "treat mail that fails as suspicious, usually put it in the spam folder",
            Reject => "refuse mail that fails",
        }
    }
}

/// The settings that make up a record.
#[derive(Clone)]
struct Settings {
    p: Policy,
    sp: Option<Policy>,
    np: Option<Policy>,
    strict_dkim: bool,
    strict_spf: bool,
    rua: Vec<Address>,
    ruf: Vec<Address>,
    fo: &'static str,
    test: bool,
    pct: Option<u32>,
}

fn uris(list: &[Address]) -> String {
    list.iter().map(|a| a.uri.as_str()).collect::<Vec<_>>().join(",")
}

impl Settings {
    /// Tags in the order of the record. v is first because RFC 9989 demands it, and p second
    /// because RFC 7489 does.
    fn tags(&self) -> Vec<(&'static str, String)> {
        let mut out = vec![("v", "DMARC1".to_string()), ("p", self.p.name().into())];
        let mut add = |when: bool, tag, value: String| {
            if when {
                out.push((tag, value));
            }
        };
        add(self.sp.is_some(), "sp", self.sp.map_or("", Policy::name).into());
        add(self.np.is_some(), "np", self.np.map_or("", Policy::name).into());
        add(self.strict_dkim, "adkim", "s".into());
        add(self.strict_spf, "aspf", "s".into());
        add(!self.rua.is_empty(), "rua", uris(&self.rua));
        add(!self.ruf.is_empty(), "ruf", uris(&self.ruf));
        add(!self.ruf.is_empty() && self.fo != "0", "fo", self.fo.into());
        add(self.test, "t", "y".into());
        add(self.pct.is_some(), "pct", self.pct.unwrap_or(100).to_string());
        out
    }

    fn record(&self) -> String {
        self.tags().iter().map(|(t, v)| format!("{t}={v}")).collect::<Vec<_>>().join("; ")
    }
}

fn clean(text: &str) -> String {
    text.trim().to_ascii_lowercase()
}

fn policy(param: &str, text: &str, inherit: bool) -> Result<Option<Policy>, String> {
    let value = clean(text);
    if value.is_empty() || inherit && value == "inherit" {
        return Ok(None);
    }
    LEVELS.into_iter().find(|p| p.name() == value).map(Some).ok_or_else(|| {
        let first = if inherit { "inherit (no own policy), " } else { "" };
        format!("{param}: {} is not a policy. Use {first}none (only monitor), quarantine (spam folder) or reject (refuse the mail).", show(text.trim()))
    })
}

fn strict(param: &str, text: &str) -> Result<bool, String> {
    match clean(text).as_str() {
        "" | "relaxed" | "r" => Ok(false),
        "strict" | "s" => Ok(true),
        _ => Err(format!("{param}: {} is not a choice. Use relaxed (subdomains of one organization match each other) or strict (the domains must be equal).", show(text.trim()))),
    }
}

fn switch(param: &str, text: &str) -> Result<bool, String> {
    match clean(text).as_str() {
        "" | "false" | "no" | "off" | "0" | "n" => Ok(false),
        "true" | "yes" | "on" | "1" | "y" => Ok(true),
        _ => Err(format!("{param}: {} is not a choice. Use true or false.", show(text.trim()))),
    }
}

/// The set in the order of FAILURE_OPTIONS, whatever the order and the separators.
fn failure_options(text: &str) -> Result<&'static str, String> {
    let lower = clean(text);
    let given: Vec<&str> = lower.split([':', ',', ';', ' ']).filter(|o| !o.is_empty()).collect();
    if let Some(bad) = given.iter().find(|o| !["0", "1", "d", "s"].contains(o)) {
        return Err(format!("failure_options: {} is not an option. Use 0, 1, d and s with colons between them, such as 1:d:s.", show(bad)));
    }
    if given.contains(&"0") && given.contains(&"1") {
        return Err("failure_options: 0 and 1 exclude each other. Use 1 for a report if SPF or DKIM fails, or 0 for one only if both fail.".into());
    }
    let set = ["0", "1", "d", "s"].into_iter().filter(|o| given.contains(o)).collect::<Vec<_>>().join(":");
    Ok(FAILURE_OPTIONS.into_iter().find(|o| *o == set).unwrap_or("0"))
}

fn percentage(text: &str) -> Result<Option<u32>, String> {
    let text = text.trim();
    let number = text.strip_suffix('%').unwrap_or(text).trim_end();
    if text.is_empty() {
        return Ok(None);
    }
    let fraction = if number.starts_with(['0', '.']) && number.contains(['.', ',']) { " If a share such as 0.5 was meant as 50 percent, write 50." } else { "" };
    let digits = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    number.parse::<u32>().ok().filter(|n| digits && *n <= 100).map(Some).ok_or_else(|| format!("percentage: {} is not a whole number from 0 to 100.{fraction}", show(text)))
}

/// The domain of the record, in ASCII.
fn domain(text: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let text = text.trim();
    let fail = |why: &str| Err(format!("domain: {} {why} Enter the domain of your email addresses, such as example.com.", show(text)));
    if text.is_empty() {
        return Err("domain: nothing was entered. Enter the domain of your email addresses, such as example.com.".into());
    }
    if text.contains('@') {
        return fail("is an email address.");
    }
    if text.contains(['/', ':']) {
        return fail("is a web address.");
    }
    if text.contains([',', ';']) || text.contains(char::is_whitespace) {
        return fail("has a space or a separator in it. Each domain needs its own record: make them one at a time.");
    }
    if text.starts_with('*') {
        return fail("has a wildcard. The record of the main domain also counts for its subdomains.");
    }
    let rest = match text.get(..7).filter(|p| p.eq_ignore_ascii_case("_dmarc.")).and(text.get(7..)) {
        Some(rest) => {
            notes.push(format!("{} is the name of the record. It was read as the domain {}.", show(text), show(rest)));
            rest
        }
        None => text,
    };
    let name = ascii(rest, notes).or_else(|e| fail(&e))?;
    if name.len() + "_dmarc.".len() > MAX_NAME {
        return fail(&format!("is too long: with _dmarc in front, the name has more than {MAX_NAME} characters."));
    }
    Ok(name)
}

/// Quoted strings of at most 255 characters, split after a separator where possible.
fn zone_line(name: &str, value: &str) -> String {
    let (mut parts, mut rest) = (Vec::new(), value);
    while rest.len() > MAX_STRING {
        // The value is ASCII: every address and name was converted.
        let at = rest.get(..MAX_STRING).and_then(|head| head.rfind([',', ' '])).map_or(MAX_STRING, |i| i + 1);
        let (head, tail) = rest.split_at(at);
        parts.push(format!("\"{head}\""));
        rest = tail;
    }
    parts.push(format!("\"{rest}\""));
    let strings = if parts.len() == 1 { parts.remove(0) } else { format!("( {} )", parts.join(" ")) };
    format!("{name}. {TTL} IN TXT {strings}")
}

/// RFC 9990, section 4. The Public Suffix List decides who belongs together.
fn authorizations(domain: &str, s: &Settings, warnings: &mut Vec<String>, notes: &mut Vec<String>) -> Vec<Authorization> {
    let mut out: Vec<Authorization> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for host in s.rua.iter().chain(&s.ruf).map(|a| a.host.as_str()) {
        if seen.contains(&host) {
            continue;
        }
        seen.push(host);
        let name = format!("{domain}._report._dmarc.{host}");
        if same_owner(domain, host) {
            let parent = organization(domain).filter(|p| *p != domain);
            if let Some(parent) = parent.filter(|_| host != domain && !is_below(host, domain)) {
                notes.push(format!("{host} and {domain} both belong to {parent}. Newer receivers only see that if {parent} has a DMARC record too. Without one, {host} would need a TXT record at {name} with the value v=DMARC1;"));
            }
            continue;
        }
        if name.len() > MAX_NAME {
            warnings.push(format!("Reports to {host} are not possible: the record that allows them would need a name with more than {MAX_NAME} characters. Use an address at your own domain."));
            continue;
        }
        if NO_REPORTS.contains(&host) {
            warnings.push(format!("Reports to {host} will probably not arrive. The mail provider would have to publish a record that allows reports about {domain}, you cannot add it yourself, and {host} had none in January 2027. Use an address at your own domain, or a report service."));
        }
        out.push(Authorization {
            zone_line: zone_line(&name, "v=DMARC1;"),
            name,
            kind: "TXT",
            value: "v=DMARC1;",
            publisher: host.into(),
            explanation: format!("{host} does not belong to {domain}, so receivers only send reports there if the owner of {host} publishes this record. Report services normally have one for all customers (at *._report._dmarc.{host}); ask them."),
        });
    }
    out
}

/// Settings that are valid but risky, or without effect.
fn advice(domain: &str, s: &Settings, warnings: &mut Vec<String>, notes: &mut Vec<String>) {
    let parent = organization(domain).filter(|p| *p != domain);
    let sub = s.sp.unwrap_or(s.p);
    let np = s.np.unwrap_or(sub);
    let strictest = [s.p, sub, np].into_iter().fold(Policy::None, |a, b| if b > a { b } else { a });
    if s.rua.is_empty() {
        warnings.push(match s.p {
            Policy::None if strictest == Policy::None => "There is no address for aggregate reports. With the policy none, the record then does nothing. Add an address, such as dmarc@example.com at your own domain.".into(),
            p => format!("There is no address for aggregate reports, so you will not see if {}. Add one before you publish this record.", if p == Reject { "receivers refuse some of your own mail" } else { "some of your own mail fails" }),
        });
    }
    if let Some(parent) = parent {
        notes.push(format!("{domain} is a subdomain. This record counts only for addresses that end in @{domain}. If your addresses end in @{parent}, enter {parent} instead: a record at _dmarc.{parent} also covers the subdomains that have no record of their own."));
        if s.sp.is_some() || s.np.is_some() {
            warnings.push(format!("Receivers ignore sp and np in the record of a subdomain. They count only in the record at _dmarc.{parent}."));
        }
    } else {
        if organization(domain).is_none() {
            warnings.push(format!("{domain} is a public suffix: a name under which others have their own domains. Enter your own domain, such as example.{domain}. Operators of a public suffix need the tag psd=y, which this tool does not write."));
        }
        if s.p == Policy::None && strictest != Policy::None {
            notes.push(format!("The policy for {domain} itself is none, so forged mail from @{domain} is still delivered, although the policy for {} is stricter. That is right only if the domain is not ready yet and its subdomains are.", if sub == Policy::None { "subdomains that do not exist" } else { "subdomains" }));
        }
        if sub < s.p {
            warnings.push(format!("Subdomains are less protected than the domain ({} instead of {}). Forgers can use a subdomain instead.", sub.name(), s.p.name()));
        }
        if np < sub {
            warnings.push(format!("The policy for subdomains that do not exist ({}) is weaker than the one for real subdomains ({}). You send no mail from names that do not exist, so it can be as strict as you like.", np.name(), sub.name()));
        }
    }
    if s.p == Reject {
        notes.push("With reject, real mail can be lost. RFC 9989 asks for a month with none and a month with quarantine first, for DKIM signatures on all your mail (SPF alone breaks when mail is forwarded), and advises against reject if your users write to mailing lists.".into());
    }
    if s.test {
        if strictest == Policy::None {
            notes.push("Test mode (t=y) has no effect, because no policy is stricter than none.".into());
        } else {
            let older = match s.pct {
                Some(0) => "Older receivers do not know t, but pct=0 tells them nearly the same.".to_string(),
                Some(n) => format!("Older receivers do not know t. They follow pct={n} instead."),
                None => "Older receivers do not know t and apply the full policy. A percentage of 0 tells them nearly the same as test mode.".into(),
            };
            let text = format!("Test mode (t=y): receivers are asked to act one level lower, so reject becomes quarantine and quarantine becomes none. {older}");
            if s.pct == Some(0) { notes.push(text) } else { warnings.push(text) }
        }
    }
    if let Some(n) = s.pct {
        let start = "RFC 9989 dropped the pct tag";
        match n {
            100 => notes.push(format!("{start}, and newer receivers ignore it. 100 is the same as leaving it out.")),
            _ if strictest == Policy::None => notes.push(format!("{start}, and with the policy none it has no effect.")),
            0 if s.test => {}
            0 => warnings.push(format!("{start}: newer receivers ignore pct=0 and apply the full policy. Turn on test mode as well, which has replaced it.")),
            _ => warnings.push(format!("{start}: newer receivers ignore pct={n} and apply the policy to all mail that fails. Older ones apply it to about {n}% of that mail, and treat the rest one level lower.")),
        }
    }
    if !s.ruf.is_empty() {
        notes.push("Most receivers never send failure reports (ruf), for privacy reasons. Those that come can contain parts of real messages, so use a mailbox that few people can read.".into());
    }
    for (tag, list) in [("rua", &s.rua), ("ruf", &s.ruf)] {
        if list.len() > 2 {
            notes.push(format!("{tag} has {} addresses. Receivers that follow the older RFC 7489 may send reports to only two of them.", list.len()));
        }
    }
    notes.push(ALIGNMENT_NOTE.into());
}

fn explain(s: &Settings, is_subdomain: bool) -> Vec<Tag> {
    let alignment = |strict: bool, what: &str| {
        if strict {
            format!("strict: the {what} domain must be exactly the domain in the From address")
        } else {
            format!("relaxed: the {what} domain may be another subdomain of the same organization")
        }
    };
    let meaning = |tag: &str| match tag {
        "v" => "version of DMARC; must come first, in capitals".into(),
        "p" => format!("policy for the domain: {}", s.p.meaning()),
        "sp" | "np" if is_subdomain => "ignored in the record of a subdomain".into(),
        "sp" => format!("policy for subdomains: {}", s.sp.unwrap_or(s.p).meaning()),
        "np" => format!("policy for subdomains that do not exist: {}", s.np.or(s.sp).unwrap_or(s.p).meaning()),
        "adkim" => alignment(s.strict_dkim, "DKIM"),
        "aspf" => alignment(s.strict_spf, "SPF"),
        "rua" => "where aggregate reports go: statistics, normally once a day".into(),
        "ruf" => "where failure reports go: details of single messages".into(),
        "fo" => format!("when to send failure reports: {}", s.fo.split(':').map(|o| match o {
            "0" => "if neither SPF nor DKIM gives an aligned pass",
            "1" => "if SPF or DKIM gives no aligned pass",
            "d" => "if a DKIM signature fails",
            _ => "if SPF fails",
        }).collect::<Vec<_>>().join("; ")),
        "t" if s.test => "test mode: receivers are asked to act one level lower than the policy".into(),
        "t" => "no test mode: the policy counts as written".into(),
        _ => format!("older receivers apply the policy to {}% of the mail that fails; dropped by RFC 9989, newer receivers ignore it", s.pct.unwrap_or(100)),
    };
    let written = s.tags();
    let mut out: Vec<Tag> = written.iter().map(|(t, v)| Tag { tag: t, value: v.clone(), meaning: meaning(t), in_record: true }).collect();
    let sub = s.sp.unwrap_or(s.p);
    for (tag, value, relevant) in [("sp", sub.name(), !is_subdomain), ("np", s.np.unwrap_or(sub).name(), !is_subdomain), ("adkim", "r", true), ("aspf", "r", true), ("fo", "0", !s.ruf.is_empty()), ("t", "n", true)] {
        if relevant && !written.iter().any(|(t, _)| *t == tag) {
            out.push(Tag { tag, value: value.into(), meaning: meaning(tag), in_record: false });
        }
    }
    out
}

/// What to check in the reports; the element names are those of RFC 9990.
const BEFORE: [&str; 3] = [
    "Set up SPF and DKIM for everything that sends mail as your domain, and the mailbox for the reports. This step changes nothing about delivery.",
    "Keep the first record for at least a month, so that monthly mail such as invoices is included. In the reports, go through every source_ip and decide whether it is yours: your mail server, newsletters, shop, invoices, help desk. Each of your sources needs pass for dkim or spf under policy_evaluated. Fix those that show fail for both. Sources that are not yours may fail: that is the mail the policy is for.",
    "Keep quarantine for at least a month too. In the reports, rows with the disposition quarantine must only be sources that are not yours. Your own sources should pass with dkim, not only with spf, because SPF breaks when mail is forwarded. Ask your users about mail that landed in spam, and whether they write to mailing lists: then RFC 9989 advises to stay at quarantine.",
];

/// The first step if `np` is set.
const ONLY_MADE_UP: &str = "Set up SPF and DKIM for everything that sends mail as your domain, and the mailbox for the reports. This step changes delivery only for mail from subdomains that do not exist in DNS. Check that none of your systems sends with such a name.";

/// The policy for subdomains rises with the one for the domain, up to the one chosen. Names that
/// do not exist send no real mail, so their policy needs no steps.
fn rollout(s: &Settings) -> Vec<Step> {
    LEVELS
        .into_iter()
        .enumerate()
        .map(|(i, level)| {
            let step = Settings { p: level, sp: s.sp.map(|sp| if sp < level { sp } else { level }), test: false, pct: None, ..s.clone() };
            Step { step: i + 1, policy: level.name(), value: step.record(), chosen: (step.p, step.sp, step.np) == (s.p, s.sp, s.np), before: if i == 0 && step.np.is_some_and(|np| np != Policy::None) { ONLY_MADE_UP } else { BEFORE[i] } }
        })
        .collect()
}

fn summary(name: &str, s: &Settings, is_subdomain: bool) -> String {
    let act = |p: Policy| if s.test { p.lower() } else { p }.name();
    let sub = s.sp.unwrap_or(s.p);
    let lowered = s.test && (s.p != Policy::None || !is_subdomain && (sub != Policy::None || s.np.is_some_and(|np| np != Policy::None)));
    let (p, sub, np) = (act(s.p), act(sub), act(s.np.unwrap_or(sub)));
    let others = match (sub, np) {
        _ if is_subdomain => String::new(),
        (a, b) if a == p && b == p => ", also for subdomains".into(),
        (a, b) if a == b => format!(", for subdomains {a}"),
        (a, b) => format!(", for subdomains {a}, for subdomains that do not exist {b}"),
    };
    let test = if lowered { ", one level lower than written because of test mode" } else { "" };
    format!("TXT record for {name}. Policy for mail that fails DMARC: {p}{others}{test}.")
}

pub fn generate(input: &Input) -> Result<Output, String> {
    let (mut warnings, mut notes) = (Vec::new(), Vec::new());
    let domain = domain(input.domain, &mut notes)?;
    let p = policy("policy", input.policy, false)?.unwrap_or(Policy::None);
    let sp = policy("subdomain_policy", input.subdomain_policy, true)?;
    let np = policy("nonexistent_subdomain_policy", input.nonexistent_subdomain_policy, true)?;
    let rua = addresses(input.aggregate_reports, &mut notes).map_err(|e| format!("aggregate_reports: {e}"))?;
    let ruf = addresses(input.failure_reports, &mut notes).map_err(|e| format!("failure_reports: {e}"))?;
    let s = Settings {
        p,
        sp,
        np,
        strict_dkim: strict("dkim_alignment", input.dkim_alignment)?,
        strict_spf: strict("spf_alignment", input.spf_alignment)?,
        rua,
        ruf,
        fo: failure_options(input.failure_options)?,
        test: switch("test_mode", input.test_mode)?,
        pct: percentage(input.percentage)?,
    };
    if s.ruf.is_empty() && s.fo != "0" {
        warnings.push(format!("fo={} was left out: it has no effect without an address for failure reports.", s.fo));
    }
    let authorization_records = authorizations(&domain, &s, &mut warnings, &mut notes);
    advice(&domain, &s, &mut warnings, &mut notes);

    let name = format!("_dmarc.{domain}");
    let value = s.record();
    if value.len() > LONG_RECORD {
        warnings.push(format!("The record has {} characters. Some DNS providers and receivers have trouble with such long answers. Use fewer addresses.", value.len()));
    } else if value.len() > MAX_STRING {
        notes.push(format!("The record has {} characters, but one string in DNS holds at most {MAX_STRING}. The zone file line is split into quoted parts, which receivers join again. Many web forms split it for you.", value.len()));
    }
    let rollout = rollout(&s);
    if !rollout.iter().any(|r| r.chosen) {
        notes.push("In the rollout, no step has exactly your policies, because each step raises the domain and its subdomains together, up to what you chose for the subdomains.".into());
    }
    // Two addresses at one domain give the same remark twice.
    let mut seen: Vec<String> = Vec::new();
    notes.retain(|n| !seen.contains(n) && { seen.push(n.clone()); true });

    let zone = organization(&domain).unwrap_or(&domain);
    let short = name.strip_suffix(zone).map_or("_dmarc", |n| n.trim_end_matches('.'));
    let is_subdomain = zone != domain;
    Ok(Output {
        summary: summary(&name, &s, is_subdomain),
        zone_line: zone_line(&name, &value),
        where_to_publish: format!("Add a TXT record with the name {name} and the value without quotation marks. If your DNS provider adds {zone} by itself, enter only {short} as the name. Replace a DMARC record that is already there: with two, receivers ignore both."),
        name,
        kind: "TXT",
        value,
        authorization_records,
        warnings,
        notes,
        tags: explain(&s, is_subdomain),
        rollout,
    })
}
