//! Reads the beds: rectangles, squares, circles, triangles and areas.
use crate::report::area as area_text;
use crate::text::{clean, is_zero, q, short, tokens, unwrap, Number, Range, Reader, Q};
use crate::units::{length, take_area, Unit};
use crate::{fail, too_long, MAX_BEDS, MAX_BED_CHARS};
use gizza_ai_number_text::shorten;
use num_traits::Zero;

const WRITE: &str = "length x width with units, such as 10 ft x 20 ft or 5 m x 2 m, a circle such as circle 6 ft diameter, a triangle such as triangle 6 ft x 8 ft, or an area such as 200 sq ft";

pub struct Bed {
    /// Square metres.
    pub area: Q,
    pub shown: String,
    pub is_us: bool,
}

impl Bed {
    /// What was typed, and its area if that says more.
    pub fn text(&self) -> String {
        let is_known = !self.shown.contains(['×', ',']) && (self.shown.ends_with(" sq ft") || self.shown.ends_with(" m²"));
        if is_known { area_text(&self.area, self.is_us) } else { format!("{} = {}", self.shown, area_text(&self.area, self.is_us)) }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Rectangle,
    Square,
    Circle,
    Triangle,
}

/// One length in metres.
pub struct Side {
    pub value: Q,
    pub shown: String,
    pub unit: Unit,
    pub is_compound: bool,
}

/// To 36 digits, as an exact fraction.
fn pi() -> Q {
    let digits: num_bigint::BigInt = "314159265358979323846264338327950288".parse().unwrap_or_default();
    Q::new(digits, num_bigint::BigInt::from(10).pow(35))
}

fn side_range() -> Range {
    Range { min: q(1, 100), max: q(500, 1), text: "a length must be from 1 cm (0.4 in) to 500 m (1,640 ft)" }
}

fn area_range() -> Range {
    Range { min: q(1, 10_000), max: q(crate::MAX_AREA, 1), text: "an area must be from 1 cm² to 100,000 m² (1,076,391 sq ft)" }
}

fn take_shape(reader: &mut Reader) -> Option<Shape> {
    if reader.word() == Some("right") && reader.word_at(1) == Some("triangle") {
        reader.skip(1);
    }
    let shape = match reader.word()? {
        "rectangle" | "rectangular" => Shape::Rectangle,
        "square" => Shape::Square,
        "circle" | "circular" | "round" => Shape::Circle,
        "triangle" | "triangular" => Shape::Triangle,
        _ => return None,
    };
    reader.skip(1);
    Some(shape)
}

/// A length after its number: `12 ft`, `12 ft 6 in`, `12' 6`, `1 m 50 cm`.
pub fn take_side(number: &Number, unit: Unit, mark: &str, reader: &mut Reader, range: &Range, notes: &mut Vec<String>) -> Result<Side, String> {
    let v = number.resolve(&unit.factor, unit.is_us, range, notes)?;
    let Some(small) = reader.take_number() else {
        return Ok(Side { value: &v * &unit.factor, shown: format!("{} {}", short(&v), unit.name), unit, is_compound: false });
    };
    // 12' 6 is common, 12 ft 6 is not.
    let implied = mark == "'" && reader.word().is_none();
    let small_unit = if implied { length("in") } else { reader.word().and_then(length) };
    let small_unit = small_unit.filter(|s| matches!((unit.name, s.name), ("ft", "in") | ("m", "cm")));
    let Some(small_unit) = small_unit else {
        return Err("has two measurements next to each other. Write an x between two sides, a semicolon between two beds, and 12 ft 6 in for feet and inches".into());
    };
    if !implied {
        reader.skip(1);
    }
    let limit = Range { min: Q::zero(), max: unit.factor.clone(), text: "" };
    let s = small.resolve(&small_unit.factor, small_unit.is_us, &limit, notes)?;
    let extra = &s * &small_unit.factor;
    if !v.is_integer() || extra >= unit.factor {
        return Err(format!("is unclear: with two units, the {} must be a whole number and the {} less than 1 {}", unit.name, small_unit.name, unit.name));
    }
    let shown = format!("{} {} {} {}", short(&v), unit.name, short(&s), small_unit.name);
    if implied {
        notes.push(format!("{}' {} was read as {shown}.", short(&v), short(&s)));
    }
    Ok(Side { value: v * &unit.factor + extra, shown, unit, is_compound: true })
}

enum Part<'a> {
    Side(Side),
    /// Its unit is at the other side.
    Bare(&'a Number),
}

/// What a circle is measured by.
fn take_measure(reader: &mut Reader) -> Option<bool> {
    // 6 ft in diameter
    if reader.word() == Some("in") && matches!(reader.word_at(1), Some("diameter" | "radius")) {
        reader.skip(1);
    }
    let is_radius = match reader.word()? {
        "diameter" | "diam" | "dia" | "across" => false,
        "radius" => true,
        _ => return None,
    };
    reader.skip(1);
    Some(is_radius)
}

fn square_of(side: &Side) -> Q {
    &side.value * &side.value
}

fn circle(sides: &[Side], is_radius: Option<bool>) -> Result<(Q, String), String> {
    let [side] = sides else {
        return Err("has more than one size for a circle. Write one, such as circle 6 ft diameter".into());
    };
    let Some(is_radius) = is_radius else {
        return Err(format!("could mean the diameter or the radius. Write circle {} diameter or circle {} radius", side.shown, side.shown));
    };
    let square = pi() * square_of(side);
    Ok(if is_radius { (square, format!("circle, {} radius", side.shown)) } else { (square / q(4, 1), format!("circle, {} diameter", side.shown)) })
}

fn bed(text: &str, notes: &mut Vec<String>) -> Result<Bed, String> {
    let tokens = tokens(text)?;
    let mut r = Reader::new(&tokens);
    let first_shape = take_shape(&mut r);
    if first_shape.is_some() {
        let _ = r.take_sign(&[':']) || r.take_word(&["of", "with"]);
    }
    let mut measure = take_measure(&mut r);
    if measure.is_some() {
        let _ = r.take_sign(&[':', '=']) || r.take_word(&["of"]);
    }
    if r.is_done() {
        return Err("has no size".into());
    }

    let range = side_range();
    let mut parts = Vec::new();
    let mut is_wide = false;
    loop {
        let number = r.expect_number()?;
        if is_zero(number) {
            return Err("has a size of zero".into());
        }
        if let Some(unit) = take_area(&mut r) {
            return area(number, &unit, &r, parts.is_empty() && first_shape.is_none() && measure.is_none(), notes);
        }
        if let Some((unit, mark)) = r.word().and_then(|w| length(w).map(|u| (u, w))) {
            r.skip(1);
            parts.push(Part::Side(take_side(number, unit, mark, &mut r, &range, notes)?));
            is_wide |= r.word() == Some("wide");
            r.take_word(&["long", "wide", "length", "width"]);
            if parts.len() == 1 && first_shape.is_none() && matches!(r.word(), Some("square" | "sq")) {
                return Err("could mean a square with this side or an area in square units. Write square 10 ft for the first, and 10 sq ft for the second".into());
            }
        } else {
            if matches!(r.word(), Some("bed" | "beds")) {
                return Err("counts beds. Write the size of each bed, with a semicolon between them".into());
            }
            if r.has_number() {
                return Err("has two numbers next to each other. Write one number without spaces, or an x between two sides".into());
            }
            parts.push(Part::Bare(number));
        }
        if let Some(found) = take_measure(&mut r) {
            if measure.replace(found).is_some() {
                return Err("names diameter or radius twice. Write one size, such as circle 6 ft diameter".into());
            }
        }
        if !r.take_sign(&['x']) {
            break;
        }
    }
    let last_shape = take_shape(&mut r);
    r.leftover()?;
    if first_shape.is_some() && last_shape.is_some() {
        return Err("names two shapes. Put a semicolon between two beds".into());
    }
    let shape = first_shape.or(last_shape).unwrap_or(if measure.is_some() { Shape::Circle } else { Shape::Rectangle });
    if measure.is_some() && shape != Shape::Circle {
        return Err("has a diameter or radius, but is not a circle".into());
    }
    if parts.len() > 2 && shape == Shape::Triangle {
        return Err("has more than two sizes. Write only the base and the height at a right angle to it, such as triangle 6 ft x 8 ft".into());
    }
    if parts.len() > 2 {
        return Err(format!("has {} measurements, but a bed has 2. Enter the depth in the field for it (depth), and put a semicolon between several beds", parts.len()));
    }

    let sides = with_units(parts, text, &range, notes)?;
    let (area, shown) = match (shape, &sides[..]) {
        (Shape::Circle, sides) => circle(sides, measure.or(is_wide.then_some(false)))?,
        (Shape::Triangle, [base, height]) => (&base.value * &height.value / q(2, 1), format!("triangle, base {} and height {}", base.shown, height.shown)),
        (Shape::Triangle, _) => return Err("has only one size. Write the base and the height, such as triangle 6 ft x 8 ft".into()),
        (Shape::Square, [side]) => (square_of(side), format!("{} × {}", side.shown, side.shown)),
        (Shape::Square, [a, b]) if a.value != b.value => return Err("is called a square, but its sides differ. Leave out the word square, or check the sides".into()),
        (_, [a, b]) => (&a.value * &b.value, format!("{} × {}", a.shown, b.shown)),
        _ => return Err("is only one length. Write both sides with an x between them, or an area such as 200 sq ft. The depth has its own field (depth)".into()),
    };
    area_range().check(&area)?;
    Ok(Bed { area, shown, is_us: sides.iter().any(|s| s.unit.is_us) })
}

fn area(number: &Number, unit: &Unit, rest: &Reader, is_alone: bool, notes: &mut Vec<String>) -> Result<Bed, String> {
    if !is_alone {
        return Err("has an area together with a shape or a length. Write the area alone, such as 200 sq ft".into());
    }
    rest.leftover()?;
    let range = area_range();
    let v = number.resolve(&unit.factor, unit.is_us, &range, notes)?;
    let area = &v * &unit.factor;
    range.check(&area)?;
    Ok(Bed { area, shown: format!("{} {}", short(&v), unit.name), is_us: unit.is_us })
}

/// Gives a side without a unit the unit of the other one: 12 x 24 ft.
fn with_units(parts: Vec<Part>, text: &str, range: &Range, notes: &mut Vec<String>) -> Result<Vec<Side>, String> {
    let known = parts.iter().find_map(|p| match p {
        Part::Side(s) => Some((s.unit.clone(), s.is_compound, s.value.clone())),
        Part::Bare(_) => None,
    });
    let Some((unit, is_compound, value)) = known else {
        return Err("has no unit. It could be feet or meters, so add ft or m".into());
    };
    let count = parts.len();
    let mut sides = Vec::new();
    for (i, part) in parts.into_iter().enumerate() {
        let side = match part {
            Part::Side(s) => s,
            Part::Bare(number) => {
                let side = take_side(number, unit.clone(), "", &mut Reader::new(&[]), range, notes)?;
                // 4 m x 350 and 12' 6" x 10 are not clear.
                let far = side.value > &value * q(30, 1) || value > &side.value * q(30, 1);
                let is_last = i + 1 == count;
                // 100 x 3 ft is a usual way to write a border.
                if is_compound || far && is_last {
                    return Err("has a unit for only one of its two sides. Write a unit behind both numbers".into());
                }
                if is_last || far {
                    notes.push(format!("In \"{}\", both sides were read in {}.", shorten(text, 40), unit.name));
                }
                side
            }
        };
        range.check(&side.value)?;
        sides.push(side);
    }
    Ok(sides)
}

/// Entries are separated by a semicolon, a plus, "and", or a comma that is not between digits.
fn entries(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let digit = |i: Option<usize>| i.and_then(|i| bytes.get(i)).is_some_and(u8::is_ascii_digit);
    let mut out = Vec::new();
    let mut start = 0;
    let cuts = text.match_indices([';', '+', '&', ',']).filter(|(i, c)| *c != "," || !(digit(i.checked_sub(1)) && digit(Some(i + 1)))).map(|(i, _)| i);
    for end in cuts.chain([text.len()]) {
        out.extend(text[start..end].split(" and ").map(str::trim).filter(|e| !e.is_empty()));
        start = end + 1;
    }
    out
}

pub fn read(text: &str, notes: &mut Vec<String>) -> Result<Vec<Bed>, String> {
    too_long("bed", text, MAX_BED_CHARS)?;
    let text = clean(text);
    let entries = entries(&text);
    if entries.is_empty() {
        return Err(format!("bed is missing. Enter {WRITE}."));
    }
    if entries.len() > MAX_BEDS {
        return Err(format!("bed: there are {} beds. At most {MAX_BEDS} are possible. Enter a total area instead, such as 2000 sq ft.", entries.len()));
    }
    entries.into_iter().map(|e| bed(unwrap(e, &["bed", "beds", "area", "size"], notes), notes).map_err(|m| fail("bed", e, &m, WRITE))).collect()
}
