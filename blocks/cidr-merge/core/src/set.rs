//! Set arithmetic on sorted spans.

use crate::ip::{bits, ones, Span};

/// The same addresses as spans in order, without overlaps and without neighbours that touch.
pub fn union(mut spans: Vec<Span>) -> Vec<Span> {
    spans.sort_unstable_by_key(|s| (s.v6, s.first));
    let mut out: Vec<Span> = Vec::new();
    for s in spans {
        match out.last_mut() {
            // The last address of all has no successor, but everything after it overlaps.
            Some(l) if l.v6 == s.v6 && s.first <= l.last.saturating_add(1) => l.last = l.last.max(s.last),
            _ => out.push(s),
        }
    }
    out
}

/// What is left of `from`; both must come from `union`.
pub fn minus(from: &[Span], take: &[Span]) -> Vec<Span> {
    let mut out = Vec::new();
    let mut skip = 0;
    for &s in from {
        while take.get(skip).is_some_and(|t| (t.v6, t.last) < (s.v6, s.first)) {
            skip += 1;
        }
        let mut next = Some(s.first);
        for t in take[skip..].iter().take_while(|t| t.v6 == s.v6 && t.first <= s.last) {
            let start = next.expect("the one before ended inside the span");
            if t.first > start {
                out.push(Span { v6: s.v6, first: start, last: t.first - 1 });
            }
            next = (t.last < s.last).then(|| t.last + 1);
            if next.is_none() {
                break;
            }
            skip += 1;
        }
        if let Some(first) = next {
            out.push(Span { first, ..s });
        }
    }
    out
}

/// Calls `f` for each block of the smallest exact cover, in order.
pub fn blocks(s: Span, mut f: impl FnMut(Span)) {
    let mut first = s.first;
    loop {
        // The largest block that starts here and does not go past the end.
        let aligned = first.trailing_zeros().min(bits(s.v6));
        let left = s.last - first;
        let fits = if left == u128::MAX { 128 } else { (left + 1).ilog2() };
        let last = first + ones(aligned.min(fits));
        f(Span { v6: s.v6, first, last });
        if last == s.last {
            return;
        }
        first = last + 1;
    }
}

/// How many addresses of one family there are; None stands for 2^128.
pub fn size(spans: &[Span], v6: bool) -> Option<u128> {
    let mut spans = spans.iter().filter(|s| s.v6 == v6);
    spans.try_fold(0u128, |n, s| n.checked_add((s.last - s.first).checked_add(1)?))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Relation {
    Duplicate,
    Inside,
    Partial,
}

/// For each span that shares addresses with one before it, in order of address and with the
/// larger first: what it is to that one. A span is named once, with the strongest relation.
pub fn relations(spans: &[Span]) -> Vec<(usize, Relation, usize)> {
    let mut order: Vec<usize> = (0..spans.len()).collect();
    order.sort_unstable_by_key(|&i| (spans[i].v6, spans[i].first, !spans[i].last, i));
    let mut out = Vec::new();
    let mut same: Option<usize> = None;
    let mut reach: Option<usize> = None;
    for i in order {
        let s = spans[i];
        if let Some(k) = same.filter(|&k| spans[k] == s) {
            out.push((i, Relation::Duplicate, k));
            continue;
        }
        same = Some(i);
        match reach.filter(|&r| spans[r].v6 == s.v6 && s.first <= spans[r].last) {
            Some(r) if s.last <= spans[r].last => out.push((i, Relation::Inside, r)),
            Some(r) => {
                out.push((i, Relation::Partial, r));
                reach = Some(i);
            }
            None => reach = Some(i),
        }
    }
    out.sort_unstable_by_key(|r| r.0);
    out
}

/// The smallest single block around all spans of one family.
pub fn supernet(spans: &[Span], v6: bool) -> Option<Span> {
    let mut family = spans.iter().filter(|s| s.v6 == v6);
    let first = family.next()?;
    let last = family.last().unwrap_or(first).last;
    let host = ones(128 - (first.first ^ last).leading_zeros());
    Some(Span { v6, first: first.first & !host, last: last | host })
}
