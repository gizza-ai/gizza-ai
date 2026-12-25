//! The trades. Amounts are integers in cents (or whole units), shares and prices have 8 decimals.
use crate::number::{divide, ONE};
use crate::whole::{self, Task};
use std::cmp::Ordering;

pub struct Asset {
    pub value: i128,
    pub weight: i128,
    /// Shares and price per share.
    pub lot: Option<(i128, i128)>,
}

pub struct Trade {
    /// Positive for a buy.
    pub amount: i128,
    pub shares: Option<i128>,
}

pub struct Plan {
    pub trades: Vec<Trade>,
    /// The value of each holding at its target.
    pub goal: Vec<i128>,
}

/// Divides `total` by weight; the largest remainders get the last cents. The weights are not all 0.
fn apportion(total: i128, weights: &[i128]) -> Vec<i128> {
    let all: i128 = weights.iter().sum();
    let mut out: Vec<i128> = weights.iter().map(|w| total * w / all).collect();
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(total * weights[i] % all));
    let missing = total - out.iter().sum::<i128>();
    for &i in order.iter().take(missing as usize) {
        out[i] += 1;
    }
    out
}

/// By value / weight, from far below the target to far above it. Weight 0 comes last.
pub fn by_level(a: (i128, i128), b: (i128, i128)) -> Ordering {
    match (a.1, b.1) {
        (0, 0) => Ordering::Equal,
        (0, _) => Ordering::Greater,
        (_, 0) => Ordering::Less,
        _ => (a.0 * b.1).cmp(&(b.0 * a.1)),
    }
}

/// New values after adding `flow` with buys only, or withdrawing it with sells only. The holdings
/// furthest from their target go first, until they are level with the next one; this is
/// the method of optimalrebalancing.info.
pub fn one_way(values: &[i128], weights: &[i128], flow: i128) -> Vec<i128> {
    let mut order: Vec<usize> = (0..values.len()).filter(|&i| flow < 0 || weights[i] > 0).collect();
    order.sort_by(|&i, &j| by_level((values[i], weights[i]), (values[j], weights[j])));
    if flow < 0 {
        order.reverse();
    }
    let mut out = values.to_vec();
    let (mut money, mut weight) = (flow, 0);
    for (n, &i) in order.iter().enumerate() {
        money += values[i];
        weight += weights[i];
        // The level reached is money / weight. Stop before a holding that is already past it.
        let next = order.get(n + 1).map(|&j| (values[j], weights[j]));
        let done = match next {
            None => true,
            _ if money < 0 => false,
            Some(next) if flow > 0 => by_level((money, weight), next) != Ordering::Greater,
            // Holdings with target 0 go first, all of them together.
            Some(next) if weight == 0 => next.1 != 0,
            Some(next) => by_level((money, weight), next) != Ordering::Less,
        };
        if done {
            let group = &order[..=n];
            // Holdings with target 0 share a withdrawal by value.
            let parts: Vec<i128> = group.iter().map(|&j| if weight == 0 { values[j] } else { weights[j] }).collect();
            if parts.iter().any(|p| *p > 0) {
                for (&j, v) in group.iter().zip(apportion(money, &parts)) {
                    out[j] = v;
                }
            }
            break;
        }
    }
    out
}

/// What to add so that buying alone reaches the targets. None if a holding must be sold.
pub fn contribution_to_reach(assets: &[Asset]) -> Option<i128> {
    let all: i128 = assets.iter().map(|a| a.weight).sum();
    let total: i128 = assets.iter().map(|a| a.value).sum();
    let mut need = 0;
    for a in assets.iter().filter(|a| a.value > 0) {
        if a.weight == 0 {
            return None;
        }
        need = need.max((a.value * all + a.weight - 1) / a.weight - total);
    }
    Some(need)
}

/// `unit` is 100 for cents. The amounts add up to `flow`, or to less with whole shares.
pub fn trades(assets: &[Asset], flow: i128, only_flow: bool, whole: bool, unit: i128) -> Plan {
    let values: Vec<i128> = assets.iter().map(|a| a.value).collect();
    let weights: Vec<i128> = assets.iter().map(|a| a.weight).collect();
    let goal = apportion(values.iter().sum::<i128>() + flow, &weights);
    let new = if only_flow { one_way(&values, &weights, flow) } else { goal.clone() };
    if whole {
        // A withdrawal without buys only goes as far as it needs; other money goes towards the goal.
        let sells_only = only_flow && flow < 0;
        let trades = whole::trades(&Task { assets, aim: if sells_only { &new } else { &goal }, goal: &goal, flow, unit, sells_only, buys_only: only_flow && flow > 0 });
        return Plan { trades, goal };
    }
    let trades = assets
        .iter()
        .zip(&new)
        .map(|(a, n)| {
            let amount = n - a.value;
            let shares = a.lot.map(|(held, price)| {
                if amount == 0 { 0 } else if *n == 0 { -held } else { divide(amount * ONE * (ONE / unit), price) }
            });
            Trade { amount, shares }
        })
        .collect();
    Plan { trades, goal }
}
