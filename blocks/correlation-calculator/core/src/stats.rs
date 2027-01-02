//! Pearson, Spearman and Kendall with their p-values. Every function needs at least 3 pairs
//! and two columns that are not constant.
use crate::dd::Dd;
use crate::special::{p_of_r, p_of_z, z_for};

/// A correlation with 1 - r² next to it, because 1 - r² is lost when r is rounded to 1.
#[derive(Clone, Copy, Debug)]
pub struct Corr {
    pub r: f64,
    pub rest: f64,
}

pub struct Pearson {
    pub c: Corr,
    pub p: f64,
    /// Student's t; infinite for points on a line.
    pub t: f64,
    /// None with 3 pairs.
    pub interval: Option<(Corr, Corr)>,
}

/// What happens to r without the pair that changes it most.
pub struct Influence {
    pub index: usize,
    /// None if a column is constant without it.
    pub r: Option<Corr>,
}

struct Sums {
    dx: Vec<Dd>,
    dy: Vec<Dd>,
    xx: Dd,
    yy: Dd,
    xy: Dd,
}

fn centred(v: &[Dd]) -> Vec<Dd> {
    let mean = v.iter().fold(Dd::ZERO, |s, a| s + *a) / Dd::from(v.len() as f64);
    let d: Vec<Dd> = v.iter().map(|a| *a - mean).collect();
    let largest = d.iter().fold(0.0, |m: f64, a| m.max(a.0.abs()));
    let by = 2f64.powi(-(largest.log2().floor() as i32));
    d.iter().map(|a| a.scale(by)).collect()
}

fn sums(x: &[Dd], y: &[Dd]) -> Sums {
    let (dx, dy) = (centred(x), centred(y));
    let dot = |a: &[Dd], b: &[Dd]| a.iter().zip(b).fold(Dd::ZERO, |s, (a, b)| s + *a * *b);
    Sums { xx: dot(&dx, &dx), yy: dot(&dy, &dy), xy: dot(&dx, &dy), dx, dy }
}

fn corr(xx: Dd, yy: Dd, xy: Dd) -> Corr {
    let all = xx * yy;
    let rest = ((all - xy * xy) / all).0;
    // What is left here is the rounding of 31 digits: the points are on a line.
    let rest = if rest < 1e-28 { 0.0 } else { rest.min(1.0) };
    let size = if rest < 0.5 { (1.0 - rest).sqrt() } else { (xy * xy / all).0.max(0.0).sqrt() };
    // Symmetric data give 0 and not 1e-17.
    let size = if size < 1e-13 { 0.0 } else { size };
    Corr { r: size.copysign(xy.0), rest: if size == 0.0 { 1.0 } else { rest } }
}

/// tanh(z) with 1 - tanh(z)² = 1 / cosh(z)².
fn from_z(z: f64) -> Corr {
    let e = (-2.0 * z.abs()).exp();
    Corr { r: z.tanh(), rest: 4.0 * e / ((1.0 + e) * (1.0 + e)) }
}

pub fn pearson(x: &[Dd], y: &[Dd], confidence: f64) -> (Pearson, Option<Influence>) {
    let n = x.len();
    let s = sums(x, y);
    let c = corr(s.xx, s.yy, s.xy);
    let df = (n - 2) as f64;
    let interval = (n > 3).then(|| {
        if c.rest == 0.0 {
            return (c, c);
        }
        let z = ((1.0 + c.r.abs()) / c.rest.sqrt()).ln().copysign(c.r);
        let half = z_for(confidence) / ((n - 3) as f64).sqrt();
        (from_z(z - half), from_z(z + half))
    });
    let result = Pearson { c, p: p_of_r(c.r * c.r, c.rest, df), t: c.r * (df / c.rest).sqrt(), interval };
    (result, influence(x, y, &s, c.r))
}

/// The place of a value that is the only one different from all others.
fn only_different(v: &[Dd]) -> Option<usize> {
    let usual = if v[0] == v[1] { v[0] } else { v[2] };
    let mut different = v.iter().enumerate().filter(|(_, a)| **a != usual);
    let first = different.next()?.0;
    different.next().is_none().then_some(first)
}

fn influence(x: &[Dd], y: &[Dd], s: &Sums, r: f64) -> Option<Influence> {
    let n = x.len();
    // Two points are always on a line.
    if n < 4 {
        return None;
    }
    if let Some(index) = only_different(x).or_else(|| only_different(y)) {
        return Some(Influence { index, r: None });
    }
    let f = Dd::from(n as f64) / Dd::from((n - 1) as f64);
    let without = |i: usize| {
        let (a, b) = (s.dx[i], s.dy[i]);
        corr(s.xx - a * a * f, s.yy - b * b * f, s.xy - a * b * f)
    };
    let mut best = (0, without(0));
    for i in 1..n {
        let c = without(i);
        if (c.r - r).abs() > (best.1.r - r).abs() + 1e-12 {
            best = (i, c);
        }
    }
    Some(Influence { index: best.0, r: Some(best.1) })
}

/// Twice the average ranks, so that they are whole numbers, and the sizes of the groups of
/// equal values in order.
fn ranks(v: &[Dd]) -> (Vec<i64>, Vec<u64>) {
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|a, b| v[*a].partial_cmp(&v[*b]).unwrap_or(std::cmp::Ordering::Equal));
    let (mut out, mut groups) = (vec![0; v.len()], Vec::new());
    let mut from = 0;
    while from < order.len() {
        let size = order[from..].iter().take_while(|i| v[**i] == v[order[from]]).count();
        for i in &order[from..from + size] {
            out[*i] = (2 * from + size + 1) as i64;
        }
        groups.push(size as u64);
        from += size;
    }
    (out, groups)
}

pub struct Spearman {
    pub c: Corr,
    /// From the t approximation; 0 for a perfect correlation, where it means nothing.
    pub p: f64,
    /// From counting all orders: up to 9 pairs, and for a perfect correlation.
    pub exact: Option<f64>,
}

pub fn spearman(x: &[Dd], y: &[Dd]) -> Spearman {
    let n = x.len() as i128;
    let ((a, groups), (b, _)) = (ranks(x), ranks(y));
    // The mean of the doubled ranks is n + 1.
    let centre = |v: &[i64]| v.iter().map(|r| i128::from(*r) - n - 1).collect::<Vec<i128>>();
    let (a, b) = (centre(&a), centre(&b));
    let dot = |a: &[i128], b: &[i128]| a.iter().zip(b).map(|(a, b)| a * b).sum::<i128>();
    let (xx, yy, xy) = (dot(&a, &a), dot(&b, &b), dot(&a, &b));
    let all = xx * yy;
    let rest = (all - xy * xy) as f64 / all as f64;
    let c = Corr { r: xy as f64 / (all as f64).sqrt(), rest };
    let perfect = xy * xy == all;
    let c = if perfect { Corr { r: if xy > 0 { 1.0 } else { -1.0 }, rest: 0.0 } } else { c };
    let exact = if n <= 9 {
        Some(count_orders(&a, &b, xy.abs()))
    } else if perfect {
        // Equal values can change places, and the reverse order counts if it is possible.
        let ways: f64 = groups.iter().map(|g| ln_factorial(*g)).sum();
        let reverse = groups.iter().eq(groups.iter().rev());
        Some((ways - ln_factorial(n as u64)).exp() * if reverse { 2.0 } else { 1.0 })
    } else {
        None
    };
    Spearman { c, p: p_of_r(c.r * c.r, c.rest, (n - 2) as f64), exact }
}

fn ln_factorial(n: u64) -> f64 {
    (2..=n).map(|k| (k as f64).ln()).sum()
}

/// The part of all n! orders of `b` with at least this sum of products (Heap's algorithm).
fn count_orders(a: &[i128], b: &[i128], least: i128) -> f64 {
    let a: Vec<i32> = a.iter().map(|v| *v as i32).collect();
    let mut b: Vec<i32> = b.iter().map(|v| *v as i32).collect();
    let least = least as i32;
    let mut sum: i32 = a.iter().zip(&b).map(|(a, b)| a * b).sum();
    let (mut hits, mut all) = (u32::from(sum.abs() >= least), 1u32);
    let mut c = vec![0; b.len()];
    let mut i = 1;
    while i < b.len() {
        if c[i] < i {
            let j = if i % 2 == 0 { 0 } else { c[i] };
            sum += (a[i] - a[j]) * (b[j] - b[i]);
            b.swap(i, j);
            hits += u32::from(sum.abs() >= least);
            all += 1;
            c[i] += 1;
            i = 1;
        } else {
            c[i] = 0;
            i += 1;
        }
    }
    f64::from(hits) / f64::from(all)
}

pub struct Kendall {
    pub c: Corr,
    pub p: f64,
    pub exact: bool,
    pub ties: bool,
}

pub fn kendall(x: &[Dd], y: &[Dd]) -> Kendall {
    let n = x.len() as i64;
    let ((a, gx), (b, gy)) = (ranks(x), ranks(y));
    let mut pairs: Vec<(i64, i64)> = a.into_iter().zip(b).collect();
    pairs.sort_unstable();
    let mut both = 0;
    let mut run = 1;
    for w in pairs.windows(2) {
        run = if w[0] == w[1] { run + 1 } else { 1 };
        both += run - 1;
    }
    let mut order: Vec<i64> = pairs.iter().map(|p| p.1).collect();
    let discordant = inversions(&mut order);
    let tied = |g: &[u64]| g.iter().map(|t| (t * (t - 1) / 2) as i64).sum::<i64>();
    let (tx, ty, total) = (tied(&gx), tied(&gy), n * (n - 1) / 2);
    let concordant = total - tx - ty + both - discordant;
    let score = concordant - discordant;
    let all = i128::from(total - tx) * i128::from(total - ty);
    let rest = (all - i128::from(score).pow(2)) as f64 / all as f64;
    let c = Corr { r: score as f64 / (all as f64).sqrt(), rest };
    let ties = tx + ty > 0;
    let few = discordant.min(total - discordant);
    // The rule of scipy.stats.kendalltau
    if !ties && (n <= 33 || few <= 1) {
        return Kendall { c, p: kendall_exact(n as usize, few as usize), exact: true, ties };
    }
    // Variance of the score with ties (Kendall, Rank Correlation Methods)
    let sum = |g: &[u64], f: &dyn Fn(f64) -> f64| g.iter().map(|t| f(*t as f64)).sum::<f64>();
    let cubic = |t: f64| t * (t - 1.0) * (2.0 * t + 5.0);
    let triple = |t: f64| t * (t - 1.0) * (t - 2.0);
    let m = n as f64;
    let variance = (cubic(m) - sum(&gx, &cubic) - sum(&gy, &cubic)) / 18.0
        + 2.0 * tx as f64 * ty as f64 / (m * (m - 1.0))
        + sum(&gx, &triple) * sum(&gy, &triple) / (9.0 * triple(m));
    Kendall { c, p: p_of_z(score as f64 / variance.sqrt()), exact: false, ties }
}

/// Counts pairs in the wrong order with a merge sort.
fn inversions(v: &mut [i64]) -> i64 {
    if v.len() < 2 {
        return 0;
    }
    let (left, right) = v.split_at_mut(v.len() / 2);
    let mut count = inversions(left) + inversions(right);
    let (mut i, mut j, mut merged) = (0, 0, Vec::with_capacity(left.len() + right.len()));
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            merged.push(left[i]);
            i += 1;
        } else {
            count += (left.len() - i) as i64;
            merged.push(right[j]);
            j += 1;
        }
    }
    merged.extend_from_slice(&left[i..]);
    merged.extend_from_slice(&right[j..]);
    v.copy_from_slice(&merged);
    count
}

/// Two-sided: orders of n values with at most `few` inversions, or as many from the other end.
fn kendall_exact(n: usize, few: usize) -> f64 {
    if 4 * few == n * (n - 1) {
        return 1.0;
    }
    if few <= 1 {
        // 1 order without inversions, n - 1 orders with one
        return (2f64.ln() - ln_factorial((n - few) as u64)).exp();
    }
    // At most 33 values here, and 33! fits into u128.
    let mut ways = vec![0u128; few + 1];
    ways[0] = 1;
    for k in 2..=n {
        for i in 1..=few {
            ways[i] += ways[i - 1];
        }
        for i in (k..=few).rev() {
            ways[i] -= ways[i - k];
        }
    }
    let all: u128 = (1..=n as u128).product();
    (2.0 * ways.iter().sum::<u128>() as f64 / all as f64).min(1.0)
}
