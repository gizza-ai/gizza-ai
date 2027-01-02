//! Numbers of an offer, as exact fractions. number-text reads them; this decides what to do
//! when a comma or a point can have two meanings.
use gizza_ai_number_text as text;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{pow, One, Zero};

use crate::units::{Kind, Unit};

/// Characters in one number.
pub const MAX_DIGITS: usize = 20;
pub const MAX_DECIMALS: usize = 6;
/// The largest price, and the largest number in front of a unit.
pub const MAX_NUMBER: u32 = 1_000_000;
pub const MAX_MULTIPLIER: u32 = 10_000;

pub struct Read {
    pub value: BigRational,
    pub note: Option<String>,
}

/// `2,49` or `0,5`: the comma can only be a decimal mark.
pub fn has_decimal_comma(token: &str) -> bool {
    match token.split_once(',') {
        Some((whole, decimals)) => {
            !decimals.contains([',', '.']) && (decimals.len() < 3 || whole.trim_matches('0').is_empty())
        }
        None => false,
    }
}

fn exact(plain: &str) -> Result<BigRational, String> {
    let (whole, decimals) = plain.split_once('.').unwrap_or((plain, ""));
    let decimals = decimals.trim_end_matches('0');
    if decimals.len() > MAX_DECIMALS {
        return Err(format!("{plain} has more than {MAX_DECIMALS} decimals. Round it."));
    }
    let digits: BigInt = format!("{whole}{decimals}").parse().map_err(|_| format!("{plain} could not be read as a number."))?;
    Ok(BigRational::new(digits, pow(BigInt::from(10), decimals.len())))
}

fn read(token: &str) -> Result<(BigRational, text::Number), String> {
    if token.chars().count() > MAX_DIGITS {
        return Err(format!("The number {} is longer than {MAX_DIGITS} characters.", text::shorten(token, MAX_DIGITS)));
    }
    let number = text::read(token)?;
    if let Some((whole, decimals)) = token.split_once(',') {
        // 2000,000 can be 2000 or 2 million.
        let odd = !decimals.contains([',', '.']) && decimals.len() > 2 && number.alternative.is_none() && !whole.trim_matches('0').is_empty();
        if odd {
            return Err(format!("The comma in {token} can be a decimal mark or a typing error. Write a point for decimals and nothing between thousands, such as 1234.5."));
        }
    }
    let value = exact(&number.plain)?;
    if value.is_zero() {
        return Err(format!("{token} is zero. Prices and amounts must be above zero."));
    }
    if value > BigRational::from_integer(MAX_NUMBER.into()) {
        return Err(format!("{token} is too large. The largest number is {MAX_NUMBER}."));
    }
    Ok((value, number))
}

fn two_readings(token: &str, number: &text::Number, what: &str) -> String {
    let other = number.alternative.as_deref().unwrap_or("");
    format!("{token}{what} can mean {} or {other}. Write one of these two.", number.plain)
}

/// A price. `decimal_comma` says that prices or amounts elsewhere have one.
pub fn price(token: &str, decimal_comma: bool) -> Result<Read, String> {
    let (value, number) = read(token)?;
    if number.alternative.is_some() && decimal_comma {
        return Err(two_readings(token, &number, " as a price"));
    }
    Ok(Read { value, note: number.note })
}

pub fn quantity(token: &str, unit: &Unit) -> Result<Read, String> {
    if matches!(unit.kind, Kind::Count(_)) {
        return Ok(Read { value: count(token, MAX_NUMBER)?, note: None });
    }
    let (value, number) = read(token)?;
    // 1,000 g is a thousand, and 1.500 kg is one and a half. The other way round it is not clear:
    // on a European label, 1,500 kg is one and a half and 1.500 g is fifteen hundred.
    if number.alternative.is_some() && token.contains(',') != unit.small {
        return Err(two_readings(token, &number, &format!(" {}", unit.many)));
    }
    Ok(Read { value, note: number.note })
}

/// A whole number of things.
pub fn count(token: &str, max: u32) -> Result<BigRational, String> {
    let (value, _) = read(token)?;
    if !value.is_integer() || token.contains('.') && !token.contains(',') {
        return Err(format!("{token} is not a number of pieces or packs. Write a whole number without a point, such as 6 or 1500. If it is a weight or a volume, write its unit, such as 500 g."));
    }
    if value > BigRational::from_integer(max.into()) {
        return Err(format!("{token} is too large. The largest number here is {max}."));
    }
    Ok(value)
}

/// Rounded to this many decimals, halves up. For numbers that are not negative.
pub fn fixed(value: &BigRational, decimals: usize) -> String {
    let scale = BigRational::from_integer(pow(BigInt::from(10), decimals));
    let half = BigRational::new(BigInt::one(), BigInt::from(2));
    let digits = format!("{:0>width$}", (value * scale + half).floor().to_integer(), width = decimals + 1);
    if decimals == 0 {
        return digits;
    }
    let (whole, fraction) = digits.split_at(digits.len() - decimals);
    format!("{whole}.{fraction}")
}

/// All decimals, at least `min` and at most 12.
pub fn all_decimals(value: &BigRational, min: usize) -> String {
    trimmed(&fixed(value, 12), min)
}

/// Without zeros at the end, but with at least `min` decimals.
pub fn trimmed(fixed: &str, min: usize) -> String {
    let Some((whole, decimals)) = fixed.split_once('.') else { return fixed.to_string() };
    let used = decimals.trim_end_matches('0').len().max(min).min(decimals.len());
    if used == 0 { whole.to_string() } else { format!("{whole}.{}", &decimals[..used]) }
}
