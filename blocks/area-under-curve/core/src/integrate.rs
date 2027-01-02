//! The definite integral: finds the special points, checks each side of them, and adds up.
use crate::cuts::{cuts, grid, merge};
use crate::edge::{edge, Edge};
use crate::eval::{Func, V};
use crate::quad::{sum, Panel, Rule, Trouble, MAX_WORK};

/// Limits of a finite interval, and where the break points can be.
pub const MAX_X: f64 = 1e15;

#[derive(Debug, Clone)]
pub struct Value {
    /// With a < b.
    pub signed: f64,
    /// Infinite if only the signed integral converges, NaN if that is not clear.
    pub area: f64,
    pub err: f64,
    pub area_err: f64,
    pub points: u64,
    /// Where most of the area is, for the plot.
    pub window: (f64, f64),
    /// Most of the error comes from rounding in f, not from the method.
    pub rounding: bool,
    /// One period was calculated, and it is so long.
    pub period: Option<f64>,
}

/// A place where the integral does not converge: the signs on both sides, 0 if it does not
/// settle, None if that side is fine.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub x: f64,
    pub left: Option<f64>,
    pub right: Option<f64>,
}

#[derive(Debug, Clone)]
pub enum Answer {
    Value(Value),
    /// True if there can be more places than these.
    Diverges(Vec<Place>, bool),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Problem {
    /// No real value between these two.
    Outside(f64, f64),
    TooLarge(f64),
    /// Cannot decide whether it converges there; true if f swings.
    Unclear(f64, bool),
    /// So many waves, and so many are possible.
    Waves(f64, f64),
    /// f is only rounding errors: nearly equal numbers are subtracted.
    Lost,
    TooMany,
    Inaccurate,
    /// The numbers next to this x are too far apart to follow f.
    Steep(f64),
}

/// One side of a special point that needs care, up to the distance `h`.
struct Side {
    c: f64,
    dir: f64,
    h: f64,
    /// f swings faster and faster there, such as sin(1/x) at 0.
    swings: bool,
}

/// Does f keep turning around on the way to `c`?
fn swings(f: &Func, c: f64, dir: f64, h: f64) -> bool {
    let smallest = if c == 0.0 { 1e-12 * h } else { 1e-9 * c.abs() };
    let mut v: Vec<f64> = Vec::new();
    for k in 0..120 {
        let t = h * (-0.37 * k as f64).exp2();
        if t < smallest {
            break;
        }
        let a = f.at(c + dir * t);
        if a.v.is_finite() && a.e < 1e-3 * a.v.abs() {
            v.push(a.v);
        }
    }
    let late = &v[v.len() / 2..];
    let high = late.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let steps: Vec<f64> = late.windows(2).map(|w| w[1] - w[0]).filter(|d| d.abs() > 1e-3 * high).collect();
    late.len() >= 10 && steps.windows(2).filter(|w| w[0] * w[1] < 0.0).count() >= 5
}

/// Error of f at `c` if the last digit of c is wrong, as a part of f.
fn blur(f: &Func, c: f64) -> f64 {
    let a = f.at(c);
    if a.v.is_finite() && a.v != 0.0 && a.d.is_finite() { (a.e + f64::EPSILON * (c * a.d).abs()) / a.v.abs() } else { f64::INFINITY }
}

/// Is f infinite at `c` because of a pole? At e^1000, which is only too large to be stored, the
/// first part that is infinite is infinite next to it too.
fn blows(f: &Func, c: f64, dir: f64, h: f64) -> bool {
    let near = f.all(c + dir * if c == 0.0 { 1e-3 * h } else { h.min(1e-6 * c.abs()) });
    f.at(c).v.is_infinite() && f.all(c).iter().zip(near).find(|(a, _)| a.v.is_infinite()).is_some_and(|(_, b)| b.v.is_finite())
}

/// Does f hardly change from one number to the next at `c`? It does at a pole between two numbers.
fn steady(f: &Func, c: f64, dir: f64) -> bool {
    // Without sure digits, neighbors can have the same value by rounding
    let v = [0.0, 1.0, 2.0, 3.0].map(|k| f.at(c + k * dir * f64::EPSILON * c.abs())).map(|a| if a.e < 1e-3 * a.v.abs() { a.v.abs() } else { f64::INFINITY });
    v.iter().all(|a| a.is_finite() && *a >= 0.8 * v.iter().copied().fold(0.0, f64::max))
}

/// Is a pole so close to the limit `c` that numbers do not tell them apart? If f has a value at c
/// and the pole is a little behind it, f is only steep there.
pub fn at_pole(f: &Func, c: f64, dir: f64, h: f64) -> bool {
    let t = h.min(c.abs() * 1.5e-8);
    let a = f.at(c + dir * t);
    // f is about |x - pole|^-power
    let power = (t * a.d / a.v).abs();
    let b = blur(f, c);
    let falls = f.at(c).v.abs() <= a.v.abs();
    b >= 1e-3 && !steady(f, c, dir) && !falls && (b >= 1.5 * power || power.is_nan())
}

/// f goes smoothly up to its value at `c`, however large that is.
fn arrives(f: &Func, c: f64, dir: f64, h: f64, limit: bool) -> bool {
    if c == 0.0 || blows(f, c, dir, h) || (if limit { at_pole(f, c, dir, h) } else { blur(f, c) >= 1e-3 && !steady(f, c, dir) }) {
        return false;
    }
    let most = 1.5 * f.at(c).v.abs();
    (0..4).map(|k| 4f64.powi(k) * 64.0 * f64::EPSILON * c.abs()).take_while(|t| *t < h).all(|t| f.at(c + dir * t).v.abs() <= most)
}

/// How f behaves next to `c`: grows without limit if `wild`. Checked at tiny distances.
fn grows(f: &Func, c: f64, dir: f64, h: f64) -> bool {
    let smallest = if c == 0.0 { 1e-290 } else { 256.0 * f64::EPSILON * c.abs() };
    let mut v: Vec<f64> = Vec::new();
    for k in 0..330 {
        let t = h * (-3.0 * k as f64).exp2();
        if t < smallest {
            break;
        }
        let a = f.at(c + dir * t);
        if a.v.is_infinite() {
            // x^2 is 0 for a very small x, also in (e^x - 1 - x)/x^2, which has a limit
            // e^(1/x^3) is too large to be stored after a few steps
            return v.len() < 3 && blows(f, c, dir, h) || v.is_empty() || v[v.len() - 1] > 1.01 * v[0];
        }
        if a.v.is_nan() || a.e > 0.1 * a.v.abs() {
            continue;
        }
        v.push(a.v.abs());
    }
    let n = v.len();
    if n < 6 {
        // Only a few numbers long
        return f.at(c).v.is_infinite() || v.last() > v.first() && blur(f, c).is_finite() && blur(f, c) > 1e-3;
    }
    let low = v[..n / 2].iter().copied().fold(0.0, f64::max);
    let steady = v[n - 5..].windows(2).all(|w| w[1] > 1.003 * w[0]);
    let high = v[n - 6..].iter().copied().fold(0.0, f64::max);
    steady && high > 2.0 * low || high > 1e3 * low.max(1e-300) && v[n - 3..].windows(2).any(|w| (w[1] / w[0] - 1.0).abs() > 0.01)
}

/// Cuts from x to y into equal parts, and the outer ones again and again, so that something small
/// next to a special point is not lost in a wide interval.
fn split(x: f64, y: f64, parts: usize, w: &[f64], infinite: bool) -> Vec<f64> {
    let gap = y - x;
    let mut out: Vec<f64> = (0..=parts).map(|i| if i == parts { y } else { x + gap * i as f64 / parts as f64 }).collect();
    let mut t = gap / parts as f64 / 8.0;
    for k in 0..if infinite { 16 } else { 3 } {
        let small = |c: f64| t < 0.1 * if infinite { c.abs().max(1.0) } else { gap / 50.0 };
        if k >= 1 && small(w[0]) && small(w[1]) {
            break;
        }
        out.extend([x + t, y - t]);
        t /= 8.0;
    }
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

/// Widest stretch around x without a real value.
fn stretch(f: &Func, xs: &[f64], x: f64) -> Problem {
    let out = |x: f64| f.at(x).outside();
    let i = xs.partition_point(|y| *y < x).min(xs.len() - 1);
    let (mut lo, mut hi) = (x, x);
    for y in xs[..i].iter().rev() {
        if !out(*y) {
            let (mut p, mut q) = (*y, lo);
            for _ in 0..100 {
                let m = p + (q - p) / 2.0;
                if out(m) { q = m } else { p = m }
            }
            lo = q;
            break;
        }
        lo = *y;
    }
    for y in xs[i..].iter().filter(|y| **y > x) {
        if !out(*y) {
            let (mut p, mut q) = (hi, *y);
            for _ in 0..100 {
                let m = p + (q - p) / 2.0;
                if out(m) { p = m } else { q = m }
            }
            hi = p;
            break;
        }
        hi = *y;
    }
    Problem::Outside(lo, hi)
}

/// Waves of f between a and b, from the slopes at many places. 0 if f is not wavy everywhere.
fn waves(xs: &[f64], values: &[Vec<V>], a: f64, b: f64) -> f64 {
    let f: Vec<V> = values.iter().filter_map(|v| v.last().copied()).collect();
    // Only places that are about a grid step from the next: others crowd around the limits
    let step = (b - a) / 4096.0;
    let mut last = f64::NEG_INFINITY;
    let even: Vec<V> = xs.iter().zip(f).filter(|(x, v)| { let yes = **x - last > 0.3 * step && v.v.is_finite() && v.d.is_finite(); if yes { last = **x } yes }).map(|(_, v)| v).collect();
    // Waves that are 1000 times smaller than others are not worth a refusal
    let top = even.iter().map(|v| v.v.abs()).fold(0.0, f64::max);
    let all = even.len() as f64;
    let even: Vec<V> = even.into_iter().filter(|v| v.v.abs() > 1e-3 * top).collect();
    let turns = even.windows(2).filter(|w| w[0].d * w[1].d < 0.0).count();
    if even.len() < 1000 || turns < even.len() / 4 {
        return 0.0;
    }
    let median = |mut v: Vec<f64>| { v.sort_by(f64::total_cmp); v[v.len() / 2] };
    let middle = median(even.iter().map(|v| v.v).collect());
    let (slope, size) = (median(even.iter().map(|v| v.d.abs()).collect()), median(even.iter().map(|v| (v.v - middle).abs()).collect()));
    if size > 0.0 { slope / size * (b - a) * (even.len() as f64 / all) / std::f64::consts::TAU } else { 0.0 }
}

/// Integral from a to b; a < b.
pub fn integrate(f: &Func, a: f64, b: f64, breaks: &[f64]) -> Result<Answer, Problem> {
    let rule = Rule::new(f);
    let xs = grid(a, b, breaks);
    let trouble = |t: Trouble| match t {
        Trouble::Outside(x) => stretch(f, &xs, x),
        Trouble::TooLarge(x) => Problem::TooLarge(x),
    };
    let values: Vec<Vec<V>> = xs.iter().map(|x| f.all(*x)).collect();
    // The limits themselves may be off by a rounding error
    for (i, v) in values.iter().enumerate() {
        if v[v.len() - 1].outside() && xs[i] != a && xs[i] != b && (xs[i] - a).min(b - xs[i]) > 1e-13 * xs[i].abs() {
            return Err(stretch(f, &xs, xs[i]));
        }
    }
    // About 110 x are needed for each wave, and more where the waves are faster than the usual ones
    let wavy = if a.is_finite() && b.is_finite() { waves(&xs, &values, a, b) } else { 0.0 };
    let center = if a.is_finite() { a } else if b.is_finite() { b } else { 0.0 };
    let (found, many) = cuts(f, &xs, &values, (center, a.is_finite() && b.is_finite()));
    drop(values);
    let mut points = merge(found.into_iter().chain([0.0]).chain(breaks.iter().copied()).collect(), a, b);
    // Turning points of the waves of sin(1/x) close to 0 only split the way to 0
    if a.is_finite() && b.is_finite() {
        let close = 1e-3 * (b - a);
        let wild: Vec<f64> = points.iter().copied().filter(|c| !f.at(*c).v.is_finite() && swings(f, *c, 1.0, close) && swings(f, *c, -1.0, close)).collect();
        points.retain(|x| breaks.contains(x) || wild.iter().all(|c| x == c || (x - c).abs() > close) || blur(f, *x) >= 1e-3);
    }
    // Turning points of growing waves reach up to where f is too large to be stored: leave the way
    // there to the infinite end
    let room = |x: f64| [2.0, 4.0, 8.0].iter().all(|k| !f.at(x * k).v.is_infinite());
    points.retain(|c| {
        let open = *c > 0.0 && b.is_infinite() || *c < 0.0 && a.is_infinite();
        !open || c.abs() < 2.0 || breaks.contains(c) || !f.at(*c).v.is_finite() || room(2.0 * c)
    });
    // Finite ends of the part in the middle
    let (first, last) = (points.first().copied(), points.last().copied());
    let far = |x: Option<f64>, y: f64| (2.0 * x.map_or(0.0, f64::abs)).max(if y.is_finite() { 2.0 * y.abs() } else { 0.0 }).max(2.0);
    let (low, high) = (if a.is_finite() { a } else { -far(first, b) }, if b.is_finite() { b } else { far(last, a) });
    points.insert(0, low);
    points.push(high);

    let mut groups: Vec<(Rule, Vec<Panel>)> = Vec::new();
    let mut known = 0.0;
    let mut places: Vec<Place> = Vec::new();
    let mut edges: Vec<Side> = Vec::new();
    for (i, c) in points.iter().enumerate() {
        for dir in [-1.0, 1.0] {
            let other = if dir < 0.0 { i.checked_sub(1).map(|i| points[i]) } else { points.get(i + 1).copied() };
            let Some(other) = other else { continue };
            // Not a special point: only where the middle part ends
            if (*c == low && !a.is_finite()) || (*c == high && !b.is_finite()) {
                continue;
            }
            let mut h = (other - c).abs() / 2.0;
            if c.abs() > 0.0 {
                h = h.min(c.abs());
            }
            let limit = *c == a || *c == b;
            if limit && arrives(f, *c, dir, h, true) {
                continue;
            }
            if swings(f, *c, dir, h) {
                edges.push(Side { c: *c, dir, h, swings: true });
            } else if !(!limit && arrives(f, *c, dir, h, false)) && grows(f, *c, dir, h) {
                edges.push(Side { c: *c, dir, h, swings: false });
            }
        }
    }
    // There can be poles that were not looked at; the first ones decide if they diverge
    let too_many = many && !edges.is_empty() && a.is_finite() && b.is_finite();
    if too_many {
        edges.truncate(4);
    }
    let most = (MAX_WORK / f.cost() / 150) as f64;
    // A pole decides, however many waves there are
    let busy = wavy > most;
    if busy && edges.is_empty() {
        return Err(Problem::Waves(wavy, most));
    }
    // The rough size of the whole, so that tiny parts do not take long
    let mut ordinary: Vec<Panel> = Vec::new();
    let mut too_large = None;
    // One piece for each wave at once saves the way there
    let parts = ((16.0f64).max(if busy { 0.0 } else { wavy }) as usize / (points.len() - 1)).max(1);
    let infinite = a.is_infinite() || b.is_infinite();
    for w in points.windows(2) {
        let side = |c: f64, dir: f64| edges.iter().find(|e| e.c == c && e.dir == dir).map(|e| e.h);
        let (p, q) = (side(w[0], 1.0), side(w[1], -1.0));
        let (x, y) = (w[0] + p.unwrap_or(0.0), w[1] - q.unwrap_or(0.0));
        if y <= x {
            continue;
        }
        let ends = split(x, y, parts, w, infinite);
        let n = ends.len() - 1;
        for i in 0..n {
            match rule.panel(ends[i], ends[i + 1], (i == 0 && p.is_none(), i == n - 1 && q.is_none())) {
                Ok(panel) => ordinary.push(panel),
                // A pole decides, also if f is too large to be stored long before it
                Err(Trouble::TooLarge(x)) if !edges.is_empty() => too_large = too_large.or(Some(Problem::TooLarge(x))),
                Err(e) => return Err(trouble(e)),
            }
        }
    }
    let scale = ordinary.iter().filter(|p| p.err < 0.1 * p.size).map(|p| p.size).sum::<f64>();
    if a.is_infinite() {
        edges.push(Side { c: a, dir: -1.0, h: -low, swings: false });
    }
    if b.is_infinite() {
        edges.push(Side { c: b, dir: 1.0, h: high, swings: false });
    }
    let (mut rest, mut rest_area, mut err, mut area_err) = (0.0, 0.0, 0.0, 0.0);
    let mut unclear = None;
    for Side { c, dir, h, swings } in &edges {
        let (rule, end) = if *swings { (rule.near(*c), edge(&rule.near(*c), f64::INFINITY, *dir, 1.0 / h, scale)) } else { (Rule::new(f), edge(&rule, *c, *dir, *h, scale)) };
        // Too few numbers between the limits to see it: f further out has the same pole
        let wide = 1e-3 * c.abs();
        let end = match end {
            Ok(Edge::Unclear(_) | Edge::Unfinished) if c.is_finite() && *h < wide => match edge(&rule, *c, *dir, wide, scale) {
                Ok(Edge::Diverges(sign)) => Ok(Edge::Diverges(sign)),
                _ => end,
            },
            end => end,
        };
        match end.map_err(trouble)? {
            Edge::Converges { panels: p, rest: r, rest_area: ra, err: e, area_err: ae } => {
                known += sum(&p).size;
                groups.push((rule, p));
                rest += r;
                rest_area += ra;
                err += e;
                area_err += ae;
            }
            Edge::Diverges(sign) => {
                let i = places.iter().position(|p| p.x == *c).unwrap_or_else(|| {
                    places.push(Place { x: *c, left: None, right: None });
                    places.len() - 1
                });
                if *dir < 0.0 && c.is_finite() || c.is_infinite() && *dir > 0.0 {
                    places[i].left = Some(sign);
                } else {
                    places[i].right = Some(sign);
                }
            }
            Edge::Unclear(swings) => unclear = Some(Problem::Unclear(*c, swings)),
            Edge::Unfinished => unclear = unclear.or(Some(Problem::Inaccurate)),
        }
    }
    // Infinite on one side and not clear on the other: no sign can be named
    if let Some(Problem::Unclear(c, _)) = unclear {
        for p in places.iter_mut().filter(|p| p.x == c && c.is_finite()) {
            let empty = if p.left.is_none() { &mut p.left } else { &mut p.right };
            *empty = empty.or(Some(0.0));
        }
    }
    if !places.is_empty() {
        places.sort_by(|a, b| a.x.total_cmp(&b.x));
        return Ok(Answer::Diverges(places, too_many));
    }
    if too_many {
        return Err(Problem::TooMany);
    }
    if busy {
        return Err(Problem::Waves(wavy, most));
    }
    if let Some(p) = too_large.or(unclear) {
        return Err(p);
    }
    let (mut ordinary, _) = rule.refine(ordinary, known, 100_000).map_err(trouble)?;
    let mut lost: f64 = ordinary.iter().map(|p| p.lost).sum();
    let blind: f64 = ordinary.iter().map(|p| p.blind).sum();
    // A small gap, such as (1 - cos(x))/x^2 next to 0: f is not much larger there than elsewhere
    if blind < 0.1 * (high - low) {
        let top = ordinary.iter().map(|p| p.top).fold(0.0, f64::max);
        lost = lost.min(3.0 * blind * top);
        for p in ordinary.iter_mut().filter(|p| p.blind > 0.25 * (p.hi - p.lo)) {
            let most = top * (p.hi - p.lo);
            p.value = p.value.clamp(-most, most);
            (p.size, p.err, p.noise) = (p.size.min(most), p.err.min(most), p.noise.min(most));
        }
    }
    let s = sum(&ordinary);
    err += s.err + s.noise + lost;
    area_err += s.err + s.noise + lost;
    let rounding = s.noise + lost > 0.5 * err;
    groups.push((rule, ordinary));
    // Parts above and below the axis
    let (mut above, mut below, mut signed) = (0.0, 0.0, rest);
    for (rule, panels) in &groups {
        signed += sum(panels).value;
        for p in panels {
            if !p.mixed {
                if p.value >= 0.0 { above += p.value } else { below -= p.value }
                continue;
            }
            if p.err > 0.01 * p.size || rule.exhausted() {
                // Too fast to follow: its zeros cannot be told apart
                above += (p.size + p.value) / 2.0;
                below += (p.size - p.value) / 2.0;
                area_err += if p.err > 0.01 * p.size { p.size } else { 0.1 * p.size };
                continue;
            }
            let mut ends = vec![p.lo];
            ends.extend(rule.zeros(p));
            ends.push(p.hi);
            let n = ends.len() - 1;
            for (i, w) in ends.windows(2).enumerate() {
                if w[1] <= w[0] {
                    continue;
                }
                let part = rule.panel(w[0], w[1], (i == 0 && p.special.0, i == n - 1 && p.special.1)).map_err(trouble)?;
                if part.value >= 0.0 { above += part.value } else { below -= part.value }
                area_err += part.err.min(part.size);
            }
        }
    }
    let area = above + below + rest_area;
    let least = 4.0 * f64::EPSILON * (above + below);
    let (err, area_err) = (err + least, area_err + least);
    if lost > 0.3 * area && lost > 1e-12 * (high - low) {
        return Err(Problem::Lost);
    }
    // Stopped before the end
    if err > 0.1 * area && !rounding && groups.iter().any(|(r, _)| r.tired()) {
        return Err(Problem::Inaccurate);
    }
    if !signed.is_finite() || lost < 0.3 * area && err > 0.3 * (above + below + rest.abs()) && above + below > 0.0 {
        if blind > 0.0 && lost > 0.01 * area {
            return Err(Problem::Lost);
        }
        let worst = groups.iter().flat_map(|(r, p)| p.iter().map(move |p| (p.err + p.noise, r.x(p.lo)))).max_by(|a, b| a.0.total_cmp(&b.0));
        return Err(worst.filter(|w| !groups.iter().any(|(r, _)| r.tired()) && w.1 != 0.0).map_or(Problem::Inaccurate, |w| Problem::Steep(w.1)));
    }
    // Where 98 % of the area is
    let mut panels: Vec<(f64, f64, f64)> = Vec::new();
    for (rule, p) in &groups {
        panels.extend(p.iter().map(|p| (rule.x(p.lo), rule.x(p.hi))).zip(p).map(|((x, y), p)| (x.min(y), x.max(y), p.size)));
    }
    panels.sort_by(|a, b| a.0.total_cmp(&b.0));
    let all: f64 = panels.iter().map(|p| p.2).sum();
    let (mut lo, mut hi, mut so_far) = (low, high, 0.0);
    // All of it if f is 0 everywhere
    for p in panels.iter().filter(|_| all > 0.0) {
        if so_far <= 0.01 * all {
            lo = p.0;
        }
        if so_far < 0.99 * all {
            hi = p.1;
        }
        so_far += p.2;
    }
    Ok(Answer::Value(Value { signed, area, err, area_err, points: f.points.get(), window: (lo, hi), rounding, period: None }))
}
