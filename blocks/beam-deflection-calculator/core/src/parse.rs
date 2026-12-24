//! Reading numbers, lengths, moduli and limits as people write them. Everything
//! that could mean two things is refused, or named in a note.
use crate::Limit;

pub const MAX_CHARS: usize = 60;
pub const MAX_LOAD_CHARS: usize = 1000;
/// The longest span in m.
pub const MAX_SPAN: f64 = 1000.0;
pub const FOOT: f64 = 0.3048;
pub const INCH: f64 = 0.0254;
/// Pound-force and psi in SI units.
pub const POUND: f64 = 4.448_221_615_260_5;
pub const PSI: f64 = POUND / (INCH * INCH);
/// E in N/m²: from very soft rubber to beyond diamond.
const MODULUS: (f64, f64) = (1e5, 2e12);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Units {
    Metric,
    Imperial,
}

/// The unit system, or None to follow the unit of the span.
pub fn units(name: &str) -> Result<Option<Units>, String> {
    match name.trim().to_lowercase().as_str() {
        "" | "auto" => Ok(None),
        "metric" => Ok(Some(Units::Metric)),
        "imperial" => Ok(Some(Units::Imperial)),
        _ => Err(format!("units must be auto, metric or imperial, not \"{}\".", shorten(name.trim()))),
    }
}

/// A quantity in SI units, and how it was written if it had a unit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quantity {
    pub value: f64,
    pub given: Option<String>,
}

/// Six significant digits, without trailing zeros and without an exponent.
/// Whole numbers keep all their digits.
pub fn sig(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return if v == 0.0 { "0".into() } else { v.to_string() };
    }
    let decimals = (5 - v.abs().log10().floor() as i32).clamp(0, 20) as usize;
    let s = format!("{v:.decimals$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s };
    if s.trim_start_matches('-').bytes().all(|b| b == b'0' || b == b'.') { "0".into() } else { s.into() }
}

pub fn shorten(s: &str) -> String {
    let clean: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    match clean.char_indices().nth(40) {
        Some((i, _)) => format!("{}...", &clean[..i]),
        None => clean,
    }
}

/// Trimmed, with typographic minus signs, spaces and superscripts replaced.
pub fn clean(text: &str, name: &str, most: usize) -> Result<String, String> {
    let text = text.trim();
    if text.chars().nth(most).is_some() {
        return Err(format!("{name} is longer than {most} characters."));
    }
    let mut out = String::with_capacity(text.len());
    let mut raised = false;
    for c in text.chars() {
        let power = "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|p| p == c);
        if (power.is_some() || c == '⁻') && !raised {
            out.push('^');
        }
        raised = power.is_some() || c == '⁻';
        match (power, c) {
            (Some(n), _) => out.push(char::from(b'0' + n as u8)),
            (_, '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' | '⁻') => out.push('-'),
            (_, c) if c.is_whitespace() => out.push(' '),
            _ => out.push(c),
        }
    }
    Ok(out)
}

/// The number at the start of the text, what follows it, and how it was written.
pub fn number<'a>(text: &'a str, name: &str, notes: &mut Vec<String>) -> Result<(f64, &'a str, &'a str), String> {
    let fail = |why: String| format!("{name} \"{}\" cannot be read: {why}", shorten(text));
    let bad = |why: String| Err(fail(why));
    let (negative, body) = match text.trim_start().strip_prefix('-') {
        Some(rest) => (true, rest.trim_start()),
        None => (false, text.trim_start().strip_prefix('+').unwrap_or(text).trim_start()),
    };
    let end = body.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(body.len());
    let (written, mut rest) = body.split_at(end);
    if !written.contains(|c: char| c.is_ascii_digit()) {
        return bad("it does not start with a number.".into());
    }
    let mut plain = decimal(written).map_err(fail)?;
    if plain != written {
        notes.push(format!("{name}: \"{written}\" was read as {plain}."));
    }
    // An exponent, as e6 or ×10^6, but not the start of a word.
    let power = rest.strip_prefix(['e', 'E']).or_else(|| {
        let r = rest.trim_start().strip_prefix(['x', 'X', '×', '*', '·'])?;
        r.trim_start().strip_prefix("10")?.trim_start().strip_prefix('^')
    });
    if let Some(tail) = power {
        let signs = usize::from(tail.starts_with(['+', '-']));
        let digits = tail[signs..].bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 {
            plain = format!("{plain}e{}", &tail[..signs + digits]);
            rest = &tail[signs + digits..];
        }
    }
    let rest = rest.trim();
    if rest.starts_with(|c: char| c.is_ascii_digit()) {
        return bad("there is a space inside the number, or there are two numbers. Write 1500, not 1 500, and decimals instead of fractions.".into());
    }
    if rest.strip_prefix('/').is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit())) {
        return bad("fractions are not supported here. Write 0.5 instead of 1/2.".into());
    }
    let value: f64 = plain.parse().map_err(|_| format!("{name} \"{}\" is not a number.", shorten(text)))?;
    if !value.is_finite() {
        return bad("the number is too large.".into());
    }
    Ok((if negative { -value } else { value }, rest, written))
}

/// Digits with separators to a plain decimal number.
fn decimal(s: &str) -> Result<String, String> {
    let grouped = |s: &str, sep: char| {
        let mut parts = s.split(sep);
        let first = parts.next().unwrap_or("");
        (1..=3).contains(&first.len()) && !first.starts_with('0') && parts.all(|p| p.len() == 3)
    };
    let (dots, commas) = (s.matches('.').count(), s.matches(',').count());
    let unclear = || Err("the dots and commas are not clear. Use a dot for decimals and no thousands separators, as in 1500.5.".to_string());
    match (dots, commas) {
        (0 | 1, 0) => Ok(s.into()),
        (_, 0) => unclear(),
        (0, 1) => {
            let (before, after) = s.split_once(',').unwrap_or((s, ""));
            if after.is_empty() {
                return unclear();
            }
            if after.len() == 3 && grouped(s, ',') {
                return Err(format!("it could be {before}{after} or {before}.{after}. Write {before}{after} or {before}.{after}."));
            }
            Ok(format!("{}.{after}", if before.is_empty() { "0" } else { before }))
        }
        (0, _) if grouped(s, ',') => Ok(s.replace(',', "")),
        (_, _) => {
            let comma_last = s.rfind(',') > s.rfind('.');
            let (group, point) = if comma_last { ('.', ',') } else { (',', '.') };
            match s.rsplit_once(point) {
                Some((whole, part)) if !part.is_empty() && grouped(whole, group) => Ok(format!("{}.{part}", whole.replace(group, ""))),
                _ => unclear(),
            }
        }
    }
}

/// Lower case without spaces and ^, for looking up units.
pub fn key(unit: &str) -> String {
    unit.chars().filter(|c| !matches!(c, ' ' | '^')).flat_map(char::to_lowercase).collect()
}

pub fn length_unit(key: &str) -> Option<(&'static str, f64)> {
    Some(match key {
        "m" | "meter" | "meters" | "metre" | "metres" => ("m", 1.0),
        "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => ("cm", 0.01),
        "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => ("mm", 0.001),
        "ft" | "foot" | "feet" | "'" | "\u{2032}" | "\u{2019}" => ("ft", FOOT),
        "in" | "inch" | "inches" | "\"" | "\u{2033}" | "\u{201d}" | "''" => ("in", INCH),
        "yd" | "yds" | "yard" | "yards" => ("yd", 0.9144),
        _ => return None,
    })
}

/// A length in m and its unit. `default` is the unit of a bare number; None
/// makes the unit compulsory.
pub fn length(text: &str, name: &str, default: Option<&'static str>, notes: &mut Vec<String>) -> Result<(Quantity, &'static str), String> {
    let text = clean(text, name, MAX_CHARS)?;
    let (n, unit, written) = number(&text, name, notes)?;
    let (value, unit) = if unit.is_empty() {
        let Some(unit) = default.or(if n == 0.0 { Some("m") } else { None }) else {
            return Err(format!("{name}: {written} has no unit. Write for example {written} mm or {written} in."));
        };
        let size = length_unit(unit).map_or(1.0, |u| u.1);
        return Ok((Quantity { value: finite(n * size, name)?, given: None }, unit));
    } else if unit == "M" {
        return Err(format!("{name}: \"M\" is not a unit of length. Write {written} m for meters."));
    } else if let Some(v) = feet_and_inches(&text, n, unit, name, notes)? {
        (v, "ft")
    } else {
        let u = length_unit(&key(unit)).ok_or_else(|| format!("{name}: \"{}\" is not a known unit of length. Use m, cm, mm, ft, in or yd.", shorten(unit)))?;
        if u.0 == "ft" && (written.ends_with(".10") || written.ends_with(".11")) {
            let (feet, inches) = written.split_once('.').unwrap_or((written, ""));
            notes.push(format!("{name}: {written} ft was read as a decimal number of feet, not as {feet} ft {inches} in."));
        }
        (n * u.1, u.0)
    };
    if value != 0.0 && value.abs() < 1e-6 {
        return Err(format!("{name} must be at least 0.001 mm."));
    }
    Ok((Quantity { value: finite(value, name)?, given: Some(text) }, unit))
}

fn finite(v: f64, name: &str) -> Result<f64, String> {
    if v.abs() < 1e9 { Ok(v) } else { Err(format!("{name} is too large.")) }
}

/// "5 ft 6 in", 5'6" and 5'6, in m.
fn feet_and_inches(text: &str, feet: f64, unit: &str, name: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let Some(at) = unit.find(|c: char| c.is_ascii_digit()) else { return Ok(None) };
    let (first, second) = unit.split_at(at);
    let first = key(first);
    let first = first.strip_suffix('-').unwrap_or(&first);
    if length_unit(first).map(|u| u.0) != Some("ft") {
        return Ok(None);
    }
    let (inches, unit, _) = number(second, name, notes)?;
    let unit = key(unit);
    let marked = !first.starts_with('f');
    if !(length_unit(&unit).is_some_and(|u| u.0 == "in") || (unit.is_empty() && marked)) || feet.fract() != 0.0 || !(0.0..12.0).contains(&inches) {
        return Err(format!("{name} \"{}\" cannot be read. Write feet and inches as 5 ft 6 in, with fewer than 12 inches.", shorten(text)));
    }
    let size = feet.abs() * FOOT + inches * INCH;
    Ok(Some(if text.starts_with('-') { -size } else { size }))
}

fn modulus_unit(key: &str) -> Option<(&'static str, f64)> {
    Some(match key {
        "pa" | "n/m2" => ("Pa", 1.0),
        "kpa" | "kn/m2" => ("kPa", 1e3),
        "mpa" | "n/mm2" | "mn/m2" => ("MPa", 1e6),
        "gpa" | "kn/mm2" => ("GPa", 1e9),
        "n/cm2" => ("N/cm²", 1e4),
        "kn/cm2" => ("kN/cm²", 1e7),
        "psi" | "lb/in2" | "lbf/in2" | "lbs/in2" => ("psi", PSI),
        "ksi" | "kip/in2" | "kips/in2" | "k/in2" => ("ksi", PSI * 1e3),
        "msi" | "mpsi" => ("Msi", PSI * 1e6),
        _ => return None,
    })
}

/// E in N/m².
pub fn modulus(text: &str, units: Units, notes: &mut Vec<String>) -> Result<Quantity, String> {
    const NAME: &str = "elastic_modulus";
    let text = clean(text, NAME, MAX_CHARS)?;
    let metric = units == Units::Metric;
    if !text.contains(|c: char| c.is_ascii_digit()) {
        let k = key(&text);
        let (name, value, note) = match k.as_str() {
            "steel" | "structuralsteel" | "carbonsteel" => (
                "steel",
                if metric { 200e9 } else { 29e6 * PSI },
                if metric { "steel was read as 200 GPa. Eurocode 3 uses 210 GPa; stainless steel is lower." } else { "steel was read as 29000 ksi, the AISC value; stainless steel is lower." },
            ),
            "aluminum" | "aluminium" => (
                "aluminum",
                if metric { 70e9 } else { 10.1e6 * PSI },
                if metric { "aluminum was read as 70 GPa, the Eurocode 9 value; alloys differ slightly." } else { "aluminum was read as 10100 ksi, the usual Aluminum Design Manual value; alloys differ slightly." },
            ),
            _ => {
                return Err(format!(
                    "elastic_modulus \"{}\" is not known. Enter a number with a unit such as 200 GPa or 29000 ksi, or steel or aluminum. Wood and concrete differ too much by grade: use the value of yours, for example 11 GPa.",
                    shorten(&text)
                ))
            }
        };
        notes.push(note.into());
        return Ok(Quantity { value, given: Some(name.into()) });
    }
    let (n, unit, written) = number(&text, NAME, notes)?;
    if unit.is_empty() {
        return Err(format!("elastic_modulus: {written} has no unit. Write for example {written} GPa, {written} MPa or {written} ksi. Steel is 200 GPa, 200000 MPa or 29000 ksi."));
    }
    let u = modulus_unit(&key(unit)).ok_or_else(|| format!("elastic_modulus: \"{}\" is not a known unit. Use GPa, MPa, N/mm2, Pa, psi or ksi.", shorten(unit)))?;
    let value = n * u.1;
    if !(MODULUS.0..=MODULUS.1).contains(&value) {
        return Err(format!("elastic_modulus must be between 0.1 MPa and 2000 GPa; {} is {} GPa. Steel is 200 GPa or 29000 ksi.", shorten(&text), sig(value / 1e9)));
    }
    if value < 0.5e9 {
        notes.push(format!("elastic_modulus: {} is as soft as rubber or soft plastic. Steel is 200 GPa, wood about 10 GPa. Check the unit.", shorten(&text)));
    }
    Ok(Quantity { value, given: Some(text) })
}

/// "L/360", "360" or a length.
pub fn limit(text: &str, notes: &mut Vec<String>) -> Result<Limit, String> {
    const NAME: &str = "limit";
    let text = clean(text, NAME, MAX_CHARS)?;
    let k = key(&text);
    let part = |s: &str| s.parse::<f64>().ok().filter(|n| (1.0..=1e6).contains(n) && s.bytes().all(|b| b.is_ascii_digit() || b == b'.'));
    let wrong = || format!("limit \"{}\" cannot be read. Write L/360 for a part of the span, or a length such as 10 mm.", shorten(&text));
    if let Some(rest) = k.strip_prefix("l/").or_else(|| k.strip_prefix("span/")).or_else(|| k.strip_prefix("1/")) {
        return part(rest).map(Limit::Part).ok_or_else(wrong);
    }
    if let Some(n) = part(&k) {
        if n < 100.0 {
            return Err(format!("limit: {n} has no unit. Write {n} mm or {n} in for a length, or L/{n} for a part of the span."));
        }
        notes.push(format!("limit: {n} was read as L/{n}."));
        return Ok(Limit::Part(n));
    }
    let q = length(&text, NAME, None, notes)?.0;
    if q.value > 0.0 { Ok(Limit::Length(q.value)) } else { Err("limit must be more than 0, for example L/360 or 10 mm.".into()) }
}
