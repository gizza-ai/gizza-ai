//! Writes exact fractions as fractions, mixed numbers and decimals.
use crate::MAX_PERIOD;
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Decimals smaller than 1e-15 are written with an exponent.
const MAX_LEADING_ZEROS: i64 = 15;

pub fn fraction(q: &Q) -> String {
    if q.is_integer() {
        q.numer().to_string()
    } else {
        format!("{}/{}", q.numer(), q.denom())
    }
}

pub fn mixed(q: &Q) -> Option<String> {
    let (whole, rest) = q.numer().abs().div_rem(q.denom());
    if whole.is_zero() || rest.is_zero() {
        return None;
    }
    let sign = if q.is_negative() { "-" } else { "" };
    Some(format!("{sign}{whole} {rest}/{}", q.denom()))
}

fn ten_pow(n: i64) -> BigInt {
    BigInt::from(10).pow(n.max(0) as u32)
}

/// Decimal with `digits` significant digits, rounded half away from zero, and whether it is
/// exact. Whole digits are never rounded away.
pub fn decimal(q: &Q, digits: u32) -> (String, bool) {
    if q.is_integer() {
        return (q.numer().to_string(), true);
    }
    let sign = if q.is_negative() { "-" } else { "" };
    let (n, d) = (q.numer().abs(), q.denom());
    // Position of the first significant digit: 10^first <= n/d < 10^(first+1).
    let mut first = n.to_string().len() as i64 - d.to_string().len() as i64;
    let below = if first >= 0 { n < d * ten_pow(first) } else { &n * ten_pow(-first) < *d };
    if below {
        first -= 1;
    }
    let mut places = (i64::from(digits) - 1 - first).max(0);
    let (mut scaled, rest) = (&n * ten_pow(places)).div_rem(d);
    let exact = rest.is_zero();
    if BigInt::from(2) * rest >= *d {
        scaled += 1;
        // 0.996 becomes 1.0 with two digits, not 1.00.
        if places > 0 && scaled == ten_pow(i64::from(digits)) {
            scaled /= 10;
            places -= 1;
        }
    }
    let text = scaled.to_string();
    if first < -MAX_LEADING_ZEROS {
        // Rounding can carry into a new digit: 9.99e-20 becomes 1.0e-19.
        let exponent = text.len() as i64 - 1 - places;
        let (head, tail) = text.split_at(1);
        let tail = tail.trim_end_matches('0');
        let point = if tail.is_empty() { "" } else { "." };
        return (format!("{sign}{head}{point}{tail}e{exponent}"), exact);
    }
    let places = places as usize;
    let text = format!("{text:0>width$}", width = places + 1);
    let (whole, part) = text.split_at(text.len() - places);
    // A rounded decimal keeps its zeros: they are significant.
    let part = if exact { part.trim_end_matches('0') } else { part };
    let point = if part.is_empty() { "" } else { "." };
    (format!("{sign}{whole}{point}{part}"), exact)
}

/// "0.1(6)" for 1/6. None if the decimal ends or the digits after the point are too many.
pub fn repeating(q: &Q) -> Option<String> {
    let mut d = q.denom().clone();
    let mut lead = 0usize;
    let mut counts = [0usize; 2];
    for (count, p) in counts.iter_mut().zip([2, 5]) {
        let p = BigInt::from(p);
        while *count <= MAX_PERIOD && d.is_multiple_of(&p) {
            d /= &p;
            *count += 1;
        }
        lead = lead.max(*count);
    }
    if d.is_one() || lead > MAX_PERIOD {
        return None;
    }
    let mut r = BigInt::from(10) % &d;
    let mut period = 1;
    while !r.is_one() {
        if period == MAX_PERIOD {
            return None;
        }
        r = r * 10 % &d;
        period += 1;
    }
    let sign = if q.is_negative() { "-" } else { "" };
    let (whole, rest) = q.numer().abs().div_rem(q.denom());
    let digits = rest * ten_pow((lead + period) as i64) / q.denom();
    let digits = format!("{digits:0>width$}", digits = digits.to_string(), width = lead + period);
    let (head, tail) = digits.split_at(lead);
    Some(format!("{sign}{whole}.{head}({tail})"))
}
