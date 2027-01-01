//! A1C and estimated average glucose. Pure logic, no wafer deps.
//!
//! Sources:
//! - ADAG study: Nathan DM et al., Diabetes Care 2008;31:1473-1478 (PMC2742903), table 2:
//!   eAG mg/dL = 28.7 x A1C - 46.7 and eAG mmol/L = 1.5944 x A1C - 2.594.
//! - NGSP/IFCC master equation (ngsp.org/ifccngsp.asp): NGSP = 0.09148 x IFCC + 2.152 and
//!   IFCC = 10.93 x NGSP - 23.50.
use serde::Serialize;

mod read;
#[cfg(test)]
mod tests;

pub use read::MAX_CHARS;

/// Molar mass of glucose, 180.16 g/mol, divided by 10: mg/dL for 1 mmol/L.
const MG_PER_DL: f64 = 18.016;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Unit {
    Percent,
    MmolPerMol,
    MgPerDl,
    MmolPerL,
    GPerL,
}

impl Unit {
    pub const ALL: [Unit; 5] = [Unit::Percent, Unit::MmolPerMol, Unit::MgPerDl, Unit::MmolPerL, Unit::GPerL];

    /// About 3 to 20% A1C in every unit.
    pub fn limits(self) -> (f64, f64) {
        match self {
            Unit::Percent => (3.0, 20.0),
            Unit::MmolPerMol => (10.0, 195.0),
            Unit::MgPerDl => (40.0, 525.0),
            Unit::MmolPerL => (2.2, 29.0),
            Unit::GPerL => (0.4, 5.25),
        }
    }

    fn is_a1c(self) -> bool {
        matches!(self, Unit::Percent | Unit::MmolPerMol)
    }

    fn quantity(self) -> &'static str {
        if self.is_a1c() { "A1C" } else { "average glucose" }
    }

    pub fn with(self, number: impl std::fmt::Display) -> String {
        match self {
            Unit::Percent => format!("{number}%"),
            Unit::MmolPerMol => format!("{number} mmol/mol"),
            Unit::MgPerDl => format!("{number} mg/dL"),
            Unit::MmolPerL => format!("{number} mmol/L"),
            Unit::GPerL => format!("{number} g/L"),
        }
    }

    /// A1C in percent (NGSP).
    fn percent(self, v: f64) -> f64 {
        match self {
            Unit::Percent => v,
            Unit::MmolPerMol => 0.09148 * v + 2.152,
            Unit::MgPerDl => (v + 46.7) / 28.7,
            Unit::MmolPerL => (v + 2.594) / 1.5944,
            Unit::GPerL => (v * 100.0 + 46.7) / 28.7,
        }
    }

    fn accepts(self, v: f64) -> bool {
        let (low, high) = self.limits();
        (low..=high).contains(&v)
    }
}

/// Table 2 of the study, for A1C 5 to 12%: 95% prediction limits in mg/dL and in mmol/L.
const RANGES: [[f64; 4]; 8] = [
    [76.0, 120.0, 4.2, 6.7],
    [100.0, 152.0, 5.5, 8.5],
    [123.0, 185.0, 6.8, 10.3],
    [147.0, 217.0, 8.1, 12.1],
    [170.0, 249.0, 9.4, 13.9],
    [193.0, 282.0, 10.7, 15.7],
    [217.0, 314.0, 12.0, 17.5],
    [240.0, 347.0, 13.3, 19.3],
];
const FIRST: f64 = 5.0;
const LAST: f64 = 12.0;

#[derive(Serialize, Debug)]
pub struct Range {
    pub mg_per_dl: [f64; 2],
    pub mmol_per_l: [f64; 2],
}

/// Between two rows of the table: a straight line.
fn range(percent: f64) -> Range {
    let position = percent.clamp(FIRST, LAST) - FIRST;
    let row = (position as usize).min(RANGES.len() - 2);
    let part = position - row as f64;
    let at = |column: usize, digits| round(RANGES[row][column] + part * (RANGES[row + 1][column] - RANGES[row][column]), digits);
    Range { mg_per_dl: [at(0, 0), at(1, 0)], mmol_per_l: [at(2, 1), at(3, 1)] }
}

#[derive(Serialize, Debug)]
pub struct Conversion {
    pub summary: String,
    pub input: String,
    /// Which of the two was estimated from the other.
    pub estimated: &'static str,
    pub a1c_percent: f64,
    pub a1c_mmol_per_mol: f64,
    pub average_glucose_mg_per_dl: f64,
    pub average_glucose_mmol_per_l: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range_95_percent: Option<Range>,
    pub caveat: &'static str,
    pub notes: Vec<String>,
    #[serde(skip)]
    rows: Vec<(&'static str, String)>,
}

const FROM_A1C: &str = "This is an estimated average over about 3 months. It is not a fasting value or a single reading, and not a diagnosis.";
const FROM_GLUCOSE: &str = "This is only valid if the glucose value is an average over about 3 months. A fasting value or a single reading cannot be converted to A1C. It is an estimate, not a lab result or a diagnosis: in the study, 9 of 10 people had an average within 15% of the one calculated from their A1C.";

/// Halves go up, also when floating point puts them a hair below, as in 13.35.
fn round(v: f64, digits: i32) -> f64 {
    let scale = 10f64.powi(digits);
    (v * scale + 1e-7).round() / scale
}

fn show(v: f64, digits: usize) -> String {
    format!("{:.digits$}", round(v, digits as i32))
}

/// The units in which `v` is possible, for messages.
fn readings(v: f64, except: Option<Unit>, fits: impl Fn(Unit) -> bool) -> String {
    let mut found: Vec<Unit> = Unit::ALL.into_iter().filter(|u| Some(*u) != except && u.accepts(v) && fits(*u)).collect();
    if found.len() > 1 {
        found.retain(|u| *u != Unit::GPerL);
    }
    let found: Vec<String> = found.iter().map(|u| format!("{} ({})", u.with(v), u.quantity())).collect();
    match found.split_last() {
        Some((last, before)) if !before.is_empty() => format!("{} or {last}", before.join(", ")),
        Some((last, _)) => last.clone(),
        // An A1C of 0.07 is 7%.
        None if except.is_none_or(|u| u == Unit::Percent) && (0.03..=0.2).contains(&v) => format!("{}% (A1C)", round(v * 100.0, 6)),
        None => String::new(),
    }
}

pub fn convert(value: &str) -> Result<Conversion, String> {
    let mut notes = Vec::new();
    let (v, unit) = read::read(value, &mut notes)?;
    let Some(unit) = unit else {
        let found = readings(v, None, |_| true);
        return Err(if found.is_empty() {
            format!("Which unit does {v} have? Write it with the number: {}.", read::EXAMPLES)
        } else {
            format!("Which unit does {v} have? Write it with the number: {found}.")
        });
    };
    let input = unit.with(v);
    if !unit.accepts(v) {
        let (low, high) = unit.limits();
        let found = readings(v, Some(unit), |_| true);
        let hint = if found.is_empty() { String::new() } else { format!(" Did you mean {found}?") };
        return Err(format!("{input} is outside the limits: {} must be from {low} to {}.{hint}", if unit.is_a1c() { "an A1C" } else { "an average glucose" }, unit.with(high)));
    }

    let percent = unit.percent(v);
    let ifcc = if unit == Unit::MmolPerMol { v } else { 10.93 * percent - 23.5 };
    let (mg, mmol) = match unit {
        Unit::MgPerDl => (v, v / MG_PER_DL),
        Unit::GPerL => (v * 100.0, v * 100.0 / MG_PER_DL),
        Unit::MmolPerL => (v * MG_PER_DL, v),
        Unit::Percent | Unit::MmolPerMol => (28.7 * percent - 46.7, 1.5944 * percent - 2.594),
    };

    // 31 mmol/mol is 4.99%, which everybody calls 5.0%.
    let shown = round(percent, 1);
    if !(FIRST..=LAST).contains(&shown) {
        notes.push(format!("An A1C of {shown:.1}% is outside the study's published table, which covers 5 to 12%. The equation was extended to it, so the result is less reliable."));
    } else if shown > 10.0 {
        notes.push("Only 1.5% of the samples in the study were outside 4 to 10% A1C, so the result is less reliable here.".into());
    }
    // 13 to 15% is seen in untreated diabetes, so with a % it is no reason to doubt the unit.
    let usual = if unit == Unit::Percent { 15.0 } else { LAST };
    if !(4.1..=usual).contains(&shown) {
        let found = readings(v, Some(unit), |u| (FIRST..=LAST).contains(&u.percent(v)));
        if !found.is_empty() {
            notes.push(format!("{input} is very unusual. Did you mean {found}?"));
        }
    }

    let shown_a1c = format!("{shown:.1}% ({} mmol/mol)", show(ifcc, 0));
    let (summary, rows, range) = if unit.is_a1c() {
        let range = (FIRST..=LAST).contains(&shown).then(|| range(percent));
        let other = if unit == Unit::Percent { Unit::MmolPerMol.with(show(ifcc, 0)) } else { format!("{shown:.1}%") };
        let mut rows = vec![
            ("A1C in % (NGSP)", if unit == Unit::Percent { input.clone() } else { format!("{shown:.1}%") }),
            ("A1C in mmol/mol (IFCC)", if unit == Unit::Percent { other.clone() } else { input.clone() }),
            ("Estimated average glucose", format!("{} mg/dL = {} mmol/L", show(mg, 0), show(mmol, 1))),
        ];
        if let Some(r) = &range {
            rows.push(("95% of people with this A1C", format!("{} to {} mg/dL = {:.1} to {:.1} mmol/L", r.mg_per_dl[0], r.mg_per_dl[1], r.mmol_per_l[0], r.mmol_per_l[1])));
        }
        (format!("An A1C of {input} ({other}) means an estimated average glucose of {} mg/dL ({} mmol/L).", show(mg, 0), show(mmol, 1)), rows, range)
    } else {
        // Converting the unit is exact, so one more digit than for an estimate.
        let (mg, mmol) = (format!("{} mg/dL", round(mg, 1)), format!("{} mmol/L", round(mmol, 2)));
        let other = if unit == Unit::MmolPerL { &mg } else { &mmol };
        let both = match unit {
            Unit::GPerL => format!("{input} = {mg} = {mmol}"),
            _ => format!("{input} = {other}"),
        };
        let rows = vec![("Average glucose", both), ("Estimated A1C (NGSP)", format!("{shown:.1}%")), ("Estimated A1C (IFCC)", Unit::MmolPerMol.with(show(ifcc, 0)))];
        (format!("An average glucose of {input} ({other}) means an estimated A1C of {shown_a1c}."), rows, None)
    };

    Ok(Conversion {
        summary,
        input,
        estimated: if unit.is_a1c() { "average glucose" } else { "A1C" },
        a1c_percent: round(percent, 3),
        a1c_mmol_per_mol: round(ifcc, 3),
        average_glucose_mg_per_dl: round(mg, 3),
        average_glucose_mmol_per_l: round(mmol, 3),
        range_95_percent: range,
        caveat: if unit.is_a1c() { FROM_A1C } else { FROM_GLUCOSE },
        notes,
        rows,
    })
}

impl Conversion {
    /// The result for people.
    pub fn report(&self) -> String {
        let width = self.rows.iter().map(|(label, _)| label.chars().count()).max().unwrap_or(0).min(80);
        let mut out = format!("{}\n\n", self.summary);
        for (label, text) in &self.rows {
            out += &format!("{label:<width$}  {text}\n");
        }
        if !self.notes.is_empty() {
            out += "\nPlease check:\n";
            for note in &self.notes {
                out += &format!("- {note}\n");
            }
        }
        out + &format!("\n{}\n\nEquation: ADAG study (Nathan et al., Diabetes Care 2008).", self.caveat)
    }
}
