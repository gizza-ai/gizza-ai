//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Limits of both voltages, in V.
pub const VOLTS: (f64, f64) = (0.1, 1000.0);
/// Limits of the current, in A.
pub const AMPS: (f64, f64) = (1e-6, 10.0);
/// LEDs in series.
pub const MAX_LEDS: u32 = 100;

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

#[derive(Clone, Copy, PartialEq)]
pub enum Field {
    Supply,
    Forward,
    Current,
}

impl Field {
    fn name(self) -> &'static str {
        match self {
            Field::Supply => "supply",
            Field::Forward => "forward_voltage",
            Field::Current => "current",
        }
    }
    fn example(self) -> &'static str {
        match self {
            Field::Supply => "12 V",
            Field::Forward => "2.1 V",
            Field::Current => "20 mA",
        }
    }
    /// Which value of a range to enter.
    fn range_hint(self) -> &'static str {
        match self {
            Field::Supply => "Enter the highest voltage that can occur, such as 14.5 V in a car, so that the current never gets too high.",
            Field::Forward => "Enter the typical value from the datasheet, or the lowest one if the current must never be higher than wanted.",
            Field::Current => "Enter the one current you want, at most what the LED is rated for.",
        }
    }
}

struct Reading {
    /// Without the unit.
    value: f64,
    unit: String,
    /// The number for messages, with a dot as decimal mark.
    digits: String,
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

fn read(field: Field, text: &str, notes: &mut Vec<String>) -> Result<Reading, String> {
    let (name, example) = (field.name(), field.example());
    let shown = shorten(text);
    let invalid = || format!("{name}: \"{shown}\" is not a value this field can use. Enter a number with its unit, such as {example}.");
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
    if text.contains(['%', '±']) {
        return Err(format!("{name}: \"{shown}\" contains a percentage or tolerance, which is not used here. Enter one value, such as {example}. {}", field.range_hint()));
    }

    // 3V3 is 3.3 V: the letter stands where the decimal point would be.
    let after_mark = rest.strip_prefix(['V', 'v']).filter(|_| field != Field::Current);
    let split = after_mark.map(|r| r.split_at(r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len())));
    let (mantissa, exp, unit) = match split {
        Some((fraction, after)) if !fraction.is_empty() => {
            if !typed.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("{name}: \"{shown}\" has a decimal point and a V in its place. Use one of them, such as 3.3 V or 3V3."));
            }
            (format!("{typed}.{fraction}"), String::from("0"), format!("V{after}"))
        }
        _ => {
            let mantissa = decimal(typed, name, notes)?;
            let (exp, after) = exponent(rest).unwrap_or((String::from("0"), rest));
            (mantissa, exp, after.to_string())
        }
    };
    let unit: String = unit.trim().chars().map(|c| if c == 'μ' { 'µ' } else { c }).collect();
    if unit.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(format!("{name}: \"{shown}\" has a space between digits. Enter one number without spaces, such as {example}."));
    }
    if unit.contains(|c: char| c.is_ascii_digit() || matches!(plain(c), '-' | '+' | '/' | '|' | '*' | '~' | '…' | '@')) {
        let range = unit.contains(|c| matches!(plain(c), '-' | '~' | '…' | '/')) || unit.split_whitespace().any(|w| w.eq_ignore_ascii_case("to"));
        return Err(format!("{name}: \"{shown}\" is not one value. {}", if range { field.range_hint().to_string() } else { format!("Enter a single value, such as {example}, without a calculation or a second value.") }));
    }
    let size: f64 = format!("{mantissa}e{exp}").parse().map_err(|_| invalid())?;
    // A tiny number that became 0 is out of range instead.
    let value = if size == 0.0 && mantissa.contains(|c: char| ('1'..='9').contains(&c)) { f64::MIN_POSITIVE } else { size };
    let digits = format!("{mantissa}{}", if exp == "0" { String::new() } else { format!("e{exp}") });
    if value == 0.0 {
        return Err(format!("{name} is 0. Enter a value above 0, such as {example}."));
    }
    if negative {
        return Err(format!("{name} is negative. Enter its size without the minus sign, such as {example}."));
    }
    Ok(Reading { value, unit, digits })
}

/// Lower case without spaces.
fn tidy(unit: &str) -> String {
    unit.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase()
}

fn factor_to_volts(unit: &str) -> Option<f64> {
    Some(match tidy(unit).as_str() {
        "" | "v" | "volt" | "volts" | "vdc" => 1.0,
        "mv" if unit.starts_with('m') => 1e-3,
        "millivolt" | "millivolts" => 1e-3,
        "kv" | "kilovolt" | "kilovolts" => 1e3,
        _ => return None,
    })
}

/// Without a unit it is None too.
fn factor_to_amps(unit: &str) -> Option<f64> {
    Some(match tidy(unit).as_str() {
        "a" | "amp" | "amps" | "ampere" | "amperes" => 1.0,
        "ma" if unit.starts_with('m') => 1e-3,
        "milliamp" | "milliamps" | "milliampere" | "milliamperes" => 1e-3,
        "µa" | "ua" | "microamp" | "microamps" | "microampere" | "microamperes" => 1e-6,
        _ => return None,
    })
}

/// The text without spaces around it, if it is there and not too long.
fn field_text(field: Field, input: &str) -> Result<&str, String> {
    let name = field.name();
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is too long. Enter one value, at most {MAX_CHARS} characters."));
    }
    match input.trim() {
        "" => Err(format!("{name} is missing. Enter {}, such as {}.", match field {
            Field::Supply => "the DC supply voltage",
            Field::Forward => "the forward voltage of one LED",
            Field::Current => "the current you want through the LED",
        }, field.example())),
        text => Ok(text),
    }
}

/// Usual forward voltages in words, for a colour in place of a voltage.
fn colour(text: &str) -> Option<(&'static str, &'static str)> {
    if text.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    text.to_lowercase().split_whitespace().find_map(|word| Some(match word {
        "red" => ("1.8 to 2.1 V", "2 V"),
        "orange" | "amber" | "yellow" => ("1.9 to 2.2 V", "2.1 V"),
        "green" => ("2 to 3.1 V, depending on the type", "2.1 V for a simple indicator or 3 V for a very bright one"),
        "blue" => ("3 to 3.7 V", "3.2 V"),
        "white" => ("3 to 3.4 V", "3.2 V"),
        "infrared" | "ir" => ("1.2 to 1.7 V", "1.2 V"),
        _ => return None,
    }))
}

/// In V.
pub fn voltage(field: Field, input: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let (name, example) = (field.name(), field.example());
    let text = field_text(field, input)?;
    if let Some((range, estimate)) = colour(text).filter(|_| field == Field::Forward) {
        return Err(format!("forward_voltage: a colour does not give one exact voltage. For \"{}\", {range} is usual. Enter the value from the datasheet or, as an estimate, {estimate}.", shorten(text)));
    }
    let r = read(field, text, notes)?;
    let (n, unit) = (&r.digits, shorten(&r.unit));
    let Some(factor) = factor_to_volts(&r.unit) else {
        return Err(match tidy(&r.unit).as_str() {
            "mv" => format!("{name}: \"{n} {unit}\" with a capital M is megavolts. For millivolts write {n} mV."),
            "m" => format!("{name}: \"{n}{unit}\" is not clear. For millivolts write {n} mV, for volts {n} V."),
            "vac" | "vrms" | "vpp" | "vp-p" | "vp" | "vpk" | "vpeak" | "vacrms" => format!("{name}: \"{unit}\" is an AC voltage, but this calculation is for DC only. Enter the DC voltage, such as {example}, for example the one after a rectifier with a smoothing capacitor. Do not connect an LED to mains with only a resistor."),
            _ if factor_to_amps(&r.unit).is_some() => format!("{name}: \"{n} {unit}\" is a current, but this field is a voltage, such as {example}. Put the current in current."),
            _ => format!("{name}: \"{unit}\" is not a unit for a voltage. Use V, mV or kV, or no unit for V."),
        });
    };
    let value = r.value * factor;
    if !(VOLTS.0..=VOLTS.1).contains(&value) {
        return Err(format!("{name} is out of range. Voltages from 0.1 V to 1000 V are possible."));
    }
    Ok(value)
}

/// In A. Without a unit it is mA, as on most LED calculators.
pub fn current(input: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let r = read(Field::Current, field_text(Field::Current, input)?, notes)?;
    let (n, unit) = (&r.digits, shorten(&r.unit));
    let factor = match factor_to_amps(&r.unit) {
        Some(f) => f,
        None if r.unit.is_empty() && r.value < 1.0 => {
            return Err(format!("current: {n} without a unit could be amps or milliamps. Write {n} A ({}) or {n} mA.", crate::show::amps(r.value)));
        }
        None if r.unit.is_empty() => {
            notes.push(format!("current: {n} has no unit and was read as {n} mA. For amps write {n} A."));
            1e-3
        }
        None => {
            return Err(match tidy(&r.unit).as_str() {
                "ma" => format!("current: \"{n} {unit}\" with a capital M is megaamps. For milliamps write {n} mA."),
                "m" => format!("current: \"{n}{unit}\" is not clear. For milliamps write {n} mA."),
                "mah" | "ah" => format!("current: \"{n} {unit}\" is the charge of a battery, not a current. Enter the current you want through the LED, such as 20 mA."),
                "w" | "mw" => format!("current: \"{n} {unit}\" is a power. Divide it by the forward voltage of the LED: 1 W ÷ 3.2 V is about 310 mA."),
                _ if factor_to_volts(&r.unit).is_some() => format!("current: \"{n} {unit}\" is a voltage, but this field is a current, such as 20 mA. Put voltages in supply or forward_voltage."),
                _ => format!("current: \"{unit}\" is not a unit for a current. Use mA, A or µA (or uA)."),
            });
        }
    };
    let value = r.value * factor;
    // 10 A may come out as 10.000000000000002.
    if !(AMPS.0 * (1.0 - 1e-12)..=AMPS.1 * (1.0 + 1e-12)).contains(&value) {
        return Err("current is out of range. Currents from 1 µA to 10 A are possible. Small LEDs use about 5 to 20 mA; check the unit.".into());
    }
    Ok(value)
}

/// How many LEDs are in series. Blank is 1.
pub fn leds(input: &str) -> Result<u32, String> {
    let text = input.trim();
    if text.is_empty() {
        return Ok(1);
    }
    // 3.0 is what some callers send for 3.
    let whole = text.split_once('.').filter(|(_, f)| !f.is_empty() && f.bytes().all(|b| b == b'0')).map_or(text, |(w, _)| w);
    match whole.parse::<u32>() {
        Ok(n) if (1..=MAX_LEDS).contains(&n) => Ok(n),
        _ => Err(format!("leds: \"{}\" is not possible. Enter how many LEDs are in series with this one resistor, a whole number from 1 to {MAX_LEDS}.", shorten(text))),
    }
}
