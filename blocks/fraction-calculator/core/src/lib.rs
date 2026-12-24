//! Exact arithmetic with fractions and mixed numbers.
//!
//! `token` reads the characters, `parse` evaluates the expression with exact big-integer
//! fractions and records the steps, `format` writes numbers. Input that has two common
//! readings is rejected with a message that shows both, or gets a note.
mod exact;
mod format;
mod parse;
mod token;

use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::Signed;
use std::cmp::Ordering;

pub const MAX_CHARS: usize = 2000;
/// Largest number of digits of a numerator or denominator, also in between.
pub const MAX_NUMBER_DIGITS: u32 = 1000;
pub const MAX_NESTING: usize = 50;
pub const MAX_STEPS: usize = 100;
/// Steps with longer numbers are left out.
pub const MAX_STEP_DIGITS: usize = 40;
pub const MIN_DIGITS: u32 = 1;
pub const MAX_DIGITS: u32 = 200;
pub const DEFAULT_DIGITS: u32 = 12;
/// Longest repeating part that is written out.
pub const MAX_PERIOD: usize = 100;

#[derive(Debug, Clone, PartialEq)]
pub struct Value {
    /// Lowest terms, "13/6" or "5".
    pub fraction: String,
    pub numerator: String,
    pub denominator: String,
    /// Only for values beyond -1 and 1 that are not whole.
    pub mixed: Option<String>,
    pub decimal: String,
    /// False if `decimal` is rounded.
    pub decimal_exact: bool,
    /// "2.1(6)", if the decimal repeats and the repeating part is short enough.
    pub repeating: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    pub left: String,
    pub right: String,
    /// "<", "=" or ">".
    pub relation: &'static str,
    /// Whether the typed statement is true. None for "vs".
    pub is_true: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Value(Value),
    Comparison(Comparison),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Solution {
    /// The expression with its grouping made visible.
    pub read_as: String,
    pub outcome: Outcome,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
}

/// Evaluate an expression or compare two. `digits` is the number of significant digits of a
/// rounded decimal.
pub fn calculate(expression: &str, digits: Option<f64>) -> Result<Solution, String> {
    let digits = match digits {
        None => DEFAULT_DIGITS,
        Some(d) if d.fract() == 0.0 && (f64::from(MIN_DIGITS)..=f64::from(MAX_DIGITS)).contains(&d) => d as u32,
        Some(_) => return Err(format!("digits must be a whole number from {MIN_DIGITS} to {MAX_DIGITS}.")),
    };
    let parsed = parse::run(expression)?;
    let outcome = match &parsed.right {
        None => Outcome::Value(value(&parsed.left, digits)),
        Some((typed, right)) => {
            let order = parsed.left.cmp(right);
            Outcome::Comparison(Comparison {
                left: format::fraction(&parsed.left),
                right: format::fraction(right),
                relation: match order {
                    Ordering::Less => "<",
                    Ordering::Equal => "=",
                    Ordering::Greater => ">",
                },
                is_true: typed.holds(order),
            })
        }
    };
    Ok(Solution { read_as: parsed.read_as, outcome, steps: parsed.steps, notes: parsed.notes })
}

fn value(q: &Q, digits: u32) -> Value {
    let (decimal, decimal_exact) = format::decimal(q, digits);
    Value {
        fraction: format::fraction(q),
        numerator: q.numer().to_string(),
        denominator: q.denom().to_string(),
        mixed: format::mixed(q),
        decimal,
        decimal_exact,
        repeating: format::repeating(q),
    }
}

/// The result as text for the page.
pub fn report(s: &Solution, with_steps: bool) -> String {
    let mut out = String::new();
    match &s.outcome {
        Outcome::Value(v) => {
            out += &format!("{} = {}\n\n", s.read_as, v.fraction);
            out += &format!("Fraction: {}\n", v.fraction);
            if let Some(m) = &v.mixed {
                out += &format!("Mixed number: {m}\n");
            }
            let sign = if v.decimal_exact { "" } else { "≈ " };
            out += &format!("Decimal: {sign}{}\n", v.decimal);
            if let Some(r) = &v.repeating {
                out += &format!("Repeating decimal: {r}\n");
            }
        }
        Outcome::Comparison(c) => {
            out += &format!("{}\n\n", s.read_as);
            match c.is_true {
                Some(true) => out += "True\n",
                Some(false) => out += "False\n",
                None => {}
            }
            out += &format!("{} {} {}\n", c.left, c.relation, c.right);
        }
    }
    if with_steps && !s.steps.is_empty() {
        out += "\nSteps\n";
        for (i, step) in s.steps.iter().enumerate() {
            out += &format!("  {}. {step}\n", i + 1);
        }
    }
    if !s.notes.is_empty() {
        out += "\nNotes\n";
        for note in &s.notes {
            out += &format!("  {note}\n");
        }
    }
    out.trim_end().to_string()
}

/// Reject numbers beyond the size limit.
fn checked(q: Q) -> Result<Q, String> {
    // Three digits need at most ten bits, so most numbers are clearly short enough.
    if q.numer().bits().max(q.denom().bits()) <= u64::from(MAX_NUMBER_DIGITS) * 3 {
        return Ok(q);
    }
    let limit = BigInt::from(10).pow(MAX_NUMBER_DIGITS);
    if q.numer().abs() >= limit || *q.denom() >= limit {
        return Err(too_big());
    }
    Ok(q)
}

fn too_big() -> String {
    format!("A number gets too big. Numerators and denominators can have at most {MAX_NUMBER_DIGITS} digits, also in between.")
}

#[cfg(test)]
mod tests;
