//! Sums and products of fractions in lowest terms (Knuth, TAOCP volume 2, 4.5.1).
//!
//! num-rational reduces after the operation with a binary gcd, which is slow if one number is
//! long and the other short. Here common factors are removed first, from shorter numbers.
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Zero};

fn gcd(a: &BigInt, b: &BigInt) -> BigInt {
    let (long, short) = if a.bits() >= b.bits() { (a, b) } else { (b, a) };
    if short.is_zero() {
        return long.gcd(short);
    }
    (long % short).gcd(short)
}

pub fn add(a: &Q, b: &Q) -> Q {
    let shared = gcd(a.denom(), b.denom());
    if shared.is_one() {
        return Q::new_raw(a.numer() * b.denom() + b.numer() * a.denom(), a.denom() * b.denom());
    }
    let rest = a.denom() / &shared;
    let top = a.numer() * (b.denom() / &shared) + b.numer() * &rest;
    let common = gcd(&top, &shared);
    Q::new_raw(top / &common, rest * (b.denom() / common))
}

pub fn multiply(a: &Q, b: &Q) -> Q {
    let x = gcd(a.numer(), b.denom());
    let y = gcd(b.numer(), a.denom());
    Q::new_raw((a.numer() / &x) * (b.numer() / &y), (a.denom() / y) * (b.denom() / x))
}
