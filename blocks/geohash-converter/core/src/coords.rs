//! Reads one pair of coordinates from text, exactly. What has two likely readings is refused
//! with advice, or read the usual way with a note.
use crate::cell::DEG;
use gizza_ai_number_text::{read, shorten};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Order {
    LatLon,
    LonLat,
}

/// In ticks, north and east positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub lat: i128,
    pub lon: i128,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Axis {
    Lat,
    Lon,
}

#[derive(Clone, PartialEq, Debug)]
enum Token {
    /// Digits with a point, and the sign in front.
    Number(String, Option<char>),
    /// 0 for °, 1 for ', 2 for ".
    Mark(usize),
    /// N, S, E, W: negative for S and W. The last one: a small s.
    Side(Axis, bool, bool),
    Label(Axis),
    Comma,
}
use Token::*;

const ADVICE: &str = "Write for example 57.64911, 10.40744 or 57°38'57\"N 10°24'27\"E";

pub fn is_label(word: &str) -> bool {
    label(word).is_some()
}

fn label(word: &str) -> Option<Token> {
    match word.to_lowercase().as_str() {
        "lat" | "latitude" => Some(Label(Axis::Lat)),
        "lon" | "lng" | "long" | "longitude" => Some(Label(Axis::Lon)),
        _ => None,
    }
}

/// Signs as phones, web pages and word processors write them.
fn usual(c: char) -> char {
    match c {
        '\u{2212}' | '\u{2010}'..='\u{2013}' => '-',
        '\u{2032}' | '\u{2018}' | '\u{2019}' | '\u{b4}' | '`' | '\u{2b9}' | '\u{2bc}' => '\'',
        '\u{2033}' | '\u{201c}' | '\u{201d}' | '\u{2ba}' => '"',
        '\u{ba}' | '\u{2da}' => '°',
        c if c.is_whitespace() => ' ',
        c => c,
    }
}

/// "51,5074 -0,1278": two parts, each with one comma between digits, and no point anywhere.
fn decimal_commas(text: &str) -> bool {
    let inner = |p: &str| p.split_once(',').is_some_and(|(a, b)| a.ends_with(|c: char| c.is_ascii_digit()) && b.starts_with(|c: char| c.is_ascii_digit()) && !b.contains(','));
    let mut parts = text.split(' ').map(|p| p.trim_matches(',')).filter(|p| p.contains(|c: char| c.is_ascii_digit()));
    !text.contains('.') && parts.next().is_some_and(inner) && parts.next().is_some_and(inner) && parts.next().is_none()
}

fn tokens(text: &str, notes: &mut Vec<String>) -> Result<Vec<Token>, String> {
    let flat: String = text.replace(';', ", ").chars().map(usual).collect();
    let commas = decimal_commas(&flat);
    if commas {
        notes.push("The commas between digits were read as decimal commas.".into());
    }
    let chars: Vec<char> = flat.chars().collect();
    let at = |i: usize| chars.get(i).copied().unwrap_or(' ');
    let numeric = |i: usize| at(i).is_ascii_digit() || at(i) == '.' && at(i + 1).is_ascii_digit();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if numeric(i) || matches!(c, '-' | '+') && numeric(i + 1) {
            let sign = matches!(c, '-' | '+').then_some(c);
            if sign.is_some() && i > 0 && (at(i - 1).is_ascii_digit() || at(i - 1) == '.') {
                return Err(format!("the {c} between two numbers could be a sign or a separator. Put a comma between latitude and longitude"));
            }
            let start = i + usize::from(sign.is_some());
            i = start;
            while at(i).is_ascii_digit() || at(i) == '.' || commas && at(i) == ',' && at(i + 1).is_ascii_digit() {
                i += 1;
            }
            let mut number: String = chars[start..i].iter().map(|c| if *c == ',' { '.' } else { *c }).collect();
            // An exponent: 1.5e-5. With plain digits, as in 51E5, it could be East.
            let signed = usize::from(matches!(at(i + 1), '-' | '+'));
            if matches!(at(i), 'e' | 'E') && at(i + 1 + signed).is_ascii_digit() {
                if signed == 0 && !number.contains('.') {
                    return Err(format!("the {} after {} could mean East or a power of ten. Write the number without an exponent, or put a comma after E", at(i), shorten(&number, 20)));
                }
                let from = i;
                i += 1 + signed;
                while at(i).is_ascii_digit() {
                    i += 1;
                }
                number.extend(&chars[from..i]);
            }
            if number.matches('.').count() > 1 {
                return Err(format!("{} is not a number. Use one point for the decimals, and write degrees, minutes and seconds as 57°38'57\"N", shorten(&number, 20)));
            }
            // `read` takes off the exponent. It wants a digit after the point, and 57. has none.
            let number = number.replace(".e", "e").replace(".E", "E");
            let plain = read(number.trim_end_matches('.')).map_err(|e| e.trim_end_matches('.').to_string())?.plain;
            out.push(Number(plain, sign));
            continue;
        }
        if c.is_alphabetic() {
            let end = (i..chars.len()).find(|&j| !chars[j].is_alphabetic()).unwrap_or(chars.len());
            let word: String = chars[i..end].iter().collect();
            i = end;
            out.push(match word.to_lowercase().as_str() {
                "n" | "north" => Side(Axis::Lat, false, false),
                "s" | "south" => Side(Axis::Lat, true, word == "s"),
                "e" | "east" => Side(Axis::Lon, false, false),
                "w" | "west" => Side(Axis::Lon, true, false),
                "o" => return Err("O means west in French, Spanish and Italian, but east in German. Write W or E".into()),
                lower => match label(lower) {
                    Some(label) => label,
                    None => return Err(format!("\"{}\" is not part of coordinates. Enter two numbers, or a geohash, which has only digits and letters, and put each on its own line. Names and addresses are not looked up", shorten(&word, 20))),
                },
            });
            continue;
        }
        i += 1;
        match c {
            ' ' | '(' | ')' | '[' | ']' | '{' | '}' | '=' => {}
            ',' => out.push(Comma),
            '°' => out.push(Mark(0)),
            '\'' if at(i) == '\'' => {
                i += 1;
                out.push(Mark(2));
            }
            '\'' => out.push(Mark(1)),
            // Quotes around a label, as in {"lat": 57.6, "lon": 10.4}.
            '"' if at(i).is_alphabetic() && !matches!(out.last(), Some(Number(..))) || matches!(out.last(), Some(Label(_))) => {}
            '"' => out.push(Mark(2)),
            // 57:38:57 and lat: 57.6
            ':' if matches!(out.last(), Some(Number(..) | Label(_))) => {}
            '-' | '+' => return Err(format!("the {c} could be a sign or a separator. Write a minus sign directly before the number, and a comma between latitude and longitude")),
            _ => return Err(format!("{c:?} is not part of coordinates. {ADVICE}")),
        }
    }
    Ok(out)
}

/// The size of a plain decimal number of degrees (0), minutes (1) or seconds (2), in ticks.
/// What is left after 24 decimals is cut off, or counts as one tick more with `up`.
fn ticks(plain: &str, part: usize, up: bool) -> i128 {
    let (whole, decimals) = plain.split_once('.').unwrap_or((plain, ""));
    // Seven digits are out of range anyway.
    let whole: i128 = whole.chars().take(7).collect::<String>().parse().unwrap_or(0);
    let kept: String = decimals.chars().chain(std::iter::repeat('0')).take(24).collect();
    let rest = up && decimals.chars().skip(24).any(|c| c != '0');
    let (unit, scale) = [(DEG, 3600), (DEG / 60, 60), (DEG / 3600, 1)][part];
    whole * unit + kept.parse::<i128>().unwrap_or(0) * scale + i128::from(rest)
}

/// One latitude or longitude.
struct Angle {
    value: i128,
    axis: Option<Axis>,
    /// Whether N, S, E or W was written.
    side: bool,
    numbers: usize,
    marked: bool,
    whole: bool,
}

fn angle(tokens: &[Token]) -> Result<Angle, String> {
    let (mut numbers, mut sides, mut labels) = (Vec::new(), Vec::new(), Vec::new());
    for t in tokens {
        match t {
            Number(digits, sign) => numbers.push((digits, *sign, None)),
            Mark(m) => match numbers.last_mut() {
                Some(n) if n.2.is_none() => n.2 = Some(*m),
                _ => return Err(format!("there is a degree, minute or second sign without a number before it. {ADVICE}")),
            },
            Side(axis, negative, small_s) => sides.push((*axis, *negative, *small_s)),
            Label(axis) => labels.push(*axis),
            Comma => return Err("there are too many commas. Use points for decimals and one comma between latitude and longitude".into()),
        }
    }
    if numbers.is_empty() {
        return Err(format!("a number is missing. {ADVICE}"));
    }
    if numbers.len() > 3 {
        return Err("there are too many numbers. Put a comma between latitude and longitude, and enter one place per line".into());
    }
    let negative = numbers[0].1 == Some('-') || sides.first().is_some_and(|s| s.1);
    let mut value = 0;
    for (i, (digits, sign, mark)) in numbers.iter().enumerate() {
        if mark.is_some_and(|m| m != i) {
            return Err("degrees, minutes and seconds are not in that order. Write ° after degrees, ' after minutes and \" after seconds, and 0 for a missing part".into());
        }
        if i > 0 && sign.is_some() {
            return Err("there is a sign in front of minutes or seconds. Put a comma between latitude and longitude".into());
        }
        if i + 1 < numbers.len() && digits.contains('.') {
            return Err("only the last of degrees, minutes and seconds can have decimals. Put a comma between latitude and longitude".into());
        }
        let size = ticks(digits, i, negative);
        if i > 0 && size >= if i == 1 { DEG } else { DEG / 60 } {
            return Err("minutes and seconds must be below 60".into());
        }
        value += size;
    }
    if let Some((axis, _, small_s)) = sides.first() {
        if numbers[0].1.is_some() {
            return Err("there is both a sign and a letter for the direction. Use one of them: -10.4 or 10.4 W".into());
        }
        if *small_s && numbers.len() == 3 && numbers[2].2.is_none() {
            return Err("the small s could mean seconds or south. Write S for south, or \" for seconds".into());
        }
        if labels.first().is_some_and(|l| l != axis) {
            return Err("the label and the direction do not match. N and S are latitude, E and W are longitude".into());
        }
    }
    Ok(Angle {
        value: if negative { -value } else { value },
        axis: sides.first().map(|s| s.0).or(labels.first().copied()),
        side: !sides.is_empty(),
        numbers: numbers.len(),
        marked: numbers.iter().any(|n| n.2.is_some()),
        whole: numbers.len() == 1 && !numbers[0].0.contains('.'),
    })
}

/// Finds where the second coordinate starts.
fn split(tokens: &[Token]) -> Result<usize, String> {
    let places = |test: fn(&Token) -> bool| -> Vec<usize> { (0..tokens.len()).filter(|i| test(&tokens[*i])).collect() };
    let sides = places(|t| matches!(t, Side(..)));
    let labels = places(|t| matches!(t, Label(_)));
    let commas = places(|t| *t == Comma);
    let numbers = places(|t| matches!(t, Number(..)));
    let Some(first) = numbers.first() else {
        return Err(format!("there are no numbers in it. {ADVICE}"));
    };
    match sides.as_slice() {
        [] => {}
        [_] => return Err("only one number has a direction. Add N or S to the latitude and E or W to the longitude, or use signs".into()),
        // N57.6 E10.4, or 57.6N 10.4E
        [a, b] => return Ok(if a < first { *b } else { a + 1 }),
        _ => return Err("there are more than two directions. Enter one place per line".into()),
    }
    match labels.as_slice() {
        [] => {}
        [_, b] => return Ok(*b),
        _ => return Err("use both labels, such as lat 57.64911 lon 10.40744, or none".into()),
    }
    match commas.as_slice() {
        [c] => return Ok(*c),
        [_, _, ..] => return Err("there are too many commas. Use points for decimals and one comma between latitude and longitude, and enter one place per line".into()),
        [] => {}
    }
    match numbers.as_slice() {
        [_] => Err("that is only one number. Write latitude and longitude on one line, for example 57.64911, 10.40744".into()),
        [_, b] if tokens.iter().filter(|t| matches!(t, Mark(0))).count() != 1 => Ok(*b),
        [_, rest @ ..] => {
            let starts = |i: &&usize| matches!(tokens[**i], Number(_, Some(_))) || tokens.get(**i + 1) == Some(&Mark(0));
            rest.iter().find(starts).copied().ok_or_else(|| "it is not clear where the longitude starts. Put a comma between latitude and longitude".into())
        }
        [] => Err(ADVICE.into()),
    }
}

/// Reads one pair. Messages are parts of a sentence without a final period.
pub fn point(text: &str, order: Order, notes: &mut Vec<String>) -> Result<Point, String> {
    let found = tokens(text, notes)?;
    let mut tokens = found.as_slice();
    while let [Comma, rest @ ..] | [rest @ .., Comma] = tokens {
        tokens = rest;
    }
    let (first, second) = tokens.split_at(split(tokens)?);
    let trim = |t: &[Token]| -> Vec<Token> {
        let (a, b) = (usize::from(t.first() == Some(&Comma)), usize::from(t.len() > 1 && t.last() == Some(&Comma)));
        t.get(a..t.len() - b).unwrap_or(&[]).to_vec()
    };
    let (first, second) = (angle(&trim(first))?, angle(&trim(second))?);
    let named = first.axis.is_some() || second.axis.is_some();
    if first.axis.is_some() && first.axis == second.axis {
        return Err("both numbers have the same axis. Give one latitude (N or S) and one longitude (E or W)".into());
    }
    let lon_first = if named { first.axis == Some(Axis::Lon) || second.axis == Some(Axis::Lat) } else { order == Order::LonLat };
    if !named && !first.marked && !second.marked && first.numbers != second.numbers {
        return Err("it is not clear which numbers belong together. Use points for decimals and one comma between latitude and longitude".into());
    }
    let (lat, lon) = if lon_first { (&second, &first) } else { (&first, &second) };
    let read_as = if lon_first { "longitude, latitude" } else { "latitude, longitude" };
    if lat.value.abs() > 90 * DEG {
        let other = if order == Order::LatLon { "lon_lat" } else { "lat_lon" };
        let hint = if !named && lat.value.abs() <= 180 * DEG && lon.value.abs() <= 90 * DEG {
            format!(" They were read as {read_as}. If they are the other way round, set order to {other}")
        } else {
            " Use a point for decimals, and no thousands separators".into()
        };
        return Err(format!("the latitude is outside -90 to 90.{hint}"));
    }
    if lon.value.abs() > 360 * DEG || lon.side && lon.value.abs() > 180 * DEG {
        return Err("the longitude is outside -180 to 180. Use a point for decimals, and no thousands separators".into());
    }
    let mut point = Point { lat: lat.value, lon: lon.value };
    if point.lon.abs() > 180 * DEG {
        point.lon -= 360 * DEG * point.lon.signum();
        notes.push(format!("The longitude is outside -180 to 180, so it was taken around the globe, as {}.", degrees(point.lon)));
    }
    if !named {
        if order == Order::LatLon && text.starts_with('[') {
            notes.push("Read as [latitude, longitude]. GeoJSON has the longitude first: if this is from GeoJSON, set order to lon_lat.".into());
        }
        if first.numbers > 1 && !first.marked && !second.marked {
            notes.push("Read as degrees, minutes and seconds, not as several places.".into());
        }
        // 52,13 can be 52.13, and 52 13 can be 52°13' or two geohashes.
        if first.whole && second.whole && !first.marked && !text.contains(';') && !text.contains(", ") && !text.contains(['-', '+']) {
            notes.push(format!("Read as latitude {} and longitude {}, not as one number or as geohashes.", degrees(point.lat), degrees(point.lon)));
        }
    }
    Ok(point)
}

/// Decimal degrees, rounded to 12 decimals.
pub fn degrees(ticks: i128) -> f64 {
    rounded(ticks, 12)
}

pub fn rounded(ticks: i128, decimals: u32) -> f64 {
    let power = 10i128.pow(decimals);
    let unit = DEG / power;
    let n = (ticks.abs() + unit / 2) / unit * ticks.signum();
    n as f64 / power as f64
}

/// Rounded up to 10 decimals. A south-west corner is then still inside its cell.
pub fn rounded_up(ticks: i128) -> f64 {
    let unit = DEG / 10i128.pow(10);
    -((-ticks).div_euclid(unit)) as f64 / 1e10
}
