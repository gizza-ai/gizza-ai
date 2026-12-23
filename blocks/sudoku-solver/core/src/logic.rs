//! Solves the way a person does, one explained step at a time, always using
//! the simplest technique that makes progress.

use crate::search::{bit, candidates, units_of, Grid, UNITS};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Technique {
    LastCell,
    HiddenSingle,
    NakedSingle,
    LockedCandidates,
    NakedPair,
    HiddenPair,
    NakedTriple,
    HiddenTriple,
    XWing,
}

impl Technique {
    pub fn name(self) -> &'static str {
        match self {
            Technique::LastCell => "last empty cell",
            Technique::HiddenSingle => "hidden single",
            Technique::NakedSingle => "naked single",
            Technique::LockedCandidates => "locked candidates",
            Technique::NakedPair => "naked pair",
            Technique::HiddenPair => "hidden pair",
            Technique::NakedTriple => "naked triple",
            Technique::HiddenTriple => "hidden triple",
            Technique::XWing => "X-Wing",
        }
    }
}

pub struct Step {
    pub technique: Technique,
    /// Cell index and digit, for a step that fills a cell.
    pub place: Option<(usize, u8)>,
    /// (cell, digits) taken out of the candidates by any other step.
    pub removed: Vec<(usize, u16)>,
    pub text: String,
}

pub struct Logic {
    pub steps: Vec<Step>,
    /// The grid when no technique applies any more; full if logic was enough.
    pub grid: Grid,
    pub cand: [u16; 81],
}

pub fn cell_name(cell: usize) -> String {
    format!("r{}c{}", cell / 9 + 1, cell % 9 + 1)
}

pub fn unit_name(unit: usize) -> String {
    format!("{} {}", ["row", "column", "box"][unit / 9], unit % 9 + 1)
}

fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

fn digits(mask: u16) -> String {
    list(&(1..=9).filter(|&d| mask & bit(d) != 0).map(|d| d.to_string()).collect::<Vec<_>>())
}

fn cells(cells: &[usize]) -> String {
    list(&cells.iter().map(|&c| cell_name(c)).collect::<Vec<_>>())
}

impl Logic {
    fn fill(&self, technique: Technique, cell: usize, digit: u8, why: String) -> Step {
        let text = format!("{} = {digit}: {why} ({}).", cell_name(cell), technique.name());
        Step { technique, place: Some((cell, digit)), removed: Vec::new(), text }
    }

    /// `None` if the step would not remove anything.
    fn remove(&self, technique: Technique, from: impl Iterator<Item = usize>, mask: u16, why: String) -> Option<Step> {
        let removed: Vec<(usize, u16)> =
            from.map(|c| (c, self.cand[c] & mask)).filter(|&(c, m)| self.grid[c] == 0 && m != 0).collect();
        if removed.is_empty() {
            return None;
        }
        let all = removed.iter().fold(0, |m, r| m | r.1);
        // One sentence if every cell loses the same digits, else cell by cell.
        let what = if removed.iter().all(|r| r.1 == all) {
            format!("{} from {}", digits(all), cells(&removed.iter().map(|r| r.0).collect::<Vec<_>>()))
        } else {
            removed.iter().map(|&(c, m)| format!("{} from {}", digits(m), cell_name(c))).collect::<Vec<_>>().join("; ")
        };
        let name = technique.name();
        let name = name[..1].to_uppercase() + &name[1..];
        Some(Step { technique, place: None, text: format!("{name}: {why}. Remove {what}."), removed })
    }

    /// Cells of the unit that can still hold one of these digits.
    fn places(&self, unit: usize, mask: u16) -> Vec<usize> {
        UNITS[unit].into_iter().filter(|&c| self.grid[c] == 0 && self.cand[c] & mask != 0).collect()
    }

    fn last_cell(&self) -> Option<Step> {
        // Boxes first: they are the easiest to see.
        (18..27).chain(0..18).find_map(|u| match self.places(u, !0)[..] {
            [c] => {
                let d = self.cand[c].trailing_zeros() as u8 + 1;
                Some(self.fill(Technique::LastCell, c, d, format!("the only empty cell in {}", unit_name(u))))
            }
            _ => None,
        })
    }

    fn hidden_single(&self) -> Option<Step> {
        (18..27).chain(0..18).find_map(|u| {
            (1..=9).find_map(|d| match self.places(u, bit(d))[..] {
                [c] => Some(self.fill(Technique::HiddenSingle, c, d, format!("the only place for {d} in {}", unit_name(u)))),
                _ => None,
            })
        })
    }

    fn naked_single(&self) -> Option<Step> {
        (0..81).filter(|&c| self.grid[c] == 0 && self.cand[c].count_ones() == 1).find_map(|c| {
            let d = self.cand[c].trailing_zeros() as u8 + 1;
            Some(self.fill(Technique::NakedSingle, c, d, "the only digit that fits in this cell".into()))
        })
    }

    fn locked_candidates(&self) -> Option<Step> {
        (0..27).rev().find_map(|u| {
            (1..=9).find_map(|d| {
                let places = self.places(u, bit(d));
                let first = *places.first()?;
                // Another unit that contains every place left in this one.
                units_of(first).into_iter().filter(|&v| v != u).find_map(|v| {
                    if !places.iter().all(|c| UNITS[v].contains(c)) {
                        return None;
                    }
                    let why = format!("in {}, {d} fits only in {}, all in {}", unit_name(u), cells(&places), unit_name(v));
                    let rest = UNITS[v].into_iter().filter(|c| !places.contains(c));
                    self.remove(Technique::LockedCandidates, rest, bit(d), why)
                })
            })
        })
    }

    /// `size` cells of a unit that hold only `size` digits between them.
    fn naked_subset(&self, size: u32, technique: Technique) -> Option<Step> {
        (0..27).rev().find_map(|u| {
            let open = self.places(u, !0);
            subsets(open.len(), size).find_map(|pick| {
                let chosen: Vec<usize> = pick.iter().map(|&i| open[i]).collect();
                let mask = chosen.iter().fold(0, |m, &c| m | self.cand[c]);
                if mask.count_ones() != size {
                    return None;
                }
                let why = format!("{} in {} can only hold {}", cells(&chosen), unit_name(u), digits(mask));
                self.remove(technique, open.iter().copied().filter(|c| !chosen.contains(c)), mask, why)
            })
        })
    }

    /// `size` digits of a unit that fit only in `size` cells.
    fn hidden_subset(&self, size: u32, technique: Technique) -> Option<Step> {
        (0..27).rev().find_map(|u| {
            let open: Vec<u8> = (1..=9).filter(|&d| UNITS[u].iter().all(|&c| self.grid[c] != d)).collect();
            subsets(open.len(), size).find_map(|pick| {
                let mask = pick.iter().fold(0, |m, &i| m | bit(open[i]));
                let places = self.places(u, mask);
                if places.len() != size as usize {
                    return None;
                }
                let why = format!("in {}, {} fit only in {}", unit_name(u), digits(mask), cells(&places));
                self.remove(technique, places.iter().copied(), !mask, why)
            })
        })
    }

    fn x_wing(&self) -> Option<Step> {
        // Rows as the base, then columns.
        [(0, 9), (9, 0)].into_iter().find_map(|(base, cover)| {
            (1..=9).find_map(|d| {
                let pairs: Vec<(usize, Vec<usize>)> =
                    (base..base + 9).map(|u| (u, self.places(u, bit(d)))).filter(|(_, p)| p.len() == 2).collect();
                let along = |c: usize| if base == 0 { cover + c % 9 } else { cover + c / 9 };
                pairs.iter().enumerate().find_map(|(i, (u, p))| {
                    pairs[i + 1..].iter().find_map(|(v, q)| {
                        if (along(p[0]), along(p[1])) != (along(q[0]), along(q[1])) {
                            return None;
                        }
                        let (x, y) = (along(p[0]), along(p[1]));
                        let why = format!(
                            "in {} and {}, {d} fits only in {} and {}",
                            unit_name(*u), unit_name(*v), unit_name(x), unit_name(y)
                        );
                        let rest = UNITS[x].into_iter().chain(UNITS[y]).filter(|c| !p.contains(c) && !q.contains(c));
                        self.remove(Technique::XWing, rest, bit(d), why)
                    })
                })
            })
        })
    }

    fn next(&self) -> Option<Step> {
        self.last_cell()
            .or_else(|| self.hidden_single())
            .or_else(|| self.naked_single())
            .or_else(|| self.locked_candidates())
            .or_else(|| self.naked_subset(2, Technique::NakedPair))
            .or_else(|| self.hidden_subset(2, Technique::HiddenPair))
            .or_else(|| self.naked_subset(3, Technique::NakedTriple))
            .or_else(|| self.hidden_subset(3, Technique::HiddenTriple))
            .or_else(|| self.x_wing())
    }

    fn apply(&mut self, step: &Step) {
        if let Some((cell, d)) = step.place {
            self.grid[cell] = d;
            for c in units_of(cell).into_iter().flat_map(|u| UNITS[u]) {
                self.cand[c] &= !bit(d);
            }
            self.cand[cell] = bit(d);
        }
        for &(cell, mask) in &step.removed {
            self.cand[cell] &= !mask;
        }
    }
}

/// Index sets of the given size out of `n`, smallest indices first.
fn subsets(n: usize, size: u32) -> impl Iterator<Item = Vec<usize>> {
    (0u16..1 << n).filter(move |m| m.count_ones() == size).map(move |m| (0..n).filter(|i| m >> i & 1 == 1).collect())
}

/// The grid must have exactly one solution, so no step can hit a contradiction.
pub fn explain(grid: &Grid) -> Logic {
    let mut logic = Logic { steps: Vec::new(), grid: *grid, cand: candidates(grid) };
    while let Some(step) = logic.next() {
        logic.apply(&step);
        logic.steps.push(step);
    }
    logic
}
