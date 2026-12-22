//! polynomial-roots core: all real and complex roots of a polynomial with real
//! coefficients. Coefficients are kept as exact fractions. Repeated roots are
//! split off exactly, the rest is solved with proved error bounds, and roots of
//! linear and quadratic factors are also given in exact form.
mod format;
mod num;
mod parse;
mod poly;
mod roots;
#[cfg(test)]
mod tests;

pub use format::report;
use format::{factored, polynomial, quadratic_exact, value_of};
use num::{C, F};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};
pub use parse::{MAX_DIGITS, MAX_EXPONENT};
use poly::{degree, exact_div, primitive, rational_roots, split_symmetric, squarefree, Poly};
use std::cmp::Ordering;

pub const MAX_CHARS: usize = 5000;
pub const MAX_DEGREE: usize = 100;
pub const DEFAULT_DIGITS: u32 = 10;
pub const MIN_ROOT_DIGITS: u32 = 3;
pub const MAX_ROOT_DIGITS: u32 = 50;

/// Largest size of a coefficient after all denominators are cleared.
const MAX_INTEGER_BITS: u64 = 4000;
/// A candidate for a whole number must be this close to one, in bits.
const WHOLE_BITS: i64 = 20;

#[derive(Debug)]
pub struct Root {
    /// For example "-0.5 + 0.8660254038i".
    pub value: String,
    pub re: f64,
    pub im: f64,
    pub multiplicity: usize,
    /// For example "(-1 + i√3)/2", for roots of linear and quadratic factors.
    pub exact: Option<String>,
    /// The value has all its digits, so it is not rounded.
    pub is_exact: bool,
}

impl Root {
    pub fn is_real(&self) -> bool {
        !self.value.ends_with('i')
    }
}

#[derive(Debug)]
pub struct Solution {
    pub polynomial: String,
    pub variable: char,
    pub degree: usize,
    /// Counted with multiplicity.
    pub real_count: usize,
    pub complex_count: usize,
    /// Real roots in ascending order, then conjugate pairs.
    pub roots: Vec<Root>,
    pub factored: Option<String>,
    pub notes: Vec<String>,
}

/// A real number that is known exactly or to all requested digits.
#[derive(Clone)]
enum Part {
    Exact(Q),
    Near(F),
}

struct Found {
    re: Part,
    im: Part,
    exact: Option<String>,
    multiplicity: usize,
}

struct Factor {
    poly: Poly,
    multiplicity: usize,
}

fn to_q(f: &F) -> Q {
    let scale = BigInt::one() << f.e.unsigned_abs();
    if f.e < 0 { Q::new(f.m.clone(), scale) } else { Q::from(&f.m * scale) }
}

impl Part {
    fn rational(&self) -> Q {
        match self {
            Part::Exact(q) => q.clone(),
            Part::Near(f) => to_q(f),
        }
    }
}

/// `order` is "highest-first" (default) or "lowest-first"; `digits` are significant digits.
pub fn solve(input: &str, order: &str, digits: Option<f64>) -> Result<Solution, String> {
    let lowest_first = match order.trim() {
        "" | "highest-first" => false,
        "lowest-first" => true,
        other => return Err(format!("order must be highest-first or lowest-first, not \"{}\".", other.chars().take(30).collect::<String>())),
    };
    let digits = digits.unwrap_or(DEFAULT_DIGITS.into());
    if digits.fract() != 0.0 || !(f64::from(MIN_ROOT_DIGITS)..=f64::from(MAX_ROOT_DIGITS)).contains(&digits) {
        return Err(format!("digits must be a whole number from {MIN_ROOT_DIGITS} to {MAX_ROOT_DIGITS}."));
    }
    let digits = digits as u32;
    let parsed = parse::parse(input, lowest_first)?;
    let (mut c, v) = (parsed.coefficients, parsed.variable);
    let given = c.len();
    while c.last().is_some_and(Zero::is_zero) {
        c.pop();
    }
    match c.len() {
        0 => return Err("All coefficients are zero, so every number is a root.".into()),
        1 if given > 1 || !parsed.is_list => {
            return Err(format!("The polynomial is the constant {}, so it has no roots.", polynomial(&c, v)));
        }
        1 => return Err("One number is not enough. Enter all coefficients from the highest power to the constant, with 0 for missing powers: 1, 0, -2 means x^2 - 2.".into()),
        _ => {}
    }
    let mut notes = vec![];
    if parsed.is_list && c.len() < given {
        notes.push(format!("The coefficient of the highest power is 0, so the degree is {} and not {}.", c.len() - 1, given - 1));
    }

    let denominator = c.iter().fold(BigInt::one(), |l, q| l.lcm(q.denom()));
    let scaled: Poly = c.iter().map(|q| q.numer() * (&denominator / q.denom())).collect();
    let whole = primitive(scaled);
    if whole.iter().any(|c| c.bits() > MAX_INTEGER_BITS) {
        return Err("The coefficients differ too much in size or have too many different denominators. Use fewer digits or numbers closer in size.".into());
    }

    let mut found: Vec<Found> = vec![];
    let mut factors: Vec<Factor> = vec![];
    let zeros = whole.iter().take_while(|c| c.is_zero()).count();
    if zeros > 0 {
        let zero = || Part::Exact(Q::zero());
        found.push(Found { re: zero(), im: zero(), exact: None, multiplicity: zeros });
        factors.push(Factor { poly: vec![BigInt::zero(), BigInt::one()], multiplicity: zeros });
    }
    let (mut complete, mut budget) = (true, roots::BUDGET);
    for (part, multiplicity) in squarefree(&whole[zeros..].to_vec()) {
        let (pairs, others) = split_symmetric(&part);
        for (f, symmetric) in [(pairs, true), (others, false)] {
            complete &= solve_part(&f, symmetric, multiplicity, digits, &mut budget, &mut found, &mut factors)?;
        }
    }
    if !complete {
        notes.push("The search for exact forms and factors stopped early because of the size of the coefficients, so some may be missing.".into());
    }

    let sum = |real: bool| found.iter().filter(|r| r.im.rational().is_zero() == real).map(|r| r.multiplicity).sum();
    let (real_count, complex_count) = (sum(true), sum(false));
    let mut keyed: Vec<((Q, Q), Found)> = found.into_iter().map(|r| ((r.re.rational(), r.im.rational()), r)).collect();
    keyed.sort_by(|((ar, ai), _), ((br, bi), _)| {
        ai.is_zero()
            .cmp(&bi.is_zero())
            .reverse()
            .then_with(|| compare_near(ar, br))
            .then_with(|| ai.abs().cmp(&bi.abs()))
            .then_with(|| bi.cmp(ai))
    });
    let roots: Vec<Root> = keyed.into_iter().map(|(_, r)| value_of(r, digits as usize)).collect();
    if roots.iter().enumerate().any(|(i, r)| roots[..i].iter().any(|s| s.value == r.value)) {
        notes.push("Some different roots look equal because they agree in all digits shown. Ask for more digits to tell them apart.".into());
    }
    let lead = c[c.len() - 1].clone();
    Ok(Solution {
        polynomial: polynomial(&c, v),
        variable: v,
        degree: c.len() - 1,
        real_count,
        complex_count,
        factored: factored(&lead, &mut factors, v),
        roots,
        notes,
    })
}

/// Real parts of a conjugate pair are equal, but computed ones differ in the last bits.
fn compare_near(a: &Q, b: &Q) -> Ordering {
    let size = a.abs().max(b.abs());
    if (a - b).abs() * (BigInt::one() << 40u32) <= size { Ordering::Equal } else { a.cmp(b) }
}

/// Solve one factor without repeated roots. Returns false if exact forms were not searched to the end.
fn solve_part(f: &Poly, symmetric: bool, multiplicity: usize, digits: u32, budget: &mut u64, found: &mut Vec<Found>, factors: &mut Vec<Factor>) -> Result<bool, String> {
    let (linear, mut rest) = rational_roots(f, roots::root_bound(f));
    for poly in linear {
        push_linear(&poly, multiplicity, found);
        factors.push(Factor { poly, multiplicity });
    }
    // If -z is a root for every root z, there are only even powers: solve for z^2.
    let in_x = |g: &Poly| -> Poly { (0..2 * g.len() - 1).map(|k| if k % 2 == 0 { g[k / 2].clone() } else { BigInt::zero() }).collect() };
    let mut squares: Poly = vec![];
    if symmetric {
        let g: Poly = rest.iter().step_by(2).cloned().collect();
        let (linear, left) = rational_roots(&g, roots::root_bound(&g));
        for poly in linear.iter().map(in_x) {
            push_quadratic(&poly, multiplicity, found, digits);
            factors.push(Factor { poly, multiplicity });
        }
        rest = in_x(&left);
        squares = left;
    }
    if degree(&rest) == 0 {
        return Ok(true);
    }
    if degree(&rest) == 2 {
        push_quadratic(&rest, multiplicity, found, digits);
        factors.push(Factor { poly: rest, multiplicity });
        return Ok(true);
    }
    // Every root times the leading coefficient is an algebraic integer, so for a
    // rational quadratic factor, lead * (sum or product of its roots) is a whole
    // number. Enough bits make rounding safe.
    let lead = rest[degree(&rest)].clone();
    let size = roots::root_bound(&rest).max(0) + 1;
    let absolute = lead.bits() as i64 + size + WHOLE_BITS + 3;
    let need = (f64::from(digits) * std::f64::consts::LOG2_10).ceil() as i64 + 14;
    let solved = if symmetric {
        // The error of a square root is the error of the square over 2|z|.
        let reversed: Poly = squares.iter().rev().cloned().collect();
        let smallest = roots::root_bound(&reversed).max(0) / 2 + 1;
        roots::solve(&squares, true, need + 2, absolute + smallest, budget).map(|(roots, complete)| {
            let prec = (absolute + size + need) as u64 + 64;
            let both = |w: &C| {
                let z = w.sqrt(prec);
                [C { re: z.re.neg(), im: z.im.neg() }, z]
            };
            (roots.iter().flat_map(both).collect(), complete)
        })
    } else {
        roots::solve(&rest, false, need, absolute, budget)
    };
    let (roots, complete): (Vec<C>, bool) = solved.ok_or("This polynomial takes too long: some roots are extremely close together, or the degree and the coefficients are very large. Use a lower degree or coefficients with fewer digits.",
    )?;

    let (real, other): (Vec<C>, Vec<C>) = roots.into_iter().partition(|z| z.im.m.is_zero());
    let (upper, lower): (Vec<C>, Vec<C>) = other.into_iter().partition(|z| z.im.m.is_positive());
    if upper.len() != lower.len() {
        return Err("The roots could not be paired. Use a lower degree or simpler coefficients.".into());
    }
    let prec = (absolute + size + 64) as u64 + lead.bits();
    let mut divide = |a: &C, b: &C| -> bool {
        let Some(guess) = roots::quadratic(a, b, &lead, WHOLE_BITS - 2, prec).filter(|_| complete) else { return false };
        let poly = primitive(guess);
        let Some(q) = exact_div(&rest, &poly) else { return false };
        rest = q;
        push_quadratic(&poly, multiplicity, found, digits);
        factors.push(Factor { poly, multiplicity });
        true
    };
    let mut used = vec![false; real.len()];
    for i in 0..real.len() {
        for j in i + 1..real.len() {
            if !used[i] && !used[j] && divide(&real[i], &real[j]) {
                (used[i], used[j]) = (true, true);
            }
        }
    }
    let upper: Vec<C> = upper.into_iter().filter(|z| !divide(z, &z.conj())).collect();

    if degree(&rest) > 0 {
        factors.push(Factor { poly: rest, multiplicity });
    }
    let part = |x: F| if x.m.is_zero() { Part::Exact(Q::zero()) } else { Part::Near(x) };
    for (z, _) in real.into_iter().zip(used).filter(|(_, used)| !used) {
        found.push(Found { re: part(z.re), im: Part::Exact(Q::zero()), exact: None, multiplicity });
    }
    for z in upper {
        for w in [z.conj(), z] {
            found.push(Found { re: part(w.re), im: Part::Near(w.im), exact: None, multiplicity });
        }
    }
    Ok(complete)
}

fn push_linear(f: &Poly, multiplicity: usize, found: &mut Vec<Found>) {
    let root = Q::new(-&f[0], f[1].clone());
    let exact = (!root.is_integer()).then(|| root.to_string());
    found.push(Found { re: Part::Exact(root), im: Part::Exact(Q::zero()), exact, multiplicity });
}

/// Roots of an irreducible a*x^2 + b*x + c, from the quadratic formula.
fn push_quadratic(f: &Poly, multiplicity: usize, found: &mut Vec<Found>, digits: u32) {
    let (a, b, c) = (&f[2], &f[1], &f[0]);
    let twice: BigInt = a * 2;
    let disc: BigInt = b * b - a * c * 4;
    let middle = Q::new(-b, twice.clone());
    let root = disc.abs().sqrt();
    let is_square = &root * &root == disc.abs();
    let h = if is_square {
        Q::new(root, twice)
    } else {
        // Enough extra bits for the subtraction in (-b - sqrt(D)) / 2a.
        let extra = u64::from(digits) * 4 + 64 + 2 * (disc.bits() + b.bits() + twice.bits());
        Q::new((disc.abs() << (2 * extra)).sqrt(), twice << extra)
    };
    let near = |q: Q| if is_square { Part::Exact(q) } else { Part::Near(from_q(&q, u64::from(digits) * 4 + 64)) };
    for (sign, plus) in [(Q::one(), true), (-Q::one(), false)] {
        let exact = quadratic_exact(a, b, &disc, plus);
        let step = &h * &sign;
        let (re, im) = if disc.is_negative() {
            (Part::Exact(middle.clone()), near(step))
        } else {
            (near(&middle + step), Part::Exact(Q::zero()))
        };
        found.push(Found { re, im, exact, multiplicity });
    }
}

fn from_q(q: &Q, prec: u64) -> F {
    let shift = (prec + q.denom().bits()).saturating_sub(q.numer().bits());
    F::round((q.numer() << shift) / q.denom(), -(shift as i64), prec)
}
