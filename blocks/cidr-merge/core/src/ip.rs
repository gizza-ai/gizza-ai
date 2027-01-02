//! One address, prefix length or mask from text, with a reason when it fails.

use std::fmt;
use std::net::{Ipv4Addr, Ipv6Addr};

/// IPv4 sorts before IPv6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ip {
    pub v6: bool,
    pub n: u128,
}

impl fmt::Display for Ip {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.v6 {
            Ipv6Addr::from(self.n).fmt(f)
        } else {
            Ipv4Addr::from(self.n as u32).fmt(f)
        }
    }
}

/// Addresses without a gap, of one family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub v6: bool,
    pub first: u128,
    pub last: u128,
}

pub fn bits(v6: bool) -> u32 {
    if v6 {
        128
    } else {
        32
    }
}

/// A number with this many ones at the end.
pub fn ones(count: u32) -> u128 {
    if count == 0 {
        0
    } else {
        u128::MAX >> (128 - count)
    }
}

impl Span {
    /// The block of this prefix length that contains the address.
    pub fn block(ip: Ip, prefix: u32) -> Span {
        let host = ones(bits(ip.v6) - prefix);
        Span { v6: ip.v6, first: ip.n & !host, last: ip.n | host }
    }

    /// The prefix length, if the addresses are exactly one block.
    pub fn prefix(self) -> Option<u32> {
        let host = self.first ^ self.last;
        (host & host.wrapping_add(1) == 0 && self.first & host == 0).then(|| bits(self.v6) - host.count_ones())
    }

    pub fn start(self) -> Ip {
        Ip { v6: self.v6, n: self.first }
    }

    pub fn end(self) -> Ip {
        Ip { v6: self.v6, n: self.last }
    }

    pub fn is_everything(self) -> bool {
        self.prefix() == Some(0)
    }
}

/// `10.0.0.0/8`, or `10.0.0.5-10.0.0.20` if it is not one block.
impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.prefix() {
            Some(p) => write!(f, "{}/{p}", self.start()),
            None => write!(f, "{}-{}", self.start(), self.end()),
        }
    }
}

/// At most `max` characters, for quoting input.
pub fn clip(text: &str, max: usize) -> String {
    gizza_ai_number_text::shorten(text, max)
}

pub fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// An address without anything attached.
pub fn address(text: &str) -> Result<Ip, String> {
    if !text.contains(':') {
        return v4(text).map(|n| Ip { v6: false, n: n.into() });
    }
    match text.parse::<Ipv6Addr>() {
        Ok(a) => Ok(Ip { v6: true, n: a.into() }),
        Err(_) => Err(why_not_v6(text)),
    }
}

pub fn v4(text: &str) -> Result<u32, String> {
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() != 4 {
        return Err(format!("an IPv4 address has 4 numbers with dots between them, \"{}\" has {}", clip(text, 40), parts.len()));
    }
    let mut n = 0;
    for p in parts {
        if p.is_empty() {
            return Err(format!("a number is missing in \"{}\"", clip(text, 40)));
        }
        if let Some(c) = p.chars().find(|c| !c.is_ascii_digit()) {
            return Err(format!("\"{}\" in the address contains \"{c}\", which is not a digit", clip(p, 20)));
        }
        if p.len() > 1 && p.starts_with('0') {
            let decimal = p.trim_start_matches('0');
            return Err(format!(
                "\"{}\" has a leading zero, which some programs read as octal and others as decimal. Write the number without it, such as {}",
                clip(p, 20),
                if decimal.is_empty() { "0".into() } else { clip(decimal, 20) }
            ));
        }
        match p.parse::<u32>() {
            Ok(v) if v < 256 => n = n << 8 | v,
            _ => return Err(format!("{} in the address is above 255", clip(p, 20))),
        }
    }
    Ok(n)
}

fn why_not_v6(text: &str) -> String {
    let groups: Vec<&str> = text.split(':').collect();
    for g in &groups {
        if g.contains('.') {
            if let Err(e) = v4(g) {
                return format!("the part in IPv4 form is wrong: {e}");
            }
        } else if let Some(c) = g.chars().find(|c| !c.is_ascii_hexdigit()) {
            return format!("\"{}\" in the address contains \"{c}\", which is not a hexadecimal digit (0 to 9, a to f)", clip(g, 20));
        } else if g.len() > 4 {
            return format!("\"{}\" in the address has more than 4 hexadecimal digits", clip(g, 20));
        }
    }
    if text.contains(":::") || text.matches("::").count() > 1 {
        return "\"::\" can be used only once in an IPv6 address".into();
    }
    "an IPv6 address has 8 groups, or fewer with one \"::\" for the zeros, such as 2001:db8::1".into()
}

/// A prefix length after `/`.
pub fn prefix(text: &str, v6: bool) -> Result<u32, String> {
    let (family, max) = if v6 { ("IPv6", 128) } else { ("IPv4", 32) };
    if text.is_empty() {
        return Err(format!("the prefix length after / is missing. It is a number from 0 to {max}"));
    }
    if !digits(text) {
        return Err(format!("\"{}\" after / is not a prefix length, which for {family} is a number from 0 to {max}", clip(text, 40)));
    }
    if text.len() > 1 && text.starts_with('0') {
        return Err(format!("the prefix length \"{}\" has a leading zero. Write it without", clip(text, 20)));
    }
    text.parse().ok().filter(|p| *p <= max).ok_or_else(|| format!("the prefix length /{} is too long for {family} (0 to {max})", clip(text, 20)))
}

#[derive(Debug, PartialEq)]
pub enum Mask {
    /// 255.255.255.0
    Net(u32),
    /// 0.0.0.255
    Wildcard(u32),
}

/// A mask of ones and then zeros, or the reverse. 0.0.0.0 and 255.255.255.255 count as netmasks.
pub fn mask(n: u32) -> Option<Mask> {
    let (net, wild) = (n.leading_ones(), n.leading_zeros());
    if net + n.trailing_zeros() >= 32 {
        Some(Mask::Net(net))
    } else if wild + n.trailing_ones() >= 32 {
        Some(Mask::Wildcard(wild))
    } else {
        None
    }
}

/// True for `0xffffff00`, as BSD and macOS write a netmask, right or wrong.
pub fn is_hex(text: &str) -> bool {
    text.starts_with("0x") || text.starts_with("0X")
}

/// The prefix length for a mask after an IPv4 address, and a remark on how it was read.
pub fn mask_prefix(ip: Ip, text: &str) -> Result<(u32, Option<String>), String> {
    if is_hex(text) {
        let m = u32::from_str_radix(&text[2..], 16).ok().filter(|_| text.len() == 10 && !text.contains('+'));
        let m = m.ok_or_else(|| format!("\"{}\" is not a netmask. In hexadecimal it is 0x and 8 digits, such as 0xffffff00", clip(text, 20)))?;
        let dotted = Ipv4Addr::from(m).to_string();
        let (p, remark) = mask_prefix(ip, &dotted)?;
        return Ok((p, Some(remark.unwrap_or_else(|| format!("{text} was read as the netmask {dotted}, which is /{p}")))));
    }
    let m = v4(text).map_err(|e| format!("the netmask is wrong: {e}"))?;
    match (mask(m), ip.n) {
        (Some(Mask::Net(0)), 0) => Ok((0, Some("0.0.0.0 with the mask 0.0.0.0 was read as the default route 0.0.0.0/0, which is every IPv4 address. For the one address write 0.0.0.0/32".into()))),
        (Some(Mask::Net(0)), _) => Err(format!("the mask 0.0.0.0 is /0 as a netmask and /32 as a wildcard mask. Write {ip}/32 for the one address, or 0.0.0.0/0 for every IPv4 address")),
        (Some(Mask::Net(32)), 0) => Err("0.0.0.0 with the mask 255.255.255.255 is one address with a netmask and every address with a wildcard mask. Write 0.0.0.0/32 or 0.0.0.0/0".into()),
        (Some(Mask::Net(p)), _) => Ok((p, None)),
        (Some(Mask::Wildcard(p)), _) => Ok((p, Some(format!("{} was read as a wildcard mask, which is /{p}", Ipv4Addr::from(m))))),
        (None, _) => Err(format!("the netmask {} has gaps. In binary a netmask is ones and then zeros, such as 255.255.255.0", Ipv4Addr::from(m))),
    }
}
