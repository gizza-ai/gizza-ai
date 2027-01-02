//! One address, prefix length or mask from text.

use std::fmt;
use std::net::{Ipv4Addr, Ipv6Addr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ip {
    pub v4: bool,
    pub n: u128,
}

impl fmt::Display for Ip {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.v4 {
            Ipv4Addr::from(self.n as u32).fmt(f)
        } else {
            Ipv6Addr::from(self.n).fmt(f)
        }
    }
}

impl Ip {
    /// The IPv4 address inside `::ffff:0:0/96`.
    pub fn mapped(self) -> Option<Ip> {
        (!self.v4 && self.n >> 32 == 0xffff).then_some(Ip { v4: true, n: self.n & 0xffff_ffff })
    }

    pub fn bits(self) -> u8 {
        if self.v4 {
            32
        } else {
            128
        }
    }

    /// First and last address of the block with this prefix length.
    pub fn block(self, prefix: u8) -> (u128, u128) {
        let host = host_mask(self.bits() - prefix);
        (self.n & !host, self.n | host)
    }
}

fn host_mask(host_bits: u8) -> u128 {
    if host_bits >= 128 {
        u128::MAX
    } else {
        (1u128 << host_bits) - 1
    }
}

/// Text in an error message: short, whatever the input was.
pub fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", &text[..i]),
        None => text.to_string(),
    }
}

/// An address as written, with what was attached to it.
pub struct Host {
    pub ip: Ip,
    /// The text after `/`.
    pub suffix: Option<String>,
}

/// Reads `10.0.0.1`, `[::1]:443`, `1.2.3.4:80`, `fe80::1%eth0/64` and so on.
/// Brackets, ports and zones are dropped with a note.
pub fn host(token: &str, notes: &mut Vec<String>) -> Result<Host, String> {
    let mut text = token.to_string();
    if text.contains("[.]") || text.contains("[:]") {
        text = text.replace("[.]", ".").replace("[:]", ":");
        notes.push(format!("Read \"{}\" as {}.", clip(token, 60), clip(&text, 60)));
    }
    let mut port = None;
    let (mut addr, suffix);
    if let Some(inner) = text.strip_prefix('[') {
        let Some((inside, after)) = inner.split_once(']') else {
            return Err("the bracket [ is not closed. Write [2001:db8::1] or only the address.".into());
        };
        let (a, inner_suffix) = split_suffix(inside);
        addr = a;
        suffix = match after.strip_prefix('/') {
            Some(s) => Some(s.to_string()),
            None => {
                match after.strip_prefix(':') {
                    Some(p) => port = Some(p.to_string()),
                    None if after.is_empty() => {}
                    None => return Err(format!("unexpected text \"{}\" after the closing bracket.", clip(after, 30))),
                }
                inner_suffix
            }
        };
        if port.is_none() {
            notes.push("Left out the square brackets.".into());
        }
    } else {
        (addr, suffix) = split_suffix(&text);
        if addr.matches(':').count() == 1 {
            if let Some((a, p)) = addr.clone().split_once(':') {
                (addr, port) = (a.to_string(), Some(p.to_string()));
            }
        }
    }
    if let Some((a, zone)) = addr.clone().split_once('%') {
        if !a.contains(':') {
            return Err(format!("a zone such as %{} is only possible on an IPv6 address. Leave it out.", clip(zone, 20)));
        }
        notes.push(format!("Left out the zone \"%{}\", which names a network interface.", clip(zone, 30)));
        addr = a.to_string();
    }
    let ip = parse(&addr)?;
    if let Some(p) = port {
        if p.is_empty() || p.len() > 5 || !p.bytes().all(|b| b.is_ascii_digit()) || p.parse::<u32>().map_or(true, |p| p > 65_535) {
            return Err(format!("\"{}\" after the colon is not a port (0 to 65535). Enter only the address, such as {ip}.", clip(&p, 20)));
        }
        notes.push(format!("Left out the port {p}."));
    } else if !ip.v4 && !text.starts_with('[') {
        looks_like_port(&addr, ip, notes);
    }
    if !ip.v4 && addr.contains('.') && ip.mapped().is_none() {
        notes.push(format!("{addr} is an IPv6 address that only ends like an IPv4 address. It is not compared with IPv4; the form for that is ::ffff:{}.", Ip { v4: true, n: ip.n & 0xffff_ffff }));
    }
    Ok(Host { ip, suffix })
}

fn split_suffix(text: &str) -> (String, Option<String>) {
    match text.split_once('/') {
        Some((a, s)) => (a.to_string(), Some(s.to_string())),
        None => (text.to_string(), None),
    }
}

/// `2001:db8::1:443` may be meant as port 443.
fn looks_like_port(addr: &str, ip: Ip, notes: &mut Vec<String>) {
    let Some((_, tail)) = addr.split_once("::") else { return };
    let Some((before, last)) = tail.rsplit_once(':') else { return };
    if ["22", "25", "53", "80", "443", "853", "3000", "5060", "8000", "8080", "8443"].contains(&last) {
        let start = &addr[..addr.len() - last.len() - 1];
        debug_assert!(!before.is_empty());
        notes.push(format!("Read as the address {ip}, where {last} is the last group. For port {last} write [{start}]:{last}."));
    }
}

/// An address without anything attached.
pub fn parse(text: &str) -> Result<Ip, String> {
    if text.is_empty() {
        return Err("there is no address. Write one such as 192.0.2.1 or 2001:db8::1.".into());
    }
    if text.contains(':') {
        return match text.parse::<Ipv6Addr>() {
            Ok(a) => Ok(Ip { v4: false, n: u128::from(a) }),
            Err(_) => Err(explain_v6(text)),
        };
    }
    parse_v4(text).map(|n| Ip { v4: true, n: u128::from(n) })
}

fn parse_v4(text: &str) -> Result<u32, String> {
    if text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(match text.parse::<u32>() {
            Ok(n) => format!("a plain number is not read as an address. Write it with dots; as an integer, {n} would be {}.", Ipv4Addr::from(n)),
            Err(_) => "a plain number is not an IP address. Write one such as 192.0.2.1.".into(),
        });
    }
    let parts: Vec<&str> = text.split('.').collect();
    if !text.bytes().any(|b| b.is_ascii_digit()) || text.chars().any(char::is_alphabetic) && !parts[0].bytes().all(|b| b.is_ascii_digit()) {
        return Err("this is not an IP address. Names are not looked up; enter the address itself, such as 192.0.2.1 or 2001:db8::1.".into());
    }
    if let Some(stars) = parts.iter().position(|p| *p == "*").filter(|&i| (1..4).contains(&i) && parts.len() <= 4 && parts[i..].iter().all(|p| *p == "*")) {
        let mut full = parts[..stars].to_vec();
        full.resize(4, "0");
        return Err(format!("the wildcard * is not supported. Write the network as {}/{}.", full.join("."), stars * 8));
    }
    if parts.len() != 4 {
        return Err(format!("an IPv4 address has 4 numbers with dots between them, this has {}. Write all four, such as 10.1.0.0.", parts.len()));
    }
    let mut n = 0u32;
    for (i, p) in parts.iter().enumerate() {
        let k = i + 1;
        if p.is_empty() {
            return Err(format!("number {k} of the address is missing."));
        }
        if let Some(c) = p.chars().find(|c| !c.is_ascii_digit()) {
            return Err(format!("number {k} (\"{}\") contains \"{c}\", which is not a digit.", clip(p, 20)));
        }
        if p.len() > 1 && p.starts_with('0') {
            let plain = p.trim_start_matches('0');
            let plain = if plain.is_empty() { "0" } else { plain };
            return Err(match u32::from_str_radix(p, 8) {
                Ok(o) if o <= 255 && o.to_string() != plain => format!("number {k} (\"{}\") has a leading zero. Some programs read that as octal ({o}), others as decimal ({plain}). Write {plain} or {o}.", clip(p, 20)),
                _ => format!("number {k} (\"{}\") has a leading zero, which some programs read as octal. Write it as {}.", clip(p, 20), clip(plain, 20)),
            });
        }
        match p.parse::<u32>() {
            Ok(v) if v <= 255 => n = n << 8 | v,
            _ => return Err(format!("number {k} ({}) is above 255.", clip(p, 20))),
        }
    }
    Ok(n)
}

fn explain_v6(text: &str) -> String {
    if text.contains(":::") || text.matches("::").count() > 1 {
        return "\"::\" can occur only once in an IPv6 address, and \":::\" never.".into();
    }
    if (text.starts_with(':') && !text.starts_with("::")) || (text.ends_with(':') && !text.ends_with("::")) {
        return "a single colon cannot be at the start or end of an IPv6 address. Part of it may be missing.".into();
    }
    let groups: Vec<&str> = text.split(':').filter(|g| !g.is_empty()).collect();
    for (i, g) in groups.iter().enumerate() {
        if g.contains('.') {
            if i + 1 != groups.len() {
                return format!("\"{}\" in IPv4 form can only be the last part of an IPv6 address.", clip(g, 20));
            }
            if let Err(e) = parse_v4(g) {
                return format!("the IPv4 part \"{}\" is wrong: {e}", clip(g, 20));
            }
        } else if let Some(c) = g.chars().find(|c| !c.is_ascii_hexdigit()) {
            return format!("\"{}\" contains \"{c}\", which is not a hexadecimal digit (0 to 9, a to f).", clip(g, 20));
        } else if g.len() > 4 {
            return format!("\"{}\" has more than 4 hexadecimal digits.", clip(g, 20));
        }
    }
    let count = groups.len() + usize::from(groups.last().is_some_and(|g| g.contains('.')));
    if text.contains("::") {
        return format!("\"::\" stands for at least one group of zeros, but there are already {count} groups of 8.");
    }
    if count == 9 {
        return "an IPv6 address has 8 groups, this has 9. If the last one is a port, write [address]:port.".into();
    }
    format!("an IPv6 address has 8 groups, this has {count}. Use \"::\" for groups of zeros, such as 2001:db8::1.")
}

/// The prefix length after `/`, for an address of this family.
pub fn prefix(text: &str, ip: Ip) -> Result<u8, String> {
    let (family, max) = if ip.v4 { ("IPv4", 32) } else { ("IPv6", 128) };
    if text.is_empty() {
        return Err(format!("the prefix length after / is missing. It is a number from 0 to {max}."));
    }
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("\"{}\" after / is not a prefix length. For {family} that is a whole number from 0 to {max}.", clip(text, 40)));
    }
    if text.len() > 1 && text.starts_with('0') {
        return Err(format!("the prefix length \"{}\" has a leading zero. Write it without.", clip(text, 20)));
    }
    match text.parse::<u8>() {
        Ok(p) if p <= max => Ok(p),
        _ => Err(format!("the prefix length /{} is too long for {family} (0 to {max}).", clip(text, 20))),
    }
}

/// What a dotted mask stands for.
#[derive(Debug, PartialEq)]
pub enum Mask {
    Net(u8),
    Wildcard(u8),
}

/// A contiguous netmask (255.255.0.0) or wildcard mask (0.0.255.255).
/// 0.0.0.0 and 255.255.255.255 are returned as netmasks.
pub fn mask(n: u32) -> Option<Mask> {
    if n.leading_ones() + n.trailing_zeros() >= 32 {
        Some(Mask::Net(n.leading_ones() as u8))
    } else if n.leading_zeros() + n.trailing_ones() >= 32 {
        Some(Mask::Wildcard(n.leading_zeros() as u8))
    } else {
        None
    }
}

/// The prefix length of a dotted mask, as written after an IPv4 address.
pub fn mask_prefix(addr: Ip, text: &str, notes: &mut Vec<String>) -> Result<u8, String> {
    let m = parse_v4(text).map_err(|e| format!("the netmask \"{}\" is wrong: {e}", clip(text, 30)))?;
    match mask(m) {
        Some(Mask::Net(0)) if addr.n != 0 => Err(format!("the mask 0.0.0.0 is unclear: as a netmask it is /0, as a wildcard mask it is /32. Write {addr}/32 for the one address or 0.0.0.0/0 for every IPv4 address.")),
        Some(Mask::Net(32)) if addr.n == 0 => Err("0.0.0.0 with the mask 255.255.255.255 is unclear: as a netmask it is /32, as a wildcard mask it is /0. Write 0.0.0.0/0 for every IPv4 address or 0.0.0.0/32 for the one.".into()),
        Some(Mask::Net(p)) => Ok(p),
        Some(Mask::Wildcard(p)) => {
            notes.push(format!("Read {} as a wildcard mask, which is /{p}.", Ipv4Addr::from(m)));
            Ok(p)
        }
        None => Err(format!("the netmask {} is not contiguous. In binary a netmask is ones followed by zeros, such as 255.255.255.0 (/24).", Ipv4Addr::from(m))),
    }
}
