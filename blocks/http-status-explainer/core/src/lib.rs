//! http-status-explainer core: what an HTTP status code means and what to do about it.
mod codes;
mod parse;
mod report;
#[cfg(test)]
mod tests;

pub use codes::REGISTRY_UPDATED;
pub use report::report;

use codes::{Cache, Code, Registration, Side, Source, CODES};
use parse::Ask;
use serde::Serialize;

pub const MAX_CHARS: usize = 5_000;
pub const MAX_ENTRIES: usize = 50;

#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Retry {
    Yes,
    IfIdempotent,
    AfterChange,
    No,
    NotNeeded,
    Redirect,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct TreatedAs {
    pub code: u16,
    pub name: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Header {
    pub name: &'static str,
    /// "response" or "request".
    pub sent_in: &'static str,
    #[serde(rename = "use")]
    pub purpose: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct OtherUse {
    pub used_by: &'static str,
    pub name: &'static str,
    pub meaning: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Reference {
    pub title: String,
    pub url: String,
}

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Answer {
    pub input: String,
    /// How unclear input was read.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub input_notes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub other_names: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_by: Option<&'static str>,
    /// What a client that does not know the code has to take it for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub treated_as: Option<TreatedAs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meaning: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub causes: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry: Option<Retry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_advice: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<Header>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cacheable: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also_used_for: Vec<OtherUse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<Reference>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct ListItem {
    pub code: u16,
    pub name: &'static str,
    pub registration: &'static str,
    pub retry: Retry,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_by: Option<&'static str>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Reply {
    pub registry_updated: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<Answer>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub list: Vec<ListItem>,
    /// About the list.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// For messages: short, and without control or text-direction characters.
fn shown(s: &str) -> String {
    let clean = |c: char| !c.is_control() && !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
    let mut out: String = s.chars().map(|c| if c == '\t' { ' ' } else { c }).filter(|&c| clean(c)).take(61).collect();
    if out.chars().count() > 60 {
        out.pop();
        out.push('…');
    }
    out
}

/// The class names of RFC 9110 section 15.
fn class(code: u16) -> Option<&'static str> {
    Some(match code / 100 {
        1 => "1xx Informational",
        2 => "2xx Successful",
        3 => "3xx Redirection",
        4 => "4xx Client Error",
        5 => "5xx Server Error",
        _ => return None,
    })
}

fn registration(r: Registration) -> &'static str {
    match r {
        Registration::Registered => "registered",
        Registration::Temporary => "temporary",
        Registration::Reserved => "reserved",
        Registration::Obsolete => "obsolete",
        Registration::Unofficial => "unofficial",
    }
}

fn reference(source: Source) -> Reference {
    match source {
        Source::Rfc(number, section) => Reference { title: format!("RFC {number}, section {section}"), url: format!("https://www.rfc-editor.org/rfc/rfc{number}#section-{section}") },
        Source::Page(title, url) => Reference { title: title.into(), url: url.into() },
    }
}

/// What it takes that sending a request twice does no harm: RFC 9110 section 9.2.2.
const IDEMPOTENT: &str = "This is so for GET, HEAD, OPTIONS, TRACE, PUT and DELETE. A POST or PATCH may already have been carried out: repeat it only if the server recognizes repeats, for example by an idempotency key.";

fn advice(retry: Retry, text: &str) -> String {
    match retry {
        Retry::IfIdempotent => format!("Yes, if sending it twice does no harm. {IDEMPOTENT} How: {text}"),
        _ => text.into(),
    }
}

/// RFC 9110 section 15: an unknown code counts as x00 of its class, one above 599 as a 5xx.
fn treated_as(code: u16) -> Option<TreatedAs> {
    let base = if code > 599 { 500 } else { code / 100 * 100 };
    codes::find(base).map(|c| TreatedAs { code: c.code, name: c.name })
}

fn explain(c: &'static Code) -> Answer {
    let unofficial = c.registration == Registration::Unofficial;
    Answer {
        code: Some(c.code),
        name: Some(c.name),
        other_names: c.other_names.to_vec(),
        class: class(c.code),
        registration: Some(registration(c.registration)),
        used_by: unofficial.then_some(c.used_by),
        treated_as: treated_as(c.code).filter(|_| unofficial),
        meaning: Some(c.meaning.into()),
        causes: c.causes.to_vec(),
        retry: Some(c.retry),
        retry_advice: Some(advice(c.retry, c.advice)),
        headers: c.headers.iter().map(|&(name, side, purpose)| Header { name, sent_in: if side == Side::Response { "response" } else { "request" }, purpose }).collect(),
        cacheable: c.cache.map(|cache| match cache {
            Cache::ByDefault => "by_default",
            Cache::OnlyIfAllowed => "only_if_allowed",
            Cache::Never => "never",
        }),
        also_used_for: c.also.iter().map(|&(used_by, name, meaning)| OtherUse { used_by, name, meaning }).collect(),
        reference: Some(reference(c.source)),
        notes: c.notes.iter().map(|n| n.to_string()).collect(),
        ..Default::default()
    }
}

/// Replies of mail servers (RFC 5321 section 4.2.3) that are not HTTP codes.
const SMTP: [u16; 17] = [211, 214, 220, 221, 250, 251, 252, 354, 450, 452, 455, 550, 551, 552, 553, 554, 555];

fn explain_unknown(code: u16) -> Answer {
    let base = treated_as(code);
    let name = base.as_ref().map_or(String::new(), |t| format!("{} {}", t.code, t.name));
    let (retry, text, what) = match code / 100 {
        1 => (Retry::NotNeeded, "Wait for the final response, which follows on the same connection.", "The request is still being processed."),
        2 => (Retry::NotNeeded, "Not needed: the request succeeded.", "The request succeeded."),
        3 => (Retry::Redirect, "Do not repeat the same request. If there is a Location header, go to that address.", "Something more has to be done, usually going to another address."),
        4 => (Retry::AfterChange, "Look in the body and in the documentation of the service for what is wrong.", "Something in the request is wrong."),
        _ => (Retry::IfIdempotent, "a few times, waiting longer before each try.", "The server failed."),
    };
    let mut notes = Vec::new();
    if SMTP.contains(&code) {
        notes.push(format!("{code} is a reply code of mail servers (SMTP). In an error from an email program it does not come from HTTP."));
    }
    if code == 999 {
        notes.push("LinkedIn is known for answering programs and bots with 999.".into());
    }
    let valid = code <= 599;
    Answer {
        code: Some(code),
        class: class(code),
        registration: Some(if valid { "unassigned" } else { "invalid" }),
        meaning: Some(if valid {
            format!("{code} has no standard meaning, and it is not one of the unofficial codes in this tool. A client must treat it as {name}. {what}")
        } else {
            format!("{code} is not a valid HTTP status code: they go from 100 to 599. A client should treat it as a server error, like {name}.")
        }),
        treated_as: base,
        causes: vec!["A program, proxy or service uses a number of its own. Its documentation has to say what it means."],
        retry: Some(retry),
        retry_advice: Some(advice(retry, text)),
        reference: Some(reference(Source::Rfc(9110, "15"))),
        notes,
        ..Default::default()
    }
}

fn item(c: &Code) -> ListItem {
    ListItem { code: c.code, name: c.name, registration: registration(c.registration), retry: c.retry, used_by: (c.registration == Registration::Unofficial).then_some(c.used_by) }
}

fn sorted() -> Vec<&'static Code> {
    let mut all: Vec<&Code> = CODES.iter().collect();
    all.sort_by_key(|c| c.code);
    all
}

/// Explains every code in the input; codes, names, status lines, classes and ranges. Without
/// input, lists all codes. An error if nothing in the input can be answered; otherwise the
/// entries that cannot carry their own error.
pub fn lookup(input: &str) -> Result<Reply, String> {
    let count = input.chars().count();
    if count > MAX_CHARS {
        return Err(format!("The input has {count} characters. The limit is {MAX_CHARS}. Enter only status codes, names or status lines."));
    }
    let mut reply = Reply { registry_updated: REGISTRY_UPDATED, answers: Vec::new(), list: Vec::new(), notes: Vec::new() };
    let (entries, general) = parse::split(input);
    if entries.is_empty() {
        if !input.trim().is_empty() {
            return Err(format!("There is no status code in \"{}\". {}", shown(input.trim()), parse::HELP));
        }
        reply.list = sorted().into_iter().map(item).collect();
        return Ok(reply);
    }
    if entries.len() > MAX_ENTRIES {
        return Err(format!("The input has {} entries. The limit is {MAX_ENTRIES}. Look them up in parts, or enter a class such as 4xx.", entries.len()));
    }
    let mut errors = 0;
    for entry in &entries {
        let asks = match parse::read(entry) {
            Ok(asks) => asks,
            Err(error) => {
                errors += 1;
                reply.answers.push(Answer { input: shown(entry), error: Some(error), ..Default::default() });
                continue;
            }
        };
        for ask in asks {
            match ask {
                Ask::Code { code, notes } => {
                    // The same code twice: explained once, but no remark is lost.
                    if let Some(earlier) = reply.answers.iter_mut().find(|a| a.code == Some(code)) {
                        let new: Vec<String> = notes.into_iter().filter(|n| !earlier.input_notes.contains(n)).collect();
                        earlier.input_notes.extend(new);
                        continue;
                    }
                    let mut answer = codes::find(code).map_or_else(|| explain_unknown(code), explain);
                    answer.input = shown(entry);
                    answer.input_notes = notes;
                    reply.answers.push(answer);
                }
                Ask::List { from, to, vendor, note } => {
                    let wanted = |c: &&Code| (from..=to).contains(&c.code) && vendor.is_none_or(|v| parse::used_by(c, v));
                    let found: Vec<ListItem> = sorted().into_iter().filter(wanted).map(item).collect();
                    if found.is_empty() {
                        reply.notes.push(format!("No code from {from} to {to} has a known meaning."));
                    }
                    reply.notes.extend(note);
                    reply.list.extend(found);
                }
            }
        }
    }
    reply.list.sort_by_key(|i| i.code);
    reply.list.dedup();
    if errors > 0 && errors == reply.answers.len() && reply.list.is_empty() && reply.notes.is_empty() {
        let mut messages: Vec<&str> = Vec::new();
        for error in reply.answers.iter().filter_map(|a| a.error.as_deref()) {
            if !messages.contains(&error) {
                messages.push(error);
            }
        }
        let more = messages.len().saturating_sub(5);
        messages.truncate(5);
        let tail = if more > 0 { format!("\nEntries not understood besides these: {more}.") } else { String::new() };
        return Err(messages.join("\n") + &tail);
    }
    if let (Some(general), Some(first)) = (general, reply.answers.first_mut()) {
        first.input_notes.insert(0, general);
    }
    Ok(reply)
}
