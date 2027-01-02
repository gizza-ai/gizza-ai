//! Matching: sort both sides, then one sweep per family.
//! A list of 5,000 addresses and 2,000 networks never needs all 10 million pairs.

use crate::input::{Addr, Item, Net};
use crate::MAX_OVERLAPS;
use std::collections::BTreeSet;

#[derive(Default, Clone)]
pub struct Hit {
    pub count: usize,
    /// Indexes of the matching networks, smallest first, then in list order.
    pub top: Vec<usize>,
}

pub struct Found {
    pub addresses: Vec<Hit>,
    /// Number of matching addresses per network.
    pub networks: Vec<usize>,
    pub total: usize,
    /// Most networks listed per address, if the lists were cut.
    pub cut: Option<usize>,
    pub overlap_count: usize,
    pub overlaps: Vec<(&'static str, usize, usize)>,
}

/// One family: networks as (first, last, index), addresses as (value, index).
struct Lane {
    nets: Vec<(u128, u128, usize)>,
    queries: Vec<(u128, usize)>,
}

/// `max_listed`: most matches listed for all addresses together.
pub fn run(addrs: &[Item<Addr>], nets: &[Item<Net>], match_mapped: bool, max_listed: usize) -> Found {
    let lanes: Vec<Lane> = [true, false]
        .into_iter()
        .map(|v4| {
            let mut nets: Vec<_> = nets
                .iter()
                .enumerate()
                .filter_map(|(i, n)| n.value.as_ref().ok().filter(|n| n.v4 == v4).map(|n| (n.first, n.last, i)))
                .collect();
            // By start, the larger one first.
            nets.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
            let mut queries: Vec<_> = addrs
                .iter()
                .enumerate()
                .filter_map(|(i, a)| {
                    let ip = a.value.as_ref().ok()?.ip;
                    let ip = if ip.v4 == v4 { ip } else if v4 && match_mapped { ip.mapped()? } else { return None };
                    Some((ip.n, i))
                })
                .collect();
            queries.sort_unstable();
            Lane { nets, queries }
        })
        .collect();

    let mut found = Found {
        addresses: vec![Hit::default(); addrs.len()],
        networks: vec![0; nets.len()],
        total: 0, cut: None, overlap_count: 0, overlaps: Vec::new(),
    };
    for lane in &lanes {
        for &(first, last, i) in &lane.nets {
            let from = lane.queries.partition_point(|q| q.0 < first);
            let to = lane.queries.partition_point(|q| q.0 <= last);
            found.networks[i] = to - from;
            found.total += to - from;
        }
        overlaps(lane, &mut found);
    }
    let keep = if found.total > max_listed {
        let k = (max_listed / addrs.len().max(1)).max(1);
        found.cut = Some(k);
        k
    } else {
        usize::MAX
    };
    let span = |i: usize| nets[i].value.as_ref().map_or(u128::MAX, Net::span);
    for lane in &lanes {
        sweep(lane, keep, &mut found.addresses);
    }
    for hit in &mut found.addresses {
        // A mapped address can have matches from both families.
        hit.top.sort_by_key(|&i| (span(i), i));
        hit.top.truncate(keep);
    }
    found
}

fn sweep(lane: &Lane, keep: usize, hits: &mut [Hit]) {
    let mut ends: Vec<_> = lane.nets.clone();
    ends.sort_unstable_by_key(|n| n.1);
    let (mut next, mut done) = (0, 0);
    let mut active: BTreeSet<(u128, usize)> = BTreeSet::new();
    for &(q, a) in &lane.queries {
        while let Some(&(first, last, i)) = lane.nets.get(next).filter(|n| n.0 <= q) {
            active.insert((last - first, i));
            next += 1;
        }
        while let Some(&(first, last, i)) = ends.get(done).filter(|n| n.1 < q) {
            active.remove(&(last - first, i));
            done += 1;
        }
        hits[a].count += active.len();
        hits[a].top.extend(active.iter().take(keep).map(|n| n.1));
    }
}

fn overlaps(lane: &Lane, found: &mut Found) {
    for (k, &(first, last, i)) in lane.nets.iter().enumerate() {
        for &(f, l, j) in lane.nets[k + 1..].iter().take_while(|n| n.0 <= last) {
            found.overlap_count += 1;
            if found.overlaps.len() < MAX_OVERLAPS {
                let relation = if (f, l) == (first, last) {
                    "same"
                } else if l <= last {
                    "inside"
                } else {
                    "partial"
                };
                found.overlaps.push((relation, j, i));
            }
        }
    }
}
