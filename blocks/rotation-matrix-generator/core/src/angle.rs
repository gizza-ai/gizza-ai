//! One or three angles in degrees or radians.
use crate::parse::{number, short, split, Number};
use crate::surd::Q;
use num_traits::{Signed, Zero};
use std::f64::consts::PI;

/// Largest size of an angle.
pub const MAX_DEGREES: i128 = 1_000_000;
pub const MAX_RADIANS: f64 = 1000.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    Degrees,
    Radians,
}

#[derive(Clone, Debug)]
pub struct Angle {
    /// Known exactly for rational degrees and rational multiples of pi.
    pub degrees: Option<Q>,
    pub radians: f64,
    /// Such as "90°" or "π/2 rad (90°)".
    pub label: String,
}

impl Angle {
    /// Exactly 0, 1 or -1 where it should be: cos 90° is 0 and not 6e-17.
    pub fn sin_cos(&self) -> (f64, f64) {
        match self.degrees {
            Some(q) => sin_cos_degrees(q),
            None => self.radians.sin_cos(),
        }
    }
    pub fn half_sin_cos(&self) -> (f64, f64) {
        match self.degrees {
            Some(q) => sin_cos_degrees(q / 2),
            None => (self.radians / 2.0).sin_cos(),
        }
    }
    /// k, if this is k × 15 degrees.
    pub fn fifteens(&self) -> Option<i128> {
        self.degrees.map(|q| q / 15).filter(Q::is_integer).map(|q| q.to_integer())
    }
}

fn sin_cos_degrees(q: Q) -> (f64, f64) {
    let quarter = (q / 90).round();
    let rest = q - quarter * 90; // -45 to 45
    let (s, c) = (*rest.numer() as f64 / *rest.denom() as f64 * (PI / 180.0)).sin_cos();
    let (s, c) = match quarter.to_integer().rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    };
    (s + 0.0, c + 0.0) // no -0
}

struct Item {
    number: Number,
    /// Written after the number.
    unit: Option<Unit>,
    pi: bool,
}

fn item(text: &str, notes: &mut Vec<String>) -> Result<Item, String> {
    let lower = text.to_lowercase();
    let lower = lower.trim();
    let other = |hint: &str| Err(format!("\"angle\": \"{}\": {hint}", short(text)));
    if ["mrad", "grad", "grads", "gradian", "gradians", "gon", "gons", "turn", "turns", "rev", "revs", "%"].iter().any(|u| lower.ends_with(u)) {
        return other("this unit is not supported. Convert it to degrees: 1 turn = 360, 1 gradian (gon) = 0.9, 1 mrad = 0.001 rad.");
    }
    if ["cw", "clockwise"].iter().any(|u| lower.ends_with(u)) {
        return other("directions in words are not supported. A positive angle is counterclockwise, so write a clockwise angle as a negative number, such as -90.");
    }
    let mut unit = None;
    let mut rest = lower;
    for (word, u) in [
        ("degrees", Unit::Degrees), ("degree", Unit::Degrees), ("degs", Unit::Degrees), ("deg", Unit::Degrees), ("°", Unit::Degrees),
        ("radians", Unit::Radians), ("radian", Unit::Radians), ("rads", Unit::Radians), ("rad", Unit::Radians),
    ] {
        if let Some(r) = lower.strip_suffix(word) {
            (unit, rest) = (Some(u), r.trim_end());
            break;
        }
    }
    let number = number("angle", rest, notes)?;
    let pi = number.pi != 0;
    if pi && number.pi != 1 && !number.factor.is_zero() {
        return other("pi can only be a factor of an angle once, such as pi/2.");
    }
    Ok(Item { number, unit, pi })
}

/// "π/2" for 6.
fn twelfths(k: i128) -> String {
    let q = Q::new(k, 12);
    let n = match q.numer() {
        1 => "π".to_string(),
        n => format!("{n}π"),
    };
    if q.is_integer() { n } else { format!("{n}/{}", q.denom()) }
}

/// A decimal that looks like a rounded multiple of pi, such as 1.5708 or 0.785.
fn near_pi(n: &Number) -> Option<String> {
    let d = n.decimals.filter(|d| (2..=9).contains(d))?;
    let v = n.value().abs();
    let k = (v / PI * 12.0).round();
    let common = [2, 3, 4, 6, 8, 9, 12, 18, 24].contains(&(k as i128));
    (k > 0.0 && k <= 24.0 && (d > 2 || common) && (v - k * PI / 12.0).abs() <= 10f64.powi(-(d as i32))).then(|| twelfths(k as i128))
}

fn angle(i: &Item, unit: Unit, notes: &mut Vec<String>) -> Result<Angle, String> {
    let n = &i.number;
    let too_large = || format!("\"angle\": \"{}\" is too large. Use at most {MAX_DEGREES} degrees or {MAX_RADIANS} radians; full turns of 360 degrees change nothing.", short(&n.text));
    let sign = if n.factor.is_negative() { "-" } else { "" };
    match unit {
        Unit::Degrees => {
            if n.value().abs() > MAX_DEGREES as f64 {
                return Err(too_large());
            }
            if i.unit.is_none() {
                if let Some(p) = near_pi(n) {
                    notes.push(format!("{} was read as degrees. If you mean {sign}{p} radians, set the unit to radians or type {sign}{}.", n.text, p.replace('π', "pi")));
                }
            }
            let exact = n.pi == 0 && n.root == 1 || n.factor.is_zero();
            Ok(Angle { degrees: exact.then_some(n.factor), radians: n.value() * (PI / 180.0), label: format!("{}°", n.text) })
        }
        Unit::Radians if i.pi && n.root == 1 || n.factor.is_zero() => {
            // Bounded first, so that the product below cannot overflow.
            if n.value().abs() > MAX_DEGREES as f64 / 180.0 * PI || *n.factor.numer() > i128::MAX / 1000 || *n.factor.numer() < -(i128::MAX / 1000) {
                return Err(too_large());
            }
            let degrees = n.factor * 180;
            Ok(Angle { degrees: Some(degrees), radians: n.value(), label: format!("{} rad ({}°)", n.text, about(degrees)) })
        }
        Unit::Radians => {
            let v = n.value();
            if v.abs() > MAX_RADIANS {
                return Err(too_large());
            }
            let degrees = crate::format::significant(v * (180.0 / PI), 10);
            if i.unit.is_none() && v.abs() > 2.0 * PI {
                notes.push(format!("{} was read as radians, which is about {degrees}°. If it is in degrees, set the unit to degrees.", n.text));
            } else if let Some(p) = near_pi(n) {
                notes.push(format!("{} is close to {sign}{p} but not equal to it, so entries that should be 0 or 1 may be slightly off. Type {sign}{} for the exact angle.", n.text, p.replace('π', "pi")));
            }
            Ok(Angle { degrees: None, radians: v, label: format!("{} rad (≈ {degrees}°)", n.text) })
        }
    }
}

/// Degrees in a label.
fn about(q: Q) -> String {
    let v = *q.numer() as f64 / *q.denom() as f64;
    if q.is_integer() { q.to_integer().to_string() } else { format!("≈ {}", crate::format::significant(v, 10)) }
}

pub fn angles(text: &str, unit: Unit, notes: &mut Vec<String>) -> Result<Vec<Angle>, String> {
    let lower = text.to_lowercase();
    if ["yaw", "pitch", "roll", "="].iter().any(|w| lower.contains(w)) {
        return Err("\"angle\": enter only the numbers, in the order of the sequence. For yaw, pitch and roll, set the sequence to ZYX and enter yaw, pitch, roll, such as \"10, 20, 30\".".into());
    }
    if text.contains(['\'', '′', '’', '"', '″', '”', ':']) {
        return Err("\"angle\": minutes and seconds are not supported. Write decimal degrees: 30° 15' is 30.25.".into());
    }
    let list = split(text);
    let mut items = list.items;
    // "90 deg" and "2 pi" have a space, but are one angle.
    let mut i = 1;
    while i < items.len() {
        let word = items[i].to_lowercase();
        let is_unit = ["°", "deg", "degs", "degree", "degrees", "rad", "rads", "radian", "radians", "grad", "gon", "turn", "turns", "cw", "ccw", "clockwise", "counterclockwise"].contains(&word.as_str());
        if is_unit && !text.contains([',', ';']) {
            let next = items.remove(i);
            items[i - 1] += &next;
        } else {
            i += 1;
        }
    }
    if items.len() == 2 && !text.contains([',', ';']) && ["pi", "π"].iter().any(|p| items[1].to_lowercase().starts_with(p)) {
        let next = items.remove(1);
        items[0] += &next;
    }
    // 1,5 may be one decimal and 1,500 may be a number with a thousands separator: `number` decides.
    if items.len() == 2 && list.tight {
        items = vec![items.join(",")];
    }
    if items.len() != 1 && items.len() != 3 {
        let mut message = format!("\"angle\" takes one angle, or three Euler angles, but \"{}\" has {} values.", short(text), items.len());
        message += match items.len() {
            0 => " Enter an angle such as 90.",
            2 if text.contains('/') && !text.contains(',') => " Write a mixed number such as 1 1/2 as 3/2. For Euler angles, write 0 for an angle that is not used.",
            2 => " Write 0 for an angle that is not used, such as \"30, 45, 0\".",
            _ => " If the numbers have decimal commas, separate them with semicolons: \"1,5; 2,5; 0\".",
        };
        return Err(message);
    }
    if list.mixed && items.len() == 3 {
        notes.push(format!("\"{}\" was read as three angles: {}. A comma always separates values here. For decimal commas, separate the angles with semicolons.", short(text), items.join(" and ")));
    }
    let items = items.iter().map(|t| item(t, notes)).collect::<Result<Vec<_>, _>>()?;
    let bare = |i: &Item| i.unit.is_none() && !i.pi && !i.number.factor.is_zero();
    let word = |u: Unit| if u == Unit::Degrees { "degrees" } else { "radians" };
    let mut unit_of_bare = unit;
    let foreign = items.iter().any(|i| i.unit.or(i.pi.then_some(Unit::Radians)).is_some_and(|u| u != unit));
    if foreign && items.iter().any(bare) {
        // "0.1, 0.2, 0.3 rad" means that all three are in radians.
        match items.split_last() {
            Some((Item { unit: Some(u), .. }, first)) if first.iter().all(|i| i.unit.is_none() && !i.pi) => {
                unit_of_bare = *u;
                notes.push(format!("The unit after the last angle was used for all angles, so they are in {}.", word(*u)));
            }
            _ => return Err(format!("\"angle\": the angles mix units: some are in {}, and the ones without a unit would be in {}. Write a unit after each angle, such as \"90 deg, 1.5 rad, 0\".", word(if unit == Unit::Degrees { Unit::Radians } else { Unit::Degrees }), word(unit))),
        }
    }
    if unit == Unit::Degrees && items.iter().any(|i| i.pi && i.unit.is_none() && !i.number.factor.is_zero()) {
        notes.push("Angles with pi were read as radians, although the unit is degrees.".into());
    }
    items.iter().map(|i| angle(i, i.unit.unwrap_or(if i.pi { Unit::Radians } else { unit_of_bare }), notes)).collect()
}
