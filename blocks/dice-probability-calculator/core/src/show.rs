//! Numbers and the text report.
use crate::{Solution, Term};
use num_bigint::BigUint;
use num_traits::ToPrimitive;
use std::fmt::Write;

/// Up to this many outcomes, the ways are listed: every f64 and JSON number is exact.
const MAX_WAYS: u64 = 1 << 53;
const BAR: f64 = 30.0;

pub(crate) fn ratio(a: &BigUint, b: &BigUint) -> f64 {
    // An f64 ends at 2^1024.
    let extra = b.bits().saturating_sub(1000);
    float(&(a >> extra)) / float(&(b >> extra))
}

fn float(n: &BigUint) -> f64 {
    n.to_f64().unwrap_or(f64::INFINITY)
}

/// Four decimals, but never 0% or 100% for what is only close to it.
pub(crate) fn percent(part: &BigUint, all: &BigUint) -> String {
    let p = ratio(part, all) * 100.0;
    if *part == BigUint::ZERO {
        "0%".into()
    } else if part == all {
        "100%".into()
    } else if p >= 99.99995 {
        ">99.9999%".into()
    } else if p < 0.001 {
        format!("{p:.3e}%")
    } else {
        format!("{p:.4}%")
    }
}

/// Up to four decimals, without zeros at the end.
fn decimal(x: f64) -> String {
    let s = format!("{x:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

pub(crate) fn roll(terms: &[Term]) -> String {
    let mut out = String::new();
    for t in terms {
        out += match (out.is_empty(), t.factor < 0) {
            (true, false) => "",
            (true, true) => "-",
            (false, false) => " + ",
            (false, true) => " - ",
        };
        let factor = t.factor.unsigned_abs();
        let Some(d) = t.dice else {
            let _ = write!(out, "{factor}");
            continue;
        };
        let name = format!("{}d{}", d.count, if d.fudge { "F".into() } else { d.faces.to_string() });
        let _ = match (d.drop_low, d.drop_high) {
            (0, 0) => write!(out, "{name}"),
            (_, 0) => write!(out, "[highest {} of {name}]", d.kept()),
            (0, _) => write!(out, "[lowest {} of {name}]", d.kept()),
            (l, h) => write!(out, "[{name} without the lowest {l} and the highest {h}]"),
        };
        if factor != 1 {
            let _ = write!(out, " * {factor}");
        }
    }
    out
}

impl Solution {
    pub fn standard_deviation(&self) -> f64 {
        self.variance.sqrt()
    }

    pub fn percent(&self, part: &BigUint) -> f64 {
        ratio(part, &self.outcomes) * 100.0
    }

    /// The ways as a number, if there are few enough outcomes for exact numbers.
    pub fn ways(&self, part: &BigUint) -> Option<u64> {
        if self.outcomes > BigUint::from(MAX_WAYS) {
            return None;
        }
        u64::try_from(part).ok()
    }

    pub fn report(&self) -> String {
        let mut out = format!(
            "Roll: {}\nAverage: {}\nStandard deviation: {} (variance {})\nLowest and highest total: {} and {}\nMedian: {}\nMost likely: {} ({} {})\nEqually likely outcomes: {}\n",
            self.roll,
            decimal(self.average),
            decimal(self.standard_deviation()),
            decimal(self.variance),
            self.min,
            self.max,
            decimal(self.median),
            self.most_likely,
            percent(&self.most_likely_ways, &self.outcomes),
            if self.most_likely.contains(' ') { "each" } else { "chance" },
            self.outcomes,
        );
        if let Some(t) = &self.target {
            out.push('\n');
            for (name, part) in [
                ("At least", t.at_least.clone()),
                ("More than", &t.at_least - &t.exactly),
                ("Exactly", t.exactly.clone()),
                ("At most", t.at_most.clone()),
                ("Less than", &t.at_most - &t.exactly),
            ] {
                let ways = self.ways(&part).map(|w| format!(" ({w} of {})", self.outcomes)).unwrap_or_default();
                let _ = writeln!(out, "{name} {}: {}{ways}", t.total, percent(&part, &self.outcomes));
            }
        }
        for note in &self.notes {
            let _ = write!(out, "\nNote: {note}\n");
        }
        out.push('\n');
        out += &self.table();
        out
    }

    fn table(&self) -> String {
        let with_ways = self.ways(&self.outcomes).is_some();
        let mut lines = vec![["Total", "Ways", "Exactly", "At least", "At most"].map(String::from)];
        lines.extend(self.rows.iter().map(|r| {
            let p = |part| percent(part, &self.outcomes);
            [r.total.to_string(), r.ways.to_string(), p(&r.ways), p(&r.at_least), p(&r.at_most)]
        }));
        let widths: Vec<usize> = (0..5).map(|i| lines.iter().map(|l| l[i].len()).max().unwrap_or(0).min(80)).collect();
        let mut out = String::new();
        for (i, line) in lines.iter().enumerate() {
            for (column, cell) in line.iter().enumerate().filter(|(column, _)| *column != 1 || with_ways) {
                let _ = write!(out, "{}{cell:>w$}", if column == 0 { "" } else { "  " }, w = widths[column]);
            }
            if let Some(r) = i.checked_sub(1).map(|i| &self.rows[i]) {
                let bar = "█".repeat((ratio(&r.ways, &self.most_likely_ways) * BAR).round() as usize);
                if !bar.is_empty() {
                    let _ = write!(out, "  {bar}");
                }
            }
            out.push('\n');
        }
        out.pop();
        out
    }
}
