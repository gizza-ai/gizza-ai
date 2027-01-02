//! Reads a list of points from text lines, a table with a heading, bracketed pairs or JSON.
//! What could be read in two ways is an error, or is read one way with a note.

use crate::{Order, MAX_POINTS};
use gizza_ai_number_text::{read, shorten};
use serde_json::Value;

/// Latitude and longitude in degrees.
pub type Degrees = (f64, f64);

#[derive(Clone, Copy, PartialEq)]
enum Axis {
    Lat,
    Lon,
}
use Axis::*;

const EXAMPLE: &str = "Write one point per line, latitude first, such as 38.5, -120.2";

/// Where a point is, for messages. Written out only if there is one.
#[derive(Clone, Copy)]
struct Place(&'static str, usize);

impl std::fmt::Display for Place {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} {}", self.0, self.1)
    }
}

/// How one list was read.
#[derive(Default)]
struct Seen {
    decimal_comma: bool,
    decimals: bool,
    letters: bool,
}

/// One coordinate: `-120.2`, `120.2 W`, `N38.5°`.
fn coordinate(field: &str, place: Place, seen: &mut Seen) -> Result<(f64, Option<Axis>), String> {
    // Most lists are long and have only numbers such as -120.2, which need no more than this.
    let digits = field.trim();
    let digits = digits.strip_prefix('-').unwrap_or(digits);
    if digits.len() < 30 && digits.starts_with(|c: char| c.is_ascii_digit()) && digits.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        if let Ok(value) = field.trim().parse::<f64>() {
            seen.decimals |= digits.contains('.');
            // Adding 0 makes -0 a 0.
            return Ok((value + 0.0, None));
        }
    }
    let shown = shorten(field.trim(), 40);
    let bad = |why: &str| Err(format!("input, {place}: \"{shown}\" {why}"));
    let mut text = field.trim().trim_matches(['"', '\'']).trim();
    if text.is_empty() {
        return Err(format!("input, {place}: a coordinate is missing. {EXAMPLE}."));
    }
    let side = |c: Option<char>| match c?.to_ascii_uppercase() {
        'N' => Some((Lat, false)),
        'S' => Some((Lat, true)),
        'E' => Some((Lon, false)),
        'W' => Some((Lon, true)),
        _ => None,
    };
    let mut letter = side(text.chars().next());
    if letter.is_some() {
        text = text[1..].trim();
    } else {
        letter = side(text.chars().last());
        if letter.is_some() {
            text = text[..text.len() - 1].trim();
        }
    }
    let text = text.strip_suffix(['°', 'º', '˚']).unwrap_or(text).trim_end();
    if text.starts_with(|c: char| c.is_ascii_digit() || c == '-') && text.contains(['°', 'º', '˚', '\'', '"', '′', '″', '’', '”']) {
        return bad("has minutes or seconds. Write decimal degrees, such as 38.5 for 38°30'.");
    }
    let commas = text.matches(',').count();
    if commas > 1 || commas == 1 && text.contains('.') {
        return bad("looks like more than one number. Put each point on its own line, latitude first, and use a dot for decimals.");
    }
    let ok = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | '+' | 'e' | 'E' | '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}');
    if !text.chars().all(ok) || !text.contains(|c: char| c.is_ascii_digit()) || text.matches('.').count() > 1 {
        return bad(&format!("is not a coordinate in decimal degrees. {EXAMPLE}. An encoded polyline has no digits, spaces, commas or dots."));
    }
    seen.decimal_comma |= commas == 1;
    seen.decimals |= text.contains(['.', ',']);
    // A coordinate has no thousands, so a comma or dot here is always the decimal mark.
    let number = read(&text.replace(',', ".")).and_then(|n| {
        let tiny = n.plain.parse::<f64>().is_ok_and(|v| v.abs() < 1e-9);
        if tiny { Ok(0.0) } else { n.to_f64() }
    });
    let Ok(value) = number else {
        return bad(&format!("is not a coordinate in decimal degrees. {EXAMPLE}."));
    };
    let Some((axis, negative)) = letter else { return Ok((value, None)) };
    seen.letters = true;
    if text.starts_with(|c: char| !c.is_ascii_digit() && c != '.') {
        return bad("has both a sign and a letter for the direction. Use one of them: -120.2 or 120.2 W.");
    }
    Ok((if negative { -value } else { value }, Some(axis)))
}

/// Puts two coordinates in the order latitude, longitude.
fn pair(a: &str, b: &str, order: Order, place: Place, seen: &mut Seen) -> Result<Degrees, String> {
    let (a, side_a) = coordinate(a, place, seen)?;
    let (b, side_b) = coordinate(b, place, seen)?;
    let lat_first = match (side_a, side_b) {
        (None, None) => order == Order::LatLon,
        (Some(x), Some(y)) if x != y => x == Lat,
        (Some(_), Some(_)) => return Err(format!("input, {place}: both values have a letter for the same direction. Use N or S for the latitude and E or W for the longitude.")),
        _ => return Err(format!("input, {place}: only one value has a letter for its direction. Write both, such as 38.5 N, 120.2 W, or neither.")),
    };
    Ok(if lat_first { (a, b) } else { (b, a) })
}

/// `38.5 N 120.2 W` has no mark between the two: cut after the first letter, or before the second.
fn cut_at_letter(line: &str) -> Option<Vec<&str>> {
    let side = |c: char| matches!(c.to_ascii_uppercase(), 'N' | 'S' | 'E' | 'W');
    let at: Vec<usize> = line.char_indices().filter(|(_, c)| c.is_alphabetic()).map(|(i, _)| i).collect();
    let [first, second] = at[..] else { return None };
    if !line[first..].starts_with(side) || !line[second..].starts_with(side) {
        return None;
    }
    let (a, b) = line.split_at(if first == 0 { second } else { first + 1 });
    Some(vec![a, b])
}

/// The fields of a line. Quotes keep a comma inside a field, as in CSV.
fn fields(line: &str) -> Vec<&str> {
    let mark = ['\t', ';', ','].into_iter().find(|c| line.contains(*c));
    let Some(mark) = mark else {
        return cut_at_letter(line).unwrap_or_else(|| line.split_whitespace().collect());
    };
    if !line.contains('"') {
        return line.split(mark).collect();
    }
    let mut quoted = false;
    line.split(|c| {
        quoted ^= c == '"';
        c == mark && !quoted
    })
    .collect()
}

/// Which axis a column name means. `None` if it names neither, or both, or has a value.
fn column(name: &str) -> Option<Axis> {
    if name.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let mut found = None;
    for word in name.to_lowercase().split(|c: char| !c.is_alphabetic()) {
        let axis = match word {
            "lat" | "latitude" | "y" => Lat,
            "lon" | "lng" | "long" | "longitude" | "x" => Lon,
            _ => continue,
        };
        if found.is_some_and(|f| f != axis) {
            return None;
        }
        found = Some(axis);
    }
    found
}

struct Heading {
    lat: usize,
    lon: usize,
    columns: usize,
}

fn heading(line: &str) -> Result<Option<Heading>, String> {
    let mut names = fields(line);
    if names.len() == 1 || !line.contains(['\t', ';', ',']) {
        names = line.split(|c: char| c.is_whitespace() || c == '/').filter(|n| !n.is_empty()).collect();
    }
    // "lat 38.5 lon -120.2" has values, so it is not a heading.
    if names.iter().any(|n| n.trim().parse::<f64>().is_ok()) {
        return Ok(None);
    }
    let find = |axis| names.iter().enumerate().filter(|(_, n)| column(n) == Some(axis)).map(|(i, _)| i).collect::<Vec<_>>();
    match (&find(Lat)[..], &find(Lon)[..]) {
        ([lat], [lon]) => Ok(Some(Heading { lat: *lat, lon: *lon, columns: names.len() })),
        ([_, _, ..], [_, ..]) | ([_, ..], [_, _, ..]) => Err("input: the heading names more than one latitude or longitude column. Keep one of each.".into()),
        _ => Ok(None),
    }
}

/// A Markdown table, with tabs for its lines and without the row of dashes.
fn from_markdown(text: &str) -> String {
    let rows = text.lines().map(str::trim).filter(|l| l.contains(|c| !matches!(c, '|' | '-' | ':' | ' ')));
    let cells = |l: &str| {
        let l = l.strip_prefix('|').unwrap_or(l);
        l.strip_suffix('|').unwrap_or(l).replace('|', "\t")
    };
    rows.map(cells).collect::<Vec<_>>().join("\n")
}

fn from_lines(text: &str, order: Order, notes: &mut Vec<String>) -> Result<(Vec<Degrees>, Seen), String> {
    let mut seen = Seen::default();
    let mut points = Vec::new();
    let mut head: Option<Heading> = None;
    let mut first = true;
    for (i, line) in text.split(['\n', '\r', '|']).map(str::trim).filter(|l| !l.is_empty()).enumerate() {
        let place = Place("line", i + 1);
        if first {
            first = false;
            head = heading(line)?;
            if head.is_some() || !line.contains(|c: char| c.is_ascii_digit()) {
                notes.push(match &head {
                    Some(h) => format!(
                        "The columns were taken from the heading: {} comes first.{}",
                        if h.lat < h.lon { "latitude" } else { "longitude" },
                        if h.columns > 2 { " The other columns were left out." } else { "" }
                    ),
                    None => format!("The first line, \"{}\", has no numbers and was skipped.", shorten(line, 40)),
                });
                continue;
            }
        }
        if points.len() == MAX_POINTS {
            return Err(format!("input: there are more than {MAX_POINTS} points, the most this tool accepts."));
        }
        let point = if let Some(h) = &head {
            let row = fields(line);
            if row.len() != h.columns {
                return Err(format!("input, {place}: the heading has {} columns and this line has {}. Correct the line, or put quotes around text with a comma in it.", h.columns, row.len()));
            }
            let order = if h.lat < h.lon { Order::LatLon } else { Order::LonLat };
            pair(&row[h.lat.min(h.lon)], &row[h.lat.max(h.lon)], order, place, &mut seen)?
        } else {
            let line = line.strip_suffix([',', ';']).unwrap_or(line);
            match &fields(line)[..] {
                [a, b] => pair(a, b, order, place, &mut seen)?,
                [one] => return Err(format!("input, {place}: \"{}\" is only one value. {EXAMPLE}. An encoded polyline has no digits, spaces, commas or dots.", shorten(one.trim(), 40))),
                row => return Err(format!("input, {place}: \"{}\" has {} values, and a point has 2. {EXAMPLE}, with a dot for decimals. If the line has other columns, such as an elevation, add a heading line with lat and lon in it.", shorten(line, 40), row.len())),
            }
        };
        points.push(point);
    }
    Ok((points, seen))
}

/// `(38.5, -120.2), (40.7, -120.95)` or `[[38.5,-120.2],[40.7,-120.95]]`.
fn from_brackets(text: &str, order: Order) -> Result<(Vec<Degrees>, Seen), String> {
    let mut seen = Seen::default();
    let mut points: Vec<Degrees> = Vec::new();
    // Every open bracket, and where the content of the last one starts.
    let mut open: Vec<char> = Vec::new();
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' => {
                if open.len() == 3 {
                    return Err(format!("input: there are too many brackets inside each other. {EXAMPLE}."));
                }
                open.push(c);
                start = Some(i + 1);
            }
            ')' | ']' => {
                let place = Place("point", points.len() + 1);
                if open.pop() != Some(if c == ')' { '(' } else { '[' }) {
                    return Err(format!("input, {place}: a {c} has no matching opening bracket."));
                }
                let Some(from) = start.take() else { continue };
                if points.len() == MAX_POINTS {
                    return Err(format!("input: there are more than {MAX_POINTS} points, the most this tool accepts."));
                }
                let content = text[from..i].trim();
                match &fields(content)[..] {
                    [a, b] => points.push(pair(a, b, order, place, &mut seen)?),
                    row => return Err(format!("input, {place}: \"{}\" has {} values, and a point has 2. Write each point in its own brackets, such as (38.5, -120.2), (40.7, -120.95). Leave out elevations.", shorten(content, 40), row.len())),
                }
            }
            c if start.is_some() || c.is_whitespace() || matches!(c, ',' | ';') => {}
            _ => return Err(format!("input: {c:?} near point {} is outside the brackets. {EXAMPLE}, or every point in brackets.", points.len() + 1)),
        }
    }
    if !open.is_empty() {
        return Err("input: a closing bracket is missing at the end, so the list may be cut off. Copy it again.".into());
    }
    Ok((points, seen))
}

fn json_number(v: Option<&Value>, place: Place) -> Result<f64, String> {
    let number = match v {
        Some(Value::String(s)) => s.trim().parse().ok().filter(|n: &f64| n.is_finite()),
        Some(v) => v.as_f64(),
        None => None,
    };
    number.ok_or_else(|| format!("input, {place}: a coordinate is missing or is not a number."))
}

/// Collects the lines in GeoJSON, and counts what is not a line.
fn lines_in<'a>(v: &'a Value, lines: &mut Vec<&'a Value>, others: &mut usize) {
    match v["type"].as_str() {
        Some("FeatureCollection") => v["features"].as_array().into_iter().flatten().for_each(|f| lines_in(f, lines, others)),
        Some("Feature") => lines_in(&v["geometry"], lines, others),
        Some("GeometryCollection") => v["geometries"].as_array().into_iter().flatten().for_each(|g| lines_in(g, lines, others)),
        Some("LineString") => lines.push(&v["coordinates"]),
        Some("MultiLineString") => lines.extend(v["coordinates"].as_array().into_iter().flatten()),
        _ => *others += 1,
    }
}

fn from_json(text: &str, notes: &mut Vec<String>) -> Result<(Vec<Degrees>, bool), String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("input: this looks like JSON, but it cannot be read: {e}. Copy all of it again. If you want to decode a polyline, paste only the text between its quotes."))?;
    // [{"lat": 38.5, "lng": -120.2}, ...], as in the Google Maps JavaScript API
    let get = |o: &Value, names: [&str; 4]| names.iter().find_map(|n| o.get(n).cloned());
    let (lat, lon) = (["lat", "latitude", "Lat", "Latitude"], ["lng", "lon", "longitude", "long"]);
    let list: Option<Vec<&Value>> = match &v {
        Value::Array(a) => Some(a.iter().collect()),
        Value::Object(_) if get(&v, lat).is_some() => Some(vec![&v]),
        _ => None,
    };
    let limit = |n: usize| if n > MAX_POINTS { Err(format!("input: there are {n} points, and this tool accepts at most {MAX_POINTS}.")) } else { Ok(()) };
    if let Some(list) = list {
        limit(list.len())?;
        let point = |(i, o): (usize, &&Value)| {
            let place = Place("point", i + 1);
            if !o.is_object() {
                return Err(format!("input, {place}: a JSON list must have points such as {{\"lat\": 38.5, \"lng\": -120.2}} or [38.5, -120.2], all in the same form and without quotes around numbers in brackets. To decode a polyline, paste only the text between its quotes."));
            }
            Ok((json_number(get(o, lat).as_ref(), place)?, json_number(get(o, lon).as_ref(), place)?))
        };
        return Ok((list.iter().enumerate().map(point).collect::<Result<_, _>>()?, false));
    }
    let (mut lines, mut others) = (Vec::new(), 0);
    lines_in(&v, &mut lines, &mut others);
    let line = match lines[..] {
        [line] => line,
        [] => return Err("input: this JSON has no GeoJSON LineString. If there is an encoded polyline in it, paste only the text between its quotes. In a directions response that is the value of points, encodedPolyline, geometry or shape.".into()),
        _ => return Err(format!("input: this GeoJSON has {} lines, and a polyline is one line. Paste one LineString at a time.", lines.len())),
    };
    if others > 0 {
        notes.push(format!("Only the LineString was encoded. {others} other {} left out.", if others == 1 { "geometry was" } else { "geometries were" }));
    }
    let list = line.as_array().ok_or("input: the coordinates of the LineString are not a list. Write them as [[-120.2, 38.5], [-120.95, 40.7]], longitude first.")?;
    limit(list.len())?;
    let mut extra = false;
    let mut points = Vec::with_capacity(list.len());
    for (i, p) in list.iter().enumerate() {
        let place = Place("point", i + 1);
        points.push((json_number(p.get(1), place)?, json_number(p.get(0), place)?));
        extra |= p.get(2).is_some();
    }
    if extra {
        notes.push("Elevations were left out, because an encoded polyline has only latitude and longitude.".into());
    }
    Ok((points, true))
}

pub fn parse(text: &str, order: Order, notes: &mut Vec<String>) -> Result<Vec<Degrees>, String> {
    if text.contains('{') && !text.contains('"') {
        return Err("input: points with names must be JSON, with double quotes: [{\"lat\": 38.5, \"lng\": -120.2}]. Or write one point per line, latitude first, such as 38.5, -120.2.".into());
    }
    let table = text.starts_with('|').then(|| from_markdown(text));
    let text = table.as_deref().unwrap_or(text);
    let (json, brackets) = (text.starts_with(['{', '[']) && text.contains('"'), text.starts_with(['(', '[']));
    let (points, geojson, seen) = if json {
        let (points, geojson) = from_json(text, notes)?;
        if order == Order::LonLat && !geojson {
            notes.push("order was not used, because the names in the JSON say which value is the latitude.".into());
        }
        (points, geojson, None)
    } else {
        let (points, seen) = if brackets { from_brackets(text, order)? } else { from_lines(text, order, notes)? };
        (points, false, Some(seen))
    };
    if points.is_empty() {
        return Err(format!("input: there are no points in it. {EXAMPLE}."));
    }
    let whole = text.contains(',') && seen.as_ref().is_some_and(|s| !s.decimals && !s.letters);
    for (i, (lat, lon)) in points.iter().enumerate() {
        let place = format!("input, point {}", i + 1);
        if lat.abs() > 90.0 {
            let swap = match (geojson, lon.abs() <= 90.0 && lat.abs() <= 180.0) {
                (_, false) => "If these are not degrees, convert them first.",
                (true, _) => "GeoJSON has the longitude first, such as [-120.2, 38.5]. Swap the two values.",
                (false, _) if order == Order::LonLat => "If the latitude comes first, set order to lat_lon.",
                _ => "If the longitude comes first, set order to lon_lat.",
            };
            let comma = if whole { " If the comma is a decimal comma, write a dot." } else { "" };
            return Err(format!("{place}: the latitude {lat} is outside -90 to 90. {swap}{comma}"));
        }
        if lon.abs() > 180.0 {
            let advice = if lon.abs() <= 360.0 { format!("Write it as {}.", gizza_ai_number_text::plain(lon - 360.0 * lon.signum(), 12)) } else { "If these are not degrees, convert them first.".into() };
            return Err(format!("{place}: the longitude {lon} is outside -180 to 180. {advice}"));
        }
    }
    if let Some(seen) = seen {
        if seen.decimal_comma {
            notes.push("Commas inside the numbers were read as decimal commas.".into());
        } else if whole {
            notes.push(format!("All values are whole degrees: the first point is latitude {}, longitude {}. If a comma was meant as a decimal comma, write a dot.", points[0].0, points[0].1));
        }
        if brackets && text.starts_with('[') && !seen.letters {
            let (now, other, set) = if order == Order::LatLon { ("latitude", "longitude", "lon_lat") } else { ("longitude", "latitude", "lat_lon") };
            notes.push(format!("The first value in each pair of brackets was read as the {now}. If it is the {other}, set order to {set}. Coordinates copied from GeoJSON have the longitude first."));
        }
    }
    Ok(points)
}
