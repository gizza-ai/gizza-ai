//! Copy of blocks/polynomial-roots/core/src/poly.rs, which is private there.
//! Exact polynomials with integer coefficients, lowest power first.
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};

pub type Poly = Vec<BigInt>;

pub fn degree(p: &Poly) -> usize {
    p.len().saturating_sub(1)
}

fn trim(p: &mut Poly) {
    while p.last().is_some_and(Zero::is_zero) {
        p.pop();
    }
}

/// Divide by the common factor of the coefficients and make the first one positive.
pub fn primitive(mut p: Poly) -> Poly {
    trim(&mut p);
    let mut g = p.iter().fold(BigInt::zero(), |g, c| g.gcd(c));
    if p.last().is_some_and(Signed::is_negative) {
        g = -g;
    }
    if !g.is_zero() && !g.is_one() {
        p.iter_mut().for_each(|c| *c = &*c / &g);
    }
    p
}

pub fn derivative(p: &Poly) -> Poly {
    p.iter().enumerate().skip(1).map(|(k, c)| c * k).collect()
}

/// a / b if the division has no remainder and a whole-number result.
pub fn exact_div(a: &Poly, b: &Poly) -> Option<Poly> {
    if b.is_empty() || a.len() < b.len() {
        return None;
    }
    let (mut rem, n) = (a.clone(), b.len());
    let mut q = vec![BigInt::zero(); a.len() - n + 1];
    for k in (0..q.len()).rev() {
        let (d, r) = rem[k + n - 1].div_rem(&b[n - 1]);
        if !r.is_zero() {
            return None;
        }
        if !d.is_zero() {
            for (j, c) in b.iter().enumerate() {
                rem[k + j] -= &d * c;
            }
        }
        q[k] = d;
    }
    rem.iter().all(Zero::is_zero).then_some(q)
}

fn mul_mod(a: u64, b: u64, p: u64) -> u64 {
    (a as u128 * b as u128 % p as u128) as u64
}

fn pow_mod(mut a: u64, mut n: u64, p: u64) -> u64 {
    let mut r = 1;
    while n > 0 {
        if n & 1 == 1 {
            r = mul_mod(r, a, p);
        }
        a = mul_mod(a, a, p);
        n >>= 1;
    }
    r
}

/// Miller-Rabin with the first 12 primes as bases, which is exact for every u64.
fn is_prime(n: u64) -> bool {
    const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if BASES.iter().any(|b| n % b == 0) {
        return false;
    }
    let s = (n - 1).trailing_zeros();
    BASES.iter().all(|&b| {
        let mut x = pow_mod(b, (n - 1) >> s, n);
        if x == 1 || x == n - 1 {
            return true;
        }
        (1..s).any(|_| {
            x = mul_mod(x, x, n);
            x == n - 1
        })
    })
}

fn residue(c: &BigInt, p: u64) -> u64 {
    c.mod_floor(&BigInt::from(p)).to_u64().unwrap_or(0)
}

/// The monic greatest common divisor modulo the prime p.
fn gcd_mod(a: &Poly, b: &Poly, p: u64) -> Vec<u64> {
    let reduce = |f: &Poly| {
        let mut v: Vec<u64> = f.iter().map(|c| residue(c, p)).collect();
        while v.last() == Some(&0) {
            v.pop();
        }
        v
    };
    let monic = |v: &mut Vec<u64>| {
        if let Some(&lead) = v.last() {
            let inv = pow_mod(lead, p - 2, p);
            v.iter_mut().for_each(|c| *c = mul_mod(*c, inv, p));
        }
    };
    let (mut a, mut b) = (reduce(a), reduce(b));
    while !b.is_empty() {
        monic(&mut b);
        while a.len() >= b.len() {
            let (lead, shift) = (a[a.len() - 1], a.len() - b.len());
            if lead != 0 {
                for (j, c) in b.iter().enumerate() {
                    a[shift + j] = (a[shift + j] + p - mul_mod(lead, *c, p)) % p;
                }
            }
            a.pop();
        }
        while a.last() == Some(&0) {
            a.pop();
        }
        std::mem::swap(&mut a, &mut b);
    }
    monic(&mut a);
    a
}

/// Greatest common divisor of two primitive polynomials: computed modulo several
/// primes, combined with the Chinese remainder theorem, then checked by division.
pub fn gcd(a: &Poly, b: &Poly) -> Poly {
    if b.is_empty() {
        return a.clone();
    }
    let lead = a[a.len() - 1].gcd(&b[b.len() - 1]);
    let (mut g, mut modulus): (Poly, BigInt) = (vec![], BigInt::one());
    let mut p = (1u64 << 61) + 1;
    loop {
        p -= 2;
        if !is_prime(p) || residue(&a[a.len() - 1], p) == 0 || residue(&b[b.len() - 1], p) == 0 {
            continue;
        }
        let h = gcd_mod(a, b, p);
        if h.len() == 1 {
            return vec![BigInt::one()];
        }
        if !g.is_empty() && h.len() > g.len() {
            continue; // an unlucky prime
        }
        if h.len() < g.len() || g.is_empty() {
            g = vec![BigInt::zero(); h.len()];
            modulus = BigInt::one();
        }
        let (scale, inv) = (residue(&lead, p), pow_mod(residue(&modulus, p), p - 2, p));
        let next = &modulus * p;
        let mut changed = false;
        for (c, r) in g.iter_mut().zip(&h) {
            let diff = (mul_mod(*r, scale, p) + p - residue(c, p)) % p;
            if diff != 0 {
                changed = true;
                *c += &modulus * mul_mod(diff, inv, p);
                if &*c * 2 > next {
                    *c -= &next;
                }
            }
        }
        modulus = next;
        if !changed {
            let candidate = primitive(g.clone());
            if exact_div(a, &candidate).is_some() && exact_div(b, &candidate).is_some() {
                return candidate;
            }
        }
    }
}

/// Split a primitive polynomial into factors without repeated roots, each with
/// the multiplicity its roots have (Musser's algorithm).
pub fn squarefree(f: &Poly) -> Vec<(Poly, usize)> {
    let mut out = vec![];
    let mut c = gcd(f, &primitive(derivative(f)));
    let Some(mut w) = exact_div(f, &c) else { return vec![(f.clone(), 1)] };
    let mut m = 1;
    while degree(&w) > 0 {
        let y = gcd(&w, &c);
        let (Some(only), Some(rest)) = (exact_div(&w, &y), exact_div(&c, &y)) else { break };
        if degree(&only) > 0 {
            out.push((only, m));
        }
        (w, c, m) = (y, rest, m + 1);
    }
    out
}

/// The factor whose roots come in pairs z, -z, and the rest.
pub fn split_symmetric(f: &Poly) -> (Poly, Poly) {
    let mirrored = f.iter().enumerate().map(|(k, c)| if k % 2 == 1 { -c } else { c.clone() }).collect();
    let g = gcd(f, &primitive(mirrored));
    let h = exact_div(f, &g).unwrap_or_else(|| vec![BigInt::one()]);
    (g, h)
}

/// Value at x modulo m.
fn eval_mod(f: &Poly, x: &BigInt, m: &BigInt) -> BigInt {
    f.iter().rev().fold(BigInt::zero(), |s, c| (s * x + c).mod_floor(m))
}

/// Split off every linear factor of a polynomial without repeated roots. The roots
/// modulo a small prime are lifted to a high power of it (Hensel), which is exact
/// and works for close roots too. `bound` is log2 of a bound for the roots.
pub fn rational_roots(f: &Poly, bound: i64) -> (Vec<Poly>, Poly) {
    let (mut out, mut rest) = (vec![], f.clone());
    let lead = f[degree(f)].clone();
    let d = derivative(f);
    // Only finitely many primes divide the leading coefficient or the discriminant.
    let prime = (101u64..).step_by(2).find(|&p| is_prime(p) && residue(&lead, p) != 0 && gcd_mod(f, &d, p).len() == 1);
    let p = prime.unwrap_or(101);
    let small: Vec<u64> = f.iter().map(|c| residue(c, p)).collect();
    // lead * root is a whole number below 2^bits.
    let bits = lead.bits() + bound.max(0) as u64 + 2;
    for r in (0..p).filter(|r| small.iter().rev().fold(0, |s, c| (s * r + c) % p) == 0) {
        let (mut r, mut m) = (BigInt::from(r), BigInt::from(p));
        let mut inverse = BigInt::from(pow_mod(residue(&eval_mod(&d, &r, &m), p), p - 2, p));
        while m.bits() <= bits {
            m = &m * &m;
            r = (&r - eval_mod(f, &r, &m) * &inverse).mod_floor(&m);
            let slope: BigInt = eval_mod(&d, &r, &m) * &inverse;
            inverse = (&inverse * (BigInt::from(2) - slope)).mod_floor(&m);
        }
        let mut n = (&lead * r).mod_floor(&m);
        if &n * 2 > m {
            n -= &m;
        }
        let guess = primitive(vec![-n, lead.clone()]);
        if let Some(q) = exact_div(&rest, &guess) {
            rest = q;
            out.push(guess);
        }
    }
    (out, rest)
}
