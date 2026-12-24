//! Euler-Bernoulli beam of constant section. Lengths are in spans (the span is
//! 1), so results have to be scaled by the span and by EI.
//!
//! With y up, x from the left and V = shear, M = sagging moment: V' = -q,
//! M' = V, (EI y')' = M. Each load adds a term that is integrated exactly.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Support {
    Simple,
    Cantilever,
    Fixed,
    Propped,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Load {
    /// Positive is down.
    Force { p: f64, at: f64 },
    /// Force per span, changing linearly from w1 to w2. Positive is down.
    Spread { from: f64, to: f64, w1: f64, w2: f64 },
    /// Force times spans. Positive is clockwise.
    Couple { m: f64, at: f64 },
}

/// What `Beam::value` returns: each one is the integral of the one before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Load = 0,
    Shear = 1,
    Moment = 2,
    /// EI times the slope.
    Slope = 3,
    /// EI times the deflection, up is positive.
    Deflection = 4,
}

const KINDS: [Kind; 5] = [Kind::Load, Kind::Shear, Kind::Moment, Kind::Slope, Kind::Deflection];

/// A largest value, and the places or stretches (from, to) where it occurs.
#[derive(Clone, Debug, PartialEq)]
pub struct Extreme {
    pub value: f64,
    pub places: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct Beam {
    pub support: Support,
    /// Length in spans: more than 1 with an overhang.
    pub total: f64,
    pub loads: Vec<Load>,
    /// Upward force and sagging moment that the left support puts on the beam.
    pub left_force: f64,
    pub left_moment: f64,
    /// The same for the right support; 0 for the free end of a cantilever.
    pub right_force: f64,
    pub right_moment: f64,
    left_slope: f64,
    scale: f64,
}

/// s^(k-1) / (k-1)! to the right of the point where s is 0.
fn step(k: usize, s: f64, after: bool) -> f64 {
    if s < 0.0 || (s == 0.0 && !after) {
        return 0.0;
    }
    match k {
        1 => 1.0,
        2 => s,
        3 => s * s / 2.0,
        4 => s * s * s / 6.0,
        _ => 0.0,
    }
}

impl Load {
    /// The k-fold integral of this load from the left end to x.
    fn integral(&self, k: usize, x: f64, after: bool) -> f64 {
        match *self {
            Load::Force { p, at } => p * step(k, x - at, after),
            // A clockwise couple raises the sagging moment.
            Load::Couple { m, at } => if k < 2 { 0.0 } else { -m * step(k - 1, x - at, after) },
            Load::Spread { from, to, w1, w2 } => {
                let q = |t: f64| w1 + (w2 - w1) * (t - from) / (to - from);
                if k == 0 {
                    let inside = (x > from || (x == from && after)) && (x < to || (x == to && !after));
                    return if inside { q(x) } else { 0.0 };
                }
                let end = x.min(to);
                if end <= from {
                    return 0.0;
                }
                // Three-point Gauss-Legendre is exact up to degree 5; this has
                // at most degree 4.
                let (middle, half) = ((from + end) / 2.0, (end - from) / 2.0);
                let node = 0.6f64.sqrt() * half;
                let f = |t: f64| q(t) * step(k, x - t, true);
                half * (5.0 * f(middle - node) + 8.0 * f(middle) + 5.0 * f(middle + node)) / 9.0
            }
        }
    }

    fn size(&self) -> f64 {
        match *self {
            Load::Force { p, .. } => p.abs(),
            Load::Couple { m, .. } => m.abs(),
            Load::Spread { from, to, w1, w2 } => (w1.abs() + w2.abs()) * (to - from) / 2.0,
        }
    }
}

impl Beam {
    pub fn new(support: Support, total: f64, loads: Vec<Load>) -> Self {
        let sum = |k: usize, x: f64| loads.iter().map(|l| l.integral(k, x, true)).sum::<f64>();
        let whole = sum(1, total);
        // y(1) = 0 and y'(1) = 0 are the conditions that use these two.
        let (slope, deflection) = (sum(3, 1.0), sum(4, 1.0));
        let (left_force, left_moment, left_slope) = match support {
            Support::Cantilever => (whole, sum(2, 1.0) - whole, 0.0),
            Support::Simple => {
                let force = sum(2, total) - whole * (total - 1.0);
                (force, 0.0, deflection - force / 6.0)
            }
            Support::Fixed => {
                let force = 12.0 * (slope / 2.0 - deflection);
                (force, slope - force / 2.0, 0.0)
            }
            Support::Propped => {
                let moment = sum(2, 1.0);
                let force = 3.0 * (moment / 2.0 - deflection);
                (force, moment - force, 0.0)
            }
        };
        let scale = loads.iter().map(Load::size).sum();
        let mut beam = Self { support, total, loads, left_force, left_moment, right_force: 0.0, right_moment: 0.0, left_slope, scale };
        if support != Support::Cantilever {
            beam.right_force = whole - left_force;
        }
        if support == Support::Fixed {
            beam.right_moment = left_moment + left_force - sum_at(&beam.loads);
        }
        for (v, kind) in [(&mut beam.left_force, Kind::Shear), (&mut beam.left_moment, Kind::Moment), (&mut beam.right_force, Kind::Shear), (&mut beam.right_moment, Kind::Moment)] {
            if v.abs() < noise(scale, total, kind) {
                *v = 0.0;
            }
        }
        beam
    }

    /// The value at x; `after` picks the side where a load or support at x
    /// makes it jump. Rounding noise is returned as 0.
    pub fn value(&self, kind: Kind, x: f64, after: bool) -> f64 {
        let k = kind as usize;
        let (v, m, s) = (self.left_force, self.left_moment, self.left_slope);
        let mut sum = match kind {
            Kind::Load => 0.0,
            Kind::Shear => v,
            Kind::Moment => m + v * x,
            Kind::Slope => s + x * (m + v * x / 2.0),
            Kind::Deflection => x * (s + x * (m / 2.0 + v * x / 6.0)),
        };
        if self.total > 1.0 {
            sum += self.right_force * step(k, x - 1.0, after);
        }
        sum -= self.loads.iter().map(|l| l.integral(k, x, after)).sum::<f64>();
        if sum.abs() < self.noise(kind) { 0.0 } else { sum }
    }

    fn noise(&self, kind: Kind) -> f64 {
        noise(self.scale, self.total, kind)
    }

    /// Stretches between loads and supports; inside, everything is smooth.
    pub fn stretches(&self) -> Vec<(f64, f64)> {
        let mut at = vec![0.0, 1.0, self.total];
        for l in &self.loads {
            match *l {
                Load::Force { at: a, .. } | Load::Couple { at: a, .. } => at.push(a),
                Load::Spread { from, to, .. } => at.extend([from, to]),
            }
        }
        at.sort_by(f64::total_cmp);
        at.dedup();
        at.windows(2).filter(|w| w[1] - w[0] > 1e-9).map(|w| (w[0], w[1])).collect()
    }

    /// Every point between lo and hi where this value can be largest: the ends
    /// of the stretches and the zeros of its derivative.
    fn candidates(&self, kind: Kind, lo: f64, hi: f64) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        for (p, q) in self.stretches().into_iter().filter(|(p, q)| *p >= lo - 1e-12 && *q <= hi + 1e-12) {
            let mut points = vec![(p, true), (q, false)];
            // Between two zeros of its derivative a function has at most one
            // zero, so each level gives the intervals for the next.
            for lower in &KINDS[..kind as usize] {
                let mut zeros = Vec::new();
                for w in points.windows(2) {
                    let (fa, fb) = (self.value(*lower, w[0].0, w[0].1), self.value(*lower, w[1].0, w[1].1));
                    if fa * fb < 0.0 {
                        zeros.push((self.zero(*lower, w[0].0, w[1].0, fa), true));
                    }
                }
                points.extend(zeros);
                points.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
            out.extend(points.into_iter().map(|(x, after)| (x, self.value(kind, x, after))));
        }
        out
    }

    fn zero(&self, kind: Kind, mut a: f64, mut b: f64, fa: f64) -> f64 {
        for _ in 0..80 {
            let c = (a + b) / 2.0;
            let fc = self.value(kind, c, true);
            if fc == 0.0 {
                return c;
            }
            if (fc > 0.0) == (fa > 0.0) { a = c } else { b = c }
        }
        (a + b) / 2.0
    }

    /// The largest value with this sign between lo and hi, if there is one.
    pub fn extreme(&self, kind: Kind, positive: bool, lo: f64, hi: f64) -> Option<Extreme> {
        let sign = if positive { 1.0 } else { -1.0 };
        let points = self.candidates(kind, lo, hi);
        let most = points.iter().map(|p| p.1 * sign).fold(0.0, f64::max);
        if most <= 0.0 {
            return None;
        }
        let same = |v: f64| v * sign >= most * (1.0 - 1e-9);
        let mut places: Vec<(f64, f64)> = Vec::new();
        for (x, _) in points.into_iter().filter(|p| same(p.1)) {
            match places.last_mut() {
                Some(last) if x - last.1 < 1e-7 || same(self.value(kind, (x + last.1) / 2.0, true)) => last.1 = x,
                _ => places.push((x, x)),
            }
        }
        Some(Extreme { value: most * sign, places })
    }
}

fn sum_at(loads: &[Load]) -> f64 {
    loads.iter().map(|l| l.integral(2, 1.0, true)).sum()
}

/// Values below this are rounding errors of loads of this size.
fn noise(scale: f64, total: f64, kind: Kind) -> f64 {
    1e-13 * scale * total.powi(kind as i32)
}
