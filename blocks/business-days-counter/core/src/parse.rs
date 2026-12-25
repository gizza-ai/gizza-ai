//! Reads dates, the holiday list and the days off.

use super::{Weekend, DAY_NAMES, MAX_CHARS, MAX_HOLIDAYS, MAX_HOLIDAY_CHARS, MAX_YEAR, MIN_YEAR};
use chrono::{Datelike, Days, NaiveDate};

const MONTHS: [&str; 12] = [
    "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november",
    "december",
];

/// How some input was read, for the notes in the result.
#[derive(Default)]
pub struct Readings {
    /// A time of day was left out.
    pub time: bool,
    /// The first ambiguous date with dots, and the date it was read as.
    pub dots: Option<(String, NaiveDate)>,
    /// `today` and the like, and the date it stands for.
    pub relative: Vec<(&'static str, NaiveDate)>,
}

/// The text for an error message, shortened if it is long.
pub fn quote(s: &str) -> String {
    let mut short: String = s.chars().take(40).collect();
    if short.len() < s.len() {
        short.push('…');
    }
    format!("{short:?}")
}

/// Full-width characters, typographic dashes and unusual spaces to plain ones.
fn narrow(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
        '\n' | '\r' => c,
        c if c.is_whitespace() => ' ',
        _ => c,
    }
}

fn invisible(c: char) -> bool {
    matches!(c, '\u{FEFF}' | '\u{200B}'..='\u{200F}')
}

fn clean(text: &str) -> String {
    let plain: String = text.chars().filter(|c| !invisible(*c)).map(narrow).collect();
    plain.trim().to_string()
}

fn clean_field(text: &str, name: &str) -> Result<String, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is longer than {MAX_CHARS} characters."));
    }
    Ok(clean(text))
}

/// `start_date` or `end_date`.
pub fn end_point(text: &str, name: &str, today: Option<NaiveDate>, seen: &mut Readings) -> Result<NaiveDate, String> {
    let text = clean_field(text, name)?;
    if text.is_empty() {
        return Err(format!("Enter {name}, such as 2026-01-05."));
    }
    let relative = match text.to_ascii_lowercase().as_str() {
        "today" => Some(("today", 0)),
        "tomorrow" => Some(("tomorrow", 1)),
        "yesterday" => Some(("yesterday", -1)),
        _ => None,
    };
    let date = match relative {
        Some((word, shift)) => {
            let date = today
                .and_then(|d| if shift < 0 { d.checked_sub_days(Days::new(1)) } else { d.checked_add_days(Days::new(shift as u64)) })
                .ok_or_else(|| format!("{name}: the current date is not available here. Write the date, such as 2026-01-05."))?;
            seen.relative.push((word, date));
            date
        }
        None => read_date(&text, seen).map_err(|e| format!("{name}: {e}"))?,
    };
    Ok(date)
}

/// Every date in the list, in the order given, duplicates included.
pub fn holidays(text: &str, seen: &mut Readings) -> Result<Vec<NaiveDate>, String> {
    if text.chars().nth(MAX_HOLIDAY_CHARS).is_some() {
        return Err(format!("holidays is longer than {MAX_HOLIDAY_CHARS} characters. List at most {MAX_HOLIDAYS} dates."));
    }
    // A tab separates the cells of a pasted spreadsheet row.
    let text = clean(&text.replace('\t', "\n"));
    let mut dates = Vec::new();
    for line in text.split(['\n', '\r', ';']) {
        // {"2006/1/2","2006/1/16"} is how a spreadsheet formula writes a list.
        let wrapping = |c: char| c == ' ' || matches!(c, '"' | '\'' | '{' | '}' | '[' | ']');
        let parts: Vec<&str> = line.split(',').map(|p| p.trim_matches(wrapping)).collect();
        let mut i = 0;
        while let Some(part) = parts.get(i) {
            if part.is_empty() {
                i += 1;
                continue;
            }
            if dates.len() == MAX_HOLIDAYS {
                return Err(format!("holidays has more than {MAX_HOLIDAYS} dates. Leave out those outside your start and end date."));
            }
            // "July 4, 2026" and "Wednesday, March 5, 2025" have commas of their own.
            let (date, used) = match read_date(part, seen) {
                Ok(date) => (date, 1),
                Err(e) => (2..=3)
                    .filter_map(|n| Some((read_date(&parts.get(i..i + n)?.join(", "), seen).ok()?, n)))
                    .next()
                    .ok_or_else(|| {
                        // "Saturday, July 3, 2026" is a Friday: say that, not that "Saturday" is no date.
                        let e = (2..=3)
                            .filter_map(|n| read_date(&parts.get(i..i + n)?.join(", "), seen).err())
                            .find(|e| e.contains("leave out the weekday"))
                            .unwrap_or(e);
                        format!("holidays, date {}: {e} The list takes full dates only, separated by commas, semicolons or new lines, without names, ranges or countries.", dates.len() + 1)
                    })?,
            };
            dates.push(date);
            i += used;
        }
    }
    Ok(dates)
}

// ---- One date ----

enum Word<'a> {
    Number(&'a str),
    Letters(&'a str),
    Separator(char),
}

/// Runs of digits, runs of letters, and single other characters.
fn words(text: &str) -> Vec<Word<'_>> {
    let mut words = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let same = |x: char| (c.is_ascii_digit() && x.is_ascii_digit()) || (c.is_alphabetic() && x.is_alphabetic());
        let len = rest.find(|x| !same(x)).filter(|n| *n > 0);
        let len = len.unwrap_or(if same(c) { rest.len() } else { c.len_utf8() });
        let (word, after) = rest.split_at(len);
        words.push(match c {
            _ if c.is_ascii_digit() => Word::Number(word),
            _ if c.is_alphabetic() => Word::Letters(word),
            _ => Word::Separator(c),
        });
        rest = after;
    }
    words
}

/// The number of a day from Monday = 0. From two letters on: Mo, Tues, Weds, Sundays.
fn day_number(word: &str) -> Option<usize> {
    let word = word.to_ascii_lowercase();
    let find = |w: &str| (w.len() >= 2).then(|| DAY_NAMES.iter().position(|d| d.to_ascii_lowercase().starts_with(w)))?;
    find(&word).or_else(|| find(word.strip_suffix('s')?))
}

fn read_date(all: &str, seen: &mut Readings) -> Result<NaiveDate, String> {
    let q = quote(all);
    let bad = || format!("{q} cannot be read as one date. Write it as 2026-01-05 or 5 January 2026.");
    let (text, time) = split_time(all)?;
    let far_year = text.split(|c: char| !c.is_ascii_digit()).any(|n| n.len() > 4);
    let no_year = || {
        if far_year {
            return format!("{q}: the year must be from {MIN_YEAR} to {MAX_YEAR}. Write the date as 2026-01-05.");
        }
        format!("{q} has no year with four digits. Write a full date, such as 2026-01-05.")
    };

    let mut numbers: Vec<&str> = Vec::new();
    let mut marks: Vec<char> = Vec::new();
    let mut month = None;
    let mut day_name = None;
    let mut after_number = false;
    for word in words(text) {
        let was_number = std::mem::replace(&mut after_number, matches!(word, Word::Number(_)));
        match word {
            Word::Number(n) => numbers.push(n),
            Word::Separator(' ' | ',') => {}
            Word::Separator(c @ ('-' | '/' | '.')) if !(numbers.is_empty() && month.is_none() && day_name.is_none()) => marks.push(c),
            Word::Separator(_) => return Err(bad()),
            Word::Letters(w) => {
                let w = w.to_ascii_lowercase();
                if matches!(w.as_str(), "st" | "nd" | "rd" | "th") && was_number || w == "of" && !numbers.is_empty() {
                    continue;
                }
                // From three letters on: Jan, Sept, Thurs.
                let found = MONTHS.iter().position(|m| w.len() >= 3 && m.starts_with(&w));
                if found.is_some() && month.is_none() {
                    month = found;
                } else if let (Some(day), None, true) = (day_number(&w), day_name, w.len() >= 3) {
                    day_name = Some(day);
                } else {
                    return Err(bad());
                }
            }
        }
    }

    let long = |n: &str| n.len() == 4;
    let number = |n: &str| n.parse::<u32>().unwrap_or(u32::MAX);
    let mut dotted = false;
    let (y, m, d) = match (month, &numbers[..]) {
        (Some(month), [a, b]) => {
            let (year, day) = match (long(a), long(b)) {
                (true, false) => (a, b),
                (false, true) => (b, a),
                _ => return Err(no_year()),
            };
            (number(year), month as u32 + 1, number(day))
        }
        (None, [n]) if n.len() == 8 && marks.is_empty() => (number(n) / 10_000, number(n) / 100 % 100, number(n) % 100),
        (None, [n]) if n.len() != 4 && marks.is_empty() => {
            return Err(format!("{q} is only a number. Write the date as 2026-01-05; spreadsheet serial numbers and Unix timestamps are not accepted."));
        }
        (Some(_), [_]) | (None, [_] | [_, _]) => {
            return Err(format!("{q} is not a full date. Write the year, month and day, such as 2026-01-05."));
        }
        (None, [a, b, c]) => {
            if marks.len() != 2 || marks[0] != marks[1] {
                return Err(bad());
            }
            match (long(a), long(c)) {
                (true, false) => (number(a), number(b), number(c)),
                (false, true) => {
                    let (a, b, year) = (number(a), number(b), number(c));
                    let possible = |n: u32| (1..=12).contains(&n);
                    match (possible(a), possible(b)) {
                        // Countries that write dates with dots put the day first.
                        _ if marks[0] == '.' => {
                            dotted = a != b && possible(a) && possible(b);
                            (year, b, a)
                        }
                        (true, true) if a != b => {
                            return Err(format!("{q} could be {year:04}-{a:02}-{b:02} (month first) or {year:04}-{b:02}-{a:02} (day first). Write the one you mean in that form."));
                        }
                        (true, false) => (year, a, b),
                        _ => (year, b, a),
                    }
                }
                _ => return Err(no_year()),
            }
        }
        _ => return Err(bad()),
    };

    if d > 31 {
        return Err(format!("{q}: there is no day {}. Write the date as year-month-day, such as 2026-01-31.", if d == u32::MAX { "with that many digits".into() } else { d.to_string() }));
    }
    let date = real_date(&q, y, m, d)?;
    if let Some(name) = day_name.filter(|n| *n != date.weekday().num_days_from_monday() as usize) {
        return Err(format!("{q}: {date} is a {}, not a {}. Correct the date, or leave out the weekday.", date.format("%A"), DAY_NAMES[name]));
    }
    seen.time |= time;
    if dotted && seen.dots.is_none() {
        seen.dots = Some((text.to_string(), date));
    }
    Ok(date)
}

fn real_date(q: &str, y: u32, m: u32, d: u32) -> Result<NaiveDate, String> {
    let year = i32::try_from(y).ok().filter(|y| (MIN_YEAR..=MAX_YEAR).contains(y));
    let year = year.ok_or_else(|| format!("{q}: the year must be from {MIN_YEAR} to {MAX_YEAR}. Write the date as 2026-01-05."))?;
    if !(1..=12).contains(&m) {
        return Err(format!("{q}: there is no month {m}. Write the date as year-month-day, such as 2026-01-31."));
    }
    NaiveDate::from_ymd_opt(year, m, d).ok_or_else(|| {
        let last = (28..=31).rev().find(|d| NaiveDate::from_ymd_opt(year, m, *d).is_some()).unwrap_or(31);
        let name = NaiveDate::from_ymd_opt(year, m, 1).map(|d| d.format("%B %Y").to_string()).unwrap_or_default();
        format!("{q}: {name} has the days 1 to {last}, not {d}.")
    })
}

/// The text before a time of day such as `T17:00:00Z`, and whether there was one.
fn split_time(text: &str) -> Result<(&str, bool), String> {
    let Some(colon) = text.find(':') else { return Ok((text, false)) };
    let head = text.get(..colon).unwrap_or_default().trim_end_matches(|c: char| c.is_ascii_digit());
    let time = text.get(head.len()..).unwrap_or_default();
    let date = head.trim_end_matches([' ', ',']);
    let after_t = date.strip_suffix(['T', 't']).filter(|d| d.ends_with(|c: char| c.is_ascii_digit()));
    let date = after_t.unwrap_or(date);
    if date.is_empty() || date.len() == head.len() || !is_time(time) {
        return Err(format!("{} cannot be read as one date. Write it as 2026-01-05, without a time.", quote(text)));
    }
    Ok((date, true))
}

/// `17:00`, `17:00:00.000Z`, `5:00 PM`, `17:00+02:00`.
fn is_time(text: &str) -> bool {
    let within = |n: &str, max: u32| (1..=2).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()) && n.parse::<u32>().is_ok_and(|n| n <= max);
    let end = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, ':' | '.'))).unwrap_or(text.len());
    let (clock, rest) = text.split_at(end);
    let parts: Vec<&str> = clock.split(':').collect();
    let good = match parts[..] {
        [h, m] => within(h, 23) && m.len() == 2 && within(m, 59),
        [h, m, s] => {
            let (s, fraction) = s.split_once('.').unwrap_or((s, "0"));
            within(h, 23) && m.len() == 2 && within(m, 59) && s.len() == 2 && within(s, 59) && !fraction.is_empty() && !fraction.contains('.')
        }
        _ => false,
    };
    let rest = rest.trim().to_ascii_lowercase();
    let offset = |s: &str| match s.strip_prefix(['+', '-']) {
        Some(o) => {
            let digits = o.replacen(':', "", 1);
            matches!(digits.len(), 2 | 4) && digits.bytes().all(|b| b.is_ascii_digit())
        }
        None => false,
    };
    good && (matches!(rest.as_str(), "" | "z" | "utc" | "gmt" | "am" | "pm") || offset(&rest))
}

// ---- Days off ----

/// The presets of the parameter `weekend_days`, the same as in date-add-subtract.
pub fn weekend(preset: &str, custom: &str, notes: &mut Vec<String>) -> Result<Weekend, String> {
    let name = clean_field(preset, "weekend_days")?.to_ascii_lowercase().replace('_', "-");
    let days: &[usize] = match name.as_str() {
        "" | "sat-sun" => &[5, 6],
        "fri-sat" => &[4, 5],
        "thu-fri" => &[3, 4],
        "sun-only" => &[6],
        "fri-only" => &[4],
        "none" => &[],
        _ => {
            return Err(format!(
                "weekend_days must be sat-sun, fri-sat, thu-fri, sun-only, fri-only or none, not {}. For other days off, use custom_weekend, such as \"Wed, Sun\".",
                quote(preset)
            ));
        }
    };
    let custom = clean_field(custom, "custom_weekend")?;
    if custom.is_empty() {
        let mut off = Weekend::default();
        days.iter().for_each(|d| off.0[*d] = true);
        return Ok(off);
    }
    let off = custom_weekend(&custom, notes)?;
    if !matches!(name.as_str(), "" | "sat-sun") {
        notes.push(format!("custom_weekend replaces weekend_days ({name}). Days off: {off}."));
    }
    let working: Vec<&str> = (0..7).filter(|d| !off.0[*d]).map(|d| DAY_NAMES[d]).collect();
    if working.is_empty() {
        notes.push("Every day of the week is a day off, so there are no business days.".into());
    } else if working.len() <= 3 {
        notes.push(format!("custom_weekend lists the days off, not the days worked. Only {} count here.", working.join(", ")));
    }
    Ok(off)
}

fn custom_weekend(text: &str, notes: &mut Vec<String>) -> Result<Weekend, String> {
    const HOW: &str = "List the days off by name, such as \"Wed, Sun\", or write none.";
    let q = quote(text);
    let mut off = Weekend::default();
    if text.eq_ignore_ascii_case("none") {
        return Ok(off);
    }
    if text.bytes().all(|b| b.is_ascii_digit()) {
        if text.len() != 7 || text.bytes().any(|b| b > b'1') {
            return Err(format!(
                "custom_weekend: {q} is only a number. The weekend numbers of NETWORKDAYS.INTL are not accepted, and a pattern needs seven digits, 0 or 1, from Monday to Sunday. {HOW}"
            ));
        }
        text.bytes().enumerate().for_each(|(i, b)| off.0[i] = b == b'1');
        notes.push(format!("{q} is read as in NETWORKDAYS.INTL: Monday first, 1 is a day off. Days off: {off}."));
        return Ok(off);
    }

    // Days in the order written, and what stands between each and the one before.
    let mut days: Vec<(usize, bool, bool)> = Vec::new();
    let (mut dash, mut through) = (false, false);
    for word in words(text) {
        match word {
            Word::Separator(' ' | ',' | ';' | '/' | '&' | '+' | '.') => {}
            Word::Separator('-') if !days.is_empty() => dash = true,
            Word::Letters(w) => match w.to_ascii_lowercase().as_str() {
                "and" => {}
                // "Sun-only" has a dash that joins no days.
                "only" => dash = false,
                "to" | "through" | "thru" | "until" if !days.is_empty() => through = true,
                _ => {
                    let day = day_number(w).ok_or_else(|| format!("custom_weekend: {} is not a day of the week. {HOW}", quote(w)))?;
                    days.push((day, std::mem::take(&mut dash), std::mem::take(&mut through)));
                }
            },
            _ => return Err(format!("custom_weekend: {q} cannot be read. {HOW}")),
        }
    }
    if days.is_empty() || through || dash {
        return Err(format!("custom_weekend: {q} cannot be read. {HOW}"));
    }
    let all_dashes = days.len() > 2 && days[1..].iter().all(|d| d.1);
    for i in 0..days.len() {
        let (day, dash, through) = days[i];
        off.0[day] = true;
        if i == 0 || !(dash || through) {
            continue;
        }
        let from = days[i - 1].0;
        let steps = (day + 7 - from) % 7;
        // Fri-Sat is the same days either way, and Fri-Sat-Sun is a list.
        if dash && !through && steps > 1 && !all_dashes {
            let (a, b) = (DAY_NAMES[from], DAY_NAMES[day]);
            return Err(format!("custom_weekend: {q} could be {a} and {b} only, or all days from {a} to {b}. Write \"{a}, {b}\" or \"{a} to {b}\"."));
        }
        if through {
            (0..steps).for_each(|s| off.0[(from + s) % 7] = true);
        }
    }
    Ok(off)
}
