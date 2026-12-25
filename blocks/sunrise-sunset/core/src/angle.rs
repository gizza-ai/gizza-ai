//! Reads one latitude or longitude: decimal degrees, or degrees, minutes and seconds.

use super::parse::{clean, quote};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Lat,
    Lon,
}

impl Axis {
    fn name(self) -> &'static str {
        if self == Axis::Lat { "latitude" } else { "longitude" }
    }

    fn formats(self) -> &'static str {
        if self == Axis::Lat {
            "Write decimal degrees such as 51.5074 or -33.8688 (south is negative), or 51°30'27\"N."
        } else {
            "Write decimal degrees such as 151.2093 or -0.1278 (west is negative), or 0°7'40\"W."
        }
    }
}

/// Dashes are plain already (parse::clean); quotes and degree signs come in many kinds.
fn plain(c: char) -> char {
    match c {
        '\u{2032}' | '\u{2019}' | '\u{2018}' | '\u{00B4}' | '`' | '\u{02B9}' | '\u{02BC}' => '\'',
        '\u{2033}' | '\u{201D}' | '\u{201C}' | '\u{02BA}' => '"',
        '\u{00BA}' | '\u{02DA}' => '°',
        c => c,
    }
}

/// A direction: the axis and whether it is negative.
fn side(word: &str) -> Option<(Axis, bool)> {
    match word.to_lowercase().as_str() {
        "n" | "north" => Some((Axis::Lat, false)),
        "s" | "south" => Some((Axis::Lat, true)),
        "e" | "east" => Some((Axis::Lon, false)),
        "w" | "west" => Some((Axis::Lon, true)),
        _ => None,
    }
}

/// Decimal degrees, north and east positive.
pub fn read(axis: Axis, text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let (name, formats) = (axis.name(), axis.formats());
    let text = clean(text, name)?;
    let q = quote(&text);
    if text.is_empty() {
        return Err(format!("Enter the {name}. {formats} Place names are not looked up."));
    }
    let bad = || Err(format!("The {name} {q} cannot be read. {formats} Place names are not looked up."));
    let mut chars: Vec<char> = text.chars().map(plain).collect();
    let digit = |chars: &[char], i: usize| chars.get(i).is_some_and(char::is_ascii_digit);

    // 51,5074 is a decimal comma. Anything else with a comma is two numbers.
    let commas: Vec<usize> = (0..chars.len()).filter(|i| matches!(chars[*i], ',' | ';')).collect();
    if let Some(&at) = commas.first() {
        let inner = at > 0 && digit(&chars, at - 1) && digit(&chars, at + 1);
        if commas.len() > 1 || chars[at] == ';' || !inner || chars.contains(&'.') {
            return Err(format!("The {name} {q} looks like more than one number. Enter the latitude and the longitude separately, with a dot for the decimals. {formats}"));
        }
        chars[at] = '.';
        notes.push(format!("The comma in the {name} {q} is read as a decimal comma."));
    }

    // Each number with its unit: 0 degrees, 1 minutes, 2 seconds.
    let mut parts: Vec<(f64, bool, Option<usize>)> = Vec::new();
    let mut sign = None;
    let mut direction: Option<(Axis, bool)> = None;
    let mut trailing = false;
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        let start = i;
        i += 1;
        if trailing && c != ' ' {
            if matches!(c, '0'..='9' | '-' | '+') && matches!(chars[start - 1], 'e' | 'E') {
                return Err(format!("The {} in the {name} {q} could be east or a power of ten. Write the number without an exponent, such as 0.00001.", chars[start - 1]));
            }
            return Err(format!("The {name} {q} goes on after the direction. Enter only the {name} here. {formats}"));
        }
        match c {
            ' ' => {}
            '0'..='9' | '.' => {
                while chars.get(i).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
                    i += 1;
                }
                let digits: String = chars[start..i].iter().collect();
                let Ok(n) = digits.parse::<f64>() else {
                    let wrong = if digits == "." { "a dot without digits" } else { "a number with more than one dot" };
                    return Err(format!("The {name} {q} has {wrong}. {formats}"));
                };
                parts.push((n, digits.contains('.'), None));
            }
            '-' | '+' if parts.is_empty() && sign.is_none() => sign = Some(c),
            '-' | '+' => {
                return Err(format!("The {name} {q} has a {c} after a number. Enter only the {name} here, and put a minus sign only in front. {formats}"));
            }
            '°' | '\'' | '"' => {
                let mut unit = match c {
                    '°' => 0,
                    '\'' => 1,
                    _ => 2,
                };
                if c == '\'' && chars.get(i) == Some(&'\'') {
                    i += 1;
                    unit = 2;
                }
                match parts.last_mut() {
                    Some((_, _, u @ None)) => *u = Some(unit),
                    _ => return bad(),
                }
            }
            // 51:30:27
            ':' if !parts.is_empty() => {}
            c if c.is_alphabetic() => {
                while chars.get(i).is_some_and(|c| c.is_alphabetic()) {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                if word.eq_ignore_ascii_case("o") && !parts.is_empty() {
                    return Err(format!("The O in the {name} {q} is west in French, Spanish and Italian, but east in German. Write W or E."));
                }
                let Some(found) = side(&word).filter(|_| direction.is_none()) else { return bad() };
                if word == "s" && parts.len() == 3 && parts[2].2.is_none() {
                    return Err(format!("The small s in the {name} {q} could be seconds or south. Write S for south, or \" after the seconds and then N or S."));
                }
                direction = Some(found);
                trailing = !parts.is_empty();
            }
            _ => return bad(),
        }
    }

    if parts.is_empty() || parts.len() > 3 {
        return bad();
    }
    let mut value = 0.0;
    for (i, (n, decimals, unit)) in parts.iter().enumerate() {
        if unit.is_some_and(|u| u != i) {
            return Err(format!("The {name} {q} does not start with degrees, or its minutes and seconds are in the wrong order. Write 0 for a missing part. {formats}"));
        }
        if *decimals && i + 1 < parts.len() {
            return Err(format!("The {name} {q} has decimals before its last number, so it can be read in several ways. {formats}"));
        }
        if i > 0 && *n >= 60.0 {
            return Err(format!("The {name} {q} has minutes or seconds of 60 or more."));
        }
        value += n / [1.0, 60.0, 3600.0][i];
    }
    if parts.len() > 1 && parts.iter().all(|p| p.2.is_none()) {
        notes.push(format!("The {name} {q} is read as degrees and minutes{}, not as decimals.", if parts.len() == 3 { " and seconds" } else { "" }));
    }
    match direction {
        Some((found, _)) if found != axis => {
            return Err(format!("{q} is a {}, but it is entered as the {name}. Check that the two are not swapped.", found.name()));
        }
        Some(_) if sign.is_some() => {
            return Err(format!("The {name} {q} has both a sign and a direction letter. Use one of them."));
        }
        Some((_, true)) => value = -value,
        None if sign == Some('-') => value = -value,
        _ => {}
    }
    match axis {
        Axis::Lat if value.abs() > 90.0 => Err(format!("The latitude must be from -90 to 90, not {q}. Check that latitude and longitude are not swapped.")),
        Axis::Lon if !(-180.0..=360.0).contains(&value) || value > 180.0 && direction.is_some() => {
            Err(format!("The longitude must be from -180 to 180, not {q}. West is negative."))
        }
        Axis::Lon if value > 180.0 => {
            value -= 360.0;
            notes.push(format!("The longitude {q} is read on a scale from 0 to 360, so as {}.", super::round(value, 6)));
            Ok(value)
        }
        // Never -0.
        _ => Ok(value + 0.0),
    }
}
