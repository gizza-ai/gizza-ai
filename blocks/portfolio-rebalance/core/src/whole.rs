//! Whole shares: every holding goes to the number of shares that is nearest to its target, as far
//! as the money allows. Amounts are integers in cents (or whole units).
use crate::number::{divide, ONE};
use crate::plan::{by_level, one_way, Asset, Trade};

/// The most rounds that hand out or raise money. Each one uses most of it or trades one step.
const ROUNDS: usize = 5000;

/// How many holdings are tried for one more share to sell. With more holdings than this, the rest
/// of the money comes from `raise`, and the choice matters less.
const CANDIDATES: usize = 12;

/// What the trades should reach.
pub struct Task<'a> {
    pub assets: &'a [Asset],
    /// The value to come close to, not above it by more than half a share.
    pub aim: &'a [i128],
    /// The value at the target percentage. The same as `aim`, except for withdrawals without buys.
    pub goal: &'a [i128],
    pub flow: i128,
    pub unit: i128,
    pub sells_only: bool,
    pub buys_only: bool,
}

#[derive(Clone)]
struct Plan<'a> {
    task: &'a Task<'a>,
    /// Signed, 0 for holdings without a price.
    shares: Vec<i128>,
    amounts: Vec<i128>,
    /// Negative if more must be sold.
    left: i128,
}

pub fn trades(task: &Task) -> Vec<Trade> {
    let n = task.assets.len();
    let mut plan = Plan { task, shares: vec![0; n], amounts: vec![0; n], left: task.flow };
    for i in (0..n).filter(|_| !task.buys_only) {
        plan.sell_to_nearest(i);
    }
    if plan.left < 0 {
        plan = plan.raised();
    }
    plan.top_up();
    let shares = |i: usize| task.assets[i].lot.map(|_| if plan.amounts[i] == 0 { 0 } else { plan.shares[i] });
    (0..n).map(|i| Trade { amount: plan.amounts[i], shares: shares(i) }).collect()
}

impl Plan<'_> {
    fn now(&self, i: usize) -> i128 {
        self.task.assets[i].value + self.amounts[i]
    }

    fn weight(&self, i: usize) -> i128 {
        self.task.assets[i].weight
    }

    /// The amount of a trade of so many shares. Selling everything gives the whole value.
    fn cost(&self, i: usize, shares: i128) -> i128 {
        match self.task.assets[i].lot {
            Some((held, _)) if shares == -held => -self.task.assets[i].value,
            Some((_, price)) => divide(shares * price, ONE * (ONE / self.task.unit)),
            None => shares,
        }
    }

    /// Whole shares for at most this amount. Without a price, the amount itself.
    fn shares_for(&self, i: usize, amount: i128) -> i128 {
        match self.task.assets[i].lot {
            Some((_, price)) => amount * (ONE / self.task.unit) / price * ONE,
            None => amount,
        }
    }

    /// One share, or as many as are worth a cent.
    fn step(&self, i: usize) -> i128 {
        self.task.assets[i].lot.map_or(1, |(_, price)| {
            let cent = ONE / self.task.unit;
            ((cent + price - 1) / price).max(1) * ONE
        })
    }

    fn held(&self, i: usize) -> i128 {
        self.task.assets[i].lot.map_or(self.task.assets[i].value, |l| l.0)
    }

    fn set(&mut self, i: usize, shares: i128) {
        let amount = self.cost(i, shares);
        self.left += self.amounts[i] - amount;
        self.shares[i] = shares;
        self.amounts[i] = amount;
    }

    /// The next lower number of shares, and the money it gives. The last sale includes a part of a share.
    fn down(&self, i: usize) -> Option<(i128, i128)> {
        let shares = (self.shares[i] - self.step(i)).max(-self.held(i));
        let money = self.amounts[i] - self.cost(i, shares);
        (money > 0).then_some((shares, money))
    }

    /// The next higher number of shares, and what it costs.
    fn up(&self, i: usize) -> (i128, i128) {
        let part = self.task.assets[i].lot.map_or(0, |l| l.0 % ONE);
        // Only the shares that were there can be left, so a part of a share comes back first.
        let sold_out = part > 0 && self.shares[i] == -self.held(i);
        let shares = self.shares[i] + if sold_out { part } else { self.step(i) };
        (shares, self.cost(i, shares) - self.amounts[i])
    }

    fn sell_to_nearest(&mut self, i: usize) {
        let excess = self.task.assets[i].value - self.task.aim[i];
        if excess <= 0 {
            return;
        }
        if self.task.aim[i] == 0 {
            return self.set(i, -self.held(i));
        }
        self.set(i, (-self.shares_for(i, excess)).max(-self.held(i)));
        let over = excess + self.amounts[i];
        if let Some((shares, money)) = self.down(i) {
            // Not if both are equally near.
            if money - over < over {
                self.set(i, shares);
            }
        }
    }

    /// Sells more than the nearest number of shares, to pay a withdrawal. Tries which holdings
    /// should give one more share, and keeps what ends nearest to the targets.
    fn raised(self) -> Self {
        // Below this a holding is further from its target than without any trade.
        let floors: Vec<i128> = self.task.assets.iter().zip(self.task.goal).map(|(a, g)| (g - (a.value - g).abs()).max(0)).collect();
        let attempt = |first: &[usize]| {
            let mut plan = self.clone();
            for &i in first {
                if let Some((shares, _)) = plan.down(i) {
                    plan.set(i, shares);
                }
            }
            if !plan.raise(&floors) {
                plan.raise(&vec![0; floors.len()]);
            }
            plan.top_up();
            (plan.score(), plan)
        };
        // The candidates: how much further from the target than before, then how far below it, one step down.
        let mut over: Vec<(i128, i128, usize)> = (0..floors.len())
            .filter(|&i| self.task.assets[i].lot.is_some() && self.now(i) > self.task.aim[i])
            .filter_map(|i| self.down(i).map(|(_, money)| ((floors[i] - self.now(i) + money).max(0), self.task.aim[i] - self.now(i) + money, i)))
            .collect();
        over.sort_unstable();
        over.truncate(CANDIDATES);
        let mut first = Vec::new();
        let mut best = attempt(&first);
        for _ in 0..3 {
            let mut found = None;
            for i in over.iter().map(|o| o.2).filter(|i| !first.contains(i)) {
                let next = attempt(&[&first[..], &[i]].concat());
                if next.0 < best.0 {
                    best = next;
                    found = Some(i);
                }
            }
            let Some(i) = found else { break };
            first.push(i);
        }
        best.1
    }

    /// Lower is better: holdings that end further from the target than before, then the money that
    /// is missing below the targets. That is also what is above them, plus the money left over.
    fn score(&self) -> (bool, usize, i128) {
        let t = self.task;
        let further = (0..t.assets.len()).filter(|&i| (self.now(i) - t.goal[i]).abs() > (t.assets[i].value - t.goal[i]).abs()).count();
        (self.left < 0, further, (0..t.assets.len()).map(|i| (t.aim[i] - self.now(i)).max(0)).sum())
    }

    /// Sells until nothing is missing, without going below the floors. False if that is not enough.
    fn raise(&mut self, floors: &[i128]) -> bool {
        let all = 0..floors.len();
        for _ in 0..ROUNDS {
            if self.left >= 0 {
                return true;
            }
            let short = -self.left;
            let open: Vec<(usize, i128)> = all
                .clone()
                .map(|i| (i, self.now(i) - floors[i]))
                .filter(|&(i, room)| self.down(i).is_some_and(|(_, money)| money <= room.min(short)))
                .collect();
            if open.is_empty() {
                break;
            }
            let now: Vec<i128> = open.iter().map(|o| self.now(o.0)).collect();
            let weights: Vec<i128> = open.iter().map(|o| self.weight(o.0)).collect();
            let enough = now.iter().sum::<i128>() > short;
            let level = if enough { one_way(&now, &weights, -short) } else { vec![0; now.len()] };
            let mut sold = false;
            for (n, &(i, room)) in open.iter().enumerate() {
                let shares = self.shares[i] - self.shares_for(i, (now[n] - level[n]).min(room));
                if shares < self.shares[i] && shares >= -self.held(i) && self.amounts[i] - self.cost(i, shares) <= room.min(-self.left) {
                    self.set(i, shares);
                    sold = true;
                }
            }
            if !sold {
                let most = (0..open.len()).max_by(|&a, &b| by_level((now[a], weights[a]), (now[b], weights[b])));
                if let Some((i, (shares, _))) = most.and_then(|m| Some((open[m].0, self.down(open[m].0)?))) {
                    self.set(i, shares);
                }
            }
        }
        // Every step left is more than what is missing. Take the one that ends least below its target.
        let last = all
            .filter_map(|i| self.down(i).map(|(shares, money)| (i, shares, money)))
            .filter(|&(i, _, money)| money >= -self.left && money <= self.now(i) - floors[i])
            .min_by_key(|&(i, _, money)| money.min(self.task.aim[i] - self.now(i) + money));
        if let Some((i, shares, _)) = last {
            self.set(i, shares);
        }
        self.left >= 0
    }

    /// Buys with the money that is there: the holdings furthest behind first, and only what brings
    /// a holding closer to its aim. Sales can be undone the same way.
    fn top_up(&mut self) {
        let sells_only = self.task.sells_only;
        for _ in 0..ROUNDS {
            let gap = |i: usize, plan: &Self| {
                let gap = plan.task.aim[i] - plan.now(i);
                if sells_only { gap.min(-plan.amounts[i]) } else { gap }
            };
            let open: Vec<usize> = (0..self.amounts.len())
                .filter(|&i| {
                    let below = self.task.aim[i] - self.now(i);
                    if below <= 0 {
                        return false;
                    }
                    let (shares, money) = self.up(i);
                    money <= self.left && money < 2 * below && (!sells_only || shares <= 0)
                })
                .collect();
            if open.is_empty() {
                break;
            }
            let now: Vec<i128> = open.iter().map(|&i| self.now(i)).collect();
            let weights: Vec<i128> = open.iter().map(|&i| self.weight(i)).collect();
            let gaps: Vec<i128> = open.iter().map(|&i| gap(i, self)).collect();
            let level: Vec<i128> = if gaps.iter().sum::<i128>() <= self.left || weights.iter().all(|w| *w == 0) {
                gaps.clone()
            } else {
                one_way(&now, &weights, self.left).iter().zip(&now).map(|(a, b)| a - b).collect()
            };
            let mut bought = false;
            for (n, &i) in open.iter().enumerate() {
                let part = self.task.assets[i].lot.map_or(0, |l| l.0 % ONE);
                let shares = self.shares[i] + self.shares_for(i, level[n].min(gaps[n]));
                let whole = part == 0 || self.shares[i] != -self.held(i);
                if whole && shares > self.shares[i] && self.cost(i, shares) - self.amounts[i] <= self.left {
                    self.set(i, shares);
                    bought = true;
                }
            }
            if !bought {
                let least = (0..open.len()).min_by(|&a, &b| by_level((now[a], weights[a]), (now[b], weights[b])));
                if let Some(i) = least.map(|n| open[n]) {
                    self.set(i, self.up(i).0);
                }
            }
        }
    }
}
