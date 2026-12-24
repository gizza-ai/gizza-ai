//! Deflection, bending moment, shear and reactions of single-span beams.
mod beam;
mod loads;
mod parse;
mod render;
mod section;
#[cfg(test)]
mod tests;

pub use beam::{Beam, Extreme, Kind, Load, Support};
pub use loads::MAX_LOADS;
pub use parse::{sig, MAX_CHARS, MAX_LOAD_CHARS, MAX_SPAN};
pub use section::Section;

use parse::{Quantity, Units};

/// The longest overhang, in spans.
pub const MAX_OVERHANG: f64 = 10.0;

/// A span without a unit that is longer than this (m) gets a note.
const LONG: f64 = 30.0;

/// All fields as text; blank is the default.
#[derive(Clone, Debug, Default)]
pub struct Input<'a> {
    pub support: &'a str,
    pub span: &'a str,
    pub loads: &'a str,
    pub elastic_modulus: &'a str,
    pub section: &'a str,
    pub depth: &'a str,
    pub overhang: &'a str,
    pub limit: &'a str,
    pub position: &'a str,
    pub units: &'a str,
}

/// The allowed deflection: a part of the length, or a fixed length in m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Limit {
    Part(f64),
    Length(f64),
}

#[derive(Clone, Debug)]
pub struct Solution {
    pub beam: Beam,
    pub units: Units,
    /// In m, N/m² and m⁴.
    pub span: Quantity,
    pub overhang: Quantity,
    pub modulus: Option<Quantity>,
    pub section: Option<Section>,
    pub limit: Option<Limit>,
    /// In spans.
    pub position: Option<f64>,
    pub notes: Vec<String>,
}

fn support(name: &str) -> Result<Support, String> {
    let key: String = name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
    Ok(match key.as_str() {
        "" | "simplysupported" | "simple" | "simplesupport" | "pinned" | "pinnedpinned" | "pinnedroller" => Support::Simple,
        "cantilever" | "fixedfree" => Support::Cantilever,
        "fixedfixed" | "fixedbothends" | "bothendsfixed" | "encastre" => Support::Fixed,
        "proppedcantilever" | "propped" | "fixedpinned" | "fixedroller" => Support::Propped,
        "fixed" => return Err("support \"fixed\" could mean one or both ends. Use cantilever (one end fixed, the other free), propped-cantilever (one end fixed, the other on a roller) or fixed-fixed.".into()),
        _ => return Err(format!("support must be simply-supported, cantilever, fixed-fixed or propped-cantilever, not \"{}\".", parse::shorten(name.trim()))),
    })
}

fn blank(s: &str) -> bool {
    s.trim().is_empty()
}

pub fn solve(input: &Input) -> Result<Solution, String> {
    let mut notes = Vec::new();
    solve_with(input, &mut notes)
        .map(|s| Solution { notes: notes.clone(), ..s })
        // How something was read can be the reason for the error.
        .map_err(|e| notes.iter().fold(e, |e, n| format!("{e}\nNote: {n}")))
}

fn solve_with(input: &Input, notes: &mut Vec<String>) -> Result<Solution, String> {
    let support = support(input.support)?;
    if blank(input.span) {
        return Err("span is missing. Enter the length of the beam between its supports, for example 6 m.".into());
    }
    if blank(input.loads) {
        return Err("loads is missing. Enter for example 10 kN at 2 m, or 5 kN/m for a uniform load.".into());
    }
    let wanted = parse::units(input.units)?;
    let default = if wanted == Some(Units::Imperial) { "ft" } else { "m" };
    let (span, span_unit) = parse::length(input.span, "span", Some(default), notes)?;
    if span.value <= 0.0 {
        return Err("span must be more than 0.".into());
    }
    if span.value > MAX_SPAN {
        let hint = if span.given.is_none() { format!(" Numbers without a unit are in {span_unit}; for millimeters, write {} mm.", input.span.trim()) } else { String::new() };
        return Err(format!("span must be at most {MAX_SPAN} m.{hint}"));
    }
    if span.given.is_none() && span.value > LONG {
        let n = input.span.trim();
        notes.push(format!("span: {n} was read as {n} {span_unit}, which is very long. For another unit, write for example {n} {}.", if span_unit == "ft" { "in" } else { "mm" }));
    }
    let overhang = if blank(input.overhang) { Quantity::default() } else { parse::length(input.overhang, "overhang", Some(span_unit), notes)?.0 };
    if overhang.value < 0.0 {
        return Err("overhang cannot be negative. Enter how far the beam extends past the right support.".into());
    }
    if overhang.value > 0.0 && support != Support::Simple {
        return Err("overhang only works with support simply-supported. Set it to 0 for the other supports.".into());
    }
    if overhang.given.is_none() {
        loads::bare(overhang.value, input.overhang, span_unit, span.value).map_err(|e| format!("overhang: {e}"))?;
    }
    if overhang.value > MAX_OVERHANG * span.value {
        return Err(format!("overhang can be at most {MAX_OVERHANG} times the span."));
    }
    let total = 1.0 + overhang.value / span.value;
    let place = loads::Place { support, span: span.value, total, unit: span_unit };
    let read = loads::loads(input.loads, &place, notes)?;
    let units = match wanted {
        Some(u) => u,
        None if span.given.is_none() && read.imperial => {
            let n = input.span.trim();
            return Err(format!("span {n} has no unit, but the loads are in pounds or kips. Write {n} ft or {n} m, or set units."));
        }
        None if matches!(span_unit, "ft" | "in" | "yd") => Units::Imperial,
        None => Units::Metric,
    };
    let modulus = if blank(input.elastic_modulus) { None } else { Some(parse::modulus(input.elastic_modulus, units, notes)?) };
    let mut section = if blank(input.section) { None } else { Some(section::section(input.section, units, notes)?) };
    if !blank(input.depth) {
        let depth = parse::length(input.depth, "depth", None, notes)?.0;
        if !(depth.value > 0.0 && depth.value <= 100.0) {
            return Err("depth must be more than 0 and at most 100 m.".into());
        }
        match &mut section {
            None => return Err("depth is only used together with section. Enter the second moment of area in section, for example 8196 cm4.".into()),
            Some(s) if s.shape => return Err("depth is not needed here: section already has the size of the shape. Leave depth empty.".into()),
            Some(s) => s.depth = Some(depth.value),
        }
    }
    let limit = if blank(input.limit) { None } else { Some(parse::limit(input.limit, notes)?) };
    let position = if blank(input.position) { None } else { Some(place.read(input.position, "position", notes)?) };
    let beam = Beam::new(support, total, read.loads);
    let mut s = Solution { beam, units, span, overhang, modulus, section, limit, position, notes: Vec::new() };
    render::remarks(&mut s, notes);
    Ok(s)
}

impl Solution {
    /// EI in N·m².
    pub fn stiffness(&self) -> Option<f64> {
        Some(self.modulus.as_ref()?.value * self.section.as_ref()?.inertia)
    }

    pub fn total(&self) -> f64 {
        self.span.value + self.overhang.value
    }

    /// Factor from the values of `beam` to SI units: N, N·m, rad or m. Slope
    /// and deflection are times EI if E or the section is not known.
    pub fn factor(&self, kind: Kind) -> f64 {
        let l = self.span.value;
        let ei = self.stiffness().unwrap_or(1.0);
        match kind {
            Kind::Load => 1.0 / l,
            Kind::Shear => 1.0,
            Kind::Moment => l,
            Kind::Slope => l * l / ei,
            Kind::Deflection => l * l * l / ei,
        }
    }

    /// Largest value with this sign on the whole beam, in SI units.
    pub fn extreme(&self, kind: Kind, positive: bool) -> Option<Extreme> {
        self.extreme_in(kind, positive, 0.0, self.beam.total)
    }

    pub fn extreme_in(&self, kind: Kind, positive: bool, lo: f64, hi: f64) -> Option<Extreme> {
        let mut e = self.beam.extreme(kind, positive, lo, hi)?;
        e.value *= self.factor(kind);
        e.places.iter_mut().for_each(|p| *p = (p.0 * self.span.value, p.1 * self.span.value));
        Some(e)
    }

    /// Largest value of either sign, without its sign.
    pub fn largest(&self, kind: Kind, lo: f64, hi: f64) -> f64 {
        [true, false].iter().filter_map(|s| self.extreme_in(kind, *s, lo, hi)).map(|e| e.value.abs()).fold(0.0, f64::max)
    }

    /// Bending stress in the outer fibers in N/m² for a moment in N·m.
    pub fn stress(&self, moment: f64) -> Option<f64> {
        let s = self.section.as_ref()?;
        Some(moment.abs() * s.depth? / 2.0 / s.inertia)
    }
}
