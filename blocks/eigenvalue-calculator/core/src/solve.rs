//! The eigenvalues of an integer matrix, as certified roots of its exact
//! characteristic polynomial. The search follows blocks/polynomial-roots/core.
use crate::format::{quadratic_exact, signed};
use crate::num::{C, F};
use crate::poly::{degree, exact_div, primitive, rational_roots, split_symmetric, squarefree, Poly};
use crate::roots;
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// A candidate for a whole number must be this close to one, in bits.
const WHOLE_BITS: i64 = 20;

/// A real number that is known exactly or to all bits that were asked for.
#[derive(Clone)]
pub enum Part {
    Exact(Q),
    Near(F),
}

impl Part {
    pub fn rational(&self) -> Q {
        match self {
            Part::Exact(q) => q.clone(),
            Part::Near(f) => f.to_q(),
        }
    }

    pub fn float(&self, prec: u64) -> F {
        match self {
            Part::Exact(q) => F::from_q(q, prec),
            Part::Near(f) => f.clone(),
        }
    }

    pub fn times(&self, s: &Q) -> Part {
        match self {
            Part::Exact(q) => Part::Exact(q * s),
            Part::Near(f) => Part::Near(F::from_q(&(f.to_q() * s), f.m.bits() + 2)),
        }
    }

    pub fn is_zero(&self) -> bool {
        match self {
            Part::Exact(q) => q.is_zero(),
            Part::Near(f) => f.m.is_zero(),
        }
    }
}

/// A real root, or the one of a conjugate pair with a positive imaginary part.
pub struct Found {
    pub re: Part,
    pub im: Part,
    /// Exact forms of this root and of its conjugate, times the scale of the matrix.
    pub exact: Option<(String, String)>,
    pub multiplicity: usize,
}

pub struct Factor {
    pub poly: Poly,
    pub multiplicity: usize,
}

/// The coefficients of det(xI - B), lowest power first (Faddeev-LeVerrier). All
/// divisions are exact.
pub fn characteristic(b: &[Vec<BigInt>]) -> Poly {
    let n = b.len();
    let mut c = vec![BigInt::zero(); n + 1];
    c[n] = BigInt::one();
    // m is B times the previous matrix; the first one is the identity matrix.
    let mut m = b.to_vec();
    for k in 1..=n {
        let trace: BigInt = (0..n).map(|i| &m[i][i]).sum();
        c[n - k] = -trace / BigInt::from(k);
        if k == n {
            break;
        }
        (0..n).for_each(|i| m[i][i] += &c[n - k]);
        m = b
            .iter()
            .map(|row| {
                let mut out = vec![BigInt::zero(); n];
                for (f, other) in row.iter().zip(&m).filter(|(f, _)| !f.is_zero()) {
                    out.iter_mut().zip(other).for_each(|(o, v)| *o += f * v);
                }
                out
            })
            .collect();
    }
    c
}

/// The polynomial whose roots are those of f times s, in lowest terms.
pub fn stretch(f: &Poly, s: &Q) -> Poly {
    let n = degree(f);
    primitive(f.iter().enumerate().map(|(k, c)| c * s.denom().pow(k as u32) * s.numer().pow((n - k) as u32)).collect())
}

/// f(x + t)
fn shifted(f: &Poly, t: &BigInt) -> Poly {
    let mut c = f.clone();
    if !t.is_zero() {
        for i in 0..degree(f) {
            for k in (i..degree(f)).rev() {
                let add = &c[k + 1] * t;
                c[k] += add;
            }
        }
    }
    c
}

/// The whole number next to the mean of the roots.
fn centre(f: &Poly) -> BigInt {
    let n = degree(f);
    let down: BigInt = &f[n] * n;
    let up: BigInt = &down - &f[n - 1] * 2;
    up.div_floor(&(down * 2))
}

pub struct Solver<'a> {
    /// Factor between the integer matrix and the matrix of the user.
    pub scale: &'a Q,
    /// Relative precision of the roots in bits.
    pub need: i64,
    pub budget: u64,
    pub found: Vec<Found>,
    pub factors: Vec<Factor>,
    /// All exact forms were searched for.
    pub complete: bool,
    /// While a factor is solved: its roots are x - offset instead of x.
    offset: BigInt,
    /// Adding the offset has cost too many digits of a real part.
    cancelled: bool,
}

impl<'a> Solver<'a> {
    pub fn new(scale: &'a Q, need: i64) -> Solver<'a> {
        Solver { scale, need, budget: roots::BUDGET, found: vec![], factors: vec![], complete: true, offset: BigInt::zero(), cancelled: false }
    }

    /// Find all roots of a monic polynomial.
    pub fn run(&mut self, f: &Poly) -> Result<(), String> {
        let zeros = f.iter().take_while(|c| c.is_zero()).count();
        if zeros > 0 {
            self.linear(vec![BigInt::zero(), BigInt::one()], zeros);
        }
        for (part, multiplicity) in squarefree(&f[zeros..].to_vec()) {
            let (pairs, others) = split_symmetric(&part);
            self.part(&pairs, true, multiplicity)?;
            self.part(&others, false, multiplicity)?;
        }
        // Equal real parts of different roots may differ in the last bits.
        let key = |r: &Found| {
            let f = |p: &Part| signed(&p.rational(), 12).0.parse::<f64>().unwrap_or(0.0);
            (!r.im.is_zero(), f(&r.re), r.re.rational(), r.im.rational())
        };
        let mut keyed: Vec<_> = std::mem::take(&mut self.found).into_iter().map(|r| (key(&r), r)).collect();
        keyed.sort_by(|(a, _), (b, _)| {
            let close = a.0.cmp(&b.0).then(a.1.total_cmp(&b.1));
            // For complex pairs with the same real part, the imaginary part decides.
            close.then_with(|| if a.0 { a.3.cmp(&b.3) } else { a.2.cmp(&b.2) })
        });
        self.found = keyed.into_iter().map(|(_, r)| r).collect();
        Ok(())
    }

    /// Solve one factor without repeated roots.
    fn part(&mut self, f: &Poly, symmetric: bool, multiplicity: usize) -> Result<(), String> {
        let (linear, mut rest) = rational_roots(f, roots::root_bound(f));
        for poly in linear {
            self.linear(poly, multiplicity);
        }
        // If -z is a root for every root z, there are only even powers: solve for z^2.
        let in_x = |g: &Poly| -> Poly { (0..2 * g.len() - 1).map(|k| if k % 2 == 0 { g[k / 2].clone() } else { BigInt::zero() }).collect() };
        let mut squares: Poly = vec![];
        if symmetric {
            let g: Poly = rest.iter().step_by(2).cloned().collect();
            let (linear, left) = rational_roots(&g, roots::root_bound(&g));
            for poly in linear.iter().map(in_x) {
                self.quadratic(poly, multiplicity);
            }
            rest = in_x(&left);
            squares = left;
        }
        if degree(&rest) == 0 {
            return Ok(());
        }
        if degree(&rest) == 2 {
            self.quadratic(rest, multiplicity);
            return Ok(());
        }
        // Roots that are close together but far from zero need far fewer digits if they
        // are counted from their mean.
        let t = centre(&rest);
        if !symmetric && !t.is_zero() {
            let before = (self.found.len(), self.factors.len());
            let (pairs, others) = split_symmetric(&shifted(&rest, &t));
            self.offset += &t;
            let result = self.part(&pairs, true, multiplicity).and_then(|()| self.part(&others, false, multiplicity));
            self.offset -= &t;
            result?;
            if !self.cancelled {
                return Ok(());
            }
            self.cancelled = false;
            self.found.truncate(before.0);
            self.factors.truncate(before.1);
        }
        // Every root times the leading coefficient is an algebraic integer, so for a
        // rational quadratic factor, lead * (sum or product of its roots) is a whole
        // number. Enough bits make rounding safe.
        let lead = rest[degree(&rest)].clone();
        let size = roots::root_bound(&rest).max(0) + 1;
        let absolute = lead.bits() as i64 + size + WHOLE_BITS + 3;
        let need = self.need;
        let solved = if symmetric {
            // The error of a square root is the error of the square over 2|z|.
            let reversed: Poly = squares.iter().rev().cloned().collect();
            let smallest = roots::root_bound(&reversed).max(0) / 2 + 1;
            roots::solve(&squares, true, need + 2, absolute + smallest, &mut self.budget).map(|(roots, complete)| {
                let prec = (absolute + size + need) as u64 + 64;
                let both = |w: &C| {
                    let z = w.sqrt(prec);
                    [C { re: z.re.neg(), im: z.im.neg() }, z]
                };
                (roots.iter().flat_map(both).collect(), complete)
            })
        } else {
            roots::solve(&rest, false, need, absolute, &mut self.budget)
        };
        let (roots, complete): (Vec<C>, bool) =
            solved.ok_or("This matrix takes too long: some eigenvalues are extremely close together, or the matrix and its numbers are very large. Use a smaller matrix or numbers with fewer digits.")?;
        self.complete &= complete;

        let (real, other): (Vec<C>, Vec<C>) = roots.into_iter().partition(|z| z.im.m.is_zero());
        let (upper, lower): (Vec<C>, Vec<C>) = other.into_iter().partition(|z| z.im.m.is_positive());
        if upper.len() != lower.len() {
            return Err("The complex eigenvalues could not be paired. Use a smaller matrix or numbers with fewer digits.".into());
        }
        let prec = (absolute + size + 64) as u64 + lead.bits();
        let mut divide = |a: &C, b: &C| -> bool {
            let Some(guess) = roots::quadratic(a, b, &lead, WHOLE_BITS - 2, prec).filter(|_| complete) else { return false };
            let poly = primitive(guess);
            let Some(q) = exact_div(&rest, &poly) else { return false };
            rest = q;
            self.quadratic(poly, multiplicity);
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
            self.factors.push(Factor { poly: shifted(&rest, &-&self.offset), multiplicity });
        }
        let part = |x: F| if x.m.is_zero() { Part::Exact(Q::zero()) } else { Part::Near(x) };
        let real = real.into_iter().zip(used).filter(|(_, used)| !used).map(|(z, _)| z);
        let offset = F { m: self.offset.clone(), e: 0 };
        for mut z in real.chain(upper) {
            if !self.offset.is_zero() {
                z.re = z.re.add(&offset, need as u64 + 64 + self.offset.bits());
                self.cancelled |= z.re.to_x().abs().less(offset.to_x().abs().scale2(-need / 2));
            }
            self.found.push(Found { re: part(z.re), im: part(z.im), exact: None, multiplicity });
        }
        Ok(())
    }

    fn linear(&mut self, poly: Poly, multiplicity: usize) {
        let poly = shifted(&poly, &-&self.offset);
        let root = Q::new(-&poly[0], poly[1].clone());
        let text = (&root * self.scale).to_string();
        self.found.push(Found { re: Part::Exact(root), im: Part::Exact(Q::zero()), exact: Some((text.clone(), text)), multiplicity });
        self.factors.push(Factor { poly, multiplicity });
    }

    /// Roots of an irreducible a*x^2 + b*x + c, from the quadratic formula.
    fn quadratic(&mut self, f: Poly, multiplicity: usize) {
        let f = shifted(&f, &-&self.offset);
        let shown = stretch(&f, self.scale);
        let text = |plus| quadratic_exact(&shown[2], &shown[1], &(&shown[1] * &shown[1] - &shown[2] * &shown[0] * 4), plus);
        let (a, b, c) = (&f[2], &f[1], &f[0]);
        let twice: BigInt = a * 2;
        let disc: BigInt = b * b - a * c * 4;
        let middle = Q::new(-b, twice.clone());
        let root = disc.abs().sqrt();
        let is_square = &root * &root == disc.abs();
        let need = self.need as u64 + 32;
        let h = if is_square {
            Q::new(root, twice)
        } else {
            // Enough extra bits for the subtraction in (-b - sqrt(D)) / 2a.
            let extra = need + 2 * (disc.bits() + b.bits() + twice.bits());
            Q::new((disc.abs() << (2 * extra)).sqrt(), twice << extra)
        };
        let near = |q: Q| if is_square { Part::Exact(q) } else { Part::Near(F::from_q(&q, need)) };
        if disc.is_negative() {
            let exact = text(true).zip(text(false));
            self.found.push(Found { re: Part::Exact(middle), im: near(h), exact, multiplicity });
        } else {
            for (step, plus) in [(h.clone(), true), (-h, false)] {
                let exact = text(plus).map(|t| (t.clone(), t));
                self.found.push(Found { re: near(&middle + step), im: Part::Exact(Q::zero()), exact, multiplicity });
            }
        }
        self.factors.push(Factor { poly: f, multiplicity });
    }
}

/// The matrix as scale * whole numbers without a common divisor.
pub fn to_integers(a: &[Vec<Q>]) -> (Vec<Vec<BigInt>>, Q) {
    let lcm = a.iter().flatten().fold(BigInt::one(), |l, q| l.lcm(q.denom()));
    let mut b: Vec<Vec<BigInt>> = a.iter().map(|r| r.iter().map(|q| q.numer() * (&lcm / q.denom())).collect()).collect();
    let gcd = b.iter().flatten().fold(BigInt::zero(), |g, v| g.gcd(v));
    if gcd.is_zero() {
        return (b, Q::one());
    }
    b.iter_mut().flatten().for_each(|v| *v /= &gcd);
    (b, Q::new(gcd, lcm))
}
