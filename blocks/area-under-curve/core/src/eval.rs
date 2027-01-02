//! Values of a formula with their slope and a limit for the rounding error.
//!
//! The formula becomes a list of steps; each step has a slot. Some slots are watched: where they
//! are zero or turn around, the function can have a pole, a corner or a narrow peak.
use crate::ast::{Ast, F};
use std::cell::{Cell, RefCell};
use std::f64::consts::PI;

const EPS: f64 = f64::EPSILON;

#[derive(Clone, Copy, Debug, Default)]
pub struct V {
    pub v: f64,
    /// Slope.
    pub d: f64,
    /// Largest rounding error. With v = NaN: 0 if there is no real value, infinite if the
    /// numbers ran out of range or it is 0/0.
    pub e: f64,
}

impl V {
    fn exact(v: f64) -> V {
        V { v, d: 0.0, e: 0.0 }
    }
    const NONE: V = V { v: f64::NAN, d: f64::NAN, e: 0.0 };
    /// sqrt(-1), ln(-2): outside the domain.
    pub fn outside(&self) -> bool {
        self.v.is_nan() && self.e == 0.0
    }
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Const(V),
    X,
    Neg(usize),
    Add(usize, usize),
    Sub(usize, usize),
    Mul(usize, usize),
    Div(usize, usize),
    /// Fraction p/q as the exponent.
    Fraction(usize, i64, i64),
    Pow(usize, usize),
    Call(F, usize),
    /// 1 - |u|
    Rim(usize),
}

/// Extra time of sin and the like for a large angle.
const FAR: u64 = 40;

impl Op {
    /// Time in the command line, compared with an addition.
    fn cost(&self) -> u64 {
        match self {
            Op::Const(_) | Op::X | Op::Neg(_) | Op::Add(..) | Op::Sub(..) | Op::Mul(..) | Op::Div(..) | Op::Rim(_) => 1,
            Op::Call(F::Abs | F::Sqrt, _) => 1,
            Op::Fraction(_, _, 1) => 2,
            Op::Fraction(..) | Op::Call(..) => 8,
            Op::Pow(..) => 12,
        }
    }
}

pub struct Func {
    ops: Vec<Op>,
    pub watched: Vec<usize>,
    slots: RefCell<Vec<V>>,
    /// Time up to and with each slot, in simple steps.
    cost: Vec<u64>,
    /// Simple steps done so far, to limit the work.
    pub work: Cell<u64>,
    /// Number of x at which the whole function was calculated.
    pub points: Cell<u64>,
    /// An odd root of a negative number was taken.
    pub odd_root: Cell<bool>,
}

/// A number as written: decimals are rounded, whole numbers are not.
fn number(v: f64) -> V {
    V { v, d: 0.0, e: if v.fract() == 0.0 && v.abs() < 9e15 { 0.0 } else { EPS / 2.0 * v.abs() } }
}

fn nan(parts: &[V]) -> V {
    let outside = parts.iter().any(V::outside);
    V { v: f64::NAN, d: f64::NAN, e: if outside { 0.0 } else { f64::INFINITY } }
}

/// Result of a step: keeps the kind of NaN, and adds the rounding of the step itself.
fn done(v: f64, d: f64, e: f64, parts: &[V]) -> V {
    if v.is_nan() {
        return nan(parts);
    }
    V { v, d, e: if e.is_nan() { f64::INFINITY } else { e + EPS * v.abs() } }
}

/// Products that are almost too small to be stored lose their digits.
fn tiny(v: f64, a: f64, b: f64) -> f64 {
    if v.abs() < 1e-305 && a != 0.0 && b != 0.0 && a.is_finite() && b.is_finite() { 5e-324 } else { 0.0 }
}

fn call(f: F, a: V) -> V {
    if a.v.is_nan() {
        return a;
    }
    let x = a.v;
    // A value just outside the domain because of rounding is on its edge.
    let clamp = |low: f64, high: f64| if x < low && x >= low - a.e { low } else if x > high && x <= high + a.e { high } else { x };
    let (v, slope) = match f {
        F::Sqrt => {
            let x = clamp(0.0, f64::INFINITY);
            (x.sqrt(), 0.5 / x.sqrt())
        }
        F::Cbrt => (x.cbrt(), 1.0 / (3.0 * x.cbrt().powi(2))),
        F::Abs => (x.abs(), if x < 0.0 { -1.0 } else { 1.0 }),
        F::Exp => (x.exp(), x.exp()),
        F::Ln => (x.ln(), 1.0 / x),
        F::Log10 => (x.log10(), 1.0 / (x * std::f64::consts::LN_10)),
        F::Log2 => (x.log2(), 1.0 / (x * std::f64::consts::LN_2)),
        F::Sin => (x.sin(), x.cos()),
        F::Cos => (x.cos(), -x.sin()),
        F::Tan => (x.tan(), 1.0 + x.tan().powi(2)),
        F::Sec => (1.0 / x.cos(), x.tan() / x.cos()),
        F::Csc => (1.0 / x.sin(), -x.cos() / x.sin().powi(2)),
        F::Cot => (x.cos() / x.sin(), -1.0 / x.sin().powi(2)),
        F::Asin => {
            let x = clamp(-1.0, 1.0);
            (x.asin(), 1.0 / (1.0 - x * x).sqrt())
        }
        F::Acos => {
            let x = clamp(-1.0, 1.0);
            (x.acos(), -1.0 / (1.0 - x * x).sqrt())
        }
        F::Atan => (x.atan(), 1.0 / (1.0 + x * x)),
        F::Sinh => (x.sinh(), x.cosh()),
        F::Cosh => (x.cosh(), x.sinh()),
        F::Tanh => (x.tanh(), x.cosh().powi(-2)),
        F::Sech => (1.0 / x.cosh(), -x.tanh() / x.cosh()),
        F::Csch => (1.0 / x.sinh(), -1.0 / (x.sinh() * x.tanh())),
        F::Coth => (1.0 / x.tanh(), -x.sinh().powi(-2)),
        F::Asinh => (x.asinh(), 1.0 / x.hypot(1.0)),
        F::Acosh => {
            let x = clamp(1.0, f64::INFINITY);
            (x.acosh(), 1.0 / (x * x - 1.0).sqrt())
        }
        F::Atanh => {
            let x = clamp(-1.0, 1.0);
            (x.atanh(), 1.0 / (1.0 - x * x))
        }
    };
    if v.is_nan() {
        // sin of an infinite number is a matter of range, sqrt(-1) is not
        return if x.is_infinite() { V { v, d: v, e: f64::INFINITY } } else { V::NONE };
    }
    let e = if a.e == 0.0 || slope == 0.0 {
        0.0
    } else if f == F::Sqrt && a.e >= x.abs() {
        a.e.sqrt()
    } else {
        slope.abs() * a.e
    };
    V { v, d: if a.d == 0.0 { 0.0 } else { slope * a.d }, e: if e.is_nan() { f64::INFINITY } else { e + EPS * v.abs() } }
}

fn fraction(a: V, p: i64, q: i64, odd: &Cell<bool>) -> V {
    if a.v.is_nan() {
        return a;
    }
    if p == 0 {
        return V::exact(1.0);
    }
    let n = p as f64 / q as f64;
    let x = if q % 2 == 0 && a.v < 0.0 && a.v >= -a.e { 0.0 } else { a.v };
    let power = |p: i64, n: f64| -> f64 {
        if q == 1 {
            match i32::try_from(p) {
                Ok(p) if p.abs() < 1100 => x.powi(p),
                _ => x.powf(n),
            }
        } else if x < 0.0 {
            if q % 2 == 0 {
                return f64::NAN;
            }
            odd.set(true);
            let r = if q == 3 { (-x).cbrt().powi(p as i32) } else { (-x).powf(n) };
            if p % 2 == 0 { r } else { -r }
        } else if q == 2 && p == 1 {
            x.sqrt()
        } else {
            x.powf(n)
        }
    };
    let v = power(p, n);
    if v.is_nan() {
        return V::NONE;
    }
    let slope = n * power(p - q, n - 1.0);
    let e = if a.e == 0.0 { 0.0 } else if a.v.abs() <= a.e && n < 1.0 && n > 0.0 { a.e.powf(n) } else { slope.abs() * a.e };
    let own = if q == 1 && (p == 1 || (v.fract() == 0.0 && v.abs() < 9e15 && a.e == 0.0)) { 0.0 } else { EPS * v.abs() * (1.0 + (p as f64).abs().ln()) };
    V { v, d: if a.d == 0.0 { 0.0 } else { slope * a.d }, e: if e.is_nan() { f64::INFINITY } else { e + own } }
}

fn pow(a: V, b: V) -> V {
    if a.v.is_nan() || b.v.is_nan() {
        return nan(&[a, b]);
    }
    let x = if a.v < 0.0 && a.v >= -a.e { 0.0 } else { a.v };
    if x < 0.0 {
        return V::NONE;
    }
    let v = x.powf(b.v);
    let d = if b.d == 0.0 { b.v * x.powf(b.v - 1.0) * a.d } else { v * (b.d * x.ln() + if a.d == 0.0 { 0.0 } else { b.v * a.d / x }) };
    // 0^1.5 stays 0 although 1.5 is rounded
    let part = |known: bool, e: f64| if known || v == 0.0 && a.e == 0.0 { 0.0 } else { e.abs() };
    let e = v.abs() * (part(a.e == 0.0, b.v * a.e / x) + part(b.e == 0.0, x.ln() * b.e));
    done(v, d, e, &[a, b])
}

impl Func {
    pub fn new(a: &Ast) -> Func {
        let mut f = Func { ops: vec![], watched: vec![], slots: RefCell::default(), cost: vec![], work: Cell::new(0), points: Cell::new(0), odd_root: Cell::new(false) };
        let last = f.add(a);
        // The result must be the last slot; watched helpers are only added before it.
        if last + 1 != f.ops.len() {
            f.ops.push(Op::Call(F::Abs, last));
        }
        f.slots = RefCell::new(vec![V::default(); f.ops.len()]);
        f.cost = f.ops.iter().scan(0, |sum, op| { *sum += op.cost(); Some(*sum) }).collect();
        f.watched.sort_unstable();
        f.watched.dedup();
        let moving: Vec<usize> = f.watched.iter().copied().filter(|i| f.depends(*i)).collect();
        f.watched = moving;
        f
    }

    /// Steps per x.
    pub fn size(&self) -> usize {
        self.ops.len()
    }

    /// Time per x, in simple steps.
    pub fn cost(&self) -> u64 {
        self.cost.last().copied().unwrap_or(1)
    }

    fn depends(&self, i: usize) -> bool {
        match self.ops[i] {
            Op::Const(_) => false,
            Op::X => true,
            Op::Neg(a) | Op::Fraction(a, ..) | Op::Call(_, a) | Op::Rim(a) => self.depends(a),
            Op::Add(a, b) | Op::Sub(a, b) | Op::Mul(a, b) | Op::Div(a, b) | Op::Pow(a, b) => self.depends(a) || self.depends(b),
        }
    }

    fn push(&mut self, op: Op) -> usize {
        self.ops.push(op);
        self.ops.len() - 1
    }

    fn add(&mut self, a: &Ast) -> usize {
        if !a.has_x() {
            let v = self.constant(a);
            return self.push(Op::Const(v));
        }
        match a {
            Ast::X => self.push(Op::X),
            Ast::Neg(a) => {
                let i = self.add(a);
                self.push(Op::Neg(i))
            }
            Ast::Add(a, b) => {
                let (i, j) = (self.add(a), self.add(b));
                self.push(Op::Add(i, j))
            }
            Ast::Sub(a, b) => {
                let (i, j) = (self.add(a), self.add(b));
                self.push(Op::Sub(i, j))
            }
            Ast::Mul(a, b) => {
                let (i, j) = (self.add(a), self.add(b));
                self.push(Op::Mul(i, j))
            }
            Ast::Div(a, b) => {
                let (i, j) = (self.add(a), self.add(b));
                self.watched.push(j);
                self.push(Op::Div(i, j))
            }
            Ast::Pow(a, b) if **a == Ast::E => {
                let i = self.add(b);
                self.watched.push(i);
                self.push(Op::Call(F::Exp, i))
            }
            Ast::Pow(a, b) => {
                let i = self.add(a);
                match b.fraction() {
                    Some((p, q)) => {
                        if q != 1 || p < 0 {
                            self.watched.push(i);
                        }
                        self.push(Op::Fraction(i, p, q))
                    }
                    None => {
                        let j = self.add(b);
                        self.watched.extend([i, j]);
                        self.push(Op::Pow(i, j))
                    }
                }
            }
            Ast::Call(f, a) => {
                let i = self.add(a);
                match f {
                    F::Sin | F::Cos => {}
                    F::Tan | F::Sec => {
                        let j = self.push(Op::Call(F::Cos, i));
                        self.watched.push(j);
                    }
                    F::Cot | F::Csc => {
                        let j = self.push(Op::Call(F::Sin, i));
                        self.watched.push(j);
                    }
                    F::Asin | F::Acos | F::Atanh | F::Acosh => {
                        let j = self.push(Op::Rim(i));
                        self.watched.push(j);
                    }
                    _ => self.watched.push(i),
                }
                self.push(Op::Call(*f, i))
            }
            // without the variable: done above
            Ast::Num(..) | Ast::Pi | Ast::E => 0,
            Ast::Log(b, a) => {
                let i = self.add(a);
                self.watched.push(i);
                let top = self.push(Op::Call(F::Ln, i));
                let base = self.constant(b);
                let low = self.push(Op::Const(call(F::Ln, base)));
                self.push(Op::Div(top, low))
            }
        }
    }

    /// Value of a part without the variable.
    fn constant(&self, a: &Ast) -> V {
        let c = |a: &Ast| self.constant(a);
        match a {
            Ast::Num(v, _) => number(*v),
            Ast::Pi => V { v: PI, d: 0.0, e: EPS },
            Ast::E => V { v: std::f64::consts::E, d: 0.0, e: EPS },
            Ast::X => V::NONE,
            Ast::Neg(a) => step(Op::Neg(0), &[c(a)], 0.0, &self.odd_root),
            Ast::Add(a, b) => step(Op::Add(0, 1), &[c(a), c(b)], 0.0, &self.odd_root),
            Ast::Sub(a, b) => step(Op::Sub(0, 1), &[c(a), c(b)], 0.0, &self.odd_root),
            Ast::Mul(a, b) => step(Op::Mul(0, 1), &[c(a), c(b)], 0.0, &self.odd_root),
            Ast::Div(a, b) => step(Op::Div(0, 1), &[c(a), c(b)], 0.0, &self.odd_root),
            Ast::Pow(a, b) => match b.fraction() {
                Some((p, q)) => fraction(c(a), p, q, &self.odd_root),
                None => pow(c(a), c(b)),
            },
            Ast::Call(f, a) => call(*f, c(a)),
            Ast::Log(b, a) => step(Op::Div(0, 1), &[call(F::Ln, c(a)), call(F::Ln, c(b))], 0.0, &self.odd_root),
        }
    }

    /// Value of one slot at x.
    pub fn slot(&self, i: usize, x: f64) -> V {
        let mut s = self.slots.borrow_mut();
        let mut work = self.cost[i];
        for (k, op) in self.ops.iter().enumerate().take(i + 1) {
            s[k] = step(*op, &s, x, &self.odd_root);
            if matches!(op, Op::Call(f, a) if f.turns() && s[*a].v.abs() > 1e5) {
                work += FAR;
            }
        }
        self.work.set(self.work.get() + work);
        s[i]
    }

    pub fn at(&self, x: f64) -> V {
        self.points.set(self.points.get() + 1);
        self.slot(self.ops.len() - 1, x)
    }

    /// The function and all watched slots at x; the function comes last.
    pub fn all(&self, x: f64) -> Vec<V> {
        let f = self.at(x);
        let s = self.slots.borrow();
        self.watched.iter().map(|i| s[*i]).chain([f]).collect()
    }

    pub fn index(&self, k: usize) -> usize {
        self.watched.get(k).copied().unwrap_or(self.ops.len() - 1)
    }
}

fn step(op: Op, s: &[V], x: f64, odd: &Cell<bool>) -> V {
    match op {
        Op::Const(v) => v,
        Op::X => V { v: x, d: 1.0, e: 0.0 },
        Op::Neg(a) => V { v: -s[a].v, d: -s[a].d, e: s[a].e },
        Op::Add(a, b) => plus(s[a], s[b], 1.0),
        Op::Sub(a, b) => plus(s[a], s[b], -1.0),
        Op::Mul(a, b) => {
            let (a, b) = (s[a], s[b]);
            let zero = |p: f64, q: f64| if p == 0.0 || q == 0.0 { 0.0 } else { (p * q).abs() };
            let v = a.v * b.v;
            let e = zero(a.v, b.e) + zero(b.v, a.e) + zero(a.e, b.e) + tiny(v, a.v, b.v);
            let d = if a.d == 0.0 { a.v * b.d } else if b.d == 0.0 { a.d * b.v } else { a.d * b.v + a.v * b.d };
            if e == 0.0 && v.abs() < 9e15 && a.v.fract() == 0.0 && b.v.fract() == 0.0 {
                return V { v, d, e };
            }
            done(v, d, e, &[a, b])
        }
        Op::Div(a, b) => {
            let (a, b) = (s[a], s[b]);
            let v = a.v / b.v;
            let d = if b.v.is_infinite() { 0.0 } else { (a.d - v * b.d) / b.v };
            let e = if a.e == 0.0 && b.e == 0.0 { 0.0 } else { (a.e + if b.e == 0.0 || v == 0.0 { 0.0 } else { v.abs() * b.e }) / b.v.abs() };
            done(v, d, e + tiny(v, a.v, b.v), &[a, b])
        }
        Op::Fraction(a, p, q) => fraction(s[a], p, q, odd),
        Op::Pow(a, b) => pow(s[a], s[b]),
        Op::Call(f, a) => call(f, s[a]),
        Op::Rim(a) => V { v: 1.0 - s[a].v.abs(), d: if s[a].v < 0.0 { s[a].d } else { -s[a].d }, e: s[a].e },
    }
}

fn plus(a: V, b: V, sign: f64) -> V {
    let v = a.v + sign * b.v;
    let (d, e) = (a.d + sign * b.d, a.e + b.e);
    // Whole numbers, and adding zero, are exact
    if e == 0.0 && v.abs() < 9e15 && (a.v.fract() == 0.0 && b.v.fract() == 0.0) {
        return V { v, d, e };
    }
    done(v, d, e, &[a, b])
}
