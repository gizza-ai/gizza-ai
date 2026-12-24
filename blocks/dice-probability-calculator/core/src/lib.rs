//! Exact probability distribution of a dice roll such as 3d6 or 4d6dl1 + 2.
//! The distribution is counted with big integers, never simulated; floating
//! point is only used for the numbers that are shown.
use num_bigint::BigUint;

mod parse;
mod show;
#[cfg(test)]
mod tests;

pub const MAX_CHARS: usize = 200;
pub const MAX_DICE: u32 = 100;
pub const MAX_FACES: u32 = 1000;
/// Limits for dice with keep or drop.
pub const MAX_POOL_DICE: u32 = 20;
pub const MAX_POOL_FACES: u32 = 100;
/// Largest number written in a roll.
pub const MAX_NUMBER: u32 = 1_000_000;
/// Largest distance between the lowest and the highest total.
pub const MAX_SPAN: u32 = 10_000;
pub const MAX_TARGET: i64 = 1_000_000_000;
pub const DEFAULT_ROWS: usize = 200;
pub const MAX_ROWS: usize = MAX_SPAN as usize + 1;

/// `count` dice with the faces `low..low + faces`, sorted, without the lowest
/// `drop_low` and the highest `drop_high`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dice {
    count: u32,
    faces: u32,
    fudge: bool,
    drop_low: u32,
    drop_high: u32,
}

impl Dice {
    fn kept(&self) -> u32 {
        self.count - self.drop_low - self.drop_high
    }
    fn is_pool(&self) -> bool {
        self.drop_low + self.drop_high > 0
    }
    fn lowest_face(&self) -> i64 {
        if self.fudge { -1 } else { 1 }
    }
}

/// A part of the sum: factor × dice, or only the factor.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Term {
    factor: i64,
    dice: Option<Dice>,
}

/// A number of outcomes; 100 dice have more than an integer type can hold.
pub type Count = BigUint;

/// One possible total.
pub struct Row {
    pub total: i64,
    /// Number of equally likely outcomes with this total.
    pub ways: BigUint,
    pub at_least: BigUint,
    pub at_most: BigUint,
}

pub struct Target {
    pub total: i64,
    pub exactly: BigUint,
    pub at_least: BigUint,
    pub at_most: BigUint,
}

pub struct Solution {
    /// The roll in words, to check how it was read.
    pub roll: String,
    /// Number of equally likely outcomes.
    pub outcomes: BigUint,
    pub average: f64,
    pub variance: f64,
    pub median: f64,
    pub min: i64,
    pub max: i64,
    /// Such as "10 and 11", or "all totals are equally likely".
    pub most_likely: String,
    pub most_likely_ways: BigUint,
    pub target: Option<Target>,
    /// The possible totals; at most max_rows of them, the most likely ones.
    pub rows: Vec<Row>,
    pub notes: Vec<String>,
}

/// All values as text; `target` and `max_rows` can be empty.
pub fn calculate(dice: &str, target: &str, max_rows: &str) -> Result<Solution, String> {
    let (terms, mut notes) = parse::roll(dice)?;
    let target = parse::target(target)?;
    let max_rows = parse::max_rows(max_rows)?;
    check_limits(&terms)?;
    let (min, counts) = distribution(&terms);
    let max = min + counts.len() as i64 - 1;

    let outcomes: BigUint = counts.iter().sum();
    let mut below = BigUint::ZERO;
    let mut rows = Vec::new();
    for (total, ways) in (min..).zip(counts) {
        if ways == BigUint::ZERO {
            continue;
        }
        let at_least = &outcomes - &below;
        below += &ways;
        rows.push(Row { total, ways, at_least, at_most: below.clone() });
    }

    let target = target.map(|t| find(&rows, t, &outcomes));
    if let Some(t) = target.as_ref().filter(|t| t.exactly == BigUint::ZERO) {
        let range = if t.total < min || t.total > max { format!(": totals go from {min} to {max}") } else { String::new() };
        notes.push(format!("A total of exactly {} is not possible with this roll{range}.", t.total));
    }
    let (average, variance) = moments(&rows, min, &outcomes);
    let (most_likely, most_likely_ways) = modes(&rows);
    let median = median(&rows, &outcomes);
    let possible = rows.len();
    let rows = most_likely_rows(rows, max_rows);
    if rows.len() < possible {
        let (first, last) = (&rows[0], &rows[rows.len() - 1]);
        let covered = &last.at_most - &first.at_most + &first.ways;
        notes.push(format!(
            "The table has only {} of the {possible} possible totals, from {} to {}; together they have a probability of {}. Set max_rows up to {MAX_ROWS} to list more.",
            rows.len(), first.total, last.total, show::percent(&covered, &outcomes)
        ));
    }
    Ok(Solution { roll: show::roll(&terms), average, variance, median, min, max, most_likely, most_likely_ways, target, rows, notes, outcomes })
}

fn check_limits(terms: &[Term]) -> Result<(), String> {
    let dice = || terms.iter().filter_map(|t| t.dice);
    if let Some(d) = dice().find(|d| d.faces > MAX_FACES) {
        return Err(format!("A die can have at most {MAX_FACES} faces, not {}.", d.faces));
    }
    let count = |pool: bool| dice().filter(|d| !pool || d.is_pool()).map(|d| u64::from(d.count)).sum::<u64>();
    if count(false) > u64::from(MAX_DICE) {
        return Err(format!("At most {MAX_DICE} dice in all are possible; this roll has {}.", count(false)));
    }
    if count(true) > u64::from(MAX_POOL_DICE) {
        return Err(format!("At most {MAX_POOL_DICE} dice in all can have keep or drop; this roll has {}.", count(true)));
    }
    if let Some(d) = dice().find(|d| d.is_pool() && d.faces > MAX_POOL_FACES) {
        return Err(format!("Dice with keep or drop can have at most {MAX_POOL_FACES} faces, not {}.", d.faces));
    }
    let span: u64 = terms.iter().filter_map(|t| t.dice.map(|d| t.factor.unsigned_abs() * u64::from(d.kept()) * u64::from(d.faces - 1))).sum();
    if span > u64::from(MAX_SPAN) {
        return Err(format!("The lowest and the highest total are {span} apart; at most {MAX_SPAN} is possible. Use fewer dice, fewer faces or a smaller multiplier."));
    }
    Ok(())
}

/// The lowest total, and the number of outcomes for it and every number up to
/// the highest total. Dice with keep or drop come first, because they need a
/// full convolution; the others are added die by die with a sliding window.
fn distribution(terms: &[Term]) -> (i64, Vec<BigUint>) {
    let mut min = 0;
    let mut counts = vec![BigUint::from(1u32)];
    for (factor, dice) in terms.iter().filter_map(|t| t.dice.filter(Dice::is_pool).map(|d| (t.factor, d))) {
        let mut pool: Vec<BigUint> = pool(&dice).iter().map(|w| BigUint::from_slice(&w.map(|limb| [limb as u32, (limb >> 32) as u32]).concat())).collect();
        if factor < 0 {
            pool.reverse();
        }
        let step = factor.unsigned_abs() as usize;
        let mut next = vec![BigUint::ZERO; counts.len() + (pool.len() - 1) * step];
        for (i, a) in counts.iter().enumerate().filter(|(_, a)| **a != BigUint::ZERO) {
            for (j, b) in pool.iter().enumerate().filter(|(_, b)| **b != BigUint::ZERO) {
                next[i + j * step] += a * b;
            }
        }
        counts = next;
    }
    for t in terms {
        let Some(d) = t.dice else {
            min += t.factor;
            continue;
        };
        let faces = i64::from(d.faces);
        let ends = [t.factor * d.lowest_face(), t.factor * (d.lowest_face() + faces - 1)];
        min += i64::from(d.kept()) * ends[0].min(ends[1]);
        if !d.is_pool() {
            for _ in 0..d.count {
                counts = add_die(&counts, d.faces as usize, t.factor.unsigned_abs() as usize);
            }
        }
    }
    (min, counts)
}

/// Adds a die with the values 0, step, 2 × step, ...
fn add_die(counts: &[BigUint], faces: usize, step: usize) -> Vec<BigUint> {
    let mut next: Vec<BigUint> = Vec::with_capacity(counts.len() + (faces - 1) * step);
    for i in 0..counts.len() + (faces - 1) * step {
        let mut ways = if i >= step { next[i - step].clone() } else { BigUint::ZERO };
        if let Some(w) = counts.get(i) {
            ways += w;
        }
        if let Some(w) = i.checked_sub(faces * step).and_then(|i| counts.get(i)) {
            ways -= w;
        }
        next.push(ways);
    }
    next
}

/// 192 bits. The largest count is below (faces + 1)^dice = 101^20, or 134 bits.
type Wide = [u64; 3];

/// Outcomes for every sum of the kept dice, with faces counted from 0.
///
/// Goes from the highest face to the lowest and chooses how many of the dice
/// that are left show it. The dice are placed in sorted order that way, so
/// their positions tell which of them are kept.
fn pool(d: &Dice) -> Vec<Wide> {
    let n = d.count as usize;
    let (first, end) = (d.drop_high as usize, n - d.drop_low as usize);
    let kept_before = |position: usize| position.clamp(first, end) - first;
    let size = d.kept() as usize * (d.faces as usize - 1) + 1;
    let mut states = vec![vec![[0; 3]; size]; n + 1];
    states[0][0] = [1, 0, 0];
    for face in (0..d.faces as usize).rev() {
        // Descending, so that dice placed on this face are not placed on it again.
        for placed in (0..n).rev() {
            let (from, to) = states.split_at_mut(placed + 1);
            // The dice placed so far show a higher face than this one, so other sums are not possible.
            let kept = kept_before(placed);
            let (least, most) = (kept * (face + 1), kept * (d.faces as usize - 1));
            if least > most {
                continue;
            }
            let mut choose = 1;
            for more in 1..=n - placed {
                choose = choose * (n - placed + 1 - more) as u64 / more as u64;
                let shift = face * (kept_before(placed + more) - kept);
                for (ways, sum) in from[placed][least..=most].iter().zip(&mut to[more - 1][least + shift..]) {
                    add_product(sum, ways, choose);
                }
            }
        }
    }
    states.swap_remove(n)
}

fn add_product(sum: &mut Wide, a: &Wide, b: u64) {
    let mut carry = 0u128;
    for (s, &limb) in sum.iter_mut().zip(a) {
        carry += u128::from(*s) + u128::from(limb) * u128::from(b);
        *s = carry as u64;
        carry >>= 64;
    }
    debug_assert_eq!(carry, 0);
}

fn find(rows: &[Row], total: i64, outcomes: &BigUint) -> Target {
    let i = rows.partition_point(|r| r.total < total);
    let at_least = rows.get(i).map_or(BigUint::ZERO, |r| r.at_least.clone());
    let exactly = rows.get(i).filter(|r| r.total == total).map_or(BigUint::ZERO, |r| r.ways.clone());
    Target { total, at_most: outcomes - &at_least + &exactly, exactly, at_least }
}

/// Average and variance, from exact sums over the totals counted from min.
fn moments(rows: &[Row], min: i64, outcomes: &BigUint) -> (f64, f64) {
    let (mut sum, mut squares) = (BigUint::ZERO, BigUint::ZERO);
    for r in rows {
        let x = (r.total - min) as u64;
        sum += &r.ways * x;
        squares += &r.ways * (x * x);
    }
    let average = min as f64 + show::ratio(&sum, outcomes);
    (average, show::ratio(&(squares * outcomes - &sum * &sum), &(outcomes * outcomes)))
}

/// The middle total; between two totals if exactly half of the outcomes are below.
fn median(rows: &[Row], outcomes: &BigUint) -> f64 {
    let i = rows.partition_point(|r| &r.at_most * 2u32 < *outcomes);
    let next = if &rows[i].at_most * 2u32 == *outcomes { i + 1 } else { i };
    (rows[i].total + rows[next].total) as f64 / 2.0
}

fn modes(rows: &[Row]) -> (String, BigUint) {
    let ways = rows.iter().map(|r| &r.ways).max().cloned().unwrap_or_default();
    let modes: Vec<i64> = rows.iter().filter(|r| r.ways == ways).map(|r| r.total).collect();
    let text = match modes[..] {
        [a] => a.to_string(),
        _ if modes.len() == rows.len() => "all totals are equally likely".into(),
        [a, b] => format!("{a} and {b}"),
        [a, .., b] => format!("{} totals from {a} to {b}", modes.len()),
        [] => String::new(),
    };
    (text, ways)
}

/// Drops the less likely end until max_rows are left.
fn most_likely_rows(mut rows: Vec<Row>, max_rows: usize) -> Vec<Row> {
    let (mut first, mut end) = (0, rows.len());
    while end - first > max_rows {
        let (low, high) = (&rows[first].ways, &rows[end - 1].ways);
        if low < high || (low == high && first < rows.len() - end) {
            first += 1;
        } else {
            end -= 1;
        }
    }
    rows.truncate(end);
    rows.drain(..first);
    rows
}
