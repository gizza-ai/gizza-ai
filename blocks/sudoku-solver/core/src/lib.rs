//! Solves 9x9 Sudoku, checks that the solution is the only one, and explains
//! the steps. Pure Rust, no I/O.

mod logic;
mod parse;
mod search;
#[cfg(test)]
mod tests;

pub use logic::Technique;
pub use parse::{parse, MAX_CHARS};
pub use search::Grid;

use logic::{cell_name, unit_name, Logic};
use search::{solutions, MAX_NODES, UNITS};

/// Solutions are counted up to this number.
pub const MAX_SOLUTIONS: usize = 100;
/// Fewest clues with which a puzzle can have one solution (McGuire, Tugemann
/// and Civario, 2012, arXiv:1201.0749).
pub const MIN_CLUES: usize = 17;

pub enum Outcome {
    One { solution: Grid, logic: Logic },
    /// `at_least`: counting stopped early, so there can be more than `count`.
    Many { count: usize, at_least: bool, examples: [Grid; 2] },
}

pub struct Report {
    pub puzzle: Grid,
    pub outcome: Outcome,
}

pub struct Hint {
    /// Zero or more eliminations, then the step that fills the cell.
    pub steps: Vec<String>,
    pub row: usize,
    pub column: usize,
    pub digit: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Show {
    Solution,
    Steps,
    Hint,
}

impl Show {
    pub fn parse(s: &str) -> Result<Show, String> {
        match s.trim() {
            "" | "solution" => Ok(Show::Solution),
            "steps" => Ok(Show::Steps),
            "hint" => Ok(Show::Hint),
            _ => Err("show must be solution, steps or hint.".into()),
        }
    }
}

/// Digits that appear twice in a row, column or box.
fn clashes(grid: &Grid) -> Vec<String> {
    let mut found = Vec::new();
    for (u, unit) in UNITS.iter().enumerate() {
        for d in 1..=9 {
            let cells: Vec<String> = unit.iter().filter(|&&c| grid[c] == d).map(|&c| cell_name(c)).collect();
            if cells.len() > 1 {
                found.push(format!("{d} is in {} {} times ({})", unit_name(u), cells.len(), cells.join(", ")));
            }
        }
    }
    found
}

/// Clues whose removal alone would leave exactly one solution.
fn suspects(grid: &Grid) -> Vec<String> {
    let mut nodes = MAX_NODES;
    let mut found = Vec::new();
    for cell in (0..81).filter(|&c| grid[c] > 0) {
        let mut without = *grid;
        without[cell] = 0;
        match solutions(&without, 2, &mut nodes) {
            Ok((s, _)) if s.len() == 1 => found.push(format!("{} at {}", grid[cell], cell_name(cell))),
            Ok(_) => {}
            Err(_) => return Vec::new(),
        }
    }
    found
}

pub fn solve(input: &str) -> Result<Report, String> {
    let puzzle = parse(input)?;
    const NOTE: &str = "(r1c2 means row 1, column 2.)";

    let clashes = clashes(&puzzle);
    if !clashes.is_empty() {
        let more = if clashes.len() > 5 { format!("; and {} more", clashes.len() - 5) } else { String::new() };
        return Err(format!(
            "The clues break the rules: {}{more}. Correct these cells and try again. {NOTE}",
            clashes[..clashes.len().min(5)].join("; ")
        ));
    }

    let too_hard = |_| "The search was stopped because this grid takes too long to decide. Check the clues, or add any digits you already know.".to_string();
    let (mut found, at_least) = solutions(&puzzle, MAX_SOLUTIONS, &mut { MAX_NODES }).map_err(too_hard)?;
    let outcome = match found.len() {
        0 => {
            let suspects = suspects(&puzzle);
            let advice = match suspects.len() {
                0 => "Compare every digit with the original; more than one may be wrong.".to_string(),
                1..=6 => format!("Check these first, because leaving out any one of them gives exactly one solution: {}. {NOTE}", suspects.join(", ")),
                _ => "Usually one digit was copied or filled in wrongly. Compare every digit with the original.".to_string(),
            };
            return Err(format!("This Sudoku has no solution, although no digit is repeated in a row, column or box. {advice}"));
        }
        1 => Outcome::One { solution: found.remove(0), logic: logic::explain(&puzzle) },
        count => Outcome::Many { count, at_least, examples: [found[0], found[1]] },
    };
    Ok(Report { puzzle, outcome })
}

/// 81 characters, row by row.
pub fn one_line(grid: &Grid) -> String {
    grid.iter().map(|&d| char::from(b'0' + d)).collect()
}

/// Nine lines with the boxes marked.
pub fn boxed(grid: &Grid) -> String {
    let mut out = String::new();
    for (r, row) in grid.chunks(9).enumerate() {
        if r > 0 {
            out.push('\n');
        }
        if r == 3 || r == 6 {
            out.push_str("------+-------+------\n");
        }
        let boxes: Vec<String> = row
            .chunks(3)
            .map(|b| b.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(" "))
            .collect();
        out.push_str(&boxes.join(" | "));
    }
    out
}

impl Report {
    pub fn clues(&self) -> usize {
        self.puzzle.iter().filter(|&&d| d > 0).count()
    }

    /// The hardest technique used, or "search" if the techniques were not enough.
    /// `None` without a single solution, or if nothing was left to fill in.
    pub fn hardest(&self) -> Option<&'static str> {
        match &self.outcome {
            Outcome::One { logic, .. } if logic.grid.contains(&0) => Some("search"),
            Outcome::One { logic, .. } => logic.steps.iter().map(|s| s.technique).max().map(Technique::name),
            Outcome::Many { .. } => None,
        }
    }

    pub fn message(&self) -> String {
        let clues = self.clues();
        match &self.outcome {
            Outcome::One { .. } if clues == 81 => "This grid is already complete and correct.".into(),
            Outcome::One { .. } => "Solved. This puzzle has exactly one solution.".into(),
            Outcome::Many { count, at_least, .. } => {
                let count = if *at_least { format!("at least {count}") } else { count.to_string() };
                let why = if clues < MIN_CLUES {
                    format!("It has {clues} clue{}, and a puzzle needs at least {MIN_CLUES} to have one solution.", if clues == 1 { "" } else { "s" })
                } else {
                    "Probably a clue is missing, or the puzzle has extra rules (diagonals, cages) that this tool does not know.".into()
                };
                format!("No single answer: this grid has {count} solutions. {why}")
            }
        }
    }

    pub fn steps(&self) -> Vec<String> {
        let Outcome::One { logic, .. } = &self.outcome else { return Vec::new() };
        let mut steps: Vec<String> = logic.steps.iter().map(|s| s.text.clone()).collect();
        let open = logic.grid.iter().filter(|&&d| d == 0).count();
        if open > 0 {
            steps.push(format!(
                "None of the techniques up to X-Wing helps from here. The last {open} cells were found by search (trying digits and checking for contradictions)."
            ));
        }
        steps
    }

    /// The way to the next digit. `None` without a single solution, or if the
    /// grid is complete.
    pub fn hint(&self) -> Option<Hint> {
        let Outcome::One { solution, logic } = &self.outcome else { return None };
        let hint = |steps, cell: usize, digit| Hint { steps, row: cell / 9 + 1, column: cell % 9 + 1, digit };
        let mut steps = Vec::new();
        for step in &logic.steps {
            steps.push(step.text.clone());
            if let Some((cell, digit)) = step.place {
                return Some(hint(steps, cell, digit));
            }
        }
        let cell = (0..81).filter(|&c| logic.grid[c] == 0).min_by_key(|&c| logic.cand[c].count_ones())?;
        steps.push(format!(
            "{} = {}: found by search (trying digits and checking for contradictions), because none of the techniques up to X-Wing gives the next digit.",
            cell_name(cell),
            solution[cell]
        ));
        Some(hint(steps, cell, solution[cell]))
    }

    /// The text shown on the page.
    pub fn text(&self, show: Show) -> String {
        let numbered = |steps: &[String]| {
            steps.iter().enumerate().map(|(i, s)| format!("{}. {s}", i + 1)).collect::<Vec<_>>().join("\n")
        };
        const KEY: &str = "r1c2 means row 1, column 2. Boxes are numbered 1 to 9 from left to right, top to bottom.";
        let mut out = self.message();
        match &self.outcome {
            Outcome::Many { examples, .. } => {
                for (i, g) in examples.iter().enumerate() {
                    out += &format!("\n\nExample {}:\n{}", i + 1, boxed(g));
                }
            }
            Outcome::One { solution, .. } => {
                if show == Show::Hint {
                    return match self.hint() {
                        Some(h) => format!("This puzzle has exactly one solution. Next digit:\n\n{}\n\n{KEY}", numbered(&h.steps)),
                        None => out,
                    };
                }
                out += &format!("\n\n{}\n\nOne line: {}", boxed(solution), one_line(solution));
                if let Some(hardest) = self.hardest() {
                    out += &format!("\nClues: {}\nHardest technique needed: ", self.clues());
                    out += if hardest == "search" { "beyond X-Wing (solved by search)" } else { hardest };
                    if show == Show::Steps {
                        out += &format!("\n\nSteps\n{}\n\n{KEY}", numbered(&self.steps()));
                    }
                }
            }
        }
        out
    }
}

/// Grid of the page: the 81 cells as text, 0 for empty.
pub fn cells(input: &str) -> Result<String, String> {
    parse(input).map(|g| one_line(&g))
}
