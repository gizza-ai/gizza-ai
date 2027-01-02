//! Where f is looked at first, and the special points that the parts of the formula show.
use crate::eval::{Func, V};

/// Special points that are looked at; fewer for long formulas.
const MAX_CUTS: usize = 300;

pub fn grid(a: f64, b: f64, breaks: &[f64]) -> Vec<f64> {
    let (lo, hi) = (if a.is_finite() { a } else { -100f64.max(-b.min(0.0) * 2.0) }, if b.is_finite() { b } else { 100f64.max(a.max(0.0) * 2.0) });
    let mut x = vec![];
    const N: usize = 4096;
    for i in 1..N {
        // Not quite regular, so that a periodic function cannot hide
        let j = ((i * 2_654_435_761) % 1024) as f64 / 1024.0 - 0.5;
        x.push(lo + (hi - lo) * (i as f64 + 0.6 * j) / N as f64);
    }
    let size = if a.is_finite() && b.is_finite() { b - a } else { 1e18 };
    for c in [a, b, 0.0].iter().chain(breaks).filter(|c| c.is_finite()) {
        for k in 0..760 {
            let t = size * (-(k as f64) / 8.0 - 0.01).exp2();
            x.extend([c - t, c + t]);
        }
        x.push(*c);
    }
    x.retain(|x| *x > a && *x < b);
    x.extend([a, b].iter().filter(|x| x.is_finite()));
    x.sort_by(f64::total_cmp);
    x.dedup();
    x
}

/// Between `a` and `b` the value (or slope) of a slot changes its sign.
pub fn refine(f: &Func, slot: usize, mut a: f64, mut b: f64, slope: bool) -> f64 {
    let get = |x: f64| {
        let v = f.slot(slot, x);
        if slope { v.d } else { v.v }
    };
    let va = get(a);
    for _ in 0..200 {
        let x = a + (b - a) / 2.0;
        if x == a || x == b {
            break;
        }
        let v = get(x);
        if v == 0.0 {
            return x;
        }
        if (v > 0.0) == (va > 0.0) { a = x } else { b = x }
    }
    if get(a).abs() <= get(b).abs() { a } else { b }
}

/// Zeros and turning points of the watched parts of the formula.
pub fn cuts(f: &Func, xs: &[f64], values: &[Vec<V>], center: (f64, bool)) -> (Vec<f64>, bool) {
    let mut all = Vec::new();
    let mut many = false;
    let slots = f.watched.len() + 1;
    let cap = ((20_000 / f.size()).clamp(40, MAX_CUTS) / slots).max(8);
    for k in 0..slots {
        let last = k == slots - 1;
        let mut found: Vec<(f64, bool)> = Vec::new();
        // Rounding errors also make a slope change its sign
        let visible = |i: usize| {
            let around = values[i.saturating_sub(1)..(i + 3).min(values.len())].iter().map(|v| v[k]);
            let (lo, hi, e) = around.fold((f64::INFINITY, f64::NEG_INFINITY, 0.0), |(lo, hi, e): (f64, f64, f64), a| (lo.min(a.v), hi.max(a.v), e.max(a.e)));
            hi - lo > 8.0 * e
        };
        for (i, w) in values.windows(2).enumerate() {
            let (p, q) = (w[0][k], w[1][k]);
            let (x, y) = (xs[i], xs[i + 1]);
            let changes = |a: f64, b: f64| a.is_finite() && b.is_finite() && a != 0.0 && b != 0.0 && (a > 0.0) != (b > 0.0);
            // A pole exactly at one of the places
            if !p.v.is_finite() && i > 0 && q.v.is_finite() && values[i - 1][k].v.is_finite() {
                found.push((x, true));
                continue;
            }
            if !last && p.v == 0.0 && i > 0 && q.v != 0.0 && values[i - 1][k].v != 0.0 {
                found.push((x, true));
            }
            if !last && changes(p.v, q.v) {
                found.push((x, false));
            } else if changes(p.d, q.d) && visible(i) || (p.d == 0.0 && p.v.is_finite() && i > 0 && changes(values[i - 1][k].d, q.d)) {
                found.push((x, p.d == 0.0));
            } else {
                continue;
            }
            let n = found.len() - 1;
            if !found[n].1 {
                found[n] = (y, false);
            }
        }
        // A regular wave has many of them; the first ones show what kind of places they are. On
        // the way to infinity they also decide where the middle part ends.
        let most = if center.1 { cap } else { 12 };
        if found.len() > if center.1 { cap } else { 5 * most } {
            if last {
                continue;
            }
            many = true;
            found.sort_by(|a, b| (a.0 - center.0).abs().total_cmp(&(b.0 - center.0).abs()));
            // The closest ones, and the last ones: with tan(1/x) those are further apart
            let close = if center.1 { most / 2 } else { most };
            found.drain(close..found.len() - (most - close));
        }
        for (x, exact) in found {
            if exact {
                all.push(x);
                continue;
            }
            let i = xs.partition_point(|y| *y < x);
            let (p, q) = (values[i - 1][k], values[i][k]);
            let slope = !(p.v.is_finite() && q.v.is_finite() && p.v != 0.0 && q.v != 0.0 && (p.v > 0.0) != (q.v > 0.0)) || last;
            all.push(refine(f, f.index(k), xs[i - 1], x, slope));
        }
    }
    (all, many)
}

/// Keeps one of several points that are the same but for rounding: the shortest one.
pub fn merge(mut all: Vec<f64>, a: f64, b: f64) -> Vec<f64> {
    let same = |x: f64, y: f64| y.is_finite() && (x - y).abs() <= 1e-14 * x.abs().max(y.abs());
    // Closer to 0 than this, a change of sign comes from numbers that are too small to be stored
    let tiny = 1e-30 * if b - a < f64::INFINITY { b - a } else { 1.0 };
    all.retain(|x| (*x == 0.0 || x.abs() > tiny) && *x > a && *x < b && !same(*x, a) && !same(*x, b));
    all.sort_by(f64::total_cmp);
    let mut out: Vec<f64> = Vec::new();
    for x in all {
        match out.last_mut() {
            Some(y) if same(*y, x) => {
                if x.to_string().len() < y.to_string().len() {
                    *y = x;
                }
            }
            _ => out.push(x),
        }
    }
    out
}
