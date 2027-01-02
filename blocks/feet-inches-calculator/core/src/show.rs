//! Writes exact fractions of an inch for people.
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, ToPrimitive, Zero};

pub type Rat = BigRational;

pub fn int(n: i64) -> Rat {
    Rat::from_integer(BigInt::from(n))
}

pub fn ratio(n: i64, d: i64) -> Rat {
    Rat::new(BigInt::from(n), BigInt::from(d))
}

/// A decimal number as shown. The text and the JSON number come from the same digits.
#[derive(Clone, Debug, PartialEq)]
pub struct Decimal {
    pub text: String,
    pub value: f64,
    /// False if digits were left out.
    pub exact: bool,
}

/// At least this many decimals and at least 6 significant digits, without zeros at the end.
/// Halves go away from zero.
pub fn decimal(value: &Rat, decimals: u32) -> Decimal {
    let size = value.abs();
    let mut places = decimals;
    let mut scaled = &size * Rat::from_integer(BigInt::from(10).pow(places));
    let enough = int(100_000);
    while !size.is_zero() && scaled < enough && places < 100 {
        places += 1;
        scaled *= int(10);
    }
    let exact = scaled.is_integer();
    let digits = (scaled + ratio(1, 2)).floor().to_integer().to_string();
    let digits = format!("{digits:0>width$}", width = places as usize + 1);
    let (whole, rest) = digits.split_at(digits.len() - places as usize);
    let rest = rest.trim_end_matches('0');
    let sign = if value.is_negative() { "-" } else { "" };
    let text = if rest.is_empty() { format!("{sign}{whole}") } else { format!("{sign}{whole}.{rest}") };
    let value = text.parse().unwrap_or(f64::NAN);
    Decimal { text, value, exact }
}

/// `3 1/2`, `1/2` or `3`, in lowest terms, for a value that is not negative.
pub fn mixed_text(value: &Rat) -> String {
    let (whole, part) = (value.to_integer(), value.fract());
    match (whole.is_zero(), part.is_zero()) {
        (_, true) => whole.to_string(),
        (true, false) => format!("{}/{}", part.numer(), part.denom()),
        _ => format!("{whole} {}/{}", part.numer(), part.denom()),
    }
}

/// The largest denominator that is shown as a fraction.
pub const FINEST: i64 = 1000;

/// A fraction that people can still read, or else decimals.
fn inches_text(value: &Rat) -> String {
    if value.denom() <= &BigInt::from(FINEST) { mixed_text(value) } else { decimal(value, 4).text }
}

/// Inches as feet and inches: `5' 3 1/2"`, `5' 0 1/2"`, `5' 0"`, `3 1/2"`. The minus is for all of it.
pub fn feet_inches(inches: &Rat) -> String {
    let sign = if inches.is_negative() { "-" } else { "" };
    let size = inches.abs();
    let feet = (&size / int(12)).to_integer();
    let rest = &size - Rat::from_integer(feet.clone()) * int(12);
    let text = inches_text(&rest);
    // 5' 0 1/2", because 5' 1/2" is easily taken for 5 1/2 feet
    let zero = if rest < int(1) && text.contains('/') { "0 " } else { "" };
    if feet.is_zero() { format!("{sign}{text}\"") } else { format!("{sign}{feet}' {zero}{text}\"") }
}

pub fn inches_only(inches: &Rat) -> String {
    format!("{}{}\"", if inches.is_negative() { "-" } else { "" }, inches_text(&inches.abs()))
}

/// To the nearest 1/`parts`. Halves go away from zero.
pub fn round_to(value: &Rat, parts: i64) -> Rat {
    let size = (value.abs() * int(parts) + ratio(1, 2)).floor() / int(parts);
    if value.is_negative() { -size } else { size }
}

/// The exact inches as text that the tool reads back, if the numbers are short enough.
pub fn exact_inches(inches: &Rat, max: i64) -> Option<String> {
    let small = |n: &BigInt| n.to_i64().is_some_and(|n| n <= max);
    let size = inches.abs();
    (small(&size.to_integer()) && small(size.denom())).then(|| format!("{}{}\"", if inches.is_negative() { "-" } else { "" }, mixed_text(&size)))
}
