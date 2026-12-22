//! Exact linear algebra on the element matrix. Columns are substances, rows are
//! elements (and charge).
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

/// Basis of all x with sum(x[j] * columns[j]) = 0.
pub fn null_space(columns: &[Vec<BigRational>]) -> Vec<Vec<BigInt>> {
    if independent(columns) {
        return Vec::new();
    }
    let n = columns.len();
    let mut rows: Vec<Vec<BigRational>> =
        (0..columns[0].len()).map(|i| columns.iter().map(|c| c[i].clone()).collect()).collect();
    let mut pivots = Vec::new();
    for col in 0..n {
        let top = pivots.len();
        let Some(found) = (top..rows.len()).find(|r| !rows[*r][col].is_zero()) else { continue };
        rows.swap(top, found);
        let inverse = rows[top][col].recip();
        rows[top].iter_mut().for_each(|v| *v *= &inverse);
        let pivot = rows[top].clone();
        for (r, row) in rows.iter_mut().enumerate() {
            if r != top && !row[col].is_zero() {
                let factor = row[col].clone();
                for (v, p) in row.iter_mut().zip(&pivot).filter(|(_, p)| !p.is_zero()) {
                    *v -= &factor * p;
                }
            }
        }
        pivots.push(col);
    }
    (0..n)
        .filter(|free| !pivots.contains(free))
        .map(|free| {
            let mut x = vec![BigRational::zero(); n];
            x[free] = BigRational::one();
            for (row, col) in rows.iter().zip(&pivots) {
                x[*col] = -row[free].clone();
            }
            smallest_integers(&x)
        })
        .collect()
}

/// True only if the columns are linearly independent. Works modulo a prime, where
/// numbers stay small: independent there means independent.
fn independent(columns: &[Vec<BigRational>]) -> bool {
    const P: u64 = 2_147_483_647;
    let power = |mut base: u64, mut exponent: u64| {
        let mut result = 1;
        while exponent > 0 {
            if exponent & 1 == 1 {
                result = result * base % P;
            }
            base = base * base % P;
            exponent >>= 1;
        }
        result
    };
    // Reducing each substance on its own; scaling a column to integers is harmless.
    let mut rows: Vec<Vec<u64>> = columns
        .iter()
        .map(|c| {
            let c = smallest_integers(c);
            c.iter().map(|v| v.mod_floor(&P.into()).to_u64().unwrap_or(0)).collect()
        })
        .collect();
    let mut rank = 0;
    for i in 0..columns[0].len() {
        let Some(found) = (rank..rows.len()).find(|r| rows[*r][i] != 0) else { continue };
        rows.swap(rank, found);
        let pivot = rows[rank].clone();
        let inverse = power(pivot[i], P - 2);
        for row in &mut rows[rank + 1..] {
            let factor = row[i] * inverse % P;
            for (v, p) in row.iter_mut().zip(&pivot).filter(|_| factor != 0) {
                *v = (*v + (P - factor) * p) % P;
            }
        }
        rank += 1;
    }
    rank == columns.len()
}

/// The same proportions in whole numbers without a common factor.
pub fn smallest_integers(x: &[BigRational]) -> Vec<BigInt> {
    let lcm = x.iter().fold(BigInt::one(), |l, v| l.lcm(v.denom()));
    reduce(x.iter().map(|v| v.numer() * (&lcm / v.denom())).collect())
}

fn reduce(mut x: Vec<BigInt>) -> Vec<BigInt> {
    let gcd = x.iter().fold(BigInt::zero(), |g, v| g.gcd(v));
    if !gcd.is_zero() {
        x.iter_mut().for_each(|v| *v /= &gcd);
    }
    x
}

/// All balanced equations that cannot be split into simpler ones: the extreme
/// rays of { x >= 0, Ax = 0 }, by the double description method. None if there
/// are too many. At most 64 columns.
pub fn simplest_solutions(columns: &[Vec<BigRational>]) -> Option<Vec<Vec<BigInt>>> {
    const MAX_RAYS: usize = 200;
    let n = columns.len();
    let support = |x: &[BigInt]| x.iter().enumerate().fold(0u64, |s, (j, v)| if v.is_zero() { s } else { s | 1 << j });
    let mut rays: Vec<(u64, Vec<BigInt>)> = (0..n)
        .map(|j| (1 << j, (0..n).map(|k| BigInt::from((j == k) as u8)).collect()))
        .collect();
    for i in 0..columns[0].len() {
        let row = smallest_integers(&columns.iter().map(|c| c[i].clone()).collect::<Vec<_>>());
        let values: Vec<BigInt> =
            rays.iter().map(|(_, x)| x.iter().zip(&row).map(|(a, b)| a * b).sum()).collect();
        let mut next: Vec<_> = rays.iter().zip(&values).filter(|(_, v)| v.is_zero()).map(|(r, _)| r.clone()).collect();
        for (p, vp) in rays.iter().zip(&values).filter(|(_, v)| v.is_positive()) {
            for (q, vq) in rays.iter().zip(&values).filter(|(_, v)| v.is_negative()) {
                let both = p.0 | q.0;
                if rays.iter().any(|r| r.0 & !both == 0 && r.0 != p.0 && r.0 != q.0) {
                    continue; // can be split
                }
                let x = reduce(p.1.iter().zip(&q.1).map(|(a, b)| b * vp - a * vq).collect());
                next.push((support(&x), x));
                if next.len() > MAX_RAYS {
                    return None;
                }
            }
        }
        rays = next;
    }
    Some(rays.into_iter().map(|(_, x)| x).collect())
}
