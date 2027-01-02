//! Score Differentials and the Handicap Index of the World Handicap System.
//! Rules of Handicapping (USGA and The R&A, 2024), Rules 5.1, 5.2 and 5.3, for 18-hole rounds.
//! Everything is calculated with whole numbers (tenths), so ties round exactly as the rules say.
mod read;
mod report;
#[cfg(test)]
mod tests;

/// Longest text per field, in characters.
pub const MAX_CHARS: usize = 20_000;
/// Most rounds or differentials that are read. Only the latest 20 count.
pub const MAX_ROUNDS: usize = 200;
/// How many of the latest rounds count (Rule 5.2b).
pub const COUNTED: usize = 20;
/// Highest Handicap Index, in tenths (Rule 5.3).
const MAX_INDEX: i64 = 540;
pub const ORDERS: [&str; 3] = ["not-given", "oldest-first", "newest-first"];

/// One 18-hole round. The Course Rating is in tenths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Round {
    pub score: i64,
    pub rating: i64,
    pub slope: i64,
    pub pcc: i64,
}

impl Round {
    /// The unrounded differential as a fraction, in tenths.
    fn fraction(&self) -> (i64, i64) {
        (113 * (10 * (self.score - self.pcc) - self.rating), self.slope)
    }

    /// Rule 5.1a and 5.1c: to the nearest tenth, .5 upwards, so -1.55 becomes -1.5.
    pub fn differential(&self) -> i64 {
        let (n, d) = self.fraction();
        half_up(n, d)
    }
}

/// Nearest whole number, with halves towards plus infinity. `d` is positive.
fn half_up(n: i64, d: i64) -> i64 {
    (2 * n + d).div_euclid(2 * d)
}

/// Rule 5.2: how many of the lowest differentials count, and the adjustment in whole strokes.
pub fn table(count: usize) -> Option<(usize, i64)> {
    Some(match count {
        0..=2 => return None,
        3 => (1, -2),
        4 => (1, -1),
        5 => (1, 0),
        6 => (2, -1),
        7..=8 => (2, 0),
        9..=11 => (3, 0),
        12..=14 => (4, 0),
        15..=16 => (5, 0),
        17..=18 => (6, 0),
        19 => (7, 0),
        _ => (8, 0),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Position in the input, from 1.
    pub number: usize,
    pub round: Option<Round>,
    /// In tenths.
    pub differential: i64,
    pub counts: bool,
    /// How the differential was calculated. Empty for a ready one.
    pub step: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// In tenths; negative for a plus handicap. None with fewer than 3 rounds.
    pub index: Option<i64>,
    /// As golfers write it: `7.8`, `+1.2`.
    pub shown: Option<String>,
    pub summary: String,
    pub given: usize,
    pub rows: Vec<Row>,
    pub lowest_used: usize,
    /// In whole strokes: 0, -1 or -2.
    pub adjustment: i64,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
}

/// `rounds`, `differentials` or both, as text. Both are added up. `order` matters above 20 rounds only.
pub fn calculate(rounds: &str, differentials: &str, order: &str) -> Result<Outcome, String> {
    let order = match order.trim() {
        "" => ORDERS[0],
        o => *ORDERS.iter().find(|x| **x == o.to_lowercase().replace([' ', '_'], "-")).ok_or_else(|| format!("order: \"{}\" is not a choice. Use {}.", gizza_ai_number_text::shorten(o, 40), ORDERS.join(", ")))?,
    };
    let mut notes = Vec::new();
    let (no_rounds, no_ready) = (rounds.trim().is_empty(), differentials.trim().is_empty());
    if no_rounds && no_ready {
        return Err("rounds: There are no rounds. Write one round per line as score, Course Rating and Slope Rating, for example 85 71.2 131.".into());
    }
    let mut rows: Vec<Row> = Vec::new();
    if !no_rounds {
        rows.extend(read::rounds(rounds, &mut notes)?.into_iter().map(|r| Row { number: 0, round: Some(r), differential: r.differential(), counts: false, step: report::differential_step(&r) }));
    }
    if !no_ready {
        let ready = read::differentials(differentials, &mut notes)?;
        if !no_rounds {
            let (a, b) = (rows.len(), ready.len());
            if rows.iter().map(|r| r.differential).eq(ready.iter().copied()) {
                return Err("rounds: The ready differentials are the same as those of the rounds, so every round would count twice. Clear one of the two fields.".into());
            }
            if a + b > COUNTED {
                return Err(format!("rounds: There are {a} rounds and {b} ready differentials. Together that is more than 20, and it is not clear which are the latest. Enter only the latest 20."));
            }
            notes.push(format!("Rounds ({a}) and ready differentials ({b}) were added up: {} together. Enter each round in one field only.", a + b));
        }
        rows.extend(ready.into_iter().map(|d| Row { number: 0, round: None, differential: d, counts: false, step: String::new() }));
    }
    for (i, row) in rows.iter_mut().enumerate() {
        row.number = i + 1;
    }
    let given = rows.len();
    if given > COUNTED {
        let which = match order {
            "oldest-first" => {
                rows.drain(..given - COUNTED);
                "last"
            }
            "newest-first" => {
                rows.truncate(COUNTED);
                "first"
            }
            _ => return Err(format!("order: There are {given} rounds and only the latest 20 count, so the order matters. Set the order to oldest-first or newest-first, or enter only the latest 20.")),
        };
        notes.push(format!("Only the latest 20 of the {given} rounds count: the {which} 20 in your list."));
    }

    let Some((lowest_used, adjustment)) = table(rows.len()) else {
        let summary = format!("No Handicap Index yet: {given} of at least 3 rounds");
        let steps = vec!["A first Handicap Index needs 54 holes, so 3 rounds of 18 holes.".to_string()];
        return Ok(Outcome { index: None, shown: None, summary, given, rows, lowest_used: 0, adjustment: 0, steps, notes: finish(notes, rounds) });
    };
    let mut by_value: Vec<usize> = (0..rows.len()).collect();
    by_value.sort_by_key(|&i| rows[i].differential);
    by_value.truncate(lowest_used);
    for &i in &by_value {
        rows[i].counts = true;
    }
    let lowest: Vec<i64> = by_value.iter().map(|&i| rows[i].differential).collect();
    let n = lowest_used as i64;
    let total = lowest.iter().sum::<i64>() + 10 * adjustment * n;
    let rounded = half_up(total, n);
    let index = rounded.min(MAX_INDEX);
    if total < 0 && (2 * total) % n == 0 && total % n != 0 {
        notes.push(format!("{} is halfway between two tenths. It is rounded upwards to {}, as the rules do for negative differentials.", report::decimal(total, n).0, report::tenths(rounded)));
    }
    if index < 0 {
        notes.push(format!("{0} is a plus handicap: the calculated value is {1}, better than scratch.", report::index(index), report::tenths(index)));
        if rows.len() < COUNTED {
            notes.push("With fewer than 20 rounds, a golf association can have its own procedure before it issues an index this low (Rule 5.2c).".into());
        }
    }
    let steps = report::index_steps(&lowest, adjustment, rounded, index);
    let shown = report::index(index);
    Ok(Outcome { index: Some(index), summary: format!("Handicap Index: {shown}"), shown: Some(shown), given, rows, lowest_used, adjustment, steps, notes: finish(notes, rounds) })
}

fn finish(mut notes: Vec<String>, rounds: &str) -> Vec<String> {
    if !rounds.trim().is_empty() {
        notes.push("Each score was taken as an adjusted gross score: every hole at most net double bogey, or par + 5 before a first Handicap Index. A plain gross score can give an index that is too high.".into());
    }
    notes.push("This is an estimate, not an official index. It leaves out the soft and hard caps, exceptional score reductions and committee adjustments.".into());
    notes
}
