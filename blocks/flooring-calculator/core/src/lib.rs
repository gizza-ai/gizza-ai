//! How much flooring or how many tiles a room needs, with waste, in whole boxes.
//!
//! Everything is calculated with exact fractions, and rounded up once, at the end.
mod parse;
mod report;
#[cfg(test)]
mod tests;

use gizza_ai_number_text::plain;
pub use parse::{MAX_CHARS, MAX_ENTRIES, MAX_LIST_CHARS};
use parse::{float, q, short, square_foot, Area, Kind, Per, Price, Range, Q};
use num_traits::{Signed, ToPrimitive, Zero};
use report::{both, money, Numbers};
use serde::Serialize;

pub const DEFAULT_WASTE: i64 = 10;
pub const MAX_WASTE: i64 = 50;
pub const MAX_PIECES: i64 = 10_000;
pub const MAX_PRICE: i64 = 10_000;
/// Square metres, for everything together.
pub const MAX_AREA: i64 = 100_000;
/// Labels are rounded. A box that differs more than 1% from its pieces is an error.
const LABEL_TOLERANCE: (i64, i64) = (1, 100);
/// Up to this many, the pieces per box can be told from the label.
const MAX_INFERRED: i64 = 40;

/// Every field as it was typed. Empty means not given.
#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub room: &'a str,
    pub minus: &'a str,
    pub tile_size: &'a str,
    pub waste_percent: &'a str,
    pub pieces_per_box: &'a str,
    pub box_coverage: &'a str,
    pub price: &'a str,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Estimate {
    pub summary: String,
    pub room_read_as: String,
    pub minus_read_as: String,
    /// The floor without the cut-outs and without waste.
    pub net_area_sq_ft: f64,
    pub net_area_sq_m: f64,
    pub waste_percent: f64,
    pub area_with_waste_sq_ft: f64,
    pub area_with_waste_sq_m: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tile_read_as: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pieces: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pieces_without_waste: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pieces_per_box: Option<u64>,
    /// What the boxes were counted with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub box_coverage_sq_ft: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub box_coverage_sq_m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boxes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boxes_cover_sq_ft: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boxes_cover_sq_m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    /// As in price: "$", "USD" or empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_is_for: Option<String>,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Estimate {
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// Without noise: 12 significant digits.
fn tidy(v: &Q) -> f64 {
    plain(float(v), 12).parse().unwrap_or(f64::NAN)
}

fn feet(v: &Q) -> f64 {
    tidy(&(v / square_foot()))
}

fn up(v: &Q) -> u64 {
    v.ceil().to_integer().to_u64().unwrap_or(u64::MAX)
}

fn whole(n: u64) -> Q {
    Q::from_integer(n.into())
}

fn room_kind() -> Kind {
    Kind {
        field: "room",
        side: Range { min: q(1, 10), max: q(500, 1), text: "each side of a room must be from 10 cm (4 in) to 500 m (1,640 ft)" },
        area: Some(Range { min: q(1, 100), max: q(MAX_AREA, 1), text: "an area must be from 0.01 m² to 100,000 m² (1,076,391 sq ft)" }),
        write: "length x width with units, such as 12 ft x 15 ft or 4 m x 3.5 m, or an area such as 180 sq ft, with a semicolon between several",
        third: "Leave out the height of a room, put a semicolon between several rectangles, and put areas to leave out in minus",
        one: "Write both sides with an x between them, or an area with its unit. Write 12 ft 6 in without a comma",
        units: "It could be feet or meters, so add ft or m",
    }
}

fn minus_kind() -> Kind {
    Kind {
        field: "minus",
        side: Range { min: q(1, 100), max: q(500, 1), text: "each side must be from 1 cm (0.4 in) to 500 m (1,640 ft)" },
        area: Some(Range { min: q(1, 10_000), max: q(MAX_AREA, 1), text: "an area must be from 1 cm² to 100,000 m² (1,076,391 sq ft)" }),
        write: "the parts without flooring, such as 3 ft x 6 ft or 12 sq ft, with a semicolon between several",
        ..room_kind()
    }
}

fn tile_kind() -> Kind {
    Kind {
        field: "tile_size",
        side: Range { min: q(1, 100), max: q(5, 1), text: "each side of a tile or plank must be from 1 cm (0.4 in) to 5 m (16.4 ft)" },
        area: None,
        write: "width x length of one tile or plank with units, such as 12 x 24 in or 60 x 60 cm. For the area that a box covers, use box_coverage",
        third: "Leave out the thickness",
        one: "Write both sides, also for a square tile: 12 x 12 in",
        units: "Tile sizes are in inches in the US and in centimeters or millimeters elsewhere, so add in, cm or mm",
    }
}

fn joined(list: &[Area]) -> String {
    if list.is_empty() {
        return "none".into();
    }
    let mut text = list.iter().take(6).map(|a| a.shown.clone()).collect::<Vec<_>>().join("; ");
    if list.len() > 6 {
        text += &format!("; and {} more", list.len() - 6);
    }
    text
}

fn sum(list: &[Area]) -> Q {
    list.iter().fold(Q::zero(), |total, a| total + &a.value)
}

/// What is in a box, once the label and the pieces have been compared.
#[derive(Default)]
struct Boxed {
    /// Square metres that one box surely covers.
    coverage: Option<Q>,
    pieces: Option<i64>,
    /// Square metres of one piece.
    piece: Option<Q>,
}

fn boxed(piece: Option<Q>, pieces: Option<i64>, label: Option<&Area>, is_us: bool, notes: &mut Vec<String>) -> Result<Boxed, String> {
    let differs = |from_pieces: &Q, label: &Q| (from_pieces - label).abs() > label * q(LABEL_TOLERANCE.0, LABEL_TOLERANCE.1);
    let show = |v: &Q| both(v, is_us).0;
    Ok(match (piece, pieces, label) {
        (piece, None, None) => Boxed { piece, ..Boxed::default() },
        (None, Some(_), None) => return Err("pieces_per_box: this needs the size of one piece or the area of a box. Add tile_size, such as 12 x 24 in, or box_coverage, such as 22.5 sq ft.".into()),
        (None, pieces, Some(label)) => Boxed { coverage: Some(label.value.clone()), pieces, piece: pieces.map(|n| &label.value / q(n, 1)) },
        (Some(piece), Some(n), None) => Boxed { coverage: Some(&piece * q(n, 1)), pieces, piece: Some(piece) },
        (Some(piece), Some(n), Some(label)) => {
            let from_pieces = &piece * q(n, 1);
            if differs(&from_pieces, &label.value) {
                return Err(format!("box_coverage: {n} pieces of this tile_size cover {}, but box_coverage is {}. Check tile_size, pieces_per_box and box_coverage. The size in the name of a tile is often rounded: enter the exact size from the box, or leave out tile_size and keep the other two.", show(&from_pieces), label.shown));
            }
            Boxed { coverage: Some(from_pieces.min(label.value.clone())), pieces, piece: Some(piece) }
        }
        (Some(piece), None, Some(label)) => {
            let ratio = &label.value / &piece;
            let n = ratio.round();
            if ratio < q(99, 100) {
                return Err(format!("box_coverage: one piece of this tile_size is {}, but a box covers only {}. Check both sizes and their units.", show(&piece), label.shown));
            }
            let from_pieces = &piece * &n;
            if n > q(MAX_INFERRED, 1) {
                Boxed { coverage: Some(label.value.clone()), pieces: None, piece: Some(piece) }
            } else if differs(&from_pieces, &label.value) {
                notes.push(format!("A box of {} would hold {} pieces of this size, which is not a whole number. Check tile_size and box_coverage. The boxes were counted with box_coverage.", label.shown, plain(float(&ratio), 4)));
                Boxed { coverage: Some(label.value.clone()), pieces: None, piece: Some(piece) }
            } else {
                Boxed { coverage: Some(from_pieces.min(label.value.clone())), pieces: n.to_integer().to_i64(), piece: Some(piece) }
            }
        }
    })
}

/// The cost and what it is for.
fn cost(price: &Price, gross: &Q, pieces: Option<u64>, boxes: Option<u64>, b: &Boxed, is_us: bool) -> Result<(Q, String), String> {
    let count = |n: u64, word: &str| report::count(n, word);
    let show = |v: &Q| both(v, is_us).0;
    Ok(match (&price.per, boxes, pieces) {
        (Per::Box, Some(n), _) => (whole(n) * &price.value, count(n, "box")),
        (Per::Box, None, _) => return Err("price: a price per box needs the number of boxes. Add pieces_per_box with tile_size, or box_coverage.".into()),
        (Per::Piece, Some(n), _) if b.pieces.is_some() => {
            let all = n * b.pieces.unwrap_or(0) as u64;
            (whole(all) * &price.value, format!("the {} in {}", count(all, "piece"), count(n, "box")))
        }
        (Per::Piece, _, Some(n)) => (whole(n) * &price.value, count(n, "piece")),
        (Per::Piece, _, None) => return Err("price: a price per piece needs the number of pieces. Add tile_size, such as 12 x 24 in.".into()),
        (Per::Area(_, unit), Some(n), _) => {
            let area = whole(n) * b.coverage.clone().unwrap_or_else(Q::zero);
            (&area / unit * &price.value, format!("the {} in {}", show(&area), count(n, "box")))
        }
        (Per::Area(_, unit), None, Some(n)) => {
            let area = whole(n) * b.piece.clone().unwrap_or_else(Q::zero);
            (&area / unit * &price.value, format!("the {} in {}", show(&area), count(n, "piece")))
        }
        (Per::Area(_, unit), None, None) => (gross / unit * &price.value, format!("{}, not rounded up to full boxes", show(gross))),
    })
}

pub fn calculate(input: &Input) -> Result<Estimate, String> {
    let mut notes = Vec::new();
    let room = parse::list(input.room, &room_kind(), &mut notes)?;
    if room.is_empty() {
        return Err(format!("room is missing. Enter {}.", room_kind().write));
    }
    let minus = parse::list(input.minus, &minus_kind(), &mut notes)?;
    let tile = parse::tile(input.tile_size, &tile_kind(), &mut notes)?;
    let waste = parse::percent(input.waste_percent, MAX_WASTE)?.unwrap_or_else(|| q(DEFAULT_WASTE, 1));
    let in_box = parse::count(input.pieces_per_box, MAX_PIECES)?;
    let label_range = Range { min: q(1, 100), max: q(50, 1), text: "a box must cover from 0.01 m² to 50 m² (0.11 to 538 sq ft)" };
    let label = parse::coverage(input.box_coverage, &label_range, &mut notes)?;
    let price = parse::price(input.price, MAX_PRICE, &mut notes)?;

    let is_us = room.iter().any(|a| a.is_us);
    let show = |v: &Q| both(v, is_us).0;
    let (full, cut) = (sum(&room), sum(&minus));
    if full > q(MAX_AREA, 1) {
        return Err("room: the total is more than 100,000 m² (1,076,391 sq ft), which is the limit. Check the units.".into());
    }
    if cut >= full {
        return Err(format!("minus: this is {}, but the room is only {}, so no floor is left. Check the sizes and units of both.", show(&cut), show(&full)));
    }
    if cut > &full / q(2, 1) {
        notes.push("More than half of the room is subtracted. Check the sizes and units in minus.".into());
    }
    let net = &full - &cut;
    if net < q(2, 1) {
        notes.push(format!("The floor is only {}. Check the units of the room.", show(&net)));
    }
    if let Some((area, [short_side, _])) = &tile {
        if *short_side > q(2, 1) {
            return Err(format!("tile_size: {} is too large for one tile or plank. The shorter side can be at most 2 m (6.6 ft). Check the unit: ' is feet and \" is inches.", area.shown));
        }
        if area.value > net {
            notes.push("One piece is larger than the whole floor. Check the units.".into());
        }
    }

    let b = boxed(tile.as_ref().map(|t| t.0.value.clone()), in_box, label.as_ref(), is_us, &mut notes)?;
    let gross = &net * (q(100, 1) + &waste) / q(100, 1);
    let pieces = b.piece.as_ref().map(|p| up(&(&gross / p)));
    let pieces_without_waste = b.piece.as_ref().map(|p| up(&(&net / p)));
    let boxes = b.coverage.as_ref().map(|c| up(&(&gross / c)));
    let paid = match &price {
        Some(p) => Some((p, cost(p, &gross, pieces, boxes, &b, is_us)?)),
        None => None,
    };
    if let (Some(label), Some(piece), Some(n), Some(coverage)) = (&label, &b.piece, b.pieces, &b.coverage) {
        let from_pieces = piece * q(n, 1);
        if up(&(&gross / &label.value)) != up(&(&gross / &from_pieces)) {
            notes.push(format!("The box label and {n} times tile_size differ a little, and the number of boxes depends on it. The smaller area was used: {}.", show(coverage)));
        }
    }
    if pieces_without_waste.is_some_and(|n| n < 20) {
        notes.push("The pieces are counted by area. With so few pieces the cuts matter more, so draw the layout before you buy.".into());
    }
    if b.piece.is_none() && b.coverage.is_none() {
        notes.push("For the number of pieces add tile_size. For the number of boxes add box_coverage, or tile_size and pieces_per_box.".into());
    }
    notes.push(if waste.is_zero() {
        "No waste is included. Cuts and broken pieces need some: sellers name about 10% for a straight lay and 15 to 20% for diagonal or herringbone.".into()
    } else {
        "The waste percentage is a trade habit, not a standard: sellers name about 10% for a straight lay and 15 to 20% for diagonal or herringbone.".to_string()
    });
    let mut seen: Vec<String> = Vec::new();
    notes.retain(|n| !seen.contains(n) && { seen.push(n.clone()); true });
    if notes.len() > 12 {
        // The last one is about waste and stays.
        let more = notes.len() - 11;
        notes.splice(10..notes.len() - 1, [format!("And {more} more notes like these.")]);
    }

    let (room_read, minus_read) = (joined(&room), joined(&minus));
    let tile_read = tile.as_ref().map(|t| t.0.shown.clone());
    let currency = price.as_ref().map(|p| p.currency.clone());
    let paid = paid.map(|(p, (value, basis))| (money(&value, &p.currency), value, basis));
    let numbers = Numbers {
        room: &room_read, minus: &minus_read, tile: tile_read.as_deref(), full: &full, cut: &cut, net: &net, gross: &gross, waste: &waste,
        piece: b.piece.as_ref(), pieces, pieces_without_waste, in_box: b.pieces, is_in_box_given: in_box.is_some(), coverage: b.coverage.as_ref(), label: label.as_ref().map(|l| l.shown.as_str()), boxes,
        cost: paid.as_ref().map(|(text, _, basis)| (text.as_str(), basis.as_str())), notes: &notes, is_us,
    };
    let (summary, report) = (numbers.summary(), numbers.report());
    let covered = boxes.zip(b.coverage.as_ref()).map(|(n, c)| whole(n) * c);
    Ok(Estimate {
        summary,
        report,
        net_area_sq_ft: feet(&net),
        net_area_sq_m: tidy(&net),
        waste_percent: tidy(&waste),
        area_with_waste_sq_ft: feet(&gross),
        area_with_waste_sq_m: tidy(&gross),
        pieces,
        pieces_without_waste,
        pieces_per_box: b.pieces.map(|n| n as u64),
        box_coverage_sq_ft: b.coverage.as_ref().map(feet),
        box_coverage_sq_m: b.coverage.as_ref().map(tidy),
        boxes,
        boxes_cover_sq_ft: covered.as_ref().map(feet),
        boxes_cover_sq_m: covered.as_ref().map(tidy),
        cost: paid.as_ref().map(|(_, v, _)| report::cents(v)),
        currency: currency.map(|c| c.trim().to_string()),
        cost_is_for: paid.map(|(_, _, basis)| basis),
        room_read_as: room_read,
        minus_read_as: minus_read,
        tile_read_as: tile_read,
        notes,
    })
}

/// For a message that names a percentage.
fn percent(v: &Q) -> String {
    format!("{}%", short(v))
}
