//! Reads one value with its unit, such as `4.7k`, `4k7`, `100n`, `1 kHz` or `60%`.
use crate::show;
use gizza_ai_number_text::{plain, read, shorten};

pub const MAX_CHARS: usize = 100;
/// Smallest and largest accepted values.
pub const OHMS: (f64, f64) = (1.0, 1e8);
pub const FARADS: (f64, f64) = (1e-12, 1e-2);
pub const HERTZ: (f64, f64) = (1e-5, 1e6);
pub const SECONDS: (f64, f64) = (1e-6, 1e6);
pub const DUTY: (f64, f64) = (0.1, 99.9);
pub const TOLERANCE: (f64, f64) = (0.0, 50.0);
/// A capacitance without a unit is read as farads below this, as in 1e-7.
pub const BARE_FARADS: f64 = 1e-4;

type Notes<'a> = &'a mut Vec<String>;

/// The number and the unit behind it, without spaces.
struct Parts {
    value: f64,
    /// The number as it was written.
    written: String,
    unit: String,
    note: Option<String>,
}

fn hidden(c: char) -> bool {
    matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Words for a field that is not used or is to be calculated.
const EMPTY: [&str; 3] = ["solve", "none", "?"];

/// Nothing entered, or a word that says so.
pub fn is_empty(text: &str) -> bool {
    let text = text.trim_matches(|c: char| c.is_whitespace() || hidden(c));
    text.is_empty() || EMPTY.iter().any(|word| text.eq_ignore_ascii_case(word))
}

/// `None` if the field is empty.
fn clean(name: &str, text: &str) -> Result<Option<String>, String> {
    let text = text.trim_matches(|c: char| c.is_whitespace() || hidden(c));
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{name} is longer than {MAX_CHARS} characters. Enter one value."));
    }
    Ok((!is_empty(text)).then(|| text.to_string()))
}

fn is_space(c: char) -> bool {
    c.is_whitespace()
}

/// Splits `4.7 kΩ` into the number and `kΩ`. `example` ends the error messages.
fn split(name: &str, text: &str, example: &str) -> Result<Parts, String> {
    let shown = shorten(text, 40);
    let mut source = text.to_string();
    // 2 x 10^-7 is 2e-7.
    if let Some(at) = source.find("10^") {
        let front = source[..at].trim_end_matches(is_space);
        if let Some(number) = front.strip_suffix(['x', 'X', '×', '*', '·', '⋅']) {
            source = format!("{}e{}", number.trim_end(), &source[at + 3..]);
        }
    }
    let chars: Vec<char> = source.chars().collect();
    let mut end = 0;
    while let Some(&c) = chars.get(end) {
        let exponent = matches!(c, 'e' | 'E')
            && end > 0
            && (chars[end - 1].is_ascii_digit() || chars[end - 1] == '.')
            && match chars.get(end + 1) {
                Some('+' | '-' | '\u{2212}') => chars.get(end + 2).is_some_and(char::is_ascii_digit),
                next => next.is_some_and(char::is_ascii_digit),
            };
        if exponent {
            end += 1;
            if !chars[end].is_ascii_digit() {
                end += 1;
            }
        } else if c.is_ascii_digit() || is_space(c) || matches!(c, '.' | ',' | '\'' | '’' | '_' | '+' | '-' | '\u{2212}' | '\u{2013}') {
            end += 1;
        } else {
            break;
        }
    }
    let written: String = chars[..end].iter().collect::<String>().trim().replace('\u{2212}', "-");
    let unit: String = chars[end..].iter().filter(|c| !is_space(**c)).collect();
    if !written.contains(|c: char| c.is_ascii_digit()) {
        return Err(format!("{name}: \"{shown}\" does not start with a number. Enter only the value, {example}."));
    }
    if unclear_comma(&written) {
        return Err(format!("{name}: \"{written}\" can mean {} or {}. Write it without a separator for the thousands, and with a point for decimals.", written.replace(',', "."), written.replace(',', "")));
    }
    let number = read(&written).map_err(|_| format!("{name}: \"{shown}\" could not be read as one value. Enter one number with its unit, {example}."))?;
    let value = number.to_f64().map_err(|_| format!("{name}: \"{shown}\" is too large or too small. Enter for example {}.", example.trim_start_matches("such as ")))?;
    if value < 0.0 {
        return Err(format!("{name}: \"{shown}\" is negative. Enter a value above zero, {example}."));
    }
    Ok(Parts { value, written, unit, note: number.note })
}

/// `2000,000`: two thousand with decimals, or a slip for two million.
fn unclear_comma(number: &str) -> bool {
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    number.trim().trim_start_matches(['-', '+']).split_once(',').is_some_and(|(whole, rest)| whole.len() > 3 && rest.len() == 3 && digits(whole) && digits(rest))
}

/// `4k7` is 4.7k, `R47` is 0.47 Ω, `2n2` is 2.2 nF: the letter stands for the point.
fn letter_for_point(text: &str, letters: &[char], ends: &[&str]) -> Option<(f64, String)> {
    let at = text.find(|c: char| !c.is_ascii_digit())?;
    let letter = text[at..].chars().next().filter(|c| letters.contains(c))?;
    let after = &text[at + letter.len_utf8()..];
    let digits = after.find(|c: char| !c.is_ascii_digit()).unwrap_or(after.len());
    if digits == 0 || at > 12 || digits > 12 || !ends.contains(&after[digits..].trim().to_lowercase().as_str()) {
        return None;
    }
    format!("0{}.{}", &text[..at], &after[..digits]).parse().ok().map(|value| (value, letter.to_string()))
}

fn in_range(name: &str, text: &str, value: f64, range: (f64, f64), limits: &str, note: &Option<String>) -> Result<f64, String> {
    let shown = shorten(text, 40);
    if value == 0.0 && range.0 > 0.0 {
        return Err(format!("{name} is zero. Enter a value from {limits}."));
    }
    // The small allowance is for rounding noise, as in 0.001 × 0.001.
    if value < range.0 * (1.0 - 1e-9) || value > range.1 * (1.0 + 1e-9) {
        let note = note.as_ref().map(|n| format!(" {n}")).unwrap_or_default();
        return Err(format!("{name}: \"{shown}\" is outside the limits. Enter a value from {limits}.{note}"));
    }
    Ok(value)
}

const R_EXAMPLE: &str = "such as 4.7k, 4k7 or 470 ohm";
const C_EXAMPLE: &str = "such as 100n, 0.1 uF or 10 µF";
const F_EXAMPLE: &str = "such as 50 Hz or 1.5 kHz";
const T_EXAMPLE: &str = "such as 10 ms or 1.5 s";

/// A tolerance or a voltage behind the value has its own place.
fn extras(name: &str, text: &str, unit: &str, tolerance: &str, example: &str) -> Result<(), String> {
    let shown = shorten(text, 40);
    if text.contains(['±', '%']) || text.contains("+/-") {
        return Err(format!("{name}: \"{shown}\" has a tolerance in it. Enter only the value, {example}, and put the tolerance in the field \"{tolerance}\"."));
    }
    if unit.contains(|c: char| c.is_ascii_digit()) {
        return Err(format!("{name}: \"{shown}\" has more than one number in it. Enter only one value, {example}, without a voltage rating, a power or a second value."));
    }
    Ok(())
}

pub fn ohms(name: &str, text: &str, notes: Notes) -> Result<Option<f64>, String> {
    let Some(text) = clean(name, text)? else { return Ok(None) };
    let shown = shorten(&text, 40);
    let limits = "1 Ω to 100 MΩ";
    if let Some((value, letter)) = letter_for_point(&text, &['R', 'r', 'k', 'K', 'M', 'Ω', '\u{2126}'], &["", "ω", "ohm", "ohms"]) {
        let size = match letter.as_str() {
            "k" | "K" => 1e3,
            "M" => 1e6,
            _ => 1.0,
        };
        return in_range(name, &text, show::round(value * size, 15), OHMS, limits, &None).map(Some);
    }
    let parts = split(name, &text, R_EXAMPLE)?;
    extras(name, &text, &parts.unit, "Resistor tolerance", R_EXAMPLE)?;
    let lower = parts.unit.to_lowercase();
    // Both Ω characters become ω.
    let prefix = ["ohms", "ohm", "ω"].iter().find_map(|end| lower.strip_suffix(end)).unwrap_or(&lower);
    let size = match prefix {
        "" | "r" => 1.0,
        "k" | "kil" | "kilo" => 1e3,
        "meg" | "mega" => 1e6,
        "m" if parts.unit.starts_with('M') => 1e6,
        "m" | "milli" => {
            return Err(format!("{name}: \"{shown}\" is in milliohms, because a small m means milli. For megohms use a capital M, such as 1M."));
        }
        _ => return Err(format!("{name}: \"{shown}\" has an unknown unit. Use Ω, ohm, R, k, kΩ, M or MΩ, {R_EXAMPLE}.")),
    };
    // 4E7 is 4.7 Ω in some notations.
    if lower.is_empty() && parts.written.contains('E') && !parts.written.contains(['+', '-', '.']) {
        notes.push(format!("{name}: \"{shown}\" was read as {} with E as a power of ten. If E stands for the decimal point, write R instead.", show::ohms(parts.value, show::ECHO)));
    }
    let value = in_range(name, &text, show::round(parts.value * size, 15), OHMS, limits, &parts.note)?;
    if let Some(note) = parts.note {
        notes.push(format!("{name}: {note}"));
    }
    if parts.unit.is_empty() && value < 1000.0 {
        notes.push(format!("{name}: \"{shown}\" has no unit and was read as {}. If you mean kilohms, write {}k.", show::ohms(value, show::ECHO), plain(value, show::ECHO)));
    }
    Ok(Some(value))
}

pub fn farads(name: &str, text: &str, notes: Notes) -> Result<Option<f64>, String> {
    let Some(text) = clean(name, text)? else { return Ok(None) };
    let shown = shorten(&text, 40);
    let limits = "1 pF to 10,000 µF";
    if let Some((value, letter)) = letter_for_point(&text, &['p', 'P', 'n', 'N', 'u', 'U', 'µ', 'μ'], &["", "f"]) {
        let size = match letter.as_str() {
            "p" | "P" => 1e12,
            "n" | "N" => 1e9,
            _ => 1e6,
        };
        return in_range(name, &text, show::round(value / size, 15), FARADS, limits, &None).map(Some);
    }
    let parts = split(name, &text, C_EXAMPLE)?;
    extras(name, &text, &parts.unit, "Capacitor tolerance", C_EXAMPLE)?;
    let lower = parts.unit.to_lowercase();
    let prefix = ["farads", "farad", "fd", "f"].iter().find_map(|end| lower.strip_suffix(end)).unwrap_or(&lower);
    // Dividing by a power of ten keeps 100 nF at exactly 1e-7.
    let size = match prefix {
        "p" | "pico" => 1e12,
        "n" | "nano" => 1e9,
        "u" | "µ" | "μ" | "micro" => 1e6,
        "" if !lower.is_empty() => 1.0,
        "" if parts.value > 0.0 && parts.value < BARE_FARADS => {
            notes.push(format!("{name}: \"{shown}\" has no unit and was read as farads: {}.", show::farads_twice(parts.value)));
            1.0
        }
        "" if parts.value == 0.0 => 1.0,
        "" => {
            let code = printed_code(&parts.written)
                .map(|(farads, code)| format!(" If {code} is printed on a ceramic capacitor, it means {}: write {}.", show::farads(farads), show::farads(farads).replace([' ', ','], "").replace('µ', "u")))
                .unwrap_or_default();
            return Err(format!("{name}: \"{shown}\" has no unit. Add pF, nF or µF, {C_EXAMPLE}.{code}"));
        }
        "m" => {
            let n = plain(parts.value, show::ECHO);
            let milli = if parts.value / 1e3 > FARADS.1 { " Millifarads would be above the limit of 10,000 µF.".into() } else { format!(" Otherwise mF is millifarads, 1000 times as much (write {}uF).", plain(parts.value * 1000.0, show::ECHO)) };
            return Err(format!("{name}: \"{shown}\" has two meanings. On old parts and drawings mF, MF and MFD are microfarads (write {n}uF).{milli}"));
        }
        _ => return Err(format!("{name}: \"{shown}\" has an unknown unit. Use pF, nF, µF or uF, {C_EXAMPLE}.")),
    };
    let value = in_range(name, &text, show::round(parts.value / size, 15), FARADS, limits, &parts.note)?;
    if let Some(note) = parts.note {
        notes.push(format!("{name}: {note}"));
    }
    Ok(Some(value))
}

/// 104 on a ceramic capacitor is 10 and four zeros, in pF.
fn printed_code(written: &str) -> Option<(f64, &str)> {
    let b = written.as_bytes();
    if b.len() != 3 || !b.iter().all(u8::is_ascii_digit) || b[0] == b'0' || b[2] > b'7' {
        return None;
    }
    let digits = f64::from((b[0] - b'0') * 10 + b[1] - b'0');
    Some((digits * 10f64.powi(i32::from(b[2] - b'0')) / 1e12, written))
}

fn time_unit(lower: &str) -> Option<(f64, f64)> {
    Some(match lower {
        "s" | "sec" | "secs" | "second" | "seconds" => (1.0, 1.0),
        "ms" | "msec" | "msecs" | "millisecond" | "milliseconds" => (1.0, 1e3),
        "us" | "µs" | "μs" | "usec" | "µsec" | "μsec" | "microsecond" | "microseconds" => (1.0, 1e6),
        "ns" | "nsec" | "nanosecond" | "nanoseconds" => (1.0, 1e9),
        "min" | "mins" | "minute" | "minutes" => (60.0, 1.0),
        "h" | "hr" | "hrs" | "hour" | "hours" => (3600.0, 1.0),
        _ => return None,
    })
}

pub fn hertz(name: &str, text: &str, notes: Notes) -> Result<Option<f64>, String> {
    let Some(text) = clean(name, text)? else { return Ok(None) };
    let shown = shorten(&text, 40);
    let limits = "0.00001 Hz to 1 MHz";
    let parts = split(name, &text, F_EXAMPLE)?;
    let lower = parts.unit.to_lowercase();
    if let Some((times, by)) = time_unit(&lower) {
        let period = parts.value * times / by;
        if period == 0.0 {
            return Err(format!("{name} is zero. Enter a value from {limits}."));
        }
        let value = in_range(name, &text, 1.0 / period, HERTZ, limits, &parts.note)?;
        notes.extend(parts.note.map(|note| format!("{name}: {note}")));
        notes.push(format!("{name}: \"{shown}\" is a time, so it was read as the period: {}.", show::hertz(value)));
        return Ok(Some(value));
    }
    if matches!(lower.as_str(), "rpm" | "bpm" | "ppm" | "/min" | "permin" | "perminute") {
        return Err(format!("{name}: \"{shown}\" is per minute. Divide by 60 and write {} Hz.", plain(parts.value / 60.0, show::ECHO)));
    }
    let prefix = ["hertz", "hz"].iter().find_map(|end| lower.strip_suffix(end)).unwrap_or(&lower);
    let size = match prefix {
        "" => 1.0,
        "k" | "kilo" => 1e3,
        "mega" => 1e6,
        "milli" => 1e-3,
        "m" if parts.unit.starts_with('M') => 1e6,
        "m" if parts.unit == "mHz" => {
            notes.push(format!("{name}: \"{shown}\" was read as {} Hz, because mHz is millihertz. Megahertz is MHz, with a capital M.", plain(parts.value / 1e3, show::ECHO)));
            1e-3
        }
        "m" => {
            let n = plain(parts.value, show::ECHO);
            let milli = plain(parts.value / 1e3, show::ECHO);
            return Err(if parts.value * 1e6 > HERTZ.1 {
                format!("{name}: \"{shown}\" has two meanings. Write {milli} Hz for millihertz. {n} MHz is above the limit of 1 MHz.")
            } else {
                format!("{name}: \"{shown}\" has two meanings. Write {n} MHz for megahertz or {milli} Hz for millihertz.")
            });
        }
        _ => return Err(format!("{name}: \"{shown}\" has an unknown unit. Use Hz, kHz or MHz, {F_EXAMPLE}.")),
    };
    let value = in_range(name, &text, show::round(parts.value * size, 15), HERTZ, limits, &parts.note)?;
    notes.extend(parts.note.map(|note| format!("{name}: {note}")));
    Ok(Some(value))
}

pub fn seconds(name: &str, text: &str, notes: Notes) -> Result<Option<f64>, String> {
    let Some(text) = clean(name, text)? else { return Ok(None) };
    let shown = shorten(&text, 40);
    let limits = "1 µs to 1,000,000 s";
    let parts = split(name, &text, T_EXAMPLE)?;
    let lower = parts.unit.to_lowercase();
    let (times, by) = match time_unit(&lower) {
        Some(unit) => unit,
        None if lower.is_empty() => (1.0, 1.0),
        None if lower == "m" => {
            let n = plain(parts.value, show::ECHO);
            return Err(format!("{name}: \"{shown}\" has two meanings. Write {n} ms for milliseconds or {n} min for minutes."));
        }
        None if lower.ends_with("hz") => {
            return Err(format!("{name}: \"{shown}\" is a frequency. A pulse width is a time, {T_EXAMPLE}."));
        }
        None => return Err(format!("{name}: \"{shown}\" could not be read as one time. Use one number with µs, us, ms, s, min or h, {T_EXAMPLE}; write 1 min 30 s as 90 s.")),
    };
    let value = in_range(name, &text, parts.value * times / by, SECONDS, limits, &parts.note)?;
    notes.extend(parts.note.map(|note| format!("{name}: {note}")));
    if lower.is_empty() {
        notes.push(format!("{name}: \"{shown}\" has no unit and was read as {}. For milliseconds write {} ms.", show::seconds(value), plain(value, show::ECHO)));
    }
    Ok(Some(value))
}

/// Percent, such as 60.
pub fn duty(name: &str, text: &str, notes: Notes) -> Result<Option<f64>, String> {
    let Some(text) = clean(name, text)? else { return Ok(None) };
    percent(name, &text, DUTY, "0.1% to 99.9%", "such as 60%", notes).map(Some)
}

/// Percent, such as 5 for ±5%.
pub fn tolerance(name: &str, text: &str, notes: Notes) -> Result<Option<f64>, String> {
    let Some(text) = clean(name, text)? else { return Ok(None) };
    let value = ["±", "+/-", "+-"].iter().find_map(|sign| text.strip_prefix(sign)).unwrap_or(&text).trim();
    if value != text && value.starts_with(['+', '-', '±']) || value.contains('/') {
        return Err(format!("{name}: \"{}\" has two values. Enter one value for both directions, such as 5%. For −20/+80% enter the lowest and the highest capacitance one after the other instead.", shorten(&text, 40)));
    }
    percent(name, value, TOLERANCE, "0% to 50%", "such as 5%", notes).map(Some)
}

fn percent(name: &str, text: &str, range: (f64, f64), limits: &str, example: &str, notes: Notes) -> Result<f64, String> {
    let shown = shorten(text, 40);
    let parts = split(name, text, example)?;
    match parts.unit.to_lowercase().as_str() {
        "%" | "percent" | "pct" => {}
        // 0.6 is 60% as a fraction.
        "" if parts.value > 0.0 && parts.value < 1.0 => {
            let fits: Vec<String> = [parts.value, parts.value * 100.0].iter().filter(|v| (range.0..=range.1).contains(*v)).map(|v| format!("{}%", plain(*v, show::ECHO))).collect();
            if !fits.is_empty() {
                return Err(format!("{name}: \"{shown}\" has two meanings, a percentage or a fraction. Write {}.", fits.join(" or ")));
            }
        }
        "" => {}
        _ => return Err(format!("{name}: \"{shown}\" could not be read as one percentage. Enter one number from {limits}, {example}.")),
    }
    let value = in_range(name, text, parts.value, range, limits, &parts.note)?;
    notes.extend(parts.note.map(|note| format!("{name}: {note}")));
    Ok(value)
}
