//! Decodes an encoded polyline to coordinates, and encodes coordinates to a polyline.
//! Which of the two follows from the input: a polyline has no digits, and coordinates do.
mod codec;
mod points;
#[cfg(test)]
mod tests;

use codec::Scaled;
use gizza_ai_haversine_distance_core::EARTH_KM;
use gizza_ai_number_text::{fixed, group, plain};
use serde::Serialize;

pub const MAX_POINTS: usize = 100_000;
pub const MAX_BYTES: usize = 5_000_000;
pub const FORMATS: [&str; 4] = ["lines", "csv", "geojson", "gpx"];
pub const ORDERS: [&str; 2] = ["lat_lon", "lon_lat"];
pub const ESCAPED: [&str; 3] = ["auto", "yes", "no"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Order {
    LatLon,
    LonLat,
}

/// Blank text is the default: precision 5, lines, lat_lon and auto.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub input: &'a str,
    pub precision: &'a str,
    pub format: &'a str,
    pub order: &'a str,
    pub escaped: &'a str,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub lat: f64,
    pub lon: f64,
}

/// If the route crosses the 180° meridian, west is greater than east, as in RFC 7946.
#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub south: f64,
    pub west: f64,
    pub north: f64,
    pub east: f64,
}

#[derive(Serialize, Debug)]
pub struct Outcome {
    /// The answer in a sentence.
    pub text: String,
    /// decode or encode.
    pub action: &'static str,
    /// The points in `format`, or the polyline.
    pub output: String,
    /// One of `FORMATS`, or polyline.
    pub format: &'static str,
    /// An encoded polyline as it must be written in source code, if that differs.
    pub escaped_output: Option<String>,
    pub precision: u32,
    pub point_count: usize,
    pub length_m: f64,
    pub bounding_box: Bounds,
    pub start: Point,
    pub end: Point,
    pub notes: Vec<String>,
}

fn choice(name: &str, text: &str, values: &[&'static str]) -> Result<&'static str, String> {
    let wanted = text.trim();
    if wanted.is_empty() {
        return Ok(values[0]);
    }
    values.iter().find(|v| **v == wanted).copied().ok_or_else(|| format!("{name} must be one of: {}.", values.join(", ")))
}

fn factor(precision: u32) -> i64 {
    10_i64.pow(precision)
}

/// Exact decimal degrees without zeros at the end.
fn degrees(value: i64, precision: u32) -> String {
    let (size, f) = (value.unsigned_abs(), factor(precision) as u64);
    let sign = if value < 0 { "-" } else { "" };
    let fraction = format!("{:0w$}", size % f, w = precision as usize);
    match fraction.trim_end_matches('0') {
        "" => format!("{sign}{}", size / f),
        digits => format!("{sign}{}.{digits}", size / f),
    }
}

fn to_point(p: Scaled, precision: u32) -> Point {
    let f = factor(precision) as f64;
    Point { lat: p.0 as f64 / f, lon: p.1 as f64 / f }
}

fn show(p: Scaled, precision: u32) -> String {
    format!("{}, {}", degrees(p.0, precision), degrees(p.1, precision))
}

/// The first point that is not on Earth.
fn outside(points: &[Scaled], precision: u32) -> Option<usize> {
    let f = factor(precision);
    points.iter().position(|p| p.0.abs() > 90 * f || p.1.abs() > 180 * f)
}

/// Some encoders count on past 180° instead of starting again at -180°.
fn runs_past_180(points: &[Scaled], precision: u32) -> bool {
    let f = factor(precision);
    points[0].1.abs() <= 180 * f && points.iter().all(|p| p.0.abs() <= 90 * f && p.1.abs() <= 360 * f)
}

/// Haversine, in meters, as in the tool haversine-distance.
fn length(points: &[Scaled], precision: u32) -> f64 {
    let at = |p: Scaled| {
        let p = to_point(p, precision);
        (p.lat.to_radians(), p.lon.to_radians())
    };
    let step = |w: &[Scaled]| {
        let (a, b) = (at(w[0]), at(w[1]));
        let h = ((b.0 - a.0) / 2.0).sin().powi(2) + a.0.cos() * b.0.cos() * ((b.1 - a.1) / 2.0).sin().powi(2);
        2.0 * h.sqrt().min(1.0).asin()
    };
    points.windows(2).map(step).sum::<f64>() * EARTH_KM * 1000.0
}

/// Each step goes the short way round, so a route from 179 to -179 is 2 degrees wide.
fn bounds(points: &[Scaled], precision: u32) -> Bounds {
    let turn = 360 * factor(precision);
    let mut at = points[0].1;
    let (mut west, mut east) = (at, at);
    for w in points.windows(2) {
        let step = w[1].1 - w[0].1;
        at += if step > turn / 2 { step - turn } else if step < -turn / 2 { step + turn } else { step };
        (west, east) = (west.min(at), east.max(at));
    }
    let home = |x: i64| {
        let x = x.rem_euclid(turn);
        if x > turn / 2 { x - turn } else { x }
    };
    let (west, east) = if east - west >= turn {
        (-turn / 2, turn / 2)
    } else if west >= -turn / 2 && east <= turn / 2 {
        (west, east)
    } else {
        // 180 and -180 are the same meridian: take the side that the box is on.
        (if home(west) == turn / 2 { -turn / 2 } else { home(west) }, home(east))
    };
    let lats = || points.iter().map(|p| p.0);
    let low = to_point((lats().min().unwrap_or(0), west), precision);
    let high = to_point((lats().max().unwrap_or(0), east), precision);
    Bounds { south: low.lat, west: low.lon, north: high.lat, east: high.lon }
}

fn write(points: &[Scaled], precision: u32, format: &str, notes: &mut Vec<String>) -> String {
    let show = |x| degrees(x, precision);
    let join = |f: &dyn Fn(&Scaled) -> String, mark: &str| points.iter().map(f).collect::<Vec<_>>().join(mark);
    match format {
        "csv" => format!("latitude,longitude\n{}", join(&|p| format!("{},{}", show(p.0), show(p.1)), "\n")),
        "geojson" if points.len() == 1 => {
            notes.push("A GeoJSON LineString needs two points, so this single point is written as a Point.".into());
            format!("{{\"type\":\"Point\",\"coordinates\":[{},{}]}}", show(points[0].1), show(points[0].0))
        }
        "geojson" => format!("{{\"type\":\"LineString\",\"coordinates\":[{}]}}", join(&|p| format!("[{},{}]", show(p.1), show(p.0)), ",")),
        "gpx" => {
            // GPX 1.1 has longitudes from -180 to below 180.
            let east = 180 * factor(precision);
            let row = |p: &Scaled| format!("      <trkpt lat=\"{}\" lon=\"{}\"/>", show(p.0), show(if p.1 == east { -east } else { p.1 }));
            format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gpx version=\"1.1\" creator=\"gizza-ai/encoded-polyline-decoder\" xmlns=\"http://www.topografix.com/GPX/1/1\">\n  <trk>\n    <trkseg>\n{}\n    </trkseg>\n  </trk>\n</gpx>", join(&row, "\n"))
        }
        _ => join(&|p| format!("{}, {}", show(p.0), show(p.1)), "\n"),
    }
}

/// Takes off quotes and the `enc:` of Google's web addresses, and decodes %7C and the like.
fn unwrap(text: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let mut text = text;
    // None of these marks can be in a polyline, except a backtick, which cannot end one.
    for (open, close) in [('"', '"'), ('\'', '\''), ('“', '”'), ('`', '`')] {
        let body = text.strip_suffix([',', ';']).unwrap_or(text);
        if let Some(inner) = body.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            notes.push("The quotes around the polyline were left out.".into());
            text = inner;
            if open == '`' && text.contains("\\`") {
                return Err("input: the polyline is between backticks and has \\` in it, which could be an escaped backtick or a backslash and a backtick. Remove the backticks around it. If it came from a JavaScript template, also replace every \\` by `.".into());
            }
            break;
        }
    }
    if let Some(rest) = text.strip_prefix("enc:") {
        notes.push("enc: at the start was left out. It marks a polyline in a Google Static Maps address.".into());
        text = rest;
    }
    if !text.contains('%') {
        return Ok(text.to_string());
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('%') {
        out.push_str(before);
        let code = after.get(..2).filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|h| u8::from_str_radix(h, 16).ok());
        let Some(byte) = code.filter(u8::is_ascii) else {
            return Err("input: there is a % that is not part of a code such as %7C. An encoded polyline cannot contain it. Copy the whole value again.".into());
        };
        out.push(byte as char);
        rest = after.get(2..).unwrap_or("");
    }
    out.push_str(rest);
    notes.push("Codes such as %7C were decoded first, as in a web address.".into());
    Ok(out)
}

/// True if all runs of backslashes have an even length, as in escaped text.
fn could_be_escaped(text: &str) -> bool {
    text.contains('\\') && text.split(|c| c != '\\').all(|run| run.len() % 2 == 0)
}

fn count(n: usize) -> String {
    format!("{} {}", group(&n.to_string()), if n == 1 { "point" } else { "points" })
}

/// Handles doubled backslashes, then decodes.
fn read_polyline(text: &str, precision: u32, escaped: &str, notes: &mut Vec<String>) -> Result<Vec<Scaled>, String> {
    let paired = could_be_escaped(text);
    if escaped == "yes" && text.contains('\\') && !paired {
        return Err("input: escaped is yes, but there is a single backslash, so the backslashes are not all doubled. Set escaped to no or auto.".into());
    }
    if escaped == "no" || !paired {
        return codec::decode(text);
    }
    let single = text.replace("\\\\", "\\");
    let removed = text.len() - single.len();
    let doubled = if removed == 1 { "The doubled backslash (\\\\) was".to_string() } else { format!("{removed} doubled backslashes (\\\\) were each") };
    let (short, long) = (codec::decode(&single), codec::decode(text));
    if escaped == "yes" {
        notes.push(format!("{doubled} read as one."));
        return short;
    }
    let good = |r: &Result<Vec<Scaled>, String>| r.as_ref().is_ok_and(|p| !p.is_empty() && (outside(p, precision).is_none() || runs_past_180(p, precision)));
    // A reading with every point on Earth goes before one that only has complete values.
    let use_long = match (good(&short), good(&long)) {
        (true, _) => false,
        (false, true) => true,
        _ => short.is_err(),
    };
    if use_long {
        if long.is_ok() {
            notes.push("The doubled backslashes (\\\\) were read as they are, because with one backslash for two this is not a valid polyline.".into());
        }
        return long;
    }
    let copied = "as in text copied from JSON or source code";
    notes.push(match &long {
        Ok(p) if good(&long) => format!(
            "{doubled} read as one, {copied}. Read as it is, the string would be {} from {} to {}. If that is right, set escaped to no.",
            count(p.len()),
            show(p[0], precision),
            show(p[p.len() - 1], precision)
        ),
        _ => format!("{doubled} read as one, {copied}. Read as it is, the string is not a valid polyline."),
    });
    short
}

fn decode(text: &str, precision: u32, escaped: &str, notes: &mut Vec<String>) -> Result<Vec<Scaled>, String> {
    let text = unwrap(text, notes)?;
    let mut points = read_polyline(&text, precision, escaped, notes)?;
    if points.is_empty() {
        return Err("input: there is nothing between the quotes. Enter an encoded polyline, such as _p~iF~ps|U_ulLnnqC_mqNvxq`@.".into());
    }
    let f = factor(precision);
    if let Some(i) = outside(&points, precision) {
        if !runs_past_180(&points, precision) {
            let place = format!("input: with precision {precision}, point {} would be at {}, which is outside latitude -90 to 90 and longitude -180 to 180.", i + 1, show(points[i], precision));
            return Err(if precision == 5 && outside(&points, 6).is_none() {
                format!("{place} This looks like a polyline with precision 6, as OSRM and Valhalla use. Set precision to 6: the first point is then {}.", show(points[0], 6))
            } else {
                format!("{place} This is not an encoded polyline of latitudes and longitudes, or part of it is missing or damaged. Copy it again.")
            });
        }
        for p in &mut points {
            p.1 -= if p.1 > 180 * f { 360 * f } else if p.1 < -180 * f { -360 * f } else { 0 };
        }
        notes.push(format!("The route runs on past the 180° meridian (point {}). Longitudes beyond it were changed by 360° to stay between -180 and 180.", i + 1));
    }
    if precision == 6 && points.iter().all(|p| p.0.abs() <= 9 * f && p.1.abs() <= 18 * f) {
        // The same whole numbers with precision 5 are also on Earth.
        notes.push(format!("With precision 6, the route starts at {}. With precision 5, it would start at {}. If you expected that, set precision to 5.", show(points[0], 6), show(points[0], 5)));
    }
    Ok(points)
}

fn encode(text: &str, precision: u32, order: Order, notes: &mut Vec<String>) -> Result<Vec<Scaled>, String> {
    let f = factor(precision) as f64;
    let mut rounded = false;
    // f64::round takes halves away from zero, as the reference libraries do.
    let mut scale = |x: f64| {
        rounded |= (x * f - (x * f).round()).abs() > 1e-4;
        (x * f).round() as i64
    };
    let points = points::parse(text, order, notes)?.into_iter().map(|(lat, lon)| (scale(lat), scale(lon))).collect();
    if rounded {
        notes.push(format!("Coordinates were rounded to {precision} decimals, all that precision {precision} can hold."));
    }
    Ok(points)
}

/// Coordinates have digits with a dot, comma or space between them. A polyline has none of these.
fn is_coordinates(text: &str) -> bool {
    let json = text.starts_with(['{', '[']) && text.contains('"');
    json || text.contains(|c: char| c.is_ascii_digit()) && text.contains(|c: char| c.is_whitespace() || matches!(c, '.' | ',' | ';'))
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let precision = match input.precision.trim() {
        "" | "5" => 5,
        "6" => 6,
        _ => return Err("precision must be 5 (Google) or 6 (OSRM and Valhalla polyline6).".into()),
    };
    let format = choice("format", input.format, &FORMATS)?;
    let order = if choice("order", input.order, &ORDERS)? == "lat_lon" { Order::LatLon } else { Order::LonLat };
    let escaped = choice("escaped", input.escaped, &ESCAPED)?;
    if input.input.len() > MAX_BYTES {
        return Err(format!("input is too long: {} bytes. The limit is {}.", group(&input.input.len().to_string()), group(&MAX_BYTES.to_string())));
    }
    let hidden = |c: char| c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}');
    let text = input.input.trim_matches(hidden);
    if text.is_empty() {
        return Err("input is empty. Enter an encoded polyline, such as _p~iF~ps|U_ulLnnqC_mqNvxq`@, or coordinates to encode, one point per line, such as 38.5, -120.2.".into());
    }
    let mut notes = Vec::new();
    let encoding = is_coordinates(text);
    let points = if encoding { encode(text, precision, order, &mut notes)? } else { decode(text, precision, escaped, &mut notes)? };
    let (output, format) = if encoding {
        if format != FORMATS[0] {
            notes.push("format was not used: coordinates are always encoded to a polyline.".into());
        }
        let line = codec::encode(&points);
        if could_be_escaped(&line) {
            notes.push("This polyline has two backslashes in a row that belong to it. To decode it here, set escaped to no.".into());
        }
        (line, "polyline")
    } else {
        if order == Order::LonLat {
            notes.push("order was not used: it is for coordinates that you enter, not for the result.".into());
        }
        (write(&points, precision, format, &mut notes), format)
    };
    let length_m = fixed(length(&points, precision), 2).parse().unwrap_or(0.0);
    let length_text = if length_m < 1000.0 { format!("{} m", plain(length_m, 12)) } else { format!("{} km", group(&plain(length_m.round() / 1000.0, 15))) };
    let bounding_box = bounds(&points, precision);
    if bounding_box.west > bounding_box.east {
        notes.push("The route crosses the 180° meridian, so the west side of the bounding box is a greater number than the east side.".into());
    }
    let n = points.len();
    let (from, to) = (show(points[0], precision), show(points[n - 1], precision));
    let what = if encoding { format!("Encoded {} to a polyline of {} characters", count(n), group(&output.len().to_string())) } else { format!("Decoded {}", count(n)) };
    let place = if n == 1 { format!("at {from}") } else { format!("from {from} to {to}, {length_text} long") };
    Ok(Outcome {
        text: format!("{what} with precision {precision}, {place} (latitude, longitude)."),
        action: if encoding { "encode" } else { "decode" },
        escaped_output: (encoding && output.contains('\\')).then(|| output.replace('\\', "\\\\")),
        output,
        format,
        precision,
        point_count: n,
        length_m,
        bounding_box,
        start: to_point(points[0], precision),
        end: to_point(points[n - 1], precision),
        notes,
    })
}
