//! Exact fractions as text for people.
use gizza_ai_number_text::group;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};

/// A number as it is shown. The text has no thousands separators.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub text: String,
    /// False if digits were left out.
    pub exact: bool,
}

impl Shown {
    /// With thousands separators.
    pub fn grouped(&self) -> String {
        group(&self.text)
    }
}

fn pow10(n: usize) -> BigInt {
    num_traits::pow(BigInt::from(10), n)
}

/// Halves go away from zero.
fn round(v: &BigRational, decimals: usize) -> Shown {
    let scaled = v * BigRational::from(pow10(decimals));
    let rounded = scaled.round().to_integer();
    let exact = scaled.is_integer();
    let digits = format!("{:0>width$}", rounded.abs().to_string(), width = decimals + 1);
    let (whole, fraction) = digits.split_at(digits.len() - decimals);
    let sign = if rounded.is_negative() { "-" } else { "" };
    let point = if decimals == 0 { "" } else { "." };
    Shown { text: format!("{sign}{whole}{point}{fraction}"), exact }
}

/// How many decimals keep two digits of a small number: 0.00123 needs 4. At least `least`.
fn enough(v: &BigRational, least: usize) -> usize {
    let mut decimals = least;
    if !v.is_zero() {
        let limit = BigRational::from(BigInt::from(10));
        while decimals < 60 && !(v * BigRational::from(pow10(decimals))).is_integer() && (v * BigRational::from(pow10(decimals))).abs() < limit {
            decimals += 1;
        }
    }
    decimals
}

/// Money. With `keep_small`, 0.0123 does not become 0.01.
pub fn amount(v: &BigRational, decimals: usize, keep_small: bool) -> Shown {
    round(v, if keep_small { enough(v, decimals) } else { decimals })
}

/// A share such as 2/5 as "40", in percent without the sign. Zeros at the end are left out.
/// 99.9999% does not become 100%, because that would mean something else.
pub fn percent(share: &BigRational, decimals: usize) -> Shown {
    let v = share * BigRational::from(BigInt::from(100));
    let hundred = BigRational::from(BigInt::from(100));
    let gap = if share.is_one() { BigRational::zero() } else { &hundred - v.abs() };
    let near = gap.abs() < BigRational::one();
    let decimals = enough(&v, if near { enough(&gap, decimals) } else { decimals });
    let mut shown = round(&v, decimals);
    if shown.text.contains('.') {
        shown.text = shown.text.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    shown
}
