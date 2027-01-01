//! Numbers as typed, read exactly, and fractions as decimal text.
use crate::{MAX_DIGITS, MAX_EXPONENT};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Longest number that is accepted, counted as typed.
const MAX_ENTRY_CHARS: usize = 80;
/// Whole numbers up to this length are exact as a JSON number.
const MAX_WHOLE_CHARS: usize = 15;

/// The start of a text, for messages.
pub fn short(token: &str) -> String {
    let start: String = token.chars().take(50).collect();
    if start.len() < token.len() { start + "..." } else { start }
}

/// An unsigned decimal number, exactly. The text comes from the lexer, so it has the
/// form 12, 1.5, .5, 2. or 2e-5.
pub fn number(text: &str) -> Result<Q, String> {
    if text.len() > MAX_ENTRY_CHARS {
        return Err(format!("\"{}\" is longer than {MAX_ENTRY_CHARS} characters.", short(text)));
    }
    let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let size = exponent.trim_start_matches(['+', '-']).parse::<i64>().unwrap_or(i64::MAX);
    let power = if exponent.starts_with('-') { -size } else { size };
    let joined = format!("{whole}{fraction}");
    let digits = joined.trim_start_matches('0');
    if digits.is_empty() {
        return Ok(Q::zero());
    }
    if digits.trim_end_matches('0').len() > MAX_DIGITS {
        return Err(format!("\"{}\" has more than {MAX_DIGITS} significant digits.", short(text)));
    }
    // The power of ten of the last and of the first digit.
    let shift = power.saturating_sub(fraction.len() as i64);
    let first = shift.saturating_add(digits.len() as i64 - 1);
    if !(-MAX_EXPONENT..MAX_EXPONENT).contains(&first) {
        return Err(format!("\"{}\" is too large or too small. Numbers other than 0 must be from 1e-{MAX_EXPONENT} to below 1e{MAX_EXPONENT} in size.", short(text)));
    }
    let m = digits.parse::<BigInt>().map_err(|_| format!("\"{}\" is not a number.", short(text)))?;
    let scale = BigInt::from(10).pow(shift.unsigned_abs() as u32);
    Ok(if shift < 0 { Q::new(m, scale) } else { Q::from(m * scale) })
}

/// A number as `digits` significant digits, rounded half away from zero. Trailing
/// zeros are removed. The flag says that nothing was lost.
pub fn decimal(q: &Q, digits: usize) -> (String, bool) {
    if q.is_zero() {
        return ("0".into(), true);
    }
    let sign = if q.is_negative() { "-" } else { "" };
    if q.is_integer() {
        let all = q.numer().abs().to_string();
        if all.len() <= MAX_WHOLE_CHARS {
            return (format!("{sign}{all}"), true);
        }
    }
    let (s, exp, exact) = significant(q, digits);
    let text = if (0..MAX_WHOLE_CHARS as i64).contains(&exp) {
        let whole = exp as usize + 1;
        if s.len() <= whole {
            format!("{s}{}", "0".repeat(whole - s.len()))
        } else {
            format!("{}.{}", &s[..whole], &s[whole..])
        }
    } else if (-5..0).contains(&exp) {
        format!("0.{}{s}", "0".repeat((-exp - 1) as usize))
    } else if s.len() == 1 {
        format!("{s}e{exp}")
    } else {
        format!("{}.{}e{exp}", &s[..1], &s[1..])
    };
    (sign.to_string() + &text, exact)
}

/// The digits of |q|, which is not zero, and the power of ten of the first one.
fn significant(q: &Q, digits: usize) -> (String, i64, bool) {
    let (n, d) = (q.numer().abs(), q.denom());
    let ten = BigInt::from(10);
    let mut exp = ((n.bits() as f64 - d.bits() as f64) * std::f64::consts::LOG10_2).floor() as i64;
    let limit = ten.pow(digits as u32);
    loop {
        let shift = digits as i64 - 1 - exp;
        let scale = ten.pow(shift.unsigned_abs() as u32);
        let (num, den) = if shift >= 0 { (&n * scale, d.clone()) } else { (n.clone(), d * scale) };
        let (floor, rem) = num.div_rem(&den);
        if &floor * 10 < limit {
            exp -= 1;
        } else if floor >= limit {
            exp += 1;
        } else {
            let mut m = floor;
            if &rem * 2 >= den {
                m += 1;
            }
            if m == limit {
                m = BigInt::one();
                exp += 1;
            }
            return (m.to_string().trim_end_matches('0').to_string(), exp, rem.is_zero());
        }
    }
}
