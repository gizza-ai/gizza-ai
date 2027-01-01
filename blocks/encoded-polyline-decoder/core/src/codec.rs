//! Google's Encoded Polyline Algorithm Format, on whole numbers: degrees times 10^precision.
//! <https://developers.google.com/maps/documentation/utilities/polylinealgorithm>

use crate::MAX_POINTS;

/// Latitude and longitude, each times 10^precision.
pub type Scaled = (i64, i64);

/// 7 characters hold 35 bits; 360 degrees with 6 decimals need 30.
const MAX_VALUE_CHARS: u32 = 7;

fn put(value: i64, out: &mut String) {
    let mut rest = if value < 0 { !(value << 1) } else { value << 1 } as u64;
    while rest >= 0x20 {
        out.push((0x20 | (rest & 0x1f) as u8).wrapping_add(63) as char);
        rest >>= 5;
    }
    out.push((rest as u8 + 63) as char);
}

/// The differences are between values that are already rounded, so errors do not add up.
pub fn encode(points: &[Scaled]) -> String {
    let mut out = String::with_capacity(points.len() * 8);
    let mut last = (0, 0);
    for p in points {
        put(p.0 - last.0, &mut out);
        put(p.1 - last.1, &mut out);
        last = *p;
    }
    out
}

/// Why this character cannot be in a polyline.
fn foreign(c: char, position: usize) -> String {
    let (name, advice) = match c {
        '\n' | '\r' => ("a line break".to_string(), "If each line is a separate polyline, decode them one at a time. If one polyline was wrapped over several lines, join the lines first"),
        c if c.is_whitespace() => ("a space".to_string(), "Remove it if it came along when copying. Enter one polyline at a time"),
        '0'..='9' => (format!("the digit {c}"), "Google polylines have no digits. HERE flexible polylines do, but they are another format, which is not supported. To encode coordinates, write one point per line, such as 38.5, -120.2"),
        '"' | '\'' | ':' => (format!("{c}"), "If you copied this from JSON or source code, paste only the text between the quotes"),
        '%' => ("a % sign without two hexadecimal digits after it".to_string(), "Copy the whole value from the web address again"),
        c => (format!("{c:?}"), "Copy the polyline again, without the text around it"),
    };
    format!("input: character {position} is {name}, which an encoded polyline cannot contain. {advice}.")
}

pub fn decode(text: &str) -> Result<Vec<Scaled>, String> {
    if let Some((i, c)) = text.chars().enumerate().find(|(_, c)| !('?'..='~').contains(c)) {
        return Err(foreign(c, i + 1));
    }
    let mut points: Vec<Scaled> = Vec::new();
    let (mut lat, mut lon) = (0_i64, 0_i64);
    let (mut bits, mut size, mut second) = (0_i64, 0_u32, false);
    for (i, b) in text.bytes().enumerate() {
        let chunk = i64::from(b - 63);
        if size == MAX_VALUE_CHARS {
            return Err(format!("input: the value that ends near character {} is too long for a coordinate. This is not an encoded polyline, or part of it is damaged. Copy it again.", i + 1));
        }
        bits |= (chunk & 0x1f) << (5 * size);
        size += 1;
        if chunk & 0x20 != 0 {
            continue;
        }
        let change = if bits & 1 == 1 { !(bits >> 1) } else { bits >> 1 };
        (bits, size) = (0, 0);
        if second {
            lon += change;
            if points.len() == MAX_POINTS {
                return Err(format!("input: the polyline has more than {MAX_POINTS} points, the most this tool accepts."));
            }
            points.push((lat, lon));
        } else {
            lat += change;
        }
        second = !second;
    }
    let complete = match points.len() {
        1 => "1 complete point".to_string(),
        n => format!("{n} complete points"),
    };
    let advice = "Copy the whole string again. If it came from source code or JSON, a backslash may have been lost or doubled";
    if size > 0 {
        return Err(format!("input: the string ends in the middle of a value, after {complete}, so its end or another part is missing. {advice}."));
    }
    if second {
        return Err(format!("input: the string ends after a latitude without a longitude, after {complete}, so a part is missing or extra. {advice}."));
    }
    Ok(points)
}
