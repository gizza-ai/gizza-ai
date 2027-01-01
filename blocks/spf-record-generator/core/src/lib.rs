//! Builds an SPF record by RFC 7208, without DNS. Grammar, lookup count and the meaning of the
//! terms come from blocks/spf-record-validator: no record leaves this tool that it rejects.
mod existing;
mod name;
mod net;
#[cfg(test)]
mod tests;

use gizza_ai_spf_record_validator_core::{check, Severity};
pub use gizza_ai_spf_record_validator_core::{MAX_COMFORTABLE, MAX_LOOKUPS, MAX_RECORD_CHARS, MAX_STRING};
use name::{ascii, is_below, note, show, target, without_url};
pub use name::MAX_NAME;
use net::Net;
use serde::Serialize;

pub const MODES: [&str; 2] = ["sends_mail", "no_mail"];
pub const ENDINGS: [&str; 5] = ["auto", "softfail", "fail", "neutral", "allow_everyone"];
/// Without v=spf1 and the ending.
pub const MAX_TERMS: usize = 30;
/// For each of the three lists.
pub const MAX_LIST_CHARS: usize = 5000;
pub const TTL: u32 = 3600;
/// From here on a low rest of lookups is a warning.
pub const CLOSE_LOOKUPS: u32 = 8;
/// RFC 7208, section 4.6.4: more lookups without an answer ("void lookups") give permerror.
pub const MAX_EMPTY: usize = 2;
pub const GOOGLE: &str = "_spf.google.com";
pub const MICROSOFT: &str = "spf.protection.outlook.com";

/// The name of a record if no domain is given: the domain of the zone.
const ZONE: &str = "@";

/// Messages write parameters as `<name>`: agents see the name, visitors the label of the field.
const FIELDS: [(&str, &str); 11] = [
    ("domain", "Domain"),
    ("use_a", "\"The server of the domain itself\""),
    ("use_mx", "\"The mail servers of the domain\""),
    ("ip_addresses", "\"IP addresses that send\""),
    ("hosts", "\"Names of other servers\""),
    ("google_workspace", "\"Google Workspace\""),
    ("microsoft_365", "\"Microsoft 365\""),
    ("includes", "\"Includes of other mail providers\""),
    ("redirect", "\"Redirect\""),
    ("ending", "\"All other senders\""),
    ("existing_record", "\"Existing SPF record\""),
];

/// Mode no_mail, for agents and for visitors.
const NO_MAIL: [&str; 2] = ["set mode to no_mail", "choose \"The domain sends no mail\""];

/// All fields as text; an empty one means the default.
#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub domain: &'a str,
    pub use_a: &'a str,
    pub use_mx: &'a str,
    pub ip_addresses: &'a str,
    pub hosts: &'a str,
    pub google_workspace: &'a str,
    pub microsoft_365: &'a str,
    pub includes: &'a str,
    pub redirect: &'a str,
    pub ending: &'a str,
    pub mode: &'a str,
    pub existing_record: &'a str,
}

#[derive(Debug, Serialize)]
pub struct Lookups {
    /// Terms of this record that need a DNS lookup.
    pub count: u32,
    pub limit: u32,
    /// False if there is an include or a redirect: the record behind it can add lookups.
    pub complete: bool,
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct TermRow {
    pub term: String,
    pub meaning: String,
    pub lookups: u32,
}

#[derive(Debug, Serialize)]
pub struct Output {
    pub summary: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub value: String,
    pub zone_line: String,
    pub where_to_publish: String,
    /// Characters of the value.
    pub length: usize,
    pub lookups: Lookups,
    pub warnings: Vec<String>,
    pub notes: Vec<String>,
    pub terms: Vec<TermRow>,
}

/// One mechanism other than `all`.
#[derive(Clone, Debug)]
struct Item {
    /// Without the qualifier.
    bare: String,
    pub qualifier: char,
    /// Two items with the same key test the same thing.
    pub key: String,
    pub net: Option<Net>,
    new: bool,
}

impl Item {
    pub fn new(bare: String, qualifier: char, domain: &str, new: bool) -> Item {
        // Macro letters in capitals have another meaning.
        let mut key = if bare.contains('%') { bare.clone() } else { bare.trim_end_matches('.').to_ascii_lowercase() };
        for m in ["a", "mx"] {
            // a:example.com in the record of example.com is the same as a.
            if let Some(rest) = key.strip_prefix(m).and_then(|r| r.strip_prefix(':')).and_then(|r| r.strip_prefix(domain)) {
                if rest.is_empty() || rest.starts_with('/') {
                    key = format!("{m}{rest}");
                }
            }
        }
        Item { bare, qualifier, key, net: None, new }
    }

    pub fn net(net: Net, qualifier: char, new: bool) -> Item {
        Item { bare: net.term(), qualifier, key: net.term(), net: Some(net), new }
    }

    pub fn text(&self) -> String {
        if self.qualifier == '+' { self.bare.clone() } else { format!("{}{}", self.qualifier, self.bare) }
    }
}

fn switch(param: &str, text: &str) -> Result<bool, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "" | "false" | "no" | "off" | "0" => Ok(false),
        "true" | "yes" | "on" | "1" => Ok(true),
        _ => Err(format!("<{param}>: {} is not a choice. Use true or false.", show(text.trim()))),
    }
}

/// The qualifier of `all`, or `None` for auto.
fn ending(text: &str) -> Result<Option<char>, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "" | "auto" => Ok(None),
        "softfail" | "~all" | "~" => Ok(Some('~')),
        "fail" | "-all" | "-" => Ok(Some('-')),
        "neutral" | "?all" | "?" => Ok(Some('?')),
        "allow_everyone" => Ok(Some('+')),
        "pass" | "+all" | "all" | "+" => Err("<ending>: +all lets every server in the world send as your domain, so it is refused. Use softfail (~all) or fail (-all). If you really want it, use the ending allow_everyone.".into()),
        _ => Err(format!("<ending>: {} is not a choice. Use auto, softfail (~all), fail (-all), neutral (?all) or allow_everyone (+all).", show(text.trim()))),
    }
}

fn split<'a>(param: &str, text: &'a str) -> Result<Vec<&'a str>, String> {
    if text.chars().nth(MAX_LIST_CHARS).is_some() {
        return Err(format!("<{param}>: more than {MAX_LIST_CHARS} characters. A record can have at most {MAX_TERMS} terms."));
    }
    Ok(text.split(|c: char| c.is_whitespace() || c == ',' || c == ';').filter(|e| !e.is_empty()).collect())
}

/// The domain of the record, or the one that the existing record names, or `@`.
fn the_domain(input: &Input, notes: &mut Vec<String>) -> Result<String, String> {
    let text = input.domain.trim();
    if text.is_empty() {
        if let Some(name) = existing::owner(input.existing_record).and_then(|o| ascii(&o, &mut Vec::new()).ok()) {
            notes.push(format!("The domain {name} was taken from the existing record."));
            return Ok(name);
        }
        notes.push("No domain was given, so the name is @, which stands for the domain of the zone. With a domain, the tool can also find terms that name the domain itself.".into());
        return Ok(ZONE.into());
    }
    let fail = |why: &str| Err(format!("<domain>: {} {why} Enter the domain of your email addresses, such as example.com.", show(text)));
    if text.contains([',', ';']) || text.contains(char::is_whitespace) {
        return fail("has a space or a separator in it. Each domain needs its own record: make them one at a time.");
    }
    if text.to_ascii_lowercase().starts_with("v=spf1") {
        return fail("is the start of a record, which belongs into <existing_record>.");
    }
    let mut host = without_url(text, notes);
    if let Some((_, after)) = host.rsplit_once('@').filter(|(user, _)| !user.is_empty() && !text.contains("://")) {
        let after = after.to_string();
        notes.push(format!("{} is an email address. Its domain {} was used.", show(text), show(&after)));
        host = after;
    }
    if host.parse::<std::net::IpAddr>().is_ok() {
        return fail("is an IP address. Addresses go into <ip_addresses>.");
    }
    let name = ascii(&host, notes).or_else(|e| fail(&e))?;
    if name.starts_with("_dmarc.") || name.contains("._domainkey.") {
        return fail("is the name of a DMARC or DKIM record. The SPF record belongs to the domain itself.");
    }
    if let Some(parent) = name.strip_prefix("www.").filter(|p| p.contains('.')) {
        notes.push(format!("{name} is usually the name of a website. This record counts only for addresses that end in @{name}. If yours end in @{parent}, enter {parent}."));
    }
    if name.starts_with('_') {
        notes.push(format!("{name} is no name for email addresses. A record there is only useful if other records include it."));
    }
    Ok(name)
}

/// The entry after an optional `include:` or `a:`. Another mechanism is an error.
fn value<'a>(entry: &'a str, own: &str) -> Result<&'a str, String> {
    let bare = entry.strip_prefix('+').unwrap_or(entry);
    if bare.starts_with(['-', '~', '?']) {
        return Err("has a sign in front. This list is only for senders that are allowed. Use <ending> for all others, or <existing_record> for a record with such terms.".into());
    }
    if bare.get(..own.len()).is_some_and(|p| p.eq_ignore_ascii_case(own)) {
        return Ok(bare.get(own.len()..).unwrap_or(""));
    }
    let lower = bare.to_ascii_lowercase();
    let hint = if lower.starts_with("v=spf") {
        "is the start of a whole record. Put the record into <existing_record>."
    } else if lower.starts_with("include:") {
        "is an include. Write it into <includes>."
    } else if lower.starts_with("redirect=") {
        "is a redirect. Write its domain into <redirect>."
    } else if lower.starts_with("ip4:") || lower.starts_with("ip6:") || lower.split('/').next().is_some_and(|a| a.parse::<std::net::IpAddr>().is_ok()) {
        "is an IP address. Write it into <ip_addresses>."
    } else if lower.starts_with("a:") || lower == "a" || lower == "mx" {
        "is a server, not an include. Use <use_a>, <use_mx> or <hosts>."
    } else if ["mx:", "ptr", "exists:", "exp="].iter().any(|m| lower.starts_with(m)) {
        "is a term that this tool only takes over from a record. Put a whole record with it into <existing_record>."
    } else {
        return Ok(bare);
    };
    Err(hint.into())
}

fn add(items: &mut Vec<Item>, item: Item, notes: &mut Vec<String>) -> Result<(), String> {
    match items.iter().find(|i| i.key == item.key) {
        Some(old) if old.qualifier != '+' => Err(format!("<existing_record>: it has {}, which decides about these senders before {} could allow them. Remove it from the existing record, or do not add {1}.", show(&old.text()), show(&item.bare))),
        Some(old) => {
            let place = if old.new { "was given more than once" } else { "is already in the existing record" };
            note(notes, format!("{} {place}. It is written once.", show(&item.bare)));
            Ok(())
        }
        None => {
            items.push(item);
            Ok(())
        }
    }
}

/// The new senders. Addresses come first, because they need no lookup.
fn senders(input: &Input, domain: &str, items: &mut Vec<Item>, notes: &mut Vec<String>) -> Result<(), String> {
    for e in split("ip_addresses", input.ip_addresses)? {
        let net = net::entry(e, notes).map_err(|why| format!("<ip_addresses>: {} {why}", show(e)))?;
        add(items, Item::net(net, '+', true), notes)?;
    }
    for (param, on, term) in [("use_a", input.use_a, "a"), ("use_mx", input.use_mx, "mx")] {
        if switch(param, on)? {
            add(items, Item::new(term.into(), '+', domain, true), notes)?;
        }
    }
    for e in split("hosts", input.hosts)? {
        let fail = |why: String| format!("<hosts>: {} {why}", show(e));
        let v = value(e, "a:").map_err(fail)?;
        if v.contains('%') {
            return Err(fail("has a macro. This tool only takes macros in <includes>, <redirect> and <existing_record>.".into()));
        }
        let host = ascii(&without_url(v, notes), notes).map_err(fail)?;
        if host.split('.').any(|l| l.starts_with('_')) {
            return Err(fail("is not the name of a server: names with an underscore are normally SPF records. Write it into <includes>.".into()));
        }
        add(items, Item::new(format!("a:{host}"), '+', domain, true), notes)?;
    }
    for (param, on, include, who) in [("google_workspace", input.google_workspace, GOOGLE, "Google Workspace"), ("microsoft_365", input.microsoft_365, MICROSOFT, "Microsoft 365")] {
        if switch(param, on)? {
            notes.push(format!("{include} is the include for {who} as of January 2027{}. Check the provider's current documentation.", if include == MICROSOFT { "; the clouds for US government and China have other names" } else { "" }));
            add(items, Item::new(format!("include:{include}"), '+', domain, true), notes)?;
        }
    }
    for e in split("includes", input.includes)? {
        let fail = |why: String| format!("<includes>: {} {why}", show(e));
        let v = value(e, "include:").map_err(fail)?;
        let name = target(v, "include:", notes).map_err(|why| {
            let hint = match e.to_ascii_lowercase().as_str() {
                "google" | "gmail" => " For Google Workspace turn on <google_workspace>.",
                "microsoft" | "outlook" | "office365" | "microsoft365" => " For Microsoft 365 turn on <microsoft_365>.",
                _ => "",
            };
            fail(format!("{why}{hint} Look up the include in the documentation of the provider, such as _spf.example.com."))
        })?;
        if name == domain {
            return Err(fail("is the domain of this record. A record that includes itself is a loop, and receivers return permerror. Enter the domain that your provider names.".into()));
        }
        if is_below(&name, domain) && !name.contains('_') && !name.contains("spf") {
            notes.push(format!("include:{name} only works if {name} has an SPF record of its own; otherwise receivers return permerror. If it is the name of one of your servers, write it into <hosts> instead."));
        }
        add(items, Item::new(format!("include:{name}"), '+', domain, true), notes)?;
    }
    Ok(())
}

/// Addresses that an earlier or a wider term has already decided about.
fn overlaps(items: &[Item], warnings: &mut Vec<String>, notes: &mut Vec<String>) {
    let mut inside = Vec::new();
    // -mx/24 in the existing record also decides about a new mx, and about part of a new network.
    for (i, item) in items.iter().enumerate().filter(|(_, item)| item.new && item.qualifier == '+') {
        let other = |o: &&Item| o.qualifier != '+';
        if item.net.is_none() {
            if let Some(block) = items[..i].iter().filter(other).find(|o| o.key.split_once('/').is_some_and(|(k, _)| k == item.key)) {
                warnings.push(format!("{} has no effect: {} comes first and decides about the same servers. Remove it from the existing record to allow them.", show(&item.text()), show(&block.text())));
            }
        } else if let Some(block) = items[..i].iter().filter(other).find(|o| item.net.zip(o.net).is_some_and(|(new, old)| new != old && new.covers(&old))) {
            warnings.push(format!("{} only counts in part: {} comes first and decides about its addresses. Remove that term from the existing record to allow them too.", show(&item.text()), show(&block.text())));
        }
    }
    for (i, item) in items.iter().enumerate() {
        let Some(net) = item.net else { continue };
        let covering = |o: &&Item| o.net.is_some_and(|n| n.covers(&net));
        if let Some(block) = items[..i].iter().filter(covering).find(|o| o.qualifier != item.qualifier) {
            warnings.push(format!("{} has no effect: {} comes first and already decides about it.", show(&item.text()), show(&block.text())));
        } else if items.iter().all(|o| o.qualifier == '+') {
            if let Some(wide) = items.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, o)| o).find(covering) {
                inside.push(format!("{} (in {})", item.bare, wide.bare));
            }
        }
    }
    if !inside.is_empty() {
        let more = if inside.len() > 5 { format!(" and {} more", inside.len() - 5) } else { String::new() };
        inside.truncate(5);
        notes.push(format!("Inside a range that is listed too, so they could be left out: {}{more}.", inside.join(", ")));
    }
}

/// Quoted strings of at most 255 characters, split after a space where possible.
fn zone_line(name: &str, value: &str) -> String {
    let (mut parts, mut rest) = (Vec::new(), value);
    while rest.len() > MAX_STRING {
        // The value is ASCII: names were converted, and the validator accepts nothing else.
        let at = rest.get(..MAX_STRING).and_then(|head| head.rfind(' ')).map_or(MAX_STRING, |i| i + 1);
        let (head, tail) = rest.split_at(at);
        parts.push(format!("\"{head}\""));
        rest = tail;
    }
    parts.push(format!("\"{rest}\""));
    let strings = if parts.len() == 1 { parts.remove(0) } else { format!("( {} )", parts.join(" ")) };
    format!("{name}{} {TTL} IN TXT {strings}", if name == ZONE { "" } else { "." })
}

enum End {
    All(char),
    Redirect(String),
}

fn sign(q: char) -> String {
    format!("{q}all")
}

/// Decides between all and redirect, which exclude each other.
fn end(input: &Input, domain: &str, old: &existing::Existing, notes: &mut Vec<String>) -> Result<End, String> {
    let chosen = ending(input.ending)?;
    let wanted = input.redirect.trim();
    let mut redirect = None;
    if !wanted.is_empty() {
        let fail = |why: String| format!("<redirect>: {} {why}", show(wanted));
        if wanted.contains(char::is_whitespace) || wanted.contains([',', ';']) && !wanted.contains('%') {
            return Err(fail("has more than one name in it. A record can have only one redirect.".into()));
        }
        let bare = if wanted.get(..9).is_some_and(|p| p.eq_ignore_ascii_case("redirect=")) { wanted.get(9..).unwrap_or("") } else { wanted };
        let name = target(bare, "redirect=", notes).map_err(fail)?;
        if name == domain {
            return Err(fail("is the domain of this record. A redirect to itself is a loop, and receivers return permerror.".into()));
        }
        redirect = Some(name);
    }
    if let Some(r) = &redirect {
        if let Some(q) = chosen {
            return Err(format!("<redirect>: a record has either a redirect or an ending. Receivers ignore redirect={r} next to {}. Set <ending> to auto to use the redirect, or empty <redirect>.", sign(q)));
        }
        if let Some(q) = old.ends.first() {
            return Err(format!("<redirect>: the existing record ends in {}, and receivers ignore a redirect next to it. Remove {0} from the existing record to use the redirect, or empty <redirect>.", sign(*q)));
        }
    }
    let mut redirects = old.redirects.clone();
    if let Some(r) = redirect.filter(|r| !redirects.iter().any(|o| o.eq_ignore_ascii_case(r))) {
        redirects.push(r);
    }
    if let [a, b, ..] = &redirects[..] {
        return Err(format!("<redirect>: there are two different ones, {} and {}. A record can have only one.", show(a), show(b)));
    }
    if let Some(r) = redirects.pop() {
        if let Some(q) = chosen.or(old.ends.first().copied()) {
            return Err(format!("<existing_record>: it has redirect={r}, which receivers ignore as soon as the record has {}. Remove the redirect from the existing record, or keep it and leave {0} out (<ending> auto).", sign(q)));
        }
        return Ok(End::Redirect(r));
    }
    match (chosen, &old.ends[..]) {
        (None, []) => {
            if old.records > 0 {
                notes.push("The existing record has neither all nor a redirect, so other senders get no verdict today. ~all was added.".into());
            }
            Ok(End::All('~'))
        }
        (None, ['+']) => Err("<existing_record>: it ends in +all, which lets every server in the world send as your domain. Choose another <ending>: softfail (~all) or fail (-all).".into()),
        (None, [q]) => {
            notes.push(format!("The ending {} was kept from the existing record.", sign(*q)));
            Ok(End::All(*q))
        }
        (None, many) => Err(format!("<ending>: the existing records end differently ({}). Choose one ending.", many.iter().map(|q| sign(*q)).collect::<Vec<_>>().join(" and "))),
        (Some(q), old) => {
            if !old.is_empty() && old != [q] {
                notes.push(format!("The ending was changed from {} to {}.", old.iter().map(|o| sign(*o)).collect::<Vec<_>>().join(" and "), sign(q)));
            }
            Ok(End::All(q))
        }
    }
}

fn ending_advice(end: &End, no_mail: bool, domain: Option<&str>, warnings: &mut Vec<String>, notes: &mut Vec<String>) {
    if no_mail {
        notes.push("-all without any sender says that no server may send mail as this domain. If mail does leave from it, all of it fails.".into());
        notes.push(format!("Subdomains are not covered. Publish v=spf1 -all for them too; a wildcard record at *{} covers names that have no DNS records. A DMARC record with p=reject protects the domain and its subdomains.", domain.map(|d| format!(".{d}")).unwrap_or_default()));
        return;
    }
    match end {
        End::All('~') => notes.push("~all (softfail) asks receivers to take mail from other servers but to treat it with suspicion. That is the safe start, because a forgotten sender does not lose its mail. Move to -all when DMARC reports have shown for some weeks that all your own mail passes.".into()),
        End::All('-') => notes.push("-all (fail) lets receivers refuse mail from every other server, some even before they look at DKIM and DMARC. Mail of a forgotten sender can be lost, and so can forwarded mail. If you are not sure that the list is complete, use ~all first.".into()),
        End::All('?') => warnings.push("?all (neutral) makes no statement about other servers, so the record does not protect against forged mail. Use ~all or -all.".into()),
        End::All(_) => warnings.push("+all lets every server in the world send as your domain. All other terms are then useless, and forged mail passes SPF. Use ~all or -all.".into()),
        End::Redirect(r) => notes.push(format!("The record has no all. If no term matches, the record of {r} decides, with its ending. {r} must have an SPF record; otherwise receivers return permerror.")),
    }
}

fn lookup_advice(count: u32, includes: bool, redirect: bool, warnings: &mut Vec<String>) -> Lookups {
    let complete = !includes && !redirect;
    let left = MAX_LOOKUPS - count;
    let inside = match (includes, redirect) {
        (true, true) => "the records behind include and redirect",
        (false, true) => "the record behind redirect",
        _ => "the records behind include",
    };
    let text = if complete {
        format!("{count} of {MAX_LOOKUPS}")
    } else {
        format!("at least {count} of {MAX_LOOKUPS}. Lookups in {inside} count too, and this tool cannot see them. The tool spf-record-validator counts them if you give it those records")
    };
    if count >= CLOSE_LOOKUPS {
        warnings.push(if complete {
            format!("The record uses {count} of {MAX_LOOKUPS} DNS lookups. With more, receivers return permerror. To keep some free, replace a and mx with IP addresses.")
        } else if left == 0 {
            format!("The record itself uses all {MAX_LOOKUPS} DNS lookups. Any lookup in {inside} breaks the limit, and receivers return permerror. Most providers need some. Remove senders, or replace a and mx with IP addresses.")
        } else {
            format!("The record itself uses {count} of {MAX_LOOKUPS} DNS lookups, so only {left} {} left for {inside}. Most providers need some. With more than {MAX_LOOKUPS}, receivers return permerror.", if left == 1 { "is" } else { "are" })
        });
    }
    Lookups { count, limit: MAX_LOOKUPS, complete, text }
}

fn build(input: &Input) -> Result<Output, String> {
    let (mut notes, mut warnings) = (Vec::new(), Vec::new());
    let domain = the_domain(input, &mut notes)?;
    let known = domain != ZONE;
    let who = if known { domain.as_str() } else { "this domain" };
    let no_mail = match input.mode.trim().to_ascii_lowercase().as_str() {
        "" | "sends_mail" => false,
        "no_mail" => true,
        _ => return Err(format!("mode: {} is not a choice. Use sends_mail or no_mail.", show(input.mode.trim()))),
    };
    let (old, items, end) = if no_mail {
        let texts = [("ip_addresses", input.ip_addresses), ("hosts", input.hosts), ("includes", input.includes), ("redirect", input.redirect), ("existing_record", input.existing_record)];
        let switches = [("use_a", input.use_a), ("use_mx", input.use_mx), ("google_workspace", input.google_workspace), ("microsoft_365", input.microsoft_365)];
        let mut given: Vec<&str> = texts.iter().filter(|(_, t)| !t.trim().is_empty()).map(|(p, _)| *p).collect();
        for (p, t) in switches {
            if switch(p, t)? {
                given.push(p);
            }
        }
        if let Some(p) = given.first() {
            return Err(format!("The domain is set to send no mail, but <{p}> is filled in too. Change one of them. For a domain without mail, v=spf1 -all replaces the whole existing record."));
        }
        if ending(input.ending)?.is_some_and(|q| q != '-') {
            return Err("<ending>: the record of a domain without mail always ends in -all. Use auto or fail.".into());
        }
        (existing::Existing::default(), vec![], End::All('-'))
    } else {
        let old = existing::read(input.existing_record, &domain, &mut notes, &mut warnings)?;
        let mut items = old.items.clone();
        senders(input, &domain, &mut items, &mut notes)?;
        let end = end(input, &domain, &old, &mut notes)?;
        if items.is_empty() && old.records == 0 && matches!(end, End::All(q) if q != '+') {
            return Err("No sender was given. Choose at least one: <use_mx>, <use_a>, <ip_addresses>, <hosts>, <google_workspace>, <microsoft_365> or <includes>. If no server sends mail for this domain, <no_mail>.".into());
        }
        (old, items, end)
    };
    // The modifiers of an existing record count as terms too.
    let count = items.len() + old.modifiers.len();
    if count > MAX_TERMS {
        return Err(format!("The record would have {count} terms, but this tool allows at most {MAX_TERMS}, not counting v=spf1 and the ending. Combine single addresses into networks such as 192.0.2.0/24, or remove senders."));
    }
    overlaps(&items, &mut warnings, &mut notes);

    let mut words = vec!["v=spf1".to_string()];
    words.extend(items.iter().map(Item::text));
    // RFC 7208, section 6: modifiers come after all mechanisms, and all is one of those.
    match &end {
        End::All(q) => words.push(sign(*q)),
        End::Redirect(r) => words.push(format!("redirect={r}")),
    }
    words.extend(old.modifiers.iter().cloned());
    let value = words.join(" ");
    let zone_line = zone_line(&domain, &value);

    let report = check(&zone_line, "").map_err(|e| format!("The record cannot be written: {e}"))?;
    let needing: Vec<String> = report.terms.iter().filter(|t| t.lookups > 0).map(|t| t.term.clone()).collect();
    if needing.len() > MAX_LOOKUPS as usize {
        return Err(format!("The record would need at least {} DNS lookups, but only {MAX_LOOKUPS} are allowed, and receivers would return permerror. Each of these needs one: {}. Remove senders you no longer use, or replace a and mx with IP addresses, which need none. Mail of a service can also be sent from a subdomain, which has its own record and its own limit.", needing.len(), needing.join(", ")));
    }
    let errors: Vec<&str> = report.findings.iter().filter(|f| f.severity == Severity::Error).map(|f| f.message.as_str()).collect();
    if !errors.is_empty() || report.record != value {
        return Err(format!("The record would not be valid: {}", errors.join(" ")));
    }
    // Findings about one term start with that term; all others are covered here.
    for f in report.findings.iter().filter(|f| f.message.starts_with('`')) {
        if f.severity == Severity::Warning { &mut warnings } else { &mut notes }.push(f.message.clone());
    }

    let includes = items.iter().any(|i| i.bare.starts_with("include:"));
    let lookups = lookup_advice(needing.len() as u32, includes, matches!(end, End::Redirect(_)), &mut warnings);
    let by_name = items.iter().filter(|i| ["a", "mx"].contains(&i.bare.split([':', '/']).next().unwrap_or(""))).count();
    if by_name > MAX_EMPTY {
        warnings.push(format!("{by_name} terms look up servers by name (a and mx). For a sender with IPv6, each server without an IPv6 address gives an empty answer, and after more than {MAX_EMPTY} of them receivers return permerror, even if a later include would match. Replace some of them with IP addresses, or make sure that the servers have IPv6 addresses."));
    }
    let together = value.len() + if known { domain.len() } else { 0 };
    if together > MAX_COMFORTABLE {
        warnings.push(format!("The record has {} characters{}. RFC 7208 advises staying under {MAX_COMFORTABLE} for the name and all TXT records of the domain together, because larger DNS answers can get lost. Combine addresses into networks, or send some mail from a subdomain.", value.len(), if known { format!(", {together} together with the name") } else { String::new() }));
    }
    if value.len() > MAX_STRING {
        notes.push(format!("One string of a TXT record holds at most {MAX_STRING} characters, so the zone file line has several quoted strings. Receivers join them without a space. Most web forms of DNS providers take the whole value and split it themselves."));
    }
    if old.records > 0 {
        let fresh: Vec<String> = items.iter().filter(|i| i.new).map(|i| show(&i.bare)).collect();
        let source = if old.records == 1 { "The existing record was".to_string() } else { format!("{} existing records were", old.records) };
        notes.insert(0, format!("{source} taken over. {}", if fresh.is_empty() { "No sender was added.".into() } else { format!("Added: {}.", fresh.join(", ")) }));
    }
    ending_advice(&end, no_mail, known.then_some(domain.as_str()), &mut warnings, &mut notes);
    if items.iter().any(|i| i.new && i.bare.starts_with("include:")) {
        notes.push("Each include must be a domain that has an SPF record. If one has none, receivers return permerror for senders that no earlier term matches.".into());
    }
    if value.contains('%') {
        notes.push("Macros such as %{i} are passed on as they are. Each receiver fills them in for every message, and this tool does not test the result.".into());
    }
    if !no_mail {
        notes.push(format!("The record counts for mail whose return path (the envelope sender, not the From line) {}. Subdomains need their own record.", if known { format!("ends in @{domain}") } else { "is at exactly this domain".into() }));
    }
    notes.push("DNS was not queried: whether the names exist, and which records the domain has now, was not checked.".into());

    let others = match &end {
        End::All(q) => format!("all others get {} ({})", match q { '-' => "fail", '~' => "softfail", '?' => "neutral", _ => "pass" }, sign(*q)),
        End::Redirect(r) => format!("the record of {r} decides about all others"),
    };
    let allowed = match items.len() {
        0 => "no sender is listed".to_string(),
        1 => "1 sender term".into(),
        n => format!("{n} sender terms"),
    };
    let about = if lookups.complete { "" } else { "at least " };
    let summary = format!("SPF record for {who}: {allowed}, {others}. DNS lookups: {about}{} of {MAX_LOOKUPS}. Length: {} characters.", lookups.count, value.len());
    let once = match old.records {
        0 if no_mail => "If there is a TXT record that starts with v=spf1 already, replace it with this one. With two, every check fails.",
        0 => "If there is a TXT record that starts with v=spf1 already, do not add a second one, or every check fails: enter it in <existing_record> and replace it with the merged one.",
        1 => "Replace the existing record with this one. Do not add it as a second one, or every check fails.",
        _ => "Delete all the existing SPF records and publish only this one. With two, every check fails.",
    };
    let where_to_publish = format!("Publish it as a TXT record at {who}. In the web form of a DNS provider, the name is @ or empty for the main domain, or the part in front of it for a subdomain, and the value goes in without quotation marks. {once}");
    let mut terms = vec![TermRow { term: "v=spf1".into(), meaning: "version of SPF; must come first".into(), lookups: 0 }];
    terms.extend(report.terms.into_iter().map(|t| TermRow { term: t.term, meaning: t.meaning, lookups: t.lookups }));
    Ok(Output { summary, name: domain, kind: "TXT", length: value.len(), value, zone_line, where_to_publish, lookups, warnings, notes, terms })
}

fn named(text: &str, labels: bool) -> String {
    FIELDS.iter().fold(text.replace("<no_mail>", NO_MAIL[usize::from(labels)]), |t, (name, label)| {
        let token = format!("<{name}>");
        if t.contains(&token) { t.replace(&token, if labels { label } else { name }) } else { t }
    })
}

/// With `labels`, messages name the fields of the page instead of the parameters.
pub fn generate(input: &Input, labels: bool) -> Result<Output, String> {
    let mut out = build(input).map_err(|e| named(&e, labels))?;
    out.where_to_publish = named(&out.where_to_publish, labels);
    for list in [&mut out.warnings, &mut out.notes] {
        list.iter_mut().for_each(|t| *t = named(t, labels));
    }
    Ok(out)
}
