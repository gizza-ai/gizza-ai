//! cidr-merge core: the smallest list of CIDR blocks for a list of addresses, blocks and ranges.
//! Pure compute, shared by the chat block, the CLI and the page.
//!
//! - `words`, `line`, `entry`: from text to networks, with a reason for everything unclear.
//! - `set`: merging and subtracting on integers.
//! - `report`: the text shown on the page.

mod entry;
mod ip;
mod line;
mod report;
mod set;
#[cfg(test)]
mod tests;
mod words;

use ip::{clip, Span};
use line::Line;
use serde::Serialize;
use set::Relation;

/// Most entries in each list.
pub const MAX_ENTRIES: usize = 50_000;
/// Most lines in each list, without the empty ones.
pub const MAX_LINES: usize = 50_000;
/// Largest size of each list, in bytes.
pub const MAX_BYTES: usize = 4_000_000;
/// Most CIDR blocks in a result.
pub const MAX_BLOCKS: usize = 100_000;
/// Most addresses listed one by one.
pub const MAX_ADDRESSES: u128 = 65_536;
/// Most details of each kind (invalid, readings, overlaps) that are listed. The counts are exact.
pub const MAX_DETAILS: usize = 500;

pub const FORMATS: [&str; 4] = ["cidr", "range", "netmask", "addresses"];

/// An entry that was refused, or was read in a way that is not obvious.
#[derive(Debug, Serialize, PartialEq)]
pub struct Remark {
    /// `networks` or `subtract`.
    pub list: &'static str,
    pub line: usize,
    pub input: String,
    pub message: String,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Overlap {
    pub line: usize,
    pub network: String,
    /// `duplicate`, `inside` or `partial`.
    pub relation: &'static str,
    pub other_line: usize,
    pub other: String,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Supernet {
    pub version: &'static str,
    pub block: String,
    /// Addresses in the block that are not in the result, as digits.
    pub extra_addresses: String,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub text: String,
    pub format: String,
    pub list: Vec<String>,
    pub entry_count: usize,
    pub subtract_count: usize,
    pub block_count: usize,
    pub ipv4_blocks: usize,
    pub ipv6_blocks: usize,
    pub ipv4_addresses: u64,
    /// As digits, because it can be as large as 2^128.
    pub ipv6_addresses: String,
    pub removed_ipv4_addresses: u64,
    pub removed_ipv6_addresses: String,
    pub duplicate_count: usize,
    pub inside_count: usize,
    pub partial_count: usize,
    pub overlaps: Vec<Overlap>,
    pub invalid_count: usize,
    pub invalid: Vec<Remark>,
    pub reading_count: usize,
    pub readings: Vec<Remark>,
    pub supernets: Vec<Supernet>,
    pub notes: Vec<String>,
}

pub(crate) fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", gizza_ai_number_text::group(&n.to_string()), if n == 1 { one } else { many })
}

struct Entry {
    line: usize,
    span: Span,
}

#[derive(Default)]
struct List {
    entries: Vec<Entry>,
    invalid: Vec<Remark>,
    invalid_count: usize,
    readings: Vec<Remark>,
    reading_count: usize,
    comments: usize,
    next_hops: usize,
    /// Number of lines, and the first line with its text.
    texts: (usize, Option<(usize, String)>),
    skipped: (usize, Option<(usize, String)>),
    /// Lines with an allow rule and with a deny rule.
    allow: bool,
    deny: bool,
}

fn count_line(at: &mut (usize, Option<(usize, String)>), line: usize, text: &str) {
    at.0 += 1;
    at.1.get_or_insert_with(|| (line, clip(text, 60)));
}

fn sentence(reason: &str) -> String {
    // Not the address fe80::1.
    if reason.split(' ').next().is_some_and(|w| w.contains([':', '.'])) {
        return format!("{reason}.");
    }
    let mut chars = reason.chars();
    let first: String = chars.next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    format!("{first}{}.", chars.as_str())
}

impl List {
    fn wrong(&mut self, list: &'static str, line: usize, input: &str, reason: &str) {
        self.invalid_count += 1;
        if self.invalid.len() < MAX_DETAILS {
            self.invalid.push(Remark { list, line, input: clip(input, 100), message: sentence(reason) });
        }
    }

    fn read(name: &'static str, text: &str) -> Result<List, String> {
        if text.len() > MAX_BYTES {
            return Err(format!("{name} has {} bytes; the limit is {MAX_BYTES}. Split the list.", text.len()));
        }
        let text = words::tidy(text);
        let mut l = List::default();
        let mut lines = 0;
        for (i, raw) in text.split('\n').enumerate() {
            let (number, raw) = (i + 1, raw.trim());
            if raw.is_empty() {
                continue;
            }
            lines += 1;
            if lines > MAX_LINES {
                return Err(format!("{name} has more than {MAX_LINES} lines, which is the limit. Split the list, merge each part, and then merge the results."));
            }
            if words::is_comment(raw) {
                l.comments += 1;
                continue;
            }
            let (body, comment) = words::cut_comment(raw);
            l.comments += usize::from(comment);
            let words = words::split(body);
            match line::understand(&words, name == "subtract") {
                Line::Empty => {}
                Line::Text => count_line(&mut l.skipped, number, raw),
                Line::Wrong(reason) => l.wrong(name, number, raw, &reason),
                Line::Entries { entries, text, next_hop } => {
                    l.next_hops += usize::from(next_hop);
                    if let Some(t) = text {
                        match line::action(&words) {
                            Some(true) => l.deny = true,
                            Some(false) => l.allow = true,
                            None => {}
                        }
                        count_line(&mut l.texts, number, &t);
                    }
                    for e in entries {
                        match &e.value {
                            Err(reason) => l.wrong(name, number, &line::typed(&words, &e), reason),
                            Ok(span) => {
                                l.entries.push(Entry { line: number, span: *span });
                                for r in &e.remarks {
                                    l.reading_count += 1;
                                    if l.readings.len() < MAX_DETAILS {
                                        l.readings.push(Remark { list: name, line: number, input: line::typed(&words, &e), message: sentence(r) });
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if l.entries.len() + l.invalid_count > MAX_ENTRIES {
                return Err(format!("{name} has more than {MAX_ENTRIES} entries, which is the limit. Split the list, merge each part, and then merge the results."));
            }
        }
        if l.entries.is_empty() {
            if let Some(w) = l.invalid.first() {
                let more = if l.invalid_count > 1 { format!("None of the {} entries of {name} can be read. The first is on line {}", l.invalid_count, w.line) } else { format!("Line {} of {name} cannot be read", w.line) };
                return Err(format!("{more}, \"{}\": {}", w.input, w.message));
            }
            if let (_, Some((line, text))) = &l.skipped {
                return Err(format!("There is no address in {name}. Line {line} is \"{text}\". Write one network per line, such as 192.168.0.0/24."));
            }
        }
        Ok(l)
    }

    fn spans(&self) -> Vec<Span> {
        self.entries.iter().map(|e| e.span).collect()
    }

    fn notes(&self, name: &str, notes: &mut Vec<String>) {
        let quote = |at: &(usize, Option<(usize, String)>)| at.1.as_ref().map_or(String::new(), |(n, t)| format!("line {n}, \"{t}\""));
        if self.skipped.0 > 0 {
            let (n, which) = (plural(self.skipped.0, "line", "lines"), quote(&self.skipped));
            notes.push(format!("Skipped {n} of {name} without an address{} {which}.", if self.skipped.0 == 1 { ":" } else { ", the first is" }));
        }
        if self.comments > 0 {
            notes.push(format!("Skipped {} in {name}.", plural(self.comments, "comment", "comments")));
        }
        if self.texts.0 > 0 {
            let (n, which) = (plural(self.texts.0, "line", "lines"), quote(&self.texts));
            notes.push(format!("Left out the other text on {n} of {name}{} {which}.", if self.texts.0 == 1 { ":" } else { ", the first is" }));
        }
        if self.next_hops > 0 {
            notes.push(format!("Left out the next hop or source address on {} of {name}.", plural(self.next_hops, "line", "lines")));
        }
        if self.allow && self.deny {
            let advice = if name == "subtract" { "All of them were taken away. Delete the lines that must stay in the result." } else { "All of them were put together. If some are exceptions, move them to subtract." };
            notes.push(format!("Some lines of {name} say allow and others deny, or similar words. {advice}"));
        }
        for v6 in [false, true] {
            let Some(all) = self.entries.iter().find(|e| e.span.v6 == v6 && e.span.is_everything()) else { continue };
            let others = self.entries.iter().filter(|e| e.span.v6 == v6).count() - 1;
            let (this, that) = (version(v6), version(!v6));
            let rest = match others {
                0 => String::new(),
                1 => format!(", so the other {this} entry changes nothing"),
                n => format!(", so the other {} {this} entries change nothing", gizza_ai_number_text::group(&n.to_string())),
            };
            notes.push(format!("{} on line {} of {name} covers every {this} address and no {that} address{rest}.", all.span, all.line));
        }
    }
}

fn version(v6: bool) -> &'static str {
    if v6 {
        "IPv6"
    } else {
        "IPv4"
    }
}

/// The digits of a count from `set::size`.
fn count_digits(n: Option<u128>) -> String {
    n.map_or_else(|| "340282366920938463463374607431768211456".into(), |n| n.to_string())
}

/// a - b, where None is 2^128 and b is not larger than a.
fn difference(a: Option<u128>, b: Option<u128>) -> Option<u128> {
    match (a, b) {
        (None, Some(0)) => None,
        (a, b) => Some(a.unwrap_or(0).wrapping_sub(b.unwrap_or(0))),
    }
}

/// Merges `networks`, takes `subtract` out, and lists the result in `format`.
pub fn calculate(networks: &str, subtract: &str, format: &str, show_supernet: bool) -> Result<Outcome, String> {
    let format = match format.trim().to_ascii_lowercase() {
        f if f.is_empty() => FORMATS[0].into(),
        f if FORMATS.contains(&f.as_str()) => f,
        f => return Err(format!("Unknown format \"{}\". Use one of {}.", clip(&f, 40), FORMATS.join(", "))),
    };
    let mut keep = List::read("networks", networks)?;
    if keep.entries.is_empty() {
        return Err("There is no network in networks. Write one per line, such as 192.168.0.0/24, 10.0.0.5-10.0.0.20 or 2001:db8::/32.".into());
    }
    let mut take = List::read("subtract", subtract)?;

    let spans = keep.spans();
    let all = set::union(spans.clone());
    let taken = set::union(take.spans());
    let result = set::minus(&all, &taken);

    let mut block_counts = [0usize; 2];
    for s in &result {
        set::blocks(*s, |_| block_counts[usize::from(s.v6)] += 1);
    }
    let block_count = block_counts[0] + block_counts[1];
    let sizes = [set::size(&result, false), set::size(&result, true)];
    let mut notes = Vec::new();
    let list = listed(&result, &format, block_count, sizes, &mut notes)?;

    let relations = set::relations(&spans);
    let count = |r: Relation| relations.iter().filter(|x| x.1 == r).count();
    let overlaps = relations
        .iter()
        .take(MAX_DETAILS)
        .map(|&(i, relation, k)| Overlap {
            line: keep.entries[i].line,
            network: spans[i].to_string(),
            relation: match relation {
                Relation::Duplicate => "duplicate",
                Relation::Inside => "inside",
                Relation::Partial => "partial",
            },
            other_line: keep.entries[k].line,
            other: spans[k].to_string(),
        })
        .collect();

    keep.notes("networks", &mut notes);
    take.notes("subtract", &mut notes);
    unused(&take, &all, &mut notes);
    let supernets = if show_supernet { supernets(&result, sizes) } else { Vec::new() };
    let removed = [false, true].map(|v6| difference(set::size(&all, v6), sizes[usize::from(v6)]));
    keep.invalid.append(&mut take.invalid);
    keep.readings.append(&mut take.readings);
    let mut out = Outcome {
        text: String::new(),
        format,
        list,
        entry_count: keep.entries.len(),
        subtract_count: take.entries.len(),
        block_count,
        ipv4_blocks: block_counts[0],
        ipv6_blocks: block_counts[1],
        ipv4_addresses: sizes[0].unwrap_or(0) as u64,
        ipv6_addresses: count_digits(sizes[1]),
        removed_ipv4_addresses: removed[0].unwrap_or(0) as u64,
        removed_ipv6_addresses: count_digits(removed[1]),
        duplicate_count: count(Relation::Duplicate),
        inside_count: count(Relation::Inside),
        partial_count: count(Relation::Partial),
        overlaps,
        invalid_count: keep.invalid_count + take.invalid_count,
        invalid: keep.invalid,
        reading_count: keep.reading_count + take.reading_count,
        readings: keep.readings,
        supernets,
        notes,
    };
    for (what, total, shown) in [
        ("entries that overlap", relations.len(), out.overlaps.len()),
        ("entries that could not be read", out.invalid_count, out.invalid.len()),
        ("remarks on how entries were read", out.reading_count, out.readings.len()),
    ] {
        if total > shown {
            out.notes.push(format!("Of the {} {what}, {shown} are listed.", gizza_ai_number_text::group(&total.to_string())));
        }
    }
    let left = report::LeftOut { texts: keep.texts.0 + take.texts.0, skipped: keep.skipped.0 + take.skipped.0, hops: keep.next_hops + take.next_hops };
    out.text = report::summary(&out, take.invalid_count, result.len(), left);
    Ok(out)
}

fn listed(result: &[Span], format: &str, block_count: usize, sizes: [Option<u128>; 2], notes: &mut Vec<String>) -> Result<Vec<String>, String> {
    let mut list = Vec::new();
    match format {
        "range" => list.extend(result.iter().map(|s| if s.first == s.last { s.start().to_string() } else { format!("{}-{}", s.start(), s.end()) })),
        "addresses" => {
            let total = sizes[1].and_then(|n| n.checked_add(sizes[0]?)).filter(|n| *n <= MAX_ADDRESSES);
            if total.is_none() {
                return Err(format!("The result has too many addresses to list one by one; the limit is {MAX_ADDRESSES}, which is one IPv4 /16. Use the format cidr or range, or enter fewer networks."));
            }
            for s in result {
                list.extend((s.first..=s.last).map(|n| ip::Ip { v6: s.v6, n }.to_string()));
            }
        }
        _ => {
            if block_count > MAX_BLOCKS {
                return Err(format!("The result needs {block_count} CIDR blocks; the limit is {MAX_BLOCKS}. Use the format range, which has no such limit, or split the list."));
            }
            list.reserve(block_count);
            for s in result {
                set::blocks(*s, |b| {
                    list.push(if format == "netmask" && !b.v6 {
                        let mask = !(b.last - b.first) as u32;
                        format!("{} {}", b.start(), std::net::Ipv4Addr::from(mask))
                    } else {
                        b.to_string()
                    })
                });
            }
            if format == "netmask" && result.iter().any(|s| s.v6) {
                notes.push("IPv6 has no netmasks, so the IPv6 blocks are listed with a prefix length.".into());
            }
        }
    }
    Ok(list)
}

/// Entries of subtract that share no address with the networks are often a mistake.
fn unused(take: &List, all: &[Span], notes: &mut Vec<String>) {
    let outside: Vec<&Entry> = take
        .entries
        .iter()
        .filter(|e| {
            let i = all.partition_point(|s| (s.v6, s.last) < (e.span.v6, e.span.first));
            !all.get(i).is_some_and(|s| s.v6 == e.span.v6 && s.first <= e.span.last)
        })
        .collect();
    let Some(first) = outside.first() else { return };
    notes.push(match outside.len() {
        1 => format!("{} on line {} of subtract is not in networks, so it took nothing away.", first.span, first.line),
        n => format!("{} entries of subtract are not in networks and took nothing away. The first is {} on line {}.", gizza_ai_number_text::group(&n.to_string()), first.span, first.line),
    });
}

fn supernets(result: &[Span], sizes: [Option<u128>; 2]) -> Vec<Supernet> {
    let of = |v6: bool| {
        let block = set::supernet(result, v6)?;
        let extra = difference(set::size(&[block], v6), sizes[usize::from(v6)]);
        Some(Supernet { version: version(v6), block: block.to_string(), extra_addresses: count_digits(extra) })
    };
    [false, true].into_iter().filter_map(of).collect()
}
