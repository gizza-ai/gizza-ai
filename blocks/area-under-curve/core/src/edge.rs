//! Ends where f grows without limit, and infinite ends. The way to such an end is cut into rings,
//! each half (or twice) as wide as the one before. Their sums show whether the integral
//! converges; Wynn's epsilon algorithm then gives the limit.
use crate::quad::{sum, Panel, Rule, Trouble};
use crate::verdict::{verdict, Trend, Verdict};

#[derive(Debug)]
pub enum Edge {
    Converges {
        panels: Vec<Panel>,
        /// The part behind the last panel, with its sign, and its area: infinite if only the
        /// signed integral converges, NaN if that is not clear.
        rest: f64,
        rest_area: f64,
        err: f64,
        area_err: f64,
    },
    /// +1, -1, or 0 if it does not settle.
    Diverges(f64),
    /// True if f swings there, false if it is too close to 1/x.
    Unclear(bool),
    /// The work limit was reached first.
    Unfinished,
}

/// From `c` in the direction `dir`: the part up to the distance `h` (towards a finite end), or
/// everything beyond the distance `h` from 0 (`c` is infinite).
pub fn edge(rule: &Rule, c: f64, dir: f64, h: f64, scale: f64) -> Result<Edge, Trouble> {
    let infinite = c.is_infinite();
    let at = |k: f64| if infinite { dir * h * k.exp2() } else { c + dir * h * (-k).exp2() };
    let most = if infinite {
        1000
    } else if c == 0.0 {
        900
    } else {
        ((h / c.abs()).log2() + 28.0).clamp(8.0, 200.0) as usize
    };
    let mut panels: Vec<Panel> = Vec::new();
    let mut rings: Vec<f64> = Vec::new();
    let mut noise: Vec<f64> = Vec::new();
    let (mut mixed, mut quiet) = (0, 0);
    let mut before = f64::INFINITY;
    let mut total = scale;
    let mut err = 0.0;
    let mut tried = false;
    for k in 0..most {
        let (x, y) = (at(k as f64), at(k as f64 + 1.0));
        let (lo, hi) = (x.min(y), x.max(y));
        if !(lo.is_finite() && hi.is_finite()) || lo == hi {
            break;
        }
        if infinite && k >= 6 && before > 1e-15 * total && rule.at(y).v == 0.0 && too_far(rule, x, y, 1e-15 * total) {
            break;
        }
        let parts = if infinite { 4 } else { 1 };
        let cut = |i: usize| if i == parts { hi } else { lo + (hi - lo) * i as f64 / parts as f64 };
        let first: Result<Vec<Panel>, Trouble> = (0..parts).map(|i| rule.panel(cut(i), cut(i + 1), (false, false))).collect();
        let done = first.and_then(|p| rule.refine(p, total, 20_000));
        let (ring, good) = match done {
            Ok(r) => r,
            // Waves that grow: the sign of the last ring says nothing
            Err(Trouble::TooLarge(_)) if k >= 2 && infinite && mixed > 0 => {
                return Ok(match if tried { Edge::Unclear(true) } else { waves(rule, dir, h, scale)? } {
                    Edge::Diverges(sign) => Edge::Diverges(sign),
                    _ => Edge::Unclear(true),
                });
            }
            // e^x/(1+e^x)^2 is inf/inf far out, although it is long zero
            Err(Trouble::TooLarge(_)) if k >= 2 => {
                let far = rings.last().copied().unwrap_or(0.0).abs();
                let before = rings.iter().rev().nth(1).copied().unwrap_or(0.0).abs();
                if far < 1e-12 * total && far <= before {
                    err += far;
                    return Ok(Edge::Converges { panels, rest: 0.0, rest_area: 0.0, err, area_err: err });
                }
                if far > before {
                    return Ok(Edge::Diverges(rings.last().map_or(0.0, |r| r.signum())));
                }
                break;
            }
            // Too large from the start, and from there on everywhere: e^(1/x^3)
            Err(Trouble::TooLarge(_)) if (1..40).all(|j| rule.at(at((k + j) as f64)).v.abs() > 1e290) => {
                return Ok(Edge::Diverges(rule.at(at(k as f64 + 1.0)).v.signum()));
            }
            Err(e) => return Err(e),
        };
        let s = sum(&ring);
        let own = if infinite || c == 0.0 { 0.0 } else { f64::EPSILON * c.abs() / (h * (-(k as f64)).exp2()) };
        let relative = if s.size > 0.0 { s.noise.max(s.err) / s.size + own } else { 0.0 };
        let vague = s.err > 1e-7 * total || s.err > 1e-3 * s.size;
        if (s.noise + own * s.size > 1e-4 * s.size && s.size > 1e-14 * total || !good && vague) && k >= 6 {
            break;
        }
        total += s.size;
        err += s.err + s.noise + own * s.size;
        rings.push(s.value);
        noise.push(relative);
        let crossings = ring.iter().filter(|p| p.mixed).count();
        mixed = if crossings > 0 { mixed + 1 } else { 0 };
        panels.extend(ring);
        quiet = if s.size <= 1e-17 * total { quiet + 1 } else { 0 };
        // Small is not enough: 1e-20/x is small, but its integral is infinite
        let fall = (s.size / before).min(1.0).powf(0.9);
        before = s.size;
        let sinks = fall < 0.99 || s.size == 0.0 || relative > 0.01;
        if quiet >= 2 && k >= 4 && sinks && calm(rule, &at, k, 1e-15 * total) && falls(rule, &at, k, most, &|j| 3.0 * s.size * fall.powf(j)) {
            return Ok(Edge::Converges { panels, rest: 0.0, rest_area: 0.0, err, area_err: err });
        }
        // Ordinary waves end when the rings get narrower than they are; those of sin(1/x) do not
        if !infinite && (mixed >= 14 || crossings > 40 && k >= 10) {
            return Ok(Edge::Unclear(true));
        }
        if infinite && (mixed >= 3 && k >= 4 || crossings > 40) && !tried {
            tried = true;
            match waves(rule, dir, h, scale)? {
                // The swings stop somewhere: go on with rings
                Edge::Unclear(_) | Edge::Unfinished => {}
                found => return Ok(found),
            }
        }
        let n = rings.len();
        if n >= 12 && (n % 4 == 0 && n <= 60 || n % 60 == 0) {
            let v = verdict(&rings, relative, false);
            if let Verdict::Converges(rest, e) = v {
                // They must go on falling as fast
                let fall = (rings[n - 1] / rings[n - 2]).abs().min(1.0).powf(0.9);
                let limit = |j: f64| 3.0 * rings[n - 1].abs() * fall.powf(j);
                if e <= 2e-13 * total && calm(rule, &at, k, 1.5 * rings[n - 1].abs()) && falls(rule, &at, k, most, &limit) {
                    return Ok(Edge::Converges { panels, rest, rest_area: rest.abs(), err: err + e, area_err: err + e });
                }
            }
            // Only far out is it certain that this is how f goes on.
            let clearly = Trend::new(&rings, n / 2, 3 * n / 4).a < -0.01 || (rings[n - 1] / rings[n - 2] - 1.0).abs() < 1e-9;
            if n >= 120 && clearly && v == Verdict::Diverges && goes_on(rule, &at, k, most, rings[n - 1].abs()) {
                return Ok(Edge::Diverges(rings[n - 1].signum()));
            }
        }
        if rule.tired() {
            break;
        }
    }
    // Cancellation far out, as in sqrt(x^2+1)-x, can hide what the rings before it show
    let clear = noise.iter().position(|e| *e > 1e-7).unwrap_or(noise.len());
    let mut last = verdict(&rings, noise.last().copied().unwrap_or(0.0), true);
    if last == Verdict::Unclear && clear >= 12 && verdict(&rings[..clear], 1e-7, true) == Verdict::Diverges {
        last = Verdict::Diverges;
    }
    Ok(match last {
        Verdict::Converges(rest, e) => Edge::Converges { panels, rest, rest_area: rest.abs(), err: err + e, area_err: err + e },
        Verdict::Diverges => Edge::Diverges(rings.last().map_or(0.0, |r| r.signum())),
        Verdict::Unclear if rule.tired() => Edge::Unfinished,
        Verdict::Unclear => Edge::Unclear(mixed > 0),
    })
}

/// Is f = 0 at y only because x ln(x)^2 in 1/(x ln(x)^2) is too large to be stored? Then x times f
/// is not small just before it.
fn too_far(rule: &Rule, mut x: f64, mut y: f64, small: f64) -> bool {
    for _ in 0..60 {
        let mid = x + (y - x) / 2.0;
        if rule.at(mid).v == 0.0 { y = mid } else { x = mid }
    }
    (x * rule.at(x).v).abs() > small
}

/// Distance times |f| at some places behind ring k, with the number of rings up to there. Only
/// where f has sure digits.
fn beyond<'a>(rule: &'a Rule, at: &'a dyn Fn(f64) -> f64, k: usize, most: usize) -> impl Iterator<Item = (f64, f64)> + 'a {
    let c = Some(at(1e9)).filter(|c| c.is_finite()).unwrap_or(0.0);
    (1..300).map(move |j| j as f64 / 300.0 * (most - k) as f64 + 0.37 * (j % 3) as f64).map(move |j| (j, at(k as f64 + j))).take_while(|(_, x)| x.is_finite()).filter_map(move |(j, x)| {
        let a = rule.at(x);
        (x != c && !a.v.is_nan() && a.e <= 0.01 * a.v.abs()).then(|| (j, (x - c).abs() * a.v.abs()))
    })
}

/// Is distance times |f| below a falling limit at all places behind ring k?
fn falls(rule: &Rule, at: &dyn Fn(f64) -> f64, k: usize, most: usize, limit: &dyn Fn(f64) -> f64) -> bool {
    beyond(rule, at, k, most).all(|(j, v)| v <= limit(j) || v < 1e-290)
}

/// A divergent integral can only go on if distance times |f| does not fall much faster than 1/k.
fn goes_on(rule: &Rule, at: &dyn Fn(f64) -> f64, k: usize, most: usize, last: f64) -> bool {
    let v: Vec<(f64, f64)> = beyond(rule, at, k, most).collect();
    // Waves are 0 now and then, so the largest of several counts
    v.chunks(12).all(|c| c.iter().any(|(j, v)| v * (k as f64 + j) >= 0.02 * last * k as f64))
}

/// Does f stay small behind ring k? Compares distance times |f| with the last ring.
fn calm(rule: &Rule, at: &dyn Fn(f64) -> f64, k: usize, limit: f64) -> bool {
    let c = at(1e9);
    let c = if c.is_finite() { c } else { 0.0 };
    (1..400).map(|j| at(k as f64 + 0.37 + j as f64 * 0.77)).take_while(|x| x.is_finite()).all(|x| {
        if x == c {
            return true;
        }
        let a = rule.at(x);
        !a.v.is_finite() || a.e > 0.01 * a.v.abs() || (x - c).abs() * a.v.abs() <= limit
    })
}

/// Means of neighbors, again and again: removes what alternates.
fn smooth(sums: &[f64]) -> (f64, f64) {
    let mut s: Vec<f64> = sums[sums.len().saturating_sub(24)..].to_vec();
    let mut out = (s[s.len() - 1], f64::INFINITY);
    while s.len() > 2 {
        let next: Vec<f64> = s.windows(2).map(|w| w[0] + (w[1] - w[0]) / 2.0).collect();
        let change = (next[next.len() - 1] - s[s.len() - 1]).abs() + (next[next.len() - 1] - next[0]).abs() / next.len() as f64;
        if change < out.1 {
            out = (next[next.len() - 1], change);
        }
        s = next;
    }
    out
}

/// Do waves of different lengths beat here? Regular waves change little by little.
fn beating(parts: &[f64]) -> bool {
    parts.windows(3).any(|w| (w[0] - 2.0 * w[1] + w[2]).abs() > 0.01 * (w[0] + w[1] + w[2]))
}

/// The limit of a sum over beating waves, with its error: f is faded out smoothly instead of being
/// cut at a zero. That removes waves of every length, if the window is much longer than they are.
fn faded(rule: &Rule, panels: &[Panel], places: &[f64], all: f64) -> (f64, f64) {
    let n = places.len() - 1;
    let values: Vec<(f64, f64)> = panels.iter().filter(|p| p.lo.abs().max(p.hi.abs()) > places[n / 4]).flat_map(|p| rule.weighted(p)).collect();
    let limit = |i: usize, j: usize| {
        let (a, b) = (places[i], places[j]);
        let out = |x: f64| {
            let t = (x.abs() - a) / (b - a);
            if t <= 0.0 { 0.0 } else if t >= 1.0 { 1.0 } else { 1.0 / (1.0 + (1.0 / t - 1.0 / (1.0 - t)).exp()) }
        };
        all - values.iter().map(|(x, v)| v * out(*x)).sum::<f64>()
    };
    let best = limit(n / 4, n);
    let others = [limit(n / 2, n), limit(n / 4, 3 * n / 4), limit(3 * n / 8, 7 * n / 8)];
    (best, 3.0 * others.iter().fold(0.0f64, |m, v| m.max((v - best).abs())))
}

/// The power with which the waves get smaller with the distance, and how sure it is.
fn shrinking(parts: &[f64], places: &[f64]) -> (f64, f64) {
    let size = (parts.len() / 8).max(1);
    let p: Vec<(f64, f64)> = parts.chunks_exact(size).enumerate().map(|(i, c)| (places[i * size + size / 2].ln(), -(c.iter().sum::<f64>() / size as f64).ln())).collect();
    let n = p.len() as f64;
    let (mx, my) = (p.iter().map(|q| q.0).sum::<f64>() / n, p.iter().map(|q| q.1).sum::<f64>() / n);
    let xx: f64 = p.iter().map(|q| (q.0 - mx).powi(2)).sum();
    let slope = p.iter().map(|q| (q.0 - mx) * (q.1 - my)).sum::<f64>() / xx;
    let left: f64 = p.iter().map(|q| (q.1 - my - slope * (q.0 - mx)).powi(2)).sum();
    (slope, (left / (n - 2.0) / xx).sqrt())
}

/// Where the sums up to the zeros of f go when they do not converge. They are the highest and the
/// lowest values of the integral, so it has a limit only if they all stay on one side.
fn one_side(sums: &[f64]) -> f64 {
    let first = sums[0].signum();
    if sums.iter().all(|s| *s != 0.0 && s.signum() == first) { first } else { 0.0 }
}

/// An infinite end where f keeps changing its sign, such as sin(x)/x: sums from zero to zero.
fn waves(rule: &Rule, dir: f64, h: f64, scale: f64) -> Result<Edge, Trouble> {
    const MOST: usize = 2048;
    let region = |x: f64, y: f64, parts: usize, scale: f64| -> Result<(Vec<Panel>, bool), Trouble> {
        let (lo, hi) = (x.min(y), x.max(y));
        let cut = |i: usize| if i == parts { hi } else { lo + (hi - lo) * i as f64 / parts as f64 };
        let p: Result<Vec<Panel>, Trouble> = (0..parts).map(|i| rule.panel(cut(i), cut(i + 1), (false, false))).collect();
        rule.refine(p?, scale, 6000)
    };
    // Far enough to have found a few zeros
    let mut panels: Vec<Panel> = Vec::new();
    let mut zeros: Vec<f64> = Vec::new();
    for k in 0..30 {
        let (x, y) = (dir * h * 1.25f64.powi(k), dir * h * 1.25f64.powi(k + 1));
        let ring = match region(x, y, 4, scale) {
            Err(Trouble::TooLarge(_)) => return Ok(Edge::Unclear(true)),
            ring => ring?.0,
        };
        let mut z: Vec<f64> = ring.iter().filter(|p| p.mixed).flat_map(|p| rule.zeros(p)).collect();
        z.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
        zeros.extend(z);
        panels.extend(ring);
        if zeros.len() >= 8 || k >= 12 && zeros.len() < 4 {
            break;
        }
    }
    let n = zeros.len();
    if n < 4 {
        return Ok(Edge::Unclear(true));
    }
    let mut z = zeros[n - 1];
    let mut gap = (z - zeros[n - 2]).abs();
    // Up to the last zero that was found
    let (mut panels, _) = region(dir * h, z, panels.len().max(8), scale)?;
    let base = sum(&panels);
    let mut err = base.err + base.noise;
    let (mut sums, mut areas, mut parts, mut places) = (vec![0.0], vec![0.0], vec![], vec![z.abs()]);
    while parts.len() < MOST && !rule.halfway() {
        let side = rule.at(z + dir * gap * 0.02).v;
        let mut step = gap / 7.0;
        let mut x = z + dir * step;
        let mut tries = 0;
        let next = loop {
            let y = x + dir * step;
            let v = rule.at(y).v;
            if !v.is_finite() {
                break None;
            }
            if v != 0.0 && (v > 0.0) != (side > 0.0) {
                break Some(rule.root(x, y, rule.at(x).v));
            }
            x = y;
            tries += 1;
            if tries > 14 {
                step *= 1.3;
            }
            if tries > 90 {
                break None;
            }
        };
        let recent = sums.len().saturating_sub(8).max(1);
        let Some(next) = next else {
            // Too large to be stored from here on
            let grown = parts.len() > 2 && parts[parts.len() - 1] > 1e8 * (base.size + parts[0]);
            return Ok(if grown { Edge::Diverges(one_side(&sums[recent..])) } else { Edge::Unclear(true) });
        };
        let p = match region(z, next, 1, base.size.max(scale)) {
            Err(Trouble::TooLarge(_)) if parts.len() > 2 && parts[parts.len() - 1] > parts[0] => return Ok(Edge::Diverges(one_side(&sums[recent..]))),
            Err(Trouble::TooLarge(_)) => return Ok(Edge::Unclear(true)),
            p => p?.0,
        };
        let s = sum(&p);
        err += s.err + s.noise;
        parts.push(s.size);
        sums.push(sums[sums.len() - 1] + s.value);
        areas.push(areas[areas.len() - 1] + s.value.abs());
        gap = (next - z).abs().max(1e-12 * z.abs());
        z = next;
        places.push(z.abs());
        panels.extend(p);
        // Waves that grow like e^x sin(x) soon hide everything before them
        if parts.len() >= 16 && s.size > 1e12 * (base.size + parts[0]) && parts[parts.len() - 8..].iter().all(|p| *p > 1e3 * (base.size + parts[0])) {
            return Ok(Edge::Diverges(one_side(&sums[sums.len() - 8..])));
        }
        if s.size < 1e-18 * (base.size + areas[areas.len() - 1]) && parts.len() > 2 {
            return Ok(Edge::Converges { panels, rest: 0.0, rest_area: 0.0, err, area_err: err });
        }
    }
    let n = parts.len();
    if n < 64 {
        return Ok(Edge::Unfinished);
    }
    // f may have gone through many waves before the first of these, so what counts is how things
    // fall with the distance z: like z^-p
    let (q, h) = (n / 4, n / 2);
    let middle = |i: usize, j: usize| (places[i] * places[j]).sqrt();
    let way = (middle(h, n) / middle(q, h)).ln();
    if way < 1e-3 {
        return Ok(Edge::Unfinished);
    }
    let mean = |a: &[f64]| a.iter().sum::<f64>() / a.len() as f64;
    let beats = beating(&parts[h..]);
    if beats {
        let (power, unsure) = shrinking(&parts[q..], &places[q..]);
        if power - 3.0 * unsure < 0.02 {
            return Ok(if power < 0.05 && unsure < 0.05 { Edge::Diverges(0.0) } else { Edge::Unclear(true) });
        }
    } else if (mean(&parts[q..h]) / mean(&parts[h..])).ln() < 0.02 * way {
        // sqrt(x) sin(x) + 0.1: the mean wins
        let least = sums[n - n / 8..].iter().fold(f64::INFINITY, |m, s| m.min(s.abs()));
        let most = sums[q..h].iter().fold(0.0f64, |m, s| m.max(s.abs()));
        return Ok(Edge::Diverges(if least > most { one_side(&sums[h..]) } else { 0.0 }));
    }
    // What is left of a sum behind the last place, with its error. Infinite, or NaN if not clear.
    let tail = |v: &dyn Fn(usize) -> f64, exact: f64| -> (f64, f64) {
        let density = |i: usize, j: usize| (v(j) - v(i)) / (places[j] - places[i]);
        let (d1, d2, d3) = (density(n / 8, q), density(q, h), density(h, n));
        if (v(n) - v(h)).abs() <= exact.max(1e-13 * base.size) {
            return (0.0, (v(n) - v(h)).abs() + exact);
        }
        let (p1, p2) = ((d1 / d2).ln() / (middle(q, h) / middle(n / 8, q)).ln(), (d2 / d3).ln() / way);
        if p1.is_nan() || p2.is_nan() || (p1 - p2).abs() > 0.5 {
            // No trend: irregular waves, or a fast end
            return (0.0, 3.0 * (v(n) - v(h)).abs().max((v(h) - v(q)).abs()) + exact);
        }
        if p1 > 1.04 && p2 > 1.04 {
            let rest = d3 * middle(h, n).powf(p2) * places[n].powf(1.0 - p2) / (p2 - 1.0);
            (rest, rest.abs() * (0.02 + 2.0 * (p1 - p2).abs()) / (p2 - 1.0).min(1.0) + exact)
        } else if p1 < 1.01 && p2 < 1.01 {
            (f64::INFINITY * d3.signum(), 0.0)
        } else {
            (f64::NAN, 0.0)
        }
    };
    let even = |i: usize| smooth(&sums[..=i]);
    let (mut rest, mut e) = tail(&|i| even(i).0, even(n).1);
    if beats {
        let (limit, doubt) = faded(rule, &panels, &places, sums[n]);
        let off = (even(n).0 + rest - limit).abs();
        if doubt <= e && rest.is_finite() || !rest.is_finite() && doubt < 0.1 * (even(n).0 - even(h).0).abs() {
            (rest, e) = (limit - even(n).0, doubt);
        } else if rest.is_finite() {
            e = e.max(1.5 * off);
        }
    }
    if rest.is_infinite() {
        return Ok(Edge::Diverges(rest.signum()));
    }
    if rest.is_nan() {
        return Ok(if rule.tired() { Edge::Unfinished } else { Edge::Unclear(true) });
    }
    let value = even(n).0 + rest;
    let (mut rest_area, area_err) = tail(&|i| areas[i], err);
    // Waves without a trend: the area only ends if they get small much faster than 1/x
    let fall = |i: usize, j: usize| (areas[j] - areas[i]) / (places[j] - places[i]);
    let known = base.size + areas[n];
    if rest_area == 0.0 && (area_err > 0.1 * known || area_err > 1e-3 * known && fall(h, n) > fall(q, h) * (-1.5 * way).exp()) {
        rest_area = f64::NAN;
    }
    // Beats can hide that f falls no faster than 1/x
    if beats && rest_area.is_finite() && area_err > 1e-6 * known {
        let heights: Vec<f64> = (q..n).map(|i| parts[i] / (places[i + 1] - places[i])).collect();
        let (power, unsure) = shrinking(&heights, &places[q..]);
        if power - 3.0 * unsure < 1.04 {
            rest_area = f64::NAN;
        }
    }
    Ok(Edge::Converges { panels, rest: value - sums[n], rest_area, err: err + e, area_err })
}
