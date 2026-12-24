//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Limits of the size of a voltage, in V.
pub const MIN_VOLTS: f64 = 1e-6;
pub const MAX_VOLTS: f64 = 1e6;
/// Limits of a resistance, in Ω.
pub const MIN_OHMS: f64 = 1e-3;
pub const MAX_OHMS: f64 = 1e12;
/// Resistances below this without a unit get a note: 10 may be meant in kΩ.
pub const NOTE_OHMS: f64 = 1000.0;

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

fn is_unknown(text: &str) -> bool {
    text.is_empty() || text == "?" || text.eq_ignore_ascii_case("solve")
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Volts,
    Ohms,
}

impl Kind {
    fn example(self) -> &'static str {
        match self {
            Kind::Volts => "12 V or 3.3",
            Kind::Ohms => "4.7k, 330 or 1M",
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

fn read(name: &str, text: &str, kind: Kind, notes: &mut Vec<String>) -> Result<Reading, String> {
    let shown = shorten(text);
    let example = kind.example();
    let invalid = || format!("{name}: \"{shown}\" is not a value this field can use. Enter a number, with a unit if you like, such as {example}, or write solve to calculate it.");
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
    if text.contains('%') {
        return Err(match kind {
            Kind::Volts => format!("{name}: \"{shown}\" is a percentage. Enter the voltage in V, such as 2.5."),
            Kind::Ohms => format!("{name}: \"{shown}\" contains a percentage. Tolerances are not used here, so enter only the resistance, such as 4.7k."),
        });
    }

    // 4k7 is 4.7k and 3V3 is 3.3 V: the letter stands where the decimal point would be.
    let mark = rest.chars().next().filter(|c| match kind {
        Kind::Volts => matches!(c, 'V' | 'v'),
        Kind::Ohms => matches!(c, 'R' | 'r' | 'k' | 'K' | 'M' | 'm' | 'G'),
    });
    let split = mark.map(|c| rest[c.len_utf8()..].split_at(rest[c.len_utf8()..].find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len() - c.len_utf8())));
    let (mantissa, exp, unit) = match (mark, split) {
        (Some(c), Some((fraction, after))) if !fraction.is_empty() => {
            if !typed.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("{name}: \"{shown}\" has a decimal point and a letter in its place. Use one of them, such as {}.", if kind == Kind::Volts { "3.3 V or 3V3" } else { "4.7k or 4k7" }));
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
            if kind == Kind::Ohms && rest.starts_with('E') && !typed.contains(['.', ',']) && exp.starts_with(|c: char| c.is_ascii_digit()) {
                return Err(format!("{name}: {typed}E{exp} could be {typed} × 10^{exp} Ω or, in an older notation, {typed}.{exp} Ω. Write the number out, or use k or M, such as 4.7k."));
            }
            (mantissa, exp, after.to_string())
        }
    };
    let unit: String = unit.trim().chars().map(|c| if c == 'μ' { 'µ' } else { c }).collect();
    if unit.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(format!("{name}: \"{shown}\" has a space between digits. Enter one number without spaces, such as 1500."));
    }
    if unit.contains(|c: char| c.is_ascii_digit() || matches!(plain(c), '-' | '+' | '/' | '|' | '*' | '±' | '∥')) {
        return Err(format!("{name}: \"{shown}\" is not one value. Enter a single value, such as {example}, without ranges, fractions or calculations. Combine several resistors into one value first."));
    }
    let size: f64 = format!("{mantissa}e{exp}").parse().map_err(|_| invalid())?;
    // A tiny number that became 0 is out of range instead.
    let value = if size == 0.0 && mantissa.contains(|c: char| ('1'..='9').contains(&c)) { f64::MIN_POSITIVE } else { size };
    let digits = format!("{}{mantissa}{}", if negative { "-" } else { "" }, if exp == "0" { String::new() } else { format!("e{exp}") });
    Ok(Reading { value: if negative { -value } else { value }, unit, digits })
}

/// Lower case without spaces, and Ω as "ohm".
fn tidy(unit: &str) -> String {
    let unit: String = unit.chars().filter(|c| !c.is_whitespace()).collect();
    unit.replace(['Ω', '\u{2126}'], "ohm").to_lowercase()
}

fn factor_to_ohms(unit: &str) -> Option<f64> {
    let lower = tidy(unit);
    let prefix = lower.strip_suffix("ohms").or_else(|| lower.strip_suffix("ohm")).unwrap_or(&lower);
    Some(match prefix {
        "" | "r" => 1.0,
        "k" | "kil" | "kilo" => 1e3,
        "m" if unit.starts_with('M') => 1e6,
        "meg" | "mega" => 1e6,
        "g" | "gig" | "giga" => 1e9,
        "t" | "tera" => 1e12,
        "milli" => 1e-3,
        _ => return None,
    })
}

fn factor_to_volts(unit: &str) -> Option<f64> {
    let lower = tidy(unit);
    Some(match lower.as_str() {
        "" | "v" | "volt" | "volts" | "vdc" => 1.0,
        "mv" if unit.starts_with('m') => 1e-3,
        "millivolt" | "millivolts" => 1e-3,
        "kv" | "kilovolt" | "kilovolts" => 1e3,
        "µv" | "uv" | "microvolt" | "microvolts" => 1e-6,
        _ => return None,
    })
}

fn check_length(name: &str, text: &str) -> Result<(), String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{name} is too long. Enter one value, at most {MAX_CHARS} characters.")),
        None => Ok(()),
    }
}

/// In V. Can be negative, but not 0.
pub fn voltage(name: &str, input: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    check_length(name, input)?;
    let text = input.trim();
    if is_unknown(text) {
        return Ok(None);
    }
    let r = read(name, text, Kind::Volts, notes)?;
    let (n, unit) = (&r.digits, shorten(&r.unit));
    let Some(factor) = factor_to_volts(&r.unit) else {
        return Err(match tidy(&r.unit).as_str() {
            "mv" => format!("{name}: \"{n} {unit}\" with a capital M is megavolts. For millivolts write {n} mV."),
            "m" => format!("{name}: \"{n}{unit}\" is not clear. For millivolts write {n} mV, for volts {n} V."),
            "k" => format!("{name}: \"{n}{unit}\" looks like a resistance. This field is a voltage: for kilovolts write {n} kV."),
            "vac" | "vrms" | "vpp" | "vp-p" | "vp" | "vpk" | "vpeak" | "vp.p." => format!("{name}: \"{unit}\" is an AC voltage. The formula also holds for AC if both voltages are of the same kind (RMS, peak or peak-to-peak), so write {n} V. The powers are only right with RMS values."),
            _ if factor_to_ohms(&r.unit).is_some() => format!("{name}: \"{n} {unit}\" is a resistance, but this field is a voltage, such as 12 V. Put resistances in r1, r2 or load."),
            _ => format!("{name}: \"{unit}\" is not a unit for a voltage. Use V, mV, µV (or uV) or kV, or no unit for V."),
        });
    };
    let value = r.value * factor;
    if value == 0.0 {
        return Err(match name {
            "vout" => "vout is 0 V. That is a short circuit from the output to ground, not a divider. Enter a voltage between 0 and vin.".into(),
            _ => format!("{name} is 0 V, so there is nothing to divide. Enter a voltage other than 0, such as 12 V."),
        });
    }
    if !(MIN_VOLTS..=MAX_VOLTS).contains(&value.abs()) {
        return Err(format!("{name} is out of range. Voltages from 1 µV to 1000 kV are possible."));
    }
    Ok(Some(value))
}

/// In Ω, above 0.
pub fn resistance(name: &str, input: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    check_length(name, input)?;
    let text = input.trim();
    if is_unknown(text) {
        return Ok(None);
    }
    let r = read(name, text, Kind::Ohms, notes)?;
    let (n, unit) = (&r.digits, shorten(&r.unit));
    let Some(factor) = factor_to_ohms(&r.unit) else {
        return Err(match tidy(&r.unit).as_str() {
            "m" | "mohm" | "mohms" => format!("{name}: a small m could be milliohms or megohms. For megohms write {n}M, for milliohms write {n} milliohm."),
            "a" | "ma" | "µa" | "ua" if name == "load" => format!("load: \"{n} {unit}\" is a current, but this field is the resistance of the load. Divide the output voltage by the current: 3.3 V ÷ 10 mA is 330 Ω."),
            "w" | "mw" if name == "load" => format!("load: \"{n} {unit}\" is a power, but this field is the resistance of the load. It is voltage × voltage ÷ power: 5 V and 0.5 W is 50 Ω."),
            _ if factor_to_volts(&r.unit).is_some() => format!("{name}: \"{n} {unit}\" is a voltage, but this field is a resistance, such as 4.7k. Put voltages in vin or vout."),
            _ => format!("{name}: \"{unit}\" is not a unit for a resistance. Use Ω (or ohm or R), k for kΩ, M for MΩ or G for GΩ, or no unit for Ω."),
        });
    };
    let value = r.value * factor;
    if value < 0.0 {
        return Err(format!("{name} is negative, but a resistance is always above 0. Enter a value such as 4.7k."));
    }
    if value == 0.0 {
        return Err(match name {
            "r1" => "r1 is 0 Ω. The output is then connected directly to the input, so vout is the same as vin. Enter a value above 0.".into(),
            "r2" => "r2 is 0 Ω. The output is then connected directly to ground, so vout is 0 V. Enter a value above 0.".into(),
            _ => "load is 0 Ω, which is a short circuit: vout would be 0 V. Enter a value above 0, or leave it empty if there is no load.".to_string(),
        });
    }
    if !(MIN_OHMS..=MAX_OHMS).contains(&value) {
        return Err(format!("{name} is out of range. Resistances from 0.001 Ω to 1000 GΩ are possible."));
    }
    if r.unit.is_empty() && value < NOTE_OHMS {
        notes.push(format!("{name}: {n} has no unit and was read as {n} Ω. For kilohms write {n}k."));
    }
    Ok(Some(value))
}

/// The resistance of the load, or None if there is none.
pub fn load(input: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    check_length("load", input)?;
    let text = input.trim();
    if text == "?" || text.eq_ignore_ascii_case("solve") {
        return Err("load cannot be calculated. Enter its resistance, such as 10k, or leave it empty if nothing is connected to the output.".into());
    }
    if ["none", "no", "no load", "open", "infinite", "∞"].contains(&text.to_lowercase().as_str()) {
        return Ok(None);
    }
    resistance("load", input, notes)
}
