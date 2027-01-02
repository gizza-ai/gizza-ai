//! The date of Easter in the Western and the Orthodox church, and the days at a fixed
//! distance from it.

mod calendar;
mod parse;
mod report;
#[cfg(test)]
mod tests;

use calendar::Date;
use serde::Serialize;
use std::collections::BTreeMap;

pub const FIRST_YEAR: i64 = 1583;
pub const LAST_YEAR: i64 = 4099;
pub const MAX_YEARS: usize = 500;
pub const MAX_CHARS: usize = 20_000;

#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Church {
    Both,
    Western,
    Orthodox,
}

impl Church {
    pub(crate) fn western(self) -> bool {
        self != Church::Orthodox
    }
    pub(crate) fn orthodox(self) -> bool {
        self != Church::Western
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
pub struct Day {
    pub key: &'static str,
    pub name: &'static str,
    /// Heading of a narrow column.
    #[serde(skip)]
    pub(crate) column: &'static str,
    pub days_from_easter: i64,
    pub weekday: &'static str,
    /// Which church keeps it.
    pub kept_by: Church,
}

const fn day(key: &'static str, name: &'static str, column: &'static str, days_from_easter: i64, weekday: &'static str, kept_by: Church) -> Day {
    Day { key, name, column, days_from_easter, weekday, kept_by }
}

pub const DAYS: [Day; 10] = [
    day("clean_monday", "Clean Monday", "Clean Mon", -48, "Monday", Church::Orthodox),
    day("ash_wednesday", "Ash Wednesday", "Ash Wed", -46, "Wednesday", Church::Western),
    day("palm_sunday", "Palm Sunday", "Palm Sun", -7, "Sunday", Church::Both),
    day("good_friday", "Good Friday", "Good Fri", -2, "Friday", Church::Both),
    day("easter_sunday", "Easter Sunday", "Easter Sun", 0, "Sunday", Church::Both),
    day("easter_monday", "Easter Monday", "Easter Mon", 1, "Monday", Church::Both),
    day("ascension", "Ascension", "Ascension Thu", 39, "Thursday", Church::Both),
    day("pentecost", "Pentecost", "Pentecost Sun", 49, "Sunday", Church::Both),
    day("whit_monday", "Whit Monday", "Whit Mon", 50, "Monday", Church::Both),
    day("corpus_christi", "Corpus Christi", "Corpus Christi Thu", 60, "Thursday", Church::Western),
];

type Dates = BTreeMap<&'static str, Date>;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct YearResult {
    pub year: i64,
    /// Gregorian dates, by the key of the day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub western: Option<Dates>,
    /// Gregorian dates too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orthodox: Option<Dates>,
    /// The same days as `orthodox`, in the Julian calendar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orthodox_in_julian_calendar: Option<Dates>,
    /// How much later Orthodox Easter is; 0 on the same day.
    pub orthodox_weeks_later: i64,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Outcome {
    /// The answer in one or a few sentences.
    pub text: String,
    pub church: Church,
    pub days: Vec<Day>,
    pub years: Vec<YearResult>,
    pub notes: Vec<String>,
    /// All days were asked for, not one.
    #[serde(skip)]
    pub(crate) all: bool,
}

/// "Good Friday" and "good-friday" are as clear as good_friday.
fn key(s: &str) -> String {
    s.trim().to_lowercase().replace([' ', '-'], "_")
}

pub fn calculate(years: &str, church: &str, day: &str) -> Result<Outcome, String> {
    let mut church = match key(church).as_str() {
        "" | "both" => Church::Both,
        "western" => Church::Western,
        "orthodox" => Church::Orthodox,
        _ => return Err(format!("church must be both, western or orthodox, not {}.", parse::quote(church))),
    };
    let day_key = key(day);
    let all = matches!(day_key.as_str(), "" | "all");
    let days: Vec<Day> = DAYS.iter().copied().filter(|d| all || d.key == day_key).collect();
    if days.is_empty() {
        let keys: Vec<&str> = DAYS.iter().map(|d| d.key).collect();
        return Err(format!("day must be all or one of {}, not {}.", keys.join(", "), parse::quote(day)));
    }
    let parsed = parse::years(years)?;

    let mut notes = Vec::new();
    if !all && days[0].kept_by == Church::Orthodox {
        if church == Church::Western {
            return Err(format!("{} is a day of the Orthodox church. Set church to orthodox, or choose ash_wednesday: in the Western church, Lent begins on Ash Wednesday.", days[0].name));
        }
        if church == Church::Both {
            notes.push(format!("{} is given for the Orthodox church only. In the Western church, Lent begins on Ash Wednesday.", days[0].name));
            church = Church::Orthodox;
        }
    }
    // Clean Monday has no place in the Western list.
    let days: Vec<Day> = days.into_iter().filter(|d| church.orthodox() || d.kept_by != Church::Orthodox).collect();

    let results: Vec<YearResult> = parsed.list.iter().map(|&y| year_result(y, church, &days)).collect();
    notes.extend(report::notes(church, &days, all, &parsed));
    let text = report::answer(church, &days, all, &results);
    Ok(Outcome { text, church, days, years: results, notes, all })
}

fn year_result(year: i64, church: Church, days: &[Day]) -> YearResult {
    let (west, east) = (calendar::western_easter(year), calendar::orthodox_easter(year));
    let dates = |easter: i64, western: bool, convert: fn(i64) -> Date| -> Dates {
        days.iter()
            .filter(|d| !western || d.kept_by != Church::Orthodox)
            .map(|d| (d.key, convert(easter + d.days_from_easter)))
            .collect()
    };
    YearResult {
        year,
        western: church.western().then(|| dates(west, true, calendar::jdn_to_gregorian)),
        orthodox: church.orthodox().then(|| dates(east, false, calendar::jdn_to_gregorian)),
        orthodox_in_julian_calendar: church.orthodox().then(|| dates(east, false, calendar::jdn_to_julian)),
        orthodox_weeks_later: (east - west) / 7,
    }
}
