//! The two lists, line by line. A wrong entry is kept with its reason, so that
//! one typing mistake does not hide the other answers.

use std::borrow::Cow;

use crate::ip::{clip, host, mask, mask_prefix, parse, prefix, Ip};
use crate::{MAX_ADDRESSES, MAX_LABEL, MAX_NETWORKS};

/// One entry of a list, as typed and as read.
pub struct Item<T> {
    pub line: usize,
    pub input: String,
    pub value: Result<T, String>,
    pub notes: Vec<String>,
}

pub struct List<T> {
    pub items: Vec<Item<T>>,
    /// Lines that are only a comment.
    pub comments: usize,
}

pub struct Addr {
    pub ip: Ip,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Form {
    /// An address without prefix or mask.
    Bare,
    Block,
    Range,
}

pub struct Net {
    pub v4: bool,
    pub first: u128,
    pub last: u128,
    /// Set if the addresses are exactly one block.
    pub prefix: Option<u8>,
    pub label: Option<String>,
    form: Form,
}

impl Net {
    /// Number of addresses minus one, which fits even for ::/0.
    pub fn span(&self) -> u128 {
        self.last - self.first
    }

    pub fn name(&self) -> String {
        let first = Ip { v4: self.v4, n: self.first };
        match self.prefix {
            Some(p) if self.form != Form::Range => format!("{first}/{p}"),
            _ => format!("{first}-{}", Ip { v4: self.v4, n: self.last }),
        }
    }
}

// ------------------------------------------------------------------ lines ---

const QUOTES: &[char] = &['"', '\'', '`', '“', '”', '‘', '’'];

fn unquote(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || QUOTES.contains(&c))
}

struct Line<'a> {
    number: usize,
    /// The whole line, for messages.
    raw: &'a str,
    /// The part before `#`.
    head: &'a str,
    /// The part after `#`.
    tail: Option<&'a str>,
}

/// Without invisible characters and with one kind of line end.
fn tidy(text: &str) -> String {
    let text: String = text.chars().filter(|c| !matches!(c, '\u{feff}' | '\u{200b}'..='\u{200f}' | '\u{2060}')).collect();
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn is_comment(line: &str) -> bool {
    line.starts_with(['#', ';']) || line.starts_with("//")
}

/// The lines that are not empty.
fn lines(text: &str) -> impl Iterator<Item = Line<'_>> {
    text.split('\n').enumerate().map(|(i, l)| (i + 1, l.trim())).filter(|(_, l)| !l.is_empty()).map(|(number, raw)| {
        let (head, tail) = match raw.split_once('#') {
            Some((h, t)) => (h.trim_end(), Some(t.trim()).filter(|t| !t.is_empty())),
            None => (raw, None),
        };
        Line { number, raw, head, tail }
    })
}

/// The parts between commas and semicolons.
fn pieces(line: &str) -> Vec<&str> {
    line.split([',', ';', '，', '、', '；']).map(unquote).filter(|p| !p.is_empty()).collect()
}

/// The first word and the text after it.
fn word(s: &str) -> (&str, &str) {
    let s = s.trim_start();
    match s.find(char::is_whitespace) {
        Some(i) => (&s[..i], s[i..].trim_start()),
        None => (s, ""),
    }
}

/// True if a word is meant as an address, network or range, right or wrong:
/// three numbers with dots, only digits and separators, or IPv6 groups.
fn shaped(w: &str) -> bool {
    let mut w = Cow::Borrowed(unquote(w));
    if !w.contains(['.', ':']) {
        return false;
    }
    if w.contains('[') {
        w = w.replace("[.]", ".").replace("[:]", ":").into();
    }
    let w = w.trim_start_matches('[');
    let run: String = w.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    if run.starts_with(|c: char| c.is_ascii_digit()) && run.contains('.') {
        let digits_only = w.chars().all(|c| c.is_ascii_digit() || "./:-–—−*]".contains(c));
        return digits_only || run.split('.').filter(|p| !p.is_empty()).count() >= 3;
    }
    let addr = w.split(['/', '%', ']', '-', '–', '—']).next().unwrap_or("");
    let groups: Vec<&str> = addr.split(':').collect();
    groups.len() >= 3
        && addr.chars().all(|c| c.is_ascii_hexdigit() || c == ':' || c == '.')
        // Not a time (12:30:45) or a MAC address (aa:bb:cc:dd:ee:ff).
        && (addr.contains("::") || groups.iter().any(|g| g.len() > 2) || groups.len() > 6)
}

/// True for an address with a typing error, such as `1O.0.0.9` or `2001:db8::1g`. Behind a comma
/// it must be reported as wrong, not be taken for a remark.
fn mistyped(w: &str) -> bool {
    let w = unquote(w);
    let short = |p: &str, most: usize| p.len() <= most && p.chars().all(|c| c.is_ascii_alphanumeric());
    let four: Vec<&str> = w.split('.').collect();
    if four.len() == 4 && four.iter().all(|p| !p.is_empty() && short(p, 3)) {
        return four.iter().filter(|p| p.bytes().all(|b| b.is_ascii_digit())).count() >= 2;
    }
    let groups: Vec<&str> = w.split(':').collect();
    // Not std::string: the first group has to be hexadecimal.
    w.contains("::") && groups.iter().all(|g| short(g, 4)) && groups[0].chars().all(|c| c.is_ascii_hexdigit())
}

/// `10.0.0.0/8:` or `10.0.0.1:` before a label. An IPv6 address that ends with
/// a colon and has nothing after it may be cut off, so it stays wrong.
fn strip_colon<'a>(w: &'a str, rest: &str) -> &'a str {
    match w.strip_suffix(':') {
        Some(s) if !s.ends_with(':') && (!rest.is_empty() || !s.contains(':') || s.contains('/')) => s,
        _ => w,
    }
}

/// The first word, joined with a prefix that is written apart (`10.0.0.0 / 8`).
fn lead(text: &str) -> (String, &str) {
    let (w, mut rest) = word(text);
    let mut w = w.to_string();
    if !w.contains('/') && rest.starts_with('/') && !rest.starts_with("//") {
        let (slash, r) = word(rest);
        w.push_str(slash);
        rest = r;
    }
    if w.ends_with('/') && !w.ends_with("//") && rest.starts_with(|c: char| c.is_ascii_digit()) {
        let (p, r) = word(rest);
        w.push_str(p);
        rest = r;
    }
    (strip_colon(unquote(&w), rest).to_string(), rest)
}

/// 255.x.x.x in the form of a netmask, the usual second column after an address.
fn is_netmask(w: &str) -> bool {
    w.starts_with("255.") && parse(unquote(w)).is_ok_and(|m| m.v4 && mask(m.n as u32).is_some())
}

// -------------------------------------------------------------- addresses ---

/// Stops after one address too many; the caller reports that.
pub fn addresses(text: &str) -> List<Addr> {
    let text = tidy(text);
    let mut list = List { items: Vec::new(), comments: 0 };
    for Line { number, raw, head, tail } in lines(&text) {
        if list.items.len() > MAX_ADDRESSES {
            break;
        }
        if is_comment(raw) {
            list.comments += 1;
            continue;
        }
        let start = list.items.len();
        let mut words: Vec<&str> = Vec::new();
        for piece in pieces(head) {
            if list.items.len() > start && !piece.split_whitespace().any(shaped) && !piece.split_whitespace().next().is_some_and(mistyped) {
                words.push(piece);
                continue;
            }
            remark(&mut list.items[start..], &std::mem::take(&mut words));
            address_piece(number, piece, &mut list.items);
        }
        words.extend(tail);
        remark(&mut list.items[start..], &words);
    }
    list
}

/// Says on the last address of a line which words after it were not used.
fn remark(items: &mut [Item<Addr>], words: &[&str]) {
    if let (Some(item), false) = (items.last_mut(), words.is_empty()) {
        item.notes.push(left_out(&words.join(", ")));
    }
}

fn left_out(text: &str) -> String {
    format!("Left out the text \"{}\" after the address.", clip(text, 60))
}

fn address_piece(line: usize, piece: &str, items: &mut Vec<Item<Addr>>) {
    let mut push = |input: &str, value: Result<Addr, String>, notes: Vec<String>| {
        items.push(Item { line, input: clip(input, 120), value, notes });
    };
    let (first, rest) = lead(piece);
    let others: Vec<&str> = rest.split_whitespace().collect();
    let count = others.iter().filter(|w| shaped(w)).count();
    if !shaped(&first) && count > 0 {
        return push(piece, Err("there is text before the address. Put each address on its own line; extract-ip-addresses finds the addresses in a log.".into()), vec![]);
    }
    if count == 0 {
        let mut notes = Vec::new();
        let value = address(&first, &mut notes);
        if !rest.is_empty() && value.is_ok() {
            notes.push(left_out(rest));
        }
        return push(if rest.is_empty() { &first } else { piece }, value, notes);
    }
    if matches!(others[0], "-" | "–" | "—" | "to") || others[0].starts_with(['-', '–', '—']) {
        return push(piece, Err(RANGE.into()), vec![]);
    }
    if count < others.len() {
        return push(piece, Err("there are several addresses and other text here. Put each address on its own line.".into()), vec![]);
    }
    if let Some(m) = others.iter().find(|w| is_netmask(w)) {
        return push(piece, Err(format!("{m} can be a netmask or an address of its own. Enter only the address, or put both on their own lines.")), vec![]);
    }
    for w in std::iter::once(first.as_str()).chain(others) {
        let mut notes = Vec::new();
        let value = address(unquote(w), &mut notes);
        push(w, value, notes);
    }
}

const RANGE: &str = "this is a range, not one address. Ranges belong in networks; here enter single addresses.";

fn address(w: &str, notes: &mut Vec<String>) -> Result<Addr, String> {
    if let Some((a, b)) = w.split_once(['-', '–', '—']) {
        if shaped(a) && (shaped(b) || b.bytes().all(|c| c.is_ascii_digit())) && !a.contains('%') {
            return Err(RANGE.into());
        }
    }
    let h = host(w, notes)?;
    let Some(suffix) = h.suffix else { return Ok(Addr { ip: h.ip }) };
    let p = if h.ip.v4 && suffix.contains('.') { mask_prefix(h.ip, &suffix, notes)? } else { prefix(&suffix, h.ip)? };
    if p < h.ip.bits() {
        let (first, last) = h.ip.block(p);
        if first == h.ip.n {
            let last = Ip { v4: h.ip.v4, n: last };
            return Err(format!("{}/{p} is a whole network, not one address. Enter {} without /{p} for that one address, or test the first and last address, {} and {last}.", h.ip, h.ip, h.ip));
        }
        notes.push(format!("Tested only the address {}, not the network in /{}.", h.ip, clip(&suffix, 20)));
    }
    Ok(Addr { ip: h.ip })
}

// --------------------------------------------------------------- networks ---

type Draft = (String, Result<Net, String>, Vec<String>);

/// Stops after one network too many; the caller reports that.
pub fn networks(text: &str) -> List<Net> {
    let text = tidy(text);
    let mut list = List { items: Vec::new(), comments: 0 };
    for Line { number: line, raw, head, tail } in lines(&text) {
        if list.items.len() > MAX_NETWORKS {
            break;
        }
        if is_comment(raw) {
            list.comments += 1;
            continue;
        }
        let parts = pieces(head);
        if parts.is_empty() {
            continue;
        }
        let drafts = network_line(&parts, tail).unwrap_or_else(|e| vec![(raw.to_string(), Err(e), vec![])]);
        list.items.extend(drafts.into_iter().map(|(input, value, notes)| Item { line, input: clip(&input, 120), value, notes }));
    }
    list
}

const ONE_PER_LINE: &str = "there are several networks and other text here. Write one network per line, then its label, such as 10.0.0.0/8 office.";

fn network_line(parts: &[&str], tail: Option<&str>) -> Result<Vec<Draft>, String> {
    let begins = |p: &&str| shaped(word(p).0);
    if !begins(&parts[0]) && parts.iter().any(|p| p.split_whitespace().any(shaped)) {
        return Err("there is text before the network. Write the network first, then its label, such as 10.0.0.0/8 office.".into());
    }
    let nets = 1 + parts[1..].iter().filter(|p| begins(p)).count();
    let mut out: Vec<Draft> = Vec::new();
    if nets == 1 {
        // The other parts belong to the label.
        network_piece(parts[0], &parts[1..], tail, &mut out)?;
    } else if nets == parts.len() {
        for p in parts {
            network_piece(p, &[], None, &mut out)?;
        }
        if let (Some(t), Some(last)) = (tail, out.last_mut()) {
            last.2.push(format!("Left out the comment \"{}\", because the line has several networks.", clip(t, 60)));
        }
    } else {
        return Err(ONE_PER_LINE.into());
    }
    let bare = |d: &Draft| d.1.as_ref().is_ok_and(|n| n.form == Form::Bare);
    for w in out.windows(2) {
        if bare(&w[0]) && bare(&w[1]) {
            let (a, b) = (&w[0].0, &w[1].0);
            let (Ok(x), Ok(y)) = (&w[0].1, &w[1].1) else { continue };
            if y.v4 && mask(y.first as u32).is_some() {
                return Err(format!("{b} can be a mask or an address of its own. For a mask write {a}/{b}."));
            }
            if out.len() == 2 && (x.v4 != y.v4 || y.first < x.first) {
                return Err("there are two addresses without a prefix length. Put each on its own line.".into());
            }
            if out.len() == 2 {
                return Err(format!("{a} and {b} can be a range or two single addresses. Write {a}-{b} for the range, or put each on its own line."));
            }
        }
    }
    Ok(out)
}

/// One network with a label, or several networks with spaces between them.
fn network_piece(piece: &str, label_parts: &[&str], tail: Option<&str>, out: &mut Vec<Draft>) -> Result<(), String> {
    let mut notes = Vec::new();
    let (used, net, mut rest) = network(piece, &mut notes);
    let before = out.len();
    out.push((used, net, notes));
    while shaped(word(rest).0) {
        let mut notes = Vec::new();
        let (used, net, r) = network(rest, &mut notes);
        out.push((used, net, notes));
        rest = r;
    }
    let several = out.len() - before > 1;
    if several && !(rest.is_empty() && label_parts.is_empty() && tail.is_none()) {
        return Err(ONE_PER_LINE.into());
    }
    if several {
        return Ok(());
    }
    let mut label = clean_label(rest).to_string();
    for p in label_parts {
        if !label.is_empty() {
            label.push_str(", ");
        }
        label.push_str(p);
    }
    let typed = label.clone();
    if let Some(t) = tail {
        label = if label.is_empty() { t.to_string() } else { format!("{label} #{t}") };
    }
    let Some((used, Ok(net), notes)) = out.last_mut() else { return Ok(()) };
    if label.is_empty() {
        return Ok(());
    }
    let first = word(&label).0;
    if net.form == Form::Bare && first.len() <= 3 && first.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("the number {first} after the address is unclear. For a prefix length write {}/{first}.", clip(used, 50)));
    }
    let gap = |c: char| c.is_whitespace() || c == ',';
    if typed.split(gap).any(|w| w.contains('/') && shaped(w)) {
        return Err(ONE_PER_LINE.into());
    }
    let short = |w: &str| short_form(w).is_some();
    if let Some(w) = label.split(gap).find(|w| shaped(w) || short(w)) {
        notes.push(format!("{} is part of the label and not a network of its own.", clip(w, 50)));
    }
    if label.chars().count() > MAX_LABEL {
        label = clip(&label, MAX_LABEL);
        notes.push(format!("Cut the label to {MAX_LABEL} characters."));
    }
    *used = piece.to_string();
    for p in label_parts {
        used.push_str(", ");
        used.push_str(p);
    }
    net.label = Some(label);
    Ok(())
}

fn clean_label(s: &str) -> &str {
    unquote(s.trim_start_matches(|c: char| c.is_whitespace() || "-–—−:=|/>".contains(c)))
}

/// Takes one network from the start of the text. Returns it as written and the rest.
fn network<'a>(text: &'a str, notes: &mut Vec<String>) -> (String, Result<Net, String>, &'a str) {
    let (mut w, mut rest) = lead(text);
    let dash = |s: &str| matches!(s, "-" | "–" | "—" | "−");
    let end_like = |s: &str| shaped(s) || (!s.is_empty() && s.len() <= 3 && s.bytes().all(|b| b.is_ascii_digit()));
    let mut range = None;
    if let Some((a, b)) = w.split_once(['-', '–', '—', '−']) {
        if b.is_empty() && !rest.is_empty() {
            let (e, r) = word(rest);
            range = Some((a.to_string(), e.to_string()));
            rest = r;
        } else if !a.contains(['%', '/']) || shaped(b) {
            range = Some((a.to_string(), b.to_string()));
        }
    } else {
        let (x, r) = word(rest);
        let (y, r2) = word(r);
        if (dash(x) && end_like(y)) || (x.eq_ignore_ascii_case("to") && shaped(y)) {
            range = Some((w.clone(), y.to_string()));
            rest = r2;
        } else if let Some(e) = x.strip_prefix(['-', '–', '—', '−']).filter(|e| shaped(e)) {
            range = Some((w.clone(), e.to_string()));
            rest = r;
        }
    }
    if let Some((a, b)) = range {
        let b = strip_colon(unquote(&b), rest).to_string();
        let net = range_net(unquote(&a), &b, notes);
        return (format!("{a}-{b}"), net, rest);
    }
    if !w.contains('/') {
        // 10.0.0.0 255.0.0.0, with or without the word netmask.
        let (x, r) = word(rest);
        let key = ["netmask", "mask", "wildcard"].iter().any(|k| x.trim_end_matches(':').eq_ignore_ascii_case(k));
        let (m, r) = if key { word(r) } else { (x, r) };
        let masky = parse(m).is_ok_and(|m| m.v4 && (mask(m.n as u32).is_some() || m.n >> 24 == 255));
        if (key && shaped(m)) || (masky && !w.contains(':')) {
            w = format!("{w}/{m}");
            rest = r;
        }
    }
    let net = block(&w, notes);
    (w, net, rest)
}

fn block(w: &str, notes: &mut Vec<String>) -> Result<Net, String> {
    let h = host(w, notes).map_err(|e| short_form(w).map_or(e, |hint| hint))?;
    let (p, form) = match &h.suffix {
        None => {
            notes.push(format!("No prefix length given, so this is the single address {}/{}. For a network add one, such as {}.", h.ip, h.ip.bits(), example(h.ip)));
            (h.ip.bits(), Form::Bare)
        }
        Some(s) if h.ip.v4 && s.contains('.') => (mask_prefix(h.ip, s, notes)?, Form::Block),
        Some(s) if s.contains(':') => return Err(format!("\"{}\" after / is not a prefix length. IPv6 networks have a prefix length from 0 to 128, such as 2001:db8::/32.", clip(s, 40))),
        Some(s) => (prefix(s, h.ip)?, Form::Block),
    };
    let (first, last) = h.ip.block(p);
    if first != h.ip.n {
        notes.push(format!("{}/{p} has host bits set. Used the network that contains it, {}/{p}.", h.ip, Ip { v4: h.ip.v4, n: first }));
    }
    let net = Net { v4: h.ip.v4, first, last, prefix: Some(p), label: None, form };
    mapped_network(&net, notes);
    Ok(net)
}

/// The /24 or /64 around an address.
fn example(ip: Ip) -> String {
    let p = if ip.v4 { 24 } else { 64 };
    format!("{}/{p}", Ip { v4: ip.v4, n: ip.block(p).0 })
}

/// `10/8` and `172.16/12`: the same network in full.
fn short_form(w: &str) -> Option<String> {
    let (a, p) = w.split_once('/')?;
    let parts: Vec<&str> = a.split('.').collect();
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if parts.len() > 3 || !parts.iter().all(|s| digits(s) && s.len() <= 3) || !digits(p) {
        return None;
    }
    let mut full = parts;
    full.resize(4, "0");
    Some(format!("an IPv4 address has 4 numbers. Write all four, such as {}/{}.", full.join("."), clip(p, 10)))
}

fn range_net(a: &str, b: &str, notes: &mut Vec<String>) -> Result<Net, String> {
    let end = |s: &str, which: &str, notes: &mut Vec<String>| -> Result<Ip, String> {
        let h = host(s, notes).map_err(|e| format!("the {which} of the range (\"{}\") is wrong: {e}", clip(s, 50)))?;
        match h.suffix {
            Some(_) => Err("the start and end of a range are single addresses without a prefix length, such as 10.0.0.5-10.0.0.20.".into()),
            None => Ok(h.ip),
        }
    };
    let first = end(a, "start", notes)?;
    let short = first.v4 && !b.is_empty() && b.bytes().all(|c| c.is_ascii_digit());
    let last = if short {
        match b.parse::<u128>() {
            Ok(v) if v <= 255 && (b.len() == 1 || !b.starts_with('0')) => {
                let last = Ip { v4: true, n: first.n & !0xff | v };
                notes.push(format!("Read as the range {first}-{last}.{}", if v <= 32 { format!(" For a prefix length write {first}/{v}.") } else { String::new() }));
                last
            }
            _ => return Err(format!("the end of the range, \"{}\", is not a number from 0 to 255. Write both addresses in full, such as 10.0.0.5-10.0.0.20.", clip(b, 20))),
        }
    } else if !first.v4 && !b.contains(':') && !b.contains('.') {
        return Err("write the end of an IPv6 range in full, such as 2001:db8::1-2001:db8::5.".into());
    } else {
        end(b, "end", notes)?
    };
    if first.v4 != last.v4 {
        return Err("the range starts with one IP version and ends with the other. Both ends must be IPv4 or both IPv6.".into());
    }
    if last.n < first.n {
        return Err(format!("the end of the range is before its start. Did you mean {last}-{first}?"));
    }
    let host_bits = 128 - (first.n ^ last.n).leading_zeros() as u8;
    let prefix = first.bits() - host_bits;
    let prefix = (first.block(prefix) == (first.n, last.n)).then_some(prefix);
    let net = Net { v4: first.v4, first: first.n, last: last.n, prefix, label: None, form: Form::Range };
    mapped_network(&net, notes);
    Ok(net)
}

/// ::ffff:10.0.0.0/104 holds IPv4 hosts, but in IPv6 form.
fn mapped_network(net: &Net, notes: &mut Vec<String>) {
    let ends = (Ip { v4: net.v4, n: net.first }.mapped(), Ip { v4: net.v4, n: net.last }.mapped());
    if let (Some(a), Some(b)) = ends {
        let v4 = match net.prefix {
            Some(p) => format!("{a}/{}", p - 96),
            None => format!("{a}-{b}"),
        };
        notes.push(format!("This is the IPv6 form of {v4}. IPv4 addresses do not match it; for those write {v4}."));
    }
}
