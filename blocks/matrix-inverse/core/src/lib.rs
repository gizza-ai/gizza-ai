//! Exact inverse of a square matrix, or proof that it is singular.
mod exact;
mod format;
mod parse;
#[cfg(test)]
mod tests;

use num_rational::BigRational as Q;
use num_traits::{Signed, Zero};
pub use format::report;

pub const MAX_CHARS: usize = 20_000;
pub const MAX_SIZE: usize = 30;
/// Significant digits and power of ten of an entry.
pub const MAX_DIGITS: usize = 30;
pub const MAX_EXPONENT: i64 = 50;
pub const MIN_OUT_DIGITS: u32 = 2;
pub const MAX_OUT_DIGITS: u32 = 15;
pub const DEFAULT_OUT_DIGITS: u32 = 10;
pub const MAX_STEPS_SIZE: usize = 5;
/// Exact values with more characters than this are left out.
pub const MAX_EXACT_CHARS: usize = 40;
/// Powers of ten that a JSON number can hold safely.
const MAX_OUT_EXPONENT: u32 = 300;
/// From this condition number on, a note explains it.
const HIGH_CONDITION: u32 = 10_000;

pub struct StepText {
    pub operations: Vec<String>,
    /// Rows of [left | right] after the operations.
    pub matrix: Vec<Vec<String>>,
}

pub struct Inverse {
    pub size: usize,
    pub matrix: Vec<Vec<String>>,
    pub digits: usize,
    pub determinant: String,
    pub rank: usize,
    /// Decimal entries. None if the matrix is singular.
    pub inverse: Option<Vec<Vec<String>>>,
    /// At least one decimal entry is rounded.
    pub rounded: bool,
    pub exact: Option<Vec<Vec<String>>>,
    pub condition: Option<String>,
    pub dependency: Option<String>,
    pub steps: Option<Vec<StepText>>,
    pub notes: Vec<String>,
}

pub fn invert(matrix: &str, digits: Option<f64>, steps: bool) -> Result<Inverse, String> {
    let digits = digits.unwrap_or(f64::from(DEFAULT_OUT_DIGITS));
    if digits.fract() != 0.0 || !(f64::from(MIN_OUT_DIGITS)..=f64::from(MAX_OUT_DIGITS)).contains(&digits) {
        return Err(format!("digits must be a whole number from {MIN_OUT_DIGITS} to {MAX_OUT_DIGITS}."));
    }
    let digits = digits as usize;
    let parse::Parsed { values, texts } = parse::parse(matrix)?;
    let mut notes = vec![];
    let size = values.len();
    let found = exact::eliminate(&values)?;

    let (mut inverse, mut rounded, mut exact, mut condition) = (None, false, None, None);
    if let Some(inv) = &found.inverse {
        let largest = Q::from(num_bigint::BigInt::from(10).pow(MAX_OUT_EXPONENT));
        let outside = |q: &Q| !q.is_zero() && (q.abs() > largest || q.abs().recip() > largest);
        if inv.iter().flatten().any(outside) {
            return Err(format!("The matrix is invertible, but its inverse has entries beyond 1e{MAX_OUT_EXPONENT} or below 1e-{MAX_OUT_EXPONENT} in size, which are not supported. Scale the entries so that they are closer to 1."));
        }
        let decimals = inv.iter().map(|r| r.iter().map(|q| format::decimal(q, digits)).collect::<Vec<_>>()).collect::<Vec<_>>();
        rounded = decimals.iter().flatten().any(|(_, exact)| !exact);
        inverse = Some(decimals.into_iter().map(|r| r.into_iter().map(|(t, _)| t).collect()).collect());
        let fractions: Vec<Vec<String>> = inv.iter().map(|r| r.iter().map(Q::to_string).collect()).collect();
        if fractions.iter().flatten().all(|t| t.len() <= MAX_EXACT_CHARS) {
            exact = Some(fractions);
        } else {
            notes.push(format!("The exact inverse is left out because it has entries with more than {MAX_EXACT_CHARS} characters."));
        }
        let c = exact::norm1(&values) * exact::norm1(inv);
        let text = format::decimal(&c, 3).0;
        if c >= Q::from(num_bigint::BigInt::from(HIGH_CONDITION)) {
            notes.push(format!("The condition number is high. Your entries were used exactly as typed, but if they are rounded, their relative error can grow by a factor of up to about {text} in the inverse. Enter fractions such as 1/3 instead of 0.333."));
        }
        condition = Some(text);
    }
    let mut determinant = found.determinant.to_string();
    if determinant.len() > MAX_EXACT_CHARS {
        determinant = format::decimal(&found.determinant, digits).0;
        notes.push(format!("The determinant is rounded to {digits} significant digits."));
    }
    let dependency = found.relation.as_deref().map(format::relation).filter(|t| {
        let short = t.chars().count() <= 300;
        if !short {
            notes.push("One row is a combination of the others, but the factors are too long to show.".into());
        }
        short
    });
    let steps = if steps && size > MAX_STEPS_SIZE {
        notes.push(format!("Steps are shown only up to {MAX_STEPS_SIZE} × {MAX_STEPS_SIZE}."));
        None
    } else {
        steps.then(|| exact::steps(&values)).map(|s| s.iter().map(format::step).collect::<Vec<_>>())
    };
    Ok(Inverse { size, matrix: texts, digits, determinant, rank: found.rank, inverse, rounded, exact, condition, dependency, steps, notes })
}
