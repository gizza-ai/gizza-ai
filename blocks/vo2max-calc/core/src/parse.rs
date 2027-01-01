//! Reads the fields. Text with two plausible readings is an error that says what to
//! write; text with only one possible reading is used, with a note if it was unusual.
use crate::{plain, round, Sex, Test, KG_PER_LB, METERS_PER_MILE};

/// Per field.
pub const MAX_CHARS: usize = 100;

#[derive(Debug)]
pub struct Limits {
    pub min: f64,
    pub max: f64,
}

impl Limits {
    fn fits(&self, v: f64) -> bool {
        v >= self.min - 1e-6 && v <= self.max + 1e-6
    }
}

/// In m. The best runners in the world cover about 4.7 km.
pub const COOPER_DISTANCE: Limits = Limits { min: 1000.0, max: 4800.0 };
/// In seconds, for 1.5 miles.
pub const RUN_TIME: Limits = Limits { min: 360.0, max: 1800.0 };
/// In seconds, for one mile.
pub const WALK_TIME: Limits = Limits { min: 480.0, max: 1800.0 };
/// In kg.
pub const WEIGHT: Limits = Limits { min: 30.0, max: 250.0 };
pub const AGE: Limits = Limits { min: 10.0, max: 100.0 };
pub const HEART_RATE: Limits = Limits { min: 60.0, max: 220.0 };
/// For a distance that only confirms the length of the test.
const ANY_DISTANCE: Limits = Limits { min: 100.0, max: 50_000.0 };

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", s.get(..end).unwrap_or_default()),
        None => s.to_string(),
    }
}

/// Trimmed, in lower case, with plain spaces, quotes and minus signs.
fn clean(name: &str, input: &str) -> Result<String, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is too long: at most {MAX_CHARS} characters."));
    }
    let mut text = String::new();
    for c in input.trim().chars() {
        match c {
            '’' | '‘' | '′' => text.push('\''),
            '”' | '“' | '″' => text.push('"'),
            '\u{2212}' | '\u{2010}'..='\u{2015}' => text.push('-'),
            c if c.is_whitespace() => text.push(' '),
            c => text.extend(c.to_lowercase()),
        }
    }
    if text.starts_with('-') {
        return Err(format!("{name}: \"{}\" is negative. Enter a positive value.", shorten(input.trim())));
    }
    Ok(text)
}

pub fn test(input: &str) -> Result<Test, String> {
    match input.trim().to_lowercase().as_str() {
        "" | "cooper" => Ok(Test::Cooper),
        "run_1_5_mile" => Ok(Test::Run),
        "rockport" => Ok(Test::Rockport),
        other => Err(format!("test: \"{}\" is not possible. Use cooper (distance run in 12 minutes), run_1_5_mile (time for 1.5 miles) or rockport (one-mile walk).", shorten(other))),
    }
}

pub fn sex(input: &str) -> Result<Option<Sex>, String> {
    match input.trim().to_lowercase().as_str() {
        "" | "unspecified" => Ok(None),
        "male" | "m" | "man" => Ok(Some(Sex::Male)),
        "female" | "f" | "woman" => Ok(Some(Sex::Female)),
        other => Err(format!("sex: \"{}\" is not possible. Use male or female; the studies have separate values only for these two.", shorten(other))),
    }
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// A number as it can be read.
#[derive(Clone, Copy, Debug)]
struct Reading {
    value: f64,
    /// Not written in the usual way, so a note is needed.
    unusual: bool,
}

/// All readings of digits with separators: "2,400" is 2400 or 2.4. Empty if it is none.
fn readings(s: &str) -> Vec<Reading> {
    let mut out = Vec::new();
    let mut add = |text: &str, unusual| {
        if let Ok(value) = text.parse::<f64>() {
            out.push(Reading { value, unusual });
        }
    };
    if digits(s) {
        add(s, false);
        return out;
    }
    // Decimal: one separator, or a last one that differs from those before it.
    if let Some((whole, fraction)) = s.rsplit_once(['.', ',']) {
        let comma = s.get(whole.len()..).is_some_and(|rest| rest.starts_with(','));
        let grouped = groups(whole, if comma { &['.', ' ', '\''] } else { &[',', ' ', '\''] });
        if digits(fraction) && (digits(whole) || grouped.is_some()) {
            add(&format!("{}.{fraction}", grouped.as_deref().unwrap_or(whole)), comma);
        }
    }
    if let Some(all) = groups(s, &[',', '.', ' ', '\'']) {
        add(&all, true);
    }
    out
}

/// "2,400" without its separators: groups of three digits, all with the same separator.
fn groups(s: &str, separators: &[char]) -> Option<String> {
    let separator = s.chars().find(|c| !c.is_ascii_digit()).filter(|c| separators.contains(c))?;
    let mut parts = s.split(separator);
    let first = parts.next()?;
    let valid = digits(first) && first.len() <= 3 && !first.starts_with('0') && parts.all(|p| digits(p) && p.len() == 3);
    valid.then(|| s.chars().filter(|c| *c != separator).collect())
}

/// The number at the start and the word after it.
fn split_unit(s: &str) -> (&str, &str) {
    let end = s.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | ' '))).unwrap_or(s.len());
    let (number, unit) = s.split_at(end);
    (number.trim(), unit.trim().trim_end_matches('.'))
}

/// A unit with its name for messages and its size.
type Unit = (&'static str, f64);

fn list(options: &[String]) -> String {
    match options {
        [all @ .., last] if !all.is_empty() => format!("{} or {last}", all.join(", ")),
        _ => options.concat(),
    }
}

/// One number with one unit. `units` are the ones to suggest.
#[allow(clippy::too_many_arguments)]
fn quantity(name: &str, input: &str, text: &str, example: &str, unit: &dyn Fn(&str) -> Option<Unit>, units: &[Unit], limits: &Limits, notes: &mut Vec<String>) -> Result<(f64, Unit), String> {
    let shown = shorten(input.trim());
    let (number, word) = split_unit(text);
    let all = readings(number);
    if number.is_empty() || all.is_empty() || word.chars().any(|c| c.is_ascii_digit() || matches!(c, '-' | '/' | '+' | '½' | '¼' | '¾')) {
        return Err(format!("{name}: \"{shown}\" is not clear. Write one number with its unit, such as {example}."));
    }
    // What would fit, for messages.
    let suggest = |except: Option<Unit>| -> Vec<String> {
        units.iter().filter(|u| Some(**u) != except && all.iter().any(|r| limits.fits(r.value * u.1))).map(|u| format!("{number} {}", u.0)).collect()
    };
    let range = |u: &Unit| format!("{} to {} {}", plain(round(limits.min / u.1, 2)), plain(round(limits.max / u.1, 2)), u.0);
    let possible = format!("{} ({})", range(&units[0]), units[1..].iter().map(range).collect::<Vec<_>>().join(", "));
    if word.is_empty() {
        let fits = suggest(None);
        let hint = if fits.is_empty() { format!("Possible is {possible}") } else { format!("Write {}", list(&fits)) };
        return Err(format!("{name}: \"{shown}\" has no unit. {hint}."));
    }
    let Some(unit) = unit(word) else {
        return Err(format!("{name}: \"{}\" is not a unit for this field. Write it like {example}.", shorten(word)));
    };
    let mut fitting = all.iter().filter(|r| limits.fits(r.value * unit.1));
    match (fitting.next(), fitting.next()) {
        (Some(r), None) => {
            if r.unusual {
                notes.push(format!("{name}: {shown} was read as {} {}.", plain(r.value), unit.0));
            }
            Ok((r.value, unit))
        }
        (Some(a), Some(b)) => Err(format!("{name}: \"{shown}\" could be {} or {} {}. Write the one you mean without a separator for thousands.", plain(a.value), plain(b.value), unit.0)),
        (None, _) => {
            let other = suggest(Some(unit));
            let hint = if other.is_empty() { "Check the number and its unit.".to_string() } else { format!("Did you mean {}?", list(&other)) };
            Err(format!("{name}: \"{shown}\" is outside the possible {possible}. {hint}"))
        }
    }
}

const M: Unit = ("m", 1.0);
const KM: Unit = ("km", 1000.0);
const MILES: Unit = ("miles", METERS_PER_MILE);
const YARDS: Unit = ("yards", 0.9144);

fn distance_unit(word: &str) -> Option<Unit> {
    Some(match word {
        "m" | "meter" | "meters" | "metre" | "metres" => M,
        "km" | "kms" | "k" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => KM,
        "mi" | "mile" | "miles" => MILES,
        "yd" | "yds" | "yard" | "yards" => YARDS,
        _ => return None,
    })
}

/// In m.
pub fn distance(input: &str, limits: &Limits, notes: &mut Vec<String>) -> Result<f64, String> {
    let text = clean("distance", input)?;
    let (number, word) = split_unit(&text);
    if word == "lap" || word == "laps" {
        let meters = number.parse::<f64>().ok().filter(|n| *n <= 100.0).map_or(String::new(), |n| format!(" On a standard 400 m track that is {} m.", plain(n * 400.0)));
        return Err(format!("distance: the length of a lap is not known. Write the distance in m, km or miles.{meters}"));
    }
    // A four-digit distance without a unit can only be meters (or yards, which nobody leaves out).
    if word.is_empty() && !number.contains('.') {
        if let [.., r] = readings(number).as_slice() {
            if r.value >= COOPER_DISTANCE.min && limits.fits(r.value) {
                notes.push(format!("distance: {number} has no unit and was read as {} m.", plain(r.value)));
                return Ok(r.value);
            }
        }
    }
    let (value, unit) = quantity("distance", input, &text, "2400 m, 2.4 km or 1.5 miles", &distance_unit, &[M, KM, MILES], limits, notes)?;
    Ok(value * unit.1)
}

/// The 1.5-mile run and the one-mile walk have a fixed length. 2.4 km and 1.6 km are the
/// usual rounding; one kilometer instead of one mile is a mistake.
pub fn check_distance(input: &str, test: Test, miles: f64, notes: &mut Vec<String>) -> Result<(), String> {
    let mut own = Vec::new();
    let meters = distance(input, &ANY_DISTANCE, &mut own)?;
    let expected = miles * METERS_PER_MILE;
    if (meters / expected - 1.0).abs() > 0.01 {
        let hint = if test == Test::Run { "For the distance run in 12 minutes choose the Cooper test." } else { "One mile is not one kilometer." };
        return Err(format!("distance: the {} is {miles} mile{} ({} m), but {} is {} m, and its formula works only for that length. {hint} If you did cover {miles} mile{}, leave the distance empty.", test.name(), if miles == 1.0 { "" } else { "s" }, round(expected, 0), shorten(input.trim()), plain(round(meters, 0)), if miles == 1.0 { "" } else { "s" }));
    }
    if (meters - expected).abs() > 1.0 {
        notes.push(format!("distance: {} was counted as {miles} mile{} ({} m), which the formula is made for.", shorten(input.trim()), if miles == 1.0 { "" } else { "s" }, round(expected, 0)));
    }
    Ok(())
}

pub struct Weight {
    pub pounds: f64,
    pub shown: String,
}

pub fn weight(input: &str, notes: &mut Vec<String>) -> Result<Weight, String> {
    const KG: Unit = ("kg", 1.0);
    const LB: Unit = ("lb", KG_PER_LB);
    let unit = |word: &str| match word {
        "kg" | "kgs" | "kilo" | "kilos" | "kilogram" | "kilograms" => Some(KG),
        "lb" | "lbs" | "pound" | "pounds" => Some(LB),
        _ => None,
    };
    let text = clean("weight", input)?;
    if matches!(split_unit(&text).1.split(' ').next(), Some("st" | "stone" | "stones")) {
        return Err("weight: write it in kg or lb. 1 stone is 14 lb, so 11 st 4 lb is 158 lb.".into());
    }
    let (value, unit) = quantity("weight", input, &text, "70 kg or 155 lb", &unit, &[KG, LB], &WEIGHT, notes)?;
    let pounds = if unit == LB { value } else { value / KG_PER_LB };
    Ok(Weight { pounds, shown: format!("{} {}", plain(value), unit.0) })
}

pub fn age(input: &str) -> Result<u32, String> {
    let text = clean("age", input)?;
    let shown = shorten(input.trim());
    let value = readings(&text).first().map(|r| r.value).ok_or_else(|| format!("age: \"{shown}\" is not a number. Write whole years, such as 45."))?;
    if (1900.0..2100.0).contains(&value) {
        return Err(format!("age: {shown} looks like a year of birth. Write the age in years, such as 45."));
    }
    if value.fract() != 0.0 {
        return Err(format!("age: \"{shown}\" is not a whole number. Write the years completed, such as 45."));
    }
    if !AGE.fits(value) {
        return Err(format!("age: {shown} is outside the possible {} to {} years.", AGE.min, AGE.max));
    }
    Ok(value as u32)
}

pub fn heart_rate(input: &str) -> Result<f64, String> {
    let text = clean("heart_rate", input)?;
    let shown = shorten(input.trim());
    let number = ["beats per minute", "beats/min", "bpm"].iter().find_map(|u| text.strip_suffix(u)).unwrap_or(&text).trim();
    let value = match readings(number).as_slice() {
        [r] => r.value,
        _ => return Err(format!("heart_rate: \"{shown}\" is not one number. Write the beats per minute at the end of the walk, such as 140.")),
    };
    if value < HEART_RATE.min {
        let counts: Vec<String> = [(10, 6.0), (15, 4.0)].iter().filter(|(_, by)| HEART_RATE.fits(value * by)).map(|(s, by)| format!("{} if you counted for {s} seconds", plain(value * by))).collect();
        let hint = if counts.is_empty() { "Write the beats per minute at the end of the walk.".to_string() } else { format!("Write beats per minute: {}.", list(&counts)) };
        return Err(format!("heart_rate: {shown} is below the possible {} to {} beats per minute. {hint}", HEART_RATE.min, HEART_RATE.max));
    }
    if !HEART_RATE.fits(value) {
        return Err(format!("heart_rate: {shown} is above the possible {} to {} beats per minute.", HEART_RATE.min, HEART_RATE.max));
    }
    Ok(value)
}

/// 750 as 12:30, 750.5 as 12:30.5.
pub fn clock(seconds: f64) -> String {
    let tenths = round(seconds * 10.0, 0) as u64;
    let (m, s, t) = (tenths / 600, tenths % 600 / 10, tenths % 10);
    if t == 0 { format!("{m}:{s:02}") } else { format!("{m}:{s:02}.{t}") }
}

/// In seconds.
pub fn time(input: &str, limits: &Limits, notes: &mut Vec<String>) -> Result<f64, String> {
    let text = clean("time", input)?;
    let shown = shorten(input.trim());
    let unclear = || format!("time: \"{shown}\" is not clear. Write minutes and seconds like 12:30 or 12 min 30 s.");
    // All readings; the ones outside the limits are dropped below.
    let mut found: Vec<f64> = Vec::new();
    let mut unusual = false;
    if text.contains(':') {
        let text = text.trim_end_matches(|c: char| c.is_alphabetic() || c == '.').trim_end();
        let suffix_ok = matches!(split_unit(input.trim().to_lowercase().rsplit([':', ' ']).next().unwrap_or("")).1, "" | "min" | "mins" | "minutes");
        let parts: Vec<&str> = text.split(':').collect();
        let (last, rest) = parts.split_last().ok_or_else(unclear)?;
        let (whole, fraction) = last.split_once(['.', ',']).unwrap_or((last, "0"));
        if !suffix_ok || !(1..=2).contains(&rest.len()) || !rest.iter().all(|p| digits(p) && p.len() <= 3) || !digits(whole) || !digits(fraction) {
            return Err(unclear());
        }
        if whole.len() == 1 {
            let front = rest.join(":");
            return Err(format!("time: \"{shown}\" could be {front}:0{whole} or {front}:{whole}0. Write the seconds with two digits."));
        }
        let numbers: Vec<f64> = rest.iter().chain([&whole]).filter_map(|p| p.parse().ok()).collect();
        if whole.len() > 2 || numbers.iter().skip(1).any(|n| *n >= 60.0) {
            return Err(format!("time: \"{shown}\" is not a time, because seconds and minutes after a colon go from 00 to 59. Write it like 12:30."));
        }
        let fraction: f64 = format!("0.{fraction}").parse().unwrap_or(0.0);
        found.push(numbers.iter().fold(0.0, |sum, n| sum * 60.0 + n) + fraction);
    } else if let Some(all) = readings_of_plain_time(&text) {
        found = all;
        unusual = true;
    } else {
        let (seconds, decimal) = with_units(&text).ok_or_else(unclear)?;
        found.extend(seconds);
        unusual = decimal;
    }
    let mut fitting: Vec<f64> = found.iter().copied().filter(|s| limits.fits(*s)).collect();
    fitting.sort_by(f64::total_cmp);
    fitting.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    match fitting.as_slice() {
        [seconds] => {
            if unusual {
                notes.push(format!("time: {shown} was read as {} (minutes:seconds).", clock(*seconds)));
            }
            Ok(*seconds)
        }
        [] => {
            let value = found.first().map_or(String::new(), |s| if *s < 86_400.0 && clock(*s) != shown { format!(" It was read as {} (minutes:seconds).", clock(*s)) } else { String::new() });
            Err(format!("time: \"{shown}\" is outside the possible {} to {} for this distance.{value} Write minutes and seconds like 12:30.", clock(limits.min), clock(limits.max)))
        }
        many => Err(format!("time: \"{shown}\" could mean {}. Write the one you mean, with a colon.", list(&many.iter().map(|s| clock(*s)).collect::<Vec<_>>()))),
    }
}

/// "12", "750", "1230", "12.5" and "12.30" without a unit.
fn readings_of_plain_time(text: &str) -> Option<Vec<f64>> {
    if digits(text) {
        let n: f64 = text.parse().ok()?;
        let mut all = vec![n * 60.0, n];
        // 1230 as 12:30.
        if (3..=4).contains(&text.len()) && n % 100.0 < 60.0 {
            all.push((n / 100.0).floor() * 60.0 + n % 100.0);
        }
        return Some(all);
    }
    let (minutes, decimals) = text.split_once(['.', ','])?;
    decimal_minutes(minutes, decimals).map(|mut all| {
        all.extend(format!("{minutes}.{decimals}").parse::<f64>());
        all
    })
}

/// 12.30 is 12 min 30 s for some and 12.3 minutes for others.
fn decimal_minutes(minutes: &str, decimals: &str) -> Option<Vec<f64>> {
    if !digits(minutes) || !digits(decimals) {
        return None;
    }
    let m: f64 = minutes.parse().ok()?;
    let mut all = vec![format!("{minutes}.{decimals}").parse::<f64>().ok()? * 60.0];
    if decimals.len() == 2 {
        let s: f64 = decimals.parse().ok()?;
        if s < 60.0 {
            all.push(m * 60.0 + s);
        }
    }
    Some(all)
}

/// "12 min 30 s", "12m30s", "12'30\"", "750 s": the readings, and whether minutes had decimals.
fn with_units(text: &str) -> Option<(Vec<f64>, bool)> {
    let text = text.replace("''", "\"").replace('\'', " min ").replace('"', " s ");
    let mut rest = text.trim();
    // Size of the last unit; the next one must be smaller.
    let mut last = f64::INFINITY;
    let mut total = 0.0;
    while !rest.is_empty() {
        let (number, after) = rest.split_at(rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(rest.len()));
        let after = after.trim_start();
        let (word, after) = after.split_at(after.find(|c: char| !c.is_alphabetic()).unwrap_or(after.len()));
        rest = after.trim_start_matches(['.', ',']).trim_start();
        let size = match word {
            "h" | "hr" | "hrs" | "hour" | "hours" => 3600.0,
            "m" | "min" | "mins" | "minute" | "minutes" => 60.0,
            "s" | "sec" | "secs" | "second" | "seconds" => 1.0,
            // "12 min 30"
            "" if last == 60.0 && rest.is_empty() => 1.0,
            _ => return None,
        };
        if size >= last {
            return None;
        }
        let (whole, decimals) = number.split_once(['.', ',']).unwrap_or((number, ""));
        if !digits(whole) || !(decimals.is_empty() || digits(decimals)) {
            return None;
        }
        if !decimals.is_empty() {
            if size == 60.0 && last.is_infinite() && rest.is_empty() {
                return decimal_minutes(whole, decimals).map(|all| (all, true));
            }
            if size > 1.0 {
                return None;
            }
        }
        let value: f64 = format!("{whole}.{decimals}0").parse().ok()?;
        if last.is_finite() && value >= 60.0 {
            return None;
        }
        total += value * size;
        last = size;
    }
    last.is_finite().then(|| (vec![total], false))
}

/// A time with the Cooper test can only be its 12 minutes.
pub fn check_twelve_minutes(input: &str) -> Result<(), String> {
    match time(input, &Limits { min: 1.0, max: 86_400.0 }, &mut Vec::new()) {
        Ok(s) if (s - 720.0).abs() < 0.5 => Ok(()),
        _ if matches!(input.trim(), "12" | "12.0" | "12.00" | "720") => Ok(()),
        _ => Err(format!("time: the Cooper test is always 12 minutes, so {} cannot be used. Leave the time empty, or choose the 1.5-mile run or the Rockport walk if you timed a fixed distance.", shorten(input.trim()))),
    }
}
