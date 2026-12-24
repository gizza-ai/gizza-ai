//! One term of a record, checked against the grammar of RFC 7208, section 12.
use std::net::{Ipv4Addr, Ipv6Addr};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    All,
    Include,
    A,
    Mx,
    Ptr,
    Ip4,
    Ip6,
    Exists,
    Redirect,
    Exp,
    OtherModifier,
    Invalid,
}

const NAMES: [(&str, Kind); 8] = [("all", Kind::All), ("include", Kind::Include), ("a", Kind::A), ("mx", Kind::Mx), ("ptr", Kind::Ptr), ("ip4", Kind::Ip4), ("ip6", Kind::Ip6), ("exists", Kind::Exists)];

/// A `+` range with more addresses than these prefixes is reported as very wide.
pub const WIDE_V4: u8 = 12;
pub const WIDE_V6: u8 = 20;

pub struct Term {
    pub text: String,
    pub kind: Kind,
    pub qualifier: char,
    /// Domain of include, redirect and the others that take one.
    pub domain: Option<String>,
    pub meaning: String,
    pub error: Option<String>,
    pub warnings: Vec<String>,
    pub infos: Vec<String>,
}

impl Term {
    pub fn is_mechanism(&self) -> bool {
        NAMES.iter().any(|(_, k)| *k == self.kind)
    }

    /// RFC 7208, section 4.6.4.
    pub fn needs_lookup(&self) -> bool {
        matches!(self.kind, Kind::Include | Kind::A | Kind::Mx | Kind::Ptr | Kind::Exists | Kind::Redirect)
    }

    pub fn result(&self) -> &'static str {
        result(self.qualifier)
    }

    /// Two terms with the same key test the same thing.
    pub fn key(&self) -> String {
        let bare = self.text.strip_prefix(['+', '-', '~', '?']).unwrap_or(&self.text);
        // In macros, upper case has a meaning.
        if bare.contains('%') { bare.into() } else { bare.to_ascii_lowercase() }
    }
}

fn result(qualifier: char) -> &'static str {
    match qualifier {
        '-' => "fail",
        '~' => "softfail",
        '?' => "neutral",
        _ => "pass",
    }
}

/// Input as part of a message: short, and with invisible characters made visible.
fn plain(s: &str) -> String {
    let mut out: String = s.chars().take(80).map(|c| if (' '..='~').contains(&c) { c.to_string() } else { c.escape_unicode().to_string() }).collect();
    if s.chars().nth(80).is_some() {
        out.push_str("...");
    }
    out
}

pub fn show(s: &str) -> String {
    format!("`{}`", plain(s))
}

pub fn char_name(c: char) -> String {
    let name = match c {
        '\t' => "a tab",
        '\r' | '\n' => "a line break",
        '\u{a0}' => "a no-break space",
        '\u{ad}' => "a soft hyphen",
        '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}' | '\u{feff}' => "an invisible character",
        '\u{2010}'..='\u{2015}' | '\u{2212}' => "a long dash instead of a hyphen",
        '\u{2018}' | '\u{2019}' | '\u{201c}'..='\u{201e}' => "a curly quotation mark",
        c if c.is_control() => "a control character",
        _ => "a character outside ASCII",
    };
    format!("{name} (U+{:04X})", c as u32)
}

/// Whether a word is a known term, or the start of one.
pub fn looks_like_term(word: &str) -> bool {
    let (bare, signed) = match word.strip_prefix(['+', '-', '~', '?']) {
        Some(b) => (b, true),
        None => (word, false),
    };
    let end = bare.find([':', '/', '=']).unwrap_or(bare.len());
    let (name, rest) = bare.split_at(end);
    let modifier = !signed && rest.starts_with('=') && ["redirect", "exp"].iter().any(|m| name.eq_ignore_ascii_case(m));
    modifier || !rest.starts_with('=') && NAMES.iter().any(|(n, k)| name.eq_ignore_ascii_case(n) && (!rest.is_empty() || matches!(k, Kind::All | Kind::A | Kind::Mx | Kind::Ptr)))
}

pub fn parse(text: &str) -> Term {
    let mut t = Term { text: text.into(), kind: Kind::Invalid, qualifier: '+', domain: None, meaning: String::new(), error: None, warnings: vec![], infos: vec![] };
    if let Err(e) = fill(text, &mut t) {
        t.error = Some(e);
        t.meaning = "not valid".into();
    }
    t
}

fn fill(text: &str, t: &mut Term) -> Result<(), String> {
    if let Some(c) = text.chars().find(|c| !('!'..='~').contains(c)) {
        let fix = match c {
            '\u{2010}'..='\u{2015}' | '\u{2212}' => "Type a plain hyphen.",
            c if c.is_alphabetic() => "Write international domain names in their xn-- form.",
            _ => "Terms are separated by plain spaces. Retype this part.",
        };
        return Err(format!("contains {}. A record may only have visible ASCII characters and spaces. {fix}", char_name(c)));
    }
    let name_end = text.find(|c: char| !(c.is_ascii_alphanumeric() || "-_.".contains(c))).unwrap_or(text.len());
    let (name, rest) = text.split_at(name_end);
    if let Some(value) = rest.strip_prefix('=').filter(|_| name.starts_with(|c: char| c.is_ascii_alphabetic())) {
        return modifier(name, value, t);
    }
    let (qualifier, bare) = match text.chars().next() {
        Some(c @ ('+' | '-' | '~' | '?')) => (Some(c), text.get(1..).unwrap_or("")),
        _ => (None, text),
    };
    t.qualifier = qualifier.unwrap_or('+');
    if bare.is_empty() {
        return Err(format!("is a qualifier without a mechanism. Remove the space after it, as in {text}all"));
    }
    let end = bare.find([':', '/', '=']).unwrap_or(bare.len());
    let (name, rest) = bare.split_at(end);
    let Some(&(name, kind)) = NAMES.iter().find(|(n, _)| name.eq_ignore_ascii_case(n)) else {
        return Err(unknown(bare, name, rest, qualifier));
    };
    if rest.starts_with('=') {
        return Err(format!("has \"=\" after {name}. Mechanisms take a colon, as in {name}:..."));
    }
    let r = t.result();
    match kind {
        Kind::All => {
            if !rest.is_empty() {
                return Err("has something after all. The all mechanism takes no domain and no prefix length.".into());
            }
            t.meaning = format!("{r} for every sender that no earlier term matched");
        }
        Kind::Ip4 => ip4(rest, t)?,
        Kind::Ip6 => ip6(rest, t)?,
        Kind::A | Kind::Mx => {
            let (spec, v4, v6) = dual_prefix(name, rest)?;
            let who = match spec {
                Some(d) => {
                    domain(d, t, v4.is_none() && v6.is_none())?;
                    d
                }
                None => "this domain",
            };
            let mut sizes = Vec::new();
            sizes.extend(v4.map(|p| format!("/{p} for IPv4")));
            sizes.extend(v6.map(|p| format!("/{p} for IPv6")));
            let wide = if sizes.is_empty() { String::new() } else { format!(", widened to {}", sizes.join(" and ")) };
            t.meaning = if kind == Kind::A { format!("{r} for the addresses of {who}{wide}") } else { format!("{r} for the mail servers (MX) of {who}{wide}") };
            if t.qualifier == '+' && (v4.is_some_and(|p| p < WIDE_V4) || v6.is_some_and(|p| p < WIDE_V6)) {
                t.warnings.push("covers a very large range of addresses, and all of them may send as this domain. Check the prefix length.".into());
            }
        }
        _ => {
            if rest.starts_with('/') {
                return Err(format!("has a prefix length, which {name} does not take."));
            }
            match rest.strip_prefix(':') {
                Some(d) => domain(d, t, false)?,
                None if kind == Kind::Ptr => {}
                None => return Err(format!("needs a domain, as in {name}:example.com")),
            }
            let d = t.domain.as_deref().unwrap_or("this domain");
            t.meaning = match kind {
                Kind::Include => format!("{r} for senders that pass the SPF record of {d}"),
                Kind::Exists => format!("{r} if {d} has an A record"),
                _ => format!("{r} if the reverse DNS name of the sender is in {d}"),
            };
            if kind == Kind::Ptr {
                t.warnings.push("uses ptr, which RFC 7208 says not to publish: it is slow and unreliable. Use ip4, ip6, a or mx.".into());
            }
        }
    }
    t.kind = kind;
    Ok(())
}

fn modifier(name: &str, value: &str, t: &mut Term) -> Result<(), String> {
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "redirect" | "exp" => {
            domain(value, t, false)?;
            (t.kind, t.meaning) = if lower == "exp" {
                (Kind::Exp, format!("the text at {value} explains a fail"))
            } else {
                (Kind::Redirect, format!("if nothing matches, the SPF record of {value} decides"))
            };
        }
        _ => {
            macros(value, true)?;
            t.kind = Kind::OtherModifier;
            t.meaning = "unknown modifier, ignored by receivers".into();
            t.warnings.push(if lower == "v" {
                "repeats the version. Receivers ignore it here as an unknown modifier. If you joined two records, keep one version and one all.".into()
            } else if let Some((n, k)) = NAMES.iter().find(|(n, _)| *n == lower) {
                let fix = if *k == Kind::All { "all".into() } else { format!("{n}:{}", plain(value)) };
                format!("is read as an unknown modifier because of the \"=\", and receivers ignore it. The mechanism would be {fix}")
            } else {
                "is an unknown modifier. Receivers ignore it, so it has no effect on the result.".into()
            });
        }
    }
    Ok(())
}

fn unknown(bare: &str, name: &str, rest: &str, qualifier: Option<char>) -> String {
    let lower = name.to_ascii_lowercase();
    let value = rest.trim_start_matches([':', '=']);
    if lower == "redirect" || lower == "exp" {
        return if rest.starts_with('=') {
            format!("has the qualifier {} in front of a modifier. Write {lower}={value}", qualifier.unwrap_or('+'))
        } else {
            format!("needs \"=\", as in {lower}=example.com")
        };
    }
    let address = bare.split('/').next().unwrap_or("");
    if address.parse::<Ipv4Addr>().is_ok() {
        return format!("is an address without a mechanism. Write ip4:{bare}");
    }
    if address.contains(':') && address.parse::<Ipv6Addr>().is_ok() {
        return format!("is an address without a mechanism. Write ip6:{bare}");
    }
    if lower.starts_with("v=spf") || (lower == "v" && rest.starts_with("=spf")) {
        return "repeats the version. A record has v=spf1 only once, at the start. To combine two records, keep one version and one all.".into();
    }
    let trimmed = lower.trim_end_matches([',', ';', '.']);
    if trimmed != lower && NAMES.iter().any(|(n, _)| *n == trimmed) {
        return format!("ends with \"{}\". Terms are separated by spaces only.", &lower[trimmed.len()..]);
    }
    let guess = match lower.as_str() {
        "ip" | "ipv4" | "ip4v" => "ip4",
        "ipv6" | "ip6v" => "ip6",
        "includes" | "inc" => "include",
        "exist" => "exists",
        _ if rest.is_empty() && name.contains('.') => return format!("is a domain without a mechanism. Write include:{} for its SPF record, or a:{0} for its addresses.", plain(name)),
        _ => return "is not a known mechanism. SPF has all, a, mx, ptr, ip4, ip6, include and exists, and the modifiers redirect= and exp=.".into(),
    };
    format!("is not a known mechanism. Did you mean {guess}:{}?", plain(value))
}

/// "0" or a number without leading zeros, up to `max`.
fn prefix(digits: &str, max: u8) -> Result<u8, String> {
    let family = if max == 32 { "IPv4" } else { "IPv6" };
    let error = || format!("has the prefix length {}. For {family} it is a number from 0 to {max}, without leading zeros.", show(&format!("/{digits}")));
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) || digits.len() > 1 && digits.starts_with('0') {
        return Err(error());
    }
    digits.parse::<u8>().ok().filter(|n| *n <= max).ok_or_else(error)
}

type DualPrefix<'a> = (Option<&'a str>, Option<u8>, Option<u8>);

/// `[":" domain-spec] ["/" ip4] ["//" ip6]`
fn dual_prefix<'a>(name: &str, rest: &'a str) -> Result<DualPrefix<'a>, String> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (mut left, mut v4, mut v6) = (rest, None, None);
    if let Some((head, tail)) = left.rsplit_once("//").filter(|(_, tail)| digits(tail)) {
        (left, v6) = (head, Some(prefix(tail, 128)?));
    }
    if let Some((head, tail)) = left.rsplit_once('/').filter(|(head, tail)| digits(tail) && !head.ends_with('/')) {
        if v6.is_none() && head.rsplit_once('/').is_some_and(|(_, t)| digits(t)) {
            return Err(format!("has two prefix lengths with one slash. The IPv6 one takes two slashes, as in {name}/24//64"));
        }
        (left, v4) = (head, Some(prefix(tail, 32)?));
    }
    match left.strip_prefix(':') {
        Some(d) => Ok((Some(d), v4, v6)),
        None if left.is_empty() => Ok((None, v4, v6)),
        None => Err(format!("has a prefix length that cannot be read. Write {name}/24 for IPv4, {name}//64 for IPv6 or {name}/24//64 for both.")),
    }
}

fn number(n: u128) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn network_value<'a>(rest: &'a str, name: &str, example: &str) -> Result<(&'a str, Option<&'a str>), String> {
    let Some(value) = rest.strip_prefix(':').filter(|v| !v.is_empty()) else {
        return Err(format!("needs an address directly after the colon, as in {name}:{example}"));
    };
    Ok(value.split_once('/').map_or((value, None), |(a, p)| (a, Some(p))))
}

fn ip4(rest: &str, t: &mut Term) -> Result<(), String> {
    let (address, length) = network_value(rest, "ip4", "192.0.2.0/24")?;
    let Ok(ip) = address.parse::<Ipv4Addr>() else {
        let parts = address.split('.').count();
        let numeric = address.bytes().all(|b| b.is_ascii_digit() || b == b'.');
        return Err(if address.parse::<Ipv6Addr>().is_ok() {
            format!("has an IPv6 address. Write ip6{rest}")
        } else if address.contains('-') && address.starts_with(|c: char| c.is_ascii_digit()) {
            "has a range with a hyphen. Write networks with a prefix length, such as ip4:192.0.2.0/24".into()
        } else if address.contains([',', ';']) {
            "has more than an address after the colon. Write one ip4: term for each address, separated by spaces.".into()
        } else if numeric && parts < 4 {
            "has an incomplete address. Write all four numbers and a prefix length, as in ip4:192.0.2.0/24".into()
        } else if !numeric && address.contains('.') && !address.contains(':') {
            format!("has a name instead of an address. For the addresses of a host write a{}", plain(rest))
        } else {
            format!("does not have a valid IPv4 address: {}. It is four numbers from 0 to 255 without leading zeros, and no port.", show(address))
        });
    };
    let p = length.map_or(Ok(32), |l| prefix(l, 32))?;
    let mask = u32::MAX.checked_shl(32 - u32::from(p)).unwrap_or(0);
    let first = u32::from(ip) & mask;
    let last = first | !mask;
    let r = t.result();
    t.meaning = if p == 32 {
        format!("{r} for {ip}")
    } else {
        format!("{r} for {} to {} ({} addresses)", Ipv4Addr::from(first), Ipv4Addr::from(last), number(1 << (32 - p)))
    };
    if u32::from(ip) != first {
        t.infos.push(format!("covers the whole network {}/{p}, not only {ip}. For the one address, leave out /{p}", Ipv4Addr::from(first)));
    }
    if p < WIDE_V4 && t.qualifier == '+' {
        t.warnings.push(format!("lets {} addresses send as this domain. Check the prefix length.", number(1 << (32 - p))));
    }
    if p >= 8 && (ip.is_private() || ip.is_loopback() || ip.is_link_local()) {
        t.warnings.push("is a private address. Receivers on the internet see the public address of the sender instead.".into());
    }
    Ok(())
}

fn ip6(rest: &str, t: &mut Term) -> Result<(), String> {
    let (address, length) = network_value(rest, "ip6", "2001:db8::/32")?;
    let Ok(ip) = address.parse::<Ipv6Addr>() else {
        return Err(if address.parse::<Ipv4Addr>().is_ok() {
            format!("has an IPv4 address. Write ip4{rest}")
        } else {
            format!("does not have a valid IPv6 address: {}. Write it without brackets, as in ip6:2001:db8::/32", show(address))
        });
    };
    let p = length.map_or(Ok(128), |l| prefix(l, 128))?;
    let mask = u128::MAX.checked_shl(128 - u32::from(p)).unwrap_or(0);
    let first = u128::from(ip) & mask;
    let r = t.result();
    t.meaning = if p == 128 { format!("{r} for {ip}") } else { format!("{r} for {} to {}", Ipv6Addr::from(first), Ipv6Addr::from(first | !mask)) };
    if u128::from(ip) != first {
        t.infos.push(format!("covers the whole network {}/{p}, not only {ip}. For the one address, leave out /{p}", Ipv6Addr::from(first)));
    }
    if p < WIDE_V6 && t.qualifier == '+' {
        t.warnings.push(format!("lets a very large IPv6 range (/{p}) send as this domain. Check the prefix length."));
    }
    let head = ip.segments()[0];
    if ip.to_ipv4_mapped().is_some() {
        t.warnings.push("is an IPv4 address in IPv6 form. Senders with IPv4 are only matched by ip4.".into());
    } else if ip.is_loopback() || p >= 7 && head & 0xfe00 == 0xfc00 || p >= 10 && head & 0xffc0 == 0xfe80 {
        t.warnings.push("is a private address. Receivers on the internet see the public address of the sender instead.".into());
    }
    Ok(())
}

/// Checks the macros and returns where the last one ends.
fn macros(s: &str, any_letter: bool) -> Result<usize, String> {
    let mut at = 0;
    while let Some(found) = s.get(at..).and_then(|r| r.find('%')) {
        let start = at + found;
        let after = s.get(start + 1..).unwrap_or("");
        at = match after.chars().next() {
            Some('%' | '_' | '-') => start + 2,
            Some('{') => {
                let Some(end) = after.find('}') else { return Err("has a macro without a closing brace. Macros look like %{i} or %{d2}.".into()) };
                let body = &after[1..end];
                let shown = show(&format!("%{{{body}}}"));
                let letter = body.chars().next().map(|c| c.to_ascii_lowercase());
                match letter {
                    Some('s' | 'l' | 'o' | 'd' | 'i' | 'p' | 'h' | 'v') => {}
                    Some('c' | 'r' | 't') if any_letter => {}
                    Some(c @ ('c' | 'r' | 't')) => return Err(format!("uses the macro {shown}. The letter {c} is only allowed in the explanation text that exp= points to.")),
                    _ => return Err(format!("has the unknown macro {shown}. The letters are s, l, o, d, i, p, h and v.")),
                }
                let rest = &body[1..];
                let digits = rest.trim_start_matches(|c: char| c.is_ascii_digit());
                let count = &rest[..rest.len() - digits.len()];
                if !count.is_empty() && count.bytes().all(|b| b == b'0') {
                    return Err(format!("has the macro {shown}. The number of labels must not be 0."));
                }
                let delimiters = digits.strip_prefix(['r', 'R']).unwrap_or(digits);
                if delimiters.chars().any(|c| !".-+,/_=".contains(c)) {
                    return Err(format!("has the macro {shown}, which cannot be read. After the letter come a number, r and the delimiters . - + , / _ ="));
                }
                start + 1 + end + 1
            }
            _ => return Err("has a % that starts no macro. Write %{i} with braces, or %% for a percent sign.".into()),
        };
    }
    Ok(at)
}

/// domain-spec: macro text that ends in a macro or in a dot and a top-level label.
fn domain(spec: &str, t: &mut Term, dual_hint: bool) -> Result<(), String> {
    if spec.is_empty() {
        return Err("needs a domain directly after the colon or equals sign, without a space.".into());
    }
    let tail_at = macros(spec, false)?;
    let tail = spec.get(tail_at..).unwrap_or("");
    let ends_well = if tail.is_empty() {
        true
    } else {
        tail.strip_suffix('.').unwrap_or(tail).rsplit_once('.').is_some_and(|(_, label)| top_label(label))
    };
    if !ends_well {
        let shown = show(spec);
        let (head, last) = spec.rsplit_once(['/', ':']).unwrap_or((spec, ""));
        let digits = !last.is_empty() && last.bytes().all(|b| b.is_ascii_digit());
        return Err(if spec.split(['/', ':']).next().is_some_and(|h| h.parse::<Ipv4Addr>().is_ok()) {
            format!("has an address where a domain belongs. Write ip4:{}", plain(spec))
        } else if spec.parse::<Ipv6Addr>().is_ok() {
            format!("has an address where a domain belongs. Write ip6:{spec}")
        } else if digits && spec.ends_with(&format!("/{last}")) {
            format!("has a prefix length, which this term does not take. Write only the domain {}", show(head))
        } else if digits {
            "has a port after the domain. SPF does not use ports.".into()
        } else if spec.ends_with([',', ';']) {
            "ends with a comma or semicolon. Terms are separated by spaces only.".into()
        } else if !spec.trim_end_matches('.').contains('.') {
            format!("needs a full domain name such as example.com, not {shown}")
        } else {
            format!("does not have a valid domain: {shown}. The last part must be a top-level domain such as com{}.", if dual_hint { ", or a prefix length such as /24" } else { "" })
        });
    }
    if tail_at == 0 {
        let name = spec.strip_suffix('.').unwrap_or(spec);
        if name.split('.').any(str::is_empty) {
            return Err("has a domain with an empty part (two dots, or a dot at the start). It cannot be looked up, and receivers differ in what they do then.".into());
        }
        if name.len() > 253 || name.split('.').any(|l| l.len() > 63) {
            return Err("has a domain that is too long: at most 63 characters between dots and 253 in total. It cannot be looked up, and receivers differ in what they do then.".into());
        }
    }
    let lower = spec.to_ascii_lowercase();
    if lower.contains("%{p") {
        t.warnings.push("uses the macro %{p}, which RFC 7208 says not to publish. It causes more DNS lookups, which are not counted here.".into());
    }
    if let Some(c) = without_macros(spec).chars().find(|c| !(c.is_ascii_alphanumeric() || "-_.".contains(*c))) {
        t.warnings.push(format!("has \"{c}\" in the domain. The grammar allows it, but it is not part of a normal host name, so the whole text is looked up as one odd name. If you meant two terms, separate them with a space."));
    }
    t.domain = Some(spec.into());
    Ok(())
}

fn top_label(label: &str) -> bool {
    label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label.bytes().any(|b| b.is_ascii_alphabetic() || b == b'-')
}

/// The text outside `%{...}` and the escapes. The macros are already known to be valid.
fn without_macros(spec: &str) -> String {
    let mut out = String::new();
    let mut chars = spec.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
        } else if chars.next() == Some('{') {
            chars.by_ref().find(|c| *c == '}');
        }
    }
    out
}
