//! One entry from its words: an address, block, address with mask, or range.

use crate::ip::{address, bits, clip, digits, is_hex, mask, mask_prefix, prefix, v4, Ip, Mask, Span};
use crate::words::Word;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Form {
    /// An address without a prefix length.
    Bare,
    Block,
    /// An address and a mask with a space between them.
    SpacedMask,
    Range,
}

pub struct Entry {
    pub form: Form,
    pub value: Result<Span, String>,
    /// How it was read, where that is not obvious.
    pub remarks: Vec<String>,
    /// It was written with a port.
    pub port: bool,
    /// A range written with the word "to".
    pub to_word: bool,
    /// The words it uses.
    pub from: usize,
    pub to: usize,
}

/// True if the word is meant as an address, network or range, right or wrong.
pub fn looks_like_entry(w: &str) -> bool {
    let w = w.trim_start_matches(['[', '-', '!', '~', '?']);
    let url = w.split_once("://").map(|(_, rest)| rest);
    let has_v4 = |s: &str| s.split(|c: char| !c.is_ascii_digit() && c != '.').any(|p| p.split('.').filter(|n| !n.is_empty()).count() >= 4);
    if let Some(rest) = url {
        return rest.starts_with('[') || has_v4(rest.split('/').next().unwrap_or(""));
    }
    if has_v4(w) {
        return true;
    }
    let head = w.split(['/', '-', '%', ']']).next().unwrap_or("");
    v4_like(head, w) || v6_like(head)
}

fn v4_like(head: &str, whole: &str) -> bool {
    let parts: Vec<&str> = head.split(':').next().unwrap_or("").split('.').collect();
    let numeric = parts.iter().filter(|p| digits(p)).count();
    if parts.len() == 4 {
        // Also with a typing error, such as 1O.0.0.9 or 10.0.0.*
        let stars = parts.iter().filter(|p| **p == "*").count();
        return numeric > 0 && numeric + stars >= 2 && parts.iter().all(|p| p.chars().count() <= 4 && p.chars().all(|c| c.is_alphanumeric() || c == '*'));
    }
    if !parts.iter().all(|p| p.is_empty() || *p == "*" || digits(p)) || numeric == 0 {
        return false;
    }
    let date = parts.len() == 3 && parts[2].len() == 4;
    (parts.len() > 2 && !date) || (parts.len() > 1 && (whole.contains('/') || whole.contains('*')))
}

fn v6_like(head: &str) -> bool {
    let groups: Vec<&str> = head.split(':').collect();
    if groups.len() < 3 || !groups[0].chars().all(|c| c.is_ascii_hexdigit()) {
        return false;
    }
    let short = groups.iter().all(|g| g.contains('.') || (g.len() <= 5 && g.chars().all(|c| c.is_ascii_alphanumeric())));
    // 12:30:45 is a time, aa:bb:cc:dd:ee:ff a hardware address.
    short && (head.contains("::") || groups.len() > 6 || groups.iter().any(|g| g.len() > 2))
}

/// `10/8`, which some programs read as 10.0.0.0/8 and others as 0.0.0.10/8.
pub fn short_form(w: &str) -> Option<String> {
    let (a, p) = w.split_once('/')?;
    let parts: Vec<&str> = a.split('.').collect();
    if parts.len() > 3 || !parts.iter().all(|s| digits(s) && s.len() <= 3) || !digits(p) || p.len() > 2 {
        return None;
    }
    let mut full = parts;
    full.resize(4, "0");
    Some(format!("an IPv4 address has 4 numbers. Write all of them, such as {}/{p}", full.join(".")))
}

/// What was attached to an address.
struct Host<'a> {
    ip: Ip,
    suffix: Option<&'a str>,
    port: bool,
}

/// `10.0.0.1/8`, `10.0.0.1:80`, `[::1]:443`, `fe80::1%eth0/64`.
fn host<'a>(w: &'a str, remarks: &mut Vec<String>) -> Result<Host<'a>, String> {
    let (mut text, mut port) = (w, None);
    let mut suffix = None;
    if let Some(inner) = w.strip_prefix('[') {
        let (inside, after) = inner.split_once(']').ok_or("the bracket [ is not closed")?;
        text = inside;
        if let Some(p) = after.strip_prefix(':') {
            port = Some(p);
        } else if let Some(s) = after.strip_prefix('/') {
            suffix = Some(s);
        } else if !after.is_empty() {
            return Err(format!("there is unexpected text \"{}\" after the bracket", clip(after, 30)));
        }
    }
    if let Some((a, s)) = text.split_once('/') {
        if suffix.is_some() || port.is_some() {
            return Err("a prefix length cannot be combined with a second one or with a port".into());
        }
        (text, suffix) = (a, Some(s));
    }
    if let Some((a, p)) = text.split_once(':').filter(|(_, p)| !p.contains(':')) {
        (text, port) = (a, Some(p));
    }
    if let Some((a, zone)) = text.split_once('%') {
        if !a.contains(':') {
            return Err("a zone such as %eth0 is only possible on an IPv6 address".into());
        }
        remarks.push(format!("the zone %{} was left out", clip(zone, 30)));
        text = a;
    }
    let ip = address(text)?;
    if let Some(p) = port {
        if !digits(p) || p.parse::<u32>().map_or(true, |p| p > 65_535) {
            return Err(format!("\"{}\" after the colon is not a port from 0 to 65535", clip(p, 20)));
        }
        if suffix.is_some() {
            return Err("an address has a port or a prefix length, not both".into());
        }
        remarks.push(format!("the port {p} was left out"));
    }
    Ok(Host { ip, suffix, port: port.is_some() })
}

/// 10.0.0.* and 10.0.*.*
fn stars(w: &str) -> Option<Result<(Span, String), String>> {
    if !w.contains('*') {
        return None;
    }
    let parts: Vec<&str> = w.split('.').collect();
    let fixed = parts.iter().take_while(|p| **p != "*").count();
    if parts.len() != 4 || fixed == 0 || parts[fixed..].iter().any(|p| *p != "*") {
        return Some(Err("* can only stand for whole numbers at the end of an IPv4 address with 4 parts, such as 10.0.0.*".into()));
    }
    Some(v4(&w.replace('*', "0")).map(|n| {
        let span = Span::block(Ip { v6: false, n: n.into() }, fixed as u32 * 8);
        (span, format!("{w} was read as {span}"))
    }))
}

fn block(w: &str, remarks: &mut Vec<String>) -> Result<(Form, Span, bool), String> {
    if w.contains("://") {
        return Err("this is a web address. Write only the IP address in it".into());
    }
    if let Some(r) = stars(w) {
        let (span, remark) = r?;
        remarks.push(remark);
        return Ok((Form::Block, span, false));
    }
    if let Some(hint) = short_form(w) {
        return Err(hint);
    }
    let h = host(w, remarks).map_err(|e| attached(w).unwrap_or(e))?;
    let Some(s) = h.suffix else { return Ok((Form::Bare, Span::block(h.ip, bits(h.ip.v6)), h.port)) };
    let p = if !h.ip.v6 && (s.contains('.') || is_hex(s)) {
        let (p, remark) = mask_prefix(h.ip, s)?;
        remarks.extend(remark);
        p
    } else {
        prefix(s, h.ip.v6)?
    };
    Ok((Form::Block, network(h.ip, p, remarks), false))
}

/// For text that touches an address, such as n10.0.0.1 or user@10.0.0.1.
fn attached(w: &str) -> Option<String> {
    let start = w.find(|c: char| c.is_ascii_digit())?;
    let rest = &w[start..];
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(rest.len());
    let inner = &rest[..end];
    (start > 0 && !w.starts_with('[') && v4(inner).is_ok()).then(|| format!("there is other text directly before {inner}. Correct it if it belongs to the address, otherwise put a space between them"))
}

fn network(ip: Ip, p: u32, remarks: &mut Vec<String>) -> Span {
    let span = Span::block(ip, p);
    if span.first != ip.n {
        remarks.push(format!("{ip}/{p} has host bits set and was read as the network {span}"));
    }
    span
}

const RANGE_ENDS: &str = "the start and the end of a range are single addresses without a prefix length, such as 10.0.0.5-10.0.0.20";

/// Behind the one colon of an IPv4 address, or behind the bracket of an IPv6 address.
fn port_of(w: &str) -> Option<&str> {
    match w.split_once("]:") {
        Some((_, p)) => Some(p),
        None => w.split_once(':').map(|(_, p)| p).filter(|p| !p.contains(':') && !w.starts_with('[')),
    }
}

/// `10.0.0.1:80-90` is one address with several ports.
fn ports(a: &str, b: &str, remarks: &mut Vec<String>) -> Result<Span, String> {
    let from = port_of(a).unwrap_or("");
    let number = |p: &str| p.parse::<u32>().ok().filter(|n| digits(p) && *n <= 65_535);
    let mut unused = Vec::new();
    let h = host(a, &mut unused)?;
    match (number(from), number(b)) {
        (Some(x), Some(y)) if x <= y => remarks.push(format!("the ports {from}-{b} were left out")),
        _ => return Err(format!("\"{}-{}\" after the colon is not a range of ports from 0 to 65535", clip(from, 20), clip(b, 20))),
    }
    Ok(Span::block(h.ip, bits(h.ip.v6)))
}

fn range(a: &str, b: &str, spaced: bool, to_word: bool, remarks: &mut Vec<String>) -> Result<Span, String> {
    let mut end = |s: &str| {
        let h = host(s, remarks)?;
        if h.suffix.is_some() {
            return Err(RANGE_ENDS.to_string());
        }
        Ok(h.ip)
    };
    if let Some((_, p)) = a.split_once('/').filter(|_| !spaced && digits(b)) {
        let max = if a.contains(':') { 128 } else { 32 };
        return Err(format!("/{}-{} is not a prefix length, which is one number from 0 to {max}", clip(p, 20), clip(b, 20)));
    }
    if b.contains('/') || a.contains('/') {
        return Err(RANGE_ENDS.into());
    }
    if port_of(a).is_some() || to_word && port_of(b).is_some() {
        return Err("two addresses with ports are two ends of a connection or a range. For all addresses between them write the range without ports, such as 10.0.0.5-10.0.0.20; otherwise put each address on its own line".into());
    }
    let first = end(a).map_err(|e| format!("the start of the range is wrong: {e}"))?;
    let last = if digits(b) {
        if first.v6 {
            return Err("write the end of an IPv6 range in full, such as 2001:db8::1-2001:db8::5".into());
        }
        if b.len() > 1 && b.starts_with('0') {
            return Err("the end of the range has a leading zero. Write it without".into());
        }
        let n: u128 = b.parse().ok().filter(|n| *n < 256).ok_or("the end of a short range is a number from 0 to 255, such as 10.0.0.5-20")?;
        let last = Ip { v6: false, n: first.n & !255 | n };
        let other = if n <= 32 { format!(". If {b} is a prefix length, write {first}/{b}") } else { String::new() };
        remarks.push(format!("{first}{}{b} was read as the range {first}-{last}{other}", if spaced { " - " } else { "-" }));
        last
    } else {
        end(b).map_err(|e| format!("the end of the range is wrong: {e}"))?
    };
    if first.v6 != last.v6 {
        return Err("the range starts with one IP version and ends with the other".into());
    }
    if last < first {
        return Err(format!("the end of the range is before its start. If you mean {last}-{first}, write that"));
    }
    Ok(Span { v6: first.v6, first: first.n, last: last.n })
}

/// The word that says that a mask or prefix length follows, and that value.
struct Size<'a> {
    key: &'a str,
    value: Option<&'a str>,
    /// The word behind it.
    to: usize,
}

/// `netmask 255.0.0.0`, `"netmask": "255.0.0.0"`, `netmask:0xff000000`, `subnet mask 8`, `prefixlen 64`
fn size_at(words: &[Word], i: usize) -> Option<Size<'_>> {
    const KEYS: [&str; 10] = ["netmask", "mask", "wildcard", "subnetmask", "subnet-mask", "subnet_mask", "prefixlen", "prefix", "prefix-length", "prefix_length"];
    let is_key = |w: &str| KEYS.iter().any(|k| w.eq_ignore_ascii_case(k));
    let w = words.get(i)?.text.as_str();
    if w.eq_ignore_ascii_case("subnet") && next(words, i + 1).is_some_and(|n| n.trim_end_matches(':').eq_ignore_ascii_case("mask")) {
        return size_at(words, i + 1);
    }
    let (key, glued) = w.split_once(':').unwrap_or((w, ""));
    if !is_key(key) {
        return None;
    }
    if !glued.is_empty() {
        return Some(Size { key, value: Some(glued), to: i + 1 });
    }
    let at = if next(words, i + 1) == Some(":") { i + 2 } else { i + 1 };
    let value = next(words, at);
    Some(Size { key, value, to: if value.is_some() { at + 1 } else { at } })
}

/// The key of a mask or prefix length at word `i`, if its value is one.
pub fn size_key(words: &[Word], i: usize) -> Option<&str> {
    size_at(words, i).filter(|s| s.value.is_some_and(|v| is_hex(v) || digits(v.trim_start_matches('/')))).map(|s| s.key)
}

/// A word that belongs to the one before it: not behind a comma or an arrow.
fn next(words: &[Word], i: usize) -> Option<&str> {
    words.get(i).filter(|w| !w.comma && !w.arrow).map(|w| w.text.as_str())
}

/// A number that may be a part of the entry before it, such as `5` or `5-7`.
fn small(w: &str) -> bool {
    let one = |n: &str| digits(n) && n.parse::<u32>().is_ok_and(|n| n < 256);
    one(w) || w.split_once('-').is_some_and(|(a, b)| one(a) && one(b))
}

/// Refuses an entry with a loose number behind it: `10.0.0.0 24`, `10.0.0.0/2 4`, `10.0.0.1-3,5`.
fn loose_number(words: &[Word], e: &mut Entry, span: Span) -> Result<(), String> {
    let Some(w) = words.get(e.to).filter(|w| !e.port && small(&w.text)) else { return Ok(()) };
    let before = words[e.to - 1].text.as_str();
    let n = w.text.as_str();
    let length = n.parse::<u32>().is_ok_and(|n| n <= bits(span.v6));
    let short_range = e.form == Form::Range && before.rsplit('-').next().is_some_and(digits);
    // A number in brackets or in the next column is a remark, except where it continues the addresses.
    let refused = match e.form {
        Form::Bare if w.opens || span.v6 => length,
        Form::Bare => true,
        _ if w.opens => false,
        _ => !w.comma || short_range,
    };
    if !refused {
        return Ok(());
    }
    e.to += 1;
    let mut advice = Vec::new();
    if e.form == Form::Bare && length {
        advice.push(format!("For a prefix length write {}/{n}", span.start()));
    }
    let joined = format!("{before}{n}");
    if e.form == Form::Block && before.split_once('/').is_some_and(|(_, p)| digits(p) && prefix(&joined[before.len() - p.len()..], span.v6).is_ok()) {
        advice.push(format!("If it belongs to the prefix length, write {joined}"));
    }
    if !span.v6 && (short_range || e.form == Form::Bare) {
        let first = Ip { v6: false, n: span.first & !255 }.to_string();
        advice.push(format!("For more addresses write them in full, such as {}{n}", first.trim_end_matches('0')));
    }
    advice.push(if advice.is_empty() { "Remove it, or correct the entry".into() } else { "Otherwise remove the number".into() });
    let (what, is) = if digits(n) { ("number", "is") } else { ("numbers", "are") };
    Err(format!("the {what} {n} behind {} {is} unclear. {}", clip(before, 60), advice.join(". ")))
}

/// Reads the entry that starts at word `i`, which looks like one.
pub fn read(words: &[Word], i: usize, subtract: bool) -> Entry {
    let mut e = Entry { form: Form::Block, value: Err(String::new()), remarks: Vec::new(), port: false, to_word: false, from: i, to: i + 1 };
    let result = parts(words, i, subtract, &mut e).and_then(|s| loose_number(words, &mut e, s).map(|()| s));
    e.value = result.and_then(|s| {
        if s.v6 && s.first >> 32 == 0xffff && s.last >> 32 == 0xffff {
            let v4 = Span { v6: false, first: s.first & 0xffff_ffff, last: s.last & 0xffff_ffff };
            e.remarks.push(format!("this is the IPv6 form of {v4}. It stays IPv6 and is not merged with IPv4; for IPv4 write {v4}"));
        }
        Ok(s)
    });
    e
}

fn parts(words: &[Word], i: usize, subtract: bool, e: &mut Entry) -> Result<Span, String> {
    let mut w = words[i].text.clone();
    if let Some(rest) = w.strip_prefix('!') {
        let rest = clip(rest, 60);
        return Err(if subtract { format!("! before an address means \"not\", but everything in subtract is taken away. Write {rest} without the !, or delete the entry to keep those addresses") } else { format!("! before an address means \"not\". Put {rest} in subtract, without the !") });
    }
    if let Some(rest) = w.strip_prefix('-') {
        let rest = clip(rest, 60);
        return Err(if subtract { format!("the - directly before the address can be a list mark or a minus. Write {rest} without it") } else { format!("the - directly before the address can be a list mark or a minus. Write {rest} without it, or put it in subtract") });
    }
    let (dash, end_like) = ("-", |s: &str| looks_like_entry(s) || (digits(s) && s.len() <= 3));
    let is_to = |s: &str| ["to", "through", "thru"].iter().any(|k| s.eq_ignore_ascii_case(k));
    if let (Some(d), Some(n)) = (next(words, i + 1), next(words, i + 2)) {
        if is_to(d) && small(n) && !w.contains(['/', '-', ':']) {
            e.to = i + 3;
            return Err(format!("{} {d} {n} is unclear. For a range write {}-{n}; otherwise remove \"{d} {n}\"", clip(&w, 60), clip(&w, 60)));
        }
    }
    // Ranges: a-b, a - b, a- b, a -b, a to b. In 10.0.0.0/-1 the - is a sign.
    let found = if w.ends_with('/') {
        None
    } else if let Some((a, b)) = w.split_once('-').filter(|(a, b)| !a.ends_with('/') && (!a.contains('%') || looks_like_entry(b))).filter(|_| !w.contains("://")) {
        if b.is_empty() {
            match next(words, i + 1).filter(|n| end_like(n)) {
                Some(n) => Some((a.to_string(), n.to_string(), i + 2, true)),
                None => return Err("the range has no end. Write both addresses, such as 10.0.0.5-10.0.0.20".into()),
            }
        } else {
            Some((a.to_string(), b.to_string(), i + 1, false))
        }
    } else {
        match (next(words, i + 1), next(words, i + 2)) {
            (Some(d), Some(n)) if (d == dash && end_like(n)) || (d.eq_ignore_ascii_case("to") && looks_like_entry(n)) => Some((w.clone(), n.to_string(), i + 3, true)),
            (Some(d), _) if d.len() > 1 && d.strip_prefix('-').is_some_and(end_like) => Some((w.clone(), d[1..].to_string(), i + 2, true)),
            _ => None,
        }
    };
    if let Some((a, b, to, spaced)) = found {
        e.to = to;
        if port_of(&a).is_some() && !b.is_empty() && !looks_like_entry(&b) {
            (e.form, e.port) = (Form::Bare, true);
            return ports(&a, &b, &mut e.remarks);
        }
        e.form = Form::Range;
        e.to_word = spaced && to == i + 3 && words[i + 1].text != dash;
        if spaced && digits(&b) && words.len() > to {
            return Err(format!("{a} - {b} with more text behind it is unclear. For a range write {a}-{b}"));
        }
        let minus = spaced && a.contains('/') && !subtract;
        return range(&a, &b, spaced, e.to_word, &mut e.remarks).map_err(|m| if m == RANGE_ENDS && (minus || b.contains('/') && !subtract) { format!("{m}. To take one network out of another, put it in subtract") } else { m });
    }
    // A prefix length or mask written apart: a / 8, a/ 8, a /8.
    if !w.contains('/') {
        if let Some(n) = next(words, i + 1).filter(|n| n.starts_with('/') && !n.starts_with("//")) {
            w.push_str(n);
            e.to += 1;
        }
    }
    if w.ends_with('/') {
        if let Some(n) = next(words, e.to).filter(|n| n.strip_prefix('-').unwrap_or(n).starts_with(|c: char| c.is_ascii_digit())) {
            w.push_str(n);
            e.to += 1;
        }
    }
    let (form, span, port) = block(&w, &mut e.remarks)?;
    (e.form, e.port) = (form, port);
    if form != Form::Bare || port {
        return Ok(span);
    }
    after_bare(words, e, span)
}

/// The mask or prefix length behind a single address.
fn after_bare(words: &[Word], e: &mut Entry, span: Span) -> Result<Span, String> {
    let ip = span.start();
    let Some(w) = words.get(e.to) else { return Ok(span) };
    if let Some(size) = size_at(words, e.to) {
        let key = clip(size.key, 20);
        e.to = size.to;
        let m = size.value.map(|m| m.trim_start_matches('/')).ok_or_else(|| format!("the value behind \"{key}\" is missing. Write it after the address, such as {ip}/{}", if ip.v6 { 64 } else { 24 }))?;
        let p = if digits(m) {
            prefix(m, ip.v6)?
        } else if ip.v6 {
            return Err(format!("\"{}\" behind \"{key}\" is not a prefix length. Write a number from 0 to 128 after the address, such as {ip}/64", clip(m, 40)));
        } else if is_hex(m) || looks_like_entry(m) {
            let (p, remark) = mask_prefix(ip, m)?;
            e.remarks.extend(remark);
            p
        } else {
            return Err(format!("\"{}\" behind \"{key}\" is not a netmask. Write one such as 255.255.255.0 or 0xffffff00, or a prefix length such as {ip}/24", clip(m, 40)));
        };
        e.form = Form::SpacedMask;
        return Ok(network(ip, p, &mut e.remarks));
    }
    if is_hex(&w.text) && !ip.v6 {
        (e.form, e.to) = (Form::SpacedMask, e.to + 1);
        let (p, remark) = mask_prefix(ip, &w.text)?;
        e.remarks.extend(remark);
        return Ok(network(ip, p, &mut e.remarks));
    }
    if w.arrow {
        return Ok(span);
    }
    let Some(m) = v4(&w.text).ok().filter(|_| !ip.v6) else { return Ok(span) };
    let both = || format!("{} can be a mask or an address of its own. For a mask write {ip}/{}; otherwise put it on its own line", w.text, w.text);
    let kind = mask(m);
    if !matches!(m >> 24, 0 | 255) {
        // 240.0.0.0 and 15.255.255.255 are masks of /1 to /7, but also addresses.
        let Some(Mask::Net(p) | Mask::Wildcard(p)) = kind else { return Ok(span) };
        if w.comma || Span::block(ip, p).first != ip.n {
            e.to += 1;
            return Err(both());
        }
        e.remarks.push(format!("{} behind the address was read as its mask, which is /{p}", w.text));
        (e.form, e.to) = (Form::SpacedMask, e.to + 1);
        return Ok(Span::block(ip, p));
    }
    if w.comma {
        // 10.0.0.0,255.0.0.0 is a table with a mask column.
        match kind {
            Some(Mask::Net(p)) if (1..32).contains(&p) => {
                (e.form, e.to) = (Form::Block, e.to + 1);
                e.remarks.push(format!("{} behind the comma was read as the netmask of {ip}", w.text));
                return Ok(network(ip, p, &mut e.remarks));
            }
            Some(_) => {
                e.to += 1;
                return Err(both());
            }
            None => return Ok(span),
        }
    }
    (e.form, e.to) = (Form::SpacedMask, e.to + 1);
    let (p, remark) = mask_prefix(ip, &w.text)?;
    e.remarks.extend(remark);
    Ok(network(ip, p, &mut e.remarks))
}
