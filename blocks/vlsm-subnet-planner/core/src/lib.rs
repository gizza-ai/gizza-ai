//! vlsm-subnet-planner core: split one IPv4 network into subnets of different sizes.
//!
//! Blocks are placed largest first from the start of the network. Every block size is a power
//! of two, so each block then starts at a multiple of its own size (RFC 4632, section 3.1) and
//! no gaps appear; the free space is what remains at the end.
use std::net::Ipv4Addr;

use serde::Serialize;

mod parse;
#[cfg(test)]
mod tests;

pub const MAX_CHARS: usize = 20_000;
pub const MAX_SUBNETS: usize = 500;
pub const MAX_NAME: usize = 40;
pub const MAX_SPARE: u32 = 1000;
/// Usable hosts of a /0.
pub const MAX_HOSTS: u64 = (1 << 32) - 2;

pub struct Input<'a> {
    pub network: &'a str,
    pub hosts: &'a str,
    /// Percent added to every host count.
    pub spare_percent: f64,
    /// Give one or two hosts a /31 (RFC 3021) instead of a /30.
    pub use_31: bool,
}

/// What was asked for one subnet.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Need {
    Hosts(u64),
    Prefix(u8),
}

struct Request {
    name: String,
    need: Need,
}

#[derive(Serialize)]
pub struct Subnet {
    pub name: String,
    /// As asked; None if a prefix length was asked.
    pub requested_hosts: Option<u64>,
    /// With the spare percentage.
    pub needed_hosts: Option<u64>,
    pub subnet: String,
    pub mask: String,
    pub first_host: String,
    pub last_host: String,
    /// None for /31 and /32, which have no broadcast address.
    pub broadcast: Option<String>,
    pub usable_hosts: u64,
    pub addresses: u64,
}

#[derive(Serialize)]
pub struct NotPlaced {
    pub name: String,
    pub requested_hosts: Option<u64>,
    pub needed_hosts: Option<u64>,
    /// Prefix length it needs, such as "/25".
    pub needs: String,
}

#[derive(Serialize)]
pub struct Block {
    pub subnet: String,
    pub addresses: u64,
}

#[derive(Serialize)]
pub struct Plan {
    pub summary: String,
    pub network: String,
    pub network_addresses: u64,
    pub all_fit: bool,
    /// In address order, so largest first.
    pub subnets: Vec<Subnet>,
    pub not_placed: Vec<NotPlaced>,
    pub used_addresses: u64,
    pub free_addresses: u64,
    pub free_blocks: Vec<Block>,
    /// Smallest network that holds every request; None if all of IPv4 is too small.
    pub smallest_network: Option<String>,
    pub notes: Vec<String>,
}

fn size(prefix: u8) -> u64 {
    1 << (32 - prefix)
}

/// RFC 950: all zeros is the network and all ones is broadcast. RFC 3021: not in a /31.
fn usable(prefix: u8) -> u64 {
    match prefix {
        31 | 32 => size(prefix),
        _ => size(prefix) - 2,
    }
}

fn address(value: u64) -> String {
    Ipv4Addr::from(value as u32).to_string()
}

fn mask(prefix: u8) -> String {
    address((1 << 32) - size(prefix))
}

/// Longest prefix with room for `hosts`, which is at most MAX_HOSTS.
fn prefix_for(hosts: u64, use_31: bool) -> u8 {
    let longest = if use_31 { 31 } else { 30 };
    (0..=longest).rev().find(|&p| usable(p) >= hosts).unwrap_or(0)
}

/// Largest aligned blocks that fill `from..to`.
fn free_blocks(mut from: u64, to: u64) -> Vec<Block> {
    let mut blocks = Vec::new();
    while from < to {
        let prefix = (0..=32).find(|&p| from % size(p) == 0 && from + size(p) <= to).unwrap_or(32);
        blocks.push(Block { subnet: format!("{}/{prefix}", address(from)), addresses: size(prefix) });
        from += size(prefix);
    }
    blocks
}

/// 65536 as "65,536".
pub(crate) fn group(value: u64) -> String {
    let digits = value.to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn count(value: u64, word: &str) -> String {
    let plural = if word.ends_with('s') { "es" } else { "s" };
    format!("{} {word}{}", group(value), if value == 1 { "" } else { plural })
}

/// Networks in which no host can have an address (RFC 6890, RFC 5771).
fn special(base: u64, prefix: u8) -> Option<&'static str> {
    let first = base >> 24;
    match first {
        0 if prefix >= 8 => Some("0.0.0.0/8 is reserved for \"this network\""),
        127 if prefix >= 8 => Some("127.0.0.0/8 is for loopback, inside one machine"),
        224..=239 if prefix >= 4 => Some("224.0.0.0/4 is for multicast"),
        240..=255 if prefix >= 4 => Some("240.0.0.0/4 is reserved"),
        _ => None,
    }
}

fn spare(percent: f64) -> Result<u64, String> {
    let shown = percent.to_string();
    if percent > 0.0 && percent <= 1.0 && percent.fract() != 0.0 {
        return Err(format!("spare_percent: {shown} could be {shown}% or {}%. Write a whole percentage, such as 20 for 20%.", (percent * 1e4).round() / 1e2));
    }
    if percent.fract() != 0.0 || !(0.0..=f64::from(MAX_SPARE)).contains(&percent) {
        return Err(format!("spare_percent must be a whole number from 0 to {MAX_SPARE}, such as 20 for 20%, but is {}.", parse::show(&shown)));
    }
    Ok(percent as u64)
}

pub fn plan(input: &Input) -> Result<Plan, String> {
    let percent = spare(input.spare_percent)?;
    let mut notes = Vec::new();
    let (base, parent) = parse::network(input.network, &mut notes)?;
    let network = format!("{}/{parent}", address(base));
    if let Some(reason) = special(base, parent) {
        notes.push(format!("{reason}, so hosts cannot use addresses in {network}."));
    }
    let requests = parse::hosts(input.hosts, size(parent), &mut notes)?;

    // Request with the hosts it needs and its prefix, largest block first; equal ones as entered.
    let mut sized = Vec::new();
    for Request { name, need } in requests {
        let (asked, needed, prefix) = match need {
            Need::Prefix(p) => (None, None, p),
            Need::Hosts(h) => {
                // A router link does not grow.
                let link = input.use_31 && h <= 2;
                let needed = if link { h } else { (h * (100 + percent)).div_ceil(100) };
                if needed > MAX_HOSTS {
                    return Err(format!("{name}: {} with {percent}% spare is more than all of IPv4 has.", count(h, "host")));
                }
                (Some(h), Some(needed), prefix_for(needed, input.use_31))
            }
        };
        sized.push((name, asked, needed, prefix));
    }
    if percent > 0 && sized.iter().any(|r| r.1.is_none()) {
        notes.push("Subnets asked for by prefix length, such as /26, get no spare addresses added.".into());
    }
    if sized.iter().any(|r| r.1 == Some(2) && r.2 > Some(2)) {
        notes.push("With spare addresses, 2 hosts no longer fit a /30. For a link between two routers write /30 instead of 2.".into());
    }
    sized.sort_by_key(|r| r.3);

    let total: u64 = sized.iter().map(|r| size(r.3)).sum();
    let requested = sized.len();
    let end = base + size(parent);
    let mut next = base;
    let (mut subnets, mut not_placed) = (Vec::new(), Vec::new());
    for (name, requested_hosts, needed_hosts, prefix) in sized {
        let block = size(prefix);
        if next + block > end {
            not_placed.push(NotPlaced { name, requested_hosts, needed_hosts, needs: format!("/{prefix}") });
            continue;
        }
        let last = next + block - 1;
        let edge = u64::from(prefix < 31);
        subnets.push(Subnet {
            name,
            requested_hosts,
            needed_hosts,
            subnet: format!("{}/{prefix}", address(next)),
            mask: mask(prefix),
            first_host: address(next + edge),
            last_host: address(last - edge),
            broadcast: (prefix < 31).then(|| address(last)),
            usable_hosts: usable(prefix),
            addresses: block,
        });
        next += block;
    }

    let smallest = (0..=32).rev().find(|&p| size(p) >= total);
    let all_fit = not_placed.is_empty();
    let (used, free) = (next - base, end - next);
    let space = format!("{} of {} used, {} free.", group(used), count(size(parent), "address"), group(free));
    let summary = if all_fit {
        let what = if requested == 1 { "The subnet fits".into() } else { format!("All {requested} subnets fit") };
        format!("{what} into {network}. {space}")
    } else {
        let (which, they) = match (requested, not_placed.len()) {
            (1, _) => ("the subnet has".to_string(), "It needs"),
            (_, 1) => (format!("1 of {requested} subnets has"), "Together they need"),
            (_, missing) => (format!("{missing} of {requested} subnets have"), "Together they need"),
        };
        let enough = match smallest {
            Some(p) => format!("so at least a /{p}"),
            None => "more than all of IPv4".into(),
        };
        format!("Does not fit: {which} no room in {network}. {they} {}, {enough}. {space}", count(total, "address"))
    };
    Ok(Plan {
        summary,
        network,
        network_addresses: size(parent),
        all_fit,
        subnets,
        not_placed,
        used_addresses: used,
        free_addresses: free,
        free_blocks: free_blocks(next, end),
        smallest_network: smallest.map(|p| format!("/{p}")),
        notes,
    })
}

/// "50", "50 → 60" with spare addresses, or the prefix length that was asked for.
fn asked(requested: Option<u64>, needed: Option<u64>, prefix: &str) -> String {
    match (requested, needed) {
        (Some(r), Some(n)) if r != n => format!("{} → {}", group(r), group(n)),
        (Some(r), _) => group(r),
        _ => prefix.to_string(),
    }
}

impl Plan {
    /// Plain text for the page.
    pub fn report(&self) -> String {
        let mut text = self.summary.clone();
        if !self.subnets.is_empty() {
            let head = ["Name", "Hosts", "Subnet", "Mask", "First host", "Last host", "Broadcast", "Usable"].map(String::from);
            let mut rows = vec![head];
            for s in &self.subnets {
                let prefix = s.subnet.find('/').and_then(|i| s.subnet.get(i..)).unwrap_or("");
                rows.push([
                    s.name.clone(),
                    asked(s.requested_hosts, s.needed_hosts, prefix),
                    s.subnet.clone(),
                    s.mask.clone(),
                    s.first_host.clone(),
                    s.last_host.clone(),
                    s.broadcast.clone().unwrap_or_else(|| "none".into()),
                    group(s.usable_hosts),
                ]);
            }
            text += "\n\n";
            text += &table(&rows);
        }
        if !self.not_placed.is_empty() {
            text += "\n\nNo room for:";
            for n in &self.not_placed {
                let hosts = match n.needed_hosts {
                    Some(_) => format!("{} hosts, ", asked(n.requested_hosts, n.needed_hosts, "")),
                    None => String::new(),
                };
                text += &format!("\n- {}: {hosts}needs a {}", n.name, n.needs);
            }
        }
        if !self.free_blocks.is_empty() {
            text += "\n\nFree space:";
            for b in &self.free_blocks {
                text += &format!("\n- {} ({})", b.subnet, count(b.addresses, "address"));
            }
        }
        if !self.notes.is_empty() {
            text += "\n\nNotes:";
            for note in &self.notes {
                text += &format!("\n- {note}");
            }
        }
        text
    }
}

/// Columns two spaces apart. Names are at most MAX_NAME characters, so widths stay small.
fn table(rows: &[[String; 8]]) -> String {
    let width = |c: usize| rows.iter().map(|r| r[c].chars().count()).max().unwrap_or(0).min(80);
    let widths: Vec<usize> = (0..8).map(width).collect();
    let line = |row: &[String; 8]| {
        let cells: Vec<String> = row.iter().zip(&widths).map(|(cell, &w)| format!("{cell:<w$}")).collect();
        cells.join("  ").trim_end().to_string()
    };
    rows.iter().map(line).collect::<Vec<_>>().join("\n")
}
