//! Solves a plane triangle from three parts, at least one of them a side.
mod parse;
mod report;
mod show;
mod solve;
mod steps;
mod value;

pub use parse::MAX_CHARS;
pub use report::Outcome;
pub use solve::{Triangle, MIN_ANGLE};

use show::Style;
use solve::{full, wide_angle, ANGLES, SIDES};
use value::Unit;

pub const ANGLE_UNITS: [&str; 2] = ["degrees", "radians"];
pub const MAX_DECIMALS: u32 = 10;
/// Shortest and longest side.
pub const LENGTHS: (f64, f64) = (1e-9, 1e12);

pub struct Input<'a> {
    pub known: &'a str,
    pub right_triangle: bool,
    pub angle_unit: &'a str,
    pub decimals: f64,
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let radians = match input.angle_unit.trim().to_ascii_lowercase().as_str() {
        "" | "degrees" => false,
        "radians" => true,
        other => return Err(format!("angle_unit is \"{}\", but must be degrees or radians.", gizza_ai_number_text::shorten(other, 20))),
    };
    if !(0.0..=f64::from(MAX_DECIMALS)).contains(&input.decimals) || input.decimals.fract() != 0.0 {
        return Err(format!("Decimals must be a whole number from 0 to {MAX_DECIMALS}, such as 4."));
    }
    let mut parsed = parse::parse(input.known, input.right_triangle)?;
    let mut style = Style { decimals: input.decimals as usize, radians, unit: "" };
    style.unit = length_unit(&mut parsed)?;
    let (mut sides, mut angles) = ([None; 3], [None; 3]);
    let mut echo = Vec::new();
    let mut notes = std::mem::take(&mut parsed.notes);
    for part in &parsed.parts {
        let (v, name) = (part.value.amount, part.name());
        if part.angle {
            let degrees = angle(name, part, radians, &mut notes)?;
            angles[part.index] = Some(degrees);
            let text = wide_angle(degrees, style);
            let other = matches!(part.value.unit, Unit::Degrees if radians) || matches!(part.value.unit, Unit::Radians | Unit::Pi if !radians);
            echo.push(if part.value.calculated || other { format!("{name} = {} = {text}", part.text) } else { format!("{name} = {text}") });
        } else {
            if v <= 0.0 {
                return Err(format!("Side {name} is {}, but a side must be more than 0.", full(v)));
            }
            if !(LENGTHS.0..=LENGTHS.1).contains(&v) {
                return Err(format!("Side {name} is {}, but sides can be from {:e} to {:e} here. Use a larger or smaller unit.", full(v), LENGTHS.0, LENGTHS.1));
            }
            sides[part.index] = Some(v);
            let text = format!("{} {}", full(v), style.unit);
            echo.push(if part.value.calculated { format!("{name} = {} = {}", part.text, text.trim_end()) } else { format!("{name} = {}", text.trim_end()) });
        }
    }
    if parsed.right {
        right_angle(&mut angles, &mut echo, &mut notes, style)?;
    }
    count(&sides, &mut angles, &mut notes, style)?;
    let total: f64 = sides.iter().flatten().sum();
    if parsed.bare && !parsed.right && (total - 180.0).abs() < 1e-9 {
        notes.push("These sides add up to 180. If they are angles: three angles do not fix the size, so give two of them with their names and one side, such as A=30°, B=60°, c=10.".into());
    }
    let mut solved = solve::solve(sides, angles, style).map_err(|e| {
        if e.contains("do not close") && (total - 180.0).abs() < 1e-9 {
            return format!("{e} If the numbers are angles: three angles do not fix the size, so give two of them with their names and one side, such as A=30°, B=60°, c=10.");
        }
        // c=60 next to a=5 and b=7 is more likely an angle.
        if e.contains("do not close") { format!("{e} If one of them is an angle, write its name as a capital letter, such as C=60°.") } else { e }
    })?;
    notes.append(&mut solved.notes);
    Ok(Outcome { given: echo.join(", "), case: solved.case, triangles: solved.triangles, notes, style })
}

/// One unit for all sides. `3, 4, 5 cm` has it once.
fn length_unit(parsed: &mut parse::Parsed) -> Result<&'static str, String> {
    let mut unit: Option<&'static str> = None;
    let mut without = Vec::new();
    for part in parsed.parts.iter().filter(|p| !p.angle) {
        match part.value.unit {
            Unit::Length(u) if unit.is_some_and(|first| first != u) => {
                return Err(format!("The sides have different units, {} and {u}. Write all sides in the same unit.", unit.unwrap_or_default()));
            }
            Unit::Length(u) => unit = Some(u),
            _ => without.push(part.name()),
        }
    }
    if let (Some(u), false) = (unit, without.is_empty()) {
        let (names, verb) = (without.join(" and "), if without.len() == 1 { "has" } else { "have" });
        parsed.notes.push(format!("{names} {verb} no unit, so {u} was used for all sides."));
    }
    Ok(unit.unwrap_or(""))
}

/// In degrees.
fn angle(name: &str, part: &parse::Part, radians: bool, notes: &mut Vec<String>) -> Result<f64, String> {
    let v = part.value.amount;
    let in_radians = part.value.unit == Unit::Radians || (part.value.unit == Unit::None && radians);
    let degrees = if in_radians { v.to_degrees() } else { v };
    let shown = if in_radians { format!("{} rad", full(v)) } else { format!("{}°", full(v)) };
    if v <= 0.0 {
        return Err(format!("Angle {name} is {shown}, but an angle of a triangle must be more than 0."));
    }
    if degrees >= 180.0 {
        let hint = if in_radians && v < 180.0 { format!(" If you mean degrees, write {name} = {}°.", full(v)) } else { String::new() };
        return Err(format!("Angle {name} is {shown}, but an angle of a triangle must be less than {}.{hint}", if in_radians { "π = 3.14159 rad" } else { "180°" }));
    }
    if !(MIN_ANGLE..=180.0 - MIN_ANGLE).contains(&degrees) {
        return Err(format!("Angle {name} is {shown}, but angles can be from {MIN_ANGLE}° to {}° here.", 180.0 - MIN_ANGLE));
    }
    if part.value.unit == Unit::None && !radians && v < std::f64::consts::PI {
        notes.push(format!("{name} = {} was read as degrees. For radians write {name} = {} rad, or set the angle unit to radians.", part.text, part.text));
    }
    Ok(degrees)
}

/// Adds C = 90°, unless one of the angles already is the right one.
fn right_angle(angles: &mut [Option<f64>; 3], echo: &mut Vec<String>, notes: &mut Vec<String>, style: Style) -> Result<(), String> {
    if angles.iter().flatten().any(|a| (a - 90.0).abs() < 1e-9) {
        return Ok(());
    }
    if let Some(c) = angles[2] {
        return Err(format!("In a right triangle C is the right angle here, but C = {} is given. Call that angle A or B, or write A=90° or B=90° if the right angle is there.", wide_angle(c, style)));
    }
    angles[2] = Some(90.0);
    echo.push(format!("C = {}", wide_angle(90.0, style)));
    notes.push("Right triangle: the right angle is C, so c is the hypotenuse, and a and b are the legs.".into());
    Ok(())
}

fn count(sides: &[Option<f64>; 3], angles: &mut [Option<f64>; 3], notes: &mut Vec<String>, style: Style) -> Result<(), String> {
    let list: Vec<&str> = SIDES.iter().zip(sides).filter(|(_, v)| v.is_some()).map(|(n, _)| *n).chain(ANGLES.iter().zip(angles.iter()).filter(|(_, v)| v.is_some()).map(|(n, _)| *n)).collect();
    let names = match list.as_slice() {
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        [] => String::new(),
    };
    let (s, a) = (sides.iter().flatten().count(), angles.iter().flatten().count());
    let sum: f64 = angles.iter().flatten().sum();
    let fits = (sum - 180.0).abs() <= 0.01;
    if a == 3 {
        let total = wide_angle(sum, style);
        if s == 0 {
            let wrong = if fits { String::new() } else { format!(" (These three also add up to {total}, which is not {}.)", style.half_turn()) };
            return Err(format!("Three angles do not fix the size of a triangle: small and large triangles can have the same angles. Give one side and two of the angles, such as a=5, A=40°, B=60°. Sides are small letters: a=5, not A=5.{wrong}"));
        }
        if s == 1 {
            if !fits {
                return Err(format!("The angles A, B and C add up to {total}, but must add up to {}. Correct one, or leave one out.", style.half_turn()));
            }
            // The right angle is exact, so another one can go.
            let drop = (0..3).rev().find(|i| angles[*i] != Some(90.0)).unwrap_or(2);
            angles[drop] = None;
            notes.push(format!("{} was not needed: it was calculated from the other two angles.", ANGLES[drop]));
            return Ok(());
        }
    }
    match s + a {
        3 => Ok(()),
        n if n > 3 => Err(format!("There are {n} known parts ({names}), and a triangle is fixed by three, so they could contradict each other. Leave out {}; the result has the rest.", if n == 4 { "one".into() } else { format!("{} of them", n - 3) })),
        2 if s > 0 && angles[2].is_none() && !angles.contains(&Some(90.0)) => Err(format!("Only {names} are known. Three parts are needed. For a right triangle add C=90°; then c is the hypotenuse.")),
        1 => Err(format!("Only {names} is known. Three parts are needed, at least one of them a side, such as a=5, b=7, C=60°.")),
        _ => Err(format!("Only {names} are known. Three parts are needed, at least one of them a side. Add {}.", if s == 0 { "a side, such as a=5" } else { "one more, such as a side" })),
    }
}

#[cfg(test)]
mod tests;
