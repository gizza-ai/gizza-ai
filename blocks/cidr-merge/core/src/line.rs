//! What one line means: its entries, or the reason why it is unclear.

use crate::entry::{looks_like_entry, read, short_form, size_key, Entry, Form};
use crate::ip::{clip, digits, mask, Mask};
use crate::words::{is_list_number, is_neutral, Word, MAX_WORDS};

pub enum Line {
    /// Nothing but marks such as `[` or `---`.
    Empty,
    /// No address in it, such as a heading.
    Text,
    /// The whole line is refused.
    Wrong(String),
    Entries { entries: Vec<Entry>, text: Option<String>, next_hop: bool },
}

const ALONE: &str = "Put each network on its own line, without the other text";

const NUMBERS: &str = "these numbers are not an address. Write 4 numbers with dots between them, such as 10.0.0.1 or 10.0.0.0/8";

fn any(words: &[&str], w: &str) -> bool {
    words.iter().any(|k| w.eq_ignore_ascii_case(k))
}

/// True for the line of a deny rule, false for an allow rule.
pub fn action(words: &[Word]) -> Option<bool> {
    words.iter().find_map(|w| match &w.text {
        t if any(&["allow", "permit", "accept"], t) => Some(false),
        t if any(&["deny", "block", "drop", "reject"], t) => Some(true),
        _ => None,
    })
}

pub fn understand(words: &[Word], subtract: bool) -> Line {
    if words.len() > MAX_WORDS {
        return Line::Wrong(format!("there are more than {MAX_WORDS} words on this line. Put fewer entries on a line"));
    }
    // 10,0,0,0/8
    if words.len() > 1 && words.iter().all(|w| w.text.chars().all(|c| c.is_ascii_digit() || c == '/')) {
        return Line::Wrong(NUMBERS.into());
    }
    let mut entries: Vec<Entry> = Vec::new();
    let mut others: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let w = &words[i];
        // 10/8 is an entry where one is expected; in "Gi 0/1" it is a name.
        let expected = i == 0 || w.comma || w.opens || entries.last().is_some_and(|e| e.to == i) || is_neutral(&words[i - 1].text);
        if looks_like_entry(&w.text) || (expected && short_form(&w.text).is_some()) {
            entries.push(read(words, i, subtract));
            i = entries.last().expect("just added").to;
        } else {
            if w.text == "!" || !is_neutral(&w.text) && !(i == 0 && words.len() > 1 && is_list_number(&w.text)) {
                others.push(i);
            }
            i += 1;
        }
    }
    if entries.is_empty() {
        return without_entry(words, &others);
    }
    let first = entries[0].from;
    let before: Vec<&str> = others.iter().filter(|&&i| i < first).map(|&i| words[i].text.as_str()).collect();
    let negative: &[&str] = if subtract { &["not"] } else { &["not", "except", "exclude", "excluding", "without", "minus"] };
    let last = entries.last().expect("not empty").from;
    if let Some(&i) = others.iter().find(|&&i| i < last && (words[i].text == "!" || any(negative, &words[i].text))) {
        let advice = if subtract { "Everything in subtract is taken away, so remove that word, or delete the line to keep the addresses" } else { "Put what must be taken away in subtract, without that word" };
        return Line::Wrong(format!("\"{}\" before an address takes it away. {advice}", words[i].text));
    }
    if before.first().is_some_and(|w| any(&["no"], w)) {
        return Line::Wrong("\"no\" at the start removes a rule. Delete the line, or remove the word to use the network".into());
    }

    // pass in from 10.0.0.1 to 10.0.0.9: two hosts and not the addresses between them.
    let is_range = |e: &Entry| e.from.checked_sub(1).is_some_and(|i| words[i].text.trim_end_matches(':').eq_ignore_ascii_case("range"));
    if let Some(e) = entries.iter().find(|e| e.to_word && !others.is_empty() && !is_range(e)) {
        let (a, b) = (clip(&words[e.from].text, 60), clip(&words[e.to - 1].text, 60));
        let range = if a.contains('/') || b.contains('/') { String::new() } else { format!(", or a range. For the range write {a}-{b}") };
        return Line::Wrong(format!("\"{a} {} {b}\" with other text can be a source and a destination{range}. For single networks put each on its own line, without the other text", words[e.from + 1].text));
    }
    if entries.iter().any(|e| e.form == Form::Bare && e.value.is_ok()) {
        if let Some(key) = others.iter().find_map(|&i| size_key(words, i)) {
            return Line::Wrong(format!("\"{}\" is not directly behind its address, so it is unclear what it belongs to. Write the address and its prefix length, such as 10.0.0.0/24", clip(key, 20)));
        }
    }

    let before_it = |e: &Entry| e.from.checked_sub(1).map_or("", |i| words[i].text.as_str());
    let count = entries.len();
    let linux = others.iter().any(|&i| any(&["dev", "proto", "scope", "via"], &words[i].text));
    let route = before.iter().any(|w| any(&["route"], w));
    let mut k = 0;
    entries.retain(|e| {
        k += 1;
        let key = before_it(e);
        let hop = any(&["via", "gw", "gateway", "nexthop", "next-hop"], key) || (linux && k > 1 && any(&["src", "metric"], key));
        // ip route 10.0.0.0 255.0.0.0 192.168.1.1
        let cisco = route && count == 2 && k == 2 && e.form == Form::Bare && (e.from == e.to - 1 || digits(&words[e.from + 1].text)) && !words[e.from].comma;
        !(hop || cisco)
    });
    let next_hop = entries.len() < count;
    if entries.is_empty() {
        return Line::Wrong("there is only a next hop here and no network. For a default route write 0.0.0.0/0 or ::/0".into());
    }
    if entries.len() > 1 {
        if let Err(reason) = several(words, &mut entries, &others, next_hop) {
            return Line::Wrong(reason);
        }
    }
    for e in &mut entries {
        bare_network(e);
    }
    let text = (!others.is_empty()).then(|| others.iter().map(|&i| words[i].text.as_str()).collect::<Vec<_>>().join(" "));
    Line::Entries { entries, text, next_hop }
}

fn without_entry(words: &[Word], others: &[usize]) -> Line {
    let texts: Vec<&str> = others.iter().map(|&i| words[i].text.as_str()).collect();
    match texts[..] {
        [] => Line::Empty,
        [w] if digits(w) => Line::Wrong("a plain number is not read as an address. Write it with dots, such as 10.0.0.1".into()),
        [w] if w.contains(['.', ':', '/', '@', '*']) && !w.ends_with(':') || w.chars().any(|c| c.is_ascii_digit()) => {
            Line::Wrong("this is not an IP address or network. Names are not looked up; write addresses such as 192.0.2.0/24 or 2001:db8::/32".into())
        }
        _ => Line::Text,
    }
}

/// Checks a line with more than one entry. Unclear lines are refused as a whole.
fn several(words: &[Word], entries: &mut [Entry], others: &[usize], next_hop: bool) -> Result<(), String> {
    let first = entries[0].from;
    let spaced = entries.iter().any(|e| e.form == Form::SpacedMask);
    if !others.is_empty() {
        let lead = words[first].opens || first > 0 && any(&["from", "src"], &words[first - 1].text);
        let list = others.iter().all(|&i| i < first) && lead;
        let group = words[first].group;
        let braces = group > 0 && entries.iter().all(|e| words[e.from].group == group) && others.iter().all(|&i| words[i].group != group);
        let spf = entries.iter().all(|e| words[e.from].spf);
        if spaced || next_hop || !(list || braces || spf) {
            return Err(format!("there are several addresses and other text on this line, so it is unclear which ones belong in the list. {ALONE}"));
        }
    }
    if spaced && entries.iter().any(|e| e.form == Form::Bare) {
        return Err(format!("there is an address with a mask and another address on this line, which can be a next hop. {ALONE}"));
    }
    for w in entries.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let Ok(m) = &b.value else { continue };
        if a.form != Form::Bare && b.form == Form::Bare && !m.v6 && matches!(mask(m.first as u32), Some(Mask::Net(1..=31))) {
            return Err(format!("{} looks like a netmask behind a network that already has its size. Remove it, or put it on its own line", m.start()));
        }
    }
    let arrow = (1..entries.len()).filter(|&i| words[entries[i].from].arrow && entries[i].from == entries[i - 1].to).collect::<Vec<_>>();
    for &i in &arrow {
        let (Ok(x), Ok(y)) = (&entries[i - 1].value, &entries[i].value) else { continue };
        let remark = format!("the arrow between {x} and {y} was not read as a range. Both are entries of their own; remove one if it does not belong in the list");
        entries[i].remarks.push(remark);
    }
    if !arrow.is_empty() {
        return Ok(());
    }
    // Words or marks that say that this is a list, and not the two columns of a range.
    let marked = !others.is_empty() || words[first].opens || words[first].group > 0 || entries.iter().all(|e| words[e.from].spf);
    let [a, b] = entries else { return Ok(()) };
    if let (Form::Block, Form::Bare, Ok(x), Ok(y)) = (a.form, b.form, &a.value, &b.value) {
        // A table of networks and gateways looks the same.
        if x.v6 == y.v6 {
            b.remarks.push(format!("{} was read as an entry of its own. If it is the next hop of the network before it, remove it", y.start()));
        }
    }
    if let (Form::Bare, Form::Bare, Ok(x), Ok(y)) = (a.form, b.form, &a.value, &b.value) {
        // The same addresses either way if there is none between them.
        if x.v6 == y.v6 && y.first.saturating_sub(x.first) > 1 {
            let range = format!("{}-{}", x.start(), y.start());
            let joined = words[a.to..b.from].iter().any(|w| any(&["and", "or", "plus", "&"], &w.text));
            if !(marked || joined || a.port || b.port) {
                let whole = crate::ip::Span { last: y.last, ..*x };
                let block = whole.prefix().map_or(String::new(), |_| format!("{whole} or "));
                return Err(format!("these two addresses can be the first and last of a range, or two single addresses. For the range write {block}{range}; for two single addresses put each on its own line"));
            }
            b.remarks.push(format!("{} and {} were read as two single addresses. For all addresses between them write {range}", x.start(), y.start()));
        }
    }
    Ok(())
}

/// 10.0.0.0 without a prefix length may be a network, and 255.255.255.0 a mask.
fn bare_network(e: &mut Entry) {
    let (Form::Bare, Ok(s)) = (e.form, &e.value) else { return };
    let ip = s.start();
    // Most addresses need no remark, so the text is only made where it is used.
    let host = || format!("{ip} has no prefix length and was read as the single address {ip}/{}", if ip.v6 { 128 } else { 32 });
    if !ip.v6 && matches!(mask(ip.n as u32), Some(Mask::Net(1..=31))) {
        e.remarks.push(format!("{}. If it is the netmask of the line above, put both on one line", host()));
    } else if ip.v6 && ip.n as u64 == 0 {
        e.remarks.push(format!("{}. For a network add its prefix length, such as {ip}/64", host()));
    } else if !ip.v6 && ip.n & 255 == 0 {
        e.remarks.push(format!("{}. For a network add its prefix length, such as {ip}/24", host()));
    }
}

/// The words of an entry, for messages.
pub fn typed(words: &[Word], e: &Entry) -> String {
    let mut out = String::new();
    for w in &words[e.from..e.to] {
        if !out.is_empty() {
            out.push_str(if w.comma { ", " } else { " " });
        }
        out.push_str(&w.text);
        if out.len() > 400 {
            break;
        }
    }
    clip(&out, 100)
}
