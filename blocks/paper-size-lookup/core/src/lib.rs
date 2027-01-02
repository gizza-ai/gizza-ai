//! Paper sizes by name or by their sides: mm, inches, points and pixels. No I/O.
mod parse;
mod report;
mod sizes;
#[cfg(test)]
mod tests;

use gizza_ai_number_text::{fixed, plain};
pub use parse::{MAX_CHARS, MAX_DPI, MAX_MM, MAX_PX, MIN_DPI, MIN_MM, MIN_PX};
use parse::{Paper, Side, Turn, Unit};
use serde::Serialize;
pub use sizes::{all, Named, Series};

pub const DEFAULT_DPI: f64 = 300.0;
/// What pixels are shown at, and what pixels without a DPI are compared at.
pub const COMMON_DPI: [f64; 6] = [72.0, 96.0, 150.0, 200.0, 300.0, 600.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Match {
    /// Looked up by name.
    Name,
    /// The sides are exactly this size.
    Exact,
    /// Equal after rounding to the decimals, pixels or points that were written.
    Rounded,
    /// Within the tolerance that ISO 216 allows for A and B sizes.
    WithinTolerance,
    /// Not a named size; this one is the nearest.
    Nearest,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Pixels {
    pub dpi: f64,
    pub width: u64,
    pub height: u64,
}

/// A sheet in all units, rounded for display.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sheet {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub standard: Option<&'static str>,
    pub orientation: &'static str,
    pub width_mm: f64,
    pub height_mm: f64,
    pub width_in: f64,
    pub height_in: f64,
    pub width_pt: u64,
    pub height_pt: u64,
    pub width_pt_exact: f64,
    pub height_pt_exact: f64,
    /// At `dpi` of the result.
    pub width_px: u64,
    pub height_px: u64,
    pub pixels_by_dpi: Vec<Pixels>,
    pub area_cm2: f64,
    pub area_m2: f64,
    pub area_sq_in: f64,
    /// Long side / short side.
    pub aspect_ratio: f64,
}

/// The sides that were given minus those of a named size, turned the same way.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Near {
    pub name: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub difference_width_mm: f64,
    pub difference_height_mm: f64,
}

/// What a number of pixels is at one DPI.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reading {
    pub dpi: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    #[serde(rename = "match")]
    pub matched: Match,
    pub nearest: Near,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Lookup {
    pub summary: String,
    pub read_as: String,
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    pub matched: Option<Match>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dpi: Option<f64>,
    /// The named size: the one asked for, or the nearest one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<Sheet>,
    /// The sides that were given, if they are not exactly the named size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub given: Option<Sheet>,
    /// The three nearest names, if the sides were given.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub nearest: Vec<Near>,
    /// Pixels without a DPI: one entry for each common DPI.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub readings: Vec<Reading>,
    pub notes: Vec<String>,
}

fn round(value: f64, decimals: usize) -> f64 {
    fixed(value, decimals).parse().unwrap_or(value)
}

/// To whole units. 8.5 in at 75 DPI is 637.5 and not a bit less.
fn whole(value: f64) -> u64 {
    round(round(value, 6), 0) as u64
}

fn sheet(named: Option<&Named>, width: f64, height: f64, dpi: f64) -> Sheet {
    let pixels = |dpi: f64| Pixels { dpi, width: whole(width * dpi / 25.4), height: whole(height * dpi / 25.4) };
    let mut dpis = COMMON_DPI.to_vec();
    if !dpis.contains(&dpi) {
        dpis.push(dpi);
        dpis.sort_by(f64::total_cmp);
    }
    let main = pixels(dpi);
    let point = |mm: f64| mm / 25.4 * 72.0;
    Sheet {
        name: named.map(|n| n.name.clone()),
        standard: named.map(Named::standard),
        orientation: if (width - height).abs() < 1e-6 { "square" } else if width > height { "landscape" } else { "portrait" },
        width_mm: round(width, 2),
        height_mm: round(height, 2),
        width_in: round(width / 25.4, 2),
        height_in: round(height / 25.4, 2),
        width_pt: whole(point(width)),
        height_pt: whole(point(height)),
        width_pt_exact: round(point(width), 2),
        height_pt_exact: round(point(height), 2),
        width_px: main.width,
        height_px: main.height,
        pixels_by_dpi: dpis.into_iter().map(pixels).collect(),
        area_cm2: round(width * height / 100.0, 2),
        area_m2: plain(width * height / 1e6, 4).parse().unwrap_or(0.0),
        area_sq_in: round(width * height / 645.16, 2),
        aspect_ratio: round(width.max(height) / width.min(height), 4),
    }
}

/// The named size, turned like the sides that were given.
fn turned(size: &Named, landscape: bool) -> (f64, f64) {
    if landscape { (size.long_mm(), size.short_mm()) } else { (size.short_mm(), size.long_mm()) }
}

/// How far the written side may be from a named size and still be that size, rounded.
fn rounding(side: &Side, dpi: f64, named: f64) -> f64 {
    let one = side.unit.mm(dpi);
    match side.unit {
        // Programs round pixels and points up, down or to the nearest.
        Unit::Px | Unit::Pt => one.min(named * 0.02),
        // 9 x 11 in is not Letter, although 8.5 rounds to 9.
        _ => (side.step * one / 2.0).min(named * 0.005),
    }
}

/// ISO 216: 1.5 mm up to 150 mm, 2 mm up to 600 mm, 3 mm above.
fn tolerance(named: f64) -> f64 {
    if named <= 150.0 { 1.5 } else if named <= 600.0 { 2.0 } else { 3.0 }
}

fn compare(width: &Side, height: &Side, dpi: f64, size: &Named) -> (f64, f64, Match) {
    let (w, h) = (width.value * width.unit.mm(dpi), height.value * height.unit.mm(dpi));
    let (nw, nh) = turned(size, w > h);
    let (dw, dh) = (w - nw, h - nh);
    let within = |a: f64, b: f64| dw.abs() <= a + 1e-6 && dh.abs() <= b + 1e-6;
    let matched = if within(0.0, 0.0) {
        Match::Exact
    } else if within(rounding(width, dpi, nw), rounding(height, dpi, nh)) {
        Match::Rounded
    } else if matches!(size.series, Series::A | Series::B) && within(tolerance(nw), tolerance(nh)) {
        Match::WithinTolerance
    } else {
        Match::Nearest
    };
    (dw, dh, matched)
}

/// The named size that these sides are when rounded correctly. For numbers without a unit, so it
/// is stricter than `compare`: 210 x 298 pt is A7, but 210 x 297 is not.
fn same_size(width: &Side, height: &Side, dpi: f64) -> Option<Named> {
    let size = nearest(width, height, dpi).swap_remove(0);
    let (dw, dh, matched) = compare(width, height, dpi, &size);
    let half = |side: &Side| side.step * side.unit.mm(dpi) / 2.0 + 1e-6;
    (matches!(matched, Match::Exact | Match::Rounded) && dw.abs() <= half(width) && dh.abs() <= half(height)).then_some(size)
}

/// By the sum of the two differences in mm.
fn nearest(width: &Side, height: &Side, dpi: f64) -> Vec<Named> {
    let mut sizes = all();
    let distance = |size: &Named| {
        let (dw, dh, _) = compare(width, height, dpi, size);
        dw.abs() + dh.abs()
    };
    sizes.sort_by(|a, b| distance(a).total_cmp(&distance(b)));
    sizes
}

fn near(width: &Side, height: &Side, dpi: f64, size: &Named) -> (Near, Match) {
    let (dw, dh, matched) = compare(width, height, dpi, size);
    let (w, h) = turned(size, width.value * width.unit.mm(dpi) > height.value * height.unit.mm(dpi));
    (Near { name: size.name.clone(), width_mm: w, height_mm: h, difference_width_mm: round(dw, 2), difference_height_mm: round(dh, 2) }, matched)
}

/// `dpi` is text: empty, "300" or "300 dpi".
pub fn lookup(paper: &str, dpi: &str) -> Result<Lookup, String> {
    let paper = parse::paper(paper)?;
    let mut dpi_notes = Vec::new();
    let dpi = parse::dpi(dpi, &mut dpi_notes)?;
    let mut result = match paper {
        Paper::Name { size, turn, notes } => by_name(&size, turn, dpi, notes),
        Paper::Sides { width, height, notes } if width.unit == Unit::Px && dpi.is_none() => pixels_only(&width, &height, notes),
        Paper::Sides { width, height, notes } => by_sides(&width, &height, dpi, notes),
    };
    result.notes.extend(dpi_notes);
    Ok(result)
}

fn no_dpi(notes: &mut Vec<String>, dpi: Option<f64>) -> f64 {
    dpi.unwrap_or_else(|| {
        notes.push("No DPI was given, so the pixels are for 300 DPI. Other resolutions are in the list.".into());
        DEFAULT_DPI
    })
}

fn by_name(size: &Named, turn: Turn, dpi: Option<f64>, mut notes: Vec<String>) -> Lookup {
    let dpi = no_dpi(&mut notes, dpi);
    let (w, h) = turned(size, turn == Turn::Landscape);
    let sheet = sheet(Some(size), w, h, dpi);
    Lookup {
        summary: format!("{} {}: {}", size.name, sheet.orientation, report::all_units(&sheet, dpi)),
        read_as: format!("{}, {}", size.name, sheet.orientation),
        matched: Some(Match::Name),
        dpi: Some(dpi),
        size: Some(sheet),
        given: None,
        nearest: Vec::new(),
        readings: Vec::new(),
        notes,
    }
}

fn read_as(width: &Side, height: &Side) -> String {
    if width.unit == height.unit {
        format!("{} × {} {}", width.text(), height.text(), width.unit.symbol())
    } else {
        format!("{} {} × {} {}", width.text(), width.unit.symbol(), height.text(), height.unit.symbol())
    }
}

const COMPARED: &str = "Only ISO A, B and C 0 to 10, DL, Letter, Legal and Tabloid/Ledger are compared. JIS B (Japan), Executive, photo and other sizes are not in this tool.";

fn by_sides(width: &Side, height: &Side, dpi: Option<f64>, mut notes: Vec<String>) -> Lookup {
    let given_as = read_as(width, height);
    let pixels = width.unit == Unit::Px;
    let dpi = no_dpi(&mut notes, dpi);
    let (w, h) = (width.value * width.unit.mm(dpi), height.value * height.unit.mm(dpi));
    let sizes = nearest(width, height, dpi);
    let (first, matched) = near(width, height, dpi, &sizes[0]);
    let given_as = if pixels { format!("{given_as} at {} DPI", plain(dpi, 12)) } else { given_as };
    let named = format!("{} ({} × {} mm)", first.name, plain(first.width_mm, 9), plain(first.height_mm, 9));
    let summary = match matched {
        Match::Name | Match::Exact => format!("{given_as} is {named}"),
        Match::Rounded => format!("{given_as} is {named}, rounded"),
        Match::WithinTolerance => format!("{given_as} is not exactly a named size, but it is within the ISO 216 tolerance of {named}: yours is {}", report::difference(&first)),
        Match::Nearest => format!("{given_as} is not a named size here. The nearest is {named}: yours is {}", report::difference(&first)),
    };
    if matched == Match::Nearest {
        notes.push(COMPARED.into());
    }
    if w > h {
        notes.push(format!("Width comes first, so this is landscape. {} is the same sheet in portrait.", read_as(height, width)));
    }
    Lookup {
        summary,
        read_as: given_as,
        matched: Some(matched),
        dpi: Some(dpi),
        size: Some(sheet(Some(&sizes[0]), first.width_mm, first.height_mm, dpi)),
        given: (matched != Match::Exact).then(|| sheet(None, w, h, dpi)),
        nearest: sizes.iter().take(3).map(|s| near(width, height, dpi, s).0).collect(),
        readings: Vec::new(),
        notes,
    }
}


fn pixels_only(width: &Side, height: &Side, mut notes: Vec<String>) -> Lookup {
    let given_as = read_as(width, height);
    let readings: Vec<Reading> = COMMON_DPI
        .iter()
        .map(|dpi| {
            let (nearest, matched) = near(width, height, *dpi, &nearest(width, height, *dpi)[0]);
            let mm = |side: &Side| round(side.value * side.unit.mm(*dpi), 2);
            Reading { dpi: *dpi, width_mm: mm(width), height_mm: mm(height), matched, nearest }
        })
        .collect();
    let same: Vec<String> = readings.iter().filter(|r| matches!(r.matched, Match::Exact | Match::Rounded)).map(|r| format!("{} at {} DPI", r.nearest.name, r.dpi)).collect();
    let summary = if same.is_empty() {
        format!("{given_as} has no size on paper without a DPI, and it is not a named size at the common ones")
    } else {
        format!("{given_as} is {}", same.join(" or "))
    };
    notes.push("Pixels have a size on paper only with a DPI. None was given, so the common ones are listed. Enter a DPI for one answer.".into());
    if same.is_empty() {
        notes.push(COMPARED.into());
    }
    Lookup { summary, read_as: given_as, matched: None, dpi: None, size: None, given: None, nearest: Vec::new(), readings, notes }
}
