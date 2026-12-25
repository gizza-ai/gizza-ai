//! Reads the network and the list of subnets. Input with two readings is an error that says how
//! to write it, or gets a note that names the reading.
use std::net::Ipv4Addr;

use crate::{group, size, Need, Request, MAX_CHARS, MAX_HOSTS, MAX_NAME, MAX_SUBNETS};

/// Words after a count that say nothing about its size.
const UNITS: [&str; 13] = [
    "host", "hosts", "device", "devices", "user", "users", "computer", "computers", "pc", "pcs", "client", "clients", "machines",
];
/// Words after which a number is often part of the name: "VLAN 10".
const NUMBERED: [&str; 30] = [
    "vlan", "lan", "wan", "net", "network", "subnet", "segment", "floor", "level", "building", "room", "rack", "row", "site",
    "office", "branch", "link", "zone", "area", "pod", "group", "team", "dept", "department", "lab", "router", "switch", "no", "nr", "number",
];

/// Input for a message: quoted and at most 40 characters.
pub(crate) fn show(text: &str) -> String {
    let short: String = text.chars().take(40).map(|c| if c.is_control() { ' ' } else { c }).collect();
    let more = if text.chars().count() > 40 { "…" } else { "" };
    format!("\"{short}{more}\"")
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

fn has_digit(text: &str) -> bool {
    text.chars().any(char::is_numeric)
}

// ---- Network ----

fn octets(text: &str) -> Option<[u64; 4]> {
    let parts: Vec<u64> = text.split('.').map(|p| (digits(p) && p.len() <= 3).then(|| p.parse().ok()).flatten()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

/// First address and prefix length.
pub(crate) fn network(input: &str, notes: &mut Vec<String>) -> Result<(u64, u8), String> {
    let text = input.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let shown = show(text);
    if text.is_empty() {
        return Err("network is empty. Write the network to split, such as 192.168.1.0/24.".into());
    }
    if text.contains(':') && text.contains(|c: char| c.is_alphabetic() && !c.is_ascii_hexdigit()) {
        return Err(format!("network: {shown} is not a network. Write the network to split here, such as 192.168.1.0/24, and the list of hosts under hosts."));
    }
    if text.contains(':') {
        return Err(format!("network: {shown} looks like IPv6. Only IPv4 is supported, such as 192.168.1.0/24."));
    }
    if text.contains(['-', '–']) {
        return Err(format!("network: {shown} looks like a range. Write one network with its prefix length, such as 192.168.1.0/24."));
    }
    let (ip, length) = match text.split_once('/').or_else(|| text.split_once(char::is_whitespace)) {
        Some((ip, length)) => (ip.trim(), length.trim()),
        None => (text, ""),
    };
    let Some(parts) = octets(ip) else {
        let short = ip.split('.').count() < 4 && ip.split('.').all(digits);
        let hint = if short { "has fewer than four parts. Write all four, such as 10.0.0.0/8" } else { "is not an IPv4 network such as 192.168.1.0/24" };
        return Err(format!("network: {shown} {hint}."));
    };
    if parts.iter().any(|&p| p > 255) {
        return Err(format!("network: {shown} has a part above 255."));
    }
    if ip.split('.').any(|p| p.len() > 1 && p.starts_with('0')) {
        return Err(format!("network: {shown} has a part with a leading zero, which some systems read as octal. Leave out the leading zeros."));
    }
    if length.is_empty() {
        return Err(format!("network: {shown} has no size. Add the prefix length, such as {ip}/24 for 256 addresses."));
    }
    let prefix = prefix_length(length).map_err(|e| format!("network: {shown} {e}"))?;
    let value = parts.iter().fold(0, |sum, p| sum * 256 + p);
    let base = value - value % size(prefix);
    if base != value {
        notes.push(format!("{ip} is not the first address of a /{prefix}, so the network {}/{prefix} that contains it was used.", Ipv4Addr::from(base as u32)));
    }
    Ok((base, prefix))
}

/// "24" or "255.255.255.0".
fn prefix_length(text: &str) -> Result<u8, String> {
    if digits(text) {
        return text.parse().ok().filter(|p| *p <= 32).ok_or_else(|| "has a prefix length above 32.".into());
    }
    let parts = octets(text).filter(|p| p.iter().all(|&o| o <= 255));
    let value = parts.ok_or("needs a prefix length from 0 to 32 or a mask such as 255.255.255.0 after the address.")?.iter().fold(0, |sum, p| sum * 256 + p);
    if value == 0 {
        return Err("has 0.0.0.0 as its mask, which is a /0 as a subnet mask and a /32 as a wildcard mask. Write /0 or /32.".into());
    }
    if value == (1 << 32) - 1 {
        return Err("has 255.255.255.255 as its mask, which is a /32 as a subnet mask and a /0 as a wildcard mask. Write /32 or /0.".into());
    }
    if let Some(p) = (0..=32).find(|&p| (1 << 32) - size(p) == value) {
        return Ok(p);
    }
    Err(match (0..=32).find(|&p| size(p) - 1 == value) {
        Some(p) => format!("has a wildcard mask. Write /{p} instead."),
        None => "has a mask that is not a row of ones followed by zeros, such as 255.255.255.0.".into(),
    })
}

// ---- List of subnets ----

/// One entry of the list.
enum Item {
    Subnets { name: Option<String>, times: usize, need: Need },
    /// No number: a header, or the first column of "Sales, 50".
    Text(String),
}

pub(crate) fn hosts(input: &str, room: u64, notes: &mut Vec<String>) -> Result<Vec<Request>, String> {
    if input.chars().count() > MAX_CHARS {
        return Err(format!("hosts is longer than {} characters.", group(MAX_CHARS as u64)));
    }
    let input = input.replace(['\u{feff}', '\u{200b}'], "");
    let mut lines = input.split(['\n', '\r', ';']).filter(|l| !l.trim().is_empty()).peekable();
    let mut requests: Vec<Request> = Vec::new();
    let mut first = true;
    while let Some(line) = lines.next() {
        if std::mem::take(&mut first) && is_header(line) && lines.peek().is_some() {
            notes.push(format!("The first line, {}, was read as column headings.", show(line.trim())));
            continue;
        }
        let parts = split_commas(line, room, notes)?;
        let last = parts.len() - 1;
        let mut waiting: Option<String> = None;
        for (i, part) in parts.iter().enumerate() {
            if part.trim().is_empty() {
                if i == last && i > 0 {
                    continue; // a comma at the end
                }
                return Err(format!("hosts: {} has nothing between two commas or before the first one. Fill it in or remove the comma.", show(line.trim())));
            }
            let mut items = Vec::new();
            for text in split_and(part.trim()) {
                items.append(&mut read_item(text.trim(), room, notes)?);
            }
            for item in items {
                match item {
                    Item::Text(text) => {
                        if let Some(name) = waiting.replace(text) {
                            return Err(no_count(&name));
                        }
                    }
                    Item::Subnets { name, times, need } => {
                        let name = match (waiting.take(), name) {
                            (Some(before), Some(_)) => return Err(no_count(&before)),
                            (before, name) => before.or(name),
                        };
                        if requests.len() + times > MAX_SUBNETS {
                            return Err(format!("hosts: more than {MAX_SUBNETS} subnets. Plan a part of the network at a time."));
                        }
                        let name = name.map(|n| clean_name(&n)).transpose()?;
                        for n in 1..=times {
                            let name = match &name {
                                Some(name) if times > 1 => format!("{name} {n}"),
                                Some(name) => name.clone(),
                                None => format!("Subnet {}", requests.len() + 1),
                            };
                            requests.push(Request { name, need });
                        }
                    }
                }
            }
        }
        if let Some(name) = waiting {
            return Err(no_count(&name));
        }
    }
    let mut seen = std::collections::HashSet::new();
    if let Some(r) = requests.iter().find(|r| !seen.insert(&r.name)) {
        notes.push(format!("The name {} is used more than once. Each one is a separate subnet.", show(&r.name)));
    }
    if requests.is_empty() {
        return Err("hosts is empty. Write how many hosts each subnet needs, such as \"Sales: 100, Guests: 50\".".into());
    }
    Ok(requests)
}

fn no_count(name: &str) -> String {
    format!("hosts: {} has no host count. Write the name, a colon and the count, such as \"Sales: 50\".", show(name))
}

/// Column headings such as "Name, Hosts".
fn is_header(line: &str) -> bool {
    let words = line.to_lowercase();
    !has_digit(line) && line.contains([',', '\t', ':', '|']) && ["host", "size", "count", "need", "device", "user"].iter().any(|w| words.contains(w))
}

fn clean_name(name: &str) -> Result<String, String> {
    let name = name.trim().trim_matches(['"', '\'', ':']).trim_end_matches([' ', '-', '–', '|']).trim();
    if name.chars().count() > MAX_NAME {
        return Err(format!("hosts: the name {} is longer than {MAX_NAME} characters.", show(name)));
    }
    if name.contains('\t') {
        return Err(format!("hosts: {} has more than two columns. Keep the name and the host count.", show(name)));
    }
    if name.chars().any(char::is_control) {
        return Err(format!("hosts: the name {} contains a control character.", show(name)));
    }
    Ok(name.to_string())
}

/// 1 and 500 could be the parts of 1,500 or of 1 500.
fn joined(a: &str, b: &str) -> Option<u64> {
    ((1..=3).contains(&a.len()) && digits(a) && !a.starts_with('0') && b.len() == 3 && digits(b)).then(|| format!("{a}{b}").parse().ok()).flatten()
}

fn two_readings(text: &str, a: &str, b: &str) -> String {
    format!("hosts: {} could be {a}{b} hosts, or two subnets of {a} and {b}. Write {a}{b}, or \"{a}, {b}\" with a space after the comma.", show(text))
}

/// Splits a line at its commas, except for a comma inside a number after a name ("Sales: 1,500").
fn split_commas(line: &str, room: u64, notes: &mut Vec<String>) -> Result<Vec<String>, String> {
    let mut parts = vec![String::new()];
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        if !c.is_ascii_digit() {
            if c == ',' {
                parts.push(String::new());
            } else if let Some(part) = parts.last_mut() {
                part.push(c);
            }
            rest = rest.get(c.len_utf8()..).unwrap_or("");
            continue;
        }
        // A run of digits and commas without spaces, such as 500,200,50.
        let length = rest.find(|c: char| !c.is_ascii_digit() && c != ',').unwrap_or(rest.len());
        let run = rest.get(..length).unwrap_or("").trim_end_matches(',');
        rest = rest.get(run.len()..).unwrap_or("");
        let groups: Vec<&str> = run.split(',').collect();
        let before = parts.last().cloned().unwrap_or_default();
        let pair = groups.windows(2).filter_map(|w| joined(w[0], w[1]).map(|n| (n, w[0], w[1]))).min();
        if let (Some((smallest, a, b)), false) = (pair, before.ends_with('/')) {
            let named = before.trim_end_matches(' ').ends_with([':', '=', '\t']) && !before.trim_matches([' ', ':', '=', '\t']).is_empty();
            let whole = joined(groups[0], groups[1]).is_some() && groups.iter().skip(1).all(|g| g.len() == 3);
            let number = groups.concat();
            let alone = rest.trim_start().is_empty() || rest.trim_start().starts_with(',');
            if named && whole && alone {
                // Never split silently: "Sales: 2,049" as 2 and 49 would seem to fit where 2049 does not.
                if number.len() > 10 || !number.parse().is_ok_and(|n: u64| n <= room) {
                    return Err(format!("hosts: {} could be {number} hosts, which do not fit into the network, or {} subnets. Write {number}, or put a space after each comma.", show(run), groups.len()));
                }
                notes.push(format!("{run} was read as {number} hosts."));
                parts.last_mut().into_iter().for_each(|p| p.push_str(&number));
                continue;
            }
            let fits = |g: &&str| g.len() <= 10 && g.parse().is_ok_and(|n: u64| n <= room);
            if smallest <= room || !groups.iter().all(fits) {
                return Err(two_readings(run, a, b));
            }
            notes.push(format!("{run} was read as {} subnets, because {a}{b} hosts would not fit into the network.", groups.len()));
        }
        for (i, group) in groups.iter().enumerate() {
            if i > 0 {
                parts.push(String::new());
            }
            parts.last_mut().into_iter().for_each(|p| p.push_str(group));
        }
    }
    Ok(parts)
}

/// "50 and 20" or "Sales: 50 and HR: 20", but not "R and D: 50".
fn split_and(text: &str) -> Vec<&str> {
    let colon = text.contains(':');
    let (mut parts, mut start) = (Vec::new(), 0);
    for (at, and) in text.match_indices(" and ") {
        let left = text.get(start..at).unwrap_or("");
        let counted = left.split_whitespace().last().is_some_and(|w| digits(w) || digits(w.trim_start_matches('/')) || UNITS.contains(&w));
        if counted && colon == left.contains(':') {
            parts.push(left);
            start = at + and.len();
        }
    }
    parts.push(text.get(start..).unwrap_or(""));
    parts
}

fn read_item(item: &str, room: u64, notes: &mut Vec<String>) -> Result<Vec<Item>, String> {
    let mut text = item;
    for prefix in ["- ", "* ", "• ", "– ", "and ", "& "] {
        text = text.strip_prefix(prefix).unwrap_or(text).trim_start();
    }
    text = text.strip_suffix('.').unwrap_or(text).trim_end();
    if !has_digit(text) {
        return Ok(vec![Item::Text(text.to_string())]);
    }

    if let Some(at) = text.rfind([':', '=', '\t']) {
        let (left, right) = (text.get(..at).unwrap_or("").trim(), text.get(at + 1..).unwrap_or("").trim());
        // "50: Sales" as well as "Sales: 50".
        let (name, value) = if !has_digit(right) && !right.is_empty() { (right, left) } else { (left, right) };
        if value.is_empty() {
            return Err(no_count(text));
        }
        if name.is_empty() {
            return Err(format!("hosts: {} has no name before the \":\". Write only the count, or a name in front.", show(text)));
        }
        let (times, need) = read_value(value, notes)?.ok_or_else(|| not_a_count(value))?;
        if name.split_whitespace().any(|w| is_times(w) && digits(w.trim_matches(['x', 'X', '×', '*']))) {
            return Err(format!("hosts: {} has the number of subnets in the name. Write it before the count, such as \"WAN: 3x 2\" for three subnets of 2 hosts.", show(text)));
        }
        // "Sales: 50 HR: 20"; "10:30: 5" is refused as well.
        if name.rfind([':', '=']).is_some_and(|at| has_digit(name.get(at..).unwrap_or(""))) {
            return Err(format!("hosts: {} looks like more than one subnet. Put a comma or a new line between them.", show(text)));
        }
        let lower = name.to_lowercase();
        let words: Vec<&str> = lower.split_whitespace().collect();
        let plural = words.last().and_then(|w| w.strip_suffix('s')).is_some_and(|w| NUMBERED.contains(&w));
        let number = |i: usize| digits(words[i]) && (i == 0 || !NUMBERED.contains(&words[i - 1]));
        if times == 1 && (plural || (0..words.len()).any(number)) {
            notes.push(format!("{} was read as one subnet with the name {}. Several subnets are written like \"WAN: 3x 2\".", show(text), show(name)));
        }
        return Ok(vec![Item::Subnets { name: Some(name.to_string()), times, need }]);
    }

    let words: Vec<&str> = text.split_whitespace().collect();
    // Only numbers: a list with spaces, "100 50 25".
    if words.len() > 1 && words.iter().all(|w| digits(w.strip_prefix('/').unwrap_or(w))) {
        for pair in words.windows(2) {
            if joined(pair[0], pair[1]).is_some_and(|n| n <= room) {
                return Err(two_readings(text, pair[0], pair[1]));
            }
        }
        notes.push(format!("{} was read as {} subnets.", show(text), words.len()));
        let mut items = Vec::new();
        for word in words {
            let (times, need) = read_value(word, notes)?.ok_or_else(|| not_a_count(word))?;
            items.push(Item::Subnets { name: None, times, need });
        }
        return Ok(items);
    }

    if text.chars().count() > 3 * MAX_NAME {
        return Err(format!("hosts: {} is too long for one subnet. Put each subnet on its own line, such as \"Sales: 50\".", show(text)));
    }
    // The count at the end ("Sales 50 hosts") or at the start ("50 hosts Sales").
    let ends = (0..words.len()).map(|i| (words[i..].join(" "), &words[..i]));
    let starts = (1..words.len()).rev().map(|i| (words[..i].join(" "), &words[i..]));
    for (at_end, (value, name)) in ends.map(|e| (true, e)).chain(starts.map(|s| (false, s))) {
        let mut found = Vec::new();
        let Some((times, need)) = read_value(&value, &mut found)? else { continue };
        if name.iter().any(|w| digits(w) || is_times(w)) {
            return Err(format!("hosts: {} has more than one number. Write the name, a colon and the host count, such as \"VLAN 10: 50\", or \"3x 50\" for three subnets of 50 hosts.", show(text)));
        }
        let numbered = name.last().is_some_and(|w| NUMBERED.contains(&w.to_lowercase().trim_matches(['.', '#'])) || w.ends_with('#'));
        if at_end && numbered && matches!(need, Need::Hosts(_)) {
            let name = name.join(" ");
            return Err(format!("hosts: in {}, {value} could be part of the name or the host count. Write \"{name}: {value}\" for the count, or \"{name} {value}: 50\".", show(text)));
        }
        let last = name.last().map(|w| w.to_lowercase()).unwrap_or_default();
        let kind = last.strip_suffix('s').unwrap_or(&last);
        if !at_end && NUMBERED.contains(&kind) && (kind != last || name.len() == 1) {
            return Err(format!("hosts: {} could be a number of subnets or of hosts. Write \"{}: 50\" for one subnet of 50 hosts, or \"3x 50\" for three.", show(text), name.join(" ")));
        }
        notes.append(&mut found);
        let name = (!name.is_empty()).then(|| name.join(" ")).map(|n| n.strip_prefix("for ").map(String::from).unwrap_or(n));
        return Ok(vec![Item::Subnets { name, times, need }]);
    }
    // No count. "Floor2" may be a name with the count after the next comma; "1k" or "-5" is not.
    match words.iter().find(|w| is_number_like(w)) {
        Some(word) => Err(not_a_count(word)),
        None => Ok(vec![Item::Text(text.to_string())]),
    }
}

/// "3x", "x3" or "3x50".
fn is_times(word: &str) -> bool {
    let mut parts = word.split(['x', 'X', '×', '*']);
    let (a, b, more) = (parts.next().unwrap_or(""), parts.next(), parts.next());
    more.is_none() && b.is_some_and(|b| (digits(a) && (b.is_empty() || digits(b))) || (a.is_empty() && digits(b)))
}

/// Starts like a number and has no other letters than k or m: "1.500", "-5", "50+", "1k".
fn is_number_like(word: &str) -> bool {
    let body = word.trim_start_matches(['-', '−', '+', '~', '≈', '<', '>', '=', '≤', '≥', '(', '/', '#']);
    body.starts_with(char::is_numeric) && body.chars().all(|c| c.is_numeric() || ".,'’_-–−+/%()kKmMx×X*".contains(c))
}

fn not_a_count(value: &str) -> String {
    let shown = show(value);
    let lower = value.trim().to_lowercase();
    let number = lower.trim_end_matches(char::is_alphabetic);
    if value.contains('/') && value.contains('.') {
        return format!("hosts: {shown} is an address. Subnets are placed automatically; ask for a size only, such as /26.");
    }
    if value.starts_with(['-', '−']) {
        return format!("hosts: {shown} is negative. A subnet needs at least 1 host.");
    }
    if lower.ends_with(['k', 'm']) && has_digit(number) {
        return format!("hosts: {shown} is not clear, because k can be 1000 or 1024. Write the number in full.");
    }
    format!("hosts: {shown} is not a host count. Write a whole number without separators, such as 1500, or a prefix length such as /26.")
}

/// "50", "50 hosts", "/26", "3x 50" or "3 x /26". None if it is something else; an error if it is
/// a count that cannot be used.
fn read_value(value: &str, notes: &mut Vec<String>) -> Result<Option<(usize, Need)>, String> {
    let lower = value.trim().to_lowercase();
    let mut words: Vec<&str> = lower.split_whitespace().collect();
    if words.len() > 1 && words.last() == Some(&"each") {
        words.pop();
    }
    if let [.., number, "ip" | "ips" | "address" | "addresses"] = words[..] {
        if let (true, Ok(n)) = (digits(number), number.parse::<u64>()) {
            let whole = (2..=32).find(|&p| size(p) == n);
            let or = whole.map(|p| format!(" or \"/{p}\"")).unwrap_or_default();
            return Err(format!("hosts: {} could include the network and broadcast address or not. Write \"{n} hosts\" for {n} usable addresses{}.", show(value), if or.is_empty() { ", or a prefix length such as /26 for the whole subnet".into() } else { format!(",{or} for {n} in all") }));
        }
    }
    if words.len() > 1 && words.last().is_some_and(|w| UNITS.contains(w)) {
        words.pop();
        if words.len() > 1 && words.last() == Some(&"usable") {
            words.pop();
        }
    }
    let text = words.join(" ");
    let (times, need) = match text.split_once(['x', '×', '*']) {
        Some((times, need)) => (Some(times.trim()), need.trim()),
        None => (None, text.as_str()),
    };
    if times.is_some_and(|t| !digits(t)) {
        return Ok(None);
    }
    let parsed = if let Some(length) = need.strip_prefix('/') {
        if !digits(length) {
            return Ok(None);
        }
        let length = length.parse().ok().filter(|l| *l <= 32).ok_or_else(|| format!("hosts: {} is not a prefix length from /0 to /32.", show(need)))?;
        Need::Prefix(length)
    } else if digits(need) {
        let count: u64 = need.parse().unwrap_or(u64::MAX);
        if count == 0 {
            return Err(format!("hosts: {} asks for 0 hosts. A subnet needs at least 1; leave it out if it is not needed.", show(value)));
        }
        if count > MAX_HOSTS {
            return Err(format!("hosts: {} is more than all of IPv4 has ({} hosts).", show(value), group(MAX_HOSTS)));
        }
        Need::Hosts(count)
    } else {
        return Ok(None);
    };
    let Some(times) = times else { return Ok(Some((1, parsed))) };
    let times: usize = times.parse().unwrap_or(usize::MAX);
    if times == 0 {
        return Err(format!("hosts: {} asks for 0 subnets. Leave it out if it is not needed.", show(value)));
    }
    if times > MAX_SUBNETS {
        return Err(format!("hosts: {} asks for more than {MAX_SUBNETS} subnets.", show(value)));
    }
    if let Need::Hosts(h) = parsed {
        notes.push(format!("{} was read as {times} subnets of {} {}.", show(value), group(h), if h == 1 { "host" } else { "hosts" }));
    }
    Ok(Some((times, parsed)))
}
