//! punycode-codec core: domain names between Unicode and ASCII (xn--), by UTS 46, and raw
//! Punycode by RFC 3492. Pure compute, shared by the chat skill block and the web page.
mod input;
mod label;
mod name;
mod raw;
mod report;
mod uni;

pub use label::{Problem, MAX_LABEL};
pub use name::{Label, Name, MAX_HOST_CHARS, MAX_NAME};
pub use raw::{Raw, MAX_PUNYCODE, MAX_TEXT};
use serde::Serialize;

pub const MAX_NAMES: usize = 1_000;
pub const MAX_CHARS: usize = 200_000;
/// Names of many one-letter labels would give a result far larger than the input.
pub const MAX_LABELS: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Auto,
    ToAscii,
    ToUnicode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Outcome {
    pub text: String,
    pub mode: &'static str,
    /// Mode idna: one entry per name, in the order given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub names: Option<Vec<Name>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_count: Option<usize>,
    /// Mode raw.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<Raw>,
    pub notes: Vec<String>,
}

pub fn calculate(input: &str, mode: &str, direction: &str) -> Result<Outcome, String> {
    let direction = match direction.trim() {
        "" | "auto" => Direction::Auto,
        "to_ascii" => Direction::ToAscii,
        "to_unicode" => Direction::ToUnicode,
        other => return Err(format!("direction must be auto, to_ascii or to_unicode, not {}.", uni::quote(other))),
    };
    let is_raw = match mode.trim() {
        "" | "idna" => false,
        "raw" => true,
        other => return Err(format!("mode must be idna or raw, not {}.", uni::quote(other))),
    };
    let count = input.chars().count();
    if count > MAX_CHARS {
        return Err(format!("The input has {count} characters; the limit is {MAX_CHARS}. Split the list."));
    }
    if is_raw {
        if input.trim_matches(['\n', '\r']).is_empty() {
            return Err("Enter a string to convert, such as bücher or bcher-kva.".into());
        }
        let mut notes = Vec::new();
        let raw = raw::run(input, direction, &mut notes)?;
        let text = report::raw_summary(&raw);
        return Ok(Outcome { text, mode: "raw", names: None, valid_count: None, invalid_count: None, raw: Some(raw), notes });
    }
    let items = input::items(input);
    if items.is_empty() {
        return Err("Enter a domain name, such as bücher.de or xn--bcher-kva.de.".into());
    }
    if items.len() > MAX_NAMES {
        return Err(format!("The input has {} names; the limit is {MAX_NAMES}. Split the list.", items.len()));
    }
    let (mut names, mut labels) = (Vec::with_capacity(items.len()), 0);
    for item in &items {
        let name = name::convert(item, direction);
        labels += name.labels.len();
        if labels > MAX_LABELS {
            return Err(format!("The names have more than {MAX_LABELS} labels (parts between dots) together. Split the list."));
        }
        names.push(name);
    }
    let valid = names.iter().filter(|n| n.valid).count();
    let text = report::names_summary(&names, valid);
    Ok(Outcome { text, mode: "idna", valid_count: Some(valid), invalid_count: Some(names.len() - valid), names: Some(names), raw: None, notes: Vec::new() })
}

#[cfg(test)]
mod tests;
