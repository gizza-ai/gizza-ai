//! Reads a race distance and a finish time as runners write them. Text with two readings
//! gives a note that says which was used, or an error that shows how to write each.
use crate::{vdot, HALF, MARATHON, MAX_CHARS, MAX_M, MAX_VDOT, MILE, MIN_KMH, MIN_M, RACES};
use gizza_ai_number_text::{plain, read, Number};

#[derive(Debug, Clone, PartialEq)]
pub struct Distance {
    pub label: String,
    pub metres: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Time {
    pub seconds: f64,
    /// 1:50:19, with decimals of a second only if they were entered.
    pub shown: String,
    /// 1 h 50 min 19 s
    pub words: String,
}

/// One kind of space, quote and dash, and no characters that cannot be seen.
fn clean(field: &str, text: &str) -> Result<String, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{field}: the text is too long, at most {MAX_CHARS} characters."));
    }
    let tidy: String = text
        .chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .map(|c| match c {
            '′' | '’' | '‘' => '\'',
            '″' | '”' | '“' => '"',
            '−' | '–' | '—' | '‐' | '‑' => '-',
            '：' | '∶' => ':',
            '０'..='９' => char::from(b'0' + (c as u32 - '０' as u32) as u8),
            c => c,
        })
        .collect();
    Ok(tidy.split_whitespace().collect::<Vec<_>>().join(" ").replace("''", "\""))
}

const KM: [&str; 7] = ["km", "k", "kms", "kilometer", "kilometers", "kilometre", "kilometres"];
const METRES: [&str; 5] = ["m", "meter", "meters", "metre", "metres"];
const MILES: [&str; 4] = ["mi", "mile", "miles", "miler"];
const YARDS: [&str; 4] = ["yd", "yds", "yard", "yards"];

/// Metres, and the short name.
fn unit(word: &str) -> Option<(f64, &'static str)> {
    let word = word.to_lowercase();
    let word = word.strip_suffix('.').unwrap_or(&word);
    [(&KM[..], 1000.0, "km"), (&METRES, 1.0, "m"), (&MILES, MILE, "mi"), (&YARDS, 0.9144, "yd")]
        .into_iter()
        .find(|(names, ..)| names.contains(&word))
        .map(|(_, size, name)| (size, name))
}

fn in_range(metres: f64) -> bool {
    // 62.137 mi is a little over 100 km.
    (MIN_M - 1e-6..=MAX_M + 1.0).contains(&metres)
}

fn named(metres: f64, label: String) -> Distance {
    match RACES.iter().find(|r| (r.1 - metres).abs() < 0.05) {
        Some(&(label, metres)) => Distance { label: label.into(), metres },
        None => Distance { label, metres },
    }
}

/// "13.1 mi", "3.1 mi", "42.2 km": a race distance, rounded as people write it.
fn rounded_race(value: f64, size: f64) -> Option<(&'static str, f64)> {
    if size < 1000.0 {
        return None; // 1609 m is meant exactly.
    }
    RACES.into_iter().find(|&(_, metres)| {
        let exact = metres / size;
        let long = metres >= HALF && size == 1000.0;
        (0..=3).any(|digits| {
            let scale = 10f64.powi(digits);
            let round = (exact * scale).round() / scale;
            (round - value).abs() < 1e-9 && (round - exact).abs() > 1e-9 && ((round / exact - 1.0).abs() < 0.0025 || (long && digits == 0))
        })
    })
}

pub fn distance(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Distance, String> {
    let s = clean(field, text)?;
    let help = "Write one distance with its unit, such as 10 km, 5K, 10 mi, half marathon or marathon.";
    if s.is_empty() {
        return Err(format!("{field}: it is missing. {help}"));
    }
    if s.contains(':') {
        return Err(format!("{field}: \"{s}\" contains a time. {help} The finish time goes in time."));
    }
    let unread = || format!("{field}: \"{s}\" could not be read. {help}");
    // "10K (6.2 mi)": fine if both are the same distance.
    if let Some((first, second)) = s.strip_suffix(')').and_then(|t| t.split_once('(')) {
        if first.trim().is_empty() || first.contains('(') || second.contains('(') {
            return Err(unread());
        }
        let (a, b) = (distance(field, first, notes)?, distance(field, second, &mut Vec::new()).map_err(|_| unread())?);
        if (a.metres / b.metres - 1.0).abs() > 0.005 {
            return Err(format!("{field}: \"{s}\" has two different distances. {help}"));
        }
        return Ok(a);
    }
    // A hyphen before a letter joins words: half-marathon, 10-mile.
    let mut name = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        name.push(if c == '-' && chars.peek().is_some_and(|n| n.is_alphabetic()) { ' ' } else { c });
    }
    for word in [" race", " run"] {
        let cut = name.len().saturating_sub(word.len());
        if name.get(cut..).is_some_and(|end| end.eq_ignore_ascii_case(word)) {
            name.truncate(cut);
        }
    }
    match name.to_lowercase().as_str() {
        "marathon" | "full marathon" | "full" | "fm" => return Ok(named(MARATHON, String::new())),
        "half marathon" | "halfmarathon" | "half" | "hm" | "1/2 marathon" | "½ marathon" => return Ok(named(HALF, String::new())),
        "mile" => return Ok(named(MILE, String::new())),
        "m" => return Err(format!("{field}: \"{s}\" could be marathon, mile or metres. Write marathon, 1 mile or a number with m, such as 1500 m.")),
        _ => {}
    }
    let start = name.find(|c: char| c.is_alphabetic()).unwrap_or(name.len());
    let (digits, word) = (name[..start].trim(), name[start..].trim());
    if digits.is_empty() {
        return Err(unread());
    }
    let number = read(digits).map_err(|_| unread())?;
    let value = number.to_f64().map_err(|_| unread())?;
    if value <= 0.0 {
        return Err(format!("{field}: it must be above 0. {help}"));
    }
    if word.is_empty() {
        return bare(field, &s, digits, value, notes);
    }
    if word == "M" {
        return Err(format!("{field}: \"{s}\" could be miles or metres. Write {digits} mi or {digits} m."));
    }
    let (size, unit_name) = unit(word).ok_or_else(unread)?;
    if let Some((label, metres)) = rounded_race(value, size) {
        notes.push(format!("{field}: \"{s}\" was read as {}, {} km. For exactly {} {unit_name} write {} m.", crate::lower(label), plain(metres / 1000.0, 7), plain(value, 7), plain((value * size).round(), 7)));
        return Ok(named(metres, String::new()));
    }
    // 1,500 and 1.500: a distance from 800 m to 100 km leaves only one of the readings.
    let other = number.alternative.as_ref().and_then(|a| a.parse::<f64>().ok()).filter(|a| !in_range(value * size) && in_range(a * size));
    let used = other.unwrap_or(value);
    let metres = used * size;
    // in_range leaves room for the rounding of miles.
    if !in_range(metres) || (size == 1.0 && metres > MAX_M) {
        let hint = if unit_name == "m" { " Here m is metres; write mi for miles." } else { "" };
        return Err(format!("{field}: \"{s}\" is outside the limits. It must be from 800 m to 100 km (62.1 mi).{hint}"));
    }
    if other.is_some() || digits.contains(',') {
        notes.push(format!("{field}: \"{s}\" was read as {} {unit_name}.", plain(used, 7)));
    }
    Ok(named(metres, format!("{} {unit_name}", plain(used, 7))))
}

/// A number without a unit is only clear for 13.1, 26.2, 21.1, 42.2 and for metres.
fn bare(field: &str, s: &str, digits: &str, value: f64, notes: &mut Vec<String>) -> Result<Distance, String> {
    for (size, unit_name) in [(MILE, "mi"), (1000.0, "km")] {
        let race = rounded_race(value, size).or_else(|| RACES.into_iter().find(|r| (r.1 / size - value).abs() < 1e-9));
        if let Some((label, metres)) = race.filter(|r| r.1 >= HALF && value.fract() != 0.0) {
            notes.push(format!("{field}: \"{s}\" was read as {}, {} km. For another distance write the unit, such as {s} {}.", crate::lower(label), plain(metres / 1000.0, 7), if unit_name == "mi" { "km" } else { "mi" }));
            return Ok(named(metres, String::new()));
        }
    }
    if in_range(value) && value <= MAX_M {
        notes.push(format!("{field}: \"{s}\" has no unit and was read as {} m.", plain(value, 7)));
        return Ok(named(value, format!("{} m", plain(value, 7))));
    }
    let fits: Vec<String> = [(1000.0, "km"), (MILE, "mi")].iter().filter(|(size, _)| in_range(value * size)).map(|(_, u)| format!("{digits} {u}")).collect();
    Err(if fits.is_empty() {
        format!("{field}: \"{s}\" has no unit. It must be from 800 m to 100 km, such as 1500 m, 10 km or 10 mi.")
    } else {
        format!("{field}: \"{s}\" has no unit. Write {}.", fits.join(" or "))
    })
}

const HOUR: f64 = 3600.0;
const MINUTE: f64 = 60.0;

fn time_unit(word: &str) -> Option<f64> {
    Some(match word {
        "h" | "hr" | "hrs" | "hour" | "hours" => HOUR,
        "m" | "min" | "mins" | "minute" | "minutes" | "'" => MINUTE,
        "s" | "sec" | "secs" | "second" | "seconds" | "\"" => 1.0,
        _ => return None,
    })
}

/// 50 min, 1 h 50 min 19 s, 3 min 45.2 s
fn words(seconds: f64) -> String {
    let (whole, part) = (seconds.floor() as u64, seconds.fract());
    let s = plain((whole % 60) as f64 + part, 5);
    let mut out = Vec::new();
    for (n, name) in [(whole / 3600, "h"), (whole / 60 % 60, "min")] {
        if n > 0 {
            out.push(format!("{n} {name}"));
        }
    }
    if s != "0" {
        out.push(format!("{s} s"));
    }
    out.join(" ")
}

fn shown(seconds: f64) -> String {
    let text = crate::clock(seconds.floor() as u64);
    match plain(seconds.fract(), 3).split_once('.') {
        Some((_, decimals)) => format!("{text}.{decimals}"),
        None => text,
    }
}

/// h:mm:ss with all its parts, which has only one reading.
fn full(seconds: f64) -> String {
    let s = seconds.round() as u64;
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

fn possible(metres: f64, seconds: f64) -> bool {
    seconds > 0.0 && metres / seconds * 3.6 >= MIN_KMH && vdot(metres, seconds) <= MAX_VDOT
}

/// Two digits below 60, as after a colon.
fn sixty(s: &str) -> Option<f64> {
    (s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten().filter(|n| *n < 60.0)
}

fn count(s: &str) -> Option<f64> {
    ((1..=5).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
}

pub fn time(text: &str, distance: &Distance, notes: &mut Vec<String>) -> Result<Time, String> {
    let s = clean("time", text)?;
    let help = "Write only the finish time, as 50:00, 1:50:19 or 1h 50min 19s.";
    if s.is_empty() {
        return Err(format!("time: it is missing. {help}"));
    }
    if s.starts_with('-') {
        return Err(format!("time: it cannot be negative. {help}"));
    }
    if s.contains('/') {
        return Err(format!("time: \"{s}\" looks like a pace. {help}"));
    }
    let lower = s.to_lowercase().replace(" :", ":").replace(": ", ":");
    let unread = || format!("time: \"{s}\" could not be read. {help}");
    // Every reading in the order of preference; the first possible one counts.
    let mut note: Option<String> = None;
    let readings: Vec<f64> = if lower.contains(':') {
        let end = lower.find(|c: char| !c.is_ascii_digit() && !matches!(c, ':' | '.' | ',')).unwrap_or(lower.len());
        let (digits, word) = (&lower[..end], lower[end..].trim());
        let label = if word.is_empty() { None } else { Some(time_unit(word).filter(|u| *u > 1.0).ok_or_else(unread)?) };
        colons(digits, label).ok_or_else(|| {
            format!("time: \"{s}\" could not be read. Use two digits below 60 after each colon, as in 5:03 or 1:50:19.")
        })?
    } else if lower.bytes().all(|b| b.is_ascii_digit()) {
        digits_only(&s, distance, &mut note)?
    } else if lower.bytes().all(|b| b.is_ascii_digit() || b == b'.' || b == b',') {
        points(&s, distance, &mut note)?
    } else {
        units(&s, &lower, &mut note, distance)?.ok_or_else(unread)?
    };
    let Some(&seconds) = readings.iter().find(|t| possible(distance.metres, **t)) else {
        return Err(impossible(&s, distance, &readings));
    };
    if let Some(note) = note {
        notes.push(note);
    } else if seconds != readings[0] {
        notes.push(format!("time: \"{s}\" was read as {}, because {} is not possible for {}.", words(seconds), words(readings[0]), crate::lower(&distance.label)));
    } else if s.contains(',') {
        notes.push(format!("time: \"{s}\" was read as {}.", words(seconds)));
    }
    let seconds = (seconds * 1000.0).round() / 1000.0;
    Ok(Time { seconds, shown: shown(seconds), words: words(seconds) })
}

fn impossible(s: &str, distance: &Distance, readings: &[f64]) -> String {
    let mut why: Vec<String> = Vec::new();
    for &t in readings {
        let text = if t <= 0.0 {
            "the time must be above 0".to_string()
        } else {
            let kmh = distance.metres / t * 3.6;
            let limit = if kmh < MIN_KMH { "below the limit of 3 km/h" } else { "faster than any runner" };
            format!("{} would be {} km/h, {limit}", words(t), plain(kmh, 3))
        };
        if !why.contains(&text) {
            why.push(text);
        }
    }
    format!("time: \"{s}\" does not fit {}: {}. Check the distance and the time, and write the time as h:mm:ss, such as 0:50:00 for 50 minutes.", crate::lower(&distance.label), why.join("; "))
}

/// 50:00 is minutes first and then hours, 1:50:19 has one reading, 1:50.19 two.
fn colons(digits: &str, label: Option<f64>) -> Option<Vec<f64>> {
    let digits = digits.replace(',', ".");
    let (main, decimals) = digits.split_once('.').unwrap_or((&digits, ""));
    if decimals.len() > 3 || !decimals.bytes().all(|b| b.is_ascii_digit()) || digits.ends_with('.') {
        return None;
    }
    let part: f64 = if decimals.is_empty() { 0.0 } else { format!("0.{decimals}").parse().ok()? };
    let parts: Vec<&str> = main.split(':').collect();
    let (a, b) = (count(parts.first()?)?, sixty(parts.get(1)?)?);
    if let Some(c) = parts.get(2) {
        return (parts.len() == 3 && label != Some(MINUTE)).then_some(vec![a * HOUR + b * MINUTE + sixty(c)? + part]);
    }
    let minutes = a * MINUTE + b + part;
    let hours = if decimals.is_empty() { Some(0.0) } else { sixty(decimals) }.map(|c| a * HOUR + b * MINUTE + c);
    Some(match label {
        Some(HOUR) => vec![hours?],
        Some(_) => vec![minutes],
        None => [Some(minutes), hours].into_iter().flatten().collect(),
    })
}

/// "50" for 10K, "4" for a marathon. "230" could be 230 minutes or 2:30.
fn digits_only(s: &str, distance: &Distance, note: &mut Option<String>) -> Result<Vec<f64>, String> {
    let n = count(s).ok_or_else(|| format!("time: \"{s}\" is too long for a time. Write it as h:mm:ss, such as 1:50:19."))?;
    if s.len() <= 2 {
        let readings = vec![n * MINUTE, n * HOUR];
        if let Some(t) = readings.iter().find(|t| possible(distance.metres, **t)) {
            *note = Some(format!("time: \"{s}\" has no unit and was read as {}.", words(*t)));
        }
        return Ok(readings);
    }
    let mut ways = Vec::new();
    let split = |at: usize| Some((s.get(..at)?, s.get(at..)?));
    for (t, text) in [
        (Some(n * MINUTE), format!("{s} min")),
        (Some(n), format!("{s} s")),
        (split(s.len() - 2).and_then(|(a, b)| Some(count(a)? * MINUTE + sixty(b)?)), String::new()),
        (split(s.len() - 2).and_then(|(a, b)| Some(count(a)? * HOUR + sixty(b)? * MINUTE)), String::new()),
        (split(1).filter(|_| s.len() == 5).and_then(|(a, b)| Some(count(a)? * HOUR + sixty(b.get(..2)?)? * MINUTE + sixty(b.get(2..)?)?)), String::new()),
    ] {
        if let Some(t) = t.filter(|t| possible(distance.metres, *t)) {
            ways.push(if text.is_empty() { full(t) } else { text });
        }
    }
    if ways.is_empty() {
        ways = vec!["it as h:mm:ss, such as 1:50:19".into()];
    }
    Err(format!("time: \"{s}\" has no unit. Write {}.", ways.join(" or ")))
}

/// "45.30" is 45:30 to runners; "1.50.19" is 1:50:19.
fn points(s: &str, distance: &Distance, note: &mut Option<String>) -> Result<Vec<f64>, String> {
    let parts: Vec<&str> = s.split(['.', ',']).collect();
    let unclear = || format!("time: \"{s}\" is not clear. Write it with colons, as 45:30 or 1:50:19, or with a unit, as 45.5 min.");
    let a = count(parts[0]).ok_or_else(unclear)?;
    let b = parts.get(1).and_then(|p| sixty(p)).ok_or_else(unclear)?;
    let readings = match parts.len() {
        2 => vec![a * MINUTE + b, a * HOUR + b * MINUTE],
        3 => {
            let c = sixty(parts[2]).ok_or_else(unclear)?;
            vec![a * HOUR + b * MINUTE + c, a * MINUTE + b + c / 100.0]
        }
        _ => return Err(unclear()),
    };
    if let Some(i) = readings.iter().position(|t| possible(distance.metres, *t)) {
        let decimal = match (parts.len(), i) {
            (2, 0) if b > 0.0 => format!(" For {s} minutes as a decimal number write {}.", full((a + b / 100.0) * MINUTE)),
            (2, 1) if b > 0.0 => format!(" For {s} hours as a decimal number write {}.", full((a + b / 100.0) * HOUR)),
            _ => String::new(),
        };
        *note = Some(format!("time: \"{s}\" was read as {}.{decimal}", words(readings[i])));
    }
    Ok(readings)
}

/// "1h 50min 19s", "50 min", "1h50", "50'30", "1.5 h".
fn units(s: &str, lower: &str, note: &mut Option<String>, distance: &Distance) -> Result<Option<Vec<f64>>, String> {
    let (mut rest, mut total, mut last) = (lower, 0.0, f64::INFINITY);
    while !rest.is_empty() {
        let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').unwrap_or(rest.len());
        let (digits, tail) = (rest[..end].trim_end_matches(','), rest[end..].trim_start());
        let word_end = if tail.starts_with(['\'', '"']) { 1 } else { tail.find(|c: char| !c.is_alphabetic()).unwrap_or(tail.len()) };
        let (word, tail) = tail.split_at(word_end);
        // "1h50" and "50'30": the next smaller unit, with two digits.
        let size = match time_unit(word) {
            Some(size) => size,
            None if word.is_empty() && tail.is_empty() && last.is_finite() && last > 1.0 && sixty(digits).is_some() => last / 60.0,
            None => return Ok(None),
        };
        let Ok(number) = read(digits) else { return Ok(None) };
        let Ok(value) = number.to_f64() else { return Ok(None) };
        let first = last.is_infinite();
        if size >= last || (!first && value >= 60.0) {
            return Ok(None);
        }
        let tail = tail.trim_start_matches('.').trim_start();
        let tail = tail.strip_prefix(',').or(tail.strip_prefix("and ")).unwrap_or(tail).trim_start();
        if first && tail.is_empty() {
            if let Some(t) = one_number(s, digits, word, size, &number, value, note, distance)? {
                return Ok(Some(vec![t]));
            }
        } else if size > 1.0 && value.fract() != 0.0 {
            return Ok(None); // 1.5 h 20 min
        }
        total += value * size;
        last = size;
        rest = tail;
    }
    Ok(Some(vec![total]))
}

/// "1.30 h" is 1:30 or 1:18, and "3,000 s" is 3000 or 3 seconds.
#[allow(clippy::too_many_arguments)]
fn one_number(s: &str, digits: &str, word: &str, size: f64, number: &Number, value: f64, note: &mut Option<String>, distance: &Distance) -> Result<Option<f64>, String> {
    if let Some(other) = number.alternative.as_ref().and_then(|a| a.parse::<f64>().ok()) {
        let used = if possible(distance.metres, value * size) { value } else { other };
        *note = Some(format!("time: \"{s}\" was read as {} {word}.", plain(used, 7)));
        return Ok(Some(used * size));
    }
    let Some((a, b)) = digits.split_once(['.', ',']).filter(|_| size > 1.0) else { return Ok(None) };
    if let (Some(a), Some(b)) = (count(a), sixty(b).filter(|b| *b > 0.0)) {
        return Err(format!("time: \"{s}\" could be {} or {}. Write one of these.", full(a * size + b * size / 60.0), full(value * size)));
    }
    Ok(None)
}
