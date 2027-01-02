//! Which plates go on each side of a barbell for a target weight, and the total of a loaded bar.
use serde::Serialize;

mod context;
mod field;
mod list;
mod load;
mod report;
mod units;

use context::Setup;
pub use field::{MAX_FIELD, MAX_PLATES_WORD};
pub use list::{MAX_COUNT, MAX_ITEMS, MAX_LIST};
use units::{float, thousandths, Steps, Unit, Weight};

pub const MAX_TOTAL_KG: i64 = 1000;
pub const MAX_TOTAL_LB: i64 = 2200;

#[derive(Default)]
pub struct Input<'a> {
    pub target: &'a str,
    pub loaded: &'a str,
    pub bar: &'a str,
    pub collars: &'a str,
    pub plates: &'a str,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub text: String,
    /// Null if the plates on the bar were added up.
    pub target: Option<Amount>,
    /// Whether the target can be loaded exactly. Null without a target.
    pub target_possible: Option<bool>,
    /// The exact loading, or the sum of the plates on the bar.
    pub load: Option<Load>,
    pub nearest_below: Option<Load>,
    pub nearest_above: Option<Load>,
    pub bar: Amount,
    pub collar_each: Amount,
    /// What could be chosen from; empty if the plates on the bar were added up.
    pub plates_at_hand: Vec<AtHand>,
    pub notes: Vec<String>,
    #[serde(skip)]
    default_bar: bool,
    #[serde(skip)]
    main: Unit,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Amount {
    pub weight: f64,
    pub unit: &'static str,
    #[serde(skip)]
    exact: Weight,
}

impl Amount {
    fn new(exact: Weight) -> Self {
        Amount { weight: exact.value(), unit: exact.unit.name(), exact }
    }
}

#[derive(Debug, Serialize)]
pub struct AtHand {
    pub weight: f64,
    pub unit: &'static str,
    /// Null: any number.
    pub pairs: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct Stack {
    pub weight: f64,
    pub count: u32,
}

#[derive(Debug, Serialize)]
pub struct Load {
    /// On one side, heaviest first. The other side gets the same.
    pub each_side: Vec<Stack>,
    pub each_side_weight: f64,
    pub plate_unit: &'static str,
    pub total_kg: f64,
    pub total_lb: f64,
    /// Total minus target, in the unit of the target. Null without a target.
    pub difference: Option<f64>,
    #[serde(skip)]
    side: Weight,
    #[serde(skip)]
    total: Steps,
    #[serde(skip)]
    off: Steps,
}

fn load(stacks: &[(i64, u32)], plate_unit: Unit, empty: Steps, target: Option<Weight>) -> Load {
    let side = Weight { milli: stacks.iter().map(|(w, n)| w * i64::from(*n)).sum(), unit: plate_unit };
    let total = Steps(empty.0 + 2 * side.steps().0);
    let off = Steps(target.map_or(0, |t| total.0 - t.steps().0));
    Load {
        each_side: stacks.iter().map(|(w, n)| Stack { weight: float(&thousandths(*w)), count: *n }).collect(),
        each_side_weight: side.value(),
        plate_unit: plate_unit.name(),
        total_kg: float(&total.number(Unit::Kg)),
        total_lb: float(&total.number(Unit::Lb)),
        difference: target.map(|t| float(&off.number(t.unit))),
        side,
        total,
        off,
    }
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let setup = context::read(input)?;
    let empty = Steps(setup.bar.steps().0 + 2 * setup.collar.steps().0);
    let mut outcome = match setup.target {
        Some(target) => solve(&setup, target, empty)?,
        None => {
            let mut stacks: Vec<(i64, u32)> = Vec::new();
            let mut items = setup.items.clone();
            items.sort_by_key(|i| std::cmp::Reverse(i.0));
            for (weight, count) in items {
                let count = count.unwrap_or(1);
                match stacks.last_mut().filter(|s| s.0 == weight) {
                    Some(same) => same.1 += count,
                    None => stacks.push((weight, count)),
                }
            }
            let load = load(&stacks, setup.plate_unit, empty, None);
            if load.total > limit(setup.plate_unit).steps() {
                return Err(format!("This is {} in total, more than the limit of {MAX_TOTAL_KG} kg or {MAX_TOTAL_LB} lb. Check the unit and the plates: loaded is what is on one side.", load.total.show(setup.plate_unit)));
            }
            outcome(&setup, Some(load), None, None)
        }
    };
    outcome.text = report::text(&outcome);
    Ok(outcome)
}

pub(crate) fn limit(unit: Unit) -> Weight {
    Weight { milli: 1000 * unit.pick(MAX_TOTAL_KG, MAX_TOTAL_LB), unit }
}

fn outcome(setup: &Setup, load: Option<Load>, nearest_below: Option<Load>, nearest_above: Option<Load>) -> Outcome {
    Outcome {
        text: String::new(),
        target: setup.target.map(Amount::new),
        target_possible: setup.target.map(|_| load.is_some()),
        load,
        nearest_below,
        nearest_above,
        bar: Amount::new(setup.bar),
        collar_each: Amount::new(setup.collar),
        plates_at_hand: match setup.target {
            Some(_) => setup.items.iter().map(|(w, pairs)| AtHand { weight: float(&thousandths(*w)), unit: setup.plate_unit.name(), pairs: *pairs }).collect(),
            None => Vec::new(),
        },
        notes: setup.notes.clone(),
        default_bar: setup.default_bar,
        main: setup.target.map_or(setup.plate_unit, |t| t.unit),
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn solve(setup: &Setup, target: Weight, empty: Steps) -> Result<Outcome, String> {
    let room = target.steps().0 - empty.0;
    if room < 0 {
        let collars = if setup.collar.milli > 0 { " with its collars" } else { "" };
        let default = if setup.default_bar { " For a lighter bar, fill in its weight." } else { "" };
        let shown = if setup.bar.unit == target.unit { String::new() } else { format!(" ({})", empty.show(target.unit)) };
        return Err(format!("The target of {} is less than the empty bar{collars}, which is {}{shown}. The target is the total weight, with the bar.{default}", target.show(), empty.show(setup.bar.unit)));
    }
    // Everything in the largest step that divides all plates.
    let step = setup.items.iter().fold(0, |g, (w, _)| gcd(g, *w));
    let pair = 2 * step * setup.plate_unit.steps();
    let under = (room / pair) as usize;
    let sizes: Vec<load::Size> = setup.items.iter().map(|(w, count)| load::Size { weight: (w / step) as usize, count: *count }).collect();
    let heaviest = sizes.iter().map(|s| s.weight).max().unwrap_or(0);
    // The next sum above is at most one plate away, unless all plates are used.
    let all = sizes.iter().map(|s| s.count.map_or(usize::MAX, |c| s.weight * c as usize)).fold(0, usize::saturating_add);
    let table = load::Table::new(sizes, all.min(under + heaviest));
    let found = |sum: usize| {
        let stacks: Vec<(i64, u32)> = table.plates(sum).into_iter().map(|(w, n)| (w as i64 * step, n)).collect();
        load(&stacks, setup.plate_unit, empty, Some(target))
    };
    if room % pair == 0 && table.possible(under) {
        return Ok(outcome(setup, Some(found(under)), None, None));
    }
    let below = (0..=under.min(table.max())).rev().find(|s| table.possible(*s)).map(found);
    let above = (under + 1..=table.max()).find(|s| table.possible(*s)).map(found);
    Ok(outcome(setup, None, below, above))
}

#[cfg(test)]
mod tests;
