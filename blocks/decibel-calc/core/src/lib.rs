//! Decibel arithmetic: ratios, absolute levels, combined levels and gains in a chain.
//!
//! Definitions: IEC 60027-3 and ISO 80000-3. 10 × log10 for power quantities, 20 × log10
//! for field quantities (voltage, current, sound pressure).
mod eval;
mod lex;
mod parse;
mod report;
mod units;

pub use units::Kind;

use gizza_ai_number_text::shorten;
use serde::Serialize;

pub const MAX_CHARS: usize = 2000;
pub const MAX_TERMS: usize = 100;
pub const MAX_COUNT: f64 = 1e9;
pub const MAX_DB: f64 = 3000.0;
pub const MIN_LINEAR: f64 = 1e-300;
pub const MAX_LINEAR: f64 = 1e300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combine {
    Levels,
    Gains,
}

#[derive(Clone, Debug, Default)]
pub struct Input<'a> {
    pub expression: &'a str,
    /// auto, power or field
    pub kind: &'a str,
    /// auto, levels or gains
    pub combine: &'a str,
    /// Ohm, or empty
    pub impedance: &'a str,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Quantity {
    pub value: f64,
    pub unit: String,
    /// As shown to people.
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Answer {
    /// What this answer is: "as levels that combine".
    pub reading: String,
    /// power (10 × log10), field (20 × log10), or both for a conversion through an impedance.
    pub kind: String,
    #[serde(flatten)]
    pub quantity: Quantity,
    pub formula: String,
    /// The same value in related units.
    pub related: Vec<Quantity>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Output {
    /// Everything in one or two sentences.
    pub result: String,
    /// The expression as it was read.
    pub read_as: String,
    /// Two if the input has two meanings.
    pub answers: Vec<Answer>,
    pub notes: Vec<String>,
}

impl Output {
    pub fn report(&self) -> String {
        report::report(self)
    }
}

pub fn calculate(input: &Input) -> Result<Output, String> {
    for text in [input.expression, input.impedance] {
        if text.chars().count() > MAX_CHARS {
            return Err(format!("The input is longer than {MAX_CHARS} characters."));
        }
    }
    if input.expression.trim().is_empty() {
        return Err("Enter a value or an expression, such as 30 dBm in W, ratio 2, or 80 dB + 85 dB.".into());
    }
    let choice = |name: &str, text: &str, options: [&str; 2]| match text.trim().to_lowercase().as_str() {
        "" | "auto" => Ok(None),
        t => match options.iter().position(|o| *o == t) {
            Some(i) => Ok(Some(i)),
            None => Err(format!("{name} \"{}\" is not known. Use auto, {} or {}.", shorten(text, 30), options[0], options[1])),
        },
    };
    let kind = choice("kind", input.kind, ["power", "field"])?.map(|i| [Kind::Power, Kind::Field][i]);
    let combine = choice("combine", input.combine, ["levels", "gains"])?.map(|i| [Combine::Levels, Combine::Gains][i]);

    let mut query = parse::parse(input.expression)?;
    match (query.kind, kind) {
        (Some(a), Some(b)) if a != b => {
            return Err(format!("The expression names a {} quantity, but kind is set to {}. Change one of them, or set kind to auto.", a.name(), b.name()))
        }
        (None, Some(_)) => query.kind = kind,
        _ => {}
    }
    query.combine = combine.or(query.combine);
    let in_expression = query.impedance.is_some();
    if !input.impedance.trim().is_empty() {
        let z = impedance(input.impedance, &mut query.notes)?;
        if query.impedance.is_some_and(|q| (q / z - 1.0).abs() > 1e-9) {
            return Err("The expression and the impedance field have different impedances. Enter it in one place only.".into());
        }
        query.impedance = Some(z);
    }
    eval::evaluate(query, in_expression)
}

/// "50", "50 ohm", "0.6 kohm"
fn impedance(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    use lex::Token::{Number, Word};
    let bad = || format!("The impedance \"{}\" could not be read. Write for example 50 or 600 ohm.", shorten(text, 30));
    let (t, more) = lex::tokens(text).map_err(|_| bad())?;
    notes.extend(more);
    match t.as_slice() {
        [Number(n)] => parse::ohms(*n),
        [Number(n), Word(w)] => match units::lookup(w) {
            Ok(units::Unit::Ohm(f)) => parse::ohms(n * f),
            _ => Err(bad()),
        },
        _ => Err(bad()),
    }
}

#[cfg(test)]
mod tests;
