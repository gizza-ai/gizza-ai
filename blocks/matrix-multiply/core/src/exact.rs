//! Products and powers with whole numbers over common denominators.
use crate::{MAX_EXACT_CHARS, MAX_POWER};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Numerator and positive denominator, not reduced.
pub type Fraction = (BigInt, BigInt);

/// Limit for the estimated work of a power, in products of 64-bit words.
const MAX_WORK: f64 = 6e7;

/// Whole numbers and the denominator that they share.
fn common<'a>(list: impl Iterator<Item = &'a Q> + Clone) -> (Vec<BigInt>, BigInt) {
    let d = list.clone().fold(BigInt::one(), |d, q| if q.denom().is_one() { d } else { d.lcm(q.denom()) });
    (list.map(|q| q.numer() * (&d / q.denom())).collect(), d)
}

fn dot<'a>(a: impl Iterator<Item = &'a BigInt>, b: impl Iterator<Item = &'a BigInt>) -> BigInt {
    let mut sum = BigInt::zero();
    for (x, y) in a.zip(b).filter(|(x, y)| !x.is_zero() && !y.is_zero()) {
        sum += x * y;
    }
    sum
}

/// The columns of `a` must equal the rows of `b`.
pub fn product(a: &[Vec<Q>], b: &[Vec<Q>]) -> Vec<Vec<Fraction>> {
    let rows: Vec<_> = a.iter().map(|r| common(r.iter())).collect();
    let columns: Vec<_> = (0..b[0].len()).map(|j| common(b.iter().map(move |r| &r[j]))).collect();
    let entry = |r: &(Vec<BigInt>, BigInt), c: &(Vec<BigInt>, BigInt)| (dot(r.0.iter(), c.0.iter()), &r.1 * &c.1);
    rows.iter().map(|r| columns.iter().map(|c| entry(r, c)).collect()).collect()
}

/// A square matrix to a power; 0 gives the identity matrix.
pub fn power(a: &[Vec<Q>], power: u32) -> Result<Vec<Vec<Fraction>>, String> {
    if power == 1 {
        return Ok(a.iter().map(|r| r.iter().map(|q| (q.numer().clone(), q.denom().clone())).collect()).collect());
    }
    let n = a.len();
    if power == 0 {
        return Ok((0..n).map(|i| (0..n).map(|j| (BigInt::from(u8::from(i == j)), BigInt::one())).collect()).collect());
    }
    let (list, d) = common(a.iter().flatten());
    let base: Vec<Vec<BigInt>> = list.chunks(n).map(<[BigInt]>::to_vec).collect();
    // No entry of the power has more bits than the largest row sum to that power.
    let largest = base.iter().map(|r| r.iter().map(Signed::abs).sum::<BigInt>().bits()).max().unwrap_or(0);
    let words = |power: u32| {
        let words = |bits: u64| bits as f64 * f64::from(power) / 64.0;
        (words(largest), if d.is_one() { 0.0 } else { words(d.bits()) })
    };
    let size = n as f64;
    let too_long = |power: u32| {
        let (top, bottom) = words(power);
        // Multiplications, then reducing each fraction.
        size.powi(3) * (30.0 + (top / 2.0 + 1.0).powi(2)) + size.powi(2) * 100.0 * bottom * (top + bottom) > MAX_WORK
    };
    if too_long(power) {
        let (top, bottom) = words(power);
        let highest = (2..power).rev().find(|p| !too_long(*p));
        let advice = highest.map_or("Use".into(), |p| format!("Use a power of at most {p}, or"));
        return Err(format!("This power of a {n} × {n} matrix takes too long, because its exact entries have up to about {} digits. {advice} entries with fewer digits.", ((top + bottom) * 64.0 * std::f64::consts::LOG10_2).ceil()));
    }
    let times = |x: &[Vec<BigInt>], y: &[Vec<BigInt>]| -> Vec<Vec<BigInt>> {
        x.iter().map(|r| (0..n).map(|j| dot(r.iter(), y.iter().map(|s| &s[j]))).collect()).collect()
    };
    debug_assert!(power <= MAX_POWER);
    let mut result = base.clone();
    for bit in (0..power.ilog2()).rev() {
        result = times(&result, &result);
        if power >> bit & 1 == 1 {
            result = times(&result, &base);
        }
    }
    let d = d.pow(power);
    Ok(result.into_iter().map(|r| r.into_iter().map(|v| (v, d.clone())).collect()).collect())
}

/// The reduced fraction as text, or None if it is too long.
pub fn reduced((n, d): &Fraction) -> Option<String> {
    let text = if d.is_one() { n.to_string() } else { Q::new(n.clone(), d.clone()).to_string() };
    Some(text).filter(|t| t.len() <= MAX_EXACT_CHARS)
}
