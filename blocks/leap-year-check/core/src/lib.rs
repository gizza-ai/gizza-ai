//! Tells which years are leap years, by which rule, and counts them in a range.
//!
//! Years are numbers with a year 0, as astronomers and ISO 8601 count: 0 is 1 BC, -4 is 5 BC.

mod parse;
#[cfg(test)]
mod tests;

use parse::{Form, What};
use serde::Serialize;

/// Years and ranges together.
pub const MAX_ITEMS: usize = 500;
pub const MAX_CHARS: usize = 20_000;
/// Both before and after year 0.
pub const MAX_YEAR: i64 = 99_999;
/// Leap years listed for all ranges together. They are all counted.
pub const MAX_LISTED: usize = 1_000;
/// Years or inputs named in a note.
const MAX_NAMED: usize = 10;

#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Calendar {
    Gregorian,
    Julian,
}

impl Calendar {
    fn is_leap(self, y: i64) -> bool {
        let every_4 = y.rem_euclid(4) == 0;
        match self {
            Calendar::Julian => every_4,
            Calendar::Gregorian => every_4 && (y.rem_euclid(100) != 0 || y.rem_euclid(400) == 0),
        }
    }
    /// Leap years from year 1 to y; below 0 for an earlier y. Only differences have a meaning.
    fn up_to(self, y: i64) -> i64 {
        match self {
            Calendar::Julian => y.div_euclid(4),
            Calendar::Gregorian => y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400),
        }
    }
    fn count(self, from: i64, to: i64) -> i64 {
        self.up_to(to) - self.up_to(from - 1)
    }
    /// The nearest leap year after y, at most 8 years away.
    fn next(self, y: i64) -> i64 {
        (y + 1..y + 8).find(|&n| self.is_leap(n)).unwrap_or(y + 8)
    }
    fn previous(self, y: i64) -> i64 {
        (y - 7..y).rev().find(|&n| self.is_leap(n)).unwrap_or(y - 8)
    }
    fn title(self) -> &'static str {
        match self {
            Calendar::Gregorian => "Gregorian",
            Calendar::Julian => "Julian",
        }
    }
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct YearResult {
    pub input: String,
    /// Astronomical numbering.
    pub year: i64,
    /// As people write it: 2024, AD 33, 44 BC.
    pub name: String,
    pub leap: bool,
    pub days: u32,
    /// not_divisible_by_4, divisible_by_4, divisible_by_100 or divisible_by_400.
    pub rule: &'static str,
    pub reason: String,
    pub previous_leap_year: i64,
    pub next_leap_year: i64,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct RangeResult {
    pub input: String,
    pub from: i64,
    pub to: i64,
    pub name: String,
    /// Both ends are included.
    pub years: i64,
    pub leap_count: i64,
    pub common_count: i64,
    pub days: i64,
    pub leap_years: Vec<i64>,
    /// Not all leap years are listed.
    pub truncated: bool,
    /// Divisible by 100 but not by 400, so not leap years in the Gregorian calendar.
    pub skipped_century_count: i64,
    pub previous_leap_year: i64,
    pub next_leap_year: i64,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Outcome {
    /// The answer in one or a few sentences.
    pub text: String,
    pub calendar: Calendar,
    pub years: Vec<YearResult>,
    pub ranges: Vec<RangeResult>,
    pub notes: Vec<String>,
}

/// 2024, AD 33, 44 BC.
pub(crate) fn name(y: i64) -> String {
    match y {
        ..=0 => format!("{} BC", 1 - y),
        1..=999 => format!("AD {y}"),
        _ => y.to_string(),
    }
}

fn count_of(n: i64, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// "a, b and c", at most MAX_NAMED of them.
fn named(list: &[String]) -> String {
    let more = list.len().saturating_sub(MAX_NAMED);
    match list {
        [] => String::new(),
        [one] => one.clone(),
        _ if more > 0 => format!("{} and {more} more", list[..MAX_NAMED].join(", ")),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

fn rule(calendar: Calendar, y: i64) -> (&'static str, String) {
    let number = y.to_string();
    // The rule works on the number with a year 0, which is not the number before BC.
    let lead = if y < 1 { format!("{} is year {y} when counted with a year 0, and {y}", name(y)) } else { number };
    if y.rem_euclid(4) != 0 {
        let rest = if y > 0 { format!(": 4 × {} = {}, remainder {}", y / 4, y - y % 4, y % 4) } else { String::new() };
        return ("not_divisible_by_4", format!("{lead} is not divisible by 4{rest}."));
    }
    if calendar == Calendar::Julian {
        return ("divisible_by_4", format!("{lead} is divisible by 4. The Julian calendar has no other rule."));
    }
    if y.rem_euclid(100) != 0 {
        return ("divisible_by_4", format!("{lead} is divisible by 4 and not by 100."));
    }
    if y.rem_euclid(400) != 0 {
        return ("divisible_by_100", format!("{lead} is divisible by 100 but not by 400. Such century years are not leap years, although they are divisible by 4."));
    }
    ("divisible_by_400", format!("{lead} is divisible by 400. Most years divisible by 100 are not leap years, but those divisible by 400 are."))
}

pub fn calculate(years: &str, calendar: &str) -> Result<Outcome, String> {
    let calendar = match calendar.trim() {
        "" | "gregorian" => Calendar::Gregorian,
        "julian" => Calendar::Julian,
        other => return Err(format!("calendar must be gregorian or julian, not \"{}\".", other.chars().take(40).collect::<String>())),
    };
    if years.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The input is longer than {MAX_CHARS} characters. Enter fewer years, or a range such as 1900 to 2100."));
    }
    let items = parse::items(years)?;
    let mut singles = Vec::new();
    let mut ranges = Vec::new();
    let mut room = MAX_LISTED;
    for item in &items {
        match item.what {
            What::One(y) => {
                let y = y.value;
                let (rule, reason) = rule(calendar, y);
                let leap = calendar.is_leap(y);
                singles.push(YearResult {
                    input: item.input.clone(),
                    year: y,
                    name: name(y),
                    leap,
                    days: if leap { 366 } else { 365 },
                    rule,
                    reason,
                    previous_leap_year: calendar.previous(y),
                    next_leap_year: calendar.next(y),
                });
            }
            What::Range(a, b) => {
                let (from, to) = (a.value.min(b.value), a.value.max(b.value));
                let years = to - from + 1;
                let leap_count = calendar.count(from, to);
                let leap_years: Vec<i64> = (from..=to).filter(|&y| calendar.is_leap(y)).take(room).collect();
                room -= leap_years.len();
                ranges.push(RangeResult {
                    input: item.input.clone(),
                    from,
                    to,
                    name: format!("{} to {}", name(from), name(to)),
                    years,
                    leap_count,
                    common_count: years - leap_count,
                    days: years * 365 + leap_count,
                    truncated: (leap_years.len() as i64) < leap_count,
                    leap_years,
                    skipped_century_count: match calendar {
                        Calendar::Gregorian => Calendar::Julian.count(from, to) - leap_count,
                        Calendar::Julian => 0,
                    },
                    previous_leap_year: calendar.previous(from),
                    next_leap_year: calendar.next(to),
                });
            }
        }
    }
    let notes = notes(calendar, &items, &ranges);
    Ok(Outcome { text: answer(&singles, &ranges), calendar, years: singles, ranges, notes })
}

fn answer(years: &[YearResult], ranges: &[RangeResult]) -> String {
    let mut text = Vec::new();
    match years {
        [] => {}
        [y] => {
            let start = if y.leap { format!("Yes, {} is a leap year", y.name) } else { format!("No, {} is not a leap year", y.name) };
            text.push(format!("{start}: it has {} days.", y.days));
        }
        _ => {
            let leap: Vec<String> = years.iter().filter(|y| y.leap).map(|y| y.name.clone()).collect();
            text.push(match leap.len() {
                0 if years.len() == 2 => format!("Neither {} nor {} is a leap year.", years[0].name, years[1].name),
                0 => format!("None of the {} years is a leap year.", years.len()),
                2 if years.len() == 2 => format!("Both years are leap years: {}.", named(&leap)),
                n if n == years.len() => format!("All {n} years are leap years: {}.", named(&leap)),
                1 => format!("1 of {} years is a leap year: {}.", years.len(), leap[0]),
                n => format!("{n} of {} years are leap years: {}.", years.len(), named(&leap)),
            });
        }
    }
    for r in ranges.iter().take(MAX_NAMED) {
        let count = match r.leap_count {
            0 => "no leap years".to_string(),
            n => count_of(n, "leap year"),
        };
        text.push(format!("{} has {count} in {} (first and last year included).", r.name, count_of(r.years, "year")));
    }
    if ranges.len() > MAX_NAMED {
        text.push(format!("The other {} are listed below.", count_of((ranges.len() - MAX_NAMED) as i64, "range")));
    }
    text.join(" ")
}

fn notes(calendar: Calendar, items: &[parse::Item], ranges: &[RangeResult]) -> Vec<String> {
    let mut notes = Vec::new();
    let (mut dates, mut missing, mut signed, mut reversed) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut date_range, mut crosses) = (false, false);
    let mut ends = Vec::new();
    let mut singles = Vec::new();
    for item in items {
        let found = match item.what {
            What::One(y) => {
                singles.push(y.value);
                vec![y]
            }
            What::Range(a, b) => {
                if a.value > b.value {
                    reversed.push(format!("\"{}\"", item.input));
                }
                crosses |= a.value.min(b.value) < 1 && a.value.max(b.value) > 0;
                date_range |= [a, b].iter().any(|y| matches!(y.form, Form::Date { .. }));
                vec![a, b]
            }
        };
        for y in &found {
            if let Form::Date { leap_day } = y.form {
                let quoted = format!("\"{}\"", item.input);
                if dates.last() != Some(&quoted) {
                    dates.push(quoted);
                }
                if leap_day && !calendar.is_leap(y.value) {
                    missing.push(name(y.value));
                }
            }
            if y.form == Form::Signed && y.value < 1 {
                signed.push(format!("{} is {}", y.value, name(y.value)));
            }
        }
        ends.extend(found.iter().map(|y| y.value));
    }
    for list in [&mut dates, &mut missing, &mut signed] {
        let mut seen = std::collections::HashSet::new();
        list.retain(|s| seen.insert(s.clone()));
    }
    if !dates.is_empty() {
        notes.push(format!("Only the year of a date is used: {}.", named(&dates)));
    }
    // "300, 200 BC": BC can be meant for both.
    let end = |item: &parse::Item| match item.what {
        What::One(y) | What::Range(_, y) => y,
    };
    let no_era: Vec<String> = items
        .windows(2)
        .filter(|w| end(&w[0]).form == Form::Plain && end(&w[1]).form == Form::Era && end(&w[1]).value < 1)
        .map(|w| format!("\"{}\"", w[0].input))
        .collect();
    if !no_era.is_empty() {
        notes.push(format!("BC applies only to the year it is written at. Entries without it are read as AD: {}. Write BC after each year if you mean BC.", named(&no_era)));
    }
    if date_range {
        notes.push("A range with dates counts whole years, from the first year to the last. It does not count the 29ths of February between the two dates.".into());
    }
    if !missing.is_empty() {
        notes.push(format!("29 February does not exist in {} in the {} calendar.", named(&missing), calendar.title()));
    }
    if !signed.is_empty() {
        notes.push(format!("0 and negative years are read as astronomers and ISO 8601 count them, with a year 0: {}. If you mean the year before Christ with that number, write BC after it.", named(&signed)));
    }
    if !reversed.is_empty() {
        notes.push(format!("The later year came first in {}. The range is counted from the earlier year.", named(&reversed)));
    }
    if crosses {
        notes.push("1 BC is followed directly by AD 1. There is no year 0 between them.".into());
    }
    if ranges.iter().any(|r| r.truncated) {
        notes.push(format!("Only the first {MAX_LISTED} leap years are listed. All are counted."));
    }
    history(calendar, &singles, ranges, &ends, &mut notes);
    notes
}

/// What people at that time used, if it can change the answer.
fn history(calendar: Calendar, singles: &[i64], ranges: &[RangeResult], ends: &[i64], notes: &mut Vec<String>) {
    let mut singles = singles.to_vec();
    singles.sort_unstable();
    singles.dedup();
    let differ: Vec<i64> = singles.iter().copied().filter(|&y| Calendar::Julian.is_leap(y) != Calendar::Gregorian.is_leap(y)).collect();
    let names = |keep: &dyn Fn(i64) -> bool| named(&differ.iter().filter(|&&y| keep(y)).map(|&y| name(y)).collect::<Vec<_>>());
    match calendar {
        Calendar::Gregorian => {
            if ends.iter().any(|&y| y < 1583) {
                let old = names(&|y| y < 1583);
                let same = if old.is_empty() && ranges.is_empty() {
                    "The Julian rule gives the same answer here."
                } else {
                    "Set calendar to julian for its rule, every fourth year."
                };
                let old = if old.is_empty() { String::new() } else { format!(" By the Julian rule, {old} would be {}.", if old.contains(" and ") { "leap years" } else { "a leap year" }) };
                notes.push(format!("The Gregorian calendar began in October 1582. For earlier years, its rule is extended back (proleptic Gregorian calendar), as in ISO 8601 and most software. People then used the Julian calendar.{old} {same}"));
            }
            for (year, place) in [(1700, "Britain and its colonies (until 1752)"), (1800, "Russia (until 1918)"), (1900, "Russia (until 1918)")] {
                if differ.contains(&year) {
                    notes.push(format!("{year} was a leap year where the Julian calendar was still in use, such as in {place}."));
                }
            }
            for r in ranges.iter().filter(|r| r.from < 1583).take(MAX_NAMED) {
                let split = r.to.min(1582);
                let mixed = Calendar::Julian.count(r.from, split) + Calendar::Gregorian.count(split + 1, r.to.max(split));
                if mixed != r.leap_count {
                    let how = if r.to > 1582 { "the Julian rule up to 1582 and the Gregorian rule after that" } else { "the Julian rule" };
                    notes.push(format!("With {how}, {} has {}.", r.name, count_of(mixed, "leap year")));
                }
            }
        }
        Calendar::Julian => {
            notes.push("This is the rule of the Julian calendar, which the Gregorian calendar replaced from 1582 on: in Britain in 1752, in Russia in 1918.".into());
            let now = names(&|_| true);
            if !now.is_empty() {
                notes.push(format!("In the Gregorian calendar, which is in general use today, {now} {} leap year{}.", if now.contains(" and ") { "are not" } else { "is not a" }, if now.contains(" and ") { "s" } else { "" }));
            }
        }
    }
    if ends.iter().any(|&y| y < 8) {
        notes.push("The Julian calendar began in 45 BC, and its leap years were irregular until about AD 8. For years that early, the answer follows the rule, not what the Romans did.".into());
    }
    if singles.contains(&1582) {
        notes.push("1582 had only 355 days in the countries that changed to the Gregorian calendar that October, such as Spain and Italy: 10 days were left out.".into());
    }
    if singles.contains(&1752) {
        notes.push("1752 had only 355 days in Britain and its colonies, although it was a leap year: 11 days were left out in September.".into());
    }
}

impl Outcome {
    /// The result for people.
    pub fn report(&self) -> String {
        let mut out = vec![self.text.clone()];
        if let ([y], []) = (self.years.as_slice(), self.ranges.as_slice()) {
            out.push(format!("Why\n{}", y.reason));
            out.push(format!("Nearest leap years\nPrevious: {}\nNext: {}", name(y.previous_leap_year), name(y.next_leap_year)));
        } else if !self.years.is_empty() {
            let lines: Vec<String> = self
                .years
                .iter()
                .map(|y| {
                    let yes = if y.leap { "leap year" } else { "not a leap year" };
                    format!("{}: {yes}, {} days. {} Previous {}, next {}.", y.name, y.days, y.reason, name(y.previous_leap_year), name(y.next_leap_year))
                })
                .collect();
            out.push(format!("Years\n{}", lines.join("\n")));
        }
        for r in &self.ranges {
            let mut lines = vec![r.name.clone(), format!("Leap years: {} of {}", r.leap_count, count_of(r.years, "year"))];
            if !r.leap_years.is_empty() {
                let list: Vec<String> = r.leap_years.iter().map(|&y| name(y)).collect();
                lines.push(format!("{}{}", list.join(", "), if r.truncated { ", ..." } else { "" }));
            }
            if r.skipped_century_count > 0 {
                let first = r.from + (-r.from).rem_euclid(100);
                let skipped: Vec<String> = (first..=r.to).step_by(100).filter(|&y| !self.calendar.is_leap(y)).map(name).collect();
                lines.push(format!("Divisible by 4, but not leap years: {}", named(&skipped)));
            }
            lines.push(format!("Before the range: {}. After it: {}", name(r.previous_leap_year), name(r.next_leap_year)));
            lines.push(format!("Days in all: {}", r.days));
            out.push(lines.join("\n"));
        }
        let calendar = match self.calendar {
            Calendar::Gregorian => "Gregorian: every year divisible by 4, except those divisible by 100 but not by 400.",
            Calendar::Julian => "Julian: every year divisible by 4.",
        };
        out.push(format!("Calendar\n{calendar}"));
        if !self.notes.is_empty() {
            out.push(format!("Notes\n{}", self.notes.join("\n")));
        }
        out.join("\n\n")
    }
}
