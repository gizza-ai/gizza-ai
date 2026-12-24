//! Exact elimination on fractions.
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Largest total size of the rows, as whole numbers, in bits. It bounds the
/// determinant and with it all work.
const MAX_BITS: u64 = 10_000;

pub struct Eliminated {
    pub determinant: Q,
    pub rank: usize,
    /// Present if the rank is full.
    pub inverse: Option<Vec<Vec<Q>>>,
    /// Otherwise factors c, not all zero, for which the sum of c[i] * row i is zero.
    pub relation: Option<Vec<Q>>,
}

/// Fraction-free Gauss-Jordan elimination (Bareiss) of [A | I]. All divisions
/// are exact, so a zero pivot really is zero.
pub fn eliminate(a: &[Vec<Q>]) -> Result<Eliminated, String> {
    let n = a.len();
    // Multiply every row by a factor that makes it whole numbers without a common divisor.
    let mut scale = vec![];
    let mut m: Vec<Vec<BigInt>> = vec![];
    let mut total = 0;
    for (i, row) in a.iter().enumerate() {
        let lcm = row.iter().fold(BigInt::one(), |l, q| l.lcm(q.denom()));
        let mut whole: Vec<BigInt> = row.iter().map(|q| q.numer() * (&lcm / q.denom())).collect();
        let gcd = whole.iter().fold(BigInt::zero(), |g, v| g.gcd(v)).max(BigInt::one());
        whole.iter_mut().for_each(|v| *v /= &gcd);
        total += whole.iter().map(BigInt::bits).max().unwrap_or(0);
        if total > MAX_BITS {
            return Err("The entries have too many different digits or denominators for an exact calculation at this size. Use a smaller matrix, or decimals with fewer digits.".into());
        }
        whole.extend((0..n).map(|j| BigInt::from(u8::from(i == j))));
        scale.push(Q::new(lcm, gcd));
        m.push(whole);
    }
    let (mut previous, mut negative, mut rank) = (BigInt::one(), false, 0);
    for column in 0..n {
        let Some(found) = (rank..n).find(|&i| !m[i][column].is_zero()) else { continue };
        if found != rank {
            m.swap(found, rank);
            negative = !negative;
        }
        let pivot_row = m[rank].clone();
        let pivot = &pivot_row[column];
        for (_, row) in m.iter_mut().enumerate().filter(|(i, _)| *i != rank) {
            let factor = row[column].clone();
            for (v, p) in row.iter_mut().zip(&pivot_row) {
                *v = (&*v * pivot - &factor * p) / &previous;
            }
        }
        previous = pivot.clone();
        rank += 1;
    }
    if rank < n {
        // The rows below the rank are zero; their right half says how that happened.
        let relation = m[rank][n..].iter().zip(&scale).map(|(c, s)| Q::from(c.clone()) * s).collect();
        return Ok(Eliminated { determinant: Q::zero(), rank, inverse: None, relation: Some(relation) });
    }
    let product = scale.iter().fold(Q::one(), |p, s| p * s);
    let determinant = Q::from(if negative { -&previous } else { previous.clone() }) / product;
    let inverse = m.iter().map(|row| row[n..].iter().zip(&scale).map(|(v, s)| Q::new(v * s.numer(), &previous * s.denom())).collect()).collect();
    Ok(Eliminated { determinant, rank, inverse: Some(inverse), relation: None })
}

/// The largest sum of absolute values in a column.
pub fn norm1(a: &[Vec<Q>]) -> Q {
    let column = |j: usize| {
        let lcm = a.iter().fold(BigInt::one(), |l, r| l.lcm(r[j].denom()));
        let sum: BigInt = a.iter().map(|r| r[j].numer().abs() * (&lcm / r[j].denom())).sum();
        Q::new(sum, lcm)
    };
    (0..a.len()).map(column).max().unwrap_or_else(Q::zero)
}

pub struct Step {
    pub operations: Vec<Operation>,
    /// [left | right] after the operations.
    pub matrix: Vec<Vec<Q>>,
}

pub enum Operation {
    Swap(usize, usize),
    /// Row, divisor.
    Divide(usize, Q),
    /// Row, factor, row that is subtracted.
    Subtract(usize, Q, usize),
    NoPivot(usize),
}

/// Gauss-Jordan elimination as taught, one step per column. Stops at a column without pivot.
pub fn steps(a: &[Vec<Q>]) -> Vec<Step> {
    let n = a.len();
    let identity = |i: usize| (0..n).map(move |j| if i == j { Q::one() } else { Q::zero() });
    let mut m: Vec<Vec<Q>> = a.iter().enumerate().map(|(i, r)| r.iter().cloned().chain(identity(i)).collect()).collect();
    let mut out = vec![];
    for k in 0..n {
        let mut operations = vec![];
        let Some(found) = (k..n).find(|&i| !m[i][k].is_zero()) else {
            out.push(Step { operations: vec![Operation::NoPivot(k)], matrix: m });
            return out;
        };
        if found != k {
            m.swap(found, k);
            operations.push(Operation::Swap(k, found));
        }
        let pivot = m[k][k].clone();
        if !pivot.is_one() {
            m[k].iter_mut().for_each(|v| *v /= &pivot);
            operations.push(Operation::Divide(k, pivot));
        }
        let pivot_row = m[k].clone();
        for (i, row) in m.iter_mut().enumerate() {
            let factor = row[k].clone();
            if i == k || factor.is_zero() {
                continue;
            }
            row.iter_mut().zip(&pivot_row).for_each(|(v, p)| *v -= &factor * p);
            operations.push(Operation::Subtract(i, factor, k));
        }
        if !operations.is_empty() {
            out.push(Step { operations, matrix: m.clone() });
        }
    }
    out
}
