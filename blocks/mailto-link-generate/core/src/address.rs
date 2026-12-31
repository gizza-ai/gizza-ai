//! A list of addresses as people type them: "Doe, Jane" <jane@example.com>, bob@example.com
//! RFC 6068 has room for the bare address (addr-spec) only, so names are dropped with a note.
use crate::{clip, control, encode, escaped_byte, is_line_break, some};
use std::net::{Ipv4Addr, Ipv6Addr};

/// Characters that stay as they are before the @, besides the unreserved ones. RFC 6068 allows
/// them, and leaves `'` alone in its own example.
const KEEP: &str = "!$'*+";

const EXAMPLE: &str = "\"Doe, Jane\" <jane@example.com>";

pub struct Address {
    /// As typed, without the name.
    pub shown: String,
    /// Percent-encoded, with the domain in ASCII. A plus sign is still a plus sign.
    pub uri: String,
    /// Equal for the same mailbox.
    pub key: String,
}

/// What the notes about one field are made of.
#[derive(Default)]
struct Found {
    names: Vec<String>,
    domains: Vec<String>,
    local: Vec<String>,
    dotless: Vec<String>,
    escaped: Vec<String>,
}

pub fn parse(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Vec<Address>, String> {
    if text.trim_matches(' ').is_empty() {
        return Ok(Vec::new());
    }
    match text.chars().find(|c| (c.is_control() && *c != '\t') || is_line_break(*c)) {
        Some(c) if is_line_break(c) => return Err(format!("{field} contains a line break. Write all addresses on one line, with commas between them: a@example.com, b@example.com.")),
        Some(c) => return Err(control(field, c)),
        None => {}
    }
    let mut found = Found::default();
    let mut list = Vec::new();
    let (entries, semicolon) = split(field, text)?;
    let last = entries.len() - 1;
    let mut skipped = false;
    for (i, entry) in entries.into_iter().enumerate() {
        if entry.is_empty() {
            skipped |= i != last;
            continue;
        }
        list.push(read(entry, &mut found).map_err(|e| format!("{field}: {e}"))?);
    }
    if list.is_empty() {
        return Err(format!("{field} has separators but no address. Enter an address such as jane@example.com, or leave {field} empty."));
    }
    if semicolon {
        notes.push(format!("{field}: semicolons were read as separators. The link uses commas, as the standard requires."));
    }
    if skipped {
        notes.push(format!("{field}: an empty place between two separators was skipped. Check that no address is missing."));
    }
    let mut add = |items: &[String], what: &str| {
        if !items.is_empty() {
            notes.push(format!("{field}: {what}: {}.", some(items)));
        }
    };
    add(&found.names, "names are left out, because a mailto link holds addresses only");
    add(&found.domains, "the domain is written in its ASCII form, which more email programs understand");
    add(&found.local, "letters outside ASCII before the @ work only if both mail servers support them");
    add(&found.dotless, "the domain has no dot, which only works inside a local network. Check that nothing is missing");
    add(&found.escaped, "the percent sign is taken as part of the address. If the address was already percent-encoded, enter it in plain form");
    Ok(list)
}

/// Positions of the characters outside "quoted text", or None if a quote is not closed.
fn unquoted(text: &str) -> Option<Vec<(usize, char)>> {
    let (mut quoted, mut escaped) = (false, false);
    let mut out = Vec::new();
    for (i, c) in text.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            _ if quoted => {}
            _ => out.push((i, c)),
        }
    }
    (!quoted).then_some(out)
}

/// Entries between commas or semicolons that are not in quotes or angle brackets. At least one.
fn split<'a>(field: &str, text: &'a str) -> Result<(Vec<&'a str>, bool), String> {
    let plain = unquoted(text).ok_or_else(|| format!("{field}: a double quote is not closed. Put the whole name in quotes: {EXAMPLE}."))?;
    let (mut start, mut open, mut semicolon) = (0, false, false);
    let mut entries = Vec::new();
    for (i, c) in plain {
        match c {
            '<' => open = true,
            '>' => open = false,
            ',' | ';' if !open => {
                // At the end of the list, as Outlook writes it, a semicolon separates nothing.
                semicolon |= c == ';' && text[i + 1..].contains(|c: char| !c.is_whitespace());
                entries.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    if open {
        return Err(format!("{field}: \"<\" has no matching \">\". Write a name and address like this: {EXAMPLE}."));
    }
    entries.push(text[start..].trim());
    Ok((entries, semicolon))
}

/// One address, with or without a name before it.
fn read(entry: &str, found: &mut Found) -> Result<Address, String> {
    let marks: Vec<_> = unquoted(entry).unwrap_or_default().into_iter().filter(|(_, c)| matches!(c, '<' | '>')).collect();
    match marks.as_slice() {
        [] => address(entry, found),
        [(open, '<'), (close, '>')] => {
            let name = entry[..*open].trim();
            let inner = entry[open + 1..*close].trim();
            if !entry[close + 1..].trim().is_empty() {
                return Err(format!("text after \">\" in \"{}\". Put a comma between two addresses, and a name before its address: {EXAMPLE}.", clip(entry)));
            }
            let read = address(inner, found)?;
            if !name.is_empty() {
                let bare = name.trim_matches(['"', '\'']);
                let other = bare.split_whitespace().find(|w| w.split_once('@').is_some_and(|(a, b)| !a.is_empty() && !b.is_empty()));
                if other.is_some_and(|o| !o.eq_ignore_ascii_case(inner)) {
                    return Err(format!("\"{}\" has two different addresses. Keep the one you mean, or put a comma between them.", clip(entry)));
                }
                found.names.push(name.to_string());
            }
            Ok(read)
        }
        _ => Err(format!("the angle brackets in \"{}\" do not fit together. Put commas between addresses, and write names like this: {EXAMPLE}.", clip(entry))),
    }
}

fn address(typed: &str, found: &mut Found) -> Result<Address, String> {
    let quoted = clip(typed);
    let mut text = typed;
    if let Some(rest) = typed.get(..7).filter(|p| p.eq_ignore_ascii_case("mailto:")).and(typed.get(7..)) {
        if rest.contains(['?', '%']) {
            return Err(format!("\"{quoted}\" is a finished mailto link. Enter only the plain address here, and subject, body, cc and bcc in their own fields."));
        }
        text = rest.trim();
    }
    if text.contains('\t') {
        return Err(format!("\"{quoted}\" contains a tab. Put commas between addresses: a@example.com, b@example.com."));
    }
    if let Some(c) = text.chars().find(|c| is_invisible(*c)) {
        return Err(format!("\"{quoted}\" contains an invisible character (U+{:04X}), often copied from a web page. Type the address again.", c as u32));
    }
    let (local, domain) = halves(text).map_err(|problem| match problem {
        Halves::Missing if text.contains("%40") => format!("\"{quoted}\" looks percent-encoded. Enter the plain address, with @ instead of %40."),
        Halves::Missing => format!("\"{quoted}\" is not an email address: it has no @. If it is part of a name with a comma, put the name in double quotes: {EXAMPLE}."),
        Halves::Several => format!("\"{quoted}\" has more than one @. Put a comma between two addresses: a@example.com, b@example.com."),
    })?;
    check_local(local).map_err(|e| format!("\"{quoted}\": {e}"))?;
    let ascii = check_domain(domain).map_err(|e| format!("\"{quoted}\": {e}"))?;
    if local.len() + 1 + ascii.len() > 254 {
        return Err(format!("\"{quoted}\" is too long: an email address has at most 254 characters."));
    }
    if !domain.is_ascii() {
        found.domains.push(format!("{domain} as {ascii}"));
    }
    if !local.is_ascii() {
        found.local.push(text.to_string());
    }
    if !ascii.contains('.') && !ascii.starts_with('[') {
        found.dotless.push(text.to_string());
    }
    if escaped_byte(local).is_some() {
        found.escaped.push(text.to_string());
    }
    Ok(Address { shown: text.to_string(), key: format!("{local}@{}", ascii.to_ascii_lowercase()), uri: format!("{}@{}", encode(local, KEEP), encode(&ascii, ":")) })
}

/// Spaces other than the normal one, and characters that show nothing or change the direction.
fn is_invisible(c: char) -> bool {
    (c.is_whitespace() && c != ' ')
        || matches!(c, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{3164}' | '\u{feff}' | '\u{fff0}'..='\u{ffff}' | '\u{e0000}'..='\u{e0fff}')
}

enum Halves {
    Missing,
    Several,
}

/// The parts before and after the @ that is not in quotes.
fn halves(text: &str) -> Result<(&str, &str), Halves> {
    let at: Vec<usize> = unquoted(text).unwrap_or_default().into_iter().filter(|(_, c)| *c == '@').map(|(i, _)| i).collect();
    match at.as_slice() {
        [] => Err(Halves::Missing),
        [i] => Ok((&text[..*i], &text[i + 1..])),
        _ => Err(Halves::Several),
    }
}

/// dot-atom-text or quoted-string of RFC 5322, with the letters of RFC 6531.
fn check_local(local: &str) -> Result<(), String> {
    if local.is_empty() {
        return Err("nothing before the @.".into());
    }
    if local.len() > 64 {
        return Err("the part before the @ is too long, at most 64 characters (bytes in UTF-8).".into());
    }
    if local.starts_with('"') {
        // Closed quotes were checked before; here they must close at the very end.
        if unquoted(local).is_some_and(|rest| rest.is_empty()) && local.len() > 2 && !local[1..local.len() - 1].replace("\\\\", "").replace("\\\"", "").contains('"') {
            return Ok(());
        }
        return Err(format!("the quotes before the @ are not right. A name goes before angle brackets: {EXAMPLE}."));
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return Err("a dot cannot be first or last before the @, or follow another dot.".into());
    }
    match local.chars().find(|c| c.is_ascii() && !c.is_ascii_alphanumeric() && !".!#$%&'*+-/=?^_`{|}~".contains(*c)) {
        Some(' ') => Err(format!("a space before the @. Put commas between addresses, and an address after a name in angle brackets: {EXAMPLE}.")),
        Some(c) => Err(format!("\"{c}\" is not allowed before the @. Enter only the address, without labels or comments.")),
        None => Ok(()),
    }
}

/// The domain in ASCII: a host name or an IP address in square brackets.
fn check_domain(domain: &str) -> Result<String, String> {
    if domain.is_empty() {
        return Err("nothing after the @.".into());
    }
    if let Some(inner) = domain.strip_prefix('[') {
        let ip = inner.strip_suffix(']').unwrap_or("");
        let v6 = ip.get(..5).filter(|p| p.eq_ignore_ascii_case("ipv6:")).and(ip.get(5..));
        let valid = v6.map_or_else(|| ip.parse::<Ipv4Addr>().is_ok(), |v6| v6.parse::<Ipv6Addr>().is_ok());
        return if valid { Ok(domain.to_string()) } else { Err("square brackets are for IP addresses, as in jane@[192.0.2.1] or jane@[IPv6:2001:db8::1].".into()) };
    }
    if domain.contains(' ') {
        return Err("a space after the @. Put commas between addresses.".into());
    }
    let long = || Err("the domain is too long, at most 253 characters.".to_string());
    // Before the conversion, whose time grows with the square of the length.
    if domain.chars().nth(253).is_some() {
        return long();
    }
    let ascii = if domain.is_ascii() { domain.to_string() } else { idna::domain_to_ascii(domain).map_err(|_| format!("{domain} is not a valid domain."))? };
    if ascii.len() > 253 {
        return long();
    }
    if ascii.ends_with('.') {
        return Err("remove the dot at the end.".into());
    }
    let labels: Vec<&str> = ascii.split('.').collect();
    for label in &labels {
        if label.is_empty() {
            return Err("the domain starts with a dot or has two dots in a row.".into());
        }
        if let Some(c) = label.chars().find(|c| !c.is_ascii_alphanumeric() && *c != '-') {
            return Err(format!("\"{c}\" is not allowed after the @. A domain has letters, digits, hyphens and dots, as in example.com."));
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err("a part of the domain starts or ends with a hyphen.".into());
        }
        if label.len() > 63 {
            return Err("a part of the domain is too long, at most 63 characters between dots.".into());
        }
    }
    if labels.last().is_some_and(|l| l.bytes().all(|b| b.is_ascii_digit())) {
        return Err("the domain ends in a number. Put an IP address in square brackets, as in jane@[192.0.2.1].".into());
    }
    Ok(ascii)
}
