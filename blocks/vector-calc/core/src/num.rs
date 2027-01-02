//! Exact numbers (fractions and square roots of fractions) and how they are shown.
use num_bigint::BigInt;
use num_integer::{Integer, Roots};
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::cell::RefCell;

pub type Rat = BigRational;

/// Shown digits of a rounded value.
const ROUNDED: usize = 10;
/// A decimal with more digits than this is rounded.
const EXACT_DECIMAL: usize = 15;
/// A whole number with more digits than this is rounded.
const EXACT_WHOLE: usize = 30;
/// A longer exact form is left out.
const EXACT_TEXT: usize = 40;

/// Every result is a fraction, or plus or minus the square root of one.
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Rat(Rat),
    Root { negative: bool, square: Rat },
}

/// `decimal`: all inputs were written as decimals, so 3.75 is shown and not 15/4 = 3.75.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub decimal: bool,
}

/// sign(`sign`) × √`square`, as a fraction if the root comes out.
pub fn root(sign: &Rat, square: Rat) -> Val {
    if let (Some(n), Some(d)) = (whole_root(square.numer()), whole_root(square.denom())) {
        let r = Rat::new(n, d);
        return Val::Rat(if sign.is_negative() { -r } else { r });
    }
    Val::Root { negative: sign.is_negative(), square }
}

fn whole_root(n: &BigInt) -> Option<BigInt> {
    let r = n.sqrt();
    (&r * &r == *n).then_some(r)
}

impl Val {
    pub fn to_f64(&self) -> f64 {
        match self {
            Val::Rat(q) => to_f64(q),
            Val::Root { negative, square } => to_f64(square).sqrt() * if *negative { -1.0 } else { 1.0 },
        }
    }

    pub fn exact(&self, style: Style) -> Option<String> {
        match self {
            Val::Rat(q) => exact(q, style),
            Val::Root { negative, square } => radical(square).map(|r| if *negative { format!("-{r}") } else { r }),
        }
    }

    /// The decimal text, and whether it is the exact value.
    pub fn decimal(&self) -> (String, bool) {
        match self {
            Val::Rat(q) => match short_decimal(q) {
                Some(t) => (t, true),
                None => (rounded(to_f64(q)), false),
            },
            Val::Root { .. } => (rounded(self.to_f64()), false),
        }
    }

    /// `= 32`, `= 5/2 = 2.5`, `= √54 = 3√6 ≈ 7.348469228` or `≈ 1.2e40`.
    pub fn tail(&self, style: Style) -> String {
        let (decimal, same) = self.decimal();
        let sign = if same { '=' } else { '≈' };
        let Some(exact) = self.exact(style) else { return format!("{sign} {decimal}") };
        if exact == decimal {
            return format!("= {exact}");
        }
        if let Val::Root { negative, square } = self {
            let raw = format!("{}√{}", if *negative { "-" } else { "" }, square.numer());
            if square.is_integer() && raw != exact {
                return format!("= {raw} = {exact} {sign} {decimal}");
            }
        }
        format!("= {exact} {sign} {decimal}")
    }
}

/// Nearest `f64`; the limits on the input keep every result far inside its range.
pub fn to_f64(q: &Rat) -> f64 {
    q.to_f64().unwrap_or(f64::NAN)
}

/// Exact text of a fraction, if that is short.
pub fn exact(q: &Rat, style: Style) -> Option<String> {
    if q.is_integer() || style.decimal {
        if let Some(t) = short_decimal(q) {
            return Some(t);
        }
    }
    let (n, d) = (q.numer().abs().to_string(), q.denom().to_string());
    if !q.is_integer() && n.len() <= EXACT_DECIMAL && d.len() <= EXACT_DECIMAL {
        return Some(q.to_string());
    }
    short_decimal(q)
}

fn short_decimal(q: &Rat) -> Option<String> {
    let max = if q.is_integer() { EXACT_WHOLE } else { EXACT_DECIMAL };
    finite_decimal(q, max)
}

/// The value as a decimal, if it ends and has at most `max` digits.
pub fn finite_decimal(q: &Rat, max: usize) -> Option<String> {
    if q.is_zero() {
        return Some("0".into());
    }
    // How many times 2 and 5 divide the denominator; anything else never ends.
    let mut rest = q.denom().clone();
    let mut places = 0usize;
    for p in [2u8, 5] {
        let (p, mut count) = (BigInt::from(p), 0usize);
        loop {
            let (next, r) = rest.div_rem(&p);
            if !r.is_zero() {
                break;
            }
            rest = next;
            count += 1;
        }
        places = places.max(count);
    }
    if !rest.is_one() {
        return None;
    }
    let scaled = (q.numer() * BigInt::from(10u8).pow(places as u32) / q.denom()).abs().to_string();
    let digits = scaled.trim_end_matches('0');
    (digits.len() <= max).then(|| layout(q.is_negative(), digits, scaled.len() as i32 - places as i32, EXACT_DECIMAL))
}

/// Ten digits, without zeros at the end.
pub fn rounded(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return if v == 0.0 { "0".into() } else { v.to_string() };
    }
    let text = format!("{:.*e}", ROUNDED - 1, v.abs());
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let digits = mantissa.replace('.', "");
    layout(v < 0.0, digits.trim_end_matches('0'), exponent.parse::<i32>().unwrap_or(0) + 1, ROUNDED)
}

/// The number 0.`digits` × 10^`point`, with an exponent if it is very small or has more than
/// `largest` digits before the point. Rounded numbers then show no zeros that are not known.
fn layout(negative: bool, digits: &str, point: i32, largest: usize) -> String {
    let sign = if negative { "-" } else { "" };
    let n = digits.len() as i32;
    if point < -5 || (point > largest as i32 && (point > n + 3 || largest == ROUNDED)) {
        let (first, rest) = digits.split_at(1);
        let dot = if rest.is_empty() { "" } else { "." };
        return format!("{sign}{first}{dot}{rest}e{}", point - 1);
    }
    if point <= 0 {
        format!("{sign}0.{}{digits}", "0".repeat(-point as usize))
    } else if point >= n {
        format!("{sign}{digits}{}", "0".repeat((point - n) as usize))
    } else {
        let (w, f) = digits.split_at(point as usize);
        format!("{sign}{w}.{f}")
    }
}

/// √(p/q) as `√14`, `3√6` or `3√14/14`. None if it gets long.
fn radical(square: &Rat) -> Option<String> {
    let (s, r) = square_part(square.numer())?;
    let (t, u) = square_part(square.denom())?;
    let outside = Rat::new(s, t * &u);
    let front = if outside.numer().is_one() { String::new() } else { outside.numer().to_string() };
    let below = if outside.denom().is_one() { String::new() } else { format!("/{}", outside.denom()) };
    let text = format!("{front}√{}{below}", r * u);
    (text.chars().count() <= EXACT_TEXT).then_some(text)
}

thread_local! {
    /// The same few sums of squares come back in many results of one calculation.
    static KNOWN: RefCell<Vec<(u128, u128, u128)>> = const { RefCell::new(Vec::new()) };
}

/// n = s² × r: takes out every square of a prime up to 20,000, and a square that is left.
fn square_part(n: &BigInt) -> Option<(BigInt, BigInt)> {
    if let Some(s) = whole_root(n) {
        return Some((s, BigInt::one()));
    }
    let n = n.to_u128().filter(|n| *n < 10u128.pow(36))?;
    let found = KNOWN.with_borrow(|k| k.iter().find(|k| k.0 == n).map(|k| (k.1, k.2)));
    let (s, r) = found.unwrap_or_else(|| {
        let (s, r) = take_squares(n);
        KNOWN.with_borrow_mut(|k| {
            if k.len() >= 64 {
                k.clear();
            }
            k.push((n, s, r));
        });
        (s, r)
    });
    Some((BigInt::from(s), BigInt::from(r)))
}

fn take_squares(mut rest: u128) -> (u128, u128) {
    let (mut s, mut r) = (1u128, 1u128);
    let mut p = 2u64;
    while p <= 20_000 && u128::from(p * p) <= rest {
        // 64-bit division is much faster.
        let divides = |rest: u128| match u64::try_from(rest) {
            Ok(small) => small % p == 0,
            Err(_) => rest % u128::from(p) == 0,
        };
        let mut odd = false;
        while divides(rest) {
            rest /= u128::from(p);
            odd = !odd;
            if !odd {
                s *= u128::from(p);
            }
        }
        if odd {
            r *= u128::from(p);
        }
        // 2, 3, 5, then the numbers that neither 2 nor 3 divides
        p += match p {
            2 => 1,
            3 => 2,
            _ if p % 6 == 5 => 2,
            _ => 4,
        };
    }
    let w = rest.sqrt();
    if w * w == rest { (s * w, r) } else { (s, r * rest) }
}
