//! What a series of rings says: does its sum converge, and to what?

#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// Sum of all rings that follow, with its error.
    Converges(f64, f64),
    Diverges,
    Unclear,
}

/// Wynn's epsilon algorithm: the limit of the partial sums with an error estimate.
/// Unless they are `regular`, only the last estimates count, because a small difference before them can be luck.
pub fn epsilon(sums: &[f64], regular: bool) -> (f64, f64) {
    let mut best: Vec<f64> = Vec::new();
    let mut row: Vec<f64> = Vec::new();
    for s in sums {
        // `row` is the last rising diagonal: eps_0(n-1), eps_1(n-2), ...
        let mut new = vec![*s];
        let mut stop = false;
        for (k, old) in row.iter().enumerate() {
            let d = new[k] - old;
            let base = if k == 0 { 0.0 } else { row[k - 1] };
            if k % 2 == 0 && d.abs() <= 4.0 * f64::EPSILON * new[k].abs() {
                stop = true;
                break;
            }
            if d == 0.0 {
                break;
            }
            new.push(base + 1.0 / d);
            if new.len() > 40 {
                break;
            }
        }
        let even = new.len() - 1 - (new.len() - 1) % 2;
        best.push(if stop { new[even] } else { new[even.min(new.len() - 1)] });
        row = new;
    }
    let n = best.len();
    let from = (n / 2).max(3).min(n.saturating_sub(1));
    let mut out = (best[n - 1], f64::INFINITY);
    for i in if regular { from } else { n - 1 }..n {
        let err = (best[i] - best[i - 1]).abs() + if i > 1 { (best[i - 1] - best[i - 2]).abs() } else { 0.0 };
        if err <= out.1 && best[i].is_finite() {
            out = (best[i], err);
        }
    }
    out
}

/// What follows if the rings go on like (k + k0)^-s, as with 1/(x ln(x)^s).
struct Slow {
    s: f64,
    /// How much s changes from one part of the rings to the next: nothing if they do go on so.
    drift: f64,
    rest: f64,
    err: f64,
}

/// The ring from u to u + 1 is the integral of u^-s, so that ln(r_(k-1) / r_k) is about s/u, and
/// 1/that grows by 1/s from ring to ring. This gives s without knowing k0.
fn slow(r: &[f64], noise: f64) -> Option<Slow> {
    let n = r.len();
    let (i, j, k) = (n / 2, 3 * n / 4, n - 1);
    let fit = |i: usize, k: usize| -> (f64, f64) {
        let l = |k: usize| (r[k - 1] / r[k]).ln();
        let mut s = (k - i) as f64 / (1.0 / l(k) - 1.0 / l(i));
        let mut u = 0.0;
        for _ in 0..6 {
            let inverse = |k: usize| 1.0 / l(k) * (1.0 + (s + 2.0) / 12.0 * (l(k) / s).powi(2));
            u = s * inverse(k);
            s = (k - i) as f64 / (inverse(k) - inverse(i));
        }
        // The first ring that is missing begins at u + 1
        (s, r[k] / ((1.0 - 1.0 / (u + 1.0)).powf(1.0 - s) - 1.0))
    };
    let ((s1, rest1), (s, rest)) = (fit(i, j), fit(j, k));
    let rest1 = rest1 - r[j + 1..].iter().sum::<f64>();
    let (_, rest2) = fit(i, k);
    let unsure = 16.0 * noise * k as f64 / s;
    let err = 3.0 * ((rest - rest1).abs() + (rest - rest2).abs()) + rest.abs() * (1e-9 + unsure * (k as f64).ln() / (s - 1.0).abs());
    (s > 0.0 && s < 50.0).then_some(Slow { s, drift: (s - s1).abs() + unsure, rest, err })
}

/// ln(r_(k-1) / r_k) = a + s/m with m = k + k0, as with ln(x)^-s x^-(1+a). Whether a is above 0
/// decides about convergence before s does.
#[derive(Clone, Copy)]
pub struct Trend {
    pub a: f64,
    s: f64,
    /// For the last ring.
    m: f64,
}

/// A ring is an integral and not one value of f: this much larger than s/m.
fn bend(s: f64, m: f64) -> f64 {
    s * (s + 2.0) / (12.0 * m * m * m)
}

impl Trend {
    /// Through three rings.
    pub fn new(r: &[f64], k1: usize, k2: usize) -> Trend {
        let k = [k1, k2, r.len() - 1];
        let l = k.map(|k| (r[k - 1] / r[k]).ln());
        let d = [(k[1] - k[0]) as f64, (k[2] - k[1]) as f64];
        let mut out = Trend { a: l[2], s: 0.0, m: f64::INFINITY };
        let mut v = l;
        for _ in 0..8 {
            let (p, q) = ((v[0] - v[1]) * d[1], (v[1] - v[2]) * d[0]);
            let a = (p * v[2] - q * v[0]) / (p - q);
            let s = (d[0] + d[1]) / (1.0 / (v[2] - a) - 1.0 / (v[0] - a));
            let m = s / (v[2] - a);
            if !(a.is_finite() && s.is_finite() && m.is_finite()) {
                break;
            }
            out = Trend { a, s, m };
            let back = [d[0] + d[1], d[1], 0.0];
            v = std::array::from_fn(|i| l[i] - bend(s, m - back[i]));
        }
        out
    }

    /// Sum of all rings after the last one, as a part of it.
    fn rest(&self) -> Option<f64> {
        if self.a < 5e-5 {
            return None;
        }
        let (mut sum, mut ring, mut m) = (0.0, 1.0, self.m);
        for _ in 0..3_000_000 {
            m += 1.0;
            let l = self.a + self.s / m + bend(self.s, m);
            ring *= (-l).exp();
            sum += ring;
            if l > 0.0 && ring < 1e-17 * sum * l {
                return Some(sum);
            }
        }
        None
    }
}

/// What the rings say. `noise` is the relative error of the last ring. With `last`, no more rings
/// will come, so that a slow calculation is worth it.
pub fn verdict(r: &[f64], noise: f64, last: bool) -> Verdict {
    let n = r.len();
    if n < 6 || r[n / 2 - 1..].iter().any(|v| v.signum() != r[n - 1].signum() || *v == 0.0) {
        return Verdict::Unclear;
    }
    // 1 - ratio of neighbors: constant for a power of x, falling like s/k with logarithms
    let loss = |k: usize| 1.0 - r[k] / r[k - 1];
    let (k1, k2) = ((n / 2) as f64, (n - 1) as f64);
    let (l1, l2) = (loss(n / 2), loss(n - 1));
    let sums: Vec<f64> = r.iter().scan(0.0, |s, v| { *s += v; Some(*s) }).collect();
    if l2.abs() <= (20.0 * noise).max(1e-9) {
        return if l1 <= 0.5 && noise < 1e-5 { Verdict::Diverges } else { Verdict::Unclear };
    }
    let trends = [Trend::new(r, n / 2, 3 * n / 4), Trend::new(r, n / 3, 2 * n / 3)];
    let (limit, vague) = (trends[0].a, (trends[0].a - trends[1].a).abs());
    let none = 1e-8 + 20.0 * noise + 5.0 * vague;
    let steady = (l1 - l2).abs() <= 0.05 * l2.abs() + 20.0 * noise;
    // The ratios of a power of x and logarithms go one way; with waves they go up and down
    let turns: Vec<f64> = (n / 2 + 1..n).map(|k| loss(k) - loss(k - 1)).collect();
    let one_way = turns.iter().all(|t| *t >= 0.0) || turns.iter().all(|t| *t <= 0.0) || turns.iter().all(|t| t.abs() <= 1e-10 + 20.0 * noise);
    // A pole such as 1/sin(x): what is not 1/x fades away by half from ring to ring
    // (three pairs, because ln(x)/x^1.001 also has such a pair where it is largest)
    let fades = (0..3).filter(|j| n >= 4 + 2 * j).all(|j| loss(n - 1 - 2 * j).abs() < 0.6 * loss(n - 3 - 2 * j).abs());
    if l2.abs() < 1e-3 && l2.abs() < 0.1 * l1.abs() && fades && noise < 1e-5 {
        return Verdict::Diverges;
    }
    // Waves on top of something that grows
    if !one_way && n >= 8 && (n / 2..n).all(|k| loss(k) < -0.6) {
        return Verdict::Diverges;
    }
    // Faster and faster, like e^x
    if loss(n - 1) < loss(n - 2) && loss(n - 2) < loss(n - 3) && loss(n - 3) < -1.0 {
        return Verdict::Diverges;
    }
    // f has waves, but its mean goes on like 1/x
    let mean = 1.0 - (r[n - 1] / r[n / 2]).powf(1.0 / (k2 - k1));
    if !steady && !one_way && n >= 10 && mean.abs() < 5e-4 {
        return Verdict::Diverges;
    }
    // A power of x with logarithms that falls slowly or still grows
    if !steady && one_way && limit > none && vague < 1e-3 * limit && l2 < 0.05 && noise < 1e-5 {
        let rest = if last { trends[0].rest().zip(trends[1].rest()) } else { None };
        return match rest {
            Some((a, b)) if (a - b).abs() < 0.03 * a => Verdict::Converges(a * r[n - 1], r[n - 1].abs() * (3.0 * (a - b).abs() + a * (2e-9 + 20.0 * noise / (l2.abs().min(limit) * n as f64)))),
            _ => Verdict::Unclear,
        };
    }
    if l2 < 0.0 {
        return if (limit > none || vague > (-0.3 * limit).max(1e-3)) && !steady || noise > 1e-3 { Verdict::Unclear } else { Verdict::Diverges };
    }
    // Losses that fall towards 0 belong to logarithms, however large they still are
    let falling = one_way && l2 < 0.98 * l1;
    let fast = !falling && (n / 2..n).all(|k| loss(k) > 0.1);
    if steady || fast || limit >= 0.3 * l2 && limit > none {
        // Rings that grow first would be continued backwards
        let top = (1..n).rev().find(|k| loss(*k) <= 0.0).unwrap_or(0);
        let (total, err) = epsilon(&sums[top..], one_way);
        let last = sums[n - 1];
        // The tail has the sign of the rings and about the size of a geometric series.
        let plain = r[n - 1] * (1.0 - l2) / l2;
        let rest = total - last;
        // An error of the ratio counts twice in r/(1 - ratio); that of an exponent grows with k
        let ratio = 4.0 * noise / n as f64 + 8.0 * f64::EPSILON;
        let rounding = (4.0 * noise * r[n - 1].abs() + 4.0 * f64::EPSILON * last.abs()) * (1.0 / l2).min(1e6) + ratio * r[n - 1].abs() / (l2 * l2);
        if rest.signum() == plain.signum() && rest.abs() < 3.0 * plain.abs() && rest.abs() > plain.abs() / 3.0 {
            let last = turns[turns.len().saturating_sub(3)..].iter().fold(0.0f64, |m, t| m.max(t.abs()));
            let doubt = if steady && one_way { 0.0 } else if one_way { 3.0 * err } else { 3.0 * err + (rest - plain).abs() + last / l2 * rest.abs() };
            return Verdict::Converges(rest, err + doubt + rounding);
        }
        return Verdict::Converges(plain, plain.abs() + rounding);
    }
    match slow(r, noise) {
        // The border is s = 1. Something slower still, such as ln(ln(x)), lets s drift
        _ if limit > none => Verdict::Unclear,
        Some(a) if a.s - 1.0 <= 1e-6 + 3.0 * a.drift && a.drift < 1e-3 || a.s + 10.0 * a.drift < 1.0 => Verdict::Diverges,
        Some(a) if a.drift < 2e-3 * (a.s - 1.0) && a.err < a.rest => Verdict::Converges(a.rest, a.err),
        _ => Verdict::Unclear,
    }
}
