//! Units with exact factors: 1 in = 25.4 mm, 1 lb = 0.45359237 kg.
use crate::text::{q, Reader, Q};

#[derive(Clone, Debug)]
pub struct Unit {
    pub name: &'static str,
    /// To metres, square metres, cubic metres or kilograms.
    pub factor: Q,
    pub is_us: bool,
}

fn unit(name: &'static str, factor: Q, is_us: bool) -> Unit {
    Unit { name, factor, is_us }
}

pub fn foot() -> Q {
    q(3048, 10_000)
}

pub fn square_foot() -> Q {
    foot() * foot()
}

pub fn cubic_foot() -> Q {
    square_foot() * foot()
}

pub fn pound() -> Q {
    q(45_359_237, 100_000_000)
}

pub fn length(word: &str) -> Option<Unit> {
    Some(match word {
        "'" | "ft" | "foot" | "feet" => unit("ft", foot(), true),
        "\"" | "in" | "inch" | "inches" => unit("in", q(254, 10_000), true),
        "yd" | "yds" | "yard" | "yards" => unit("yd", foot() * q(3, 1), true),
        "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => unit("mm", q(1, 1000), false),
        "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => unit("cm", q(1, 100), false),
        "m" | "meter" | "meters" | "metre" | "metres" => unit("m", q(1, 1), false),
        _ => return None,
    })
}

/// The length unit inside `sq ft`, `square feet`, `sqft` and `ft2`, and how many words it took.
fn power(reader: &Reader, short: &str, long: &str, digit: char) -> Option<(Unit, usize)> {
    let word = reader.word()?;
    if word == short || word == long {
        return length(reader.word_at(1)?).map(|u| (u, 2));
    }
    let inner = word.strip_suffix(digit).or_else(|| word.strip_prefix(short))?;
    length(inner).map(|u| (u, 1))
}

pub fn take_area(reader: &mut Reader) -> Option<Unit> {
    let (base, words) = match reader.word()? {
        "sf" => (length("ft")?, 1),
        _ => power(reader, "sq", "square", '2')?,
    };
    let name = match base.name {
        "ft" => "sq ft",
        "in" => "sq in",
        "yd" => "sq yd",
        "m" => "m²",
        "cm" => "cm²",
        _ => return None,
    };
    reader.skip(words);
    Some(unit(name, &base.factor * &base.factor, base.is_us))
}

/// `yard` alone is a cubic yard in the trade, which gets a note.
pub fn take_volume(reader: &mut Reader, notes: &mut Vec<String>) -> Option<Unit> {
    let (base, words) = match reader.word()? {
        "l" | "ltr" | "liter" | "liters" | "litre" | "litres" => {
            reader.skip(1);
            return Some(unit("L", q(1, 1000), false));
        }
        "cf" => (length("ft")?, 1),
        "cy" => (length("yd")?, 1),
        "cbm" => (length("m")?, 1),
        word @ ("yard" | "yards" | "yd" | "yds") => {
            notes.push(format!("\"{word}\" was read as cubic yard, as garden suppliers use it."));
            (length("yd")?, 1)
        }
        _ => power(reader, "cu", "cubic", '3')?,
    };
    let name = match base.name {
        "ft" => "cu ft",
        "yd" => "cu yd",
        "m" => "m³",
        "cm" => "cm³",
        _ => return None,
    };
    reader.skip(words);
    Some(unit(name, &base.factor * &base.factor * &base.factor, base.is_us))
}

/// A `ton` has to wait for the volume: with cubic yards it is 2,000 lb.
pub fn take_weight(reader: &mut Reader) -> Option<Unit> {
    let (found, words) = match (reader.word()?, reader.word_at(1)) {
        ("metric", Some("ton" | "tons")) => (unit("t", q(1000, 1), false), 2),
        ("short" | "us", Some("ton" | "tons")) => (unit("US tons", pound() * q(2000, 1), true), 2),
        ("lb" | "lbs" | "pound" | "pounds", _) => (unit("lb", pound(), true), 1),
        ("kg" | "kgs" | "kilogram" | "kilograms", _) => (unit("kg", q(1, 1), false), 1),
        ("g" | "gram" | "grams", _) => (unit("g", q(1, 1000), false), 1),
        ("t" | "tonne" | "tonnes", _) => (unit("t", q(1000, 1), false), 1),
        ("ton" | "tons", _) => (unit("ton", pound() * q(2000, 1), true), 1),
        _ => return None,
    };
    reader.skip(words);
    Some(found)
}
