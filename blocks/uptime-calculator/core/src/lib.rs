//! uptime-calculator core: availability to allowed downtime and back, and the availability
//! of components in series or in parallel. Exact fractions; only the display is rounded.
mod read;
mod show;
#[cfg(test)]
mod tests;

use num_rational::BigRational;
use num_traits::{One, Zero};
use read::Period;
use show::{percent, seconds, span};

pub(crate) type Q = BigRational;

pub const MODES: [&str; 4] = ["availability-to-downtime", "downtime-to-availability", "series", "parallel"];
/// Longest `value`, in characters.
pub const MAX_CHARS: usize = 5000;
pub const MAX_SERIES: usize = 100;
/// Fewer than in series: every component adds up to 14 nines.
pub const MAX_PARALLEL: usize = 20;

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// `day`, `week`, `month`, `year`, or a length such as `90 days`.
    pub period: String,
    /// `24 hours`, `30 days`.
    pub length: String,
    pub downtime: String,
    pub downtime_seconds: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    /// The answer in one sentence.
    pub summary: String,
    /// Exact up to 12 decimals, otherwise rounded down.
    pub availability_percent: String,
    /// 100 minus the above.
    pub unavailability_percent: String,
    /// The downtime in the chosen period.
    pub chosen: Row,
    pub rows: Vec<Row>,
    /// The components of a series or parallel system, as percentages.
    pub components: Vec<String>,
    pub calculation: String,
    pub notes: Vec<String>,
}

impl Answer {
    pub fn report(&self) -> String {
        let mut out = format!("{}\n\nDowntime at this availability:\n", self.summary);
        for r in &self.rows {
            let name = if r.period == r.length { r.period.clone() } else { format!("{} ({})", r.period, r.length) };
            out += &format!("Per {name}: {}\n", r.downtime);
        }
        out += &format!("\nAvailability: {}%\nUnavailability: {}%\n", self.availability_percent, self.unavailability_percent);
        if !self.components.is_empty() {
            out += &format!("Components: {}\n", self.components.iter().map(|c| format!("{c}%")).collect::<Vec<_>>().join(", "));
        }
        out += &format!("Calculation: {}", self.calculation);
        if !self.notes.is_empty() {
            out += "\n\nNotes:";
            for n in &self.notes {
                out += &format!("\n- {n}");
            }
        }
        out
    }
}

/// Every argument as text; empty ones get their default (the first mode, month, 30 and 365).
pub fn calculate(mode: &str, value: &str, period: &str, month_days: &str, year_days: &str) -> Result<Answer, String> {
    let mode = match mode.trim() {
        "" => MODES[0],
        m => *MODES.iter().find(|k| **k == m).ok_or_else(|| {
            format!("mode: \"{}\" is not one of {}.", gizza_ai_number_text::shorten(m, 40), MODES.join(", "))
        })?,
    };
    let month = read::days("month_days", month_days, 30, 28, 31)?;
    let year = read::days("year_days", year_days, 365, 365, 366)?;
    let mut notes = Vec::new();
    let period = read::period(period, &month, &year, &mut notes)?;
    let length = period.seconds.clone();
    if value.chars().count() > MAX_CHARS {
        return Err(format!("value: the text is longer than {MAX_CHARS} characters."));
    }

    let hundred = Q::from_integer(100.into());
    let mut components = Vec::new();
    let mut given = None;
    let up = match mode {
        "downtime-to-availability" => {
            let down = read::downtime(value, &mut notes)?;
            if down > length {
                return Err(format!(
                    "value: a downtime of {} is longer than the period, {}. Choose a longer period.",
                    span(&down).0, period.phrase
                ));
            }
            given = Some(down.clone());
            Q::one() - down / &length
        }
        "availability-to-downtime" => {
            let mut list = read::availabilities(value, false, 1, &mut notes)?;
            if list.len() > 1 {
                return Err("value: there is more than one availability. Give one, such as 99.9%, or choose the mode series or parallel to combine them.".into());
            }
            list.remove(0)
        }
        _ => {
            let series = mode == "series";
            let list = read::availabilities(value, true, if series { MAX_SERIES } else { MAX_PARALLEL }, &mut notes)?;
            if list.len() < 2 {
                return Err(format!(
                    "value: {mode} needs at least two availabilities, and there is one ({}%). Separate them with a semicolon or a line break: 99.9%; 99.95%. Equal ones can be written as 2 x 99%.",
                    percent(&list[0]).0
                ));
            }
            components = list.iter().map(|a| percent(a).0).collect();
            if series {
                list.iter().fold(Q::one(), |p, a| p * a)
            } else {
                Q::one() - list.iter().fold(Q::one(), |p, a| p * (Q::one() - a))
            }
        }
    };

    let (shown, exact) = percent(&up);
    // From the shown value, so that the two always add up to 100.
    let unavailability = show::decimal(&(&hundred - read::exact(&shown)), 30).0;
    let share = Q::one() - &up;
    let mut times_exact = true;
    let mut row = |p: &Period| {
        let down = &share * &p.seconds;
        let (downtime, whole) = span(&down);
        times_exact &= whole;
        Row { period: p.name.clone(), length: p.length.clone(), downtime, downtime_seconds: show::number(&down) }
    };
    let chosen = row(&period);
    let mut periods = read::standard(&month, &year);
    if periods.iter().all(|p| p.seconds != period.seconds) {
        periods.insert(0, period.clone());
    }
    let rows: Vec<Row> = periods.iter().map(&mut row).collect();

    let rounded = if exact { "" } else { " (rounded down)" };
    let (length_s, _) = seconds(&length);
    let (summary, calculation) = match mode {
        "downtime-to-availability" => {
            let down = given.unwrap_or_else(Q::zero);
            (
                format!("{} of downtime in {} is {shown}% availability", span(&down).0, period.phrase),
                format!("100% − {} s ÷ {length_s} s = {shown}%{rounded}", seconds(&down).0),
            )
        }
        "availability-to-downtime" => {
            let (s, whole) = seconds(&(&share * &length));
            (
                format!("{shown}% availability allows {} of downtime in {}", chosen.downtime, period.phrase),
                format!("(100% − {shown}%) × {length_s} s = {s} s{}", if whole { "" } else { " (rounded down)" }),
            )
        }
        _ => {
            let n = components.len();
            let factors = |f: &dyn Fn(&String) -> String| components.iter().map(f).collect::<Vec<_>>().join(" × ");
            let calculation = if mode == "series" {
                notes.push("In series, all components must work. This assumes that they fail independently.".into());
                if n <= 6 { factors(&|c| format!("{c}%")) } else { format!("product of the {n} availabilities") }
            } else {
                notes.push("In parallel, one working component is enough. This assumes that they fail independently and that switching over takes no time; a shared cause of failure makes the real figure lower.".into());
                let down = |c: &String| format!("{}%", show::decimal(&(&hundred - read::exact(c)), 30).0);
                if n <= 6 { format!("100% − {}", factors(&down)) } else { format!("100% − product of the {n} unavailabilities") }
            };
            (
                format!("{n} components in {mode} have {shown}% availability: {} of downtime in {}", chosen.downtime, period.phrase),
                format!("{calculation} = {shown}%{rounded}"),
            )
        }
    };
    if !exact {
        notes.push("The availability is rounded down, so it never looks better than it is. The times are calculated from the exact value.".into());
    }
    if !times_exact {
        notes.push("Times with more decimals than shown are rounded down.".into());
    }
    Ok(Answer { summary, availability_percent: shown, unavailability_percent: unavailability, chosen, rows, components, calculation, notes })
}
