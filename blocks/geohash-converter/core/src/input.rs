//! Splits the text into places and tells geohashes from coordinates.
use crate::cell::{digit, Cell, MAX_LENGTH};
use crate::coords::{self, is_label, Order, Point};
use gizza_ai_number_text::shorten;

/// Longest text for one pair of coordinates, in characters.
pub const MAX_LINE: usize = 200;

#[derive(Debug)]
pub enum Place {
    Point(Point),
    Cell(Cell),
}

#[derive(Debug)]
pub struct Entry {
    pub line: usize,
    pub input: String,
    pub place: Result<Place, String>,
    pub notes: Vec<String>,
}

fn separator(c: char) -> bool {
    c.is_whitespace() || c == ','
}

/// The words and numbers, without quotes and brackets around them.
fn parts(text: &str) -> Vec<&str> {
    let wrapper = |c: char| matches!(c, '"' | '\'' | '`' | '“' | '”' | '‘' | '’' | '[' | ']' | '(' | ')');
    text.split(separator).map(|p| p.trim_matches(wrapper)).filter(|p| !p.is_empty()).collect()
}

fn all_digits(part: &str) -> bool {
    part.bytes().all(|b| b.is_ascii_digit())
}

/// "51N", "N51", "51" or "N": the letters in it, if they are directions. 51N is also a geohash.
fn direction(part: &str) -> Option<Vec<char>> {
    let letter = |c: char| matches!(c.to_ascii_uppercase(), 'N' | 'S' | 'E' | 'W');
    let number = part.strip_prefix(letter).unwrap_or(part);
    let number = number.strip_suffix(letter).unwrap_or(number);
    (all_digits(number) && part.len() <= number.len() + 1).then(|| part.chars().filter(|c| letter(*c)).map(|c| c.to_ascii_uppercase()).collect())
}

/// "51N 0W" or "51 30 N 0 7 W": one letter for latitude and one for longitude.
fn directions(parts: &[&str]) -> bool {
    let found: Option<Vec<Vec<char>>> = parts.iter().map(|p| direction(p)).collect();
    let letters = found.unwrap_or_default().concat();
    let numbers = parts.iter().filter(|p| p.contains(|c: char| c.is_ascii_digit())).count();
    parts.len() > 1 && numbers > 1 && letters.len() == 2 && letters.iter().filter(|c| matches!(c, 'N' | 'S')).count() == 1
}

/// "57d38m57s" or "57d38m57sN", as PROJ and GDAL print angles: with the usual signs. The
/// letters are also in the geohash alphabet.
fn dms(part: &str) -> Option<String> {
    let mut rest = part;
    let mut out = String::new();
    for (i, (letter, sign)) in [('d', '°'), ('m', '\''), ('s', '"')].into_iter().enumerate() {
        let number = rest.trim_start_matches(|c: char| c.is_ascii_digit() || i == 2 && c == '.');
        let length = rest.len() - number.len();
        let after = number.strip_prefix([letter, letter.to_ascii_uppercase()]);
        match after {
            Some(after) if (1..=3).contains(&length) || i == 2 && length > 0 => {
                out.push_str(rest.get(..length)?);
                out.push(sign);
                rest = after;
            }
            _ if i == 2 => break,
            _ => return None,
        }
    }
    matches!(rest.to_ascii_uppercase().as_str(), "" | "N" | "S" | "E" | "W").then(|| out + rest)
}

/// Two angles with d, m and s, and the directions if they are there.
fn dms_pair(text: &str) -> Option<String> {
    let parts: Vec<&str> = text.split(separator).filter(|p| !p.is_empty()).collect();
    let angles = parts.iter().filter(|p| dms(p).is_some()).count();
    let rest = parts.iter().all(|p| dms(p).is_some() || p.trim_start_matches('-').is_empty() || matches!(p.to_ascii_uppercase().as_str(), "N" | "S" | "E" | "W"));
    (angles == 2 && rest).then(|| parts.iter().map(|p| dms(p).unwrap_or_else(|| p.to_string())).collect::<Vec<_>>().join(" "))
}

/// 9e1: a geohash, or 90.
fn exponent(part: &str) -> bool {
    part.split_once(['e', 'E']).is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && all_digits(a) && all_digits(b))
}

fn geohash(text: &str) -> Result<Cell, String> {
    if let Some(c) = text.chars().find(|c| digit(*c).is_none()) {
        return Err(format!("{c:?} is not in the geohash alphabet, which has the digits and all letters except a, i, l and o. Look for a 1 that was read as i or l, or a 0 as o. Names and addresses are not looked up"));
    }
    if text.len() > MAX_LENGTH {
        return Err(format!("a geohash can have at most {MAX_LENGTH} characters here, and this has {}. The first {MAX_LENGTH} are a slightly larger cell around the same place", text.len()));
    }
    Cell::parse(text).ok_or_else(|| "it is empty".into())
}

/// What else the geohash could have meant.
fn other_reading(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    if dms(text).is_some() {
        return Some(format!("Read as the geohash {lower}, not as degrees, minutes and seconds. Coordinates need both angles on one line."));
    }
    if all_digits(text) || direction(text).is_some_and(|l| !l.is_empty() && text.len() > 1) {
        return Some(format!("Read as the geohash {lower}, not as a latitude or longitude. Coordinates need both numbers on one line."));
    }
    let letters = text.bytes().all(|b| b.is_ascii_alphabetic());
    let capital = text.starts_with(|c: char| c.is_ascii_uppercase()) && text.chars().skip(1).all(|c| c.is_ascii_lowercase());
    (letters && text.len() > 2 && (capital || text.len() > 3 && lower.contains(['e', 'u'])))
        .then(|| format!("Read as the geohash {lower}, not as a name. Names and addresses are not looked up."))
}

/// A column header: the order it gives.
fn header(text: &str) -> Option<Order> {
    let latitude = |p: &str| p.to_lowercase().starts_with("la");
    match text.split(|c| separator(c) || c == ';').map(|p| p.trim_matches(['"', '\''])).filter(|p| !p.is_empty()).collect::<Vec<_>>().as_slice() {
        [a, b] if is_label(a) && is_label(b) && latitude(a) != latitude(b) => Some(if latitude(a) { Order::LatLon } else { Order::LonLat }),
        _ => None,
    }
}

/// "x,y" above other lines: x is the longitude. On its own it is two geohashes.
fn x_y(text: &str) -> Option<Order> {
    match text.to_lowercase().split(|c| separator(c) || c == ';').map(|p| p.trim_matches(['"', '\''])).filter(|p| !p.is_empty()).collect::<Vec<_>>().as_slice() {
        ["x", "y"] => Some(Order::LonLat),
        ["y", "x"] => Some(Order::LatLon),
        _ => None,
    }
}

fn read_point(text: &str, order: Order, notes: &mut Vec<String>) -> Result<Place, String> {
    if text.chars().nth(MAX_LINE).is_some() {
        return Err(format!("coordinates can have at most {MAX_LINE} characters. Enter one place per line"));
    }
    coords::point(text, order, notes).map(Place::Point)
}

/// One place, or several geohashes.
fn segment(line: usize, text: &str, order: Order, out: &mut Vec<Entry>, max: usize) {
    let mut notes = Vec::new();
    let mut add = |text: &str, place, notes| out.push(Entry { line, input: shorten(text, 60), place, notes });
    if let Some((_, rest)) = text.split_once("geohash.org/") {
        let code = rest.split([':', '/', '?', '#']).next().unwrap_or("").trim_end();
        return add(text, geohash(code).map(Place::Cell), notes);
    }
    if let Some(signs) = dms_pair(text) {
        notes.push("Read as degrees, minutes and seconds, not as geohashes.".into());
        let place = read_point(&signs, order, &mut notes);
        return add(text, place, notes);
    }
    let parts = parts(text);
    let words = !parts.is_empty() && parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_alphanumeric()) && !is_label(p));
    let numbers = parts.len() > 1 && parts.iter().all(|p| all_digits(p));
    if words && directions(&parts) {
        notes.push("Read as coordinates with N, S, E or W, not as geohashes.".into());
        let place = read_point(text, order, &mut notes);
        return add(text, place, notes);
    }
    if !words || numbers {
        let place = read_point(text, order, &mut notes);
        return add(text, place, notes);
    }
    if parts.len() == 2 && parts.iter().all(|p| all_digits(p) || exponent(p)) {
        return add(text, Err("this can be two geohashes, or two numbers with a power of ten. Put each geohash on its own line, or write the numbers out, such as 90 instead of 9e1".into()), notes);
    }
    if let (true, Some((part, why))) = (parts.len() > 1, parts.iter().find_map(|p| geohash(p).err().map(|e| (p, e)))) {
        return add(text, Err(format!("in {}, {why}", shorten(part, 20))), notes);
    }
    for part in parts.iter().take(max) {
        add(part, geohash(part).map(Place::Cell), other_reading(part).into_iter().collect());
    }
}

/// Reads at most `max` + 1 places, so that the caller sees when there are too many.
/// A header such as "lon,lat" decides the order.
pub fn read(text: &str, mut order: Order, max: usize, notes: &mut Vec<String>) -> (Vec<Entry>, Order) {
    let mut out: Vec<Entry> = Vec::new();
    let mut started = false;
    let hidden = |c: char| c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}');
    for (i, line) in text.lines().enumerate() {
        let line = line.trim_matches(hidden).trim_end_matches([',', ';']).trim_end();
        if line.is_empty() {
            continue;
        }
        if !started {
            started = true;
            let more = text.lines().skip(i + 1).any(|l| !l.trim_matches(hidden).is_empty());
            if let Some(given) = header(line).or_else(|| x_y(line).filter(|_| more)) {
                if given != order {
                    notes.push(format!("The header \"{}\" decides the order of the coordinates, not the order setting.", shorten(line, 40)));
                }
                order = given;
                continue;
            }
        }
        let left = (max + 1).saturating_sub(out.len());
        if left == 0 {
            break;
        }
        // geo:57.64911,10.40744;u=35 (RFC 5870) always has the latitude first.
        if let Some(rest) = line.get(..4).filter(|s| s.eq_ignore_ascii_case("geo:")).and_then(|_| line.get(4..)) {
            let mut own = Vec::new();
            let place = read_point(rest.split([';', '?']).next().unwrap_or(""), Order::LatLon, &mut own);
            out.push(Entry { line: i + 1, input: shorten(line, 60), place, notes: own });
            continue;
        }
        // A semicolon is between places, or between latitude and longitude.
        let several = line.contains(';') && line.chars().nth(MAX_LINE).is_some() || line.contains(';') && coords::point(line, order, &mut Vec::new()).is_err();
        if several {
            for part in line.split(';').map(str::trim).filter(|p| !p.is_empty()).take(left) {
                let left = (max + 1).saturating_sub(out.len());
                segment(i + 1, part, order, &mut out, left);
            }
        } else {
            segment(i + 1, line, order, &mut out, left);
        }
    }
    (out, order)
}
