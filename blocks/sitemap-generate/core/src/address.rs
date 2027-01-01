//! One web address: checked, percent-encoded and split into site and path.

use crate::{shown, MAX_LOC};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Address {
    /// "https://example.com" or "http://example.com:8080", in lower case.
    pub site: String,
    /// From the first slash, percent-encoded, without fragment.
    pub path: String,
    pub encoded: bool,
    pub fragment: bool,
}

impl Address {
    pub fn full(&self) -> String {
        format!("{}{}", self.site, self.path)
    }

    /// Equal for spellings that RFC 3986, 6.2.2 calls equivalent: %7e and %7E and ~.
    pub fn key(&self) -> String {
        let mut out = String::with_capacity(self.site.len() + self.path.len());
        out.push_str(&self.site);
        let mut rest = self.path.as_str();
        while let Some(at) = rest.find('%') {
            out.push_str(&rest[..at]);
            // encode() left only % with two hexadecimal digits, so this is a boundary.
            let (escape, tail) = rest[at..].split_at(3);
            match u8::from_str_radix(&escape[1..], 16) {
                Ok(b) if b.is_ascii_alphanumeric() || b"-._~".contains(&b) => out.push(b as char),
                _ => out.push_str(&escape.to_ascii_uppercase()),
            }
            rest = tail;
        }
        out + rest
    }
}

pub(crate) fn address(text: &str) -> Result<Address, String> {
    let name = shown(text);
    if let Some(c) = text.chars().find(|c| is_invisible(*c)) {
        return Err(format!("{name} contains an invisible character (U+{:04X}). Type the address again or copy it from the browser", c as u32));
    }
    check_not_escaped(text)?;
    let after = |scheme: &str| text.get(..scheme.len()).filter(|s| s.eq_ignore_ascii_case(scheme)).map(|_| &text[scheme.len()..]);
    let (scheme, rest) = if let Some(rest) = after("https://") {
        ("https", rest)
    } else if let Some(rest) = after("http://") {
        ("http", rest)
    } else {
        return Err(no_scheme(text, &name));
    };
    let end = rest.find(['/', '?', '#', '\\']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let host = host(authority, scheme).map_err(|e| format!("{name}: {e}"))?;
    let (tail, fragment) = match tail.split_once('#') {
        Some((_, f)) if f.starts_with(['!', '/']) => {
            return Err(format!("{name}: search engines ignore # and what follows, so this page cannot be in a sitemap. It needs an address without #"));
        }
        Some((before, _)) => (before, true),
        None => (tail, false),
    };
    let (mut path, encoded) = encode(tail).map_err(|e| format!("{name}: {e}"))?;
    if !path.starts_with('/') {
        path.insert(0, '/');
    }
    let folders = path.split('?').next().unwrap_or("");
    if folders.split('/').any(|s| s == "." || s == "..") {
        return Err(format!("{name}: write the address without /./ and /../"));
    }
    let site = format!("{scheme}://{host}");
    let length = site.len() + path.len();
    if length > MAX_LOC {
        return Err(format!("{name} has {length} characters after encoding. A sitemap address must have fewer than 2048"));
    }
    Ok(Address { site, path, encoded, fragment })
}

pub(crate) fn check_not_escaped(text: &str) -> Result<(), String> {
    if !text.contains('&') {
        return Ok(());
    }
    let lower = text.to_ascii_lowercase();
    if ["&amp;", "&apos;", "&quot;", "&lt;", "&gt;", "&#"].iter().any(|e| lower.contains(e)) {
        return Err(format!("{} is already escaped for XML or HTML. Enter it as in the browser, with & instead of &amp;; the escaping is done here", shown(text)));
    }
    Ok(())
}

fn no_scheme(text: &str, name: &str) -> String {
    if text.starts_with('<') {
        return "this is XML or HTML. Enter plain addresses, one per line, such as https://example.com/about".into();
    }
    if let Some((scheme, _)) = text.split_once("://") {
        if !scheme.is_empty() && scheme.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return format!("{name}: a sitemap takes only addresses with https:// or http://");
        }
    }
    if text.starts_with('/') && !text.starts_with("//") {
        return format!("{name} is not a full address. Write it with https:// and the domain, such as https://example.com{name}");
    }
    let first = text.trim_start_matches('/').split(['/', '?', '#']).next().unwrap_or("");
    if first.contains('.') && !first.contains([':', '"', '\'', '(', '[']) {
        return format!("{name} does not start with https:// or http://. Write https://{} if the site uses https", shown(text.trim_start_matches('/')));
    }
    format!("{name} is not a full address. Each line must start with one, such as https://example.com/about")
}

fn host(authority: &str, scheme: &str) -> Result<String, String> {
    if authority.contains('@') {
        return Err("remove the user name and password (the part before @)".into());
    }
    if authority.starts_with('[') {
        return Err("use a domain name instead of an IPv6 address".into());
    }
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    };
    let wrong = |why: &str| Err(format!("the domain {} {why}", shown(host)));
    if host.is_empty() {
        return Err("the domain is missing after ://".into());
    }
    let ascii = if host.is_ascii() {
        host.to_ascii_lowercase()
    } else if host.len() > 1000 {
        return wrong("is too long");
    } else {
        match idna::domain_to_ascii(host) {
            Ok(ascii) => ascii,
            Err(_) => return wrong("is not valid"),
        }
    };
    if ascii.len() > 253 {
        return wrong("is too long");
    }
    if ascii.ends_with('.') {
        return wrong("ends with a dot. Remove it");
    }
    let label_ok = |l: &str| (1..=63).contains(&l.len()) && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !ascii.split('.').all(label_ok) {
        return wrong("is not valid");
    }
    let last = ascii.rsplit('.').next().unwrap_or("");
    if last.bytes().all(|b| b.is_ascii_digit()) {
        if ascii.parse::<std::net::Ipv4Addr>().is_err() {
            return wrong("is not a valid IP address");
        }
    } else if ascii != "localhost" && (!ascii.contains('.') || last.len() < 2) {
        return wrong("is not complete. It needs an ending such as .com");
    }
    match port {
        None => Ok(ascii),
        Some(p) => match p.parse::<u16>() {
            Ok(n) if n > 0 && p.bytes().all(|b| b.is_ascii_digit()) => Ok(match (scheme, n) {
                ("https", 443) | ("http", 80) => ascii,
                _ => format!("{ascii}:{n}"),
            }),
            _ => Err(format!("{} is not a port. Use 1 to 65535 after the colon, or remove it", shown(p))),
        },
    }
}

const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// Percent-encodes, as UTF-8, what RFC 3986 does not allow in a path or query. Escapes that
/// are already there stay as they are.
fn encode(tail: &str) -> Result<(String, bool), String> {
    let mut out = String::with_capacity(tail.len());
    let mut encoded = false;
    let bytes = tail.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        match b {
            b'%' => {
                if !bytes.get(i + 1..i + 3).is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit)) {
                    return Err("there is a % without two hexadecimal digits after it. Write %25 for a percent sign".into());
                }
                out.push('%');
            }
            b'"' | b'<' | b'>' => return Err(format!("remove the {}, or write %{b:02X} if the address really has it", b as char)),
            b'\\' => return Err("write / instead of \\, or %5C if the address really has a backslash".into()),
            _ if b.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@/?".contains(&b) => out.push(b as char),
            _ => {
                out.push('%');
                out.push(HEX[usize::from(b >> 4)] as char);
                out.push(HEX[usize::from(b & 15)] as char);
                encoded = true;
            }
        }
    }
    Ok((out, encoded))
}

/// Control characters and invisible ones that come along when copying. The joiners U+200C
/// and U+200D stay allowed: Persian and Indic addresses need them.
fn is_invisible(c: char) -> bool {
    c.is_control() || matches!(c, '\u{ad}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}' | '\u{fffd}')
}
