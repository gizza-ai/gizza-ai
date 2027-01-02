//! The text: a few sentences for agents, and the details for the page.

use crate::{plural, Outcome, Remark};
use gizza_ai_number_text::group;

/// `256 IPv4 addresses and 65,536 IPv6 addresses`
fn addresses(v4: u64, v6: &str) -> String {
    let one = |n: &str, family: &str| {
        let power = n.parse::<u128>().ok().filter(|n| n.is_power_of_two()).map(u128::ilog2).or((n.len() == 39 && n.starts_with("340282366920938463463374607431768211456")).then_some(128));
        let power = power.filter(|p| *p > 32).map_or(String::new(), |p| format!(" (2^{p})"));
        format!("{}{power} {family} address{}", group(n), if n == "1" { "" } else { "es" })
    };
    match (v4, v6) {
        (_, "0") => one(&v4.to_string(), "IPv4"),
        (0, _) => one(v6, "IPv6"),
        _ => format!("{} and {}", one(&v4.to_string(), "IPv4"), one(v6, "IPv6")),
    }
}

/// Numbers of lines on which something was not used, in both lists.
pub struct LeftOut {
    pub texts: usize,
    pub skipped: usize,
    pub hops: usize,
}

pub fn summary(o: &Outcome, subtract_invalid: usize, ranges: usize, left: LeftOut) -> String {
    let mut from = plural(o.entry_count, "entry", "entries");
    if o.subtract_count > 0 {
        from.push_str(&format!(" minus {}", plural(o.subtract_count, "entry", "entries")));
    }
    let covers = addresses(o.ipv4_addresses, &o.ipv6_addresses);
    let blocks = plural(o.block_count, "CIDR block", "CIDR blocks");
    let mut s = if o.block_count == 0 {
        format!("{from}: nothing is left.")
    } else {
        match o.format.as_str() {
            "range" => format!("{from} became {}, which would be {blocks}, with {covers}.", plural(ranges, "range", "ranges")),
            _ => format!("{from} became {blocks} with {covers}."),
        }
    };
    if o.subtract_count > 0 {
        let removed = addresses(o.removed_ipv4_addresses, &o.removed_ipv6_addresses);
        s.push_str(&if o.removed_ipv4_addresses == 0 && o.removed_ipv6_addresses == "0" { " Nothing was taken away.".into() } else { format!(" Taken away: {removed}.") });
    }
    let kinds: Vec<String> = [
        (o.duplicate_count, "duplicate", "duplicates"),
        (o.inside_count, "entry inside another", "entries inside another"),
        (o.partial_count, "partial overlap", "partial overlaps"),
    ]
    .into_iter()
    .filter(|k| k.0 > 0)
    .map(|(n, one, many)| plural(n, one, many))
    .collect();
    if !kinds.is_empty() {
        s.push_str(&format!(" Found {}.", kinds.join(", ")));
    }
    let wrong = o.invalid_count - subtract_invalid;
    if wrong > 0 {
        s.push_str(&format!(" {} could not be read and {} missing from the result.", plural(wrong, "entry", "entries"), if wrong == 1 { "is" } else { "are" }));
    }
    if subtract_invalid > 0 {
        s.push_str(&format!(" {} of subtract could not be read and {} not taken away.", plural(subtract_invalid, "entry", "entries"), if subtract_invalid == 1 { "was" } else { "were" }));
    }
    if o.reading_count > 0 {
        s.push_str(&format!(" Check {} on how entries were read.", plural(o.reading_count, "remark", "remarks")));
    }
    let lines: Vec<String> = [(left.texts, "other text"), (left.hops, "a next hop or source address")]
        .into_iter()
        .filter(|k| k.0 > 0)
        .map(|(n, what)| format!("{what} on {}", plural(n, "line", "lines")))
        .collect();
    if !lines.is_empty() {
        s.push_str(&format!(" Left out {}.", lines.join(" and ")));
    }
    if left.skipped > 0 {
        s.push_str(&format!(" Skipped {} without an address.", plural(left.skipped, "line", "lines")));
    }
    s
}

impl Outcome {
    /// Everything except the list itself, as plain text.
    pub fn details(&self) -> String {
        let mut parts = Vec::new();
        for s in &self.supernets {
            parts.push(format!(
                "One loose {} block around everything (not part of the result)\n{}: {}",
                s.version,
                s.block,
                match s.extra_addresses.as_str() {
                    "0" => "exactly the same addresses".into(),
                    "1" => "also covers 1 address that is not in the result".into(),
                    n => format!("also covers {} addresses that are not in the result", group(n)),
                }
            ));
        }
        remarks("Not read", &self.invalid, &mut parts);
        remarks("How entries were read", &self.readings, &mut parts);
        if !self.overlaps.is_empty() {
            let lines: Vec<String> = self
                .overlaps
                .iter()
                .map(|o| {
                    let verb = match o.relation {
                        "duplicate" => "is the same as",
                        "inside" => "is inside",
                        _ => "partly overlaps",
                    };
                    format!("Line {}: {} {verb} {} on line {}", o.line, o.network, o.other, o.other_line)
                })
                .collect();
            parts.push(format!("Duplicates and overlaps\n{}", lines.join("\n")));
        }
        if !self.notes.is_empty() {
            parts.push(format!("Notes\n{}", self.notes.join("\n")));
        }
        parts.join("\n\n")
    }
}

fn remarks(title: &str, list: &[Remark], parts: &mut Vec<String>) {
    if !list.is_empty() {
        let lines: Vec<String> = list.iter().map(|r| format!("{} {}, \"{}\": {}", if r.list == "subtract" { "Subtract, line" } else { "Line" }, r.line, r.input, r.message)).collect();
        parts.push(format!("{title}\n{}", lines.join("\n")));
    }
}
