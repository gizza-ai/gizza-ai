//! Addresses and networks for ip4 and ip6.
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::name::{note, show};

/// A network whose host bits are zero.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Net {
    v6: bool,
    first: u128,
    pub prefix: u8,
}

fn mask(v6: bool, prefix: u8) -> u128 {
    let bits = if v6 { 128 } else { 32 };
    let all = if v6 { u128::MAX } else { u128::from(u32::MAX) };
    all & u128::MAX.checked_shl(bits - u32::from(prefix)).unwrap_or(0)
}

impl Net {
    /// The network around an address, and whether host bits had to be cleared.
    pub fn new(ip: IpAddr, prefix: Option<u8>) -> (Net, bool) {
        let (v6, value, full) = match ip {
            IpAddr::V4(a) => (false, u128::from(u32::from(a)), 32),
            IpAddr::V6(a) => (true, u128::from(a), 128),
        };
        let prefix = prefix.unwrap_or(full);
        let first = value & mask(v6, prefix);
        (Net { v6, first, prefix }, first != value)
    }

    pub fn covers(&self, other: &Net) -> bool {
        self.v6 == other.v6 && self.prefix <= other.prefix && other.first & mask(self.v6, self.prefix) == self.first
    }

    /// The address, with the prefix length unless it is a single one.
    pub fn plain(&self) -> String {
        let (ip, full) = if self.v6 { (Ipv6Addr::from(self.first).to_string(), 128) } else { (Ipv4Addr::from(self.first as u32).to_string(), 32) };
        if self.prefix == full { ip } else { format!("{ip}/{}", self.prefix) }
    }

    pub fn term(&self) -> String {
        format!("{}:{}", if self.v6 { "ip6" } else { "ip4" }, self.plain())
    }
}

/// An existing `ip4:` or `ip6:` value that the validator has accepted.
pub fn known(value: &str) -> Option<(Net, bool)> {
    let (ip, prefix) = value.split_once('/').map_or((value, None), |(a, p)| (a, Some(p)));
    Some(Net::new(ip.parse().ok()?, prefix.map(str::parse).transpose().ok()?))
}

/// One entry of the list of addresses. The error is a sentence after the entry.
pub fn entry(text: &str, notes: &mut Vec<String>) -> Result<Net, String> {
    if matches!(text, "-" | "\u{2013}" | "\u{2014}" | "to") {
        return Err("looks like a range from one address to another. Write networks with a prefix length, such as 192.0.2.0/24.".into());
    }
    if text.starts_with('/') {
        return Err("is a prefix length on its own. Write it directly after the address, without a space.".into());
    }
    if text.starts_with(['-', '~', '?']) {
        return Err("has a sign in front. This list is only for senders that are allowed. Use <ending> for all others, or <existing_record> for a record with such terms.".into());
    }
    let bare = text.strip_prefix('+').unwrap_or(text);
    let given = bare.get(..4).map(str::to_ascii_lowercase).filter(|p| p == "ip4:" || p == "ip6:");
    let value = given.as_ref().map_or(bare, |_| bare.get(4..).unwrap_or(""));
    let (address, length) = value.split_once('/').map_or((value, None), |(a, p)| (a, Some(p)));
    let unbracketed = address.strip_prefix('[').and_then(|a| a.strip_suffix(']')).filter(|a| a.contains(':'));
    let Ok(ip) = unbracketed.unwrap_or(address).parse::<IpAddr>() else { return Err(fault(text, address)) };
    let full = if ip.is_ipv6() { 128 } else { 32 };
    let prefix = match length {
        None => None,
        Some(p) if p.parse::<Ipv4Addr>().is_ok() => return Err("has a network mask. Write a prefix length instead: 255.255.255.0 is /24.".into()),
        Some(p) => {
            let ok = !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && (p == "0" || !p.starts_with('0'));
            Some(p.parse::<u8>().ok().filter(|n| ok && *n <= full).ok_or_else(|| format!("has a prefix length that is not a whole number from 1 to {full}."))?)
        }
    };
    let family = if ip.is_ipv6() { "ip6" } else { "ip4" };
    match ip {
        _ if prefix == Some(0) => return Err("covers every address, so everybody could send as your domain. Write the addresses of your own servers.".into()),
        IpAddr::V4(a) if length.is_none() && a.octets()[0] == 255 => return Err("is a network mask, not an address. Write the network with a prefix length: 192.0.2.0 with the mask 255.255.255.0 is 192.0.2.0/24.".into()),
        IpAddr::V4(a) if a.octets()[0] == 0 || a.octets()[0] >= 224 => return Err("is not an address that a server can send from (reserved or multicast).".into()),
        IpAddr::V6(a) if a.is_unspecified() || a.is_multicast() => return Err("is not an address that a server can send from (reserved or multicast).".into()),
        IpAddr::V6(a) => {
            if let Some(v4) = a.to_ipv4_mapped() {
                return Err(format!("is an IPv4 address in IPv6 form, which would never match. Write {v4} instead."));
            }
        }
        IpAddr::V4(_) => {}
    }
    if given.is_some_and(|g| !g.starts_with(family)) {
        note(notes, format!("{} is an IPv{} address, so it is written with {family}.", show(text), if ip.is_ipv6() { 6 } else { 4 }));
    }
    let (net, changed) = Net::new(ip, prefix);
    if changed {
        note(notes, normalized(text, &net, &ip.to_string()));
    }
    let round = match ip {
        IpAddr::V4(a) => a.octets()[3] == 0,
        IpAddr::V6(a) => a.segments()[4..] == [0; 4],
    };
    if prefix.is_none() && round {
        note(notes, format!("{} was read as one single address, not as a network. For a network, add the prefix length, such as {ip}/{}.", show(text), if ip.is_ipv6() { 64 } else { 24 }));
    }
    if matches!(ip, IpAddr::V4(a) if a.octets()[0] == 100 && a.octets()[1] & 0xc0 == 64) {
        note(notes, format!("{} is in the range 100.64.0.0/10, which providers use inside their own networks. Receivers see another address. Check it.", show(text)));
    }
    Ok(net)
}

pub fn normalized(text: &str, net: &Net, ip: &str) -> String {
    format!("{} was read as the whole network {}, and is written that way. If only {ip} sends, leave out /{}.", show(text), net.plain(), net.prefix)
}

fn fault(text: &str, address: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let numeric = !address.is_empty() && address.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    if lower.starts_with("include:") {
        "is an include. Write it into <includes>.".into()
    } else if lower.starts_with("v=spf") {
        "is the start of a whole record. Put the record into <existing_record>.".into()
    } else if ["a", "mx", "ptr"].contains(&lower.as_str()) || lower.starts_with("a:") || lower.starts_with("mx:") {
        "is not an address. Use <use_a>, <use_mx> or <hosts> for it.".into()
    } else if address.contains('*') || lower.contains(['x', '%']) && address.contains('.') && address.starts_with(|c: char| c.is_ascii_digit()) {
        "has a placeholder. Write the network with a prefix length, such as 192.0.2.0/24.".into()
    } else if address.contains(['-', '\u{2013}']) && address.starts_with(|c: char| c.is_ascii_digit()) {
        "looks like a range from one address to another. Write networks with a prefix length, such as 192.0.2.0/24.".into()
    } else if address.starts_with('[') || address.rsplit_once(':').is_some_and(|(a, _)| a.parse::<Ipv4Addr>().is_ok()) {
        "has a port or something else after the address. SPF does not use ports.".into()
    } else if numeric && address.split('.').count() != 4 {
        "is not a full IP address. An IPv4 address has four numbers with dots between them; commas and spaces separate addresses. For a network write all four, as in 192.0.2.0/24.".into()
    } else if numeric {
        "is not a valid IPv4 address. It has four numbers from 0 to 255, without leading zeros.".into()
    } else if address.contains(':') {
        "is not a valid IPv6 address. Write it as in 2001:db8::1 or 2001:db8::/32.".into()
    } else if address.contains('.') {
        "is a name, not an address. Use <hosts> for the name of one of your servers, or <includes> for the domain of a mail provider.".into()
    } else {
        "is not an IP address, such as 192.0.2.1, 192.0.2.0/24 or 2001:db8::1.".into()
    }
}
