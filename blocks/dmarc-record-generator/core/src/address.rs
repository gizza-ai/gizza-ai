//! Report addresses: reads a list as people write it, and makes mailto: URIs by RFC 6068.
use crate::name::{ascii, show};

pub const MAX_ADDRESSES: usize = 10;
pub const MAX_LIST_CHARS: usize = 5000;
/// RFC 5321, section 4.5.3.1.1.
const MAX_LOCAL: usize = 64;

#[derive(Debug, Clone)]
pub struct Address {
    pub uri: String,
    pub host: String,
    /// To find repeated addresses.
    key: String,
}

/// Splits at commas, semicolons and white space that are not inside quotes.
fn pieces(text: &str) -> Result<Vec<String>, String> {
    let (mut out, mut current, mut quoted, mut escaped) = (Vec::new(), String::new(), false, false);
    for c in text.chars() {
        if quoted {
            quoted = escaped || c != '"';
            escaped = !escaped && c == '\\';
            current.push(c);
        } else if matches!(c, ',' | ';') || c.is_whitespace() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
        } else {
            quoted = c == '"';
            current.push(c);
        }
    }
    if quoted {
        return Err("a quotation mark is not closed. Write only the addresses, without quotation marks.".into());
    }
    if !current.is_empty() {
        out.push(current);
    }
    Ok(out)
}

fn escape_at(bytes: &[u8], i: usize) -> Option<u8> {
    let digit = |j: usize| bytes.get(j).and_then(|b| (*b as char).to_digit(16));
    (bytes.get(i) == Some(&b'%')).then(|| Some((digit(i + 1)? * 16 + digit(i + 2)?) as u8)).flatten()
}

/// Undoes percent-encoding. `None` if an escape is broken or stands for no visible ASCII character.
fn decoded(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < bytes.len() {
        if bytes[i] == b'%' {
            out.push(escape_at(bytes, i).filter(|b| (b' '..=b'~').contains(b))?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// RFC 6068, section 2: everything but these characters is encoded before the @. That includes
/// the comma and the exclamation mark, as RFC 9989, section 4.8 demands.
fn encoded(local: &str) -> String {
    local.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~$'*+".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Dot-atom or quoted-string of RFC 5322, in ASCII. A comma belongs in quotes there, but some
/// servers take it without them; it can only get here as %2C.
fn check_local(local: &str) -> Result<(), String> {
    if local.is_empty() {
        return Err("has nothing before the @.".into());
    }
    if let Some(c) = local.chars().find(|c| !(' '..='~').contains(c)) {
        return Err(format!("has the character {} before the @. Many mail servers cannot send to such an address. Use one with plain letters.", show(&c.to_string())));
    }
    if local.len() > MAX_LOCAL {
        return Err(format!("has more than {MAX_LOCAL} characters before the @."));
    }
    if local.starts_with('"') {
        let (mut escaped, mut end) = (false, None);
        for (i, c) in local.char_indices().skip(1) {
            if c == '"' && !escaped {
                end = Some(i);
                break;
            }
            escaped = !escaped && c == '\\';
        }
        let closed = local.len() > 2 && end == Some(local.len() - 1);
        return if closed { Ok(()) } else { Err("has quotation marks in the wrong place. Write only the address, without quotation marks.".into()) };
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return Err("has a dot in a wrong place before the @.".into());
    }
    match local.chars().find(|c| !c.is_ascii_alphanumeric() && !".,!#$%&'*+-/=?^_`{|}~".contains(*c)) {
        Some('@') => Err("has two @ signs. Put a comma between two addresses.".into()),
        Some(c) => Err(format!("has the character {} before the @, which is not possible in an email address.", show(&c.to_string()))),
        None => Ok(()),
    }
}

fn address(piece: &str, list: &str, notes: &mut Vec<String>) -> Result<Address, String> {
    let message = |why: &str| format!("{} {why}", show(piece));
    let fail = |why: &str| Err(message(why));
    let starts = |p: &str| piece.get(..p.len()).is_some_and(|s| s.eq_ignore_ascii_case(p));
    if starts("rua=") || starts("ruf=") || starts("v=") {
        return fail("is part of a record. Enter only the addresses, such as dmarc@example.com.");
    }
    if piece.contains(['<', '>']) {
        return fail("has angle brackets. Enter only the address, without a name, such as dmarc@example.com.");
    }
    let uri = piece.get(7..).filter(|_| starts("mailto:"));
    let plain = match uri {
        Some("") => return fail("has no address. Remove the space after mailto:"),
        Some(r) if r.starts_with("//") => return fail("has slashes. Write mailto:dmarc@example.com, or only dmarc@example.com."),
        Some(r) if r.contains('?') => return fail("has a question mark after mailto:, as in a link with a subject. Enter only the address."),
        Some(r) => match decoded(r) {
            Some(d) => d,
            None if !r.is_ascii() => r.to_string(),
            None => return fail("has a percent sign that is not followed by the code of a visible character. After mailto:, a percent sign itself is written %25."),
        },
        None if piece.contains("://") => return fail("is a web address. Receivers only have to support email addresses, such as dmarc@example.com."),
        None if (0..piece.len()).any(|i| escape_at(piece.as_bytes(), i).is_some()) => {
            return fail("can be read in two ways. If the percent sign starts a code such as %2C for a comma, put mailto: in front. If it is a real percent sign in the address, put mailto: in front and write it as %25.");
        }
        None => piece.to_string(),
    };
    let Some((local, host)) = plain.rsplit_once('@') else {
        let comma = if list.contains(',') { " If a comma is part of an address, write it as %2C and put mailto: in front: mailto:a%2Cb@example.com." } else { "" };
        return fail(&format!("is not an email address: there is no @. Write it in full, such as dmarc@example.com.{comma}"));
    };
    if let Some((h, size)) = host.split_once('!') {
        return fail(&format!("has the size limit {} at the end. RFC 9989 dropped these limits, and newer receivers ignore them. Write {}.", show(&format!("!{size}")), show(&format!("{local}@{h}"))));
    }
    check_local(local).map_err(|e| message(&e))?;
    if host.is_empty() {
        return fail("has nothing after the @.");
    }
    let host = ascii(host, notes).map_err(|e| message(&format!("does not work: the part after the @ {e}")))?;
    let code = encoded(local);
    if code != local {
        notes.push(format!("{} is written as mailto:{code}@{host}, because some characters must be encoded in a record. Some receivers may not decode them, so an address with only letters, digits, dots and hyphens is safer.", show(&format!("{local}@{host}"))));
    }
    Ok(Address { uri: format!("mailto:{code}@{host}"), key: format!("{}@{host}", local.to_ascii_lowercase()), host })
}

/// The addresses of one tag, without repeated ones.
pub fn addresses(text: &str, notes: &mut Vec<String>) -> Result<Vec<Address>, String> {
    if text.chars().nth(MAX_LIST_CHARS).is_some() {
        return Err(format!("the list has more than {MAX_LIST_CHARS} characters. At most {MAX_ADDRESSES} addresses are possible."));
    }
    let mut out: Vec<Address> = Vec::new();
    for piece in pieces(text)? {
        let a = address(&piece, text, notes)?;
        if let Some(same) = out.iter().find(|o| o.key == a.key) {
            notes.push(format!("{} is in the list twice{}. It is written once.", show(&a.uri), if same.uri == a.uri { "" } else { ", apart from capital letters, which mail servers normally ignore" }));
            continue;
        }
        if out.len() == MAX_ADDRESSES {
            return Err(format!("there are more than {MAX_ADDRESSES} addresses. Older receivers only have to support two; use one mailbox that forwards the reports."));
        }
        out.push(a);
    }
    Ok(out)
}
