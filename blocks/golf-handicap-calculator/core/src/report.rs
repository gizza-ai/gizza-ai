//! Numbers, steps and the text result.
use crate::{Outcome, Round};

fn minus(text: String) -> String {
    text.replace('-', "−")
}

/// Tenths as `-1.5`, with a typographic minus.
pub fn tenths(v: i64) -> String {
    format!("{}{}.{}", if v < 0 { "−" } else { "" }, v.abs() / 10, v.abs() % 10)
}

/// A Handicap Index as golfers write it: below zero with a plus.
pub fn index(v: i64) -> String {
    if v < 0 { format!("+{}", tenths(-v)) } else { tenths(v) }
}

/// A fraction of tenths with at most 4 decimals, and whether that is exact.
/// 4 decimals keep a value apart from a tie: the distance is at least 1/3100.
pub fn decimal(n: i64, d: i64) -> (String, bool) {
    let scaled = n * 1000;
    let v = crate::half_up(scaled, d);
    let text = format!("{}.{:04}", v.abs() / 10_000, v.abs() % 10_000);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    (format!("{}{text}", if v < 0 { "−" } else { "" }), scaled % d == 0)
}

fn equals(n: i64, d: i64) -> String {
    let (text, exact) = decimal(n, d);
    format!("{} {text}", if exact { "=" } else { "≈" })
}

pub fn rating(v: i64) -> String {
    tenths(v)
}

pub fn differential_step(r: &Round) -> String {
    let (n, d) = r.fraction();
    let pcc = match r.pcc {
        0 => String::new(),
        p if p < 0 => minus(format!(" − ({p})")),
        p => format!(" − {p}"),
    };
    format!("(113 ÷ {}) × ({} − {}{pcc}) {}", r.slope, r.score, rating(r.rating), equals(n, d))
}

pub fn index_steps(lowest: &[i64], adjustment: i64, rounded: i64, index: i64) -> Vec<String> {
    let n = lowest.len() as i64;
    let sum: i64 = lowest.iter().sum();
    let list = lowest.iter().map(|v| tenths(*v)).collect::<Vec<_>>();
    let mut steps = Vec::new();
    if n == 1 {
        steps.push(format!("Lowest differential: {}", list[0]));
    } else {
        steps.push(format!("Average of the lowest {n}: ({}) ÷ {n} {}", list.join(" + ").replace("+ −", "− "), equals(sum, n)));
    }
    if adjustment != 0 {
        let strokes = -adjustment;
        steps.push(format!("Adjustment for few rounds: {} − {strokes}.0 {}", decimal(sum, n).0, equals(sum + 10 * adjustment * n, n)));
    }
    steps.push(format!("Nearest tenth: {}", tenths(rounded)));
    if index < rounded {
        steps.push("The highest Handicap Index is 54.0 (Rule 5.3).".into());
    }
    steps
}

impl Outcome {
    /// Which rounds count, in words.
    pub fn basis(&self) -> Option<String> {
        self.index?;
        let adjustment = if self.adjustment == 0 { String::new() } else { format!(", minus {}.0", -self.adjustment) };
        let n = self.rows.len();
        Some(match self.lowest_used {
            1 => format!("The lowest of {n} differentials{adjustment}"),
            k => format!("The average of the lowest {k} of {n} differentials{adjustment}"),
        })
    }

    pub fn report(&self) -> String {
        let mut lines = vec![self.summary.clone()];
        lines.extend(self.basis());
        lines.push(String::new());
        lines.push(if self.index.is_some() { "Score differentials (* = counts)".into() } else { "Score differentials".into() });
        let mixed = self.rows.iter().any(|r| r.round.is_some());
        for row in &self.rows {
            let mark = if row.counts { "*" } else { " " };
            let line = format!("{:>3}. {:>5} {mark}  {}", row.number, tenths(row.differential), if mixed && row.round.is_none() { "ready" } else { &row.step });
            lines.push(line.trim_end().to_string());
        }
        lines.push(String::new());
        lines.push("Steps".into());
        lines.extend(self.steps.iter().map(|s| format!("- {s}")));
        lines.push(String::new());
        lines.push("Notes".into());
        lines.extend(self.notes.iter().map(|s| format!("- {s}")));
        lines.join("\n")
    }
}
