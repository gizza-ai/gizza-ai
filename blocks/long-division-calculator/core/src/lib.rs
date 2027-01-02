//! Long division: the quotient and the remainder, the decimal result with its repeating part,
//! the fraction in lowest terms and the written work, step by step.
//!
//! All arithmetic is exact. A divisor has at most [`MAX_DIGITS`] digits, so that every number in
//! the written work (below 10 times the divisor) fits in a `u128`. The dividend stays a list of
//! digits, because moving the decimal point can make it longer.

mod divide;
mod read;
mod report;

use divide::{fraction, period, work, Period};
use num_bigint::BigUint;
use read::Num;

/// Longest input, in characters.
pub const MAX_CHARS: usize = 200;
/// Digits in one number, including those after the decimal point.
pub const MAX_DIGITS: usize = 30;
/// Decimals in the decimal result.
pub const MAX_DECIMALS: usize = 200;
/// Limit and default for the decimals in the written work.
pub const MAX_WORK_DECIMALS: usize = 100;
pub const DEFAULT_WORK_DECIMALS: usize = 20;
/// Longer repeating parts are not counted to the end.
pub const MAX_PERIOD: u64 = 1_000_000_000;

/// The repeating part of the decimal result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repeat {
    /// The digits, if the whole part fits in [`MAX_DECIMALS`].
    pub digits: Option<String>,
    /// How many digits; `None` if there are more than [`MAX_PERIOD`].
    pub length: Option<u64>,
    /// Decimals before it.
    pub after: usize,
}

/// Numbers are plain text, such as `-1234.5`, because they can be longer than an `f64` can hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solution {
    pub summary: String,
    pub dividend: String,
    pub divisor: String,
    /// Quotient and remainder, for two whole numbers.
    pub whole: Option<(String, String)>,
    /// `246.8`, `0.58(3)`, or 200 decimals and `…`.
    pub decimal: String,
    pub repeat: Option<Repeat>,
    pub fraction: String,
    /// `246 4/5`, if there is a whole part and a fraction.
    pub mixed: Option<String>,
    pub check: String,
    pub layout: String,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
}

/// `problem` is for example `1234 / 5`. `work_decimals` is how far the written work goes on.
pub fn solve(problem: &str, work_decimals: f64) -> Result<Solution, String> {
    let read::Problem { dividend, divisor, mut notes } = read::problem(problem)?;
    if !(0.0..=MAX_WORK_DECIMALS as f64).contains(&work_decimals) || work_decimals.fract() != 0.0 {
        return Err(format!("work_decimals: {work_decimals} is not possible. Enter a whole number from 0 to {MAX_WORK_DECIMALS}, such as {DEFAULT_WORK_DECIMALS}."));
    }
    let limit = work_decimals as usize;
    let (digits, point, by) = divide::shift(&dividend, &divisor);
    if by == 0 {
        return Err(if dividend.is_zero() {
            "0 ÷ 0 has no answer: every number times 0 is 0. Enter a divisor other than 0, such as 1234 / 5.".into()
        } else {
            format!("The divisor is 0, and {} ÷ 0 has no answer: no number times 0 gives {}. Enter a divisor other than 0, such as 1234 / 5.", dividend.show(), dividend.show())
        });
    }
    let (numerator, denominator) = fraction(&digits, digits.len() - point, by);
    let negative = dividend.negative != divisor.negative && !dividend.is_zero();
    let sign = |s: String| if negative && s != "0" { format!("-{s}") } else { s };

    // The decimal result.
    let Period { before, length } = period(&denominator);
    let all = length.and_then(|l| usize::try_from(l).ok()).map(|l| before + l).filter(|n| *n <= MAX_DECIMALS);
    let long = work(&digits, point, by, all.unwrap_or(MAX_DECIMALS));
    let text = long.quotient_text();
    let repeats = length != Some(0);
    let decimal = sign(match all {
        Some(_) if !repeats => text.clone(),
        Some(_) => {
            let (a, b) = text.split_at(text.len() - length.unwrap_or(0) as usize);
            format!("{a}({b})")
        }
        None => format!("{text}…"),
    });
    let repeat = repeats.then(|| Repeat {
        digits: all.map(|_| text[text.len() - length.unwrap_or(0) as usize..].to_string()),
        length,
        after: before,
    });

    // The written work: to its end, or to the limit. The dividend's own digits are always used.
    let own = digits.len() - point;
    let end = all.filter(|n| *n <= limit);
    let written = work(&digits, point, by, end.unwrap_or(limit.max(own)));

    let both_whole = dividend.fraction.is_empty() && divisor.fraction.is_empty();
    let whole = both_whole.then(|| {
        let w = work(&digits, point, by, 0);
        let remainder = w.rest.to_string();
        let remainder = if dividend.negative && w.rest != 0 { format!("-{remainder}") } else { remainder };
        if w.rest != 0 && (dividend.negative || divisor.negative) {
            notes.push(report::convention(&w, &dividend, &divisor, by));
        }
        (sign(w.quotient_text()), remainder)
    });

    let (zero, one) = (BigUint::ZERO, BigUint::from(1u8));
    let (q, r) = (&numerator / &denominator, &numerator % &denominator);
    let mixed = (q != zero && r != zero).then(|| sign(format!("{q} {r}/{denominator}")));
    let parts = report::Parts { dividend: &dividend, divisor: &divisor, by, written: &written, ended: end.is_some(), both_whole, decimal: &decimal, repeat: repeat.as_ref(), whole: whole.as_ref(), negative };
    if end.is_none() && !(both_whole && limit == 0) {
        notes.push(report::stopped(&written, all));
    }
    if all.is_none() {
        notes.push(report::cut(repeat.as_ref()));
    }
    // Both numbers can have the same note.
    notes.dedup();
    Ok(Solution {
        summary: parts.summary(),
        check: parts.check(),
        layout: report::layout(&written, by),
        steps: parts.steps(),
        dividend: dividend.plain(),
        divisor: divisor.plain(),
        fraction: sign(if denominator == one { numerator.to_string() } else { format!("{numerator}/{denominator}") }),
        mixed,
        whole,
        decimal,
        repeat,
        notes,
    })
}

impl Solution {
    /// The whole result as text.
    pub fn report(&self) -> String {
        report::text(self)
    }
}

#[cfg(test)]
mod tests;
