//! Reads odds, lists of odds and the stake. Text with two plausible readings is an error, or
//! is read the usual way with a note.
use crate::label::{form_name, name_or_fraction, split_label, BETWEEN_DIGITS_NOTE};
use crate::num::{frac, int, number, text, R};
use num_traits::{One, Zero};

pub const MAX_VALUES: usize = 200;
/// For all the odds together.
pub const MAX_CHARS: usize = 20_000;
/// The stake.
pub const MAX_STAKE_CHARS: usize = 40;
pub const MAX_STAKE: i64 = 1_000_000_000;
pub const MAX_NAME: usize = 40;
/// Profit per 1 staked: 1/10,000 to 1,000,000/1.
pub const MIN_PROFIT: (i64, i64) = (1, 10_000);
pub const MAX_PROFIT: i64 = 1_000_000;

pub const FORMS: [&str; 8] = ["auto", "decimal", "fractional", "american", "hong_kong", "indonesian", "malay", "probability"];

/// Notes with the same text are shown once, with all the values they are about.
#[derive(Default)]
pub struct Notes(Vec<(String, Vec<String>)>);

impl Notes {
    pub fn about(&mut self, value: &str, note: &str) {
        let value = shorten(value);
        match self.0.iter_mut().find(|(n, _)| n == note) {
            Some((_, values)) => {
                if !values.contains(&value) {
                    values.push(value);
                }
            }
            None => self.0.push((note.to_string(), vec![value])),
        }
    }

    pub fn general(&mut self, note: String) {
        self.0.push((note, Vec::new()));
    }

    pub fn list(self) -> Vec<String> {
        self.0
            .into_iter()
            .map(|(note, values)| match values.len() {
                0 => note,
                n if n > 5 => format!("{} and {} more: {note}", values[..5].join(", "), n - 5),
                _ => format!("{}: {note}", values.join(", ")),
            })
            .collect()
    }
}

/// For messages and table cells: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(MAX_NAME) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

pub fn digits_only(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

pub struct Value {
    pub name: Option<String>,
    /// As written, without the name.
    pub input: String,
    pub form: &'static str,
    /// Per 1 staked. Everything else follows from it.
    pub profit: R,
}

// ---- Commas ----------------------------------------------------------------------------

/// A run of digits with commas inside, such as 1,91 or 2,3,4. Returns it with a point as the
/// decimal mark and semicolons between values.
fn commas(run: &str, signed: bool, slash_before: bool, slash_after: bool, listed: bool, form: &str, notes: &mut Notes) -> Result<String, String> {
    let groups: Vec<&str> = run.split(',').collect();
    let separate = || Ok(groups.join(";"));
    let joined = groups.concat();
    let (first, last) = (groups[0], groups[groups.len() - 1]);
    let unclear = |one: &str| Err(format!("odds: \"{}\" could be one number ({}) or a list ({}). Write one number without a comma, or put semicolons between the values.", shorten(run), shorten(one), shorten(&groups.join("; "))));
    let mut thousands = || {
        notes.about(run, "read as one number with thousands commas. Put semicolons between values that are separate.");
        Ok(joined.clone())
    };

    if groups[..groups.len() - 1].iter().any(|g| g.contains('.')) {
        // 1.234,50, as in many European countries
        let european = groups.len() == 2 && digits_only(last) && last.len() < 3 && first.split_once('.').is_some_and(|(a, b)| digits_only(a) && a.len() < 4 && digits_only(b) && b.len() == 3);
        return if european { unclear(&format!("{}.{last}", first.replace('.', ""))) } else { separate() };
    }
    let whole = last.split('.').next().unwrap_or(last);
    let grouped = first.len() <= 3 && !first.starts_with('0') && whole.len() == 3 && groups[1..groups.len() - 1].iter().all(|g| g.len() == 3);
    if slash_before && (slash_after || !grouped || !groups[1].starts_with('0')) {
        // 5/2,7/2
        return separate();
    }
    if grouped {
        // No value starts with a 0 before another digit, so 1,000 and 2,050 are one number.
        let one = groups[1..].iter().any(|g| g.starts_with('0')) && !last.contains('.') && (slash_before || slash_after || signed || groups.len() > 2);
        return if one || signed && first.len() < 3 || form == "american" && first.len() < 3 {
            thousands()
        } else if groups.len() == 2 && !last.contains('.') && !slash_after {
            unclear(&format!("{joined} or {first}.{last}"))
        } else {
            unclear(&joined)
        };
    }
    if groups.len() > 2 || last.contains('.') {
        return separate();
    }
    let point = format!("{first}.{last}");
    // 1 and 0.x cannot be odds of their own next to a comma, so 1,91 is clear.
    let clear = listed || matches!(first, "0" | "1");
    if clear && !signed && !slash_after {
        notes.about(run, "read with a decimal comma. Put semicolons between values that are separate.");
        return Ok(point);
    }
    unclear(&point)
}

fn too_many() -> String {
    format!("odds: there are more than {MAX_VALUES} values. Split the list.")
}

/// Replaces every comma by what it means.
fn without_commas(s: &str, form: &str, notes: &mut Notes) -> Result<String, String> {
    if !s.contains(',') {
        return Ok(s.to_string());
    }
    let chars: Vec<char> = s.chars().collect();
    let digit = |i: usize| chars.get(i).is_some_and(char::is_ascii_digit);
    let inner = |i: usize| chars[i] == ',' && i > 0 && digit(i - 1) && digit(i + 1);
    let has_inner = |part: &str| {
        let c: Vec<char> = part.chars().collect();
        c.windows(3).any(|w| w[0].is_ascii_digit() && w[1] == ',' && w[2].is_ascii_digit())
    };
    let all = |parts: Vec<&str>| parts.len() > 1 && parts.into_iter().all(has_inner);
    let listed = s.trim_matches(|c: char| c.is_whitespace() || c == ';').contains(['\n', ';']) || all(s.split(", ").collect()) || all(s.split_whitespace().collect());
    let (mut out, mut i, mut runs) = (String::with_capacity(s.len()), 0, 0);
    while i < chars.len() {
        if !(digit(i) || chars[i] == '.' && digit(i + 1)) {
            out.push(if chars[i] == ',' { ';' } else { chars[i] });
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && (digit(i) || chars[i] == '.' || inner(i)) {
            i += 1;
        }
        let run: String = chars[start..i].iter().collect();
        if run.contains(',') {
            runs += 1;
            if runs > MAX_VALUES {
                return Err(too_many());
            }
            let before = |n: usize| start.checked_sub(n).map(|k| chars[k]);
            let signed = matches!(before(1), Some('+' | '-')) && !before(2).is_some_and(|c| c.is_ascii_digit());
            out.push_str(&commas(&run, signed, before(1) == Some('/'), chars.get(i) == Some(&'/'), listed, form, notes)?);
        } else {
            out.push_str(&run);
        }
    }
    Ok(out)
}

// ---- Lists -----------------------------------------------------------------------------

const EVENS: [&str; 4] = ["evens", "even", "evs", "ev"];

pub fn starts_like_number(t: &str) -> bool {
    let t = t.strip_prefix(['+', '-']).unwrap_or(t);
    let t = t.strip_prefix('.').unwrap_or(t);
    t.starts_with(|c: char| c.is_ascii_digit())
}

pub fn ends_in_digit(t: &str) -> bool {
    t.ends_with(|c: char| c.is_ascii_digit())
}

/// Joins "5 to 2", "5 / 2", "+ 150", "40 %", "4/6 on" and "even money" to one token each.
pub fn tokens(item: &str) -> Vec<String> {
    let words: Vec<&str> = item.split_whitespace().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let low = words[i].to_lowercase();
        let next = words.get(i + 1).copied();
        let next_number = next.is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()));
        let prev_number = out.last().is_some_and(|p| starts_like_number(p) && ends_in_digit(p));
        match (low.as_str(), out.last_mut()) {
            ("to" | "/" | ":" | "in", Some(p)) if prev_number && next_number => {
                *p = format!("{p}{}{}", match low.as_str() { "to" => "/", w => w }, next.unwrap_or(""));
                i += 1;
            }
            ("%" | "percent" | "pct", Some(p)) if prev_number => p.push('%'),
            ("on", Some(p)) if prev_number && p.contains(['/', ':']) => p.push_str("on"),
            ("against", Some(p)) if prev_number && p.contains(['/', ':']) => {}
            ("money", Some(p)) if EVENS.contains(&p.to_lowercase().as_str()) => {}
            ("+" | "-" | "plus" | "minus", _) if next_number => {
                out.push(format!("{}{}", if matches!(low.as_str(), "+" | "plus") { '+' } else { '-' }, next.unwrap_or("")));
                i += 1;
            }
            _ => out.push(words[i].to_string()),
        }
        i += 1;
    }
    out
}

pub fn is_odds(token: &str) -> bool {
    let number = token.strip_suffix("on").unwrap_or(token).replacen("in", "", 1);
    starts_like_number(token) && !number.contains(char::is_alphabetic) || EVENS.contains(&token.to_lowercase().as_str())
}

const HELP: &str = "Write odds such as 5/2, 3.50, +250, -120, evens or 40%";

/// One item of the list: a value with or without a name, or several values between spaces.
fn item(text: &str, out: &mut Vec<(Option<String>, String)>, notes: &mut Notes) -> Result<(), String> {
    let text = text.trim().trim_matches(['"', '\'']).trim();
    let shown = shorten(text);
    let unclear = |two: &str| Err(format!("\"{shown}\" {two}"));
    let (label, body) = match split_label(text).map_err(|e| format!("\"{shown}\" {e}"))? {
        Some(l) => {
            if l.between_digits {
                notes.about(text, BETWEEN_DIGITS_NOTE);
            }
            (Some(l.name), l.odds)
        }
        None => (None, text),
    };
    let body = body.replace("-to-", "/");
    let parts = tokens(&body);
    let Some((last, before)) = parts.split_last() else {
        return Err(format!("\"{shown}\" has no odds. {HELP}."));
    };
    if let Some(label) = label {
        if !before.is_empty() {
            return Err(format!("\"{shown}\" has more than one value after the name. Put each name with its odds on its own line."));
        }
        out.push((Some(label.to_string()), last.clone()));
        return Ok(());
    }
    if parts.iter().all(|p| is_odds(p)) {
        for pair in parts.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if digits_only(a) && b.split_once('/').is_some_and(|(n, d)| digits_only(n) && digits_only(d) && (n.len(), n) < (d.len(), d)) {
                return unclear("could be a mixed number or two values. Write the first as one fraction, such as 5/2 for 2 1/2, or put a semicolon between two values.");
            }
            let front = a.trim_start_matches(['+', '-']);
            if digits_only(front) && front.len() < 4 && digits_only(b) && b.len() == 3 {
                return unclear("could be one number with a thousands space or two values. Write it without the space, or put a semicolon between two values.");
            }
        }
        out.extend(parts.into_iter().map(|p| (None, p)));
        return Ok(());
    }
    if !before.is_empty() && is_odds(last) && !before.iter().any(|p| p.contains(|c: char| c.is_ascii_digit())) {
        let name = before.join(" ");
        // "Spread -110" is a price, "Spread 3.5" is not.
        let american = last.strip_prefix(['+', '-']).is_some_and(|n| digits_only(n) && n.len() > 2);
        let line = ["o/u", "ou", "over/under", "total", "totals", "spread", "handicap", "asian handicap", "ah", "line", "points", "goals"];
        let low = name.to_lowercase();
        if matches!(low.as_str(), "over" | "under" | "o" | "u") || !american && !last.contains('/') && line.contains(&low.as_str()) {
            return unclear("could be a goal or points line, which is not odds. Write the odds after a colon, such as \"Over 2.5: 1.90\".");
        }
        out.push((Some(name), last.clone()));
        return Ok(());
    }
    Err(format!("\"{shown}\" could not be read. {HELP}. A name goes before a colon: \"Home: 2.10\"."))
}

/// "-110/-110" is two American prices, not a fraction.
fn split_signed(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, c) in s.char_indices() {
        let signed = c == '/' && s[i + 1..].trim_start_matches(' ').starts_with(['+', '-']);
        out.push(if signed { ';' } else { c });
    }
    out
}

/// The inside of a JSON array: every comma outside quotes separates. With a semicolon as well it
/// is an ordinary list in brackets, such as [2,10; 3,40].
fn array(inner: &str) -> String {
    let (mut out, mut quote, mut before) = (String::with_capacity(inner.len()), None, ',');
    for (i, c) in inner.char_indices() {
        // A quote counts only next to a comma or an end, unlike the one of O'Brien.
        let closes = || inner[i + c.len_utf8()..].trim_start().chars().next().map_or(true, |n| n == ',');
        match quote {
            None if matches!(c, '"' | '\'') && before == ',' => quote = Some(c),
            Some(q) if q == c && closes() => quote = None,
            _ => {}
        }
        if quote.is_none() && c == ';' {
            return inner.to_string();
        }
        out.push(if quote.is_none() && c == ',' { ';' } else { c });
        if !c.is_whitespace() {
            before = c;
        }
    }
    out
}

/// "X:3.40; 2:4": next to names, 2:4 is as likely a name with odds as a fraction.
fn check_unnamed(items: &[(Option<String>, String)]) -> Result<(), String> {
    if !items.iter().any(|(l, _)| l.as_deref().is_some_and(|l| !l.is_empty() && form_name(l).is_none())) {
        return Ok(());
    }
    for (i, (label, input)) in items.iter().enumerate() {
        if let (None, Some((a, b))) = (label, input.split_once(':')) {
            if digits_only(a) && digits_only(b) {
                return Err(format!("odds, value {}: \"{}\" {}", i + 1, shorten(input), name_or_fraction(a, b)));
            }
        }
    }
    Ok(())
}

pub fn values(odds: &str, form: &str, notes: &mut Notes) -> Result<Vec<Value>, String> {
    if odds.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("odds: this is too long. At most {MAX_CHARS} characters and {MAX_VALUES} values are possible."));
    }
    let clean: String = odds
        .chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\r'))
        .map(|c| match c {
            '\u{2212}' | '\u{2013}' | '\u{2014}' | '\u{2010}' | '\u{2011}' => '-',
            '\u{2044}' | '\u{2215}' => '/',
            '\t' | '\u{a0}' | '\u{202f}' | '\u{2009}' => ' ',
            c => c,
        })
        .collect();
    let clean = clean.trim();
    let clean = clean.strip_prefix('[').and_then(|c| c.strip_suffix(']')).map_or_else(|| clean.to_string(), array);
    let clean = without_commas(&split_signed(&clean), form, notes)?;
    let mut items = Vec::new();
    for line in clean.lines().map(|l| l.trim().trim_end_matches(';').trim_end()).filter(|l| !l.is_empty()) {
        for part in line.split(';') {
            let position = items.len() + 1;
            if part.trim().is_empty() {
                return Err(format!("odds: value {position} is empty. Remove the extra separator, or write the missing odds."));
            }
            item(part, &mut items, notes).map_err(|e| format!("odds: {e}"))?;
            if items.len() > MAX_VALUES {
                return Err(too_many());
            }
        }
    }
    if items.is_empty() {
        return Err(format!("odds is missing. {HELP}, or a list of them."));
    }
    check_unnamed(&items)?;
    let many = items.len() > 1;
    let mut out = Vec::with_capacity(items.len());
    for (i, (label, input)) in items.into_iter().enumerate() {
        // The token "6/4on" as it was written.
        let written = if input.ends_with("on") { input.replace("on", " on") } else { input.clone() };
        let own = label.as_deref().and_then(form_name);
        let (form, profit) = one(&input, own.unwrap_or(form), notes).map_err(|e| match many {
            true => format!("odds, value {}: \"{}\" {e}", i + 1, shorten(&written)),
            false => format!("odds: \"{}\" {e}", shorten(&written)),
        })?;
        let name = label.filter(|l| own.is_none() && !l.is_empty()).map(|l| shorten(&l));
        out.push(Value { name, input: written, form, profit });
    }
    Ok(out)
}

// ---- One value -------------------------------------------------------------------------

const DECIMAL_NOTE: &str = "read as decimal odds, which include the stake. For Hong Kong odds (profit only), set odds_format to hong_kong; for odds of 5 to 1, write 5/1.";
const RATIO_NOTE: &str = "read as fractional odds, with the profit first and the stake second, as in 5/2. If it is meant the other way round, swap the numbers.";

const COLON_NOTE: &str = "read as fractional odds, with the profit first and the stake second, as in 5/2. If it is meant the other way round, swap the numbers. If the number before the colon is a name, write \"1: 2.00\".";

/// 12:30, but not 10:11 and other usual fractions.
fn like_a_time(a: &str, b: &str) -> bool {
    let below = |s: &str, n: u32| digits_only(s) && s.len() < 3 && s.parse::<u32>().is_ok_and(|v| v < n);
    below(a, 24) && b.len() == 2 && below(b, 60) && !crate::CUSTOMARY.iter().any(|(_, _, name)| name.split_once('/') == Some((a, b)))
}

fn from_probability(p: &R) -> Result<R, String> {
    if p.is_zero() || *p >= R::one() {
        return Err("is not possible as a probability. It must be above 0% and below 100%.".into());
    }
    Ok(R::one() / p - R::one())
}

/// The form and the profit per 1 staked. The error completes `"text" ...`.
fn one(input: &str, form: &str, notes: &mut Notes) -> Result<(&'static str, R), String> {
    let (form, profit) = read(input, form, notes)?;
    if profit < frac(MIN_PROFIT.0, MIN_PROFIT.1) || profit > int(MAX_PROFIT) {
        return Err("is out of range. Possible are odds from 1/10000 to 1000000/1, which is 1.0001 to 1000001 as decimal odds.".into());
    }
    Ok((form, profit))
}

/// What is written decides; the form is only for plain numbers.
fn clear(name: &'static str, input: &str, wanted: &str, notes: &mut Notes) -> &'static str {
    if wanted != "auto" && wanted != name {
        notes.about(input, &format!("read as {}, as it is written, although odds_format is {wanted}.", reading(name)));
    }
    name
}

fn read(input: &str, wanted: &str, notes: &mut Notes) -> Result<(&'static str, R), String> {
    let low = input.to_lowercase();
    let plain = |e: String| format!("{e}. {HELP}.");
    if EVENS.contains(&low.as_str()) {
        return Ok(("evens", R::one()));
    }
    if let Some(p) = low.strip_suffix('%') {
        let p = number(p).map_err(plain)? / int(100);
        return Ok((clear("probability", input, wanted, notes), from_probability(&p)?));
    }
    if let Some((a, b)) = low.split_once("in") {
        let (a, b) = (number(a).map_err(plain)?, number(b).map_err(plain)?);
        if b.is_zero() {
            return Err("divides by 0.".into());
        }
        return Ok((clear("probability", input, wanted, notes), from_probability(&(a / b))?));
    }
    let (ratio, on) = match low.strip_suffix("on") {
        Some(r) => (r, true),
        None => (low.as_str(), false),
    };
    let sign = ratio.chars().next().filter(|c| matches!(c, '+' | '-'));
    let body = ratio.strip_prefix(['+', '-']).unwrap_or(ratio);
    if let Some(at) = body.find(['/', ':', '-']) {
        let (a, mark, b) = (&body[..at], body.as_bytes()[at], &body[at + 1..]);
        let share = wanted == "probability" && mark == b'/' && !on;
        if mark != b'-' && a.contains('.') && b.contains('.') {
            return Err("could be two decimal prices or one fraction. Put a semicolon between two values, or write the fraction with whole numbers.".into());
        }
        // 2.5/1 is 2.5 to 1. No bookmaker prints 1/2.10.
        if mark != b'-' && !share && (b.contains('.') || a.contains('.') && b != "1") {
            return Err("is unclear, because one part of the fraction has a decimal point. Write a fraction with whole numbers, such as 5/2, or a decimal price on its own, such as 2.10. A name needs a letter or a space after its colon, as in \"1: 2.10\".".into());
        }
        if sign.is_some() {
            return Err(format!("has a sign, but fractional odds have none. Write {}, or American odds such as +150 or -120.", shorten(body)));
        }
        // 5-100 is rather 5 and -100, and 2.5-3.5 a range.
        if mark == b'-' && (a.contains('.') || b.contains('.') || b.len() > 2) {
            return Err("could be fractional odds, a range or two values. Write fractional odds with a slash, such as 5/2, and put semicolons between values.".into());
        }
        if mark == b':' && !on && like_a_time(a, b) {
            return Err(format!("could be a time of day. If it is odds, write {a}/{b}."));
        }
        let (first, second) = (a, b);
        let (a, b) = (number(a).map_err(plain)?, number(b).map_err(plain)?);
        if a.is_zero() || b.is_zero() {
            return Err("contains a 0. Both parts of fractional odds must be above 0.".into());
        }
        if share {
            if a < b {
                notes.about(input, "read as a probability, because odds_format is probability. As fractional odds it is something else.");
            }
            return Ok(("probability", from_probability(&(a / b))?));
        }
        match mark {
            b':' => notes.about(input, COLON_NOTE),
            b'-' => notes.about(input, RATIO_NOTE),
            _ if first.contains('.') => notes.about(input, "read as fractional odds to 1: the profit for every 1 staked. For decimal odds write the number on its own."),
            _ => {}
        }
        if on {
            if a < b {
                return Err(format!("could be the odds-on price {first}/{second}, or that fraction turned round. Write {first}/{second} ({} as decimal odds) or {second}/{first} ({}).", text(&(R::one() + &a / &b), 2, 4), text(&(R::one() + &b / &a), 2, 4)));
            }
            notes.about(input, "\"on\" turns the fraction round: 6/4 on is 4/6.");
        }
        return Ok((clear("fractional", input, wanted, notes), if on { b / a } else { a / b }));
    }
    if on {
        return Err(format!("could not be read. {HELP}."));
    }
    let v = number(body).map_err(plain)?;
    let shown = shorten(body);
    let hundred = int(100);
    if v.is_zero() {
        return Err(format!("is 0, which is not possible in any form of odds. {HELP}."));
    }
    let positive = sign.is_none() || sign == Some('+');
    let american = |v: &R| if positive { v / int(100) } else { int(100) / v };
    Ok(match (wanted, sign) {
        ("auto", Some(s)) if v < hundred => {
            if s == '-' && v <= R::one() {
                notes.about(input, "read as Malay odds, the only form with values from -1 to 0. A point spread is not odds.");
                return Ok(("malay", R::one() / v));
            }
            let other = if s == '-' {
                format!("If it is Indonesian odds, set odds_format to indonesian (this is then {} as decimal odds).", text(&(R::one() + R::one() / &v), 2, 4))
            } else {
                format!("If it is Hong Kong, Indonesian or Malay odds, set odds_format (this is then {} as decimal odds).", text(&(R::one() + &v), 2, 4))
            };
            return Err(format!("is not possible as American odds, which are +100 and up or -100 and down. {other} A point spread such as -3.5 is not odds."));
        }
        ("auto" | "american", Some(_)) if v >= hundred => {
            if !positive && v == hundred {
                notes.about(input, "the same as +100: evens.");
            }
            ("american", american(&v))
        }
        ("american", _) if v < hundred => return Err("is not possible as American odds, which are +100 and up or -100 and down.".into()),
        ("american", _) => {
            notes.about(input, "read as positive American odds, because there is no sign. Write a minus for a favourite.");
            ("american", american(&v))
        }
        ("auto", None) if v < R::one() => {
            return Err(format!("could be Hong Kong or Malay odds ({} as decimal odds) or a probability of {}%. Set odds_format to hong_kong, malay or probability.", text(&(R::one() + &v), 2, 4), text(&(&v * &hundred), 0, 4)));
        }
        ("auto", None) if v == R::one() => return Err("is not possible as decimal odds, because they include the stake. For even money write evens, 1/1 or 2.00; for a probability write 1%.".into()),
        ("auto", None) if v >= hundred && digits_only(body) => {
            return Err(format!("could be American or decimal odds. Write +{shown} ({} as decimal odds) or -{shown} ({}), or for decimal odds write {shown}.0 or set odds_format to decimal.", text(&(R::one() + &v / &hundred), 2, 4), text(&(R::one() + &hundred / &v), 2, 4)));
        }
        ("auto", None) => {
            notes.about(input, DECIMAL_NOTE);
            ("decimal", v - R::one())
        }
        ("decimal", Some(_)) => return Err("has a sign, but decimal odds have none. Remove the sign, or set odds_format to auto or american.".into()),
        ("decimal", None) if v <= R::one() => return Err("is not possible as decimal odds. They include the stake, so they are above 1.".into()),
        ("decimal", None) => ("decimal", v - R::one()),
        ("fractional", None) => {
            notes.about(input, "read as fractional odds to 1, such as 5/1 for 5.");
            ("fractional", v)
        }
        ("fractional", Some(_)) => return Err("has a sign, but fractional odds have none. Write odds such as 5/2.".into()),
        ("hong_kong" | "indonesian", Some(s)) if v >= hundred => {
            let own = if wanted == "indonesian" { format!("As Indonesian odds, that price is {s}{}.", text(&(&v / &hundred), 2, 4)) } else { "Hong Kong odds are the profit per 1 staked, such as 2.50.".into() };
            return Err(format!("is written like American odds, with a sign and 100 or more. Set odds_format to american ({} as decimal odds). {own}", text(&(R::one() + american(&v)), 2, 4)));
        }
        ("hong_kong", _) if !positive => return Err("is not possible as Hong Kong odds, which are above 0.".into()),
        ("hong_kong", _) => ("hong_kong", v),
        ("indonesian", _) if v < R::one() => return Err("is not possible as Indonesian odds, which are 1 and up or -1 and down.".into()),
        ("indonesian", _) => ("indonesian", if positive { v } else { R::one() / v }),
        ("malay", _) if v > R::one() => return Err("is not possible as Malay odds, which are from -1 to 1.".into()),
        ("malay", _) => ("malay", if positive { v } else { R::one() / v }),
        (_, Some(_)) => return Err("has a sign, but a probability has none. Write 40% or 0.40.".into()),
        // probability
        _ if v == R::one() => return Err("could be 1% or 100%. Write 1% for the first; 100% has no odds.".into()),
        _ if v < R::one() => {
            notes.about(input, "read as a share of 1, such as 40% for 0.40. Write a percent sign for a probability below 1%.");
            ("probability", from_probability(&v)?)
        }
        _ => {
            notes.about(input, "read as a percentage.");
            ("probability", from_probability(&(v / hundred))?)
        }
    })
}

/// A form in words.
pub fn reading(form: &str) -> &'static str {
    match form {
        "decimal" => "decimal odds",
        "fractional" => "fractional odds",
        "american" => "American odds",
        "hong_kong" => "Hong Kong odds",
        "indonesian" => "Indonesian odds",
        "malay" => "Malay odds",
        "evens" => "evens",
        _ => "a probability",
    }
}
