//! The fewest payments that bring all balances to zero.

use crate::Payment;
use std::cmp::Reverse;

/// Enough for any 20 balances, and for more people when many balances are equal.
const MAX_STATES: usize = 1 << 20;

/// The payments, largest first, and whether their number is surely the smallest possible.
///
/// A group of n people whose balances add up to zero needs at most n − 1 payments, so the fewest
/// payments come from the most groups. Without the groups, all people are taken as one.
pub fn settle(balances: &[i64]) -> (Vec<Payment>, bool) {
    let groups = most_groups(balances);
    let fewest = groups.is_some();
    let mut payments = Vec::new();
    for group in groups.unwrap_or_else(|| vec![(0..balances.len()).collect()]) {
        settle_group(balances, &group, &mut payments);
    }
    payments.sort_by_key(|p| (Reverse(p.amount), p.from, p.to));
    (payments, fewest)
}

/// The largest debtor pays the largest creditor until all is settled. Each payment brings at least
/// one balance to zero and the last one two.
fn settle_group(balances: &[i64], group: &[usize], payments: &mut Vec<Payment>) {
    let mut left: Vec<(i64, usize)> = group.iter().map(|who| (balances[*who], *who)).collect();
    left.sort_by_key(|(_, who)| *who);
    loop {
        let (mut to, mut from) = (0, 0);
        for (i, (balance, _)) in left.iter().enumerate() {
            if *balance > left[to].0 {
                to = i;
            }
            if *balance < left[from].0 {
                from = i;
            }
        }
        let amount = left[to].0.min(-left[from].0);
        if amount <= 0 {
            return;
        }
        left[to].0 -= amount;
        left[from].0 += amount;
        payments.push(Payment { from: left[from].1, to: left[to].1, amount });
    }
}

/// Divides everybody with an open balance into as many groups as possible that each add up to zero.
/// `None` if there are too many different balances to search.
///
/// A state says how many people with each balance are taken. Its best value is the largest number
/// of zero sums that can be passed when they are taken one by one, so equal balances count once.
fn most_groups(balances: &[i64]) -> Option<Vec<Vec<usize>>> {
    let mut kinds: Vec<(i64, Vec<usize>)> = Vec::new();
    for (who, balance) in balances.iter().enumerate().filter(|(_, b)| **b != 0) {
        match kinds.iter_mut().find(|(b, _)| b == balance) {
            Some((_, people)) => people.push(who),
            None => kinds.push((*balance, vec![who])),
        }
    }
    let mut states = 1;
    let mut steps = Vec::new();
    for (_, people) in &kinds {
        steps.push(states);
        states *= people.len() + 1;
        if states > MAX_STATES {
            return None;
        }
    }
    let taken = |state: usize, kind: usize| state / steps[kind] % (kinds[kind].1.len() + 1);
    // Whether the state adds up to zero, and the best states with one person less.
    let look = |state: usize, best: &[u8]| {
        let (mut sum, mut before) = (0, (0, 0));
        for (kind, (balance, _)) in kinds.iter().enumerate() {
            let count = taken(state, kind);
            if count > 0 {
                sum += balance * count as i64;
                before = before.max((best[state - steps[kind]], kind));
            }
        }
        (sum == 0, before)
    };
    let mut best = vec![0u8; states];
    for state in 1..states {
        let (zero, (most, _)) = look(state, &best);
        best[state] = most + u8::from(zero);
    }
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut state = states - 1;
    while state > 0 {
        let (zero, (_, kind)) = look(state, &best);
        if zero {
            groups.push(Vec::new());
        }
        if let Some(group) = groups.last_mut() {
            group.push(kinds[kind].1[taken(state, kind) - 1]);
        }
        state -= steps[kind];
    }
    Some(groups)
}
