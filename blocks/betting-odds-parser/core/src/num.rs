//! Exact fractions and how they are shown. Rounding happens only here.
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};

pub type R = BigRational;

/// More digits than any real price has; keeps every calculation small.
pub const MAX_DIGITS: usize = 15;

pub fn int(n: i64) -> R {
    R::from_integer(n.into())
}

pub fn frac(a: i64, b: i64) -> R {
    R::new(a.into(), b.into())
}

/// An unsigned number with a decimal point. The error completes `"text" ...`.
pub fn number(text: &str) -> Result<R, String> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let digits = format!("{whole}{fraction}");
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err("is not a number this tool can read".into());
    }
    if digits.len() > MAX_DIGITS {
        return Err(format!("has more than {MAX_DIGITS} digits"));
    }
    let n: BigInt = digits.parse().map_err(|_| "is not a number this tool can read".to_string())?;
    Ok(R::new(n, BigInt::from(10).pow(fraction.len() as u32)))
}

/// Rounded to so many decimals, a half away from zero.
pub fn fixed(r: &R, places: usize) -> String {
    let scale = BigInt::from(10).pow(places as u32);
    let scaled: BigInt = (r.numer().abs() * scale * 2 + r.denom()) / (r.denom() * 2);
    let sign = if r.is_negative() && !scaled.is_zero() { "-" } else { "" };
    let digits = format!("{:0>width$}", scaled.to_string(), width = places + 1);
    let (whole, fraction) = digits.split_at(digits.len() - places);
    if places == 0 { format!("{sign}{whole}") } else { format!("{sign}{whole}.{fraction}") }
}

/// Zeros between the decimal point and the first other digit.
fn leading_zeros(r: &R) -> usize {
    // On whole numbers: reducing a fraction at every step is slow.
    let (mut v, mut zeros): (BigInt, usize) = (r.numer().abs() * 10, 0);
    while !v.is_zero() && v < *r.denom() && zeros < 40 {
        v *= 10;
        zeros += 1;
    }
    zeros
}

/// Up to `max` decimals (values below 1 get more, so that 3 digits are left), at least `min`.
pub fn text(r: &R, min: usize, max: usize) -> String {
    let places = if r.abs() < R::one() { max.max(leading_zeros(r) + 3) } else { max };
    let s = fixed(r, places);
    let Some((whole, fraction)) = s.split_once('.') else { return s };
    let kept = fraction.trim_end_matches('0').len().max(min).min(places);
    // `fraction` is ASCII.
    if kept == 0 { whole.to_string() } else { format!("{whole}.{}", &fraction[..kept]) }
}

/// For JSON: 6 decimals, more for small values, but never more digits than an f64 holds.
pub fn json(r: &R) -> f64 {
    let whole = if r.abs() < R::one() { 0 } else { r.to_integer().abs().to_string().len() };
    let places = 6.max(leading_zeros(r) + 6).min(MAX_DIGITS.saturating_sub(whole).max(2));
    fixed(r, places).parse().unwrap_or(f64::NAN)
}
