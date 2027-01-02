//! Adaptive Gauss-Kronrod quadrature (the 10 and 21 point pair of QUADPACK).
use crate::eval::{Func, V};
use std::collections::BinaryHeap;

/// Simple steps of the formula, summed over all x. Keeps the slowest input within seconds.
pub const MAX_WORK: u64 = 30_000_000;

const NODE: [f64; 11] = [
    0.995_657_163_025_808_1, 0.973_906_528_517_171_7, 0.930_157_491_355_708_2, 0.865_063_366_688_984_5, 0.780_817_726_586_416_9, 0.679_409_568_299_024_4, 0.562_757_134_668_604_7,
    0.433_395_394_129_247_2, 0.294_392_862_701_460_2, 0.148_874_338_981_631_22, 0.0,
];
const KRONROD: [f64; 11] = [
    0.011_694_638_867_371_874, 0.032_558_162_307_964_725, 0.054_755_896_574_351_995, 0.075_039_674_810_919_96, 0.093_125_454_583_697_6, 0.109_387_158_802_297_64, 0.123_491_976_262_065_85,
    0.134_709_217_311_473_34, 0.142_775_938_577_060_09, 0.147_739_104_901_338_49, 0.149_445_554_002_916_9,
];
/// For every second node.
const GAUSS: [f64; 5] = [0.066_671_344_308_688_14, 0.149_451_349_150_580_6, 0.219_086_362_515_982_04, 0.269_266_719_309_996_35, 0.295_524_224_714_752_87];

/// Distances from a special point, in half widths: 2/16, 2/64, ... down to the next number.
const PROBES: usize = 27;

#[derive(Debug, Clone, PartialEq)]
pub enum Trouble {
    /// No real value there.
    Outside(f64),
    /// Larger than a computer can store.
    TooLarge(f64),
}

#[derive(Clone, Copy, Debug)]
pub struct Panel {
    pub lo: f64,
    pub hi: f64,
    pub value: f64,
    /// Integral of |f|, roughly.
    pub size: f64,
    pub err: f64,
    /// Part of the error that smaller panels cannot remove.
    pub noise: f64,
    /// Largest possible error where f has no sure digit, because nearly equal numbers were
    /// subtracted.
    pub lost: f64,
    /// Width of these places.
    pub blind: f64,
    /// Largest |f| at the others.
    pub top: f64,
    /// f is positive and negative in it.
    pub mixed: bool,
    /// An end is a special point, where f is checked at tiny distances too.
    pub special: (bool, bool),
}

impl PartialEq for Panel {
    fn eq(&self, o: &Panel) -> bool {
        self.cmp(o).is_eq()
    }
}
impl Eq for Panel {}
impl PartialOrd for Panel {
    fn partial_cmp(&self, o: &Panel) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Panel {
    fn cmp(&self, o: &Panel) -> std::cmp::Ordering {
        self.err.total_cmp(&o.err)
    }
}

pub struct Rule<'a> {
    f: &'a Func,
    /// With Some(c), x is c + 1/t: what happens next to c is then far away, where swings are as
    /// wide as elsewhere.
    around: Option<f64>,
    /// Weights that continue the polynomial of a panel to the probes at its left end.
    probe: Vec<[f64; 21]>,
}

/// Sums of a set of panels.
#[derive(Default, Clone, Copy, Debug)]
pub struct Sum {
    pub value: f64,
    pub size: f64,
    pub err: f64,
    pub noise: f64,
}

pub fn sum(panels: &[Panel]) -> Sum {
    panels.iter().fold(Sum::default(), |s, p| Sum { value: s.value + p.value, size: s.size + p.size, err: s.err + p.err, noise: s.noise + p.noise })
}

fn node(i: usize) -> f64 {
    if i <= 10 { -NODE[i] } else { NODE[20 - i] }
}

/// Same signs at two places x < y, but f heads for the axis from both sides: it can cross twice.
fn dips(a: V, b: V, gap: f64) -> bool {
    let s = a.v.signum();
    s == b.v.signum() && s * a.d < 0.0 && s * b.d > 0.0 && s * (a.v + a.d * gap) < 0.0 && s * (b.v - b.d * gap) < 0.0
}

impl<'a> Rule<'a> {
    pub fn new(f: &'a Func) -> Rule<'a> {
        let probe = (0..PROBES)
            .map(|j| {
                let t = -1.0 + 2.0 * 0.25f64.powi(j as i32 + 2);
                std::array::from_fn(|i| (0..21).filter(|k| *k != i).map(|k| (t - node(k)) / (node(i) - node(k))).product())
            })
            .collect();
        Rule { f, around: None, probe }
    }

    pub fn near(&self, c: f64) -> Rule<'a> {
        Rule { f: self.f, around: Some(c), probe: self.probe.clone() }
    }

    /// From the variable of the panels to x.
    pub fn x(&self, t: f64) -> f64 {
        self.around.map_or(t, |c| c + 1.0 / t)
    }

    pub fn at(&self, t: f64) -> V {
        let Some(c) = self.around else { return self.f.at(t) };
        let x = c + 1.0 / t;
        let (a, s) = (self.f.at(x), 1.0 / (t * t));
        if a.v.is_nan() {
            return a;
        }
        // The slope only serves for the rounding of x
        V { v: a.v * s, d: x * a.d * s / t, e: a.e * s + f64::EPSILON * (a.v * s).abs() }
    }

    pub fn tired(&self) -> bool {
        self.f.work.get() > MAX_WORK
    }

    /// Leaves work for what comes after.
    pub fn halfway(&self) -> bool {
        self.f.work.get() > MAX_WORK / 2
    }

    /// Past the time for details, too.
    pub fn exhausted(&self) -> bool {
        self.f.work.get() > MAX_WORK / 2 * 3
    }

    /// The value at x; a single hole such as 0/0 is replaced by its neighbor.
    fn value(&self, x: f64, width: f64) -> Result<V, Trouble> {
        let a = self.at(x);
        if a.v.is_finite() {
            return Ok(a);
        }
        if a.outside() {
            return Err(Trouble::Outside(self.x(x)));
        }
        for s in [1e-7, -1e-7, 1e-4, -1e-4] {
            let b = self.at(x + s * width);
            if b.v.is_finite() {
                return Ok(b);
            }
        }
        Err(Trouble::TooLarge(self.x(x)))
    }

    /// The places in a panel with f times their weights: their sum is the integral.
    pub fn weighted(&self, p: &Panel) -> Vec<(f64, f64)> {
        let half = (p.hi - p.lo) / 2.0;
        (0..21).map(|i| (p.lo + half + half * node(i), KRONROD[i.min(20 - i)] * half)).map(|(x, w)| (x, w * self.at(x).v)).collect()
    }

    pub fn panel(&self, lo: f64, hi: f64, special: (bool, bool)) -> Result<Panel, Trouble> {
        let half = (hi - lo) / 2.0;
        let mid = lo + half;
        let mut v = [0.0; 21];
        let (mut kronrod, mut gauss, mut size, mut noise) = (0.0, 0.0, 0.0, 0.0);
        let (mut plus, mut minus) = (false, false);
        let (mut lost, mut blind, mut top) = (0.0, 0.0, 0.0f64);
        let mut last: Option<(f64, V)> = None;
        for (i, v) in v.iter_mut().enumerate() {
            let x = mid + half * node(i);
            let a = self.value(x, half)?;
            *v = a.v;
            let j = i.min(20 - i);
            kronrod += KRONROD[j] * a.v;
            size += KRONROD[j] * a.v.abs();
            // f itself, and x, which is rounded too
            let shift = if a.d.is_finite() { f64::EPSILON / 2.0 * (x * a.d).abs() } else { 0.0 };
            noise += KRONROD[j] * (a.e + shift).min(a.v.abs().max(1e-300));
            if a.e > 0.5 * a.v.abs() {
                lost += KRONROD[j] * a.e.min(1e300);
                blind += KRONROD[j];
            } else {
                top = top.max(a.v.abs());
            }
            if j % 2 == 1 {
                gauss += GAUSS[j / 2] * a.v;
            }
            plus |= a.v > a.e;
            minus |= a.v < -a.e;
            if self.around.is_none() {
                // To the place before it, or to the end of the panel
                let other = |t: f64| { let b = self.at(t); b.v * a.v < 0.0 && b.v.abs() > b.e };
                let crosses = match last {
                    Some((y, b)) => self.dip(y, x, b, a).is_some(),
                    None => a.v * (a.v - a.d * (x - lo)) < 0.0 && other(lo),
                };
                if crosses || i == 20 && a.v * (a.v + a.d * (hi - x)) < 0.0 && other(hi) {
                    (plus, minus) = (true, true);
                }
                last = Some((x, a));
            }
        }
        let mean = kronrod / 2.0;
        let spread: f64 = (0..21).map(|i| KRONROD[i.min(20 - i)] * (v[i] - mean).abs()).sum();
        let mut err = (kronrod - gauss).abs();
        if spread > 0.0 && err > 0.0 {
            err = spread * (200.0 * err / spread).powf(1.5).min(1.0);
        }
        for (side, yes) in [(0, special.0), (1, special.1)] {
            if !yes {
                continue;
            }
            let mut worst = 0.0f64;
            for (j, w) in self.probe.iter().enumerate() {
                let t = 2.0 * 0.25f64.powi(j as i32 + 2);
                let x = if side == 0 { lo + half * t } else { hi - half * t };
                if x <= lo || x >= hi {
                    break;
                }
                let a = self.at(x);
                if a.outside() {
                    return Err(Trouble::Outside(self.x(x)));
                }
                let p: f64 = (0..21).map(|i| w[i] * if side == 0 { v[i] } else { v[20 - i] }).sum();
                let off = (a.v - p).abs() - 2.0 * a.e;
                if a.v.is_finite() && off > 0.0 {
                    worst = worst.max(off * t);
                    plus |= a.v > 2.0 * a.e;
                    minus |= a.v < -2.0 * a.e;
                }
            }
            err += worst;
        }
        Ok(Panel { lo, hi, value: kronrod * half, size: size * half, err: err * half, noise: (noise + f64::EPSILON * size) * half, lost: lost * half, blind: blind * half, top, mixed: plus && minus, special })
    }

    /// Halves the panels with the largest error until the sum is good enough: an error below
    /// 1e-13 of `scale` or of the sizes together. False if it stopped before that.
    pub fn refine(&self, start: Vec<Panel>, scale: f64, most: usize) -> Result<(Vec<Panel>, bool), Trouble> {
        let mut s = sum(&start);
        let mut heap = BinaryHeap::from(start);
        let mut ready: Vec<Panel> = Vec::new();
        let mut good = true;
        let mut left = 0.0;
        while let Some(p) = heap.pop() {
            let goal = (1e-13 * s.size.max(scale)).max(s.noise);
            if s.err - left <= goal {
                // The sums drift: count again before believing it
                let now = heap.iter().map(|p| p.err).sum::<f64>() + p.err;
                if now <= goal {
                    heap.push(p);
                    break;
                }
                s.err = now + left;
            }
            let mid = p.lo + (p.hi - p.lo) / 2.0;
            let narrow = (p.hi - p.lo) <= 16.0 * f64::EPSILON * p.lo.abs().max(p.hi.abs()) || p.hi - p.lo < 1e-290;
            if p.err <= p.noise || narrow {
                left += p.err;
                ready.push(p);
                continue;
            }
            if heap.len() + ready.len() >= most || self.tired() {
                heap.push(p);
                good = false;
                break;
            }
            let a = self.panel(p.lo, mid, (p.special.0, false))?;
            let b = self.panel(mid, p.hi, (false, p.special.1))?;
            s.err += a.err + b.err - p.err;
            s.size += a.size + b.size - p.size;
            s.noise += a.noise + b.noise - p.noise;
            heap.push(a);
            heap.push(b);
        }
        ready.extend(heap);
        ready.sort_by(|a, b| a.lo.total_cmp(&b.lo));
        Ok((ready, good))
    }

    /// A place between x and y beyond the axis, with the value there, if f has the same sign at both
    /// ends: the one closest to the axis is where the slope is 0.
    fn dip(&self, mut x: f64, mut y: f64, a: V, b: V) -> Option<(f64, f64)> {
        if !dips(a, b, y - x) {
            return None;
        }
        for _ in 0..30 {
            let m = x + (y - x) / 2.0;
            let c = self.at(m);
            if c.v * a.v < 0.0 {
                return (c.v.abs() > c.e).then_some((m, c.v));
            }
            if c.d * a.d > 0.0 { x = m } else { y = m }
            // It only touches the axis
            if c.v.abs() <= 1e-9 * a.v.abs() {
                return None;
            }
        }
        None
    }

    /// Places where f changes its sign in a panel.
    pub fn zeros(&self, p: &Panel) -> Vec<f64> {
        let half = (p.hi - p.lo) / 2.0;
        let mut out = Vec::new();
        let mut last: Option<(f64, V)> = None;
        let near = |left: bool| (0..PROBES).map(move |j| half * 2.0 * 0.25f64.powi(j as i32 + 2)).map(move |t| if left { p.lo + t } else { p.hi - t });
        let mut xs: Vec<f64> = (0..21).map(|i| p.lo + half + half * node(i)).collect();
        if p.special.0 {
            xs.extend(near(true));
        }
        if p.special.1 {
            xs.extend(near(false));
        }
        xs.extend([p.lo, p.hi]);
        xs.sort_by(f64::total_cmp);
        for x in xs {
            let a = self.at(x);
            if a.v.is_nan() || a.v.abs() <= a.e {
                continue;
            }
            if let Some((y, b)) = last {
                if b.v.signum() != a.v.signum() {
                    out.push(self.root(y, x, b.v));
                } else if let Some((m, v)) = Some(()).filter(|_| self.around.is_none()).and_then(|_| self.dip(y, x, b, a)) {
                    out.extend([self.root(y, m, b.v), self.root(m, x, v)]);
                }
            }
            last = Some((x, a));
        }
        out
    }

    /// A zero between `a` and `b`, by the Illinois method; `va` is the value at `a`. Its error
    /// counts only squared in an area, because f is almost 0 there.
    pub fn root(&self, mut a: f64, mut b: f64, mut va: f64) -> f64 {
        let mut vb = self.at(b).v;
        let close = 1e-9 * (b - a).abs();
        for k in 0..60 {
            let secant = a - va * (b - a) / (vb - va);
            let x = if k < 30 && secant > a.min(b) && secant < a.max(b) { secant } else { a + (b - a) / 2.0 };
            let w = self.at(x).v;
            if w == 0.0 || w.is_nan() || (x - a).abs() <= close && k > 2 || (b - x).abs() <= close && k > 2 {
                return x;
            }
            if (w > 0.0) == (va > 0.0) {
                (a, va) = (x, w);
                vb /= 2.0;
            } else {
                (b, vb) = (x, w);
                va /= 2.0;
            }
        }
        a + (b - a) / 2.0
    }
}
