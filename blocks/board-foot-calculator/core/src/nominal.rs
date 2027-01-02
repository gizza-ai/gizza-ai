//! Nominal and actual softwood sizes. They only give notes, never another result.
use crate::board_feet;
use crate::dimension::Unit;
use crate::read::Board;
use crate::report::{amount, cubic, size_list};

/// Nominal thickness and width, actual thickness and width, in inches. Archtoolbox, "Lumber
/// Dimensions" (archtoolbox.com/lumber-dimension, read 2027-01-02), from NIST PS 20.
pub const SIZES: [(f64, f64, f64, f64); 20] = [
    (1.0, 2.0, 0.75, 1.5),
    (1.0, 3.0, 0.75, 2.5),
    (1.0, 4.0, 0.75, 3.5),
    (1.0, 6.0, 0.75, 5.5),
    (1.0, 8.0, 0.75, 7.25),
    (1.0, 10.0, 0.75, 9.25),
    (1.0, 12.0, 0.75, 11.25),
    (2.0, 2.0, 1.5, 1.5),
    (2.0, 3.0, 1.5, 2.5),
    (2.0, 4.0, 1.5, 3.5),
    (2.0, 6.0, 1.5, 5.5),
    (2.0, 8.0, 1.5, 7.25),
    (2.0, 10.0, 1.5, 9.25),
    (2.0, 12.0, 1.5, 11.25),
    (4.0, 4.0, 3.5, 3.5),
    (4.0, 6.0, 3.5, 5.5),
    (4.0, 8.0, 3.5, 7.25),
    (4.0, 10.0, 3.5, 9.25),
    (4.0, 12.0, 3.5, 11.25),
    (6.0, 6.0, 5.5, 5.5),
];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Nominal,
    Actual,
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The other size of this board, if its numbers are on the list. Also for 4x2.
fn other(b: &Board) -> Option<(Kind, f64, f64)> {
    // Quarters such as 4/4 are for hardwood, which is sold by its rough size.
    if b.quarters || b.cross_section_units.iter().any(|u| *u != Unit::In) {
        return None;
    }
    let (t, w) = (b.thickness.min(b.width), b.thickness.max(b.width));
    SIZES.iter().find_map(|&(nt, nw, at, aw)| {
        if same(t, nt) && same(w, nw) {
            Some((Kind::Nominal, at, aw))
        } else if same(t, at) && same(w, aw) {
            Some((Kind::Actual, nt, nw))
        } else {
            None
        }
    })
}

pub fn notes(boards: &[Board]) -> Vec<String> {
    let others: Vec<_> = boards.iter().map(other).collect();
    let mut notes = Vec::new();
    for kind in [Kind::Nominal, Kind::Actual] {
        let mut names: Vec<(String, String)> = Vec::new();
        let mut total = 0.0;
        for (b, o) in boards.iter().zip(&others) {
            total += match o {
                Some((k, t, w)) if *k == kind => {
                    let pair = (b.cross_section(), format!("{} × {} in", amount(*t), amount(*w)));
                    if !names.contains(&pair) {
                        names.push(pair);
                    }
                    board_feet(*t, *w, b.length) * b.count()
                }
                _ => b.board_feet() * b.count(),
            };
        }
        if names.is_empty() {
            continue;
        }
        let pairs: Vec<String> = names.iter().map(|(from, to)| format!("{from} → {to}")).collect();
        let pairs = size_list(&pairs);
        notes.push(match kind {
            Kind::Nominal => format!("The result uses the sizes as entered. If they are nominal names, as yards use to sell and bill softwood, the planed boards are smaller ({pairs}). With the planed sizes the total is {}.", cubic(total)),
            Kind::Actual => format!("The result uses the sizes as entered. They match planed softwood, which yards bill by its larger nominal size ({pairs}). Billed like that the total is {}.", cubic(total)),
        });
    }
    // Softwood under 1 inch already has the note above.
    let thin: Vec<String> = boards.iter().zip(&others).filter(|(b, o)| o.is_none() && b.thickness.min(b.width) < 1.0 - 1e-9).map(|(b, _)| b.cross_section()).collect();
    if !thin.is_empty() {
        let total: f64 = boards.iter().zip(&others).map(|(b, o)| {
            let (t, w) = (b.thickness.min(b.width), b.thickness.max(b.width));
            let t = if o.is_none() { t.max(1.0) } else { t };
            board_feet(t, w, b.length) * b.count()
        }).sum();
        let mut unique = Vec::new();
        for t in thin {
            if !unique.contains(&t) {
                unique.push(t);
            }
        }
        notes.push(format!("The real thickness was used for boards under 1 in ({}). Some yards bill them as 1 in thick. Billed like that the total is {}.", size_list(&unique), cubic(total)));
    }
    notes
}
