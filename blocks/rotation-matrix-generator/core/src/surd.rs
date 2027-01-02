//! Exact numbers of the form a + b√2 + c√3 + ..., enough for multiples of 15 degrees.
use num_integer::{gcd, lcm};
use num_rational::Ratio;
use num_traits::{Signed, Zero};
use std::collections::BTreeMap;

pub type Q = Ratio<i128>;

/// Square-free radicand → factor. Never holds a zero factor.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Surd(BTreeMap<i128, Q>);

impl Surd {
    pub fn rational(q: Q) -> Self {
        Self::root(q, 1)
    }

    /// q√n for a small n > 0.
    pub fn root(q: Q, n: i128) -> Self {
        let (mut outside, mut inside, mut p) = (1, n, 2);
        while p * p <= inside {
            while inside % (p * p) == 0 {
                inside /= p * p;
                outside *= p;
            }
            p += 1;
        }
        let q = q * outside;
        Self(if q.is_zero() { BTreeMap::new() } else { BTreeMap::from([(inside, q)]) })
    }

    pub fn add(&self, other: &Self) -> Self {
        let mut out = self.0.clone();
        for (n, q) in &other.0 {
            *out.entry(*n).or_insert_with(Q::zero) += q;
        }
        out.retain(|_, q| !q.is_zero());
        Self(out)
    }

    pub fn mul(&self, other: &Self) -> Self {
        let mut out = Self::default();
        for (n, p) in &self.0 {
            for (m, q) in &other.0 {
                // Both are square-free, so √n·√m = g√(n/g · m/g).
                let g = gcd(*n, *m);
                out = out.add(&Self(BTreeMap::from([((n / g) * (m / g), p * q * g)])));
            }
        }
        out
    }

    pub fn neg(&self) -> Self {
        Self(self.0.iter().map(|(n, q)| (*n, -q)).collect())
    }

    /// (sin, cos) of k × 15 degrees.
    pub fn sin_cos_15(k: i128) -> (Self, Self) {
        let r = |n, d, root| Self::root(Q::new(n, d), root);
        let cos = |k: i128| {
            let k = k.rem_euclid(24);
            let k = if k > 12 { 24 - k } else { k };
            let first = |k| match k {
                0 => r(1, 1, 1),
                1 => r(1, 4, 6).add(&r(1, 4, 2)),
                2 => r(1, 2, 3),
                3 => r(1, 2, 2),
                4 => r(1, 2, 1),
                5 => r(1, 4, 6).add(&r(-1, 4, 2)),
                _ => Self::default(),
            };
            if k > 6 { first(12 - k).neg() } else { first(k) }
        };
        (cos(k - 6), cos(k))
    }

    /// "√3/2", "(√6 - √2)/4" or "-1/2"; None if it would be unreadable.
    pub fn text(&self) -> Option<String> {
        const MAX_DENOMINATOR: i128 = 1000;
        const MAX_CHARS: usize = 40;
        if self.0.is_empty() {
            return Some("0".into());
        }
        let d = self.0.values().fold(1, |d, q| lcm(d, *q.denom()));
        if d > MAX_DENOMINATOR {
            return None;
        }
        // Positive terms first: √2/2 - 1/2 and not -1/2 + √2/2.
        let mut terms: Vec<(i128, i128)> = self.0.iter().map(|(n, q)| (*n, (q * d).to_integer())).collect();
        terms.sort_by_key(|(n, f)| (f.is_negative(), *n));
        let mut out = String::new();
        for (i, (n, f)) in terms.iter().enumerate() {
            out += match (i, f.is_negative()) {
                (0, true) => "-",
                (0, false) => "",
                (_, true) => " - ",
                (_, false) => " + ",
            };
            out += &match (*n, f.abs()) {
                (1, f) => f.to_string(),
                (n, 1) => format!("√{n}"),
                (n, f) => format!("{f}√{n}"),
            };
        }
        if d > 1 {
            out = if terms.len() > 1 { format!("({out})/{d}") } else { format!("{out}/{d}") };
        }
        (out.chars().count() <= MAX_CHARS).then_some(out)
    }

    #[cfg(test)]
    pub fn value(&self) -> f64 {
        self.0.iter().map(|(n, q)| *q.numer() as f64 / *q.denom() as f64 * (*n as f64).sqrt()).sum()
    }
}
