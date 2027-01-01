//! Numbers: exact fractions times a power of pi while possible, otherwise a `Ball` with 2560 bits
//! that knows how far rounding can have moved it. Every conversion factor is a fraction, so the
//! usual sums have no rounding at all.
use crate::ball::{Ball, RANGE};
use num_bigint::{BigInt, BigUint, Sign};
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Pow, Signed, ToPrimitive, Zero};

/// Fractions with more bits than this in the numerator or denominator continue as a `Ball`.
const MAX_BITS: u64 = 4096;
const MAX_PI: i32 = 30;
/// Digits shown when no number of digits was asked for.
pub const AUTO_DIGITS: u32 = 12;
pub const MAX_DIGITS: u32 = 30;
/// Whole numbers with up to this many digits are shown in full.
const FULL_INTEGER: i64 = 21;

#[derive(Clone, Debug)]
pub enum Num {
    /// q * pi^k
    Exact(BigRational, i32),
    Approx(Ball),
}

fn pi_power(k: i32) -> BigRational {
    // 60 decimals of pi.
    let digits: BigInt = "3141592653589793238462643383279502884197169399375105820974944".parse().unwrap_or_default();
    let pi = BigRational::new(digits, Pow::pow(BigInt::from(10), 60u32));
    Pow::pow(pi, k)
}

impl Num {
    pub fn int(n: i64) -> Num {
        Num::Exact(BigRational::from_integer(n.into()), 0)
    }

    pub fn pi() -> Num {
        Num::Exact(BigRational::one(), 1)
    }

    /// Unsigned decimal text without separators, such as "12.5e-3".
    pub fn parse(text: &str) -> Result<Num, String> {
        let (mantissa, exponent) = match text.split_once(['e', 'E']) {
            Some((m, e)) => (m, e.parse::<i64>().ok().filter(|e| e.abs() <= 1000).ok_or(RANGE)?),
            None => (text, 0),
        };
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let digits: BigInt = format!("0{whole}{fraction}").parse().map_err(|_| format!("“{text}” is not a number"))?;
        let shift = exponent - fraction.len() as i64;
        let power: BigInt = Pow::pow(BigInt::from(10), shift.unsigned_abs());
        let q = if shift < 0 { BigRational::new(digits, power) } else { BigRational::from_integer(digits * power) };
        Num::settle(q, 0)
    }

    fn settle(q: BigRational, k: i32) -> Result<Num, String> {
        if q.is_zero() {
            return Ok(Num::Exact(q, 0));
        }
        if q.numer().bits() <= MAX_BITS && q.denom().bits() <= MAX_BITS && k.abs() <= MAX_PI {
            return Ok(Num::Exact(q, k));
        }
        Num::Exact(q, k).ball().map(Num::Approx)
    }

    fn ball(&self) -> Result<Ball, String> {
        let (q, k) = match self {
            Num::Approx(ball) => return Ok(ball.clone()),
            Num::Exact(q, k) => (q, *k),
        };
        let mut ball = Ball::from_fraction(q)?;
        if k != 0 {
            let pi = if k < 0 { Ball::pi()?.inverse()? } else { Ball::pi()? };
            for _ in 0..k.abs() {
                ball = ball.mul(&pi)?;
            }
        }
        Ok(ball)
    }

    /// A rounded result counts as 0 if it is certain to be below the smallest number, 1e-308.
    pub fn is_zero(&self) -> bool {
        match self {
            Num::Exact(q, _) => q.is_zero(),
            Num::Approx(ball) => ball.is_zero(),
        }
    }

    /// 0 as far as can be told, but not by an exact calculation.
    pub fn is_rounded_zero(&self) -> bool {
        matches!(self, Num::Approx(ball) if ball.is_zero())
    }

    pub fn is_negative(&self) -> bool {
        match self {
            Num::Exact(q, _) => q.is_negative(),
            Num::Approx(ball) => ball.is_negative(),
        }
    }

    pub fn neg(&self) -> Num {
        match self {
            Num::Exact(q, k) => Num::Exact(-q, *k),
            Num::Approx(ball) => Num::Approx(ball.neg()),
        }
    }

    pub fn abs(&self) -> Num {
        if self.is_negative() { self.neg() } else { self.clone() }
    }

    pub fn add(&self, other: &Num) -> Result<Num, String> {
        match (self, other) {
            (a, Num::Exact(q, _)) if q.is_zero() => Ok(a.clone()),
            (Num::Exact(q, _), b) if q.is_zero() => Ok(b.clone()),
            (Num::Exact(a, j), Num::Exact(b, k)) if j == k => Num::settle(a + b, *j),
            _ => self.ball()?.add(&other.ball()?).map(Num::Approx),
        }
    }

    pub fn sub(&self, other: &Num) -> Result<Num, String> {
        self.add(&other.neg())
    }

    pub fn mul(&self, other: &Num) -> Result<Num, String> {
        match (self, other) {
            (Num::Exact(a, j), Num::Exact(b, k)) => Num::settle(a * b, j + k),
            (Num::Exact(q, _), _) | (_, Num::Exact(q, _)) if q.is_zero() => Ok(Num::int(0)),
            _ => self.ball()?.mul(&other.ball()?).map(Num::Approx),
        }
    }

    pub fn inverse(&self) -> Result<Num, String> {
        if self.is_zero() {
            return Err("division by 0".into());
        }
        match self {
            Num::Exact(q, k) => Num::settle(q.recip(), -k),
            Num::Approx(ball) => ball.inverse().map(Num::Approx),
        }
    }

    pub fn div(&self, other: &Num) -> Result<Num, String> {
        self.mul(&other.inverse()?)
    }

    /// The value as a fraction if it is one.
    pub fn fraction(&self) -> Option<&BigRational> {
        match self {
            Num::Exact(q, 0) => Some(q),
            _ => None,
        }
    }

    /// self^(n/d) for a reduced fraction with d > 0.
    pub fn power(&self, n: i64, d: i64) -> Result<Num, String> {
        if n == 0 {
            return if self.is_zero() { Err("0^0 has no value".into()) } else { Ok(Num::int(1)) };
        }
        if n < 0 {
            return self.inverse()?.power(-n, d);
        }
        if self.is_zero() {
            return Ok(Num::int(0));
        }
        if self.is_negative() && d.is_even() {
            return Err("an even root of a negative value has no real result".into());
        }
        if self.is_negative() {
            let size = self.neg().power(n, d)?;
            return Ok(if n.is_odd() { size.neg() } else { size });
        }
        if let Num::Exact(q, k) = self {
            if let Some((q, k)) = exact_root(q, *k, d) {
                let bits = q.numer().bits().max(q.denom().bits()) as i64;
                if q.is_one() && k == 0 {
                    return Ok(Num::int(1));
                }
                if bits.saturating_mul(n) <= MAX_BITS as i64 && i64::from(k.abs()).saturating_mul(n) <= i64::from(MAX_PI) {
                    return Num::settle(Pow::pow(q, n as i32), k * n as i32);
                }
            }
        }
        self.power_real(&Num::ratio(n, d, 0))
    }

    /// self^e for an exponent that is not a simple fraction.
    pub fn power_real(&self, e: &Num) -> Result<Num, String> {
        if self.is_zero() || self.is_negative() {
            return Err("only a positive number can have a power that is not a simple fraction".into());
        }
        self.ln()?.mul(e)?.exp()
    }

    /// q if the value is q * pi.
    pub fn times_pi(&self) -> Option<&BigRational> {
        match self {
            Num::Exact(q, 1) => Some(q),
            _ => None,
        }
    }

    pub fn exact_pi(q: BigRational) -> Num {
        Num::Exact(q, 1)
    }

    /// n/d * pi^k
    pub fn ratio(n: i64, d: i64, k: i32) -> Num {
        Num::Exact(BigRational::new(n.into(), d.into()), k)
    }

    pub fn exp(&self) -> Result<Num, String> {
        if self.fraction().is_some_and(Zero::is_zero) {
            return Ok(Num::int(1));
        }
        self.ball()?.exp().map(Num::Approx)
    }

    /// For a value above 0, as in the next one.
    pub fn ln(&self) -> Result<Num, String> {
        if self.fraction().is_some_and(One::is_one) {
            return Ok(Num::int(0));
        }
        self.ball()?.ln().map(Num::Approx)
    }

    pub fn log10(&self) -> Result<Num, String> {
        self.ln()?.div(&Num::Approx(Ball::ln10()?))
    }

    pub fn sin(&self) -> Result<Num, String> {
        self.ball()?.sin().map(Num::Approx)
    }

    pub fn cos(&self) -> Result<Num, String> {
        self.ball()?.cos().map(Num::Approx)
    }

    pub fn atan(&self) -> Result<Num, String> {
        self.ball()?.atan().map(Num::Approx)
    }

    pub fn asin(&self) -> Result<Num, String> {
        self.ball()?.asin().map(Num::Approx)
    }

    /// None outside the range of f64.
    pub fn to_f64(&self) -> Option<f64> {
        let (q, _) = self.rational();
        q.to_f64().filter(|v| v.is_normal() || q.is_zero())
    }

    /// The value as a plain fraction, and the number of digits that mean something.
    fn rational(&self) -> (BigRational, u32) {
        match self {
            Num::Exact(q, 0) => (q.clone(), MAX_DIGITS),
            Num::Exact(q, k) => (q * pi_power(*k), MAX_DIGITS),
            Num::Approx(ball) => (ball.middle(), ball.digits().clamp(1, MAX_DIGITS)),
        }
    }

    /// The value as text, and whether that text is the exact value.
    pub fn show(&self, digits: Option<u32>) -> (String, bool) {
        let (q, good) = self.rational();
        let known = matches!(self, Num::Exact(_, 0));
        if q.is_zero() {
            return ("0".into(), known);
        }
        let magnitude = magnitude(&q);
        let whole = known && q.is_integer() && magnitude < FULL_INTEGER;
        let wanted = match digits {
            Some(d) => i64::from(d.min(good)),
            None if whole => FULL_INTEGER,
            // A number that is written out is not rounded to tens or hundreds.
            None if magnitude < 15 => i64::from(AUTO_DIGITS).max(magnitude + 1).min(good.into()),
            None => i64::from(AUTO_DIGITS.min(good)),
        };
        let (text, same) = decimal(&q, magnitude, wanted, digits.is_none() && whole);
        (text, same && known)
    }

    /// The value rounded as `show` rounds it.
    pub fn rounded(&self, digits: Option<u32>) -> Num {
        let (text, _) = self.show(digits);
        let size = Num::parse(text.trim_start_matches('-')).unwrap_or_else(|_| self.clone());
        if text.starts_with('-') { size.neg() } else { size }
    }

    /// The whole part, rounded towards 0. Values within rounding of a whole number count as it.
    pub fn whole_part(&self) -> Result<Num, String> {
        Ok(Num::Exact(
            match self {
                Num::Exact(q, 0) => q.trunc(),
                _ => BigRational::from_integer(self.ball()?.whole_part()),
            },
            0,
        ))
    }
}

/// The d-th root of q * pi^k if it is a fraction times a power of pi.
fn exact_root(q: &BigRational, k: i32, d: i64) -> Option<(BigRational, i32)> {
    if d == 1 {
        return Some((q.clone(), k));
    }
    if d > 4096 || i64::from(k) % d != 0 || q.is_negative() {
        return None;
    }
    let root = |n: &BigUint| {
        let r = n.nth_root(d as u32);
        (Pow::pow(&r, d as u32) == *n).then(|| BigInt::from_biguint(Sign::Plus, r))
    };
    let (n, m) = (root(q.numer().magnitude())?, root(q.denom().magnitude())?);
    Some((BigRational::new(n, m), (i64::from(k) / d) as i32))
}

fn ten(power: i64) -> BigRational {
    Pow::pow(BigRational::from_integer(10.into()), power as i32)
}

/// floor(log10(|q|)) for q != 0.
fn magnitude(q: &BigRational) -> i64 {
    let size = q.abs();
    let mut e = ((size.numer().bits() as f64 - size.denom().bits() as f64) * std::f64::consts::LOG10_2).floor() as i64;
    while size < ten(e) {
        e -= 1;
    }
    while size >= ten(e + 1) {
        e += 1;
    }
    e
}

/// q with `digits` significant digits, rounded half away from 0, and whether nothing was cut off.
fn decimal(q: &BigRational, mut e: i64, digits: i64, full: bool) -> (String, bool) {
    let scaled = q.abs() * ten(digits - 1 - e);
    let rounded = scaled.round();
    let same = rounded == scaled;
    let mut text = rounded.to_integer().to_string();
    if text.len() as i64 > digits {
        e += 1;
    }
    text.truncate(text.trim_end_matches('0').len().max(1));
    let sign = if q.is_negative() { "-" } else { "" };
    let body = if (0..15).contains(&e) || full {
        let whole = e as usize + 1;
        if text.len() <= whole {
            format!("{text}{}", "0".repeat(whole - text.len()))
        } else {
            let (a, b) = text.split_at(whole);
            format!("{a}.{b}")
        }
    } else if (-6..0).contains(&e) {
        format!("0.{}{text}", "0".repeat((-e - 1) as usize))
    } else {
        let (a, b) = text.split_at(1);
        if b.is_empty() { format!("{a}e{e}") } else { format!("{a}.{b}e{e}") }
    };
    (format!("{sign}{body}"), same)
}
