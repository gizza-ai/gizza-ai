//! Reading `P1Y2M3DT4H5M6S`, `P2W` and `P0001-02-03T04:05:06`.
use crate::amount::{parse, Fixed, MAX_DECIMALS, MAX_WHOLE, ONE};
use crate::duration::{iso, Unit, Written};
use gizza_ai_number_text::shorten;

const ORDER: &str = "P, years Y, months M, weeks W, days D, then T, hours H, minutes M, seconds S";

/// `text` starts with P or p, without a sign.
pub fn read(text: &str, notes: &mut Vec<String>) -> Result<Written, String> {
    let shown = shorten(text, 60);
    if text.chars().any(char::is_whitespace) {
        return Err(spaces(text, &shown));
    }
    let upper = text.to_ascii_uppercase();
    let body = upper.strip_prefix('P').unwrap_or(&upper);
    if body.contains('P') {
        return Err(format!("\"{shown}\" has more than one duration. Write one per line."));
    }
    let w = if body.contains(['-', ':']) { extended(body, &shown)? } else { designators(body, &shown)? };
    if upper != text {
        notes.push("ISO 8601 has the letters in capitals. Small letters were accepted here, but other programs can refuse them.".into());
    }
    if w.has(Unit::Week) && w.parts.len() > 1 {
        notes.push("Weeks together with other parts are an extension (ISO 8601-2). ISO 8601-1 has weeks only alone, as in P2W.".into());
    }
    let after_t = body.contains('T');
    if !after_t && w.parts.last().is_some_and(|p| p.0 == Unit::Month) && !w.has(Unit::Year) {
        let number = body.trim_end_matches('M');
        let (months, minutes) = (w.words(), Written { negative: false, parts: vec![(Unit::Minute, w.parts[0].1)] }.words());
        let is = if w.parts[0].1 == ONE { "is" } else { "are" };
        notes.push(format!("M before the T is months: P{number}M is {months}. {} {is} PT{number}M.", capital(&minutes)));
    }
    if let Some(number) = body.split(|c: char| c.is_ascii_alphabetic()).find(|n| looks_grouped(n)) {
        let plain: String = number.chars().filter(|c| *c != ',').collect();
        notes.push(format!("\"{number}\" was read as {}: a comma is the decimal mark in ISO 8601. For {plain}, write it without a comma.", number.replace(',', ".")));
    }
    Ok(w)
}

fn capital(words: &str) -> String {
    let mut chars = words.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}

/// `1,500`, which is 1.5 here and 1500 elsewhere. Not `0,500`.
fn looks_grouped(number: &str) -> bool {
    number.split_once(',').is_some_and(|(w, f)| f.len() == 3 && (1..=3).contains(&w.len()) && !w.starts_with('0'))
}

/// A corrected spelling, if it can be read and the tool would show the same back.
fn valid(candidate: &str) -> Option<String> {
    designators(candidate.strip_prefix('P')?, candidate).ok().map(|_| candidate.to_string())
}

fn spaces(text: &str, shown: &str) -> String {
    let count = text.chars().filter(|c| matches!(c, 'P' | 'p')).count();
    if count > 1 {
        return format!("\"{shown}\" has more than one duration. Write one per line.");
    }
    // Digits that a space keeps apart could be one number or two.
    let words: Vec<&str> = text.split_whitespace().collect();
    let apart = words.windows(2).any(|w| w[0].ends_with(|c: char| c.is_ascii_digit() || c == ',' || c == '.') && w[1].starts_with(|c: char| c.is_ascii_digit() || c == ',' || c == '.'));
    match Some(words.concat().to_ascii_uppercase()).filter(|_| !apart).and_then(|t| valid(&t)) {
        Some(good) => format!("\"{shown}\" has a space or a word too many: an ISO 8601 duration has no spaces. Write {good}."),
        None => format!("\"{shown}\" could not be read: an ISO 8601 duration has no spaces or other text. Write for example P1DT2H30M, one per line."),
    }
}

/// The part behind the P, in capitals.
fn designators(body: &str, shown: &str) -> Result<Written, String> {
    if body.is_empty() {
        return Err("\"P\" alone is not a duration: at least one part must follow. Zero is PT0S or P0D.".into());
    }
    if body == "T" {
        return Err("\"PT\" alone is not a duration: at least one part must follow. Zero is PT0S.".into());
    }
    // Numbers with the letter behind them; T stands alone.
    let mut parts: Vec<(Unit, Fixed)> = Vec::new();
    let mut time = false;
    let mut number = String::new();
    let mut fraction = false;
    for c in body.chars() {
        if c.is_ascii_digit() || c == '.' || c == ',' {
            number.push(c);
            continue;
        }
        if c == 'T' {
            if !number.is_empty() {
                return Err(format!("In \"{shown}\" the number {} has no letter before the T. Write for example P1DT2H.", shorten(&number, 30)));
            }
            if time {
                return Err(format!("\"{shown}\" has more than one T. Write one, between the days and the hours: P1DT2H30M."));
            }
            time = true;
            continue;
        }
        let unit = match (c, time) {
            ('Y', false) => Unit::Year,
            ('M', false) => Unit::Month,
            ('W', false) => Unit::Week,
            ('D', false) => Unit::Day,
            ('H', true) => Unit::Hour,
            ('M', true) => Unit::Minute,
            ('S', true) => Unit::Second,
            ('H' | 'S', false) => return Err(missing_t(body, shown)),
            ('Y' | 'W' | 'D', true) => return Err(misplaced_t(body, shown)),
            ('/', _) => return Err(crate::INTERVAL.into()),
            ('+' | '-' | '\u{2212}', _) => return Err(format!("\"{shown}\" has a sign inside. Only one sign in front of the whole duration can be read, as in -PT1H30M.")),
            _ => return Err(format!("\"{shown}\" has \"{c}\", which is not part of an ISO 8601 duration. The order is: {ORDER}. Example: P1DT2H30M.")),
        };
        if number.is_empty() {
            return Err(format!("In \"{shown}\" the letter {c} has no number in front of it. Write for example P1DT2H30M, and leave out parts that are not there."));
        }
        if fraction {
            return Err(format!("\"{shown}\" has a decimal fraction before its last part. Only the last, smallest part can have one: PT1H30.5M, and PT1H30M instead of PT1.5H0M."));
        }
        fraction = number.contains(['.', ',']);
        if unit == Unit::Month && !body.contains('T') && parts.last().is_some_and(|(u, _)| *u > unit) {
            if body.contains(['H', 'S']) {
                return Err(missing_t(body, shown));
            }
            return Err(format!("In \"{shown}\" the M stands behind the weeks or days. If it is minutes, a T goes in front of it, as in P1DT5M. If it is months, they go before the weeks and days, as in P5M1D."));
        }
        if let Some(last) = parts.last().filter(|(u, _)| *u >= unit) {
            let what = if last.0 == unit { "the same part twice" } else { "its parts in the wrong order" };
            return Err(format!("\"{shown}\" has {what}. The order is: {ORDER}. Example: P1DT2H30M."));
        }
        parts.push((unit, value(&number, shown)?));
        number.clear();
    }
    if !number.is_empty() {
        return Err(format!("In \"{shown}\" the last number, {}, has no letter behind it. Add Y, M, W or D, or after the T: H, M or S. Example: PT1H30M.", shorten(&number, 30)));
    }
    if time && body.ends_with('T') {
        return Err(format!("\"{shown}\" ends in T, but the T must be followed by hours, minutes or seconds. Leave the T out, or write for example P1DT2H."));
    }
    Ok(Written { negative: false, parts })
}

fn value(number: &str, shown: &str) -> Result<Fixed, String> {
    let plain = number.replace(',', ".");
    let good = plain.matches('.').count() <= 1 && !plain.ends_with('.') && !plain.starts_with('.');
    if !good {
        return Err(format!("\"{}\" in \"{shown}\" is not a number that ISO 8601 allows. Write 1500 without separators, and decimals with a digit on both sides of one point or comma: 0.5.", shorten(number, 30)));
    }
    parse(&plain).ok_or_else(|| too_long(number))
}

pub fn too_long(number: &str) -> String {
    format!("\"{}\" is too long: at most {MAX_WHOLE} digits before the decimal mark and {MAX_DECIMALS} after it.", shorten(number, 40))
}

fn missing_t(body: &str, shown: &str) -> String {
    let start = format!("\"{shown}\" lacks the T that stands in front of hours, minutes and seconds.");
    // Everything up to the last Y, W or D, or up to an M with an H behind it, is the date part.
    let after = |i: Option<usize>| i.map_or(0, |i| i + 1);
    let date = after(body.rfind(['Y', 'W', 'D']));
    let (front, rest) = (body.get(..date).unwrap_or(""), body.get(date..).unwrap_or(""));
    let with = |front: &str, rest: &str| valid(&format!("P{front}T{rest}"));
    let m = rest.find('M');
    let months_first = m.filter(|m| rest.get(*m..).is_some_and(|r| r.contains('H')));
    if let Some(m) = months_first {
        let split = date + m + 1;
        return match with(body.get(..split).unwrap_or(""), body.get(split..).unwrap_or("")) {
            Some(good) if !front.contains(['W', 'D']) => format!("{start} Write {good}."),
            _ => format!("{start} Write for example P1DT2H30M."),
        };
    }
    // 5M3S: months or minutes? After days, weeks or hours it can only be minutes.
    let unclear = m.is_some() && !rest.contains('H') && !front.contains(['W', 'D']);
    match (with(front, rest), unclear) {
        (Some(good), false) => format!("{start} Write {good}."),
        (Some(minutes), true) => {
            let split = date + m.unwrap_or(0) + 1;
            match with(body.get(..split).unwrap_or(""), body.get(split..).unwrap_or("")) {
                Some(months) => format!("{start} Write {minutes} if the M is minutes, or {months} if it is months."),
                None => format!("{start} Write for example P1DT2H30M."),
            }
        }
        _ => format!("{start} Write for example P1DT2H30M."),
    }
}

/// `PT1D`: years, weeks and days belong in front of the T.
fn misplaced_t(body: &str, shown: &str) -> String {
    let start = format!("In \"{shown}\" years, weeks or days are behind the T. Only hours, minutes and seconds go there.");
    let without: String = body.chars().filter(|c| *c != 'T').collect();
    let date = without.rfind(['Y', 'W', 'D']).map_or(0, |i| i + 1);
    let (front, rest) = (without.get(..date).unwrap_or(""), without.get(date..).unwrap_or(""));
    let candidate = if rest.is_empty() { format!("P{front}") } else { format!("P{front}T{rest}") };
    // With an M it can have been months or minutes.
    match valid(&candidate).filter(|_| !body.contains('M')) {
        Some(good) => format!("{start} Write {good}."),
        None => format!("{start} Write for example P1DT2H30M."),
    }
}

/// `0001-02-03T04:05:06`
fn extended(body: &str, shown: &str) -> Result<Written, String> {
    let wrong = || format!("\"{shown}\" could not be read. With hyphens and colons the form is P0001-02-03T04:05:06: 4 digits for years and 2 for each other part. A minus goes in front of the P. Otherwise write P1Y2M3DT4H5M6S.");
    let (date, time) = body.split_once('T').ok_or_else(wrong)?;
    let split = |text: &str, mark: char| -> Option<[String; 3]> { text.split(mark).map(str::to_string).collect::<Vec<_>>().try_into().ok() };
    let [y, mo, d] = split(date, '-').ok_or_else(wrong)?;
    let [h, mi, s] = split(time, ':').ok_or_else(wrong)?;
    let (whole, fraction) = s.split_once(['.', ',']).map_or((s.as_str(), None), |(w, f)| (w, Some(f)));
    let digits = |t: &str, n: usize| t.len() == n && t.bytes().all(|b| b.is_ascii_digit());
    let good = digits(&y, 4) && [mo.as_str(), &d, &h, &mi, whole].iter().all(|t| digits(t, 2)) && fraction.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()));
    if !good {
        return Err(wrong());
    }
    let mut parts = Vec::new();
    for (unit, text, most) in [(Unit::Year, &y, 9999), (Unit::Month, &mo, 12), (Unit::Day, &d, 30), (Unit::Hour, &h, 24), (Unit::Minute, &mi, 60), (Unit::Second, &s, 60)] {
        let value = value(text, shown)?;
        if value > most * ONE {
            return Err(format!("In \"{shown}\" the {}s are {text}. In this form they cannot be more than {most}. Write the letters instead, as in P1Y2M3DT4H5M6S, where every part can be any size.", unit.name()));
        }
        if value != 0 {
            parts.push((unit, value));
        }
    }
    if parts.is_empty() {
        parts.push((Unit::Second, 0));
    }
    Ok(Written { negative: false, parts })
}

/// For messages: the ISO form of one amount.
pub fn one(unit: Unit, value: Fixed) -> String {
    iso(&Written { negative: false, parts: vec![(unit, value)] })
}
