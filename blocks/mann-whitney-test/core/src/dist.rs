//! The distribution of U if the null hypothesis is true, and the upper tail of the normal one.

/// P(U <= u) and P(U >= u) for the first sample, where every choice of n1 of the values has
/// the same chance. `ranks` are the doubled average ranks of all values, from low to high, so
/// ties are counted exactly; `doubled_sum` is the doubled rank sum of the first sample.
///
/// The side away from the mean is counted without a subtraction, so that small tails keep their
/// digits. Time grows with (n1 n2)^2, memory with n1 n2 times the smaller of both.
pub fn exact(ranks: &[usize], n1: usize, doubled_sum: usize) -> (f64, f64) {
    let n = ranks.len();
    let total: usize = ranks.iter().sum();
    // Choose the smaller sample: its complement has the same number of choices.
    if n - n1 < n1 {
        let (low, high) = exact(ranks, n - n1, total - doubled_sum);
        return (high, low);
    }
    // Above the mean: count from the other end.
    if doubled_sum * n > total * n1 {
        let ends = ranks[0] + ranks[n - 1];
        let mirrored: Vec<usize> = ranks.iter().rev().map(|r| ends - r).collect();
        let (low, high) = lower(&mirrored, n1, n1 * ends - doubled_sum);
        return (high, low);
    }
    lower(ranks, n1, doubled_sum)
}

fn lower(ranks: &[usize], n1: usize, doubled_sum: usize) -> (f64, f64) {
    let n = ranks.len();
    let lowest = ranks[0];
    // Without ties all distances are even, and half the cells are enough.
    let step = if ranks.iter().all(|r| (r - lowest) % 2 == 0) { 2 } else { 1 };
    let ranks: Vec<usize> = ranks.iter().map(|r| (r - lowest) / step).collect();
    let mut sums = vec![0; n + 1];
    for (i, r) in ranks.iter().enumerate() {
        sums[i + 1] = sums[i] + r;
    }
    // The observed rank sum, above the sum of the n1 smallest ranks. Higher ones are not counted.
    let at = (doubled_sum - n1 * lowest) / step - sums[n1];
    let width = |chosen: usize, seen: usize| (sums[seen] - sums[seen - chosen] - sums[chosen]).min(at) + 1;
    // counts[i][t]: choices of i values with a rank sum of t above the i smallest ranks.
    let mut counts: Vec<Vec<f64>> = (0..=n1).map(|i| vec![0.0; width(i, n - n1 + i)]).collect();
    counts[0][0] = 1.0;
    for (j, rank) in ranks.iter().enumerate() {
        // Sizes from which n1 can still be reached.
        for i in ((n1 + j + 1).saturating_sub(n).max(1)..=n1.min(j + 1)).rev() {
            let (before, after) = counts.split_at_mut(i);
            let source = &before[i - 1][..width(i - 1, j)];
            // Slices, not skip(): that is several times faster in WASM.
            if let Some(target) = after[0].get_mut(rank - ranks[i - 1]..) {
                for (to, from) in target.iter_mut().zip(source) {
                    *to += from;
                }
            }
        }
    }
    let all = choices(n, n1);
    let low = counts[n1].iter().sum::<f64>() / all;
    (low, 1.0 - low + counts[n1][at] / all)
}

/// The number of ways to choose k of n, as far as an f64 goes.
pub fn choices(n: usize, k: usize) -> f64 {
    (1..=k.min(n - k)).fold(1.0, |c, i| c * (n - k.min(n - k) + i) as f64 / i as f64)
}

/// P(Z > z) for the standard normal distribution, with a small relative error in the tail.
pub fn upper_tail(z: f64) -> f64 {
    if z < 0.0 {
        return 1.0 - upper_tail(-z);
    }
    let density = (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
    if z < 2.0 {
        // Abramowitz and Stegun 26.2.11
        let (mut term, mut sum, mut k) = (z, z, 1.0);
        while term > sum * 1e-17 {
            k += 2.0;
            term *= z * z / k;
            sum += term;
        }
        0.5 - density * sum
    } else {
        // Abramowitz and Stegun 26.2.14
        density / (1..=200).rev().fold(z, |below, k| z + k as f64 / below)
    }
}
