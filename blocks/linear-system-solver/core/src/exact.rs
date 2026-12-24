//! Exact elimination on fractions.
use num_bigint::BigInt;
use crate::equations::MAX_BITS as ENTRY_BITS;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Largest total size of the rows, as whole numbers, in bits. It bounds every
/// number in the elimination.
const MAX_BITS: u64 = 5_000;
/// Largest product of the number of equations, of columns and of pivots and the
/// square of that size. The time of the elimination is proportional to it: about
/// six seconds at the limit in the interpreter of the CLI, the slowest runtime,
/// and below one second in a browser.
const MAX_WORK: u64 = 200_000_000_000;

const TOO_LONG: &str = "The numbers have too many different digits, denominators or powers of ten for an exact calculation at this size. Use fewer equations, decimals with fewer digits, or units that bring the numbers closer to 1.";

pub struct Eliminated {
    /// Columns with a pivot; as many as the rank of A.
    pub pivots: Vec<usize>,
    /// One row of [A | b] per pivot, in reduced echelon form.
    /// Only the free columns and b are filled in, the other entries are zero.
    pub reduced: Vec<Vec<Q>>,
    /// Factors for which the sum of factor * equation reads 0 = value, value not zero.
    pub contradiction: Option<(Vec<Q>, Q)>,
    /// If there are as many equations as unknowns.
    pub determinant: Option<Q>,
    /// 1-norm of A times 1-norm of its inverse, if there is an inverse.
    pub condition: Option<Q>,
}

/// Fraction-free Gauss-Jordan elimination (Bareiss) of [A | b | I] for rows of
/// n coefficients and b. All divisions are exact, so a zero really is zero.
pub fn eliminate(rows: &[Vec<Q>], n: usize) -> Result<Eliminated, String> {
    let count = rows.len();
    // Multiply every row by a factor that makes it whole numbers without a common divisor.
    let mut scale = vec![];
    let mut m: Vec<Vec<BigInt>> = vec![];
    let mut total = 0;
    let steps = (count * (n + 1) * count.min(n)) as u64;
    for (i, row) in rows.iter().enumerate() {
        // No numerator or denominator is longer than ENTRY_BITS. With a common
        // denominator this long, the whole numbers are longer than MAX_BITS.
        let mut lcm = BigInt::one();
        for q in row {
            lcm = common_multiple(&lcm, q.denom());
            if lcm.bits() > MAX_BITS + ENTRY_BITS {
                return Err(TOO_LONG.into());
            }
        }
        let mut whole: Vec<BigInt> = row.iter().map(|q| q.numer() * (&lcm / q.denom())).collect();
        let gcd = whole.iter().fold(BigInt::zero(), |g, v| g.gcd(v)).max(BigInt::one());
        whole.iter_mut().for_each(|v| *v /= &gcd);
        total += whole.iter().map(BigInt::bits).max().unwrap_or(0);
        if total > MAX_BITS || steps * total * total > MAX_WORK {
            return Err(TOO_LONG.into());
        }
        whole.extend((0..count).map(|j| BigInt::from(u8::from(i == j))));
        scale.push(Q::new(lcm, gcd));
        m.push(whole);
    }
    let (mut previous, mut negative, mut pivots) = (BigInt::one(), false, vec![]);
    for column in 0..n {
        let rank = pivots.len();
        let Some(found) = (rank..count).find(|&i| !m[i][column].is_zero()) else { continue };
        if found != rank {
            m.swap(found, rank);
            negative = !negative;
        }
        let pivot_row = m[rank].clone();
        let pivot = &pivot_row[column];
        for (_, row) in m.iter_mut().enumerate().filter(|(i, _)| *i != rank) {
            let factor = row[column].clone();
            // Many entries stay zero, mostly left of the pivot and in the identity part.
            for (v, p) in row.iter_mut().zip(&pivot_row).filter(|(v, p)| !v.is_zero() || !p.is_zero()) {
                *v = (&*v * pivot - &factor * p) / &previous;
            }
        }
        previous = pivot.clone();
        pivots.push(column);
    }
    let rank = pivots.len();
    // Below the pivots, A has only zeros; the right part says how that happened.
    let contradiction = m[rank..].iter().find(|r| !r[n].is_zero()).map(|r| {
        let factors = r[n + 1..].iter().zip(&scale).map(|(c, s)| s * Q::from(c.clone())).collect();
        (factors, Q::from(r[n].clone()))
    });
    let full = count == n && rank == n;
    let determinant = (count == n).then(|| {
        if !full {
            return Q::zero();
        }
        // Reducing the fraction only once is much faster.
        let product = |part: fn(&Q) -> &BigInt| scale.iter().fold(BigInt::one(), |p, s| p * part(s));
        Q::new(if negative { -&previous } else { previous.clone() } * product(Q::denom), product(Q::numer))
    });
    let condition = full.then(|| {
        // Column j of the inverse is column j of the right part * scale[j] / previous.
        let column = |j: usize| {
            let sum: BigInt = m.iter().map(|r| r[n + 1 + j].abs()).sum();
            (sum * scale[j].numer(), scale[j].denom().clone())
        };
        let inverse = largest((0..n).map(column));
        let norm = norm1(rows, &scale, n);
        // Only three digits are shown, so a long fraction is not reduced.
        let (numer, denom) = (norm.0 * inverse.0, norm.1 * inverse.1 * previous.abs());
        let (whole, rest) = numer.div_rem(&denom);
        if rest.is_zero() { Q::from(whole) } else { Q::new_raw(numer, denom) }
    });
    let reduced = m[..rank].iter().map(|row| {
        let value = |j: usize| if j < n && pivots.contains(&j) { Q::zero() } else { Q::new(row[j].clone(), previous.clone()) };
        if contradiction.is_some() { vec![] } else { (0..=n).map(value).collect() }
    });
    let reduced = reduced.collect();
    Ok(Eliminated { pivots, reduced, contradiction, determinant, condition })
}

/// The least common multiple of two positive numbers. Taking the remainder first
/// makes it fast if a is much longer than b.
fn common_multiple(a: &BigInt, b: &BigInt) -> BigInt {
    a * (b / (a % b).gcd(b))
}

/// The largest sum of absolute values in one of the first n columns, as numerator
/// and denominator. The numerators of `scale` are the common denominators of the rows.
fn norm1(rows: &[Vec<Q>], scale: &[Q], n: usize) -> (BigInt, BigInt) {
    let common = scale.iter().fold(BigInt::one(), |l, s| common_multiple(&l, s.numer()));
    let sum = |j: usize| rows.iter().map(|r| r[j].numer().abs() * (&common / r[j].denom())).sum::<BigInt>();
    ((0..n).map(sum).max().unwrap_or_default(), common)
}

/// The largest of some fractions with positive denominators. Comparing long
/// fractions as Q is slow.
fn largest(fractions: impl Iterator<Item = (BigInt, BigInt)>) -> (BigInt, BigInt) {
    fractions.reduce(|a, b| if &a.0 * &b.1 < &b.0 * &a.1 { b } else { a }).unwrap_or_else(|| (BigInt::zero(), BigInt::one()))
}

pub struct Step {
    pub operations: Vec<Operation>,
    /// [A | b] after the operations.
    pub matrix: Vec<Vec<Q>>,
}

pub enum Operation {
    Swap(usize, usize),
    /// Row, divisor.
    Divide(usize, Q),
    /// Row, factor, row that is subtracted.
    Subtract(usize, Q, usize),
}

/// Gauss-Jordan elimination of [A | b] as taught, one step per pivot.
pub fn steps(rows: &[Vec<Q>], n: usize) -> Vec<Step> {
    let mut m = rows.to_vec();
    let mut out = vec![];
    let mut k = 0;
    for column in 0..n {
        let Some(found) = (k..m.len()).find(|&i| !m[i][column].is_zero()) else { continue };
        let mut operations = vec![];
        if found != k {
            m.swap(found, k);
            operations.push(Operation::Swap(k, found));
        }
        let pivot = m[k][column].clone();
        if !pivot.is_one() {
            m[k].iter_mut().for_each(|v| *v /= &pivot);
            operations.push(Operation::Divide(k, pivot));
        }
        let pivot_row = m[k].clone();
        for (i, row) in m.iter_mut().enumerate() {
            let factor = row[column].clone();
            if i == k || factor.is_zero() {
                continue;
            }
            row.iter_mut().zip(&pivot_row).for_each(|(v, p)| *v -= &factor * p);
            operations.push(Operation::Subtract(i, factor, k));
        }
        if !operations.is_empty() {
            out.push(Step { operations, matrix: m.clone() });
        }
        k += 1;
    }
    out
}
