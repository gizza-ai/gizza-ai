//! The choice of prime implicants: an exact search for the cheapest cover.
//!
//! Petrick's method multiplies out every cover, which is impossible for larger
//! functions. This is a branch and bound search with the same result: essential
//! columns, row and column dominance, independent parts, and a lower bound from
//! the linear relaxation (a cover that may take parts of a column). The bound
//! comes from Lagrangian steps, and exactly from the simplex method where the
//! table is small enough. Cost is the number of terms, then of literals.
//!
//! The work is counted, not timed, so the same input gives the same answer
//! everywhere. If the allowance runs out, the best cover so far is returned and
//! marked as not proven.

use std::collections::HashMap;

/// More than the literals of any cover (10 variables, 512 terms).
const TERM: u32 = 8192;
/// Steps of the search for one minimum. A step is about 15 ns in the interpreter
/// of the command line, and much less in a browser.
const WORK: u64 = 200_000_000;
/// The same for up to 128 rows, so for every function of up to 7 variables.
/// The most that one of 2,642 functions of 7 variables needed was 250 million.
const FEW_ROWS_WORK: u64 = 450_000_000;
/// The same for the other covers of equal cost.
const LIST_WORK: u64 = 50_000_000;
/// Steps towards the bound for the whole table, and for a part in the search.
const TOP_ROUNDS: usize = 800;
const PART_ROUNDS: usize = 60;
/// The same for a part whose linear program is solved as well.
const SMALL_ROUNDS: usize = 8;
/// The largest table whose linear program is solved for a part in the search.
const SMALL: u64 = 6_000;
/// Work for one change of the best cover.
const CHANGE_WORK: u64 = 2_000_000;

/// A set of up to 64 * W rows. Most of the work is on these, so W is as small as the function allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Rows<const W: usize>([u64; W]);

impl<const W: usize> Rows<W> {
    fn new(rows: impl IntoIterator<Item = usize>) -> Self {
        let mut set = Rows([0; W]);
        for r in rows {
            set.0[r / 64] |= 1 << (r % 64);
        }
        set
    }
    fn and(mut self, other: &Self) -> Self {
        self.0.iter_mut().zip(&other.0).for_each(|(a, b)| *a &= b);
        self
    }
    fn or(mut self, other: &Self) -> Self {
        self.0.iter_mut().zip(&other.0).for_each(|(a, b)| *a |= b);
        self
    }
    fn minus(mut self, other: &Self) -> Self {
        self.0.iter_mut().zip(&other.0).for_each(|(a, b)| *a &= !b);
        self
    }
    fn is_empty(&self) -> bool {
        self.0.iter().all(|&w| w == 0)
    }
    fn within(&self, other: &Self) -> bool {
        self.0.iter().zip(&other.0).all(|(a, b)| a & !b == 0)
    }
    fn has(&self, r: usize) -> bool {
        self.0[r / 64] >> (r % 64) & 1 == 1
    }
    fn len(&self) -> u32 {
        self.0.iter().map(|w| w.count_ones()).sum()
    }
    fn iter(self) -> impl Iterator<Item = usize> {
        self.0.into_iter().enumerate().flat_map(|(i, mut w)| {
            std::iter::from_fn(move || {
                (w != 0).then(|| {
                    let b = w.trailing_zeros() as usize;
                    w &= w - 1;
                    i * 64 + b
                })
            })
        })
    }
}

#[derive(Debug, Clone)]
struct Column<const W: usize> {
    rows: Rows<W>,
    cost: u32,
}

#[derive(Debug, Clone)]
pub struct Covers {
    /// Covers of the lowest cost that was found; the first always exists.
    pub covers: Vec<Vec<usize>>,
    /// No cover is cheaper.
    pub proven: bool,
    /// No cover of this cost is missing in `covers`.
    pub complete: bool,
    /// No cover has fewer terms than this.
    pub at_least: usize,
}

/// Part of the table: the rows still to cover and the columns still allowed.
#[derive(Clone)]
struct Part<const W: usize> {
    rows: Rows<W>,
    columns: Vec<usize>,
}

struct Search<const W: usize> {
    columns: Vec<Column<W>>,
    /// Parts that have no cover below this cost.
    failed: HashMap<(Rows<W>, u64), u32>,
    work: u64,
}

/// The rows of each column in one piece of memory, for the innermost loops.
struct Sets {
    rows: Vec<u16>,
    ends: Vec<usize>,
}

impl Sets {
    fn of(&self, i: usize) -> &[u16] {
        &self.rows[if i == 0 { 0 } else { self.ends[i - 1] }..self.ends[i]]
    }
    fn iter(&self) -> impl Iterator<Item = &[u16]> {
        let mut rest = &self.rows[..];
        let mut start = 0;
        self.ends.iter().map(move |&end| {
            let (set, tail) = rest.split_at(end - start);
            (rest, start) = (tail, end);
            set
        })
    }
}

/// A number per row. The remainder, which changes nothing, saves the bounds check.
#[derive(Clone)]
struct PerRow<const W: usize>([[f64; 64]; W]);

impl<const W: usize> PerRow<W> {
    fn all(value: f64) -> Box<Self> {
        Box::new(PerRow([[value; 64]; W]))
    }
    fn get(&self, r: u16) -> f64 {
        self.0.as_flattened()[usize::from(r) % (W * 64)]
    }
    fn set(&mut self, r: u16, value: f64) {
        self.0.as_flattened_mut()[usize::from(r) % (W * 64)] = value;
    }
}

struct Bound<const W: usize> {
    low: f64,
    reduced: Vec<f64>,
    /// Which columns to try first: the lowest numbers.
    order: Vec<f64>,
    weights: Box<PerRow<W>>,
    /// A cover below the limit.
    cover: Option<(u32, Vec<usize>)>,
}

/// The solution of the linear program.
struct Relaxed<const W: usize> {
    weights: Box<PerRow<W>>,
    /// How much of each column a cover would take if it could take parts.
    shares: Vec<f64>,
}

/// The cheapest covers of `rows` by `columns`, given as rows and literals. At most `cap` covers.
pub fn cheapest(rows: &[usize], columns: &[(Vec<usize>, usize)], cap: usize) -> Covers {
    match rows.len() {
        0 => Covers { covers: vec![Vec::new()], proven: true, complete: true, at_least: 0 },
        1..=128 => search::<2>(rows, columns, cap),
        129..=256 => search::<4>(rows, columns, cap),
        257..=512 => search::<8>(rows, columns, cap),
        _ => search::<16>(rows, columns, cap),
    }
}

fn search<const W: usize>(rows: &[usize], columns: &[(Vec<usize>, usize)], cap: usize) -> Covers {
    // Only the rows to cover are numbered.
    let set = |of: &[usize]| Rows::<W>::new(of.iter().filter_map(|r| rows.binary_search(r).ok()));
    let mut s = Search {
        columns: columns.iter().map(|(of, literals)| Column { rows: set(of), cost: TERM + *literals as u32 }).collect(),
        failed: HashMap::new(),
        work: if W == 2 { FEW_ROWS_WORK } else { WORK },
    };
    let whole = Part { rows: set(rows), columns: (0..columns.len()).collect() };
    let mut floor = 0;
    let (cost, mut best) =
        s.solve(whole.clone(), u32::MAX, None, Some(&mut floor)).expect("each row has a prime implicant");
    best.sort_unstable();
    let proven = s.work > 0 || floor >= cost;
    if !proven {
        return Covers { covers: vec![best], proven, complete: false, at_least: (floor / TERM) as usize };
    }
    s.work = LIST_WORK;
    let mut covers = s.list(whole, cost, cap + 1);
    covers.iter_mut().for_each(|c| c.sort_unstable());
    let complete = s.work > 0 && covers.len() <= cap;
    if !covers.contains(&best) {
        covers.insert(0, best);
    }
    covers.truncate(cap);
    Covers { covers, proven, complete, at_least: (cost / TERM) as usize }
}

/// The lowest cost of a real cover that is not below `low`, given the fewest
/// and most literals of a term.
fn round_up(low: f64, (few, many): (u32, u32)) -> u32 {
    let cost = (low - 1e-3).ceil().max(0.0) as u32;
    let terms = (cost / TERM).max(1);
    if cost <= terms * (TERM + many) {
        cost.max(terms * (TERM + few))
    } else {
        (terms + 1) * (TERM + few)
    }
}

impl<const W: usize> Search<W> {
    fn spend(&mut self, work: usize) {
        self.work = self.work.saturating_sub(work as u64);
    }

    fn cost(&self, columns: &[usize]) -> u32 {
        columns.iter().map(|&c| self.columns[c].cost).sum()
    }

    /// Takes forced columns and drops useless rows and columns. None if a row
    /// cannot be covered. `all` keeps every cheapest cover, not just one.
    fn reduce(&mut self, part: &mut Part<W>, all: bool) -> Option<Vec<usize>> {
        let mut taken = Vec::new();
        loop {
            let rows = part.rows;
            let here: Vec<Rows<W>> = part.columns.iter().map(|&c| self.columns[c].rows.and(&rows)).collect();
            let mut by_row: Vec<Vec<usize>> = vec![Vec::new(); W * 64];
            for (i, set) in here.iter().enumerate() {
                set.iter().for_each(|r| by_row[r].push(i));
            }
            self.spend(here.len() * (W * 3 + 32) + W * 512);

            let mut forced: Vec<usize> = Vec::new();
            for r in rows.iter() {
                match by_row[r][..] {
                    [] => return None,
                    [only] if !forced.contains(&only) => forced.push(only),
                    _ => {}
                }
            }
            if !forced.is_empty() {
                for &i in &forced {
                    part.rows = part.rows.minus(&here[i]);
                    taken.push(part.columns[i]);
                }
                let rest = part.rows;
                let mut i = 0;
                part.columns.retain(|_| {
                    i += 1;
                    !here[i - 1].and(&rest).is_empty()
                });
                if rest.is_empty() {
                    return Some(taken);
                }
                continue;
            }

            // A row is covered for free if all columns of another row cover it.
            let mut work = 0;
            for r in rows.iter() {
                if part.rows.has(r) {
                    let shared = by_row[r].iter().fold(part.rows, |acc, &i| acc.and(&here[i]));
                    part.rows = part.rows.minus(&shared);
                    part.rows.0[r / 64] |= 1 << (r % 64);
                    work += by_row[r].len() * W;
                }
            }

            // A column is useless if another covers the same and costs no more.
            let here: Vec<Rows<W>> = here.iter().map(|set| set.and(&part.rows)).collect();
            let mut keep = vec![true; here.len()];
            for (i, set) in here.iter().enumerate() {
                let Some(row) = set.iter().min_by_key(|&r| by_row[r].len()) else {
                    keep[i] = false;
                    continue;
                };
                let cost = self.columns[part.columns[i]].cost;
                work += by_row[row].len() * (W / 2 + 2);
                keep[i] = !by_row[row].iter().any(|&j| {
                    let other = self.columns[part.columns[j]].cost;
                    j != i
                        && keep[j]
                        && set.within(&here[j])
                        && (other < cost || (!all && other == cost && (j < i || *set != here[j])))
                });
            }
            self.spend(work);
            let before = part.columns.len();
            let mut kept = keep.iter();
            part.columns.retain(|_| *kept.next().unwrap_or(&true));
            if part.columns.len() == before && part.rows == rows {
                return Some(taken);
            }
        }
    }

    /// Groups of rows that share no column.
    fn split(&mut self, part: &Part<W>) -> Vec<Part<W>> {
        let mut groups: Vec<Part<W>> = Vec::new();
        for &c in &part.columns {
            let mut new = Part { rows: self.columns[c].rows.and(&part.rows), columns: vec![c] };
            self.spend(groups.len() * W);
            groups.retain_mut(|g| {
                let apart = g.rows.and(&new.rows).is_empty();
                if !apart {
                    new.rows.0.iter_mut().zip(&g.rows.0).for_each(|(a, b)| *a |= b);
                    new.columns.append(&mut g.columns);
                }
                apart
            });
            groups.push(new);
        }
        groups.iter_mut().for_each(|g| g.columns.sort_unstable());
        groups.sort_by_key(|g| g.columns.len());
        groups
    }

    /// Lagrangian relaxation: each row gets a weight, and a column that costs
    /// less than the weights of its rows lowers the total.
    fn bound(&mut self, part: &Part<W>, limit: u32, start: Option<&PerRow<W>>, top: bool) -> Bound<W> {
        let mut sets = Sets { rows: Vec::new(), ends: Vec::with_capacity(part.columns.len()) };
        for &c in &part.columns {
            sets.rows.extend(self.columns[c].rows.and(&part.rows).iter().map(|r| r as u16));
            sets.ends.push(sets.rows.len());
        }
        let costs: Vec<f64> = part.columns.iter().map(|&c| f64::from(self.columns[c].cost)).collect();
        let rows: Vec<u16> = part.rows.iter().map(|r| r as u16).collect();
        let size = 4 * (sets.rows.len() + 2 * rows.len() + sets.ends.len());
        let literals = self.literals(part);

        let mut weights = PerRow::all(0.0);
        if let Some(start) = start {
            rows.iter().for_each(|&r| weights.set(r, start.get(r)));
        } else {
            weights = PerRow::all(f64::INFINITY);
            for (set, cost) in sets.iter().zip(&costs) {
                set.iter().for_each(|&r| weights.set(r, weights.get(r).min(cost / set.len() as f64)));
            }
            // Better for symmetric functions: as much as possible for the rows with the fewest columns.
            let mut by_row: Vec<Vec<usize>> = vec![Vec::new(); W * 64];
            for (i, set) in sets.iter().enumerate() {
                set.iter().for_each(|&r| by_row[usize::from(r)].push(i));
            }
            let (mut order, mut left, mut greedy) = (rows.clone(), costs.clone(), PerRow::all(0.0));
            order.sort_by_key(|&r| by_row[usize::from(r)].len());
            for &r in &order {
                let columns = &by_row[usize::from(r)];
                let weight = columns.iter().map(|&i| left[i]).fold(f64::INFINITY, f64::min);
                columns.iter().for_each(|&i| left[i] -= weight);
                greedy.set(r, weight);
            }
            let sum = |weights: &PerRow<W>| rows.iter().map(|&r| weights.get(r)).sum::<f64>();
            if sum(&greedy) > sum(&weights) {
                weights = greedy;
            }
            self.spend(size * 2);
        }
        let mut best = Bound { low: f64::NEG_INFINITY, reduced: costs.clone(), order: Vec::new(), weights: weights.clone(), cover: None };
        let mut limit = limit;
        let mut reduced: Vec<f64> = Vec::with_capacity(costs.len());
        let mut missing = PerRow::all(1.0);
        let table = (costs.len() * (rows.len() + 1)) as u64;
        let small = table <= SMALL;
        let (rounds, often) = match (top, small) {
            (true, _) => (TOP_ROUNDS, 12),
            (_, true) => (SMALL_ROUNDS, SMALL_ROUNDS),
            _ => (PART_ROUNDS, PART_ROUNDS),
        };
        let (mut pace, mut stalled) = (1.0, 0);
        for round in 0..rounds {
            self.spend(size);
            reduced.clear();
            reduced.extend(sets.iter().zip(&costs).map(|(set, cost)| cost - set.iter().map(|&r| weights.get(r)).sum::<f64>()));
            let low = rows.iter().map(|&r| weights.get(r)).sum::<f64>() + reduced.iter().map(|&x| x.min(0.0)).sum::<f64>();
            if round % often == 0 || round + 1 == rounds {
                if let Some(cover) = self.complete(part, &sets, &reduced, limit) {
                    limit = cover.0;
                    best.cover = Some(cover);
                }
            }
            if low > best.low {
                if low < best.low + 1.0 {
                    stalled += 1;
                } else {
                    stalled = 0;
                }
                best.low = low;
                best.reduced.clone_from(&reduced);
                best.weights.clone_from(&weights);
            } else {
                stalled += 1;
            }
            if round_up(best.low, literals) >= limit || self.work == 0 {
                break;
            }
            if stalled >= 10 {
                pace *= 0.6;
                stalled = 0;
                if pace < 0.004 {
                    break;
                }
            }
            missing.0 = [[1.0; 64]; W];
            for (set, _) in sets.iter().zip(&reduced).filter(|(_, &x)| x < 0.0) {
                set.iter().for_each(|&r| missing.set(r, missing.get(r) - 1.0));
            }
            let norm: f64 = rows
                .iter()
                .filter(|&&r| weights.get(r) > 0.0 || missing.get(r) > 0.0)
                .map(|&r| missing.get(r) * missing.get(r))
                .sum();
            if norm == 0.0 {
                break;
            }
            let goal = f64::from(limit).min(low.abs() * 1.05 + f64::from(TERM));
            let step = pace * (goal - low).max(1.0) / norm;
            rows.iter().for_each(|&r| weights.set(r, (weights.get(r) + step * missing.get(r)).max(0.0)));
        }
        // The search goes on from these weights, so smaller parts seldom need it.
        // It takes about three steps per row, each over the whole table.
        if (small || top && table * rows.len() as u64 <= self.work / 8) && round_up(best.low, literals) < limit {
            if let Some(exact) = self.relax(&sets, &costs, &rows, |low| round_up(low, literals) >= limit) {
                // Any weights give a valid bound, so rounding errors do no harm.
                let reduced: Vec<f64> =
                    sets.iter().zip(&costs).map(|(set, cost)| cost - set.iter().map(|&r| exact.weights.get(r)).sum::<f64>()).collect();
                let low = rows.iter().map(|&r| exact.weights.get(r)).sum::<f64>() + reduced.iter().map(|&x| x.min(0.0)).sum::<f64>();
                let pruned = round_up(low, literals) >= limit;
                let order: Vec<f64> = reduced
                    .iter()
                    .zip(&exact.shares)
                    .map(|(cost, share)| if *share > 0.5 { -share } else { cost + (0.5 - share) * f64::from(TERM) })
                    .collect();
                if !pruned {
                    best.cover = self.complete(part, &sets, &order, limit).or(best.cover);
                }
                best.order = order;
                if low > best.low {
                    best.low = low;
                    best.reduced = reduced;
                    best.weights = exact.weights;
                }
            }
        }
        if best.order.is_empty() {
            best.order.clone_from(&best.reduced);
        }
        if let (true, Some(cover)) = (top, best.cover.take()) {
            let low = round_up(best.low, literals);
            best.cover = Some(self.improve(part, cover, low, &best.weights));
        }
        best
    }

    /// The best weights, from the linear program that `bound` approaches step by
    /// step: the largest sum where no column costs less than the weights of its
    /// rows. Simplex method, one line per column. It may stop early: the weights
    /// are valid at every step.
    fn relax(&mut self, sets: &Sets, costs: &[f64], rows: &[u16], enough: impl Fn(f64) -> bool) -> Option<Relaxed<W>> {
        let (lines, width) = (costs.len(), rows.len() + 1);
        let mut place = vec![0u16; W * 64];
        rows.iter().enumerate().for_each(|(i, &r)| place[usize::from(r)] = i as u16);
        // The last number of a line is what is left of the cost. Slightly lower
        // and unequal costs keep the method from going round in circles.
        let mut table = vec![0.0; lines * width];
        let mut noise = 1u32;
        for ((line, set), cost) in table.chunks_exact_mut(width).zip(sets.iter()).zip(costs) {
            set.iter().for_each(|&r| line[usize::from(place[usize::from(r)])] = 1.0);
            noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            line[width - 1] = cost / f64::from(TERM) - f64::from(noise >> 16) * 1e-12;
        }
        let mut gain = vec![1.0; width];
        gain[width - 1] = 0.0;
        // What stands in each place: a row, or a column as `rows.len() + number`.
        let mut across: Vec<usize> = (0..rows.len()).collect();
        let mut down: Vec<usize> = (0..lines).map(|i| rows.len() + i).collect();
        self.spend(lines * width);
        let stop = self.work / 2;
        loop {
            let (enter, best) = gain[..width - 1].iter().enumerate().fold((0, 0.0), |a, (i, &g)| if g > a.1 { (i, g) } else { a });
            // The weights are valid at every step, and their sum only grows.
            if best < 1e-9 || self.work < stop || enough(-gain[width - 1] * f64::from(TERM)) {
                break;
            }
            let ratio = |line: &[f64]| if line[enter] > 1e-9 { line[width - 1] / line[enter] } else { f64::INFINITY };
            let (leave, least) = table
                .chunks_exact(width)
                .map(ratio)
                .enumerate()
                .fold((0, f64::INFINITY), |a, (i, x)| if x < a.1 { (i, x) } else { a });
            if least == f64::INFINITY {
                return None;
            }
            let pivot = table[leave * width + enter];
            let row = &mut table[leave * width..][..width];
            row.iter_mut().for_each(|x| *x /= pivot);
            row[enter] = 1.0 / pivot;
            // Many numbers are 0.
            let row: Vec<(usize, f64)> = row.iter().copied().enumerate().filter(|(_, x)| *x != 0.0).collect();
            let change = |line: &mut [f64]| {
                let times = line[enter];
                line[enter] = 0.0;
                row.iter().for_each(|&(i, y)| line[i] -= times * y);
            };
            let mut changed = 1;
            for (i, line) in table.chunks_exact_mut(width).enumerate() {
                if i != leave && line[enter] != 0.0 {
                    change(line);
                    changed += 1;
                }
            }
            change(&mut gain);
            std::mem::swap(&mut across[enter], &mut down[leave]);
            self.spend(changed * row.len() + (lines + width) * 2);
        }
        let mut weights = PerRow::all(0.0);
        for (line, &name) in table.chunks_exact(width).zip(&down) {
            if let Some(&r) = rows.get(name) {
                weights.set(r, line[width - 1].max(0.0) * f64::from(TERM));
            }
        }
        let mut shares = vec![0.0; lines];
        for (&name, gain) in across.iter().zip(&gain) {
            if name >= rows.len() {
                shares[name - rows.len()] = -gain;
            }
        }
        Some(Relaxed { weights, shares })
    }

    /// Makes a cover cheaper: takes some neighbouring columns out and looks for
    /// the cheapest way to cover what they covered, until that stops helping.
    fn improve(&mut self, part: &Part<W>, mut cover: (u32, Vec<usize>), low: u32, weights: &PerRow<W>) -> (u32, Vec<usize>) {
        let rows: Vec<usize> = part.rows.iter().collect();
        let (mut failures, mut random) = (0, 2_463_534_242u32);
        while failures < cover.1.len() && cover.0 > low && self.work > WORK / 8 {
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            let row = rows[random as usize % rows.len()];
            let near = part.columns.iter().map(|&c| &self.columns[c].rows).filter(|set| set.has(row)).fold(Rows::new([]), |all, set| all.or(set));
            let (mut out, mut stay) = (cover.1.clone(), Vec::new());
            out.sort_by_key(|&c| std::cmp::Reverse(self.columns[c].rows.and(&near).len()));
            let size = 6 + random as usize / 1024 % 10;
            if size < out.len() {
                stay = out.split_off(size);
            }
            let open = stay.iter().fold(part.rows, |rows, &c| rows.minus(&self.columns[c].rows));
            let columns: Vec<usize> = part.columns.iter().copied().filter(|&c| !self.columns[c].rows.and(&open).is_empty()).collect();
            self.spend((part.columns.len() * 2 + cover.1.len() * 3) * W);
            let old = self.cost(&out);
            let kept = self.work.saturating_sub(CHANGE_WORK);
            self.work -= kept;
            let found = self.solve(Part { rows: open, columns }, old, Some(weights), None);
            self.work += kept;
            if let Some((cost, columns)) = found.filter(|f| f.0 < old) {
                stay.extend(columns);
                cover = (cover.0 - old + cost, stay);
                failures = 0;
            } else {
                failures += 1;
            }
        }
        cover
    }

    fn literals(&self, part: &Part<W>) -> (u32, u32) {
        let costs = || part.columns.iter().map(|&c| self.columns[c].cost - TERM);
        (costs().min().unwrap_or(0), costs().max().unwrap_or(0))
    }

    /// A cover from the columns that pay off, filled up greedily, if it is below the limit.
    fn complete(&mut self, part: &Part<W>, sets: &Sets, reduced: &[f64], limit: u32) -> Option<(u32, Vec<usize>)> {
        let mut times = vec![0u32; W * 64];
        let mut left = part.rows;
        let mut chosen: Vec<usize> = Vec::new();
        let mut take = |i: usize, left: &mut Rows<W>, chosen: &mut Vec<usize>| {
            sets.of(i).iter().for_each(|&r| times[usize::from(r)] += 1);
            *left = left.minus(&self.columns[part.columns[i]].rows);
            chosen.push(i);
        };
        let mut order: Vec<usize> = (0..reduced.len()).filter(|&i| reduced[i] < 0.0).collect();
        order.sort_by(|&a, &b| reduced[a].total_cmp(&reduced[b]));
        for i in order {
            if sets.of(i).iter().any(|&r| left.has(r.into())) {
                take(i, &mut left, &mut chosen);
            }
        }
        let mut work = 0;
        while !left.is_empty() {
            work += reduced.len() * (W + 4);
            let score = |i: usize| {
                let new = self.columns[part.columns[i]].rows.and(&left).len();
                if new == 0 { f64::INFINITY } else { (reduced[i].max(0.0) + 1.0) / f64::from(new) }
            };
            let i = (0..reduced.len()).map(|i| (score(i), i)).min_by(|a, b| a.0.total_cmp(&b.0))?.1;
            take(i, &mut left, &mut chosen);
        }
        // Drop what the later columns made unnecessary, the worst first.
        chosen.sort_by(|&a, &b| reduced[b].total_cmp(&reduced[a]));
        chosen.retain(|&i| {
            let needed = sets.of(i).iter().any(|&r| times[usize::from(r)] == 1);
            if !needed {
                sets.of(i).iter().for_each(|&r| times[usize::from(r)] -= 1);
            }
            needed
        });
        self.spend(work);
        let chosen: Vec<usize> = chosen.iter().map(|&i| part.columns[i]).collect();
        let cost = self.cost(&chosen);
        (cost < limit).then_some((cost, chosen))
    }

    /// The cheapest cover below `limit`. `floor` gets a lower bound of its cost.
    /// When the work runs out, the result may be too expensive or missing.
    fn solve(&mut self, mut part: Part<W>, limit: u32, start: Option<&PerRow<W>>, floor: Option<&mut u32>) -> Option<(u32, Vec<usize>)> {
        let taken = self.reduce(&mut part, false)?;
        let spent = self.cost(&taken);
        if spent >= limit {
            return None;
        }
        // The same part comes back in another order of choices.
        let key = self.key(&part);
        if self.failed.get(&key).is_some_and(|&l| limit - spent <= l) {
            return None;
        }
        let found = self.solve_part(part, taken, limit, start, floor);
        if found.is_none() && self.work > 0 {
            let room = self.failed.entry(key).or_insert(0);
            *room = (*room).max(limit - spent);
        }
        found
    }

    /// The rows, and a number for the columns as far as they matter.
    fn key(&mut self, part: &Part<W>) -> (Rows<W>, u64) {
        let mix = |a: u64, b: u64| (a ^ b).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
        let one = |c: &usize| {
            let column = &self.columns[*c];
            let hash = column.rows.and(&part.rows).0.iter().fold(u64::from(column.cost), |a, &w| mix(a, w));
            mix(hash, hash >> 31)
        };
        let all = part.columns.iter().map(one).fold(0, u64::wrapping_add);
        self.spend(part.columns.len() * W);
        (part.rows, all)
    }

    /// `solve` for a part that `reduce` cannot make smaller, next to the columns `taken`.
    fn solve_part(&mut self, part: Part<W>, mut taken: Vec<usize>, limit: u32, start: Option<&PerRow<W>>, floor: Option<&mut u32>) -> Option<(u32, Vec<usize>)> {
        let top = floor.is_some();
        let mut spent = self.cost(&taken);
        if part.rows.is_empty() {
            if let Some(f) = floor {
                *f = spent;
            }
            return Some((spent, taken));
        }

        let groups = self.split(&part);
        if groups.len() > 1 {
            let bounds: Vec<Bound<W>> = groups.iter().map(|g| self.bound(g, u32::MAX, start, top)).collect();
            let lows: Vec<u32> = groups.iter().zip(&bounds).map(|(g, b)| round_up(b.low, self.literals(g))).collect();
            let mut rest: u32 = lows.iter().sum();
            if let Some(f) = floor {
                *f = spent + rest;
            }
            for ((group, bound), low) in groups.into_iter().zip(bounds).zip(lows) {
                rest -= low;
                let limit = limit.checked_sub(spent + rest).filter(|&l| l > low)?;
                let known = bound.cover.clone().filter(|c| c.0 < limit);
                let limit = known.as_ref().map_or(limit, |c| c.0);
                let better = if low < limit { self.solve(group, limit, Some(&bound.weights), None) } else { None };
                let (cost, cover) = better.or(known)?;
                spent += cost;
                taken.extend(cover);
            }
            return Some((spent, taken));
        }

        let literals = self.literals(&part);
        let bound = self.bound(&part, limit - spent, start, top);
        let low = round_up(bound.low, literals);
        if let Some(f) = floor {
            *f = spent + low;
        }
        let mut best = bound.cover.clone();
        let mut room = best.as_ref().map_or(limit - spent, |b| b.0);
        let finish = |best: Option<(u32, Vec<usize>)>| {
            best.map(|(cost, cover)| (spent + cost, taken.iter().copied().chain(cover).collect()))
        };
        if low >= room || self.work == 0 {
            return finish(best);
        }

        // Columns that no better cover can have, and those that it must have.
        let mut inner = part.clone();
        let mut must = Vec::new();
        inner.columns.clear();
        for (&c, &reduced) in part.columns.iter().zip(&bound.reduced) {
            if round_up(bound.low + reduced.abs(), literals) < room {
                inner.columns.push(c);
            } else if reduced < 0.0 {
                must.push(c);
                inner.rows = inner.rows.minus(&self.columns[c].rows);
            }
        }
        if inner.columns.len() * 10 < part.columns.len() * 9 || !must.is_empty() {
            let cost = self.cost(&must);
            let found = if inner.rows.is_empty() {
                (cost < room).then_some((0, Vec::new()))
            } else {
                room.checked_sub(cost).and_then(|room| self.solve(inner, room, Some(&bound.weights), None))
            };
            if let Some((more, mut cover)) = found {
                cover.extend(must);
                best = Some((cost + more, cover));
            }
            return finish(best);
        }

        // Branch on the row with the fewest columns.
        for (c, without) in self.branches(&inner, &bound, &part) {
            if self.work == 0 {
                break;
            }
            let cost = self.columns[c].cost;
            let Some(limit) = room.checked_sub(cost) else { continue };
            let next = Part { rows: part.rows.minus(&self.columns[c].rows), columns: without };
            let found = if next.rows.is_empty() {
                (limit > 0).then_some((0, Vec::new()))
            } else {
                self.solve(next, limit, Some(&bound.weights), None)
            };
            if let Some((more, mut cover)) = found {
                cover.push(c);
                room = cost + more;
                best = Some((room, cover));
            }
        }
        finish(best)
    }

    /// The row with the fewest columns; of those, the one whose columns cover most.
    fn tightest_row(&mut self, part: &Part<W>) -> usize {
        let mut count = vec![(0usize, 0.0); W * 64];
        for &c in &part.columns {
            let set = self.columns[c].rows.and(&part.rows);
            let share = 1.0 / f64::from(set.len().max(1));
            set.iter().for_each(|r| count[r] = (count[r].0 + 1, count[r].1 + share));
        }
        self.spend(part.columns.len() * (W + 8));
        let order = |&a: &usize, &b: &usize| count[a].0.cmp(&count[b].0).then(count[a].1.total_cmp(&count[b].1));
        part.rows.iter().min_by(order).unwrap_or(0)
    }

    /// The columns of one row, each with the columns that remain after it is
    /// taken. Columns tried before are left out, so no cover comes twice.
    fn branches(&mut self, part: &Part<W>, bound: &Bound<W>, all: &Part<W>) -> Vec<(usize, Vec<usize>)> {
        let row = self.tightest_row(part);
        let order = |c: usize| all.columns.binary_search(&c).map_or(0.0, |i| bound.order[i]);
        let mut options: Vec<usize> = part.columns.iter().copied().filter(|&c| self.columns[c].rows.has(row)).collect();
        options.sort_by(|&a, &b| order(a).total_cmp(&order(b)));
        let mut left = part.columns.clone();
        options
            .into_iter()
            .map(|c| {
                left.retain(|&x| x != c);
                (c, left.clone())
            })
            .collect()
    }

    /// Covers of exactly the lowest cost, which is `cost`, up to `cap` of them.
    fn list(&mut self, mut part: Part<W>, cost: u32, cap: usize) -> Vec<Vec<usize>> {
        let Some(taken) = self.reduce(&mut part, true) else { return Vec::new() };
        let Some(mut cost) = cost.checked_sub(self.cost(&taken)) else { return Vec::new() };
        let mut covers = vec![taken];
        if part.rows.is_empty() {
            return if cost == 0 { covers } else { Vec::new() };
        }
        let mut groups = self.split(&part);
        let last = groups.pop();
        for group in groups {
            // A part of a cheapest cover is a cheapest cover of its part.
            let Some((low, _)) = self.solve(group.clone(), u32::MAX, None, None) else { return Vec::new() };
            let Some(rest) = cost.checked_sub(low) else { return Vec::new() };
            cost = rest;
            let more = self.list(group, low, cap);
            covers = product(&covers, &more, cap);
        }
        let Some(part) = last else { return covers };
        let row = self.tightest_row(&part);
        let mut found: Vec<Vec<usize>> = Vec::new();
        let mut left = part.columns.clone();
        let options: Vec<usize> = part.columns.iter().copied().filter(|&c| self.columns[c].rows.has(row)).collect();
        for c in options {
            if found.len() >= cap || self.work == 0 {
                break;
            }
            left.retain(|&x| x != c);
            let Some(rest) = cost.checked_sub(self.columns[c].cost) else { continue };
            let next = Part { rows: part.rows.minus(&self.columns[c].rows), columns: left.clone() };
            if next.rows.is_empty() {
                if rest == 0 {
                    found.push(vec![c]);
                }
                continue;
            }
            // Enter only branches that lead to a cover.
            if self.solve(next.clone(), rest + 1, None, None).is_some() {
                let more = self.list(next, rest, cap - found.len());
                found.extend(more.into_iter().map(|mut cover| {
                    cover.push(c);
                    cover
                }));
            }
        }
        product(&covers, &found, cap)
    }
}

/// Every cover of one part with every cover of another.
fn product(a: &[Vec<usize>], b: &[Vec<usize>], cap: usize) -> Vec<Vec<usize>> {
    a.iter().flat_map(|x| b.iter().map(move |y| [&x[..], &y[..]].concat())).take(cap).collect()
}
