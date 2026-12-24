//! Splits a u128 into primes: trial division, perfect powers, Pollard's rho for small
//! factors, then Lenstra's elliptic curve method. The constants were tuned on products of
//! two random primes of 28 to 64 bits; two of 64 bits are the hardest numbers below 2^128.
//!
//! Rho and ECM both find a factor as gcd(x, n) for some x. When every prime of n divides x
//! at the same moment that gcd is n itself, which says nothing. That is not bad luck to be
//! reported as failure: rho then starts over with another polynomial, and a curve goes back
//! over its work one prime at a time to find the step at which only some primes divide x.
use crate::modular::{gcd, Modulus};
use crate::prime::is_prime;

/// Every prime below this is tried as a divisor, so every n below its square, 2^32, is
/// factored by trial division alone. Each try is a few u64 operations.
const TRIAL_LIMIT: u32 = 1 << 16;
const RHO_STEPS: u32 = 1 << 14;
/// Polynomials x² + c for rho. Another one is only tried when the last one found all
/// primes of n at once, which happens to about one in a hundred products of two primes.
const RHO_POLYNOMIALS: u128 = 20;
/// Curves as (count, first-stage bound B1, giant steps of the second stage), cheap ones
/// first, as GMP-ECM recommends. A 64-bit factor takes about 40 curves at B1 = 11000;
/// the last count only makes sure that no input can run forever. B1 must be at least
/// 2 · WHEEL.
const SCHEDULE: [(u64, usize, usize); 3] = [(2, 500, 50), (6, 3000, 300), (1000, 11_000, 1200)];

/// What was found when the work limit was reached: the primes so far, with exponents, and
/// the product of the composite parts that could not be split.
#[derive(Debug, PartialEq)]
pub struct Unfinished {
    pub found: Vec<(u128, u32)>,
    pub rest: u128,
}

/// How much work `split` may do. Tests lower it to reach the limit on purpose.
#[derive(Clone, Copy)]
pub struct Limits {
    pub rho_steps: u32,
    pub schedule: &'static [(u64, usize, usize)],
}

pub const LIMITS: Limits = Limits { rho_steps: RHO_STEPS, schedule: &SCHEDULE };

/// Prime factors with exponents, smallest prime first; empty for 1. `n` must not be 0.
pub fn factor(n: u128) -> Result<Vec<(u128, u32)>, Unfinished> {
    factor_within(n, LIMITS)
}

pub fn factor_within(mut n: u128, limits: Limits) -> Result<Vec<(u128, u32)>, Unfinished> {
    let mut primes = Vec::new();
    for p in primes_up_to(TRIAL_LIMIT as usize) {
        let p = p as u128;
        if p * p > n {
            break;
        }
        // n mod p from the two 64-bit halves: 2^64 ≡ (2^64 - p) mod p, and every product
        // stays below 2^34. A u128 remainder is a slow library call in wasm.
        let small = p as u64;
        let wrap = (u64::MAX - small + 1) % small;
        while ((n >> 64) as u64 % small * wrap + n as u64 % small) % small == 0 {
            primes.push(p);
            n /= p;
        }
    }
    let mut open = vec![n];
    let mut rest = 1;
    while let Some(n) = open.pop() {
        if n == 1 {
            continue;
        }
        if is_prime(n) {
            primes.push(n);
            continue;
        }
        if let Some((root, k)) = perfect_power(n) {
            open.extend(std::iter::repeat(root).take(k as usize));
            continue;
        }
        match split(n, limits) {
            Some(divisor) => open.extend([divisor, n / divisor]),
            None => rest *= n,
        }
    }
    let powers = powers(primes);
    if rest == 1 {
        Ok(powers)
    } else {
        Err(Unfinished { found: powers, rest })
    }
}

fn powers(mut primes: Vec<u128>) -> Vec<(u128, u32)> {
    primes.sort_unstable();
    let mut powers: Vec<(u128, u32)> = Vec::new();
    for p in primes {
        match powers.last_mut() {
            Some((last, exponent)) if *last == p => *exponent += 1,
            _ => powers.push((p, 1)),
        }
    }
    powers
}

/// n = root^k with k > 1, for n without prime factors below TRIAL_LIMIT, so that k is
/// at most 7. Curves find a factor of a square no faster than one of a product.
fn perfect_power(n: u128) -> Option<(u128, u32)> {
    (2..=7).rev().find_map(|k| {
        let r = root(n, k);
        (r.checked_pow(k) == Some(n)).then_some((r, k))
    })
}

/// The largest r with r^k <= n. The f64 estimate has 53 good bits; a binary search
/// around it settles the rest.
fn root(n: u128, k: u32) -> u128 {
    let guess = (n as f64).powf(1.0 / f64::from(k));
    let (mut low, mut high) = ((guess * (1.0 - 1e-9)) as u128, (guess * (1.0 + 1e-9)) as u128 + 2);
    // Invariant: low^k <= n < high^k.
    while high - low > 1 {
        let middle = low + (high - low) / 2;
        match middle.checked_pow(k) {
            Some(p) if p <= n => low = middle,
            _ => high = middle,
        }
    }
    low
}

#[cfg(test)]
#[test]
fn roots() {
    for k in 2..=12 {
        for r in [3u128, 1001, 65_537, 18_446_744_073_709_551_557, u64::MAX.into()] {
            let Some(n) = r.checked_pow(k) else { continue };
            assert_eq!(root(n, k), r);
            assert_eq!(root(n - 1, k), r - 1);
            assert_eq!(root(n.saturating_add(1), k), r);
        }
        let r = root(u128::MAX, k);
        assert!(r.checked_pow(k).is_some() && (r + 1).checked_pow(k).is_none());
    }
}

/// A divisor of the odd composite n, other than 1 and n.
fn split(n: u128, limits: Limits) -> Option<u128> {
    let m = Modulus::new(n);
    for c in 1..=RHO_POLYNOMIALS {
        match rho(&m, c, limits.rho_steps) {
            Rho::Found(d) => return Some(d),
            Rho::AllAtOnce => continue,
            Rho::TooLong => break,
        }
    }
    let mut sigma = 6;
    for &(count, b1, giant_steps) in limits.schedule {
        let primes = primes_up_to(b1);
        for _ in 0..count {
            if let Some(d) = curve(&m, &primes, b1, giant_steps, sigma) {
                return Some(d);
            }
            sigma += 1;
        }
    }
    None
}

fn proper(n: u128, d: u128) -> Option<u128> {
    (d != 1 && d != n).then_some(d)
}

#[derive(Debug, PartialEq)]
enum Rho {
    Found(u128),
    /// Every prime of n turned up in the same step, so the gcd was n.
    AllAtOnce,
    /// No prime turned up within the step limit.
    TooLong,
}

/// Pollard's rho with Brent's cycle search on x² + c, taking the gcd once per 128 steps.
fn rho(m: &Modulus, c: u128, steps: u32) -> Rho {
    const BATCH: u32 = 128;
    let c = m.enter(c);
    let step = |x: u128| m.add(m.mul(x, x), c);
    let mut y = m.enter(2);
    let mut length = 1;
    while length <= steps {
        let x = y;
        for _ in 0..length {
            y = step(y);
        }
        let mut done = 0;
        while done < length {
            let start = y;
            let mut product = m.one;
            let batch = BATCH.min(length - done);
            for _ in 0..batch {
                y = step(y);
                product = m.mul(product, m.sub(x, y));
            }
            if gcd(product, m.n) != 1 {
                // Repeat the batch one step at a time to separate the factors.
                y = start;
                for _ in 0..batch {
                    y = step(y);
                    let d = gcd(m.sub(x, y), m.n);
                    if d != 1 {
                        return proper(m.n, d).map_or(Rho::AllAtOnce, Rho::Found);
                    }
                }
            }
            done += batch;
        }
        length *= 2;
    }
    Rho::TooLong
}

fn primes_up_to(limit: usize) -> Vec<usize> {
    let mut composite = vec![false; limit + 1];
    let mut primes = Vec::new();
    for i in 2..=limit {
        if !composite[i] {
            primes.push(i);
            (i * i..=limit).step_by(i).for_each(|j| composite[j] = true);
        }
    }
    primes
}

/// A point on a Montgomery curve, as X : Z.
type Point = (u128, u128);

struct Curve<'a> {
    m: &'a Modulus,
    /// (A + 2)/4
    a24: u128,
}

impl Curve<'_> {
    fn double(&self, p: Point) -> Point {
        let m = self.m;
        let (sum, difference) = (m.add(p.0, p.1), m.sub(p.0, p.1));
        let (sum, difference) = (m.mul(sum, sum), m.mul(difference, difference));
        let t = m.sub(sum, difference);
        (m.mul(sum, difference), m.mul(t, m.add(difference, m.mul(self.a24, t))))
    }

    /// p + q, given p - q.
    fn add(&self, p: Point, q: Point, minus: Point) -> Point {
        let m = self.m;
        let a = m.mul(m.sub(p.0, p.1), m.add(q.0, q.1));
        let b = m.mul(m.add(p.0, p.1), m.sub(q.0, q.1));
        let (sum, difference) = (m.add(a, b), m.sub(a, b));
        (m.mul(minus.1, m.mul(sum, sum)), m.mul(minus.0, m.mul(difference, difference)))
    }

    fn times(&self, k: usize, p: Point) -> Point {
        if k == 1 {
            return p;
        }
        let (mut low, mut high) = (p, self.double(p));
        for bit in (0..k.ilog2()).rev() {
            let middle = self.add(high, low, p);
            if k >> bit & 1 == 1 {
                (low, high) = (middle, self.double(high));
            } else {
                (low, high) = (self.double(low), middle);
            }
        }
        low
    }
}

/// One curve with Suyama's parameter sigma.
fn curve(m: &Modulus, primes: &[usize], b1: usize, giant_steps: usize, sigma: u64) -> Option<u128> {
    let sigma = m.enter(sigma.into());
    let small = |x: u128| m.enter(x);
    let cube = |x: u128| m.mul(x, m.mul(x, x));
    let u = m.sub(m.mul(sigma, sigma), small(5));
    let v = m.mul(small(4), sigma);
    let numerator = m.mul(cube(m.sub(v, u)), m.add(m.mul(small(3), u), v));
    let denominator = m.mul(small(16), m.mul(cube(u), v));
    let a24 = match m.invert(denominator) {
        Ok(inverse) => m.mul(numerator, inverse),
        Err(d) => return proper(m.n, d),
    };
    let curve = Curve { m, a24 };

    // First stage: q times every prime power up to b1.
    let start = (cube(u), cube(v));
    let largest_power = |p: usize| {
        let mut power = p;
        while power * p <= b1 {
            power *= p;
        }
        power
    };
    let mut q = start;
    for &p in primes {
        q = curve.times(largest_power(p), q);
    }
    match gcd(q.1, m.n) {
        1 => {}
        d if d != m.n => return Some(d),
        // Every prime of n divides Z. Go over the same work one prime at a time: Z stays
        // divisible by a prime once it is, so the first step with a gcd other than 1 is
        // the one where some primes, not necessarily all, divide it.
        _ => {
            let mut q = start;
            for &p in primes {
                let mut power = 1;
                while power * p <= b1 {
                    power *= p;
                    q = curve.times(p, q);
                    match gcd(q.1, m.n) {
                        1 => {}
                        d => return proper(m.n, d),
                    }
                }
            }
            return None;
        }
    }

    // Second stage: finds one more prime of the group order, k·WHEEL ± j.
    const WHEEL: usize = 210;
    let baby: Vec<(u128, u128, u128)> = (1..WHEEL / 2)
        .filter(|j| [2, 3, 5, 7].iter().all(|p| j % p != 0))
        .map(|j| {
            let p = curve.times(j, q);
            (p.0, p.1, m.mul(p.0, p.1))
        })
        .collect();
    let giant = curve.times(WHEEL, q);
    let first = b1 / WHEEL;
    let first_two = (curve.times(first - 1, giant), curve.times(first, giant));
    // X·z - x·Z with one multiplication.
    let cross = |now: Point, both: u128, b: &(u128, u128, u128)| {
        m.add(m.sub(m.mul(m.sub(now.0, b.0), m.add(now.1, b.1)), both), b.2)
    };
    let (mut before, mut now) = first_two;
    let mut product = m.one;
    for _ in 0..giant_steps {
        let both = m.mul(now.0, now.1);
        for b in &baby {
            product = m.mul(product, cross(now, both, b));
        }
        (before, now) = (now, curve.add(now, giant, before));
    }
    let d = gcd(product, m.n);
    if d != m.n {
        return proper(m.n, d);
    }
    // As above: the same steps again, with a gcd after each term.
    (before, now) = first_two;
    for _ in 0..giant_steps {
        let both = m.mul(now.0, now.1);
        for b in &baby {
            match gcd(cross(now, both, b), m.n) {
                1 => {}
                d => {
                    if let Some(d) = proper(m.n, d) {
                        return Some(d);
                    }
                }
            }
        }
        (before, now) = (now, curve.add(now, giant, before));
    }
    None
}

#[cfg(test)]
mod review {
    use super::*;

    /// Primes by plain trial division, independent of `is_prime` and of the sieve above.
    fn primes_between(low: u128, high: u128) -> Vec<u128> {
        (low..high).filter(|n| *n > 1 && (2..).take_while(|d| d * d <= *n).all(|d| n % d != 0)).collect()
    }

    /// Review: 26784113 = 4519 × 5927 (GNU coreutils 9.7 factor) failed after 112 s.
    /// Rho with x² + 1 finds both primes in the same step, and that must lead to another
    /// polynomial, not to ECM.
    #[test]
    fn rho_tries_another_polynomial() {
        let m = Modulus::new(26_784_113);
        assert_eq!(rho(&m, 1, RHO_STEPS), Rho::AllAtOnce);
        assert!(matches!(split(26_784_113, LIMITS), Some(4519 | 5927)));
    }

    /// Review: a Python copy of rho failed on 1.4% of the products of two primes between
    /// 1000 and 6000. Every one of them must split by rho, without any curve.
    #[test]
    fn rho_alone_splits_small_products() {
        let rho_only = Limits { rho_steps: RHO_STEPS, schedule: &[] };
        let primes = primes_between(1000, 6000);
        for (i, &p) in primes.iter().enumerate() {
            for &q in &primes[i..] {
                if p == q {
                    continue;
                }
                let d = split(p * q, rho_only).unwrap_or_else(|| panic!("{p} × {q}"));
                assert!(d == p || d == q, "{p} × {q}: {d}");
            }
        }
    }

    /// Review: with two small primes both group orders are smooth, so the gcd after the
    /// first stage was n on every curve. Curves alone, without rho, must split such
    /// products, and each within a few curves: the review saw up to 1,008 curves.
    #[test]
    fn curves_separate_two_small_primes() {
        let curves_only = Limits { rho_steps: 0, schedule: &[(3, 500, 50)] };
        let primes = primes_between(1000, 6000);
        for (i, &p) in primes.iter().enumerate().step_by(7) {
            for &q in primes[i + 1..].iter().step_by(13) {
                let d = split(p * q, curves_only).unwrap_or_else(|| panic!("{p} × {q}"));
                assert!(d == p || d == q, "{p} × {q}: {d}");
            }
        }
        // The case from the review, curve by curve: the first curve alone splits it.
        let m = Modulus::new(26_784_113);
        assert!(matches!(curve(&m, &primes_up_to(500), 500, 50, 6), Some(4519 | 5927)));
    }

    /// Review: the same happens when two such primes are left after trial division. Here
    /// they are above the trial-division limit, beside the largest prime below 2^64.
    #[test]
    fn small_products_as_cofactors() {
        const BIG: u128 = 18_446_744_073_709_551_557;
        let primes = primes_between(65_537, 69_000);
        for (i, &p) in primes.iter().enumerate().step_by(3) {
            let q = primes[(i * 7 + 1) % primes.len()];
            let (p, q) = (p.min(q), p.max(q));
            let n = p * q * BIG;
            let expected = if p == q { vec![(p, 2), (BIG, 1)] } else { vec![(p, 1), (q, 1), (BIG, 1)] };
            assert_eq!(factor(n), Ok(expected), "{n}");
        }
    }

    /// Trial division with the 64-bit remainder agrees with u128 division, also for n
    /// above 2^64.
    #[test]
    fn trial_division_on_both_halves() {
        // 65521 is the largest prime below 2^16; GNU coreutils 9.7 factor gives
        // 340282366920938463463374607431768211455 = 3 × 5 × 17 × 257 × 641 × 65537 × …
        let n = 65_521u128 * 65_521 * 18_446_744_073_709_551_557;
        assert_eq!(factor(n), Ok(vec![(65_521, 2), (18_446_744_073_709_551_557, 1)]));
        assert_eq!(factor(u128::MAX).unwrap()[..6], [(3, 1), (5, 1), (17, 1), (257, 1), (641, 1), (65_537, 1)]);
    }

    /// The work limit gives back what was found. 2^67 - 1 = 193707721 × 761838257287
    /// (Cole 1903) has no factor below the trial-division limit.
    #[test]
    fn work_limit_keeps_what_was_found() {
        let none = Limits { rho_steps: 0, schedule: &[] };
        let m67 = 147_573_952_589_676_412_927;
        assert_eq!(factor_within(m67, none), Err(Unfinished { found: vec![], rest: m67 }));
        assert_eq!(factor_within(12 * m67, none), Err(Unfinished { found: vec![(2, 2), (3, 1)], rest: m67 }));
        assert_eq!(factor(m67), Ok(vec![(193_707_721, 1), (761_838_257_287, 1)]));
    }
}
