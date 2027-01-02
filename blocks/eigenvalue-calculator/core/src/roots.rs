//! Copy of blocks/polynomial-roots/core/src/roots.rs, which is private there.
//! Certified roots of a polynomial without repeated roots. The Aberth-Ehrlich
//! iteration finds all roots at once; Smith's discs (B. T. Smith, 1970) then
//! bound the error. The precision doubles until every requested digit is proved.
use crate::num::{log2, C, F, X};
use crate::poly::{degree, derivative, Poly};
use num_bigint::BigInt;
use num_traits::Zero;

const MAX_SWEEPS: usize = 200;
/// Work allowed for one polynomial, in the unit of `Solver::cost`. This keeps the
/// slowest cases near ten seconds in an interpreter for WebAssembly.
const COST_BASE: u64 = 100;
pub const BUDGET: u64 = 15_000_000;

/// Starting points from the Newton polygon of the coefficient sizes (Bini, 1996).
fn start(f: &Poly) -> Vec<X> {
    let points: Vec<(f64, f64)> =
        f.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(k, c)| (k as f64, log2(c))).collect();
    let mut hull: Vec<(f64, f64)> = vec![];
    for p in points {
        while let [.., a, b] = hull[..] {
            if (b.1 - a.1) * (p.0 - a.0) > (p.1 - a.1) * (b.0 - a.0) {
                break;
            }
            hull.pop();
        }
        hull.push(p);
    }
    let mut z = vec![];
    for (side, w) in hull.windows(2).enumerate() {
        let count = (w[1].0 - w[0].0) as usize;
        let size = X::exp2((w[0].1 - w[1].1) / count as f64);
        for j in 0..count {
            let angle = std::f64::consts::TAU * j as f64 / count as f64 + 0.7 + side as f64;
            z.push(X::new(angle.cos(), angle.sin(), 0).mul(size));
        }
    }
    z
}

/// Horner's rule; coefficients lowest power first.
fn eval_x(f: &[X], z: X) -> X {
    f.iter().rev().fold(X::ZERO, |s, c| s.mul(z).add(*c))
}

fn eval_c(f: &[F], z: &C, prec: u64) -> C {
    f.iter().rev().fold(C { re: F::zero(), im: F::zero() }, |s, c| {
        let mut t = s.mul(z, prec);
        t.re = t.re.add(c, prec);
        t
    })
}

/// Sum of 1 / (z_i - z_j), or None if two points coincide.
fn repulsion(diffs: impl Iterator<Item = X>) -> Option<X> {
    let mut sum = X::ZERO;
    for d in diffs {
        if d.is_zero() {
            return None;
        }
        sum = sum.add(X::ONE.div(d));
    }
    Some(sum)
}

/// A small push for a point where the step is undefined.
fn nudge(z: X) -> X {
    z.mul(X::new(0.7, 0.4, -20))
}

struct Solver {
    f: Poly,
    fx: Vec<X>,
    dx: Vec<X>,
    size: Vec<X>,
}

impl Solver {
    fn new(f: &Poly) -> Solver {
        let fx: Vec<X> = f.iter().map(X::from_int).collect();
        Solver {
            size: fx.iter().map(|c| c.abs()).collect(),
            dx: derivative(f).iter().map(X::from_int).collect(),
            fx,
            f: f.clone(),
        }
    }

    /// Approximate cost of one step for one root.
    fn cost(&self, prec: u64) -> u64 {
        let limbs = prec / 32;
        self.fx.len() as u64 * (COST_BASE + limbs * limbs)
    }

    /// Bound for the rounding error of Horner's rule with `prec` bits.
    fn noise(&self, z: X, prec: u64) -> X {
        let steps = X::new(64.0 * (self.fx.len() + 1) as f64, 0.0, -(prec as i64));
        eval_x(&self.size, z.abs()).mul(steps)
    }

    /// Fast first pass in f64 arithmetic.
    fn rough(&self, z: &mut [X]) {
        let mut settled = vec![false; z.len()];
        for _ in 0..MAX_SWEEPS {
            for i in 0..z.len() {
                if settled[i] {
                    continue;
                }
                let p = eval_x(&self.fx, z[i]);
                if p.abs().less(self.noise(z[i], 53)) {
                    settled[i] = true;
                    continue;
                }
                let sum = repulsion((0..z.len()).filter(|&j| j != i).map(|j| z[i].add(z[j].neg())));
                let slope = sum.map(|s| eval_x(&self.dx, z[i]).add(p.mul(s).neg()));
                let step = slope.filter(|s| !s.is_zero()).map_or(nudge(z[i]), |s| p.div(s));
                z[i] = z[i].add(step.neg());
            }
            if settled.iter().all(|s| *s) {
                break;
            }
        }
    }

    /// Improve the points at `prec` bits and return an error bound for each.
    /// None if the budget runs out.
    fn refine(&self, z: &mut [C], prec: u64, budget: &mut u64) -> Option<Vec<X>> {
        let to_f = |p: &Poly| -> Vec<F> { p.iter().map(|c| F::round(c.clone(), 0, prec)).collect() };
        let (f, d) = (to_f(&self.f), to_f(&derivative(&self.f)));
        let n = z.len();
        let mut bound: Vec<Option<X>> = vec![None; n];
        for sweep in 0..=MAX_SWEEPS {
            for i in 0..n {
                if bound[i].is_some() {
                    continue;
                }
                *budget = budget.checked_sub(self.cost(prec))?;
                let p = eval_c(&f, &z[i], prec);
                let noise = self.noise(z[i].to_x(), prec);
                let size = p.to_x().abs();
                if size.less(noise) || sweep == MAX_SWEEPS {
                    bound[i] = Some(size.add(noise));
                    continue;
                }
                let sum = repulsion((0..n).filter(|&j| j != i).map(|j| z[i].sub(&z[j], prec).to_x()));
                let slope = sum.map(|s| eval_c(&d, &z[i], prec).sub(&p.mul(&s.to_c(), prec), prec));
                let step = match slope {
                    Some(s) if !s.is_zero() => p.div(&s, prec),
                    _ => nudge(z[i].to_x()).to_c(),
                };
                z[i] = z[i].sub(&step, prec);
            }
            if bound.iter().all(Option::is_some) {
                break;
            }
        }
        let lead = self.fx[n].abs();
        let radius = |i: usize| {
            let others = (0..n).filter(|&j| j != i);
            let product = others.fold(lead, |s, j| s.mul(z[i].sub(&z[j], prec).to_x().abs()));
            if product.is_zero() {
                return X::exp2(1e9);
            }
            // 1.01 covers the f64 rounding in this bound.
            bound[i].unwrap_or(X::ONE).div(product).mul(X::new(1.01 * n as f64, 0.0, 0))
        };
        Some((0..n).map(radius).collect())
    }
}

/// Decide which parts are exactly zero and whether every digit is proved.
/// A part that is exactly zero becomes zero. None means that more precision is needed.
fn certify(z: &[C], r: &[X], squared: bool, need: i64, prec: u64) -> Option<Vec<C>> {
    let apart = |a: &C, i: usize, j: usize| {
        r[i].add(r[j]).mul(X::new(1.01, 0.0, 0)).less(a.sub(&z[j], prec).to_x().abs())
    };
    let alone = |a: &C, i: usize| (0..z.len()).all(|j| j == i || apart(a, i, j));
    let mut out = vec![];
    for i in 0..z.len() {
        if !alone(&z[i], i) {
            return None;
        }
        let mut root = z[i].clone();
        let small = |part: &F| !r[i].less(part.to_x().abs().scale2(-need));
        // The conjugate of a root is a root too. If the mirrored disc meets no
        // other disc, the root is its own mirror image, so it is real.
        if small(&root.im) {
            if !alone(&root.conj(), i) {
                return None;
            }
            root.im = F::zero();
        }
        if small(&root.re) && !(squared && r[i].less(root.to_x().abs().scale2(-need))) {
            return None;
        }
        out.push(root);
    }
    Some(out)
}

/// All roots of `f`, which has no repeated root and no root at zero. Both parts of
/// each root get a relative error below 2^-need; with `squared`, the square root
/// will be taken, so the real part only needs it relative to the whole root.
/// The flag says that the error is also below 2^-absolute.
/// None if the budget runs out before `need` is reached.
pub fn solve(f: &Poly, squared: bool, need: i64, absolute: i64, budget: &mut u64) -> Option<(Vec<C>, bool)> {
    if degree(f) == 0 {
        return Some((vec![], true));
    }
    let solver = Solver::new(f);
    let mut z = start(f);
    solver.rough(&mut z);
    let mut z: Vec<C> = z.into_iter().map(X::to_c).collect();
    let mut enough = None;
    let mut prec = 128;
    loop {
        let Some(r) = solver.refine(&mut z, prec, budget) else { return enough };
        if let Some(roots) = certify(&z, &r, squared, need, prec) {
            if r.iter().all(|r| r.less(X { re: 1.0, im: 0.0, e: -absolute })) {
                return Some((roots, true));
            }
            enough = Some((roots, false));
        }
        prec *= 2;
    }
}

/// lead * x as a whole number, if it is within 2^-bits of one.
fn whole(x: &F, lead: &BigInt, bits: i64, prec: u64) -> Option<BigInt> {
    let y = x.mul(&F { m: lead.clone(), e: 0 }, prec);
    let n = y.nearest();
    let gap = y.add(&F { m: -&n, e: 0 }, prec).to_x().abs();
    gap.less(X { re: 1.0, im: 0.0, e: -bits }).then_some(n)
}

/// The quadratic lead * (x - a)(x - b) in whole numbers, for two real roots or,
/// with b = conj(a), for a conjugate pair.
pub fn quadratic(a: &C, b: &C, lead: &BigInt, bits: i64, prec: u64) -> Option<Poly> {
    let sum = whole(&a.re.add(&b.re, prec), lead, bits, prec)?;
    let product = whole(&a.mul(b, prec).re, lead, bits, prec)?;
    Some(vec![product, -sum, lead.clone()])
}

/// log2 of a bound for the size of every root (Fujiwara, 1916), rounded up.
pub fn root_bound(f: &Poly) -> i64 {
    let n = degree(f);
    let lead = f.last().map_or(0.0, log2);
    let size = |(k, c): (usize, &BigInt)| (log2(c) - lead) / (n - k) as f64;
    let largest = f[..n].iter().enumerate().filter(|(_, c)| !c.is_zero()).map(size).fold(f64::MIN, f64::max);
    (largest + 2.0).ceil() as i64
}
