//! The result as text.
use crate::parse::{float, q, square_foot, Q};
use crate::percent;
use gizza_ai_number_text::{fixed, group, plain};
use num_traits::{ToPrimitive, Zero};

/// Two decimals, or three digits of a very small number.
fn number(v: &Q) -> String {
    let v = float(v);
    if v != 0.0 && v < 0.1 {
        return plain(v, 3);
    }
    let text = fixed(v, 2);
    group(text.trim_end_matches('0').trim_end_matches('.'))
}

/// Square metres in the unit of the room, and in the other one.
pub fn both(v: &Q, is_us: bool) -> (String, String) {
    let (feet, metres) = (format!("{} sq ft", number(&(v / square_foot()))), format!("{} m²", number(v)));
    if is_us { (feet, metres) } else { (metres, feet) }
}

pub fn count(n: u64, word: &str) -> String {
    let plural = match (n, word) {
        (1, _) => word.to_string(),
        (_, "box") => "boxes".into(),
        _ => format!("{word}s"),
    };
    format!("{} {plural}", group(&n.to_string()))
}

/// Halves go up.
fn whole_cents(v: &Q) -> Q {
    (v * q(100, 1)).round()
}

pub fn cents(v: &Q) -> f64 {
    (whole_cents(v) / q(100, 1)).to_f64().unwrap_or(f64::NAN)
}

pub fn money(v: &Q, currency: &str) -> String {
    let digits = format!("{:0>3}", whole_cents(v).to_integer().to_string());
    let (whole, cents) = digits.split_at(digits.len() - 2);
    format!("{currency}{}.{cents}", group(whole))
}

/// A quotient that is rounded up: it must not look whole if it is not.
fn quotient(v: &Q) -> String {
    let value = float(v);
    if v.is_integer() {
        return group(&fixed(value, 0));
    }
    for decimals in 2..=6 {
        let text = fixed(value, decimals);
        if text.split_once('.').is_some_and(|(_, f)| f.bytes().any(|b| b != b'0')) {
            return group(text.trim_end_matches('0'));
        }
    }
    let near = v.round();
    format!("just {} {}", if near < *v { "over" } else { "under" }, group(&near.to_integer().to_string()))
}

pub struct Numbers<'a> {
    pub room: &'a str,
    pub minus: &'a str,
    pub tile: Option<&'a str>,
    pub full: &'a Q,
    pub cut: &'a Q,
    pub net: &'a Q,
    pub gross: &'a Q,
    pub waste: &'a Q,
    pub piece: Option<&'a Q>,
    pub pieces: Option<u64>,
    pub pieces_without_waste: Option<u64>,
    pub in_box: Option<i64>,
    pub is_in_box_given: bool,
    pub coverage: Option<&'a Q>,
    pub label: Option<&'a str>,
    pub boxes: Option<u64>,
    /// The amount, and what it is for.
    pub cost: Option<(&'a str, &'a str)>,
    pub notes: &'a [String],
    pub is_us: bool,
}

impl Numbers<'_> {
    fn pair(&self, v: &Q) -> String {
        let (a, b) = both(v, self.is_us);
        format!("{a} ({b})")
    }

    fn one(&self, v: &Q) -> String {
        both(v, self.is_us).0
    }

    /// The answer in one line.
    fn answer(&self) -> String {
        match (self.boxes, self.pieces) {
            (Some(boxes), _) => {
                let inside = self.in_box.map_or(String::new(), |n| format!(" ({})", count(boxes * n as u64, "piece")));
                format!("Buy {}{inside}", count(boxes, "box"))
            }
            (None, Some(pieces)) => format!("Buy {}", count(pieces, "piece")),
            _ => format!("Buy {} of flooring", self.pair(self.gross)),
        }
    }

    pub fn summary(&self) -> String {
        let mut text = format!("{}. The floor is {}, and {} with {} waste.", self.answer(), self.pair(self.net), self.pair(self.gross), percent(self.waste));
        if let (Some(n), Some(without)) = (self.pieces, self.pieces_without_waste) {
            text += &format!(" That needs {} ({} without waste).", count(n, "piece"), group(&without.to_string()));
        }
        if let Some(c) = self.coverage {
            text += &format!(" A box covers {}.", self.pair(c));
        }
        if let Some((amount, basis)) = self.cost {
            text += &format!(" Cost: {amount} for {basis}.");
        }
        text += &format!(" Room read as: {}.", self.room);
        if !self.cut.is_zero() {
            text += &format!(" Left out: {}.", self.minus);
        }
        if let Some(tile) = self.tile {
            text += &format!(" Tile or plank read as: {tile}.");
        }
        text
    }

    pub fn report(&self) -> String {
        let mut lines = vec![self.answer()];
        if let Some((amount, basis)) = self.cost {
            lines.push(format!("Cost: {amount} for {basis}"));
        }
        lines.push(String::new());
        if !self.cut.is_zero() {
            lines.push(format!("Room: {}, minus {}", self.one(self.full), self.one(self.cut)));
        }
        lines.push(format!("Floor: {}", self.pair(self.net)));
        lines.push(format!("With {} waste: {}", percent(self.waste), self.pair(self.gross)));
        let in_unit = |v: &Q| if self.is_us { v / square_foot() } else { v.clone() };
        let divided = |by: &Q, n: u64| {
            let exact = self.gross / by;
            let rounded = if exact.is_integer() { String::new() } else { format!(", rounded up to {}", group(&n.to_string())) };
            format!("{} ÷ {} = {}{rounded}", number(&in_unit(self.gross)), self.one(by), quotient(&exact))
        };
        if let (Some(piece), Some(n), Some(without)) = (self.piece, self.pieces, self.pieces_without_waste) {
            lines.push(format!("Pieces: {} ({} without waste)", divided(piece, n), group(&without.to_string())));
        }
        if let (Some(coverage), Some(n)) = (self.coverage, self.boxes) {
            lines.push(format!("Boxes: {}", divided(coverage, n)));
            let bought = coverage * Q::from_integer(n.into());
            lines.push(format!("Full boxes cover {}, which is {} more than the floor", self.one(&bought), self.one(&(&bought - self.net))));
        }
        lines.extend([String::new(), "Read as".into(), format!("- Room: {}", self.room)]);
        if !self.cut.is_zero() {
            lines.push(format!("- Left out: {}", self.minus));
        }
        if let (Some(tile), Some(piece)) = (self.tile, self.piece) {
            lines.push(format!("- Tile or plank: {tile}, {} each", self.pair(piece)));
        }
        if self.coverage.is_some() {
            let pieces = self.in_box.map(|n| format!("{}{}", count(n as u64, "piece"), if self.is_in_box_given { "" } else { " (from its area and the tile size)" }));
            let label = self.label.map(|l| format!("{l} on the label"));
            lines.push(format!("- Box: {}", [pieces, label].into_iter().flatten().collect::<Vec<_>>().join(", ")));
        }
        if !self.notes.is_empty() {
            lines.extend([String::new(), "Notes".into()]);
            lines.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::short;

    #[test]
    fn shown_numbers() {
        assert_eq!(quotient(&q(99, 1)), "99");
        assert_eq!(quotient(&q(99, 8)), "12.38");
        // Must not look like exactly 9.
        assert_eq!(quotient(&q(90_001, 10_000)), "9.0001");
        assert_eq!(quotient(&(q(9, 1) + q(1, 1_000_000_000))), "just over 9");
        assert_eq!(quotient(&(q(9, 1) - q(1, 1_000_000_000))), "just under 9");
        assert_eq!(money(&q(1_234_565, 1000), "$"), "$1,234.57");
        assert_eq!((money(&q(5, 100), ""), money(&q(1, 1000), "USD ")), ("0.05".into(), "USD 0.00".into()));
        assert_eq!((number(&q(1, 1000)), number(&q(18, 1)), number(&q(123_456, 100))), ("0.001".into(), "18".into(), "1,234.56".into()));
        assert_eq!(short(&q(1, 3)), "0.3333333333");
    }
}
