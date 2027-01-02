//! Looks for roots: values of f at many points, then Brent's method wherever the sign changes
//! and a search for the lowest point wherever f comes close to zero and turns back.
use crate::eval::{No, Node, Setting, Val};

const EPS: f64 = f64::EPSILON;
/// Roots in one answer.
pub const MAX_ROOTS: usize = 100;
/// Points on the interval.
pub const POINTS: usize = 20_000;
/// Further points for each power of ten in a wide interval.
const ZOOM: usize = 1_000;
/// The work for the points of the scan; a very long formula gets fewer points.
const POINT_WORK: u64 = 18_000_000;
/// The work for one search, after the scan.
pub const MAX_WORK: u64 = 8_000_000;
/// How many times larger than its rounding error a value must be.
const CLEAR: f64 = 8.0;
/// A range in which rounding errors hide the root is given as x and an uncertainty up to this
/// width.
pub const NARROW: f64 = 0.2;
/// How often a suspicious step is cut in half.
const MAX_DEPTH: usize = 10;

pub struct Fun {
    pub node: Node,
    pub set: Setting,
}

impl Fun {
    pub fn value(&self, x: f64, ex: f64) -> Result<Val, No> {
        self.node.at(x, ex, &self.set)
    }

    fn at(&self, x: f64) -> Point {
        Point { x, val: self.value(x, 0.0).ok() }
    }

    /// With x itself uncertain in its last digit.
    fn near(&self, x: f64) -> Point {
        Point { x, val: self.value(x, if x == 0.0 { 0.0 } else { 4.0 * first_step(x) }).ok() }
    }

    fn spent(&self) -> bool {
        self.set.work.get() > MAX_WORK
    }

    /// Looks for a pole between two points with the same sign, where `broken` says that there must
    /// be something: the first point with the other sign or without a value.
    fn inside_break(&self, mut a: Point, mut b: Point) -> Option<Point> {
        let sign = a.sign();
        loop {
            let x = a.x + (b.x - a.x) / 2.0;
            if x <= a.x || x >= b.x {
                return None;
            }
            let m = self.at(x);
            if m.val.is_none() || (m.certain() && m.sign() != sign) {
                return Some(m);
            }
            if broken(a, m) { b = m } else if broken(m, b) { a = m } else { return None }
        }
    }
}

/// The smallest step from x that is worth a look. Relative to x, because a root can be 1e-40 as
/// well as 1e9.
fn first_step(x: f64) -> f64 {
    (EPS * x.abs()).max(f64::from_bits(1))
}

/// f goes up at both ends but is lower at the second one, or the other way round. So there is a
/// pole, a jump or a turn in between, also if f is far from zero, such as for tan(x) = 1e9.
fn broken(a: Point, b: Point) -> bool {
    let (Some(p), Some(q)) = (a.val, b.val) else { return false };
    let s = p.s.max(q.s);
    let (p, q) = (p.scaled(s), q.scaled(s));
    let up = q.v - p.v;
    p.sign() != 0 && p.sign() == q.sign() && p.d * q.d.signum() > 0.0 && up * p.d.signum() < 0.0 && up.abs() > CLEAR * (p.e + q.e)
}

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f64,
    pub val: Option<Val>,
}

impl Point {
    /// 1, -1, 0 for "zero or too close to tell"; None without a value.
    pub fn sign(&self) -> Option<i8> {
        self.val.map(|v| v.sign())
    }

    /// The value. If it is too close to 0 for an f64, at least its sign is right.
    fn v(&self) -> f64 {
        self.val.map_or(f64::NAN, |v| v.scaled(0).v)
    }

    fn d(&self) -> f64 {
        self.val.map_or(f64::NAN, |v| v.scaled(0).d)
    }

    fn is_zero(&self) -> bool {
        self.val.is_some_and(|v| v.is_zero())
    }

    /// Well above the rounding error. A value that is only just above it can be followed by one
    /// that is not, and one root would become several.
    fn certain(&self) -> bool {
        self.val.is_some_and(|v| v.v != 0.0 && v.v.abs() > CLEAR * v.e)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// f changes its sign.
    Crosses,
    /// f has the same sign on both sides.
    Touches,
    /// The root is where the real values of f end.
    Edge,
    /// The root is an end of the interval.
    End,
}

#[derive(Clone, Copy, Debug)]
pub struct Root {
    pub x: f64,
    /// How far off x can be because of rounding.
    pub off: f64,
    pub kind: Kind,
    pub iterations: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Pole,
    Jump,
    Hole,
}

/// f is zero, or too close to zero to tell, everywhere from `from` to `to`.
#[derive(Clone, Debug)]
pub struct Flat {
    pub from: f64,
    pub to: f64,
    /// Exactly zero at every point that was tested.
    pub exact: bool,
    pub crosses: bool,
    /// Single points without a value inside, such as 0 for x/x = 1.
    pub holes: Vec<f64>,
    /// It ends at such a point.
    open: Option<f64>,
}

/// Where a block of points begins or ends.
#[derive(Clone, Copy)]
struct Side {
    kind: Kind,
    hole: Hole,
}

#[derive(Clone, Copy, PartialEq)]
enum Hole {
    No,
    /// What f does next to it is known.
    Known,
    /// f cannot be told from zero around this x.
    Zero(f64),
}

impl Side {
    fn of(kind: Kind) -> Side {
        Side { kind, hole: Hole::No }
    }
}

enum Settled {
    Root(Root),
    Not(f64, Reason),
    Undefined(f64),
}

/// Floating-point numbers in order, as whole numbers.
fn rank(x: f64) -> i64 {
    let bits = x.to_bits() as i64;
    if bits < 0 { i64::MIN.wrapping_sub(bits) } else { bits }
}

fn unrank(n: i64) -> f64 {
    f64::from_bits(if n < 0 { i64::MIN.wrapping_sub(n) } else { n } as u64)
}

fn halfway(a: f64, b: f64) -> Option<f64> {
    let (p, q) = (rank(a), rank(b));
    let m = ((i128::from(p) + i128::from(q)) / 2) as i64;
    (m != p && m != q).then(|| unrank(m))
}

/// Brent's method. Gives the best x, the other end of the last interval, and the number of steps;
/// or the x where f has no value.
fn brent(f: &mut dyn FnMut(f64) -> Option<f64>, a: (f64, f64), b: (f64, f64)) -> Result<(f64, f64, usize), f64> {
    let ((mut a, mut fa), (mut b, mut fb)) = (a, b);
    let (mut c, mut fc) = (a, fa);
    let mut d = b - a;
    let mut e = d;
    let mut n = 0;
    while n < 100 {
        if (fb > 0.0) == (fc > 0.0) {
            (c, fc) = (a, fa);
            d = b - a;
            e = d;
        }
        if fc.abs() < fb.abs() {
            (a, b, c) = (b, c, b);
            (fa, fb, fc) = (fb, fc, fb);
        }
        let tol = EPS * b.abs();
        let m = 0.5 * (c - b);
        if m.abs() <= tol || fb == 0.0 {
            return Ok((b, c, n));
        }
        if e.abs() >= tol && fa.abs() > fb.abs() && fa.is_finite() {
            let s = fb / fa;
            let (mut p, mut q) = if a == c {
                (2.0 * m * s, 1.0 - s)
            } else {
                let (q, r) = (fa / fc, fb / fc);
                (s * (2.0 * m * q * (q - r) - (b - a) * (r - 1.0)), (q - 1.0) * (r - 1.0) * (s - 1.0))
            };
            if p > 0.0 { q = -q } else { p = -p }
            if 2.0 * p < (3.0 * m * q - (tol * q).abs()).min((e * q).abs()) {
                e = d;
                d = p / q;
            } else {
                d = m;
                e = m;
            }
        } else {
            d = m;
            e = m;
        }
        (a, fa) = (b, fb);
        b += if d.abs() > tol { d } else { tol.copysign(m) };
        n += 1;
        fb = f(b).ok_or(b)?;
    }
    // Slow, such as for a root of high order: halve the numbers between b and c.
    if (fb > 0.0) == (fc > 0.0) {
        (c, fc) = (a, fa);
    }
    while let Some(m) = halfway(b, c) {
        n += 1;
        let fm = f(m).ok_or(m)?;
        if fm == 0.0 {
            return Ok((m, m, n));
        }
        if (fm > 0.0) == (fb > 0.0) { (b, fb) = (m, fm) } else { (c, fc) = (m, fm) }
    }
    Ok(if fb.abs() <= fc.abs() { (b, c, n) } else { (c, b, n) })
}

/// The shortest decimal between two numbers.
fn shortest(low: f64, high: f64) -> f64 {
    if low <= 0.0 && high >= 0.0 {
        return 0.0;
    }
    let mid = low + (high - low) / 2.0;
    (0..17).filter_map(|p| format!("{mid:.p$e}").parse().ok()).find(|x| (low..=high).contains(x)).unwrap_or(mid)
}

pub struct Search<'a> {
    pub f: &'a Fun,
    pub roots: Vec<Root>,
    pub not: Vec<(f64, Reason)>,
    pub flat: Vec<Flat>,
    /// The lowest point that is not a root: x and f(x).
    pub closest: Option<(f64, f64)>,
    /// The search ended here because of a limit.
    pub stopped: Option<f64>,
    /// Some points in the interval have no value.
    pub gaps: bool,
    /// The distance of the points.
    pub step: f64,
    pub fine: f64,
    /// The work for cutting steps in half.
    splits: u64,
}

impl<'a> Search<'a> {
    /// Starts with a new allowance of work.
    pub fn new(f: &'a Fun, step: f64, fine: f64) -> Search<'a> {
        f.set.work.set(0);
        Search { f, roots: Vec::new(), not: Vec::new(), flat: Vec::new(), closest: None, stopped: None, gaps: false, step, fine, splits: 0 }
    }

    fn step_at(&self, x: f64) -> f64 {
        self.step.min((0.01 * x.abs()).max(self.fine))
    }

    fn full(&mut self, x: f64) -> bool {
        if self.stopped.is_none() && (self.roots.len() >= MAX_ROOTS || self.f.spent()) {
            self.stopped = Some(x);
        }
        self.stopped.is_some()
    }

    /// The last x with a value on the way from p, which has one, to u, which has none.
    fn border(&self, p: Point, u: f64) -> Point {
        let (mut good, mut bad) = (p.x, u);
        while let Some(m) = halfway(good, bad) {
            if self.f.at(m).val.is_some() { good = m } else { bad = m }
        }
        let near = self.f.near(good);
        if near.val.is_some() { near } else { self.f.at(good) }
    }

    /// Points from left to right.
    pub fn walk(&mut self, points: &[Point], depth: usize) {
        let mut block: Vec<Point> = Vec::new();
        // How the block begins: at an end of the interval, at an edge, or at a hole.
        let mut begins = Side::of(Kind::End);
        let mut i = 0;
        while i < points.len() {
            if points[i].val.is_some() {
                // Long stretches need no copy of all their points.
                if block.len() > 1 && block[block.len() - 1].certain() && points[i].certain() {
                    let last = block[block.len() - 1];
                    self.block(&block, begins, Side::of(Kind::Crosses), depth);
                    block.clear();
                    block.push(last);
                    begins = Side::of(Kind::Crosses);
                    if self.full(last.x) {
                        return;
                    }
                }
                block.push(points[i]);
                i += 1;
                continue;
            }
            let first = points[i];
            while i < points.len() && points[i].val.is_none() {
                i += 1;
            }
            let last = points[i - 1];
            let left = block.last().copied().map(|p| self.border(p, first.x));
            let right = points.get(i).map(|q| self.border(*q, last.x));
            let mut edge = Side::of(Kind::Edge);
            if let (Some(l), Some(r)) = (left, right) {
                if r.x - l.x < (1e-6 * self.step_at(l.x)).max(8.0 * EPS * l.x.abs()) {
                    edge.hole = self.hole(l, r, first.x);
                }
            }
            self.gaps |= edge.hole == Hole::No;
            if let Some(l) = left {
                block.push(l);
                self.block(&block, begins, edge, depth);
                block.clear();
            }
            begins = edge;
            block.extend(right);
            if self.full(last.x) {
                return;
            }
        }
        self.block(&block, begins, Side::of(Kind::End), depth);
    }

    /// What happens at an x where the sign changes but f is not zero: whether f grows, shrinks
    /// or stays the same on the way there.
    pub fn nature(&self, x: f64) -> Reason {
        let unit = self.step_at(x);
        // As close as rounding allows: further away, a root next to a pole changes the values.
        let mut close = (1e3 * EPS * x.abs()).max(1e-300);
        let certain = |h: f64| {
            let sides = [self.f.at(x - h), self.f.at(x + h)];
            sides.iter().any(Point::certain) && sides.iter().all(|p| p.val.is_none() || p.certain())
        };
        // For (x^2 - 1)/(x - 1) - 2, f is only rounding errors right next to 1.
        let mut h = close;
        let limit = unit.max(1e-3 * x.abs());
        while h < limit && !certain(h) {
            h *= 4.0;
        }
        if h < limit {
            close = h;
        }
        let far = (1e4 * close).min((1e-2 * unit).max(16.0 * close));
        let points = [close, 4.0 * close, far].map(|h| [self.f.at(x - h).val, self.f.at(x + h).val]);
        let s = points.iter().flatten().flatten().map(|v| v.s).max().unwrap_or(0);
        let [near, middle, far] = points.map(|p| p.map(|v| v.map_or(f64::NAN, |v| v.scaled(s).v)));
        // Not the size alone: 1/x - 1e40 hardly changes until x is about 1e-40.
        let jump = |[a, b]: [f64; 2]| (a - b).abs();
        let least = |[a, b]: [f64; 2]| a.abs().min(b.abs());
        // Not a number if one side has no value.
        let most = |[a, b]: [f64; 2]| a.abs() + b.abs();
        // With a root in between, the sizes say nothing.
        let same = |p: [f64; 2], q: [f64; 2]| p[0] * q[0].signum() > 0.0 && p[1] * q[1].signum() > 0.0;
        if jump(near) > 2.0 * jump(far) && jump(near) > EPS * most(near) {
            Reason::Pole
        } else if most(near) < 0.5 * most(middle) && same(near, middle) && (most(middle) < most(far) || !same(middle, far)) {
            Reason::Hole
        } else if least(near) > 2.0 * least(far) {
            Reason::Pole
        } else {
            Reason::Jump
        }
    }

    /// One x without a value, with l and r right next to it.
    fn hole(&mut self, l: Point, r: Point, x: f64) -> Hole {
        // The nicest number in between.
        let x = if l.x < r.x { shortest(l.x.next(), r.x.previous()) } else { x };
        // Right next to x, rounding errors can hide the sign.
        let far = self.step_at(x).max(1e-3 * x.abs());
        let (l, r) = (self.clear(l.x, l.x - far), self.clear(r.x, r.x + far));
        if !l.certain() && !r.certain() {
            self.refuse(x, Reason::Hole);
            return Hole::Zero(x);
        }
        let reason = self.nature(x);
        if l.sign() != r.sign() || reason == Reason::Hole {
            self.refuse(x, reason);
        }
        Hole::Known
    }

    fn refuse(&mut self, x: f64, reason: Reason) {
        if !self.not.iter().any(|n| (n.0 - x).abs() <= 1e-9 * x.abs()) {
            self.not.push((x, reason));
        }
    }

    /// Points with values, without a gap. Zeros are only close to zero.
    fn block(&mut self, points: &[Point], begins: Side, ends: Side, depth: usize) {
        let mut last: Option<Point> = None;
        let mut i = 0;
        while i < points.len() {
            let start = i;
            while i < points.len() && !points[i].certain() {
                i += 1;
            }
            let zeros = &points[start..i];
            let next = points.get(i).copied();
            i += 1;
            if zeros.is_empty() {
                if let (Some(a), Some(b)) = (last, next) {
                    self.cell(a, b, depth, true);
                }
            } else {
                self.zeros(last, zeros, next, begins, ends, depth);
            }
            last = next;
        }
    }

    fn zeros(&mut self, a: Option<Point>, zeros: &[Point], b: Option<Point>, begins: Side, ends: Side, depth: usize) {
        let (first, last) = (zeros[0], zeros[zeros.len() - 1]);
        let (before, after) = (if a.is_none() { begins.hole } else { Hole::No }, if b.is_none() { ends.hole } else { Hole::No });
        // Only rounding errors next to a place without a value, such as 0/0. What f does there has
        // been settled, but not what it does from the first clear sign on: (x^2 - 1)/(x - 1) - 2.1.
        if before == Hole::Known || after == Hole::Known {
            if let Some(b) = b {
                let a = self.clear(first.x, b.x);
                if a.certain() && a.x < b.x {
                    self.cell(a, b, depth, true);
                }
            }
            if let Some(a) = a {
                let b = self.clear(last.x, a.x);
                if b.certain() && a.x < b.x {
                    self.cell(a, b, depth, true);
                }
            }
            return;
        }
        let crosses = matches!((a, b), (Some(a), Some(b)) if a.sign() != b.sign());
        if zeros.len() > 3 && last.x - first.x > 3.0 * self.step_at(first.x.abs().max(last.x.abs())) {
            // The ends of the interval have an error because x has one.
            let exact = zeros[1..zeros.len() - 1].iter().all(Point::is_zero);
            let width = last.x - first.x;
            let sure: Vec<f64> = zeros.iter().filter(|z| z.is_zero()).map(|z| z.x).collect();
            let kind = if crosses { Kind::Crosses } else { Kind::Touches };
            let between = a.is_some() && b.is_some();
            if let ([x], false, true) = (sure.as_slice(), exact, between && width < NARROW) {
                // Zero without any rounding, such as sin(x) - x at 0. In a longer stretch, such as
                // for tan(atan(x)) = x, that is a solution like all the others.
                self.roots.push(Root { x: *x, off: 0.0, kind, iterations: 0 });
            } else if crosses && !exact && width < NARROW {
                // The sign changes somewhere in here.
                let mid = first.x + width / 2.0;
                self.roots.push(Root { x: shortest(mid - 0.2 * width, mid + 0.2 * width), off: width / 2.0, kind, iterations: 0 });
                return;
            }
            self.stretch(first.x, last.x, exact, crosses, before, after);
            return;
        }
        match (a, b) {
            (Some(a), Some(b)) if crosses => {
                let exact = zeros.iter().find(|z| z.v() == 0.0).map(|z| z.x);
                let settled = self.settle(a, b, exact);
                self.settled(settled, a, b, depth);
            }
            (Some(a), Some(b)) => {
                let best = zeros.iter().copied().min_by(|p, q| (p.v().abs(), p.d().abs()).partial_cmp(&(q.v().abs(), q.d().abs())).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(first);
                self.lowest(a, b, Some(best), depth);
            }
            // A root at an end of the interval or of the real values.
            _ => {
                let (end, side) = if a.is_none() { (first, begins) } else { (last, ends) };
                if before != Hole::No || after != Hole::No {
                    self.stretch(first.x, last.x, false, false, before, after);
                } else if self.noise(end) {
                    // Next to a pole the value is large and just as uncertain.
                    if a.or(b).is_none_or(|p| p.v().abs() >= end.v().abs()) {
                        self.stretch(first.x, last.x, false, false, before, after);
                    }
                } else if side.kind == Kind::Edge && end.x.abs() < 1e-300 {
                    // The edge is 0 itself, unless f only comes closer to zero there, such as x^x - 1.
                    match self.f.at(0.0).val {
                        None => self.refuse(0.0, Reason::Hole),
                        Some(v) => self.roots.push(Root { x: 0.0, off: if v.is_zero() { 0.0 } else { first_step(end.x) }, kind: side.kind, iterations: 0 }),
                    }
                } else {
                    let sure = end.val.is_some_and(|v| v.is_zero() || (v.v == 0.0 && v.d == 0.0));
                    // The root can be anywhere up to the first place with a clear sign.
                    let other = a.or(b).map_or(if a.is_none() { last.x } else { first.x }, |p| p.x);
                    let off = (self.clear(end.x, other).x - end.x).abs();
                    self.roots.push(Root { x: end.x, off: if sure { 0.0 } else { off }, kind: side.kind, iterations: 0 });
                }
            }
        }
    }

    /// Adds a stretch of zeros, or continues the last one on the other side of a hole.
    fn stretch(&mut self, from: f64, to: f64, exact: bool, crosses: bool, before: Hole, after: Hole) {
        let open = if let Hole::Zero(x) = after { Some(x) } else { None };
        match (self.flat.last_mut(), before) {
            (Some(last), Hole::Zero(x)) if last.open == Some(x) => {
                (last.to, last.open) = (to, open);
                last.exact &= exact;
                last.holes.push(x);
            }
            _ => self.flat.push(Flat { from, to, exact, crosses, holes: Vec::new(), open }),
        }
    }

    fn settled(&mut self, s: Settled, a: Point, b: Point, depth: usize) {
        match s {
            Settled::Root(root) => {
                self.roots.push(root);
                let (low, high) = self.around(root.x, a.x, b.x, CLEAR);
                // Two more roots may hide on one side.
                for (p, q) in [(a, self.f.at(low)), (self.f.at(high), b)] {
                    if p.x < q.x && p.certain() && q.certain() {
                        self.cell(p, q, depth + 3, false);
                    }
                }
            }
            Settled::Not(x, reason) => {
                self.refuse(x, reason);
                let h = 1e-6 * (b.x - a.x);
                for (p, q) in [(a, self.f.at(x - h)), (self.f.at(x + h), b)] {
                    if p.x < q.x && p.certain() && q.certain() {
                        self.cell(p, q, depth + 5, false);
                    }
                }
            }
            Settled::Undefined(u) => {
                if depth < MAX_DEPTH {
                    self.walk(&[a, Point { x: u, val: None }, b], depth + 3);
                }
            }
        }
    }

    /// Between two points with a sign. `rough`: the step may be too large for this place.
    fn cell(&mut self, a: Point, b: Point, depth: usize, rough: bool) {
        if depth > MAX_DEPTH || self.full(a.x) {
            return;
        }
        if a.sign() != b.sign() {
            let s = self.settle(a, b, None);
            return self.settled(s, a, b, depth);
        }
        let s = f64::from(a.sign().unwrap_or(1));
        let (Some(p), Some(q)) = (a.val, b.val) else { return };
        // On the scale of the larger one, because both can be extremely small.
        let scale = p.s.max(q.s);
        let (p, q) = (p.scaled(scale), q.scaled(scale));
        let (da, db) = (s * p.d, s * q.d);
        let (va, vb) = (p.v.abs(), q.v.abs());
        let width = b.x - a.x;
        let before = self.f.set.work.get();
        let allowed = self.splits < MAX_WORK / 4;
        if allowed && broken(a, b) {
            let found = self.f.inside_break(a, b);
            self.splits += self.f.set.work.get() - before;
            if let Some(m) = found {
                return if m.val.is_some() {
                    self.cell(a, m, depth + 1, false);
                    self.cell(m, b, depth + 1, false);
                } else {
                    self.walk(&[a, m, b], depth + 1);
                };
            }
        }
        // The slopes at the ends do not fit the values: a pole, a corner or a sharp turn is in between.
        let bend = (vb - va - width * (da + db) / 2.0).abs() > 0.05 * va.min(vb);
        if da < 0.0 && db > 0.0 {
            // Nothing to see at the lowest point of a flat curve.
            if bend || parabola(va, da, vb, db, width) < 0.5 * va.min(vb) {
                self.lowest(a, b, None, depth);
            } else if allowed && da.is_finite() && db.is_finite() {
                // The middle is not where a smooth curve would have it, such as for 1/x^2 = 1e80.
                let m = self.f.at(a.x + width / 2.0);
                let drop = width * (da - db) / 8.0;
                let smooth = m.val.is_some_and(|v| {
                    let v = v.scaled(scale);
                    (s * v.v - (va + vb) / 2.0 - drop).abs() <= 0.05 * drop.abs() + CLEAR * (v.e + p.e + q.e)
                });
                if !smooth && m.x > a.x && m.x < b.x {
                    if m.val.is_some() { self.lowest(a, b, None, depth) } else { self.walk(&[a, m, b], depth + 1) }
                }
                self.splits += self.f.set.work.get() - before;
            }
            return;
        }
        if da == 0.0 {
            self.close(a);
        }
        // A straight line from one end would reach zero before the other end.
        let suspicious = (da < 0.0 && va < -da * width && va < 1e3 * vb) || (db > 0.0 && vb < db * width && vb < 1e3 * va);
        if (suspicious || bend) && (rough || depth < MAX_DEPTH - 3) && allowed {
            let before = self.f.set.work.get();
            let x = a.x + width / 2.0;
            if x <= a.x || x >= b.x {
                return;
            }
            let m = self.f.at(x);
            self.splits += self.f.set.work.get() - before;
            match m.val {
                Some(_) if m.certain() => {
                    self.cell(a, m, depth + 1, rough);
                    self.cell(m, b, depth + 1, rough);
                }
                Some(_) => self.block(&[a, m, b], Side::of(Kind::End), Side::of(Kind::End), depth + 1),
                None => self.walk(&[a, m, b], depth + 1),
            }
        }
    }

    /// The rounding error is not small next to the values around p, such as for sin(x^x) at a
    /// large x. Then a value within the error says nothing.
    pub fn noise(&self, p: Point) -> bool {
        let h = self.step_at(p.x);
        // Without a value on both sides, there is nothing to compare with.
        let sides = [p.x - h, p.x + h].map(|x| self.f.at(x).val);
        p.val.is_some_and(|v| {
            let s = sides.iter().flatten().map(|q| q.s).fold(v.s, i64::max);
            v.scaled(s).e > 1e-3 * sides.iter().flatten().map(|q| q.scaled(s).v.abs()).fold(f64::NAN, f64::max)
        })
    }

    /// Rounding errors hide the lowest point, as in (x - 1)^6 written out, but further out f rises
    /// far above them on both sides, step by step, and with the same sign.
    fn valley(&self, p: Point) -> bool {
        let Some(e) = p.val.map(|v| v.scaled(0).e) else { return false };
        let side = |way: f64| {
            let mut last = 0.0;
            let mut h = self.step_at(p.x);
            while h <= 0.3 * p.x.abs().max(1.0) {
                let v = self.f.at(p.x + way * h).val?.scaled(0);
                let up = v.v.abs();
                if up > CLEAR * v.e.max(e) {
                    if up <= last {
                        return None;
                    }
                    if up > 1e3 * v.e.max(e) {
                        return Some(v.v.signum());
                    }
                    last = up;
                }
                h *= 2.0;
            }
            None
        };
        matches!((side(-1.0), side(1.0)), (Some(s), Some(t)) if s == t)
    }

    /// The nearest place on one side of x where f is above `level`, which has a scale because
    /// (x - 1.3)^1000 is too small for an f64.
    fn rise(&self, x: f64, way: f64, (level, scale): (f64, i64)) -> f64 {
        let low = |h: f64| self.f.at(x + way * h).val.is_some_and(|v| v.scaled(scale).v.abs() <= level);
        let most = 0.3 * x.abs().max(1.0);
        let mut h = first_step(x).max(1e-16);
        while h < most && low(h) {
            h *= 2.0;
        }
        x + way * h
    }

    fn close(&mut self, p: Point) {
        let v = p.val.map_or(0.0, |v| v.number());
        // Not e^x at -1000: that is close to zero everywhere.
        if v.is_normal() && v.abs() < 1e-3 && self.closest.is_none_or(|c| v.abs() < c.1.abs()) {
            self.closest = Some((p.x, v));
        }
    }

    /// a and b have the same sign, and f comes closer to zero in between.
    fn lowest(&mut self, a: Point, b: Point, zero: Option<Point>, depth: usize) {
        let s = f64::from(a.sign().unwrap_or(1));
        let (da, db) = (s * a.d(), s * b.d());
        let f = self.f;
        let mut other: Option<Point> = None;
        let found = match zero {
            Some(z) if z.v() == 0.0 && z.d() == 0.0 => Some((z.x, 0)),
            _ if da < 0.0 && db > 0.0 => {
                let mut slope = |x: f64| {
                    let p = f.at(x);
                    if p.v() * s < 0.0 && p.sign() != Some(0) && other.is_none() {
                        other = Some(p);
                    }
                    if other.is_some() { Some(0.0) } else { Some(s * p.d()).filter(|d| !d.is_nan()) }
                };
                brent(&mut slope, (a.x, da), (b.x, db)).ok().map(|(x, _, n)| (x, n))
            }
            _ => None,
        };
        if let Some(m) = other {
            for (p, q) in [(a, m), (m, b)] {
                let r = self.settle(p, q, None);
                self.settled(r, p, q, depth + 1);
            }
            return;
        }
        let Some((x, iterations)) = found.or(zero.map(|z| (z.x, 0))) else { return };
        let near = f.near(x);
        if near.sign() != Some(0) {
            return self.close(near);
        }
        if self.noise(near) && !self.valley(near) {
            return;
        }
        let (mut low, mut high) = self.around(x, a.x, b.x, 1.0);
        if f.at(low).sign() == f.at(high).sign().map(|s| -s) {
            // It crosses zero; a pole next to it changes the sign back.
            let root = Root { x, off: (high - low) / 2.0, kind: Kind::Crosses, iterations };
            return self.settled(Settled::Root(root), a, b, depth);
        }
        // f may also stay just above zero, so go to where it is clearly larger than here.
        if let Some(v) = near.val {
            let level = (2.0 * v.v.abs() + CLEAR * v.e, v.s);
            (low, high) = (low.min(self.rise(x, -1.0, level)), high.max(self.rise(x, 1.0, level)));
        }
        // The slope tells more about the place than the value does.
        let mut h = first_step(x);
        let mut good = 0;
        while good < 3 && h < high - low {
            let turns = s * f.at(x - h).d() < 0.0 && s * f.at(x + h).d() > 0.0;
            good = if turns { good + 1 } else { 0 };
            h *= 2.0;
        }
        // At (x - 1)^4 and flatter, written out, the slope is mostly rounding errors too.
        let flat = high - low > 1e-5 * x.abs();
        let off = if flat { (high - x).max(x - low) } else { h / 4.0 };
        let same = |r: &Root| r.kind == Kind::Touches && r.off > 0.0 && (x - r.x).abs() <= off + r.off;
        if flat && self.roots.last().is_some_and(same) {
            return;
        }
        let x = if low <= 0.0 && high >= 0.0 && x.abs() < 1e-9 * (high - low) { 0.0 } else if off > 16.0 * EPS * x.abs() { shortest(x - off, x + off) } else { x };
        self.roots.push(Root { x, off: if f.at(x).is_zero() { 0.0 } else { off }, kind: Kind::Touches, iterations });
    }

    /// The nearest points on both sides where f is more than `clear` times its rounding error.
    fn around(&self, x: f64, a: f64, b: f64, clear: f64) -> (f64, f64) {
        let hidden = |x: f64| self.f.at(x).val.is_some_and(|v| v.v == 0.0 || v.v.abs() <= clear * v.e);
        let side = |end: f64| {
            let way = (end - x).signum();
            let start = first_step(x);
            let mut h = start;
            while x + way * h != x && (end - (x + way * h)) * way > 0.0 && hidden(x + way * h) {
                h *= 2.0;
            }
            if h > 64.0 * start {
                let mut low = h / 2.0;
                for _ in 0..6 {
                    let m = (low + h) / 2.0;
                    if hidden(x + way * m) { low = m } else { h = m }
                }
            }
            if (end - (x + way * h)) * way > 0.0 { x + way * h } else { end }
        };
        (side(a), side(b))
    }

    /// The sign changes between a and b.
    fn settle(&self, a: Point, b: Point, zero: Option<f64>) -> Settled {
        let f = self.f;
        let mut value = |x: f64| f.at(x).val.map(|v| v.v);
        let (x, iterations) = match zero {
            Some(x) => (x, 0),
            None => match brent(&mut value, (a.x, a.v()), (b.x, b.v())) {
                Ok((x, _, n)) => (x, n),
                Err(u) => return Settled::Undefined(u),
            },
        };
        let near = f.near(x);
        if near.sign() != Some(0) || near.v().abs() > a.v().abs().max(b.v().abs()) {
            // The sign changes between x and the number next to it.
            let x = shortest(x.previous(), x.next());
            return Settled::Not(x, self.nature(x));
        }
        let (low, high) = self.around(x, a.x, b.x, 1.0);
        if let Some(u) = self.undefined(low, high, x) {
            return Settled::Undefined(u);
        }
        let wide = high - low;
        let mid = low + wide / 2.0;
        let x = if wide > 128.0 * EPS * x.abs() && zero != Some(0.0) { shortest(mid - 0.2 * wide, mid + 0.2 * wide) } else { x };
        let sure = f.at(x).is_zero();
        Settled::Root(Root { x, off: if sure { 0.0 } else { wide / 2.0 }, kind: Kind::Crosses, iterations })
    }

    /// An x without a value among values that are only rounding errors, such as 1.3 for
    /// (x^2 - 1.69)/(x - 1.3) - 2.6. The errors grow on the way there.
    fn undefined(&self, low: f64, high: f64, x: f64) -> Option<f64> {
        let error = |x: f64| self.f.at(x).val.map_or(f64::INFINITY, |v| v.scaled(0).e);
        if let Some(end) = [low, high].into_iter().find(|x| error(*x).is_infinite()) {
            return Some(end);
        }
        let edge = error(low).max(error(high));
        let (x, most) = (1..16).map(|i| low + (high - low) * f64::from(i) / 16.0).chain([x]).map(|x| (x, error(x))).fold((x, 0.0), |a, b| if b.1 > a.1 { b } else { a });
        if most <= 4.0 * edge {
            return None;
        }
        let h = (high - low) / 16.0;
        let (mut a, mut b) = ((x - h).max(low), (x + h).min(high));
        for _ in 0..200 {
            let (p, q) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
            let (ep, eq) = (error(p), error(q));
            if ep.is_infinite() || eq.is_infinite() {
                return Some(if ep.is_infinite() { p } else { q });
            }
            if p <= a || q >= b || p >= q {
                break;
            }
            if ep > eq { b = q } else { a = p }
        }
        // The last few numbers.
        let mut x = a;
        for _ in 0..16 {
            if error(x).is_infinite() {
                return Some(x);
            }
            x = x.next();
        }
        None
    }

    /// Everything that is found between two points, without a scan.
    pub fn between(&mut self, a: f64, b: f64) {
        let points = [self.f.at(a), self.f.at(b)];
        self.walk(&points, 0);
    }

    /// The first point on the way from x to `end` where rounding errors do not hide the sign, or
    /// the last one with a value.
    pub fn clear(&self, x: f64, end: f64) -> Point {
        let mut p = self.f.at(x);
        let mut h = first_step(x);
        while !p.certain() && p.x != end {
            let next = x + h.copysign(end - x);
            let q = self.f.at(if (end - next) * (end - x) > 0.0 { next } else { end });
            h *= 2.0;
            // It can be a single x without a value, such as 1 for (x^2 - 1)/(x - 1) - 2.
            if q.val.is_some() {
                p = q;
            } else if q.x == end {
                break;
            }
        }
        p
    }

    /// What is at x, where a bisection of `from` to `to` ended with a and b. All values between a
    /// and b can be within their rounding error, so this looks from the nearest points on both
    /// sides that have a clear sign. Says whether the sign changes between those.
    pub fn examine(&mut self, (a, b): (f64, f64), x: f64, (from, to): (f64, f64)) -> bool {
        let at = self.f.at(x);
        let zero = at.v() == 0.0;
        let (p, q) = if zero { (self.clear(x, from), self.clear(x, to)) } else { (self.clear(a, from), self.clear(b, to)) };
        let changes = p.v() * q.v().signum() < 0.0;
        if at.val.is_none() {
            self.walk(&[p, at, q], 0);
        } else if changes {
            let settled = self.settle(p, q, zero.then_some(x));
            self.settled(settled, p, q, 0);
        } else if at.sign() == Some(0) && p.x < x && x < q.x {
            self.lowest(p, q, Some(at), 0);
        }
        changes
    }
}

trait Step {
    fn next(self) -> f64;
    fn previous(self) -> f64;
}

impl Step for f64 {
    fn next(self) -> f64 {
        unrank(rank(self).saturating_add(1))
    }
    fn previous(self) -> f64 {
        unrank(rank(self).saturating_sub(1))
    }
}

/// The x values for an interval: evenly spread, more near 0 if it is wide, never quite regular.
/// Gives the points, the largest distance, and the smallest.
pub fn places(a: f64, b: f64, auto: bool) -> (Vec<f64>, f64, f64) {
    let mut out = vec![a, b];
    let mut spread = |low: f64, high: f64, n: usize, skip: f64| {
        if high <= low {
            return;
        }
        let h = (high - low) / n as f64;
        for i in 1..n {
            // Regular points could all miss a function such as sin(1000*pi*x).
            let shift = (i as f64 * 0.618_033_988_749_895).fract() - 0.5;
            let x = low + h * (i as f64 + 0.6 * shift);
            if x.abs() >= skip {
                out.push(x);
            }
        }
        if low.abs() >= skip {
            out.push(low);
        }
        if high.abs() >= skip {
            out.push(high);
        }
    };
    let size = a.abs().max(b.abs());
    let mut fine = (b - a) / POINTS as f64;
    let inner = if auto { 10.0f64.min(size) } else { size };
    let step = if auto { size / ZOOM as f64 } else { fine };
    let mut w = 10.0;
    if auto {
        spread(-inner, inner, POINTS, 0.0);
        fine = 2.0 * inner / POINTS as f64;
        while w < size {
            spread(-w * 10.0, w * 10.0, 2 * ZOOM, w);
            w *= 10.0;
        }
    } else {
        spread(a, b, POINTS, 0.0);
        while w < size / 3.0 {
            let (low, high) = (a.max(-w), b.min(w));
            if high > low {
                spread(low, high, ZOOM, 0.0);
                fine = fine.min((high - low) / ZOOM as f64);
            }
            w *= 10.0;
        }
    }
    // Near 0, where units such as 1e-9 matter.
    for i in 0..400 {
        let x = 1e-12 * 10f64.powf(f64::from(i) / 40.0);
        out.extend([x, -x]);
    }
    out.extend((-10..=10).map(f64::from));
    out.retain(|x| (a..=b).contains(x));
    out.sort_by(f64::total_cmp);
    out.dedup();
    (out.into_iter().map(|x| if x == 0.0 { 0.0 } else { x }).collect(), step, fine)
}

/// The lowest point of a parabola with these slopes at its ends.
fn parabola(va: f64, da: f64, vb: f64, db: f64, width: f64) -> f64 {
    let from = |v: f64, d: f64| v - d * d * width / (2.0 * (db - da));
    from(va, da).min(from(vb, db))
}

/// Leaves out places if the formula takes long to calculate. Gives the places that are left and
/// how many times larger the steps are.
pub fn thin(f: &Fun, places: Vec<f64>) -> (Vec<f64>, usize) {
    f.set.work.set(0);
    let tests = 50;
    for i in 0..tests {
        f.at(places[i * (places.len() - 1) / (tests - 1)]);
    }
    let work = f.set.work.get() / tests as u64 * places.len() as u64;
    let every = work.div_ceil(POINT_WORK).max(1) as usize;
    let last = places.len() - 1;
    (places.into_iter().enumerate().filter(|(i, x)| i % every == 0 || *i == last || *x == 0.0).map(|(_, x)| x).collect(), every)
}

/// How many roots there seem to be, without looking closer.
pub fn estimate(f: &Fun, points: &[Point]) -> usize {
    // Looking for poles takes time, and a few dozen are enough to know.
    let mut breaks = 0;
    points
        .windows(2)
        .filter(|p| {
            let (a, b) = (p[0], p[1]);
            match (a.sign(), b.sign()) {
                (Some(0), Some(0)) | (None, _) | (_, None) => false,
                (Some(s), Some(t)) if s == t => {
                    if breaks < 200 && broken(a, b) {
                        breaks += 1;
                        return f.inside_break(a, b).is_some();
                    }
                    let s = f64::from(s);
                    let (da, db, h) = (s * a.d(), s * b.d(), b.x - a.x);
                    if !(da < 0.0 && db > 0.0) {
                        return false;
                    }
                    let (va, vb) = (a.v().abs(), b.v().abs());
                    parabola(va, da, vb, db, h) < 0.5 * va.min(vb)
                }
                (Some(0), _) => false,
                _ => true,
            }
        })
        .count()
}

/// Are the points too far apart? With only every second or third point, there must be as many
/// sign changes.
pub fn sparse(points: &[Point]) -> bool {
    let count = |step: usize| {
        let mut last = 0;
        let mut n = 0;
        for s in points.iter().step_by(step).filter_map(Point::sign).filter(|s| *s != 0) {
            n += usize::from(last == -s);
            last = s;
        }
        n
    };
    let all = count(1);
    [2, 3].iter().any(|step| count(*step).abs_diff(all) > 2)
}

/// `ends`: how far off the first and the last place can be, such as 2*pi.
pub fn sample(f: &Fun, places: &[f64], ends: (f64, f64)) -> Vec<Point> {
    let mut points: Vec<Point> = places.iter().map(|x| f.at(*x)).collect();
    let last = points.len().saturating_sub(1);
    for (i, e) in [(0, ends.0), (last, ends.1)] {
        if let Some(p) = points.get_mut(i).filter(|_| e > 0.0) {
            *p = Point { x: p.x, val: f.value(p.x, e).ok() };
        }
    }
    points
}

/// The part of the interval that has been calculated, with the places left and right of it.
pub struct Window<'a> {
    f: &'a Fun,
    places: &'a [f64],
    from: usize,
    to: usize,
    pub points: Vec<Point>,
}

impl<'a> Window<'a> {
    pub fn new(f: &'a Fun, places: &'a [f64]) -> Window<'a> {
        let middle = places.partition_point(|x| *x < 0.0);
        Window { f, places, from: middle, to: middle, points: Vec::new() }
    }

    /// Everything from -w to w.
    pub fn widen(&mut self, w: f64) {
        let from = self.places.partition_point(|x| *x < -w).min(self.from);
        let to = self.places.partition_point(|x| *x <= w).max(self.to);
        let some = |x: &[f64]| x.iter().map(|x| self.f.at(*x)).collect::<Vec<_>>();
        let mut points = some(&self.places[from..self.from]);
        points.append(&mut self.points);
        points.extend(some(&self.places[self.to..to]));
        (self.from, self.to, self.points) = (from, to, points);
    }

    pub fn part(&self, w: f64) -> &[Point] {
        &self.points[self.points.partition_point(|p| p.x < -w)..self.points.partition_point(|p| p.x <= w)]
    }
}
