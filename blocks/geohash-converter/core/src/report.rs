//! The result as text, for the page.
use crate::{Converted, Coordinates, Outcome, Row};
use gizza_ai_number_text::plain;
use std::collections::HashMap;

/// Degrees as they are stored, without an exponent.
fn number(value: f64) -> String {
    plain(value, 15)
}

fn meters(value: f64) -> String {
    let (value, unit) = match value {
        m if m >= 1000.0 => (m / 1000.0, "km"),
        m if m >= 1.0 => (m, "m"),
        m if m >= 0.01 => (m * 100.0, "cm"),
        m => (m * 1000.0, "mm"),
    };
    format!("{} {unit}", plain(value, 3))
}

fn pair(c: Coordinates) -> String {
    format!("{}, {}", number(c.latitude), number(c.longitude))
}

fn letters(c: Coordinates) -> String {
    let side = |x: f64, plus, minus| if x < 0.0 { minus } else { plus };
    format!("{}° {}, {}° {}", number(c.latitude.abs()), side(c.latitude, 'N', 'S'), number(c.longitude.abs()), side(c.longitude, 'E', 'W'))
}

fn one(row: &Row, c: &Converted) -> Vec<String> {
    let mut out = vec![format!("Geohash: {}", c.geohash)];
    if let Some(p) = c.location {
        out.push(format!("Coordinates read as: {}", letters(p)));
    }
    out.push(String::new());
    out.push("Cell (latitude, longitude)".into());
    out.push(format!("Center: {}", pair(c.center)));
    out.push(format!("South-west corner: {}", pair(c.south_west)));
    out.push(format!("North-east corner: {}", pair(c.north_east)));
    out.push(format!("Error of the center: ±{}° latitude, ±{}° longitude", plain(c.latitude_error, 3), plain(c.longitude_error, 3)));
    out.push(format!("Height: {}° (about {})", plain(c.height_degrees, 6), meters(c.height_m)));
    out.push(format!("Width: {}° (about {} at the center)", plain(c.width_degrees, 6), meters(c.width_m)));
    out.push(String::new());
    out.push(format!("Parent: {}", c.parent.as_deref().unwrap_or("none, the geohash has one character")));
    if let Some(n) = &c.neighbors {
        let name = |x: &Option<String>| x.clone().unwrap_or_else(|| "none".into());
        out.push(String::new());
        out.push("Neighbors".into());
        for (label, cell) in [("N", &n.n), ("NE", &n.ne), ("E", &n.e), ("SE", &n.se), ("S", &n.s), ("SW", &n.sw), ("W", &n.w), ("NW", &n.nw)] {
            out.push(format!("{label}: {}", name(cell)));
        }
    }
    if let Some(children) = &c.children {
        out.push(String::new());
        out.push("Children".into());
        out.extend(children.chunks(8).map(|c| c.join(" ")));
    }
    if !row.notes.is_empty() {
        out.push(String::new());
        out.extend(row.notes.iter().map(|n| format!("Note: {n}")));
    }
    out
}

fn quoted(text: &str) -> String {
    if text.contains([',', '"']) { format!("\"{}\"", text.replace('"', "\"\"")) } else { text.to_string() }
}

/// A table with commas, for a spreadsheet, then what needs attention.
fn many(outcome: &Outcome) -> Vec<String> {
    let done = outcome.count - outcome.error_count;
    let rows = || outcome.results.iter().filter_map(|r| r.converted.as_ref().map(|c| (r, c)));
    let mut out = vec![format!("Converted {done} of {} places.", outcome.count)];
    if rows().any(|(_, c)| c.location.is_some()) {
        out.push(format!("Coordinates without letters or labels were read as {}.", if outcome.order == "lat_lon" { "latitude, longitude" } else { "longitude, latitude" }));
    }
    out.push(String::new());
    let (neighbors, children) = rows().next().map_or((false, false), |(_, c)| (c.neighbors.is_some(), c.children.is_some()));
    let mut head = String::from("input,geohash,center_lat,center_lon,south,west,north,east");
    if neighbors {
        head.push_str(",n,ne,e,se,s,sw,w,nw");
    }
    if children {
        head.push_str(",children");
    }
    out.push(head);
    for (row, c) in rows() {
        let mut cells = vec![quoted(&row.input), c.geohash.clone()];
        cells.extend([c.center.latitude, c.center.longitude, c.south_west.latitude, c.south_west.longitude, c.north_east.latitude, c.north_east.longitude].map(number));
        if let Some(n) = &c.neighbors {
            cells.extend([&n.n, &n.ne, &n.e, &n.se, &n.s, &n.sw, &n.w, &n.nw].map(|x| x.clone().unwrap_or_default()));
        }
        cells.extend(c.children.as_ref().map(|c| c.join(" ")));
        out.push(cells.join(","));
    }
    let errors: Vec<String> = outcome.results.iter().filter_map(|r| r.error.as_ref().map(|e| format!("Line {}, \"{}\": {e}", r.line, r.input))).collect();
    if !errors.is_empty() {
        out.extend([String::new(), "Not converted".into()]);
        out.extend(errors);
    }
    // The same note on many lines is shown once.
    let mut notes: Vec<(&str, Vec<&Row>)> = Vec::new();
    let mut seen: HashMap<&str, usize> = HashMap::new();
    for row in &outcome.results {
        for note in &row.notes {
            let i = *seen.entry(note).or_insert(notes.len());
            if i == notes.len() {
                notes.push((note, Vec::new()));
            }
            notes[i].1.push(row);
        }
    }
    let notes: Vec<String> = notes.iter().map(|(note, rows)| match rows.as_slice() {
        [row] => format!("Line {}, \"{}\": {note}", row.line, row.input),
        rows => {
            let first: Vec<String> = rows.iter().take(5).map(|r| r.line.to_string()).collect();
            let more = if rows.len() > 5 { format!(" and {} more", rows.len() - 5) } else { String::new() };
            format!("Lines {}{more}: {note}", first.join(", "))
        }
    }).collect();
    if !notes.is_empty() {
        out.extend([String::new(), "Notes on single places".into()]);
        out.extend(notes);
    }
    out
}

impl Outcome {
    pub fn report(&self) -> String {
        let mut out = match self.results.as_slice() {
            [row @ Row { converted: Some(c), .. }] => one(row, c),
            _ => many(self),
        };
        if !self.notes.is_empty() {
            out.push(String::new());
            out.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        out.join("\n")
    }
}
