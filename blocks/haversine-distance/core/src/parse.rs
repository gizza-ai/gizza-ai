//! Reads one point from text. Text with two plausible readings is an error that names
//! both, or is read the usual way with a note.

/// Per point.
pub const MAX_CHARS: usize = 200;

/// Decimal degrees, north and east positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub lat: f64,
    /// Above -180, up to 180.
    pub lon: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Axis {
    Lat,
    Lon,
}

#[derive(Clone, PartialEq, Debug)]
enum Token {
    /// The digits with a dot as decimal mark, and whether there was a minus or plus sign.
    Number { digits: String, sign: Option<char> },
    /// Degrees 0, minutes 1 or seconds 2, after a number.
    Mark(usize),
    /// N, S, E or W: the axis, the sign, and whether it was a small s.
    Side { axis: Axis, negative: bool, small_s: bool },
    /// "lat" or "lon" before a number.
    Label(Axis),
    /// A comma, semicolon, line break or tab.
    Separator,
}
use Token::*;

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Dashes, quotes and degree signs that phones, web pages and word processors use.
fn plain(c: char) -> char {
    match c {
        '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' => '-',
        '\u{2032}' | '\u{2019}' | '\u{2018}' | '\u{00B4}' | '`' | '\u{02B9}' | '\u{02BC}' => '\'',
        '\u{2033}' | '\u{201D}' | '\u{201C}' | '\u{02BA}' => '"',
        '\u{00BA}' | '\u{02DA}' => '°',
        '\n' | '\r' | '\t' | ';' => ';',
        c if c.is_whitespace() => ' ',
        c => c,
    }
}

const FORMATS: &str = "Enter latitude, then longitude, such as 51.5074, -0.1278 or 51°30'27\"N 0°7'40\"W";

/// A run of letters.
fn word(w: &str, name: &str, shown: &str) -> Result<Token, String> {
    let side = |axis, negative| Side { axis, negative, small_s: w == "s" };
    Ok(match w.to_lowercase().as_str() {
        "n" | "north" => side(Axis::Lat, false),
        "s" | "south" => side(Axis::Lat, true),
        "e" | "east" => side(Axis::Lon, false),
        "w" | "west" => side(Axis::Lon, true),
        "lat" | "latitude" => Label(Axis::Lat),
        "lon" | "lng" | "long" | "longitude" => Label(Axis::Lon),
        "o" => return Err(format!("{name}: the O in \"{shown}\" is west in French, Spanish and Italian, but east in German. Write W or E.")),
        "d" | "m" | "deg" | "min" | "sec" => return Err(format!("{name}: \"{shown}\" uses letters for degrees, minutes or seconds. Write the signs or spaces instead, such as 51°30'27\"N 0°7'40\"W or 51 30 27 N, 0 7 40 W.")),
        _ => return Err(format!("{name}: \"{shown}\" is not a pair of coordinates. {FORMATS}. Place names, addresses, links and map codes are not looked up.")),
    })
}

fn tokens(text: &str, name: &str, notes: &mut Vec<String>) -> Result<Vec<Token>, String> {
    let shown = shorten(text);
    let chars: Vec<char> = text.chars().map(plain).collect();
    let at = |i: usize| chars.get(i).copied().unwrap_or(' ');
    // "51,5074 -0,1278": a comma directly between digits in both of two parts that a space or
    // semicolon separates is a decimal comma.
    let flat: String = chars.iter().collect();
    let parts: Vec<&str> = flat.split([' ', ';']).map(|p| p.trim_matches(',')).filter(|p| !p.is_empty()).collect();
    let one_inner_comma = |p: &&str| p.split_once(',').is_some_and(|(a, b)| a.ends_with(|c: char| c.is_ascii_digit()) && b.starts_with(|c: char| c.is_ascii_digit()) && !b.contains(','));
    let decimal_comma = !flat.contains('.') && parts.iter().filter(|p| p.contains(',')).count() == 2 && parts.iter().filter(|p| p.contains(',')).all(one_inner_comma);

    let mut out: Vec<Token> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let signed = matches!(c, '-' | '+') && (at(i + 1).is_ascii_digit() || at(i + 1) == '.' && at(i + 2).is_ascii_digit());
        if signed && i > 0 && (at(i - 1).is_ascii_digit() || at(i - 1) == '.') {
            return Err(format!("{name}: in \"{shown}\" the {c} between two numbers could be a sign or a separator. Put a comma between latitude and longitude, such as 51.5074, -0.1278."));
        }
        if signed || c.is_ascii_digit() || c == '.' && at(i + 1).is_ascii_digit() {
            let start = if signed { i + 1 } else { i };
            let mut end = start;
            while at(end).is_ascii_digit() || at(end) == '.' || decimal_comma && at(end) == ',' && at(end + 1).is_ascii_digit() {
                end += 1;
            }
            let digits: String = chars[start..end].iter().map(|c| if *c == ',' { '.' } else { *c }).collect();
            if digits.matches('.').count() > 1 {
                return Err(format!("{name}: \"{}\" is not a number. Use one dot for the decimals. For degrees, minutes and seconds write 51°30'27\"N or 51 30 27 N.", shorten(&digits)));
            }
            if matches!(at(end), 'e' | 'E') && (at(end + 1).is_ascii_digit() || matches!(at(end + 1), '-' | '+') && at(end + 2).is_ascii_digit()) {
                return Err(format!("{name}: the {} in \"{shown}\" could be East or a power of ten. Write the number without an exponent, such as 0.00001, or put a comma after E.", at(end)));
            }
            out.push(Number { digits, sign: signed.then_some(c) });
            i = end;
        } else if c.is_alphabetic() {
            let end = (i..chars.len()).find(|&j| !chars[j].is_alphabetic()).unwrap_or(chars.len());
            let w: String = chars[i..end].iter().collect();
            out.push(word(&w, name, &shown)?);
            i = end;
        } else {
            match c {
                ' ' | '(' | ')' | '[' | ']' | '=' => {}
                ',' | ';' => out.push(Separator),
                '°' => out.push(Mark(0)),
                '\'' if at(i + 1) == '\'' => {
                    out.push(Mark(2));
                    i += 1;
                }
                '\'' => out.push(Mark(1)),
                '"' => out.push(Mark(2)),
                // 40:44:55, and "lat: 40".
                ':' if matches!(out.last(), Some(Number { .. } | Label(_))) => {}
                '-' | '+' => return Err(format!("{name}: the {c} in \"{shown}\" could be a sign or a separator. Write a minus sign directly before the number, and a comma between latitude and longitude, such as 51.5074, -0.1278.")),
                _ => return Err(format!("{name}: \"{shown}\" contains {c:?}, which is not part of a coordinate. {FORMATS}.")),
            }
            i += 1;
        }
    }
    if decimal_comma {
        notes.push(format!("{name}: the commas in \"{shown}\" were read as decimal commas."));
    }
    Ok(out)
}

/// One latitude or longitude: up to three numbers with their marks and letters.
#[derive(Default, Debug)]
struct Angle {
    numbers: Vec<(String, Option<char>, Option<usize>)>,
    side: Option<(Axis, bool, bool)>,
    label: Option<Axis>,
}

impl Angle {
    fn is_empty(&self) -> bool {
        self.numbers.is_empty() && self.side.is_none() && self.label.is_none()
    }

    fn axis(&self) -> Option<Axis> {
        self.side.map(|s| s.0).or(self.label)
    }

    /// Signed decimal degrees.
    fn degrees(&self, name: &str, shown: &str) -> Result<f64, String> {
        let bad = |why: &str| Err(format!("{name}: \"{shown}\" {why}"));
        if self.numbers.len() > 3 {
            return bad("has more than degrees, minutes and seconds in one coordinate. Use dots for decimals and one comma between latitude and longitude, such as 51.5074, -0.1278.");
        }
        let mut value = 0.0;
        for (i, (digits, sign, mark)) in self.numbers.iter().enumerate() {
            if mark.is_some_and(|m| m != i) {
                return bad("has degrees, minutes and seconds in the wrong order. Write ° after degrees, ' after minutes and \" after seconds, such as 51°30'27\"N. Write 0 for a missing part.");
            }
            if i > 0 && sign.is_some() {
                return bad("has a sign in front of the minutes or seconds. Write the sign only before the degrees, and a comma between latitude and longitude.");
            }
            if i + 1 < self.numbers.len() && digits.contains('.') {
                return bad("has decimals before the last part. Only the last of degrees, minutes and seconds can have decimals. Put a comma between latitude and longitude.");
            }
            let n: f64 = digits.parse().map_err(|_| format!("{name}: \"{}\" is not a number.", shorten(digits)))?;
            if i > 0 && n >= 60.0 {
                return bad("has minutes or seconds of 60 or more. They go from 0 to below 60.");
            }
            value += n / [1.0, 60.0, 3600.0][i];
        }
        let minus = self.numbers[0].1 == Some('-');
        if let Some((_, negative, small_s)) = self.side {
            if self.numbers[0].1.is_some() {
                return bad("has both a sign and a letter for the direction. Use one of them: -0.1278 or 0.1278 W.");
            }
            if small_s && self.numbers.len() == 3 && self.numbers[2].2.is_none() {
                return bad("has a small s that could be seconds or south. Write S for south, or \" for seconds followed by N or S.");
            }
            return Ok(if negative { -value } else { value });
        }
        Ok(if minus { -value } else { value })
    }
}

/// Splits the tokens where a new coordinate starts: at a separator, a label, a sign, a second
/// degree sign, after seconds, and after a direction (or before it, as in N51.5 W0.12).
fn split(tokens: &[Token], name: &str, shown: &str) -> Result<Vec<Angle>, String> {
    let leading = matches!(tokens.iter().find(|t| !matches!(t, Separator | Label(_))), Some(Side { .. }));
    // Without any other hint, two numbers are latitude and longitude, not degrees and minutes.
    let pair = tokens.iter().filter(|t| matches!(t, Number { .. })).count() == 2 && !tokens.iter().any(|t| matches!(t, Mark(_) | Side { .. } | Label(_)));
    let mut done: Vec<Angle> = Vec::new();
    let mut now = Angle::default();
    for t in tokens {
        let close = match t {
            Separator => !now.numbers.is_empty(),
            Label(_) => !now.is_empty(),
            Side { .. } => leading && (now.side.is_some() || !now.numbers.is_empty()),
            Number { sign, .. } => now.numbers.last().is_some_and(|n| pair || sign.is_some() || n.2 == Some(2)),
            Mark(_) => false,
        };
        if close {
            done.push(std::mem::take(&mut now));
        }
        match t {
            Separator => {}
            Label(axis) => now.label = Some(*axis),
            Number { digits, sign } => now.numbers.push((digits.clone(), *sign, None)),
            Side { axis, negative, small_s } => {
                now.side = Some((*axis, *negative, *small_s && !leading));
                if !leading {
                    done.push(std::mem::take(&mut now));
                }
            }
            Mark(m) => {
                // 51.5° 0.12°: the number before the second degree sign is the longitude.
                if *m == 0 && now.numbers.len() > 1 {
                    let last = now.numbers.pop();
                    done.push(std::mem::take(&mut now));
                    now.numbers.extend(last);
                }
                match now.numbers.last_mut() {
                    Some(n) if n.2.is_none() => n.2 = Some(*m),
                    _ => return Err(format!("{name}: \"{shown}\" has a degree, minute or second sign without a number before it. {FORMATS}.")),
                }
            }
        }
    }
    if !now.is_empty() {
        done.push(now);
    }
    if done.iter().any(|a| a.numbers.is_empty()) {
        return Err(format!("{name}: \"{shown}\" has a direction or label without a number, or two for one number. {FORMATS}."));
    }
    Ok(done)
}

/// Reads "latitude, longitude".
pub fn point(name: &str, input: &str, notes: &mut Vec<String>) -> Result<Point, String> {
    let text = input.trim();
    if text.is_empty() {
        return Err(format!("{name} is empty. {FORMATS}."));
    }
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is too long. Enter one point, at most {MAX_CHARS} characters."));
    }
    let shown = shorten(text);
    let tokens = tokens(text, name, notes)?;
    let angles = split(&tokens, name, &shown)?;
    let (first, second) = match angles.as_slice() {
        [] => return Err(format!("{name}: \"{shown}\" has no numbers. {FORMATS}.")),
        [_] => return Err(format!("{name}: \"{shown}\" is only one coordinate, or the comma between latitude and longitude is missing. {FORMATS}.")),
        [a, b] => (a, b),
        more => return Err(format!("{name}: \"{shown}\" has {} coordinates, but a point has two. Use dots for decimals, one comma between latitude and longitude, and give the other point in its own field.", more.len())),
    };
    if first.side.is_some() != second.side.is_some() {
        return Err(format!("{name}: only one number in \"{shown}\" has a direction. Add N or S to the latitude and E or W to the longitude, such as 51.5074 N, 0.1278 W."));
    }
    for a in [first, second] {
        if a.side.zip(a.label).is_some_and(|(s, l)| s.0 != l) {
            return Err(format!("{name}: in \"{shown}\" the label and the direction do not match. N and S are latitude, E and W are longitude."));
        }
    }
    let swapped = match (first.axis(), second.axis()) {
        (Some(a), Some(b)) if a == b => return Err(format!("{name}: \"{shown}\" has two {}. Give one latitude (N or S) and one longitude (E or W).", if a == Axis::Lat { "latitudes" } else { "longitudes" })),
        (Some(Axis::Lon), _) | (_, Some(Axis::Lat)) => true,
        _ => false,
    };
    let explicit = first.axis().is_some() || second.axis().is_some();
    let (lat, lon) = if swapped { (second, first) } else { (first, second) };
    let lon_has_side = lon.side.is_some();
    let (lat, lon) = (lat.degrees(name, &shown)?, lon.degrees(name, &shown)?);

    if lat.abs() > 90.0 {
        let hint = if !explicit && lat.abs() <= 360.0 && lon.abs() <= 90.0 {
            " It looks like the longitude is first. Write the latitude first, or add letters, such as 73.9857 W, 40.7484 N."
        } else {
            " Use a dot for decimals and spaces or signs between degrees, minutes and seconds."
        };
        return Err(format!("{name}: the latitude {} in \"{shown}\" is outside -90 to 90.{hint}", shorten(&lat.to_string())));
    }
    if !(-180.0..=360.0).contains(&lon) || lon > 180.0 && lon_has_side {
        return Err(format!("{name}: the longitude {} in \"{shown}\" is outside -180 to 180. Use a dot for decimals. West is negative.", shorten(&lon.to_string())));
    }
    let mut lon = lon;
    if lon > 180.0 {
        notes.push(format!("{name}: the longitude {lon} was read on a 0 to 360 scale, so as {}.", round(lon - 360.0, 6)));
        lon -= 360.0;
    }
    if lon == -180.0 {
        lon = 180.0;
    }
    if !explicit {
        // [lon, lat] is the order of GeoJSON, (lat, lon) that of most maps.
        if text.starts_with('[') {
            notes.push(format!("{name}: \"{shown}\" was read as [latitude, longitude]. GeoJSON has the longitude first: swap the numbers if they come from there."));
        }
        // 52,5 13 is hardly 52° and 5°13'.
        let marked = angles.iter().any(|a| a.numbers.iter().any(|n| n.2.is_some()));
        if !marked && first.numbers.len() != second.numbers.len() {
            return Err(format!("{name}: \"{shown}\" can be read in more than one way. Use dots for decimals and one comma between latitude and longitude, such as 51.5074, -0.1278."));
        }
        if !marked && first.numbers.len() > 1 {
            notes.push(format!("{name}: \"{shown}\" was read as degrees, minutes and seconds, not as several points."));
        }
        // 52,13 can be 52.13 without the longitude, and 52 13 can be 52°13'.
        let whole = angles.iter().all(|a| a.numbers.len() == 1 && a.numbers[0].2.is_none() && !a.numbers[0].0.contains('.'));
        let tight = text.split_once(',').is_some_and(|(a, b)| a.ends_with(|c: char| c.is_ascii_digit()) && b.starts_with(|c: char| c.is_ascii_digit()));
        if whole && (tight || !tokens.contains(&Separator)) {
            notes.push(format!("{name}: \"{shown}\" was read as latitude {lat} and longitude {lon}, not as one number."));
        }
    }
    Ok(Point { lat: lat + 0.0, lon: lon + 0.0 })
}

/// To this many decimals, and never -0.
pub fn round(x: f64, decimals: usize) -> f64 {
    format!("{x:.decimals$}").parse().unwrap_or(x) + 0.0
}
