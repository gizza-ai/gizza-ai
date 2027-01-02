//! Reads the few accepted forms of an availability, a list of them, a downtime and a period.
//! Everything else is refused with an example.
use crate::{show, Q};
use gizza_ai_number_text::{read as number, shorten};
use num_bigint::BigInt;
use num_traits::{One, Signed, Zero};

/// Most decimals of a percentage.
const DECIMALS: usize = 12;
const MAX_PERIOD_DAYS: i64 = 3660;

fn whole(n: i64) -> Q {
    Q::from_integer(n.into())
}

/// Plain decimal text, such as `-12.5`, as a fraction.
pub fn exact(plain: &str) -> Q {
    let (w, f) = plain.split_once('.').unwrap_or((plain, ""));
    let digits: BigInt = format!("{w}{f}").parse().unwrap_or_default();
    Q::new(digits, BigInt::from(10).pow(f.len() as u32))
}

/// Other spaces, percent signs, minus signs and apostrophes from copied text.
fn tidy(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .map(|c| match c {
            '\u{ff05}' => '%',
            '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' => '-',
            '\u{2019}' => '\'',
            '\n' | '\r' | '\t' => c,
            c if c.is_whitespace() => ' ',
            c => c,
        })
        .collect()
}

// ---------------------------------------------------------------- availability

/// How a number without a sign was read, collected for one note each.
#[derive(Default)]
struct Bare {
    percentages: Vec<String>,
    fractions: Vec<String>,
}

fn add(list: &mut Vec<String>, item: String) {
    if !list.contains(&item) {
        list.push(item);
    }
}

fn some(list: &[String]) -> String {
    let more = list.len().saturating_sub(5);
    let first = list[..list.len().min(5)].join("; ");
    if more > 0 { format!("{first}; and {more} more") } else { first }
}

/// One availability or a list. `list` is for series and parallel, where several are expected.
pub fn availabilities(text: &str, list: bool, max: usize, notes: &mut Vec<String>) -> Result<Vec<Q>, String> {
    let text = tidy(text);
    if text.trim().is_empty() {
        return Err(if list { "value: enter the availabilities, such as 99.9%; 99.95%.".into() } else { "value: enter an availability, such as 99.9%.".to_string() });
    }
    let mut out = Vec::new();
    let mut bare = Bare::default();
    for item in split(&text, list, notes)? {
        let (count, rest) = counted(&item)?;
        if count > 1 && !list {
            return Err(format!("value: \"{}\" is more than one availability. Choose the mode series or parallel to combine them.", shorten(&item, 40)));
        }
        let value = availability(rest, count > 0, &mut bare, notes)?;
        let count = count.max(1);
        if list && out.len() + count > max {
            let advice = if max == crate::MAX_PARALLEL { "in parallel" } else { "in series" };
            return Err(format!("value: there are more than {max} components, the most {advice}. Leave some out."));
        }
        out.extend(std::iter::repeat_n(value, count));
    }
    if !bare.percentages.is_empty() {
        notes.push(format!("Without a % sign, a number above 1 is read as a percentage: {}.", some(&bare.percentages)));
    }
    if !bare.fractions.is_empty() {
        notes.push(format!("Without a % sign, a number of 1 or less is read as a fraction: {}. For a percentage of 1 or less, add the sign, as in 0.5%.", some(&bare.fractions)));
    }
    Ok(out)
}

/// Splits at line breaks, tabs, semicolons, and commas that are not between two digits.
/// `99,95` stays one number. With a point in it, as in `99.9,99.95`, the comma separates.
fn split(text: &str, list: bool, notes: &mut Vec<String>) -> Result<Vec<String>, String> {
    let mut items: Vec<String> = Vec::new();
    for line in text.split(['\n', '\r']) {
        let chars: Vec<char> = line.chars().collect();
        let mut parts = vec![String::new()];
        for (i, c) in chars.iter().enumerate() {
            let digit = |j: Option<usize>| j.and_then(|j| chars.get(j)).is_some_and(char::is_ascii_digit);
            let cut = match c {
                ';' | '\t' => true,
                ',' => !(digit(i.checked_sub(1)) && digit(Some(i + 1))),
                _ => false,
            };
            match (cut, parts.last_mut()) {
                (false, Some(last)) => last.push(*c),
                _ => parts.push(String::new()),
            }
        }
        if parts.last().is_some_and(|p| p.trim().is_empty()) {
            parts.pop();
        }
        if parts.iter().any(|p| p.trim().is_empty()) {
            return Err(format!("value: \"{}\" has an empty entry. Put one separator between two values: 99.9%; 99.95%.", shorten(line.trim(), 40)));
        }
        items.extend(parts.iter().map(|p| p.trim().to_string()));
    }
    let mut out: Vec<String> = Vec::new();
    let mut commas: Vec<String> = Vec::new();
    for item in items {
        match (item.matches(',').count(), item.contains('.')) {
            (0, _) => out.push(item),
            (_, true) => out.extend(item.split(',').map(|p| p.trim().to_string())),
            (1, _) => {
                commas.push(item.clone());
                out.push(item);
            }
            _ => return Err(format!("value: \"{}\" can be split in more than one way. Use a point as the decimal mark and a semicolon between values: 99.9; 99.95.", shorten(&item, 40))),
        }
    }
    if out.is_empty() {
        return Err("value: there is no availability. Write for example 99.9%.".into());
    }
    if let Some(first) = commas.first().filter(|_| list) {
        let shown = shorten(first, 40);
        if out.iter().any(|i| i.contains('.')) {
            return Err(format!("value: \"{shown}\" can be one number or two, because other values have a decimal point. Use a point as the decimal mark and a semicolon between values: 99.9; 99.95."));
        }
        notes.push(format!("A comma between two digits is read as the decimal mark: \"{shown}\" is one availability. Separate two values with a semicolon."));
    }
    Ok(out)
}

/// `2 x 99%` and `99% x 2`. The count is 0 if there is none.
fn counted(item: &str) -> Result<(usize, &str), String> {
    let cross = |c: char| matches!(c, 'x' | 'X' | '×' | '*');
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let found = match (item.split_once(cross), item.rsplit_once(cross)) {
        (Some((n, rest)), _) if digits(n.trim()) => Some((n.trim(), rest.trim())),
        (_, Some((rest, n))) if digits(n.trim()) => Some((n.trim(), rest.trim())),
        _ => None,
    };
    let Some((n, rest)) = found else { return Ok((0, item)) };
    match n.parse::<usize>() {
        Ok(0) => Err(format!("value: \"{}\" has a count of 0. Leave that entry out.", shorten(item, 40))),
        // The limit for the whole list is checked later.
        Ok(count) if count <= 1000 => Ok((count, rest)),
        _ => Err(format!("value: the count in \"{}\" is too large. At most {} components in series and {} in parallel.", shorten(item, 40), crate::MAX_SERIES, crate::MAX_PARALLEL)),
    }
}

fn availability(item: &str, has_count: bool, bare: &mut Bare, notes: &mut Vec<String>) -> Result<Q, String> {
    let shown = shorten(item, 40);
    if let Some(value) = nines(item, notes)? {
        return Ok(value);
    }
    let lower = item.to_ascii_lowercase();
    let body = lower.strip_suffix('%').or_else(|| lower.strip_suffix("percent")).map(str::trim);
    let sign = body.is_some();
    let body = body.unwrap_or(lower.trim());
    let unread = || {
        let looks_like_time = (body.contains(':') && body.chars().all(|c| c.is_ascii_digit() || c == ':')) || downtime(item, &mut Vec::new()).is_ok_and(|_| body.ends_with(|c: char| c.is_ascii_alphabetic()));
        if looks_like_time {
            return format!("value: \"{shown}\" is a time, not an availability. Choose the mode downtime-to-availability.");
        }
        let two = body.split([' ', '%']).filter(|p| p.starts_with(|c: char| c.is_ascii_digit())).count() > 1;
        if two {
            return format!("value: \"{shown}\" has more than one number. Separate availabilities with a semicolon or a line break: 99.9%; 99.95%.");
        }
        format!("value: \"{shown}\" is not an availability. Write only the number, such as 99.9%, 0.999 or \"three nines\", without names or other words.")
    };
    if !body.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | '+')) {
        return Err(unread());
    }
    // An availability has no thousands, so a comma is the decimal mark: 99,999 is 99.999.
    let plain = number(&body.replace(',', ".")).map_err(|_| unread())?.plain;
    let value = exact(&plain);
    if value.is_negative() {
        return Err(format!("value: \"{shown}\" is below 0. An availability is between 0% and 100%."));
    }
    if value > whole(100) {
        return Err(format!("value: \"{shown}\" is above 100. An availability is between 0% and 100%, such as 99.9%."));
    }
    if has_count && !sign {
        return Err(format!("value: \"{shown}\" with a count needs a % sign, so that it is clear which number is the count: 2 x 99.9%."));
    }
    let fraction = !sign && value <= Q::one();
    let up = if fraction { value.clone() } else { &value / whole(100) };
    let (percent, fits) = show::decimal(&(&up * whole(100)), DECIMALS);
    if !fits {
        return Err(format!("value: \"{shown}\" has too many decimals. Use at most {DECIMALS} decimals for a percentage."));
    }
    if fraction && !value.is_zero() {
        add(&mut bare.fractions, format!("{} = {percent}%", show::decimal(&value, DECIMALS + 2).0));
    } else if !sign && !value.is_zero() {
        add(&mut bare.percentages, format!("{percent}%"));
    }
    if sign && value.is_positive() && value <= Q::one() {
        let note = format!("{percent}% is read as a percentage, as written. If you mean the fraction {percent}, leave out the % sign.");
        add(notes, note);
    }
    Ok(up)
}

/// `three nines`, `4 nines`, `five 9s`, `four and a half nines`, `3.5 nines`.
fn nines(item: &str, notes: &mut Vec<String>) -> Result<Option<Q>, String> {
    const WORDS: [&str; 12] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    let lower = item.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    // four-and-a-half nines, but not -3 nines
    let text: String = chars
        .iter()
        .enumerate()
        .map(|(i, c)| if *c == '-' && i > 0 && chars[i - 1].is_alphabetic() { ' ' } else { *c })
        .collect();
    let words: Vec<&str> = text.split_whitespace().collect();
    let Some((last, count)) = words.split_last() else { return Ok(None) };
    if !matches!(*last, "nines" | "nine" | "9s" | "9's") || (*last == "nine" && count.is_empty()) {
        return Ok(None);
    }
    let shown = shorten(item, 40);
    let wrong = || format!("value: \"{shown}\" could not be read. Write one to twelve nines, such as \"three nines\", \"3 nines\" or \"four and a half nines\", or the percentage.");
    let (n, half) = match count {
        [n] => match n.split_once('.') {
            Some((n, "5")) => (*WORDS.get(n.parse::<usize>().map_err(|_| wrong())?.wrapping_sub(1)).ok_or_else(wrong)?, true),
            Some(_) => return Err(wrong()),
            None => (*n, false),
        },
        [n, "and", "a", "half"] => (*n, true),
        _ => return Err(wrong()),
    };
    let n = match WORDS.iter().position(|w| *w == n) {
        Some(i) => i + 1,
        None if n.bytes().all(|b| b.is_ascii_digit()) => n.parse().ok().filter(|n| (1..=12).contains(n)).ok_or_else(wrong)?,
        None => return Err(wrong()),
    };
    let mut down = Q::new(BigInt::one(), BigInt::from(10).pow(n as u32));
    let mut extra = String::new();
    if half {
        down /= whole(2);
        extra = format!(", the usual meaning of a half (on a logarithmic scale it is {n}.3 nines)");
    }
    let up = Q::one() - down;
    add(notes, format!("\"{shown}\" is read as {}%{extra}.", show::percent(&up).0));
    Ok(Some(up))
}

// ---------------------------------------------------------------- times

const UNITS: [(&str, &[&str], i64); 6] = [
    ("weeks", &["w", "wk", "wks", "week", "weeks"], 604_800_000),
    ("days", &["d", "day", "days"], 86_400_000),
    ("hours", &["h", "hr", "hrs", "hour", "hours"], 3_600_000),
    ("minutes", &["m", "min", "mins", "minute", "minutes"], 60_000),
    ("seconds", &["s", "sec", "secs", "second", "seconds"], 1000),
    ("milliseconds", &["ms", "millisecond", "milliseconds"], 1),
];

/// Capital M and MS can be months, minutes, mega- or milliseconds.
fn unit(word: &str) -> Option<usize> {
    let lower = word.to_ascii_lowercase();
    if matches!(lower.as_str(), "m" | "ms") && word != lower {
        return None;
    }
    UNITS.iter().position(|(_, names, _)| names.contains(&lower.as_str()))
}

/// A downtime in seconds: `43m12s`, `4h`, `90 min`, `1:30`, `0:43:12`.
pub fn downtime(text: &str, notes: &mut Vec<String>) -> Result<Q, String> {
    let text = tidy(text);
    let text = text.trim();
    let shown = shorten(text, 40);
    if text.is_empty() {
        return Err("value: enter a downtime, such as 43m12s, 4h or 90 min.".into());
    }
    if text.ends_with('%') {
        return Err(format!("value: \"{shown}\" is a percentage, not a downtime. Choose the mode availability-to-downtime, or write a time such as 43m12s."));
    }
    if text.starts_with('-') {
        return Err(format!("value: \"{shown}\" is below 0. Write a downtime of 0 or more, such as 43m12s."));
    }
    if text == "0" {
        return Ok(Q::zero());
    }
    if text.contains(':') {
        return clock(text, notes).ok_or_else(|| {
            format!("value: \"{shown}\" could not be read. Write hours and minutes as 1:30, hours, minutes and seconds as 1:30:00, or use units: 1h30m.")
        });
    }
    parts(text, notes).map_err(|e| format!("value: {e}"))
}

/// h:mm or h:mm:ss
fn clock(text: &str, notes: &mut Vec<String>) -> Option<Q> {
    let fields: Vec<&str> = text.split(':').collect();
    let (first, rest) = fields.split_first()?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(first) || first.len() > 5 || !matches!(rest.len(), 1 | 2) || rest.iter().any(|f| !digits(f) || f.len() != 2) {
        return None;
    }
    let n: Vec<i64> = fields.iter().filter_map(|f| f.parse().ok()).collect();
    if n[1..].iter().any(|v| *v > 59) {
        return None;
    }
    if let [h, m] = n[..] {
        notes.push(format!("\"{text}\" is read as hours and minutes: {h} h {m} min. For minutes and seconds, write {h}m{m}s."));
    }
    Some(whole(n[0] * 3600 + n[1] * 60 + n.get(2).copied().unwrap_or(0)))
}

/// Numbers with units, the largest unit first.
fn parts(text: &str, notes: &mut Vec<String>) -> Result<Q, String> {
    let shown = shorten(text, 40);
    let example = "Write for example 43m12s, 4h, 90 min or 1 day 2 hours";
    let mut total = Q::zero();
    let mut previous: Option<usize> = None;
    let mut decimals = false;
    let mut rest = text;
    while !rest.is_empty() {
        if previous.is_some() {
            // 2 hours, 5 minutes and 3 seconds
            rest = rest.strip_prefix(',').unwrap_or(rest).trim_start();
            rest = rest.strip_prefix("and ").unwrap_or(rest).trim_start();
        }
        let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(rest.len());
        let (digits, after) = rest.split_at(end);
        if !digits.ends_with(|c: char| c.is_ascii_digit()) || digits.starts_with(',') {
            return Err(format!("\"{shown}\" is not a time. {example}, without other words."));
        }
        let after = after.trim_start();
        let end = after.find(|c: char| !c.is_alphabetic()).unwrap_or(after.len());
        let (word, after) = after.split_at(end);
        if word.is_empty() {
            return Err(format!("\"{}\" in \"{shown}\" has no unit. Add it, such as {digits} min or {digits} h.", shorten(digits, 20)));
        }
        let Some(i) = unit(word) else {
            return Err(match word {
                "M" => format!("\"M\" in \"{shown}\" can be minutes or months. Write min for minutes."),
                "MS" | "Ms" | "mS" => format!("\"{word}\" in \"{shown}\" is not a unit. Write ms for milliseconds."),
                _ if ["month", "months", "year", "years"].contains(&word.to_ascii_lowercase().as_str()) => {
                    format!("\"{word}\" in \"{shown}\" has no fixed length. Write the time in days, such as 30 days.")
                }
                _ => format!("\"{}\" in \"{shown}\" is not a unit of time here. Use w, d, h, min, s or ms. {example}.", shorten(word, 20)),
            });
        };
        let (name, _, size) = UNITS[i];
        let read = time_number(digits).ok_or_else(|| {
            format!("\"{}\" in \"{shown}\" could not be read as one number. Write at most 15 digits without separators, and at most 6 decimals, such as 1.5 h.", shorten(digits, 20))
        })?;
        let value = exact(&read.0);
        if let Some(p) = previous {
            let (larger, _, larger_size) = UNITS[p];
            if p >= i {
                return Err(format!("\"{shown}\" has {name} after {larger}. Use each unit once, the largest first, and add up separate outages: {example}."));
            }
            if decimals || &value * whole(size) >= whole(larger_size) {
                return Err(format!("\"{shown}\" can be one time or the same time twice. Write one time, such as 1h30m or 90 min."));
            }
        }
        decimals = !value.is_integer();
        notes.extend(read.1);
        total += value * Q::new(size.into(), 1000.into());
        previous = Some(i);
        rest = after.trim_start();
    }
    Ok(total)
}

/// Plain text and the note about `1,500`. `2000,000` is refused.
fn time_number(text: &str) -> Option<(String, Option<String>)> {
    let read = number(text).ok()?;
    let after_comma = text.rsplit_once(',').filter(|_| !text.contains('.'));
    if let Some((before, after)) = after_comma {
        if read.note.is_none() && text.matches(',').count() == 1 && after.len() > 2 && before != "0" {
            return None;
        }
    }
    let (w, f) = read.plain.split_once('.').unwrap_or((&read.plain, ""));
    (w.len() + f.len() <= 15 && f.len() <= 6).then_some((read.plain, read.note))
}

#[derive(Debug, Clone)]
pub struct Period {
    pub name: String,
    pub length: String,
    /// For a sentence: `a month of 30 days`.
    pub phrase: String,
    pub seconds: Q,
}

/// Day, week, month and year. The last two have a length that differs by convention.
pub fn standard(month: &Q, year: &Q) -> Vec<Period> {
    let make = |name: &str, length: String, phrase: String, days: Q| Period { name: name.into(), length, phrase, seconds: days * whole(86400) };
    let days = |d: &Q| format!("{} days", show::decimal(d, 6).0);
    vec![
        make("day", "24 hours".into(), "a day".into(), whole(1)),
        make("week", "7 days".into(), "a week".into(), whole(7)),
        make("month", days(month), format!("a month of {}", days(month)), month.clone()),
        make("year", days(year), format!("a year of {}", days(year)), year.clone()),
    ]
}

pub fn period(text: &str, month: &Q, year: &Q, notes: &mut Vec<String>) -> Result<Period, String> {
    let text = tidy(text);
    let text = text.trim();
    let shown = shorten(text, 40);
    let advice = "Write day, week, month, year, or a length such as 90 days or 12 hours.";
    let lower = text.to_ascii_lowercase();
    let name = match lower.as_str() {
        "" => "month",
        "1 day" => "day",
        "hour" | "hourly" => "1 hour",
        "1 week" => "week",
        "1 month" => "month",
        "1 year" => "year",
        other => other,
    };
    if let Some(p) = standard(month, year).into_iter().find(|p| p.name == name) {
        return Ok(p);
    }
    if text.chars().count() > 100 {
        return Err(format!("period: the text is longer than 100 characters. {advice}"));
    }
    if text.contains(':') || text.starts_with('-') {
        return Err(format!("period: \"{shown}\" could not be read. {advice}"));
    }
    if lower.ends_with('m') {
        return Err(format!("period: \"m\" in \"{shown}\" can be minutes or months. Write min for minutes, or a number of days for months, such as 90 days."));
    }
    if lower.contains("month") || lower.contains("year") || lower.contains("quarter") {
        return Err(format!("period: \"{shown}\" has no fixed length. Write it in days, such as 90 days, or use month or year alone."));
    }
    let text = if name == "1 hour" { name } else { text };
    let seconds = parts(text, notes).map_err(|e| format!("period: {e} {advice}"))?;
    if seconds < Q::one() || seconds > whole(MAX_PERIOD_DAYS * 86400) {
        return Err(format!("period: \"{shown}\" is out of range. Use 1 second to {MAX_PERIOD_DAYS} days."));
    }
    let days = &seconds / whole(86400);
    let name = if days.is_one() {
        "24 hours".to_string()
    } else if days.is_integer() {
        format!("{days} days")
    } else {
        show::span(&seconds).0
    };
    Ok(Period { length: name.clone(), phrase: name.clone(), name, seconds })
}

/// The days in a month or a year.
pub fn days(field: &str, text: &str, default: i64, min: i64, max: i64) -> Result<Q, String> {
    let text = tidy(text);
    let text = text.trim();
    if text.is_empty() {
        return Ok(whole(default));
    }
    let plain = text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',')).then(|| number(&text.replace(',', ".")).ok()).flatten();
    let value = plain.filter(|n| n.plain.split_once('.').is_none_or(|(_, f)| f.len() <= 6)).map(|n| exact(&n.plain));
    value.filter(|v| *v >= whole(min) && *v <= whole(max)).ok_or_else(|| {
        let other = if field == "month_days" { "30 or 30.4375" } else { "365 or 365.25" };
        format!("{field}: \"{}\" is not a number of days from {min} to {max}, with at most 6 decimals. Write for example {other}.", shorten(text, 40))
    })
}
