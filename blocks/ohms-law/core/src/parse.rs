//! Reads one field. Text with two plausible readings is an error that names both, or is
//! read the usual way with a note.

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Limits of the size of a value other than 0, in V, A, Ω or W.
pub const MIN: f64 = 1e-15;
pub const MAX: f64 = 1e15;
/// Currents from this size without a unit get a note: 20 may be meant in mA.
pub const NOTE_AMPS: f64 = 10.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Voltage,
    Current,
    Resistance,
    Power,
}
use Kind::*;

pub const KINDS: [Kind; 4] = [Voltage, Current, Resistance, Power];

impl Kind {
    /// The name of the field.
    pub fn name(self) -> &'static str {
        ["voltage", "current", "resistance", "power"][self as usize]
    }

    fn symbol(self) -> &'static str {
        ["V", "A", "Ω", "W"][self as usize]
    }

    fn example(self) -> &'static str {
        ["12 V or 3.3", "20 mA or 1.5", "330, 4.7k or 1M", "60 W or 0.25"][self as usize]
    }

    fn units(self) -> &'static str {
        [
            "V, mV, µV (or uV) or kV, or no unit for V",
            "A, mA, µA (or uA) or kA, or no unit for A",
            "Ω (or ohm or R), mΩ, k for kΩ, M for MΩ or G for GΩ, or no unit for Ω",
            "W, mW, µW (or uW), kW or MW, or no unit for W",
        ][self as usize]
    }

    /// Endings of a unit in lower case, the longest first.
    fn endings(self) -> &'static [&'static str] {
        match self {
            Voltage => &["volts", "volt", "v"],
            Current => &["amperes", "ampere", "amps", "amp", "a"],
            Resistance => &["ohms", "ohm", "r"],
            Power => &["watts", "watt", "w"],
        }
    }
}

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Raised digits and long minus signs as ordinary characters.
fn plain(c: char) -> char {
    match c {
        '⁰' => '0',
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '⁴'..='⁹' => char::from_digit(c as u32 - '⁰' as u32, 10).unwrap_or(c),
        '⁻' | '\u{2212}' | '\u{2013}' => '-',
        '⁺' => '+',
        _ => c,
    }
}

/// Blank, "?" or "solve": to be calculated.
pub fn is_unknown(text: &str) -> bool {
    let text = text.trim();
    text.is_empty() || text == "?" || text.eq_ignore_ascii_case("solve")
}

/// "1.5", "1,234.5" or "12,5" with a dot as decimal mark.
fn decimal(typed: &str, name: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let (dots, commas) = (typed.matches('.').count(), typed.matches(',').count());
    if commas == 0 && dots <= 1 {
        return Ok(typed.to_string());
    }
    let bad = || format!("{name}: \"{}\" is not a number. Write it with a dot for decimals and without separators, such as 1234.5.", shorten(typed));
    let grouped = |s: &str| {
        let mut parts = s.split(',');
        let first = parts.next().unwrap_or("");
        (1..=3).contains(&first.len()) && !first.starts_with('0') && parts.all(|p| p.len() == 3)
    };
    match (dots, commas, typed.split_once(',')) {
        (0, 1, Some((whole, fraction))) => {
            if grouped(typed) {
                return Err(format!("{name}: {typed} could be {whole}{fraction} or {whole}.{fraction}. Write {whole}{fraction} or {whole}.{fraction}."));
            }
            if whole.is_empty() || fraction.is_empty() {
                return Err(bad());
            }
            notes.push(format!("{name}: {typed} was read as {whole}.{fraction}."));
            Ok(format!("{whole}.{fraction}"))
        }
        (0, _, _) if grouped(typed) => Ok(typed.replace(',', "")),
        (1, _, _) => match typed.split_once('.') {
            Some((whole, fraction)) if grouped(whole) && !fraction.contains(',') => Ok(format!("{}.{fraction}", whole.replace(',', ""))),
            _ => Err(bad()),
        },
        _ => Err(bad()),
    }
}

/// "-3 V" is "-3" and " V".
fn integer(text: &str) -> Option<(String, &str)> {
    let mut digits = String::new();
    let mut end = 0;
    for (i, c) in text.char_indices() {
        let p = plain(c);
        if !(p.is_ascii_digit() || digits.is_empty() && matches!(p, '-' | '+')) {
            break;
        }
        digits.push(p);
        end = i + c.len_utf8();
    }
    digits.ends_with(|c: char| c.is_ascii_digit()).then(|| (digits, &text[end..]))
}

/// The exponent in "e-3" or "x 10^-3" after a number, and what follows it.
fn exponent(rest: &str) -> Option<(String, &str)> {
    if let Some(r) = rest.strip_prefix(['e', 'E']) {
        return integer(r);
    }
    let r = rest.trim_start().strip_prefix(['x', 'X', '×', '*', '·'])?.trim_start().strip_prefix("10")?;
    match r.strip_prefix('^') {
        Some(r) => integer(r),
        // 10⁻³. Without a raised digit, "x 103" could be anything.
        None if r.starts_with(|c| plain(c) != c) => integer(r),
        None => None,
    }
}

struct Reading {
    /// Without the unit.
    value: f64,
    unit: String,
    /// The number for messages, with a dot as decimal mark.
    digits: String,
}

fn read(kind: Kind, text: &str, notes: &mut Vec<String>) -> Result<Reading, String> {
    let (name, shown, example) = (kind.name(), shorten(text), kind.example());
    let invalid = || format!("{name}: \"{shown}\" is not a value this field can use. Enter a number, with a unit if you like, such as {example}, or write solve to calculate it.");
    let several = || format!("{name}: \"{shown}\" is not one value. Enter a single value, such as {example}, without ranges, fractions or calculations, and every value in its own field.");
    if text.contains(['%', '±']) {
        return Err(format!("{name}: \"{shown}\" contains a percentage or tolerance, which is not used here. Enter only the value, such as {example}."));
    }
    let (negative, unsigned) = match text.chars().next() {
        Some(c) if plain(c) == '-' => (true, text[c.len_utf8()..].trim_start()),
        Some('+') => (false, text[1..].trim_start()),
        _ => (false, text),
    };
    let end = unsigned.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').unwrap_or(unsigned.len());
    let (typed, rest) = unsigned.split_at(end);
    if !typed.contains(|c: char| c.is_ascii_digit()) {
        return Err(invalid());
    }

    // 1/8, 1/4 and 1/2 W are the usual names of resistor ratings.
    if kind == Power && !negative && typed == "1" {
        if let Some(r) = rest.strip_prefix('/') {
            let end = r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len());
            let (below, unit) = r.split_at(end);
            let unit = unit.trim();
            return match below.parse::<u16>() {
                Ok(n) if n > 0 && !unit.contains(|c: char| c.is_ascii_digit() || "/-+.,".contains(c)) => Ok(Reading { value: 1.0 / f64::from(n), unit: unit.to_string(), digits: (1.0 / f64::from(n)).to_string() }),
                _ => Err(several()),
            };
        }
    }

    // 4k7 is 4.7k and 3V3 is 3.3 V: the letter stands where the decimal point would be.
    let mark = rest.chars().next().filter(|c| match kind {
        Voltage => matches!(c, 'V' | 'v'),
        Current => matches!(c, 'A' | 'a'),
        Resistance => matches!(c, 'R' | 'r' | 'k' | 'K' | 'M' | 'm' | 'G'),
        Power => matches!(c, 'W' | 'w'),
    });
    let split = mark.map(|c| {
        let r = &rest[c.len_utf8()..];
        r.split_at(r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len()))
    });
    let (mantissa, exp, unit) = match (mark, split) {
        (Some(c), Some((fraction, after))) if !fraction.is_empty() => {
            // "12V2A" is two values.
            if !typed.bytes().all(|b| b.is_ascii_digit()) || kind != Resistance && !after.trim().is_empty() {
                return Err(several());
            }
            (format!("{typed}.{fraction}"), String::from("0"), format!("{c}{after}"))
        }
        _ => {
            let mantissa = decimal(typed, name, notes)?;
            let raised = |r: &str| r.starts_with(|c| plain(c) != c && plain(c).is_ascii_digit()) || r.starts_with('⁻');
            let (mantissa, (exp, after)) = if typed == "10" && (rest.starts_with('^') || raised(rest)) {
                (String::from("1"), integer(rest.strip_prefix('^').unwrap_or(rest)).ok_or_else(invalid)?)
            } else {
                (mantissa, exponent(rest).unwrap_or((String::from("0"), rest)))
            };
            // Older markings use E for the decimal point: 4E7 is 4.7 Ω there.
            if kind == Resistance && rest.starts_with('E') && !typed.contains(['.', ',']) && exp.starts_with(|c: char| c.is_ascii_digit()) {
                return Err(format!("{name}: {typed}E{exp} could be {typed} × 10^{exp} Ω or, in an older notation, {typed}.{exp} Ω. Write the number out, or use k or M, such as 4.7k."));
            }
            (mantissa, exp, after.to_string())
        }
    };
    let unit: String = unit.trim().chars().map(|c| if c == 'μ' { 'µ' } else { c }).collect();
    if unit.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(format!("{name}: \"{shown}\" has a space between digits. Enter one number without spaces, such as 1500."));
    }
    let size: f64 = format!("{mantissa}e{exp}").parse().map_err(|_| invalid())?;
    // A tiny number that became 0 is out of range instead.
    let value = if size == 0.0 && mantissa.contains(|c: char| ('1'..='9').contains(&c)) { f64::MIN_POSITIVE } else { size };
    let digits = format!("{}{mantissa}{}", if negative { "-" } else { "" }, if exp == "0" { String::new() } else { format!("e{exp}") });
    // Peak-to-peak and BTU/h contain such characters too, and get their own message.
    if unit.contains(|c: char| c.is_ascii_digit() || matches!(plain(c), '-' | '+' | '/' | '|' | '*' | '∥')) && special(kind, &tidy(&unit), &digits).is_none() {
        return Err(several());
    }
    Ok(Reading { value: if negative { -value } else { value }, unit, digits })
}

/// Lower case without spaces and brackets, and Ω as "ohm".
fn tidy(unit: &str) -> String {
    let unit: String = unit.chars().filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')')).collect();
    unit.replace(['Ω', '\u{2126}'], "ohm").to_lowercase()
}

/// `capital` tells M from m.
fn prefix_factor(prefix: &str, capital: bool) -> Option<f64> {
    Some(match prefix {
        "" => 1.0,
        "p" | "pico" => 1e-12,
        "n" | "nano" => 1e-9,
        "µ" | "u" | "micro" => 1e-6,
        "m" if !capital => 1e-3,
        "milli" => 1e-3,
        "k" | "kil" | "kilo" => 1e3,
        "m" | "meg" | "mega" => 1e6,
        "g" | "gig" | "giga" => 1e9,
        "t" | "tera" => 1e12,
        _ => return None,
    })
}

/// The factor to V, A, Ω or W for a unit that names its quantity, so not for "" or "k".
fn factor(kind: Kind, unit: &str) -> Option<f64> {
    let lower = tidy(unit);
    let prefix = kind.endings().iter().find_map(|e| lower.strip_suffix(e))?;
    // A capital P is peta, not pico.
    if prefix == "p" && unit.starts_with('P') {
        return None;
    }
    prefix_factor(prefix, unit.starts_with('M'))
}

/// Units that look right and are not.
fn special(kind: Kind, lower: &str, n: &str) -> Option<String> {
    let name = kind.name();
    let peak = matches!(kind, Voltage | Current) && (["pp", "p-p", "pk", "peak"].iter().any(|p| lower.contains(p)) || lower.ends_with("vp") || lower.ends_with("ap"));
    if peak {
        return Some(format!("{name}: peak values give a wrong power. Enter the RMS value. For a sine wave, divide a peak value by 1.41421 and a peak-to-peak value by 2.82843."));
    }
    if kind == Power {
        return Some(match lower {
            "hp" | "ps" | "horsepower" => format!("{name}: a horsepower is 745.7 W (mechanical), 746 W (electrical) or 735.5 W (metric). Multiply {n} by the right one and enter watts."),
            "btu" | "btu/h" | "btu/hr" | "btuh" => format!("{name}: enter watts. 1 BTU per hour is 0.293071 W."),
            "va" | "kva" | "mva" | "var" | "kvar" => format!("{name}: \"{lower}\" is apparent or reactive power. This field is the real power in W. For a plain resistor VA and W are the same number."),
            "wh" | "kwh" | "mwh" | "j" | "kj" => format!("{name}: \"{lower}\" is energy, not power. Divide watt-hours by hours, or joules by seconds, to get W."),
            _ => return None,
        });
    }
    if kind == Current && matches!(lower, "ah" | "mah") {
        return Some(format!("{name}: \"{lower}\" is the charge of a battery, not a current. Enter the current in A or mA."));
    }
    None
}

/// The factor for the unit, or a message that says how to fix it.
fn unit_factor(kind: Kind, r: &Reading, notes: &mut Vec<String>) -> Result<f64, String> {
    let (name, symbol, n) = (kind.name(), kind.symbol(), &r.digits);
    let unit = shorten(&r.unit);
    let lower = tidy(&r.unit);
    let capital = r.unit.starts_with('M');
    if lower.is_empty() {
        if kind == Current && r.value.abs() >= NOTE_AMPS {
            notes.push(format!("{name}: {n} has no unit and was read as {n} A. For milliamps write {n} mA."));
        }
        return Ok(1.0);
    }
    if let Some(message) = special(kind, &lower, n) {
        return Err(message);
    }
    // 230 VAC and 230 V RMS: meters and mains voltages mean RMS.
    let mut base = r.unit.as_str();
    if matches!(kind, Voltage | Current) {
        let ac = ["ac", "rms"].iter().any(|e| lower.ends_with(e));
        if ac || lower.ends_with("dc") {
            // Without the letters "ac", "rms" or "dc" and what surrounds them.
            let keep = lower.trim_end_matches("rms").trim_end_matches("ac").trim_end_matches("dc").chars().count();
            let visible = r.unit.char_indices().filter(|(_, c)| !c.is_whitespace() && !matches!(c, '(' | ')'));
            base = visible.map(|(i, c)| i + c.len_utf8()).take(keep).last().map_or("", |end| &r.unit[..end]);
        }
        if ac && factor(kind, base).is_some() {
            notes.push(format!("{name}: \"{unit}\" was read as an RMS value. For AC, the results hold for loads that act like a plain resistor, such as heaters, not for motors or electronics."));
        }
    }
    let lower = tidy(base);
    if let Some(f) = factor(kind, base) {
        if capital && lower == format!("m{}", symbol.to_lowercase()) {
            match kind {
                Voltage => return Err(format!("{name}: \"{n} {unit}\" with a capital M is megavolts. For millivolts write {n} mV, for megavolts {n} megavolt.")),
                Current => return Err(format!("{name}: \"{n} {unit}\" with a capital M is megaamperes. For milliamps write {n} mA, for megaamperes {n} megaamp.")),
                _ => notes.push(format!("{name}: {n} {unit} was read as megawatts. For milliwatts write {n} mW.")),
            }
        }
        if kind == Resistance && !capital && matches!(lower.as_str(), "mohm" | "mohms" | "mr") {
            notes.push(format!("{name}: {n} {unit} was read as milliohms. For megohms write {n} MΩ."));
        }
        return Ok(f);
    }
    // Only a prefix, such as 4.7k.
    match (kind, lower.as_str()) {
        (Resistance, "m") if !capital => return Err(format!("{name}: a small m could be milliohms or megohms. For megohms write {n}M, for milliohms write {n} mΩ.")),
        (Resistance, "k" | "kilo" | "m" | "meg" | "mega" | "g" | "giga" | "t") => return prefix_factor(&lower, capital).ok_or_else(|| format!("{name}: \"{unit}\" is not a unit.")),
        (_, "m") if !capital => return Err(format!("{name}: \"{n}{unit}\" has no complete unit. Write {n} m{symbol} for thousandths, or {n} {symbol}.")),
        (_, "u" | "µ" | "n" | "p") => return Err(format!("{name}: \"{n}{unit}\" has no complete unit. Write {n} {unit}{symbol}.")),
        (_, "k" | "m" | "meg" | "g") => return Err(format!("{name}: \"{n}{unit}\" is written like a resistance. Put resistances in resistance, or write the whole unit, such as k{symbol}.")),
        _ => {}
    }
    match KINDS.into_iter().find(|k| *k != kind && factor(*k, base).is_some()) {
        Some(other) => Err(format!("{name}: \"{n} {unit}\" is a {o}, but this field is the {name}. Put it in {o}.", o = other.name())),
        None => Err(format!("{name}: \"{unit}\" is not a unit for a {name}. Use {}.", kind.units())),
    }
}

/// In V, A, Ω or W, or None for a value to calculate.
pub fn field(kind: Kind, input: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let name = kind.name();
    let text = input.trim();
    if is_unknown(text) {
        return Ok(None);
    }
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is too long. Enter one value, at most {MAX_CHARS} characters."));
    }
    let r = read(kind, text, notes)?;
    let value = r.value * unit_factor(kind, &r, notes)? + 0.0;
    if value < 0.0 && kind == Resistance {
        return Err(format!("{name} is negative, but a resistance is never below 0. Enter it without the minus sign."));
    }
    if value < 0.0 && kind == Power {
        return Err(format!("{name} is negative, but a resistor only takes up power. Enter it without the minus sign."));
    }
    if value != 0.0 && !(MIN..=MAX).contains(&value.abs()) {
        return Err(format!("{name} is out of range. Apart from 0, values from 1e-15 to 1e15 {} are possible.", kind.symbol()));
    }
    Ok(Some(value))
}
