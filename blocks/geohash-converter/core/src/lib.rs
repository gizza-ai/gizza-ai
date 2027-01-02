//! gizza-ai/geohash-converter: coordinates to geohashes, and geohashes to cells.
mod cell;
mod coords;
mod input;
mod report;
#[cfg(test)]
mod tests;

use cell::{east_west, north_south, Cell, ALPHABET, DEG, DIRECTIONS};
use coords::{degrees, rounded, rounded_up, Order};
use gizza_ai_number_text::plain;
use input::{Entry, Place};
use serde::Serialize;

pub const LENGTHS: [&str; 12] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"];
pub const DEFAULT_LENGTH: &str = "9";
pub const ORDERS: [&str; 2] = ["lat_lon", "lon_lat"];
pub const RELATED: [&str; 4] = ["auto", "neighbors", "all", "none"];
/// Places at once, and with neighbors or children.
pub const MAX_PLACES: usize = 5000;
pub const MAX_RELATED: usize = 500;
/// Of the whole text.
pub const MAX_BYTES: usize = 500_000;

#[derive(Clone, Copy, Default)]
pub struct Input<'a> {
    /// Coordinates or geohashes, one per line.
    pub locations: &'a str,
    /// One of `LENGTHS`. The settings are at their default if blank.
    pub precision: &'a str,
    /// One of `ORDERS`.
    pub order: &'a str,
    /// One of `RELATED`.
    pub related: &'a str,
}

/// Decimal degrees.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}

/// None beyond a pole.
#[derive(Debug, PartialEq, Serialize)]
pub struct Neighbors {
    pub n: Option<String>,
    pub ne: Option<String>,
    pub e: Option<String>,
    pub se: Option<String>,
    pub s: Option<String>,
    pub sw: Option<String>,
    pub w: Option<String>,
    pub nw: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Converted {
    /// encoded or decoded.
    pub action: &'static str,
    pub geohash: String,
    pub precision: usize,
    /// The coordinates that were encoded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Coordinates>,
    /// Rounded to the decimals that the size of the cell justifies.
    pub center: Coordinates,
    pub south_west: Coordinates,
    pub north_east: Coordinates,
    pub height_degrees: f64,
    pub width_degrees: f64,
    /// Half the height and half the width.
    pub latitude_error: f64,
    pub longitude_error: f64,
    /// On the WGS84 ellipsoid; the width is that at the center.
    pub height_m: f64,
    pub width_m: f64,
    /// None for a geohash of one character.
    pub parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neighbors: Option<Neighbors>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct Row {
    /// Counted from 1.
    pub line: usize,
    pub input: String,
    #[serde(flatten)]
    pub converted: Option<Converted>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub count: usize,
    pub error_count: usize,
    /// How pairs without letters or labels were read: lat_lon or lon_lat.
    pub order: &'static str,
    pub results: Vec<Row>,
    pub notes: Vec<String>,
}

/// The listed option that the text names; the default if it is blank.
fn option<'a>(name: &str, text: &str, all: &[&'a str], default: &'a str) -> Result<&'a str, String> {
    let text = text.trim().to_lowercase();
    let text = if text.is_empty() { default } else { text.as_str() };
    all.iter().find(|o| **o == text).copied().ok_or_else(|| format!("{name} must be one of {}.", all.join(", ")))
}

/// Rounded to this many significant digits, without noise.
fn tidy(value: f64, digits: usize) -> f64 {
    plain(value, digits).parse().unwrap_or(value)
}

fn describe(cell: Cell, location: Option<Coordinates>, neighbors: bool, children: bool) -> Converted {
    let geohash = cell.text();
    let (south, west) = cell.south_west();
    let (height, width) = cell.size();
    // The last decimal is between a tenth and a hundredth of the cell, so the rounded
    // center stays close to the middle. 42.60498 in a cell of 0.044° is 42.605.
    let near = |ticks: i128, size: i128| {
        let decimals = (2.0 - (size as f64 / DEG as f64).log10()).floor().clamp(1.0, 10.0);
        rounded(ticks + size / 2, decimals as u32)
    };
    let degree = |ticks: i128| ticks as f64 / DEG as f64;
    let middle = degree(south + height / 2);
    let at = |i: usize| cell.neighbor(DIRECTIONS[i].1, DIRECTIONS[i].2).map(|c| c.text());
    Converted {
        action: if location.is_some() { "encoded" } else { "decoded" },
        precision: cell.length,
        location,
        center: Coordinates { latitude: near(south, height), longitude: near(west, width) },
        south_west: Coordinates { latitude: rounded_up(south), longitude: rounded_up(west) },
        north_east: Coordinates { latitude: rounded_up(south + height), longitude: rounded_up(west + width) },
        height_degrees: tidy(degree(height), 10),
        width_degrees: tidy(degree(width), 10),
        latitude_error: tidy(degree(height) / 2.0, 10),
        longitude_error: tidy(degree(width) / 2.0, 10),
        height_m: tidy(north_south(degree(south), degree(south + height)), 3),
        width_m: tidy(east_west(middle, degree(width)), 3),
        parent: geohash.get(..cell.length - 1).filter(|p| !p.is_empty()).map(String::from),
        neighbors: neighbors.then(|| Neighbors { n: at(0), ne: at(1), e: at(2), se: at(3), s: at(4), sw: at(5), w: at(6), nw: at(7) }),
        children: children.then(|| ALPHABET.iter().map(|c| format!("{geohash}{}", *c as char)).collect()),
        geohash,
    }
}

/// Two cells side by side whose geohashes share no first character.
fn split_neighbor(cell: Cell) -> Option<(String, String)> {
    let own = cell.text();
    let other = DIRECTIONS.iter().filter_map(|d| cell.neighbor(d.1, d.2)).map(|c| c.text()).find(|t| t.get(..1) != own.get(..1))?;
    (cell.length > 2).then_some((own, other))
}

pub fn convert(input: &Input) -> Result<Outcome, String> {
    let length: usize = option("precision", input.precision, &LENGTHS, DEFAULT_LENGTH)?.parse().unwrap_or(9);
    let order = if option("order", input.order, &ORDERS, "lat_lon")? == "lat_lon" { Order::LatLon } else { Order::LonLat };
    let related = option("related", input.related, &RELATED, "auto")?;
    if input.locations.len() > MAX_BYTES {
        return Err(format!("locations is too long. Enter at most {MAX_BYTES} bytes."));
    }
    let mut notes = Vec::new();
    let (entries, order) = input::read(input.locations, order, MAX_PLACES, &mut notes);
    let count = entries.len();
    if count == 0 {
        return Err("locations is empty. Enter coordinates, such as 57.64911, 10.40744, or a geohash, such as u4pruydqqvj.".into());
    }
    if count > MAX_PLACES {
        return Err(format!("locations has more than {MAX_PLACES} places. Split the list."));
    }
    let neighbors = match related {
        "auto" => count == 1,
        other => other != "none",
    };
    let children = related == "all" || related == "auto" && count == 1;
    if neighbors && count > MAX_RELATED {
        return Err(format!("related = {related} works for at most {MAX_RELATED} places, and there are {count}. Set related to none or auto, or split the list."));
    }

    let mut edge = None;
    let mut results = Vec::with_capacity(count);
    for Entry { line, input, place, mut notes } in entries {
        let (cell, location) = match place {
            Err(why) => {
                results.push(Row { line, input, converted: None, error: Some(format!("{why}.")), notes: Vec::new() });
                continue;
            }
            Ok(Place::Cell(cell)) => (cell, None),
            Ok(Place::Point(p)) => {
                if p.lat.abs() == 90 * DEG {
                    notes.push("This is a pole, where every longitude is the same place. The geohash depends on the longitude given.".into());
                } else if p.lon == 180 * DEG {
                    notes.push("Longitude 180 is the same line as -180, so the geohash is that of the cell east of it. Some programs give the cell west of it.".into());
                }
                (Cell::at(p.lat, p.lon, length), Some(Coordinates { latitude: degrees(p.lat), longitude: degrees(p.lon) }))
            }
        };
        if neighbors && (cell.neighbor(1, 0).is_none() || cell.neighbor(-1, 0).is_none()) {
            notes.push("The cell touches a pole, so it has only 5 neighbors.".into());
        }
        edge = edge.or_else(|| split_neighbor(cell));
        results.push(Row { line, input, converted: Some(describe(cell, location, neighbors, children)), error: None, notes });
    }
    let error_count = results.iter().filter(|r| r.error.is_some()).count();
    if error_count == count {
        let first = &results[0];
        let start = if count == 1 { String::new() } else { format!("None of the {count} places could be read. The first is line {}, ", first.line) };
        return Err(format!("{start}\"{}\": {}", first.input, first.error.as_deref().unwrap_or("")));
    }
    if length.to_string() != DEFAULT_LENGTH && results.iter().flat_map(|r| &r.converted).all(|c| c.action == "decoded") {
        notes.push("precision only applies to coordinates, so it was not used. A geohash keeps its length.".into());
    }
    if let Some((own, other)) = edge {
        notes.push(format!("Places close together can have completely different geohashes: {own} and its neighbor {other} do not even share the first character. To search near a place by the start of the geohash, search the 8 neighbors too."));
    }
    Ok(Outcome { count, error_count, order: ORDERS[usize::from(order == Order::LonLat)], results, notes })
}
