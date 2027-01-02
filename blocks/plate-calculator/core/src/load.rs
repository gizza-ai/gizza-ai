//! The search: which sums can be made on one side, and with the fewest plates.

/// One size of plate: its weight in steps, and how many there are for one side (None: any number).
#[derive(Clone, Copy, Debug)]
pub struct Size {
    pub weight: usize,
    pub count: Option<u32>,
}

/// No combination gives this sum. The fewest plates for any sum within the limits stay far below it.
const NONE: u16 = u16::MAX;

pub struct Table {
    /// Lightest size first, as the layers.
    sizes: Vec<Size>,
    /// layers[k][s]: the fewest plates that make s with the k + 1 lightest sizes.
    layers: Vec<Vec<u16>>,
}

impl Table {
    /// All sums from 0 to `max`. Looks at every combination, so limited pairs are no problem.
    pub fn new(mut sizes: Vec<Size>, max: usize) -> Self {
        sizes.sort_by_key(|s| s.weight);
        let mut layers: Vec<Vec<u16>> = Vec::new();
        let mut first = vec![NONE; max + 1];
        first[0] = 0;
        for size in &sizes {
            let before = layers.last().unwrap_or(&first);
            let next = add_size(before, *size);
            layers.push(next);
        }
        Table { sizes, layers }
    }

    pub fn possible(&self, sum: usize) -> bool {
        self.layers.last().is_some_and(|l| l.get(sum).is_some_and(|n| *n != NONE))
    }

    pub fn max(&self) -> usize {
        self.layers.first().map_or(0, |l| l.len() - 1)
    }

    /// Weight and count, heaviest first. Of equally short answers the one with the heaviest plates.
    pub fn plates(&self, sum: usize) -> Vec<(usize, u32)> {
        let mut left = sum;
        let mut found = Vec::new();
        for k in (0..self.sizes.len()).rev() {
            let Size { weight, count } = self.sizes[k];
            let most = (left / weight).min(count.map_or(usize::MAX, |c| c as usize));
            let best = self.layers[k][left];
            let fits = |c: usize| {
                let rest = left - c * weight;
                let under = if k == 0 { if rest == 0 { 0 } else { NONE } } else { self.layers[k - 1][rest] };
                under != NONE && usize::from(under) + c == usize::from(best)
            };
            let used = (0..=most).rev().find(|c| fits(*c)).unwrap_or(0);
            if used > 0 {
                found.push((weight, used as u32));
                left -= used * weight;
            }
        }
        found
    }
}

/// Adds up to `count` plates of one size to every sum.
fn add_size(before: &[u16], size: Size) -> Vec<u16> {
    let w = size.weight;
    let mut after = before.to_vec();
    let Some(count) = size.count.map(|c| c as usize).filter(|c| *c < before.len() / w + 1) else {
        for s in w..after.len() {
            let with = after[s - w].saturating_add(1);
            after[s] = after[s].min(with);
        }
        return after;
    };
    // For sums that differ by a multiple of w: the minimum over the last `count` + 1 of them.
    let mut window: std::collections::VecDeque<(usize, i64)> = Default::default();
    for start in 0..w.min(before.len()) {
        window.clear();
        for (step, s) in (start..before.len()).step_by(w).enumerate() {
            if before[s] != NONE {
                let cost = i64::from(before[s]) - step as i64;
                while window.back().is_some_and(|b| b.1 >= cost) {
                    window.pop_back();
                }
                window.push_back((step, cost));
            }
            while window.front().is_some_and(|f| f.0 + count < step) {
                window.pop_front();
            }
            after[s] = window.front().map_or(NONE, |f| (f.1 + step as i64) as u16);
        }
    }
    after
}
