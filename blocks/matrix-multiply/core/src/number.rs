//! Numbers as typed, read exactly.
use crate::{MAX_DIGITS, MAX_EXPONENT};
use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::Zero;

/// Longest number that is accepted, counted as typed.
const MAX_ENTRY_CHARS: usize = 80;

/// The start of a text, for messages.
pub fn short(token: &str) -> String {
    let start: String = token.chars().take(30).collect();
    if start.len() < token.len() { start + "..." } else { start }
}

/// A matrix entry: a number or a fraction of two numbers, with an optional sign.
pub fn entry(token: &str) -> Result<Q, String> {
    let shown = short(token);
    let bad = || {
        let after = token.strip_prefix(['-', '+']).unwrap_or(token);
        let sum = after.strip_suffix(['+', '-']).is_none() && after.contains(['+', '-']) && !after.contains(|c: char| c.is_alphabetic());
        if sum {
            return format!("\"{shown}\" could be one sum or two entries. Put a space between entries, and work out sums first.");
        }
        let complex = after.strip_suffix(['i', 'j']).is_some_and(|r| r.is_empty() || r.ends_with(|c: char| c.is_ascii_digit()));
        if complex {
            return format!("\"{shown}\" looks like a complex number. Only real numbers are supported.");
        }
        format!("\"{shown}\" is not a number. Use numbers such as -6, 0.25, 1/3 or 2e-5, without letters or units.")
    };
    if token.chars().count() > MAX_ENTRY_CHARS {
        return Err(format!("\"{shown}\" is longer than {MAX_ENTRY_CHARS} characters."));
    }
    let (negative, rest) = match token.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, token.strip_prefix('+').unwrap_or(token)),
    };
    let mut parts = rest.split('/');
    let mut value = number(parts.next().unwrap_or(""))?.ok_or_else(bad)?;
    if let Some(d) = parts.next() {
        let (minus, d) = d.strip_prefix('-').map_or((false, d), |r| (true, r));
        let d = number(d)?.ok_or_else(bad)?;
        if d.is_zero() {
            return Err(format!("\"{shown}\" divides by zero."));
        }
        value /= if minus { -d } else { d };
    }
    if parts.next().is_some() {
        return Err(bad());
    }
    Ok(if negative { -value } else { value })
}

/// An unsigned decimal number, exactly. None if it is not one.
pub fn number(text: &str) -> Result<Option<Q>, String> {
    if text.len() > MAX_ENTRY_CHARS {
        return Err(format!("\"{}\" is longer than {MAX_ENTRY_CHARS} characters.", short(text)));
    }
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((m, e)) => (m, Some(e)),
        None => (text, None),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let plain = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !plain(whole) || !plain(fraction) || whole.len() + fraction.len() == 0 {
        return Ok(None);
    }
    let power = match exponent {
        None => 0,
        Some(e) => {
            let digits = e.strip_prefix(['+', '-']).unwrap_or(e);
            if digits.is_empty() || !plain(digits) {
                return Ok(None);
            }
            let size = digits.parse::<i64>().unwrap_or(i64::MAX);
            if e.starts_with('-') { -size } else { size }
        }
    };
    let joined = format!("{whole}{fraction}");
    let digits = joined.trim_start_matches('0');
    if digits.is_empty() {
        return Ok(Some(Q::zero()));
    }
    if digits.trim_end_matches('0').len() > MAX_DIGITS {
        return Err(format!("\"{}\" has more than {MAX_DIGITS} significant digits.", short(text)));
    }
    // The power of ten of the first digit.
    let shift = power.saturating_sub(fraction.len() as i64);
    let first = shift.saturating_add(digits.len() as i64 - 1);
    if !(-MAX_EXPONENT..MAX_EXPONENT).contains(&first) {
        return Err(format!("\"{}\" is too large or too small. Numbers other than 0 must be from 1e-{MAX_EXPONENT} to below 1e{MAX_EXPONENT} in size.", short(text)));
    }
    let m = digits.parse::<BigInt>().unwrap_or_default();
    let scale = BigInt::from(10).pow(shift.unsigned_abs() as u32);
    Ok(Some(if shift < 0 { Q::new(m, scale) } else { Q::from(m * scale) }))
}
