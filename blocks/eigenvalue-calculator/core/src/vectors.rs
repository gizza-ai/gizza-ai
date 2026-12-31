//! Bases of eigenspaces: exact for rational eigenvalues, otherwise with many more
//! digits than are shown.
use crate::num::{C, F, X};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// All v with (B - x I) v = 0, as whole numbers without a common divisor and with
/// a positive first entry. Fraction-free Gauss-Jordan elimination.
pub fn exact_basis(b: &[Vec<BigInt>], x: &BigInt) -> Vec<Vec<BigInt>> {
    let n = b.len();
    let mut m = b.to_vec();
    (0..n).for_each(|i| m[i][i] -= x);
    let mut previous = BigInt::one();
    let mut pivots: Vec<usize> = vec![];
    for column in 0..n {
        let rank = pivots.len();
        let Some(found) = (rank..n).find(|&i| !m[i][column].is_zero()) else { continue };
        m.swap(found, rank);
        let pivot_row = m[rank].clone();
        let pivot = &pivot_row[column];
        for (_, row) in m.iter_mut().enumerate().filter(|(i, _)| *i != rank) {
            let factor = row[column].clone();
            for (v, p) in row.iter_mut().zip(&pivot_row) {
                *v = (&*v * pivot - &factor * p) / &previous;
            }
        }
        previous = pivot.clone();
        pivots.push(column);
    }
    // Every pivot now equals `previous`.
    let free = (0..n).filter(|j| !pivots.contains(j));
    free.map(|j| {
        let mut v = vec![BigInt::zero(); n];
        v[j] = previous.clone();
        for (row, &p) in m.iter().zip(&pivots) {
            v[p] = -&row[j];
        }
        shorten(v)
    })
    .collect()
}

fn shorten(mut v: Vec<BigInt>) -> Vec<BigInt> {
    let mut g = v.iter().fold(BigInt::zero(), |g, c| g.gcd(c));
    if v.iter().find(|c| !c.is_zero()).is_some_and(Signed::is_negative) {
        g = -g;
    }
    if !g.is_zero() {
        v.iter_mut().for_each(|c| *c /= &g);
    }
    v
}

/// The same space with vectors at right angles to each other (Gram-Schmidt).
pub fn exact_orthogonal(basis: Vec<Vec<BigInt>>) -> Vec<Vec<BigInt>> {
    let dot = |a: &[BigInt], b: &[BigInt]| -> BigInt { a.iter().zip(b).map(|(x, y)| x * y).sum() };
    let mut out: Vec<Vec<BigInt>> = vec![];
    for mut v in basis {
        for u in &out {
            let (up, down) = (dot(&v, u), dot(u, u));
            let g = up.gcd(&down);
            let (up, down) = (up / &g, down / &g);
            v = v.iter().zip(u).map(|(a, b)| a * &down - b * &up).collect();
        }
        out.push(shorten(v));
    }
    out
}

/// v / |v|
pub fn exact_unit(v: &[BigInt], prec: u64) -> Vec<C> {
    let square: BigInt = v.iter().map(|c| c * c).sum();
    let entry = |c: &BigInt| {
        let size = F::from_q(&Q::new(c * c, square.clone()), 2 * prec).sqrt(prec);
        C { re: if c.is_negative() { size.neg() } else { size }, im: F::zero() }
    };
    v.iter().map(entry).collect()
}

fn size(c: &C) -> X {
    c.to_x().abs()
}

fn largest<'a>(all: impl Iterator<Item = &'a C>) -> X {
    all.map(size).fold(X::ZERO, |a, b| if a.less(b) { b } else { a })
}

/// Set parts below 2^-gap of the largest entry to zero. They are rounding errors.
fn snap(v: &mut [C], gap: i64) {
    let limit = largest(v.iter()).scale2(-gap);
    for c in v.iter_mut() {
        for part in [&mut c.re, &mut c.im] {
            if part.to_x().abs().less(limit) {
                *part = F::zero();
            }
        }
    }
}

/// All v with (B - x I) v = 0. `x` has a relative error below 2^-2gap. A pivot below
/// 2^-gap counts as zero, but only if it is much smaller than that: rounding errors
/// are near 2^-2gap. None if that is not clear, or if the dimension is not `known`.
pub fn near_basis(b: &[Vec<BigInt>], x: &C, gap: i64, known: Option<usize>) -> Option<Vec<Vec<C>>> {
    let n = b.len();
    let prec = 2 * gap as u64 + 64;
    let entry = |i: usize, j: usize| {
        let c = C { re: F::round(b[i][j].clone(), 0, prec.max(b[i][j].bits())), im: F::zero() };
        if i == j { c.sub(x, prec) } else { c }
    };
    let mut m: Vec<Vec<C>> = (0..n).map(|i| (0..n).map(|j| entry(i, j)).collect()).collect();
    let scale = largest(m.iter().flatten());
    let mut order: Vec<usize> = (0..n).collect();
    let mut rank = 0;
    while rank < n {
        let (mut best, mut at) = (X::ZERO, (rank, rank));
        for (i, row) in m.iter().enumerate().skip(rank) {
            for (j, c) in row.iter().enumerate().skip(rank) {
                let s = size(c);
                if best.less(s) {
                    (best, at) = (s, (i, j));
                }
            }
        }
        if best.less(scale.scale2(-gap)) {
            if !best.less(scale.scale2(-gap - gap / 2)) {
                return None;
            }
            break;
        }
        m.swap(rank, at.0);
        m.iter_mut().for_each(|r| r.swap(rank, at.1));
        order.swap(rank, at.1);
        let (above, below) = m.split_at_mut(rank + 1);
        let pivot_row = &above[rank];
        for row in below.iter_mut().filter(|r| !r[rank].is_zero()) {
            let factor = row[rank].div(&pivot_row[rank], prec);
            for (v, p) in row.iter_mut().zip(pivot_row).skip(rank + 1).filter(|(_, p)| !p.is_zero()) {
                *v = v.sub(&factor.mul(p, prec), prec);
            }
        }
        rank += 1;
    }
    if rank == n || known.is_some_and(|k| k != n - rank) {
        return None;
    }
    let basis = (rank..n).map(|free| {
        let mut v = vec![C::zero(); n];
        v[free] = one();
        for i in (0..rank).rev() {
            let sum = (i + 1..n).filter(|&j| !v[j].is_zero()).fold(C::zero(), |s, j| s.sub(&m[i][j].mul(&v[j], prec), prec));
            v[i] = sum.div(&m[i][i], prec);
        }
        let mut out = vec![C::zero(); n];
        order.iter().zip(v).for_each(|(&j, c)| out[j] = c);
        out
    });
    Some(last_entries_one(basis.collect(), gap, prec))
}

fn one() -> C {
    C { re: F { m: BigInt::one(), e: 0 }, im: F::zero() }
}

/// The basis in which the last entry of each vector is 1 and the others are 0 there.
/// It does not depend on the basis given.
fn last_entries_one(mut basis: Vec<Vec<C>>, gap: i64, prec: u64) -> Vec<Vec<C>> {
    basis.iter_mut().for_each(|v| snap(v, gap));
    let mut done: Vec<Vec<C>> = vec![];
    for column in (0..basis.first().map_or(0, Vec::len)).rev() {
        let Some(at) = (0..basis.len()).filter(|&i| !basis[i][column].is_zero()).reduce(|a, b| if size(&basis[a][column]).less(size(&basis[b][column])) { b } else { a }) else { continue };
        let mut lead = basis.swap_remove(at);
        let first = lead[column].clone();
        lead.iter_mut().for_each(|c| *c = c.div(&first, prec));
        lead[column] = one();
        for v in basis.iter_mut().chain(done.iter_mut()) {
            let f = v[column].clone();
            if f.is_zero() {
                continue;
            }
            v.iter_mut().zip(&lead).for_each(|(a, b)| *a = a.sub(&f.mul(b, prec), prec));
            v[column] = C::zero();
            snap(v, gap);
        }
        done.push(lead);
    }
    done.reverse();
    done
}

/// Vectors of length 1 at right angles to each other. The first entry that is not
/// zero is a positive real number.
pub fn near_unit(basis: Vec<Vec<C>>, gap: i64) -> Vec<Vec<C>> {
    let prec = 2 * gap as u64 + 64;
    let norm = |v: &[C]| v.iter().fold(F::zero(), |s, c| s.add(&c.re.mul(&c.re, prec), prec).add(&c.im.mul(&c.im, prec), prec)).sqrt(prec);
    let mut out: Vec<Vec<C>> = vec![];
    for mut v in basis {
        for u in &out {
            let f = u.iter().zip(&v).fold(C::zero(), |s, (a, b)| s.add(&a.conj().mul(b, prec), prec));
            v.iter_mut().zip(u).for_each(|(a, b)| *a = a.sub(&f.mul(b, prec), prec));
        }
        snap(&mut v, gap);
        if let Some(first) = v.iter().find(|c| !c.is_zero()).cloned() {
            // Turn by conj(first) / |first| and divide by the length.
            let turn = first.conj();
            let length = norm(&v).mul(&norm(&[first]), prec);
            let by = C { re: turn.re.div(&length, prec), im: turn.im.div(&length, prec) };
            v.iter_mut().for_each(|c| *c = c.mul(&by, prec));
            snap(&mut v, gap);
        }
        out.push(v);
    }
    out
}
