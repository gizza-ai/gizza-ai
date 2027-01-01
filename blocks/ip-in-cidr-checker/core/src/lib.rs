//! ip-in-cidr-checker core: which addresses fall inside which networks.
//! Pure compute, shared by the chat block, the CLI and the page.
//!
//! - `ip`: one address, prefix or mask from text, with a reason when it fails.
//! - `input`: the two lists, line by line, with notes on unclear input.
//! - `search`: matching by sorting and one sweep per family.
//! - `report`: the text shown on the page.

mod input;
mod ip;
mod report;
mod search;
#[cfg(test)]
mod tests;

use input::{Addr, Item, Net};
use serde::Serialize;
use std::collections::HashSet;
use std::rc::Rc;

/// Most addresses in one run.
pub const MAX_ADDRESSES: usize = 5_000;
/// Most networks in one run.
pub const MAX_NETWORKS: usize = 2_000;
/// Largest size of each list, in bytes.
pub const MAX_BYTES: usize = 500_000;
/// Most matches listed in total; with more, each address lists its most specific ones.
pub const MAX_LISTED: usize = 25_000;
/// Most text in the listed matches, in bytes. Long labels reach it before MAX_LISTED;
/// the chat block runs with little memory.
pub const MAX_LISTED_BYTES: usize = 3_000_000;
/// Most pairs of overlapping networks listed.
pub const MAX_OVERLAPS: usize = 500;
/// Longest label kept, in characters.
pub const MAX_LABEL: usize = 100;

/// A network as named in a match or an overlap.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NetworkRef {
    pub line: usize,
    pub network: String,
    pub label: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AddressResult {
    pub line: usize,
    pub input: String,
    pub address: Option<String>,
    pub version: Option<&'static str>,
    /// None if the address could not be read.
    pub inside: Option<bool>,
    pub most_specific: Option<Rc<NetworkRef>>,
    pub match_count: usize,
    pub matches: Vec<Rc<NetworkRef>>,
    pub error: Option<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct NetworkResult {
    pub line: usize,
    pub input: String,
    pub network: Option<String>,
    pub label: Option<String>,
    pub version: Option<&'static str>,
    /// Prefix length; None for a range that is not one block.
    pub prefix: Option<u8>,
    pub first: Option<String>,
    pub last: Option<String>,
    pub matched_addresses: Option<usize>,
    pub error: Option<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Overlap {
    /// `same`, `inside` (network lies in other) or `partial`.
    pub relation: &'static str,
    pub network: Rc<NetworkRef>,
    pub other: Rc<NetworkRef>,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub text: String,
    pub inside_count: usize,
    pub outside_count: usize,
    pub invalid_address_count: usize,
    pub invalid_network_count: usize,
    pub addresses: Vec<AddressResult>,
    pub networks: Vec<NetworkResult>,
    pub unmatched: Vec<String>,
    pub overlap_count: usize,
    pub overlaps: Vec<Overlap>,
    pub notes: Vec<String>,
}

/// Tests every address against every network.
///
/// `match_mapped`: an IPv4-mapped IPv6 address (`::ffff:192.0.2.1`) is also
/// tested against the IPv4 networks.
pub fn calculate(addresses: &str, networks: &str, match_mapped: bool) -> Result<Outcome, String> {
    check_size("addresses", addresses)?;
    check_size("networks", networks)?;
    let a = input::addresses(addresses);
    if a.items.is_empty() {
        return Err("No address in addresses. Enter one IP address per line, such as 192.168.1.130 or 2001:db8::1.".into());
    }
    check_count("addresses", a.items.len(), MAX_ADDRESSES)?;
    let n = input::networks(networks);
    check_count("networks", n.items.len(), MAX_NETWORKS)?;
    if n.items.is_empty() {
        return Err("No network in networks. Enter one per line, such as 192.168.1.0/24, 10.0.0.5-10.0.0.20 or 10.0.0.0 255.0.0.0.".into());
    }
    all_wrong("address", &a.items)?;
    all_wrong("network", &n.items)?;

    let mut notes = Vec::new();
    for (list, comments) in [("addresses", a.comments), ("networks", n.comments)] {
        if comments > 0 {
            notes.push(format!("Skipped {} in {list}, which start with #, ; or //.", plural(comments, "comment line", "comment lines")));
        }
    }
    Ok(build(a.items, n.items, match_mapped, notes))
}

fn check_size(name: &str, text: &str) -> Result<(), String> {
    if text.len() > MAX_BYTES {
        return Err(format!("{name} has {} bytes; the limit is {MAX_BYTES}. Split the list.", text.len()));
    }
    Ok(())
}

fn check_count(name: &str, count: usize, max: usize) -> Result<(), String> {
    if count > max {
        return Err(format!("{name} has more entries than the limit of {max}. Split the list."));
    }
    Ok(())
}

/// Nothing usable in a list is an error, with the first reason.
fn all_wrong<T>(what: &str, items: &[Item<T>]) -> Result<(), String> {
    if items.iter().any(|i| i.value.is_ok()) {
        return Ok(());
    }
    let Some(Item { line, input, value: Err(e), .. }) = items.first() else { return Ok(()) };
    Err(match items.len() {
        1 => format!("The {what} \"{input}\" cannot be read: {e}"),
        k => format!("None of the {k} {what} entries can be read. Line {line}, \"{input}\": {e}"),
    })
}

pub(crate) fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn version(v4: bool) -> &'static str {
    if v4 {
        "IPv4"
    } else {
        "IPv6"
    }
}

fn build(addrs: Vec<Item<Addr>>, nets: Vec<Item<Net>>, match_mapped: bool, mut notes: Vec<String>) -> Outcome {
    let refs: Vec<Option<Rc<NetworkRef>>> = nets
        .iter()
        .map(|i| i.value.as_ref().ok().map(|n| Rc::new(NetworkRef { line: i.line, network: n.name(), label: n.label.clone() })))
        .collect();
    // The size of the largest reference as JSON, with its field names.
    let size = refs.iter().flatten().map(|r| 45 + r.network.len() + r.label.as_ref().map_or(0, String::len)).max().unwrap_or(0);
    let found = search::run(&addrs, &nets, match_mapped, MAX_LISTED.min(MAX_LISTED_BYTES / size.max(1)));
    let name = |i: usize| refs[i].clone().expect("only valid networks are matched");

    let mut seen = HashSet::new();
    let (mut repeated, mut no_family) = (0, [0usize; 2]);
    let has = |v4: bool| nets.iter().any(|n| n.value.as_ref().is_ok_and(|n| n.v4 == v4));
    let (has_v4, has_v6) = (has(true), has(false));
    let (mut unmatched, mut inside_count, mut outside_count) = (Vec::new(), 0, 0);
    let mut v6_outside = false;

    let addresses: Vec<AddressResult> = addrs
        .into_iter()
        .zip(found.addresses)
        .map(|(item, hit)| {
            let mut notes = item.notes;
            let mut r = AddressResult {
                line: item.line, input: item.input, address: None, version: None, inside: None, most_specific: None,
                match_count: hit.count, matches: hit.top.iter().map(|&i| name(i)).collect(), error: None, notes: Vec::new(),
            };
            match item.value {
                Err(e) => r.error = Some(e),
                Ok(a) => {
                    let text = a.ip.to_string();
                    if !seen.insert(a.ip) {
                        repeated += 1;
                    }
                    if let Some(v4) = a.ip.mapped() {
                        notes.push(if match_mapped {
                            format!("{text} is the IPv4 address {v4} in IPv6 form, so it was also tested against the IPv4 networks.")
                        } else {
                            format!("{text} is the IPv4 address {v4} in IPv6 form, but it was only tested against the IPv6 networks, because match_mapped is off.")
                        });
                    }
                    let family = if a.ip.v4 { has_v4 } else { has_v6 || (match_mapped && a.ip.mapped().is_some() && has_v4) };
                    if !family {
                        no_family[usize::from(!a.ip.v4)] += 1;
                    }
                    if let [x, y, ..] = hit.top[..] {
                        let (nx, ny) = (&nets[x], &nets[y]);
                        if let (Ok(p), Ok(q)) = (&nx.value, &ny.value) {
                            if p.span() == q.span() && refs[x].as_ref().map(|r| (&r.network, &r.label)) != refs[y].as_ref().map(|r| (&r.network, &r.label)) {
                                notes.push("Another matching network has the same size. The one that comes first in the list is named as the most specific.".into());
                            }
                        }
                    }
                    r.version = Some(version(a.ip.v4));
                    r.inside = Some(hit.count > 0);
                    r.most_specific = r.matches.first().cloned();
                    if hit.count > 0 {
                        inside_count += 1;
                    } else {
                        outside_count += 1;
                        v6_outside |= !a.ip.v4;
                        unmatched.push(text.clone());
                    }
                    r.address = Some(text);
                }
            }
            r.notes = notes;
            r
        })
        .collect();

    if repeated > 0 {
        notes.push(format!("{} earlier in the list. Every entry is counted.", if repeated == 1 { "1 address repeats one".into() } else { format!("{repeated} addresses repeat one") }));
    }
    for (count, family) in no_family.into_iter().zip(["IPv4", "IPv6"]) {
        if count > 0 {
            notes.push(format!("The list has no readable {family} network, so {} nothing to match.", plural(count, &format!("{family} address had"), &format!("{family} addresses had"))));
        }
    }
    let all_v4 = nets.iter().any(|n| n.value.as_ref().is_ok_and(|n| n.v4 && n.prefix == Some(0)));
    if all_v4 && v6_outside {
        notes.push("0.0.0.0/0 covers every IPv4 address but no IPv6 address. For every IPv6 address add ::/0.".into());
    }
    if let Some(k) = found.cut {
        notes.push(format!("There are {} matches in total, so at most the {k} most specific networks are listed per address. match_count has the full number.", found.total));
    }
    if found.overlap_count > found.overlaps.len() {
        notes.push(format!("{} pairs of networks overlap; the first {} are listed.", found.overlap_count, found.overlaps.len()));
    }
    let overlaps = found.overlaps.iter().map(|&(relation, x, y)| Overlap { relation, network: name(x), other: name(y) }).collect();

    let networks: Vec<NetworkResult> = nets
        .into_iter()
        .zip(found.networks)
        .map(|(item, count)| {
            let mut r = NetworkResult {
                line: item.line, input: item.input, network: None, label: None, version: None, prefix: None,
                first: None, last: None, matched_addresses: None, error: None, notes: item.notes,
            };
            match item.value {
                Err(e) => r.error = Some(e),
                Ok(n) => {
                    r.network = Some(n.name());
                    r.version = Some(version(n.v4));
                    r.prefix = n.prefix;
                    r.first = Some(ip::Ip { v4: n.v4, n: n.first }.to_string());
                    r.last = Some(ip::Ip { v4: n.v4, n: n.last }.to_string());
                    r.matched_addresses = Some(count);
                    r.label = n.label;
                }
            }
            r
        })
        .collect();

    let mut out = Outcome {
        text: String::new(),
        inside_count,
        outside_count,
        invalid_address_count: addresses.len() - inside_count - outside_count,
        invalid_network_count: networks.iter().filter(|n| n.error.is_some()).count(),
        addresses, networks, unmatched, overlap_count: found.overlap_count, overlaps, notes,
    };
    out.text = report::summary(&out);
    out
}
