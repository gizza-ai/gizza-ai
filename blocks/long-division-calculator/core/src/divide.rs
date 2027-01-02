//! The arithmetic: school division on a list of digits.

use crate::{Num, MAX_PERIOD};
use num_bigint::BigUint;
use std::collections::HashMap;

/// One digit of the quotient, from the first one that is not 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The position of the digit of the dividend that was used last.
    pub at: usize,
    pub part: u128,
    pub digit: u8,
    pub product: u128,
    pub rest: u128,
}

pub struct Work {
    /// The dividend with the zeros that were added after the decimal point.
    pub digits: Vec<u8>,
    /// How many digits are before the decimal point, at least 1.
    pub point: usize,
    /// One digit for each digit of the dividend.
    pub quotient: Vec<u8>,
    pub steps: Vec<Step>,
    pub rest: u128,
}

impl Work {
    pub fn decimals(&self) -> usize {
        self.digits.len() - self.point
    }

    /// Where the quotient starts: at its first digit, or at the 0 before the decimal point.
    pub fn start(&self) -> usize {
        self.steps.first().map_or(self.point - 1, |s| s.at.min(self.point - 1))
    }

    pub fn quotient_text(&self) -> String {
        with_point(&self.quotient[self.start()..], self.decimals())
    }

    pub fn dividend_text(&self) -> String {
        with_point(&self.digits, self.decimals())
    }
}

/// `[1, 2, 5]` with 1 decimal is `12.5`. There must be more digits than decimals.
fn with_point(digits: &[u8], decimals: usize) -> String {
    let mut out = String::new();
    for (i, d) in digits.iter().enumerate() {
        if i + decimals == digits.len() && i > 0 {
            out.push('.');
        }
        out.push(char::from(b'0' + d));
    }
    out
}

/// Moves both decimal points until the divisor is a whole number. Gives the digits of the
/// dividend, how many are before its point, and the divisor. Signs are left out.
pub fn shift(dividend: &Num, divisor: &Num) -> (Vec<u8>, usize, u128) {
    let places = divisor.fraction.len();
    let by = format!("{}{}", divisor.whole, divisor.fraction).parse().unwrap_or(0);
    let mut digits: Vec<u8> = dividend.whole.bytes().chain(dividend.fraction.bytes()).map(|b| b - b'0').collect();
    let mut point = dividend.whole.len() + places;
    while digits.len() < point {
        digits.push(0);
    }
    while point > 1 && digits[0] == 0 {
        digits.remove(0);
        point -= 1;
    }
    (digits, point, by)
}

/// Long division with this many decimals in the quotient. `by` is not 0.
pub fn work(dividend: &[u8], point: usize, by: u128, decimals: usize) -> Work {
    let mut digits = dividend.to_vec();
    digits.resize(point + decimals, 0);
    let (mut quotient, mut steps, mut rest) = (Vec::new(), Vec::new(), 0u128);
    for (at, d) in digits.iter().enumerate() {
        let part = rest * 10 + u128::from(*d);
        let digit = part / by;
        rest = part % by;
        quotient.push(digit as u8);
        if digit != 0 || !steps.is_empty() {
            steps.push(Step { at, part, digit: digit as u8, product: digit * by, rest });
        }
    }
    Work { digits, point, quotient, steps, rest }
}

/// The quotient as a fraction in lowest terms. The dividend has `decimals` decimals.
pub fn fraction(digits: &[u8], decimals: usize, by: u128) -> (BigUint, BigUint) {
    let zero = BigUint::ZERO;
    let numerator = BigUint::from_radix_be(digits, 10).unwrap_or_default();
    let denominator = BigUint::from(10u8).pow(decimals as u32) * by;
    let (mut a, mut b) = (numerator.clone(), denominator.clone());
    while b != zero {
        (a, b) = (b.clone(), a % b);
    }
    (numerator / &a, denominator / a)
}

/// The decimals of a fraction in lowest terms.
pub struct Period {
    /// Decimals before the repeating part, or all of them if nothing repeats.
    pub before: usize,
    /// 0 if nothing repeats, `None` beyond [`MAX_PERIOD`].
    pub length: Option<u64>,
}

pub fn period(denominator: &BigUint) -> Period {
    let mut d = denominator.clone();
    let mut times = |prime: u8| {
        let mut n = 0;
        while (&d % prime) == BigUint::ZERO {
            d /= prime;
            n += 1;
        }
        n
    };
    let before = times(2).max(times(5));
    // Without 2 and 5 it divides the divisor, so it fits.
    let d = u128::try_from(d).unwrap_or(1);
    if d == 1 {
        return Period { before, length: Some(0) };
    }
    Period { before, length: order(d) }
}

/// The smallest n with 10^n = 1 modulo `d`, which is how often the remainders change before the
/// first one comes back. `d` has no factor 2 or 5 and is not 1.
///
/// Counting one by one is slow for billions, so this takes giant steps: n = i·m − j, where 10^j
/// is in a table of the first m powers. The first i, with the largest j, gives the smallest n.
fn order(d: u128) -> Option<u64> {
    let m = (MAX_PERIOD as f64).sqrt() as u64 + 1;
    let mut table = HashMap::with_capacity(m as usize);
    let mut power = 1 % d;
    for j in 0..m {
        table.insert(power, j);
        power = power * 10 % d;
    }
    // `power` is 10^m now.
    let multiply = |a: u128, b: u128| match a.checked_mul(b) {
        Some(product) => product % d,
        None => u128::try_from(BigUint::from(a) * b % d).unwrap_or(0),
    };
    let mut giant = power;
    for i in 1..=m {
        if let Some(j) = table.get(&giant) {
            return Some(i * m - j).filter(|n| *n <= MAX_PERIOD);
        }
        giant = multiply(giant, power);
    }
    None
}
