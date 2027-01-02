//! Net run rate of one cricket team, for a match and over a list of matches.
//!
//! Rules: ICC playing conditions 16.10.2, and Wikipedia, "Net run rate": all runs scored ÷ all overs
//! faced − all runs conceded ÷ all overs bowled. A side that is all out counts as having faced its
//! full overs. Everything is calculated in balls with whole numbers; only the display is rounded.
mod read;
#[cfg(test)]
mod tests;

pub use read::Innings;
use read::{Entry, Input};

pub const MAX_MATCHES: usize = 100;
pub const MAX_CHARS: usize = 10_000;
pub const MAX_LINE: usize = 200;
pub const MAX_LABEL: usize = 40;
pub const MAX_OVERS: u32 = 65;
pub const MAX_RUNS: u32 = 999;
/// For a line with totals
pub const MAX_TOTAL_RUNS: u32 = 99_999;
pub const MAX_TOTAL_OVERS: u32 = 10_000;

#[derive(Debug, PartialEq, Eq)]
pub enum Problem {
    /// Nothing wrong yet: something still has to be filled in.
    Missing(String),
    Invalid(String),
}

impl Problem {
    pub fn message(self) -> String {
        match self {
            Problem::Missing(m) | Problem::Invalid(m) => m,
        }
    }
}

/// Runs and the balls that they count over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sum {
    pub runs: u32,
    pub balls: u32,
}

impl Sum {
    /// Runs per over, in thousandths.
    pub fn rate(self) -> i128 {
        round(i128::from(self.runs) * 6000, i128::from(self.balls))
    }

    fn add(&mut self, other: Sum) {
        self.runs += other.runs;
        self.balls += other.balls;
    }
}

#[derive(Debug)]
pub struct Match {
    pub name: String,
    pub innings: [Innings; 2],
    /// Your team, then the opponent
    pub counted: [Sum; 2],
}

#[derive(Debug)]
pub struct Answer {
    pub matches: Vec<Match>,
    pub total: [Sum; 2],
    pub left_out: usize,
    pub notes: Vec<String>,
}

/// n ÷ d, where halves go away from zero.
fn round(n: i128, d: i128) -> i128 {
    let size = (2 * n.abs() + d) / (2 * d);
    if n < 0 { -size } else { size }
}

/// The exact difference of the two rates as a fraction.
fn difference([a, b]: [Sum; 2]) -> (i128, i128) {
    let n = |x: Sum, y: Sum| i128::from(x.runs) * 6 * i128::from(y.balls);
    (n(a, b) - n(b, a), i128::from(a.balls) * i128::from(b.balls))
}

/// Net run rate in thousandths.
pub fn nrr(sums: [Sum; 2]) -> i128 {
    let (n, d) = difference(sums);
    round(n * 1000, d)
}

/// 5740 as "5.740"
pub fn decimals(thousandths: i128) -> String {
    let sign = if thousandths < 0 { "-" } else { "" };
    format!("{sign}{}.{:03}", thousandths.abs() / 1000, thousandths.abs() % 1000)
}

/// With a plus sign, as in league tables
pub fn signed(thousandths: i128) -> String {
    let plus = if thousandths > 0 { "+" } else { "" };
    format!("{plus}{}", decimals(thousandths))
}

/// 284 balls as "47.2"
pub fn overs(balls: u32) -> String {
    match balls % 6 {
        0 => (balls / 6).to_string(),
        rest => format!("{}.{rest}", balls / 6),
    }
}

pub fn score(i: &Innings) -> String {
    match (i.wickets, i.all_out) {
        (_, Some(true)) => format!("{} all out", i.runs),
        (Some(w), _) => format!("{}/{w}", i.runs),
        (None, Some(false)) => format!("{} not all out", i.runs),
        (None, None) => i.runs.to_string(),
    }
}

fn faced(i: &Innings) -> String {
    match i.balls {
        Some(b) => format!("{} in {}", score(i), overs(b)),
        None => score(i),
    }
}

/// `per_innings` is not finite or 0 if the field is empty.
pub fn calculate(matches: &str, per_innings: f64) -> Result<Answer, Problem> {
    let input = read::read(matches)?;
    if let Input::Totals(sides) = input {
        return totals(sides);
    }
    if !per_innings.is_finite() || per_innings == 0.0 {
        return Err(Problem::Missing("Enter the overs per innings: 20 for a T20, 50 for a one-day international. A side that was all out counts as having faced all of them.".into()));
    }
    if per_innings.fract() != 0.0 || !(1.0..=f64::from(MAX_OVERS)).contains(&per_innings) {
        return Err(Problem::Invalid(format!("The overs per innings must be a whole number from 1 to {MAX_OVERS}, such as 20 or 50. The Hundred (100 balls) is not supported.")));
    }
    let per_innings = per_innings as u32 * 6;
    let Input::Matches { list, left_out } = input else { unreachable!() };
    let (mut matches, mut notes, mut total) = (Vec::new(), Notes::default(), [Sum::default(); 2]);
    for entry in list {
        let quota = quota(&entry, per_innings).map_err(|m| Problem::Invalid(format!("{}: {m}", entry.name)))?;
        let counted = entry.sides.each_ref().map(|s| Sum { runs: s.runs, balls: if s.all_out == Some(true) { quota } else { s.balls.unwrap_or(quota) } });
        notes.look_at(&entry, quota, per_innings);
        total[0].add(counted[0]);
        total[1].add(counted[1]);
        matches.push(Match { name: entry.name, innings: entry.sides, counted });
    }
    notes.same(&matches);
    let mut notes = notes.sentences();
    if left_out > 0 {
        notes.push(format!("{left_out} {} without a result left out.", if left_out == 1 { "match" } else { "matches" }));
    }
    notes.extend(display_notes(total));
    Ok(Answer { matches, total, left_out, notes })
}

fn totals(sides: [Innings; 2]) -> Result<Answer, Problem> {
    for s in &sides {
        if s.runs > MAX_TOTAL_RUNS || s.balls.unwrap_or(0) > MAX_TOTAL_OVERS * 6 {
            return Err(Problem::Invalid(format!("Totals can have at most {MAX_TOTAL_RUNS} runs and {MAX_TOTAL_OVERS} overs.")));
        }
    }
    let total = sides.each_ref().map(|s| Sum { runs: s.runs, balls: s.balls.unwrap_or(0) });
    let mut notes = vec!["The totals were used as entered. An innings in which the side was all out must already be in them with its full overs.".to_string()];
    notes.extend(half_overs(sides.iter()));
    notes.extend(display_notes(total));
    Ok(Answer { matches: Vec::new(), total, left_out: 0, notes })
}

/// The balls a side of this match, after checking both innings against them.
fn quota(entry: &Entry, per_innings: u32) -> Result<u32, String> {
    let given = match entry.sides.each_ref().map(|s| s.quota) {
        [Some(a), Some(b)] if a != b => {
            return Err(format!("the sides have different overs, {} and {}. For the net run rate both count over the overs of the side that batted second. Enter for the side that batted first the revised target minus 1 and those overs, such as \"149 in 44/44\".", overs(a), overs(b)));
        }
        [a, b] => a.or(b),
    };
    let quota = given.unwrap_or(per_innings);
    if quota > per_innings {
        return Err(format!("{} overs a side is more than the {} overs per innings.", overs(quota), overs(per_innings)));
    }
    let [a, b] = &entry.sides;
    for (s, other) in [(a, b), (b, a)] {
        if s.runs > MAX_RUNS {
            return Err(format!("{} runs in one innings is more than {MAX_RUNS}. For the sum of several matches use one line that starts with \"Total:\".", s.runs));
        }
        if let Some(b) = s.balls.filter(|b| *b > quota) {
            let help = if given.is_some() {
                "In a shortened match, enter for the side that batted first the revised target minus 1 and the revised overs."
            } else {
                "Check the overs per innings, and the order: runs first, then overs."
            };
            return Err(format!("{} overs is more than the {} overs a side. {help}", overs(b), overs(quota)));
        }
        // An innings ends when the side is all out, has used its overs or has passed the other score,
        // which the last ball can do by 6 runs at most. One that does not say which is refused.
        let short = s.balls.is_some_and(|b| b < quota);
        let problem = match s.all_out {
            None if short => "it does not say whether the side was all out",
            Some(false) if short && !(other.runs + 1..=other.runs + 6).contains(&s.runs) => "the side was not all out and did not pass the other score by 1 to 6 runs, so the innings was not finished",
            _ => continue,
        };
        return Err(format!("\"{}\" is short of the {} overs a side, and {problem}. Write the wickets, \"all out\" or \"not all out\", such as \"287/6 in 50, 243 all out in 47.2\". If rain shortened the match, put the overs a side after a slash, such as \"149 in 44/44, 150/4 in 26.2/44\".", faced(s), overs(quota)));
    }
    Ok(quota)
}

/// 47.5 is the one value that many people read as a decimal.
fn half_overs<'a>(sides: impl Iterator<Item = &'a Innings>) -> Option<String> {
    let b = sides.filter_map(|s| s.balls).find(|b| b % 6 == 5)?;
    let o = b / 6;
    Some(format!("{o}.5 overs was read as {o} overs and 5 balls. If you mean {o} and a half overs, write {o}.3."))
}

fn display_notes(total: [Sum; 2]) -> Vec<String> {
    let mut notes = Vec::new();
    let (exact, _) = difference(total);
    let shown = nrr(total);
    if shown == 0 && exact != 0 {
        notes.push(format!("The net run rate is not exactly zero: it is slightly {}.", if exact > 0 { "above" } else { "below" }));
    } else if shown != total[0].rate() - total[1].rate() {
        notes.push("The net run rate comes from the exact run rates, so its last digit differs from the difference of the rounded ones.".into());
    }
    notes
}

/// Remarks that are collected over all matches, so that each is given once.
#[derive(Default)]
struct Notes {
    chases: Vec<String>,
    shortened: Vec<String>,
    same: Vec<String>,
    half: Option<String>,
}

impl Notes {
    fn look_at(&mut self, entry: &Entry, quota: u32, per_innings: u32) {
        // quota() lets a short innings that was not all out pass only as a chase. If the line gives the
        // overs a side, it cannot be an innings that rain cut short.
        if let Some(s) = entry.sides.iter().find(|s| s.all_out == Some(false) && s.balls.is_some_and(|b| b < quota)) {
            if entry.sides.iter().all(|s| s.quota.is_none()) {
                self.chases.push(format!("{} ({})", entry.name, faced(s)));
            }
        }
        if quota < per_innings {
            self.shortened.push(format!("{} ({} overs a side)", entry.name, overs(quota)));
        }
        if self.half.is_none() {
            self.half = half_overs(entry.sides.iter());
        }
    }

    fn same(&mut self, matches: &[Match]) {
        for (i, m) in matches.iter().enumerate() {
            if let Some(first) = matches[..i].iter().find(|f| f.innings == m.innings) {
                self.same.push(format!("{} = {}", m.name, first.name));
            }
        }
    }

    fn sentences(self) -> Vec<String> {
        let mut out = Vec::new();
        if !self.chases.is_empty() {
            out.push(format!(
                "Taken as a chase that reached its target, which counts over the overs faced: {}. If rain shortened the match, add the overs a side after a slash, such as \"149 in 44/44\".",
                list(&self.chases)
            ));
        }
        if !self.shortened.is_empty() {
            out.push(format!(
                "Shortened: {}. If the target was revised, the side that batted first must be entered with the revised target minus 1 and the revised overs, not with its own score. This tool does not calculate DLS targets.",
                list(&self.shortened)
            ));
        }
        if !self.same.is_empty() {
            out.push(format!("The same scores and overs were entered twice, and both count: {}.", list(&self.same)));
        }
        out.extend(self.half);
        out
    }
}

/// The first five, and how many more.
fn list(items: &[String]) -> String {
    let shown = items.iter().take(5).cloned().collect::<Vec<_>>().join("; ");
    if items.len() > 5 { format!("{shown}; and {} more", items.len() - 5) } else { shown }
}

impl Answer {
    pub fn headline(&self) -> String {
        let of = match self.matches.len() {
            0 => " (from totals)".to_string(),
            1 => String::new(),
            n => format!(" ({n} matches)"),
        };
        format!("Net run rate{of}: {}", signed(nrr(self.total)))
    }

    pub fn report(&self) -> String {
        let mut out = vec![self.headline(), String::new()];
        let line = |who: &str, s: Sum| format!("{who}{} runs in {} = {}", s.runs, overs(s.balls), decimals(s.rate()));
        out.push(line("Your team  ", self.total[0]));
        out.push(line("Opponents  ", self.total[1]));
        for m in &self.matches {
            out.push(String::new());
            out.push(format!("{}: {}", m.name, signed(nrr(m.counted))));
            for (who, i, c) in [("Your team", &m.innings[0], m.counted[0]), ("Opponent ", &m.innings[1], m.counted[1])] {
                let counts = if i.all_out == Some(true) && i.balls != Some(c.balls) { format!(", counts as {}", overs(c.balls)) } else { String::new() };
                out.push(format!("  {who}  {}{counts} = {}", faced(i), decimals(c.rate())));
            }
        }
        if !self.notes.is_empty() {
            out.push(String::new());
            out.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        out.join("\n")
    }
}
