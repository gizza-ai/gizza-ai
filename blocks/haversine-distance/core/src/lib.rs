//! Great-circle distance (haversine formula) and bearings between two points on a sphere.
mod parse;
#[cfg(test)]
mod tests;

use parse::{point, round};
pub use parse::{Point, MAX_CHARS};
use std::f64::consts::PI;

/// Mean radius of the Earth (IUGG, (2a + b) / 3 of WGS 84), in km.
pub const EARTH_KM: f64 = 6371.0088;
pub const MIN_RADIUS_KM: f64 = 1.0;
pub const MAX_RADIUS_KM: f64 = 100_000.0;
/// Below this angle in radians (6 µm on Earth), points are the same or exactly opposite.
const SAME: f64 = 1e-12;

/// Value, name for the result, kilometers.
const UNITS: [(&str, &str, f64); 5] = [("km", "km", 1.0), ("mi", "miles", 1.609344), ("nmi", "nautical miles", 1.852), ("m", "m", 0.001), ("ft", "ft", 0.0003048)];
pub const UNIT_VALUES: [&str; 5] = ["km", "mi", "nmi", "m", "ft"];

const COMPASS: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];

#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    pub from: &'a str,
    pub to: &'a str,
    /// One of `UNIT_VALUES`; blank is km.
    pub unit: &'a str,
    pub radius_km: f64,
}

/// Rounded for display. A bearing or midpoint is `None` where there is no single one.
#[derive(Debug)]
pub struct Route {
    pub from: Point,
    pub to: Point,
    /// In the chosen unit.
    pub distance: f64,
    pub unit: &'static str,
    pub km: f64,
    pub miles: f64,
    pub nautical_miles: f64,
    pub initial_bearing: Option<f64>,
    pub final_bearing: Option<f64>,
    pub midpoint: Option<Point>,
    pub notes: Vec<String>,
}

/// The nearest of the 16 compass points.
pub fn compass(bearing: f64) -> &'static str {
    COMPASS[(bearing / 22.5).round() as usize % 16]
}

/// 3 decimals from 1 upward, 6 significant digits below.
fn tidy(x: f64) -> f64 {
    if x >= 1.0 {
        round(x, 3)
    } else {
        format!("{x:.5e}").parse().unwrap_or(x)
    }
}

/// To 2 decimals, from 0 to below 360.
fn bearing(radians: f64) -> f64 {
    let b = round(radians.to_degrees().rem_euclid(360.0), 2);
    if b >= 360.0 {
        0.0
    } else {
        b
    }
}

impl Point {
    /// To 6 decimals, some 0.1 m on Earth.
    pub fn rounded(self) -> Point {
        Point { lat: round(self.lat, 6), lon: round(self.lon, 6) }
    }
}

fn show_point(p: Point) -> String {
    let p = p.rounded();
    let side = |x: f64, plus: &str, minus: &str| {
        match x {
            0.0 => "0°".to_string(),
            _ => format!("{}° {}", x.abs(), if x > 0.0 { plus } else { minus }),
        }
    };
    format!("{}, {}", side(p.lat, "N", "S"), side(p.lon, "E", "W"))
}

fn show_bearing(b: Option<f64>) -> String {
    b.map_or("none".into(), |b| format!("{b}° ({})", compass(b)))
}

impl Route {
    fn distance_text(&self) -> String {
        let name = UNITS.iter().find(|u| u.0 == self.unit).map_or("", |u| u.1);
        format!("{} {name}", self.distance)
    }

    /// The answer in one line.
    pub fn summary(&self) -> String {
        format!("{}, initial bearing {}", self.distance_text(), show_bearing(self.initial_bearing))
    }

    /// The result as text for the page.
    pub fn report(&self) -> String {
        let others: Vec<String> = [("km", self.km), ("miles", self.miles), ("nautical miles", self.nautical_miles)]
            .iter()
            .zip(["km", "mi", "nmi"])
            .filter(|(_, value)| *value != self.unit)
            .map(|((name, x), _)| format!("{x} {name}"))
            .collect();
        let mut report = format!(
            "Distance: {}\nInitial bearing: {}\nFinal bearing: {}\n\nAlso: {}\nMidpoint: {}\n\nFrom: {}\nTo: {}",
            self.distance_text(),
            show_bearing(self.initial_bearing),
            show_bearing(self.final_bearing),
            others.join(", "),
            self.midpoint.map_or("none".into(), show_point),
            show_point(self.from),
            show_point(self.to),
        );
        if !self.notes.is_empty() {
            report += "\n\nNotes:";
            for note in &self.notes {
                report += &format!("\n- {note}");
            }
        }
        report
    }
}

/// The angle between the points in radians. 1 - a is not calculated as such, because that
/// loses digits for points on opposite sides: it is the same formula for the opposite point.
fn angle(p: Point, q: Point) -> f64 {
    let (f1, f2) = (p.lat.to_radians(), q.lat.to_radians());
    let half = (q.lon - p.lon).to_radians() / 2.0;
    let across = f1.cos() * f2.cos();
    let a = ((f2 - f1) / 2.0).sin().powi(2) + across * half.sin().powi(2);
    let rest = ((f2 + f1) / 2.0).sin().powi(2) + across * half.cos().powi(2);
    2.0 * a.sqrt().atan2(rest.sqrt())
}

/// Radians clockwise from north at p toward q.
fn direction(p: Point, q: Point) -> f64 {
    // At a pole there is only one direction.
    if p.lat.abs() == 90.0 {
        return if p.lat > 0.0 { PI } else { 0.0 };
    }
    // And toward a pole too, without rounding noise.
    if q.lat.abs() == 90.0 {
        return if q.lat > 0.0 { 0.0 } else { PI };
    }
    let (f1, f2, dl) = (p.lat.to_radians(), q.lat.to_radians(), (q.lon - p.lon).to_radians());
    (dl.sin() * f2.cos()).atan2(f1.cos() * f2.sin() - f1.sin() * f2.cos() * dl.cos())
}

fn midpoint(p: Point, q: Point) -> Point {
    let (f1, f2, dl) = (p.lat.to_radians(), q.lat.to_radians(), (q.lon - p.lon).to_radians());
    let (x, y) = (f2.cos() * dl.cos(), f2.cos() * dl.sin());
    let lat = round((f1.sin() + f2.sin()).atan2((f1.cos() + x).hypot(y)).to_degrees(), 6);
    let mut lon = p.lon + y.atan2(f1.cos() + x).to_degrees();
    if lon > 180.0 {
        lon -= 360.0;
    } else if lon <= -180.0 {
        lon += 360.0;
    }
    let lon = round(lon, 6);
    // A pole has every longitude.
    let lon = if lat.abs() == 90.0 { 0.0 } else if lon == -180.0 { 180.0 } else { lon };
    Point { lat, lon }
}

fn unit(text: &str) -> Result<(&'static str, f64), String> {
    let text = text.trim();
    let wanted = if text.is_empty() { "km" } else { text };
    UNITS.iter().find(|u| u.0 == wanted).map(|u| (u.0, u.2)).ok_or_else(|| {
        let shown: String = wanted.chars().take(20).collect();
        format!("unit: \"{shown}\" is not a unit of this tool. Use km, mi (miles), nmi (nautical miles), m (meters) or ft (feet).")
    })
}

/// The radius from the page. Blank is the Earth.
pub fn radius(text: &str) -> Result<f64, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(EARTH_KM);
    }
    text.parse().map_err(|_| "radius_km: enter a plain number of kilometers with a dot for decimals and no separators, such as 6371.0088.".to_string())
}

pub fn calculate(input: &Input) -> Result<Route, String> {
    let r = input.radius_km;
    if !(MIN_RADIUS_KM..=MAX_RADIUS_KM).contains(&r) {
        return Err(format!("radius_km is out of range. Enter kilometers from {MIN_RADIUS_KM} to {MAX_RADIUS_KM}. The Earth has {EARTH_KM}."));
    }
    let (unit, size) = unit(input.unit)?;
    let mut notes = Vec::new();
    let from = point("from", input.from, &mut notes)?;
    let to = point("to", input.to, &mut notes)?;

    let angle = angle(from, to);
    let (same, opposite) = (angle < SAME, PI - angle < SAME);
    let km = if same { 0.0 } else { angle * r };
    let one_way = !same && !opposite;
    if same {
        notes.push("Both points are the same, so there is no bearing.".into());
    } else if opposite {
        notes.push("The points are exactly opposite each other. Every direction is equally short, so there is no single bearing or midpoint.".into());
    } else {
        for (p, text) in [(from, "from is"), (to, "to is")] {
            if p.lat.abs() == 90.0 {
                let (pole, side) = if p.lat > 0.0 { ("North", "south") } else { ("South", "north") };
                notes.push(format!("{text} the {pole} Pole, where every direction is {side} and the longitude has no effect."));
            }
        }
    }
    Ok(Route {
        from,
        to,
        distance: tidy(km / size),
        unit,
        km: tidy(km),
        miles: tidy(km / 1.609344),
        nautical_miles: tidy(km / 1.852),
        initial_bearing: one_way.then(|| bearing(direction(from, to))),
        final_bearing: one_way.then(|| bearing(direction(to, from) + PI)),
        midpoint: (!opposite).then(|| if same { from } else { midpoint(from, to) }),
        notes,
    })
}
