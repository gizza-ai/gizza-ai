//! Eigenvalues and eigenvectors of a square matrix of real numbers. The entries are
//! exact fractions, so multiplicities, zeros and "real or complex" are certain.
mod format;
mod num;
mod parse;
mod poly;
mod roots;
mod solve;
#[cfg(test)]
mod tests;
mod vectors;

pub use format::report;
use num::C;
use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::{Signed, Zero};
use solve::{Found, Solver};

pub const MAX_CHARS: usize = 20_000;
pub const MAX_SIZE: usize = 20;
/// Significant digits and power of ten of an entry.
pub const MAX_DIGITS: usize = 30;
pub const MAX_EXPONENT: i64 = 50;
pub const MIN_OUT_DIGITS: u32 = 2;
pub const MAX_OUT_DIGITS: u32 = 15;
pub const DEFAULT_OUT_DIGITS: u32 = 10;
pub const VECTORS: [&str; 3] = ["simple", "unit", "none"];
/// Longest polynomial that is shown.
pub const MAX_POLYNOMIAL_CHARS: usize = 1000;
/// Longest exact trace or determinant.
pub const MAX_EXACT_CHARS: usize = 40;
/// Limit for size times the bits of the largest entry, after all denominators are
/// cleared. It bounds the coefficients of the characteristic polynomial.
const MAX_BITS: u64 = 1_500;
/// Longest whole number in an eigenvector.
const MAX_WHOLE_CHARS: usize = 15;
/// Powers of ten that a JSON number can hold safely.
const MAX_OUT_EXPONENT: u32 = 300;

const UNIT: &str = "length 1, with a positive first nonzero entry.";
const RIGHT_ANGLES: &str = " Eigenvectors of the same eigenvalue are at right angles to each other.";
const WHOLE: &str = "whole numbers without a common divisor, with a positive first nonzero entry.";
const LAST_ONE: &str = "the last nonzero entry is 1.";

pub struct Eigenvalue {
    /// For example "-0.5 + 0.8660254038i".
    pub value: String,
    pub re: f64,
    pub im: f64,
    /// For example "(1 + √5)/2", if it differs from `value`.
    pub exact: Option<String>,
    /// The value has all its digits.
    pub is_exact: bool,
    pub multiplicity: usize,
    /// Number of independent eigenvectors.
    pub geometric: usize,
    pub vectors: Option<Vec<Vec<String>>>,
}

pub struct Eigen {
    pub size: usize,
    pub matrix: Vec<Vec<String>>,
    pub symmetric: bool,
    /// Counted with multiplicity.
    pub real_count: usize,
    pub complex_count: usize,
    /// Real ones in ascending order, then conjugate pairs.
    pub eigenvalues: Vec<Eigenvalue>,
    /// How the eigenvectors are scaled; None if they were not asked for.
    pub vector_scale: Option<String>,
    /// There are as many independent eigenvectors as rows.
    pub diagonalizable: bool,
    pub polynomial: Option<String>,
    pub factored: Option<String>,
    pub trace: String,
    pub determinant: String,
    pub notes: Vec<String>,
}

impl Eigen {
    /// "2 of the 3 eigenvalues are complex and 1 is real."
    pub fn summary(&self) -> String {
        let n = self.size;
        let counted = if self.eigenvalues.len() < n { ", counted with multiplicity" } else { "" };
        match (self.real_count, self.complex_count) {
            (1, 0) => "The only eigenvalue is real.".into(),
            (2, 0) => format!("Both eigenvalues are real{counted}."),
            (_, 0) => format!("All {n} eigenvalues are real{counted}."),
            (0, 2) => "Both eigenvalues are complex: a conjugate pair.".into(),
            (0, _) => format!("All {n} eigenvalues are complex, in conjugate pairs{counted}."),
            (r, c) => format!("{r} eigenvalue{} real and {c} are complex{counted}.", if r == 1 { " is" } else { "s are" }),
        }
    }

    pub fn diagonalizable_text(&self) -> String {
        let independent: usize = self.eigenvalues.iter().map(|e| e.geometric).sum();
        let n = self.size;
        match (self.diagonalizable, self.complex_count) {
            (true, 0) => "yes".into(),
            (true, _) => "yes with complex numbers, no with real numbers only".into(),
            _ => format!("no, the matrix is defective: it has only {independent} independent eigenvector{} instead of {n}", if independent == 1 { "" } else { "s" }),
        }
    }
}

/// `eigenvectors` is one of `VECTORS`; empty means the first one.
pub fn eigen(matrix: &str, eigenvectors: &str, digits: Option<f64>) -> Result<Eigen, String> {
    let digits = digits.unwrap_or(f64::from(DEFAULT_OUT_DIGITS));
    if digits.fract() != 0.0 || !(f64::from(MIN_OUT_DIGITS)..=f64::from(MAX_OUT_DIGITS)).contains(&digits) {
        return Err(format!("digits must be a whole number from {MIN_OUT_DIGITS} to {MAX_OUT_DIGITS}."));
    }
    let digits = digits as usize;
    let (vectors_wanted, unit) = match eigenvectors.trim() {
        "" | "simple" => (true, false),
        "unit" => (true, true),
        "none" => (false, false),
        other => return Err(format!("eigenvectors must be simple, unit or none, not \"{}\".", other.chars().take(30).collect::<String>())),
    };
    let parse::Parsed { values, texts } = parse::parse(matrix)?;
    let n = values.len();
    let (whole, scale) = solve::to_integers(&values);
    let bits = whole.iter().flatten().map(BigInt::bits).max().unwrap_or(0);
    if n as u64 * bits > MAX_BITS {
        return Err("The entries have too many digits, differ too much in size, or have too many different denominators for an exact calculation at this size. Use a smaller matrix, or round the entries to fewer digits.".into());
    }
    let characteristic = solve::characteristic(&whole);

    // Pivots and entries that are this many bits smaller than the others count as zero.
    let mut gap = 128 + 2 * bits as i64;
    let mut attempts = 0;
    let (solver, bases) = loop {
        let need = if vectors_wanted { 2 * gap + 16 } else { 128 };
        let mut solver = Solver::new(&scale, need);
        solver.run(&characteristic)?;
        // Without eigenvectors only the number of them for repeated eigenvalues is needed.
        let wanted = |f: &Found| vectors_wanted || f.multiplicity > 1;
        if let Some(bases) = solver.found.iter().map(|f| if wanted(f) { basis(&whole, f, gap, unit, digits) } else { Some(vec![]) }).collect::<Option<Vec<_>>>() {
            break (solver, bases);
        }
        attempts += 1;
        gap *= 2;
        if attempts > 2 {
            return Err("The eigenvectors could not be determined reliably, because some eigenvalues are extremely close together. Set eigenvectors to none, or use numbers with fewer digits.".into());
        }
    };

    let mut notes = vec![];
    let mut eigenvalues = vec![];
    let (mut long, mut tiny, mut some_whole, mut some_near) = (false, false, false, false);
    for (f, basis) in solver.found.iter().zip(bases) {
        let geometric = basis.len().max(1);
        let (re, im) = (f.re.times(&scale), f.im.times(&scale));
        for lower in [false, true] {
            if lower && im.is_zero() {
                continue;
            }
            let im = if lower { im.times(&-Q::from(BigInt::from(1))) } else { im.clone() };
            let (value, is_exact) = format::complex(&re, &im, digits);
            let mut number = |p: &solve::Part| {
                let x = format::signed(&p.rational(), digits).0.parse::<f64>().unwrap_or(0.0);
                tiny |= !p.is_zero() && !x.is_normal();
                x
            };
            let (re_number, im_number) = (number(&re), number(&im));
            let exact = f.exact.as_ref().map(|(a, b)| if lower { b } else { a }).filter(|t| **t != value && t.chars().count() <= format::MAX_EXACT_CHARS).cloned();
            let vectors = basis.iter().map(|v| {
                let row = v.iter().map(|c| match c {
                    Entry::Whole(k) => k.to_string(),
                    Entry::Near(c) => format::entry(&if lower { c.conj() } else { c.clone() }, digits),
                });
                row.collect::<Vec<_>>()
            });
            let is_whole = basis.iter().flatten().all(|c| matches!(c, Entry::Whole(_)));
            (some_whole, some_near) = (some_whole || is_whole, some_near || !is_whole);
            long |= vectors_wanted && !unit && !is_whole && f.im.is_zero() && matches!(f.re, solve::Part::Exact(_));
            eigenvalues.push(Eigenvalue {
                value,
                re: re_number,
                im: im_number,
                exact,
                is_exact,
                multiplicity: f.multiplicity,
                geometric,
                vectors: vectors_wanted.then(|| vectors.collect()),
            });
        }
    }
    let vector_scale = vectors_wanted.then(|| match (unit, some_whole, some_near) {
        (true, ..) if eigenvalues.iter().any(|e| e.geometric > 1) => format!("{UNIT}{RIGHT_ANGLES}"),
        (true, ..) => UNIT.into(),
        (_, true, false) => WHOLE.into(),
        (_, false, _) => LAST_ONE.into(),
        _ => format!("{WHOLE} If the eigenvector has other entries than whole numbers, {LAST_ONE}"),
    });
    if tiny {
        return Err(format!("Some eigenvalues are not 0 but below 1e-{MAX_OUT_EXPONENT} in size, which is not supported. Scale the entries so that they are closer to 1."));
    }
    if long {
        notes.push(format!("Whole numbers in some eigenvectors would have more than {MAX_WHOLE_CHARS} digits. These eigenvectors are scaled so that the last nonzero entry is 1, and rounded."));
    }
    if eigenvalues.iter().enumerate().any(|(i, r)| eigenvalues[..i].iter().any(|s| s.value == r.value)) {
        notes.push("Some different eigenvalues look equal because they agree in all digits shown.".into());
    }
    if !solver.complete {
        notes.push("The search for exact forms and factors stopped early because of the size of the numbers, so some may be missing.".into());
    }

    // The coefficients of det(λI - A).
    let mut power = Q::from(BigInt::from(1));
    let mut coefficients: Vec<Q> = vec![];
    for c in characteristic.iter().rev() {
        coefficients.push(Q::from(c.clone()) * &power);
        power *= &scale;
    }
    coefficients.reverse();
    let mut factors: Vec<solve::Factor> = solver.factors.into_iter().map(|f| solve::Factor { poly: solve::stretch(&f.poly, &scale), ..f }).collect();
    let short = |t: &String| t.chars().count() <= MAX_POLYNOMIAL_CHARS;
    let polynomial = Some(format::polynomial(&coefficients, 'λ')).filter(short);
    let factored = format::factored(&Q::from(BigInt::from(1)), &mut factors, 'λ').filter(short).filter(|t| polynomial.is_some() && factors.len() + usize::from(t.contains(")^")) > 1);
    if polynomial.is_none() {
        notes.push(format!("The characteristic polynomial is left out because it has more than {MAX_POLYNOMIAL_CHARS} characters."));
    }
    let mut number = |name: &str, q: Q| {
        let text = q.to_string();
        if text.len() <= MAX_EXACT_CHARS {
            return text;
        }
        notes.push(format!("The {name} is rounded to {digits} significant digits."));
        format::signed(&q, digits).0
    };
    let trace = number("trace", -&coefficients[n - 1]);
    let determinant = number("determinant", if n % 2 == 1 { -&coefficients[0] } else { coefficients[0].clone() });
    let count = |real: bool| eigenvalues.iter().filter(|e| (e.im == 0.0) == real).map(|e| e.multiplicity).sum();
    Ok(Eigen {
        size: n,
        symmetric: (0..n).all(|i| (0..i).all(|j| whole[i][j] == whole[j][i])),
        real_count: count(true),
        complex_count: count(false),
        diagonalizable: eigenvalues.iter().map(|e| e.geometric).sum::<usize>() == n,
        matrix: texts,
        eigenvalues,
        vector_scale,
        polynomial,
        factored,
        trace,
        determinant,
        notes,
    })
}

enum Entry {
    Whole(BigInt),
    Near(C),
}

/// Independent eigenvectors for one eigenvalue. None if the precision is too low to
/// tell how many there are.
fn basis(whole: &[Vec<BigInt>], f: &Found, gap: i64, unit: bool, digits: usize) -> Option<Vec<Vec<Entry>>> {
    let near = |v: Vec<Vec<C>>| v.into_iter().map(|v| v.into_iter().map(Entry::Near).collect()).collect();
    // A rational eigenvalue of an integer matrix is a whole number.
    if let (solve::Part::Exact(x), true) = (&f.re, f.im.is_zero()) {
        let basis = vectors::exact_basis(whole, x.numer());
        let prec = digits as u64 * 4 + 64;
        if unit {
            return Some(near(vectors::exact_orthogonal(basis).iter().map(|v| vectors::exact_unit(v, prec)).collect()));
        }
        let row = |v: Vec<BigInt>| -> Vec<Entry> {
            if v.iter().all(|c| c.abs().to_string().len() <= MAX_WHOLE_CHARS) {
                return v.into_iter().map(Entry::Whole).collect();
            }
            let last = v.iter().rev().find(|c| !c.is_zero()).cloned().unwrap_or_default();
            v.into_iter().map(|c| Entry::Near(C { re: num::F::from_q(&Q::new(c, last.clone()), prec), im: num::F::zero() })).collect()
        };
        return Some(basis.into_iter().map(row).collect());
    }
    let prec = 2 * gap as u64 + 64;
    let x = C { re: f.re.float(prec), im: f.im.float(prec) };
    let found = vectors::near_basis(whole, &x, gap, (f.multiplicity == 1).then_some(1))?;
    if found.len() > f.multiplicity {
        return None;
    }
    Some(near(if unit { vectors::near_unit(found, gap) } else { found }))
}
