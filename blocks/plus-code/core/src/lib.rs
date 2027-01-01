//! Google Plus Codes (Open Location Code): coordinates to a code and back, short codes included.
mod olc;
mod parse;
#[cfg(test)]
mod tests;

use olc::{reach, Cell, Code, DEG};
use parse::{degrees, degrees_up, point, shorten, Point};
use serde::Serialize;

/// For location and for reference.
pub const MAX_CHARS: usize = 200;
/// Code lengths; below 10 digits only pairs are valid.
pub const DIGITS: [&str; 10] = ["2", "4", "6", "8", "10", "11", "12", "13", "14", "15"];
pub const DEFAULT_DIGITS: &str = "10";
/// At the equator, as in the table of the specification.
const METERS_PER_DEGREE: f64 = 111_321.0;

#[derive(Clone, Copy, Default)]
pub struct Input<'a> {
    /// Coordinates or a Plus Code.
    pub location: &'a str,
    /// Coordinates or a full Plus Code; may be blank.
    pub reference: &'a str,
    /// One of `DIGITS`; blank is 10.
    pub digits: &'a str,
}

/// Decimal degrees.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}

impl Coordinates {
    fn of(lat: i128, lon: i128) -> Self {
        Coordinates { latitude: degrees(lat), longitude: degrees(lon) }
    }

    fn corner(lat: i128, lon: i128) -> Self {
        Coordinates { latitude: degrees_up(lat), longitude: degrees_up(lon) }
    }

    fn numbers(&self) -> String {
        format!("{}, {}", self.latitude, self.longitude)
    }

    fn letters(&self) -> String {
        let side = |x: f64, plus, minus| if x < 0.0 { minus } else { plus };
        format!("{}° {}, {}° {}", self.latitude.abs(), side(self.latitude, 'N', 'S'), self.longitude.abs(), side(self.longitude, 'E', 'W'))
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct ShortCode {
    pub code: String,
    /// The center must be at most this far from the reference point, in latitude and in longitude.
    pub max_offset_degrees: f64,
}

#[derive(Debug, Serialize)]
pub struct PlusCode {
    /// encoded, decoded or recovered.
    pub action: &'static str,
    /// The full code.
    pub plus_code: String,
    pub digits: usize,
    pub center: Coordinates,
    pub south_west: Coordinates,
    pub north_east: Coordinates,
    /// Of the cell, north-south and east-west at its center.
    pub height_m: f64,
    pub width_m: f64,
    /// The coordinates that were encoded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Coordinates>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<Coordinates>,
    /// For the reference point, longest first.
    pub short_codes: Vec<ShortCode>,
    pub map_link: String,
    pub notes: Vec<String>,
}

enum Place {
    Point(Point),
    Code(Code),
}

/// Three significant digits, whole numbers from 1000.
fn tidy(x: f64) -> f64 {
    let decimals = if x > 0.0 { (2 - x.log10().floor() as i32).clamp(0, 6) as usize } else { 0 };
    format!("{x:.decimals$}").parse().unwrap_or(x)
}

fn length(meters: f64) -> String {
    match meters {
        m if m >= 1000.0 => format!("{} km", tidy(m / 1000.0)),
        m if m >= 1.0 => format!("{} m", tidy(m)),
        m if m >= 0.01 => format!("{} cm", tidy(m * 100.0)),
        m => format!("{} mm", tidy(m * 1000.0)),
    }
}

/// "+52", "+0.12W" or "+51°": a number with a sign rather than the end of a code.
fn signed_number(part: &str) -> bool {
    part.strip_prefix('+').is_some_and(|rest| {
        let digits = rest.trim_end_matches(['N', 'S', 'E', 'W', 'n', 's', 'e', 'w']);
        rest.len() - digits.len() <= 1 && digits.starts_with(|c: char| c.is_ascii_digit() || c == '.') && digits.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '°' | '\'' | '"'))
    })
}

/// Only digits of codes, with at least one letter, so not a number.
fn code_like(part: &str) -> bool {
    part.chars().all(olc::is_digit) && part.chars().any(|c| c.is_ascii_alphabetic())
}

/// Finds a Plus Code in the text. `Ok(None)` means that there is none, so it must be coordinates.
fn find_code(name: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<Code>, String> {
    let mut text = text.replace("%2B", "+").replace("%2b", "+").replace('\u{ff0b}', "+");
    for quote in ['"', '\'', '`', '“', '„'] {
        let close = if quote == '“' || quote == '„' { ['”', '“'] } else { [quote, quote] };
        if let Some(inner) = text.strip_prefix(quote).and_then(|t| t.strip_suffix(close)) {
            text = inner.to_string();
        }
    }
    // A link such as https://plus.codes/8FVC9G8F+6W.
    if let Some((_, rest)) = text.split_once("plus.codes/") {
        text = rest.to_string();
    }
    let parts: Vec<&str> = text.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '[' | ']' | '/' | '?' | '#')).map(|p| p.trim_end_matches(['.', ':', '!'])).filter(|p| !p.is_empty()).collect();
    let is_code = |i: usize| {
        let part = parts[i];
        // "+52 +23" and "45, +6W" are coordinates. "+52" alone can only be a short code.
        let other_number = || parts.iter().enumerate().any(|(j, p)| j != i && !code_like(p) && p.contains(|c: char| c.is_ascii_digit()));
        part.contains('+') && !part.contains(['.', '°', '\'', '"', '′', '″']) && !(signed_number(part) && other_number())
    };
    let found: Vec<usize> = (0..parts.len()).filter(|i| is_code(*i)).collect();
    let (code, used) = match found.as_slice() {
        [] => {
            let two = parts.windows(2).position(|p| matches!(p[0].len(), 4 | 6 | 8) && code_like(p[0]) && (2..=7).contains(&p[1].len()) && p[1].chars().all(olc::is_digit));
            if let Some(i) = two {
                let code = format!("{}+{}", parts[i], parts[i + 1]);
                notes.push(format!("{name}: \"{} {}\" was read as {code}. In links a + can turn into a space.", parts[i], parts[i + 1]));
                (code, i..i + 2)
            } else if let Some(part) = parts.iter().find(|p| (8..=olc::MAX_DIGITS).contains(&p.len()) && code_like(p)) {
                let (before, after) = part.split_at(8);
                return Err(format!("{name}: \"{part}\" has no plus sign. If it is a full Plus Code, write {before}+{after}. In a short code the + comes before the last two or three characters."));
            } else {
                return Ok(None);
            }
        }
        [i] => {
            let part = parts[*i];
            // A space next to the plus sign: one code, or a code next to something else?
            let before = i.checked_sub(1).map(|j| parts[j]).filter(|p| part.starts_with('+') && p.len() <= 8 && p.chars().all(olc::is_digit));
            let after = parts.get(i + 1).filter(|p| part.ends_with('+') && p.len() <= 7 && p.chars().all(olc::is_digit));
            if before.is_some() || after.is_some() {
                let (left, right) = (before.unwrap_or(""), after.copied().unwrap_or(""));
                return Err(format!("{name}: there is a space next to the plus sign. If it is one code, write {left}{part}{right}. Otherwise leave out what is not part of the code."));
            }
            (part.to_string(), *i..i + 1)
        }
        more => return Err(format!("{name}: there are {} Plus Codes. Enter one at a time.", more.len())),
    };
    let coordinates = if code.contains(|c: char| c.is_ascii_alphabetic()) { "" } else { " If these are coordinates, put a comma between latitude and longitude, such as 51.5074, -0.1278." };
    let parsed = Code::parse(&code).map_err(|why| format!("{name}: \"{}\" is not a valid Plus Code: {why}.{coordinates}", shorten(&code)))?;
    let rest: Vec<&str> = parts.iter().enumerate().filter(|(i, _)| !used.contains(i)).map(|(_, p)| *p).collect();
    // A postal code is ignored like the town, but decimals are coordinates.
    if rest.iter().any(|p| p.contains('.') && p.contains(|c: char| c.is_ascii_digit()) && !p.contains(char::is_alphabetic)) {
        return Err(format!("{name}: there are coordinates next to the Plus Code {}. Enter one of them. For a short code, put the coordinates of the point nearby in reference.", shorten(&code)));
    }
    if !rest.is_empty() {
        notes.push(format!("{name}: \"{}\" next to the code was ignored. Place names are not looked up.", shorten(&rest.join(" "))));
    }
    if parsed.extra > 0 {
        notes.push(format!("{name}: a code has at most 15 digits. The digits after the 15th were ignored."));
    }
    Ok(Some(parsed))
}

fn read(name: &str, text: &str, notes: &mut Vec<String>) -> Result<Place, String> {
    let text = text.trim();
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is too long. Enter one place, at most {MAX_CHARS} characters."));
    }
    match find_code(name, text, notes)? {
        Some(code) => Ok(Place::Code(code)),
        None => point(name, text, notes).map(Place::Point),
    }
}

/// One of `DIGITS`, as text.
fn code_length(text: &str) -> Result<usize, String> {
    let text = if text.trim().is_empty() { DEFAULT_DIGITS } else { text.trim() };
    DIGITS.iter().find(|d| **d == text).and_then(|d| d.parse().ok()).ok_or(format!("digits must be one of {}. Below 10, the digits come in pairs.", DIGITS.join(", ")))
}

pub fn convert(input: &Input) -> Result<PlusCode, String> {
    let mut notes = Vec::new();
    let digits = code_length(input.digits)?;
    if input.location.trim().is_empty() {
        return Err("location is empty. Enter coordinates, such as 47.3656, 8.5248, or a Plus Code, such as 8FVC9G8F+6W.".into());
    }
    let place = read("location", input.location, &mut notes)?;
    let reference = match input.reference.trim() {
        "" => None,
        text => Some(match read("reference", text, &mut notes)? {
            Place::Point(p) => p,
            Place::Code(code) if code.is_full() => {
                let (lat, lon) = code.cell().center();
                Point { lat, lon }
            }
            Place::Code(code) => return Err(format!("reference: {} is a short code. The reference must be coordinates or a full Plus Code.", code.text())),
        }),
    };

    let (action, code, location) = match place {
        Place::Point(p) => {
            if p.lat == 90 * DEG {
                notes.push("The North Pole has no cell of its own. It belongs to the cell just south of it.".into());
            }
            let code = Code::parse(&olc::encode(p.lat, p.lon, digits))?;
            ("encoded", code, Some(Coordinates::of(p.lat, p.lon)))
        }
        Place::Code(code) => {
            if digits.to_string() != DEFAULT_DIGITS {
                notes.push("digits only applies to coordinates, so it was ignored. The code keeps its length.".into());
            }
            if code.is_full() {
                if !input.location.contains(|c: char| c.is_ascii_alphabetic()) {
                    notes.push(format!("location was read as the Plus Code {}, not as two numbers.", code.text()));
                }
                ("decoded", code, None)
            } else {
                let limit = degrees(reach(code.missing));
                let far = length(limit * METERS_PER_DEGREE);
                let short = code.text();
                let Some(r) = reference else {
                    let coordinates = if short.contains(|c: char| c.is_ascii_alphabetic()) { "" } else { " If these are coordinates, put a comma between latitude and longitude." };
                    return Err(format!("location: {short} is a short Plus Code. It repeats all over the world, so a reference point is needed: enter coordinates within {limit}° (about {far}) of the place in reference, for example those of the town. Place names are not looked up.{coordinates}"));
                };
                notes.push(format!("{short} is a short code. This is the match nearest to the reference point. It is the right one if the reference point is within {limit}° (about {far}) of the place."));
                ("recovered", code.recover(r.lat, r.lon), None)
            }
        }
    };

    let short_codes: Vec<ShortCode> = match reference {
        Some(r) if action != "recovered" => code.shorten(r.lat, r.lon).iter().map(|c| ShortCode { code: c.text(), max_offset_degrees: degrees(reach(c.missing)) }).collect(),
        _ => Vec::new(),
    };
    if reference.is_some() && action != "recovered" && short_codes.is_empty() {
        notes.push(if code.digits.len() < 8 {
            "There is no short code: codes of fewer than 8 digits cannot be shortened.".into()
        } else {
            "There is no short code: the reference point must be within 0.3° of the center, in latitude and in longitude.".into()
        });
    }

    let Cell { south, west, height, width } = code.cell();
    let (lat, lon) = code.cell().center();
    let center = Coordinates::of(lat, lon);
    Ok(PlusCode {
        action,
        plus_code: code.text(),
        digits: code.digits.len(),
        center,
        south_west: Coordinates::corner(south, west),
        north_east: Coordinates::corner(south + height, west + width),
        height_m: tidy(height as f64 / DEG as f64 * METERS_PER_DEGREE),
        width_m: tidy(width as f64 / DEG as f64 * METERS_PER_DEGREE * center.latitude.to_radians().cos()),
        location,
        reference: reference.map(|r| Coordinates::of(r.lat, r.lon)),
        short_codes,
        map_link: format!("https://plus.codes/{}", code.text()),
        notes,
    })
}

impl PlusCode {
    /// For the page.
    pub fn report(&self) -> String {
        let mut out = Vec::new();
        let code = format!("Plus Code: {}", self.plus_code);
        let center = format!("Center: {}", self.center.numbers());
        out.extend(if self.action == "encoded" { [code, center] } else { [center, code] });
        for s in &self.short_codes {
            out.push(format!("Short code: {} (works within {}°, about {}, of the place)", s.code, s.max_offset_degrees, length(s.max_offset_degrees * METERS_PER_DEGREE)));
        }
        out.push(String::new());
        out.push(format!("South-west corner: {}", self.south_west.numbers()));
        out.push(format!("North-east corner: {}", self.north_east.numbers()));
        out.push(format!("Cell size: about {} north-south, {} east-west ({} digits)", length(self.height_m), length(self.width_m), self.digits));
        out.push(String::new());
        if let Some(p) = &self.location {
            out.push(format!("Coordinates read as: {}", p.letters()));
        }
        if let Some(p) = &self.reference {
            out.push(format!("Reference point: {}", p.letters()));
        }
        out.push(format!("Map: {}", self.map_link));
        if !self.notes.is_empty() {
            out.push(String::new());
            out.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        out.join("\n")
    }
}
