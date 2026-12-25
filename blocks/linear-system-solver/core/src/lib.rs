//! Exact solution of a system of linear equations: one, none or infinitely many.
mod equations;
mod exact;
mod format;
mod latex;
mod matrix;
mod number;
mod parse;
#[cfg(test)]
mod tests;

use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::{Signed, Zero};
pub use format::report;

pub const MAX_CHARS: usize = 20_000;
/// Most equations and most unknowns.
pub const MAX_SIZE: usize = 30;
/// Significant digits and power of ten of a number.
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
/// Longest explanation of a contradiction.
const MAX_REASON_CHARS: usize = 300;

/// A system as it was read.
pub struct System {
    pub unknowns: Vec<String>,
    /// One row per equation: the coefficients, then the right-hand side.
    pub rows: Vec<Vec<Q>>,
    /// The same as text.
    pub texts: Vec<Vec<String>>,
    pub notes: Vec<String>,
}

pub struct StepText {
    pub operations: Vec<String>,
    /// Rows of [A | b] after the operations.
    pub matrix: Vec<Vec<String>>,
}

pub enum Answer {
    One {
        values: Vec<String>,
        /// At least one value is rounded.
        rounded: bool,
        exact: Option<Vec<String>>,
    },
    None {
        reason: Option<String>,
    },
    Infinite {
        /// One text per unknown that is not free, such as "x = 3 - 2 × z".
        general: Vec<String>,
        free: Vec<String>,
        rounded: bool,
    },
}

pub struct Solved {
    pub unknowns: Vec<String>,
    /// Rows of [A | b] as read.
    pub system: Vec<Vec<String>>,
    pub answer: Answer,
    pub digits: usize,
    pub rank: usize,
    pub rank_augmented: usize,
    /// Only for as many equations as unknowns.
    pub determinant: Option<String>,
    pub condition: Option<String>,
    pub steps: Option<Vec<StepText>>,
    pub notes: Vec<String>,
}

pub fn solve(system: &str, b: Option<&str>, digits: Option<f64>, steps: bool) -> Result<Solved, String> {
    let digits = digits.unwrap_or(f64::from(DEFAULT_OUT_DIGITS));
    if digits.fract() != 0.0 || !(f64::from(MIN_OUT_DIGITS)..=f64::from(MAX_OUT_DIGITS)).contains(&digits) {
        return Err(format!("digits must be a whole number from {MIN_OUT_DIGITS} to {MAX_OUT_DIGITS}."));
    }
    let digits = digits as usize;
    let System { unknowns, rows, texts, mut notes } = parse::parse(system, b)?;
    let (m, n) = (rows.len(), unknowns.len());
    let found = exact::eliminate(&rows, n)?;

    let answer = if let Some((factors, value)) = &found.contradiction {
        let reason = Some(format::contradiction(factors, value)).filter(|t| t.chars().count() <= MAX_REASON_CHARS);
        if reason.is_none() {
            notes.push("The equations contradict each other, but the combination that shows it is too long to print.".into());
        }
        Answer::None { reason }
    } else if found.pivots.len() < n {
        let free: Vec<usize> = (0..n).filter(|j| !found.pivots.contains(j)).collect();
        let long = |q: &Q| q.to_string().len() > MAX_EXACT_CHARS;
        let rounded = found.reduced.iter().any(|r| long(&r[n]) || free.iter().any(|&j| long(&r[j])));
        if rounded {
            notes.push(format!("The numbers in the general solution are rounded to {digits} significant digits, because some of the exact fractions have more than {MAX_EXACT_CHARS} characters."));
        }
        let text = |q: &Q| if rounded { format::decimal(q, digits).0 } else { q.to_string() };
        let general = found.reduced.iter().zip(&found.pivots).map(|(row, &p)| format::general(&unknowns, row, p, &free, text)).collect();
        Answer::Infinite { general, free: free.iter().map(|&j| unknowns[j].clone()).collect(), rounded }
    } else {
        let values: Vec<&Q> = found.reduced.iter().map(|r| &r[n]).collect();
        let largest = Q::from(BigInt::from(10).pow(MAX_OUT_EXPONENT));
        if values.iter().any(|q| !q.is_zero() && (q.abs() > largest || q.abs().recip() > largest)) {
            return Err(format!("The system has one solution, but it has values beyond 1e{MAX_OUT_EXPONENT} or below 1e-{MAX_OUT_EXPONENT} in size, which are not supported. Scale the equations or unknowns so that the numbers are closer to 1."));
        }
        let decimals: Vec<(String, bool)> = values.iter().map(|q| format::decimal(q, digits)).collect();
        let rounded = decimals.iter().any(|(_, exact)| !exact);
        let fractions: Vec<String> = values.iter().map(|q| q.to_string()).collect();
        let short = fractions.iter().all(|t| t.len() <= MAX_EXACT_CHARS);
        if !short {
            notes.push(format!("The exact solution is left out because it has values with more than {MAX_EXACT_CHARS} characters."));
        }
        Answer::One { values: decimals.into_iter().map(|(t, _)| t).collect(), rounded, exact: short.then_some(fractions) }
    };

    let condition = found.condition.as_ref().map(|c| {
        let text = format::decimal(c, 3).0;
        if *c >= Q::from(BigInt::from(HIGH_CONDITION)) {
            notes.push(format!("The condition number is high. Your numbers were used exactly as typed, but if they are rounded, their relative error can grow by a factor of up to about {text} in the solution. Enter fractions such as 1/3 instead of 0.333."));
        }
        text
    });
    let determinant = found.determinant.as_ref().map(|d| {
        let text = d.to_string();
        if text.len() <= MAX_EXACT_CHARS {
            return text;
        }
        notes.push(format!("The determinant is rounded to {digits} significant digits."));
        format::decimal(d, digits).0
    });
    let steps = if steps && m.max(n) > MAX_STEPS_SIZE {
        notes.push(format!("Steps are shown only up to {MAX_STEPS_SIZE} equations and {MAX_STEPS_SIZE} unknowns."));
        None
    } else {
        steps.then(|| exact::steps(&rows, n).iter().map(format::step).collect())
    };
    let rank = found.pivots.len();
    let rank_augmented = rank + usize::from(found.contradiction.is_some());
    Ok(Solved { unknowns, system: texts, answer, digits, rank, rank_augmented, determinant, condition, steps, notes })
}
