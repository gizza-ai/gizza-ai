//! Finds and counts solutions: constraint propagation plus depth-first search.

pub const ALL: u16 = 0x1FF;

/// Search steps allowed per puzzle. Real puzzles need far fewer; this only
/// stops grids built to be slow.
pub const MAX_NODES: u32 = 20_000;

pub type Grid = [u8; 81];

pub struct TooHard;

/// The 9 rows, 9 columns and 9 boxes, in that order.
pub const UNITS: [[usize; 9]; 27] = {
    let mut units = [[0; 9]; 27];
    let mut u = 0;
    while u < 9 {
        let mut i = 0;
        while i < 9 {
            units[u][i] = u * 9 + i;
            units[9 + u][i] = i * 9 + u;
            units[18 + u][i] = (u / 3 * 3 + i / 3) * 9 + u % 3 * 3 + i % 3;
            i += 1;
        }
        u += 1;
    }
    units
};

pub fn units_of(cell: usize) -> [usize; 3] {
    let (r, c) = (cell / 9, cell % 9);
    [r, 9 + c, 18 + r / 3 * 3 + c / 3]
}

pub fn bit(digit: u8) -> u16 {
    1 << (digit - 1)
}

/// Candidates left by the clues alone.
pub fn candidates(grid: &Grid) -> [u16; 81] {
    let mut used = [0u16; 27];
    for (cell, &d) in grid.iter().enumerate().filter(|(_, &d)| d > 0) {
        units_of(cell).iter().for_each(|&u| used[u] |= bit(d));
    }
    std::array::from_fn(|cell| match grid[cell] {
        0 => units_of(cell).iter().fold(ALL, |m, &u| m & !used[u]),
        d => bit(d),
    })
}

/// Applies singles and box/line intersections until nothing changes. False on
/// a contradiction.
fn propagate(cand: &mut [u16; 81]) -> bool {
    loop {
        let before = *cand;
        for unit in &UNITS {
            // Digits fixed in a cell of this unit, and digits with one place.
            let (mut fixed, mut once, mut twice) = (0u16, 0u16, 0u16);
            for &c in unit {
                let m = cand[c];
                if m.count_ones() == 1 {
                    if fixed & m != 0 {
                        return false;
                    }
                    fixed |= m;
                }
                twice |= once & m;
                once |= m;
            }
            if once != ALL {
                return false;
            }
            let single = once & !twice;
            for &c in unit {
                if cand[c].count_ones() > 1 {
                    cand[c] &= !fixed;
                    match (cand[c] & single).count_ones() {
                        0 => {}
                        1 => cand[c] &= single,
                        _ => return false,
                    }
                }
                if cand[c] == 0 {
                    return false;
                }
            }
        }
        for band in 0..3 {
            intersect(cand, |line, i| (band * 3 + line) * 9 + i);
            intersect(cand, |line, i| i * 9 + band * 3 + line);
        }
        if *cand == before {
            return true;
        }
    }
}

/// Three parallel lines through three boxes: a digit confined to one box
/// within a line, or to one line within a box, leaves the rest of the other.
fn intersect(cand: &mut [u16; 81], at: impl Fn(usize, usize) -> usize) {
    let seg: [[u16; 3]; 3] = std::array::from_fn(|line| {
        std::array::from_fn(|b| (0..3).fold(0, |m, k| m | cand[at(line, b * 3 + k)]))
    });
    for line in 0..3 {
        for b in 0..3 {
            let others_in_line = seg[line][(b + 1) % 3] | seg[line][(b + 2) % 3];
            let others_in_box = seg[(line + 1) % 3][b] | seg[(line + 2) % 3][b];
            let claimed = seg[line][b] & !others_in_line;
            let pointing = seg[line][b] & !others_in_box;
            for k in 0..3 {
                for step in 1..3 {
                    cand[at((line + step) % 3, b * 3 + k)] &= !claimed;
                    cand[at(line, (b + step) % 3 * 3 + k)] &= !pointing;
                }
            }
        }
    }
}

/// Adds solutions to `found` until there are `limit`, in a fixed order.
fn search(mut cand: [u16; 81], limit: usize, found: &mut Vec<Grid>, nodes: &mut u32) -> Result<(), TooHard> {
    if *nodes == 0 {
        return Err(TooHard);
    }
    *nodes -= 1;
    if !propagate(&mut cand) {
        return Ok(());
    }
    let Some((cell, size)) = (0..81)
        .map(|c| (c, cand[c].count_ones()))
        .filter(|&(_, n)| n > 1)
        .min_by_key(|&(_, n)| n)
    else {
        found.push(cand.map(|m| m.trailing_zeros() as u8 + 1));
        return Ok(());
    };
    // Prefer a digit with two places in a unit to a cell with three or more digits.
    let choices: Vec<(usize, u16)> = match (size > 2).then(|| two_places(&cand)).flatten() {
        Some(pair) => pair.to_vec(),
        None => (0..9).map(|d| 1 << d).filter(|b| cand[cell] & b != 0).map(|b| (cell, b)).collect(),
    };
    for (cell, mask) in choices {
        let mut next = cand;
        next[cell] = mask;
        search(next, limit, found, nodes)?;
        if found.len() >= limit {
            break;
        }
    }
    Ok(())
}

fn two_places(cand: &[u16; 81]) -> Option<[(usize, u16); 2]> {
    UNITS.iter().find_map(|unit| {
        (0..9).map(|d| 1u16 << d).find_map(|b| {
            let mut places = unit.iter().copied().filter(|&c| cand[c] & b != 0);
            match (places.next(), places.next(), places.next()) {
                (Some(x), Some(y), None) => Some([(x, b), (y, b)]),
                _ => None,
            }
        })
    })
}

/// Up to `limit` solutions of a grid whose clues do not clash, and whether
/// there can be more than those found.
pub fn solutions(grid: &Grid, limit: usize, nodes: &mut u32) -> Result<(Vec<Grid>, bool), TooHard> {
    let mut found = Vec::new();
    let stopped = search(candidates(grid), limit, &mut found, nodes).is_err();
    // Two solutions settle the question even if the count is not finished.
    if stopped && found.len() < 2 {
        return Err(TooHard);
    }
    let more = stopped || found.len() >= limit;
    Ok((found, more))
}
