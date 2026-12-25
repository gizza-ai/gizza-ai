//! moon-phase core: the Moon's phase on a date, how much of it is lit, and the next phases,
//! shared by the chat skill block and the web page. No clock: the caller passes the current
//! time for "now" and "today".

mod astro;
mod parse;
mod tables;
mod zone;

use jiff::civil::{self, Weekday};
use jiff::ToSpan;
use parse::Day;
use serde::Serialize;
use zone::Zone;

pub const MIN_YEAR: i16 = 1600;
pub const MAX_YEAR: i16 = 2600;
/// Most phases in the list.
pub const MAX_COUNT: i64 = 100;
pub const DEFAULT_COUNT: i64 = 4;
/// Longest accepted date, time or time zone, in characters.
pub const MAX_CHARS: usize = 100;
pub const LISTS: [&str; 5] = ["all", "new", "first_quarter", "full", "last_quarter"];

const PHASES: [&str; 4] = ["New Moon", "First Quarter", "Full Moon", "Last Quarter"];
/// Between the phases above.
const BETWEEN: [&str; 4] = ["Waxing Crescent", "Waxing Gibbous", "Waning Gibbous", "Waning Crescent"];

/// Blank text means the default.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input<'a> {
    pub date: &'a str,
    pub time: &'a str,
    pub time_zone: &'a str,
    pub list: &'a str,
    pub count: Option<f64>,
}

/// The exact moment of a phase, to the minute.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Event {
    pub phase: &'static str,
    /// In the time zone of the result, like `time` and `weekday`.
    pub date: String,
    pub time: String,
    pub utc_offset: String,
    pub weekday: &'static str,
    pub utc: String,
    #[serde(skip)]
    unix: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Moon {
    pub phase: &'static str,
    pub illumination_percent: f64,
    pub waxing: bool,
    /// The moment that illumination, age, angle and distance are for.
    pub date: String,
    pub time: String,
    pub utc_offset: String,
    pub weekday: &'static str,
    pub time_zone: String,
    pub utc: String,
    pub exact_phase_on_date: Option<Event>,
    pub age_days: f64,
    pub moon_sun_angle_degrees: f64,
    pub distance_km: i64,
    pub last_new_moon: Event,
    pub next_new_moon: Event,
    pub next_full_moon: Event,
    pub upcoming: Vec<Event>,
    pub notes: Vec<String>,
    #[serde(skip)]
    list: &'static str,
}

fn round(x: f64, decimals: i32) -> f64 {
    let scale = 10f64.powi(decimals);
    (x * scale).round() / scale
}

fn weekday(day: Weekday) -> &'static str {
    match day {
        Weekday::Monday => "Monday",
        Weekday::Tuesday => "Tuesday",
        Weekday::Wednesday => "Wednesday",
        Weekday::Thursday => "Thursday",
        Weekday::Friday => "Friday",
        Weekday::Saturday => "Saturday",
        Weekday::Sunday => "Sunday",
    }
}

fn hh_mm(t: civil::DateTime) -> String {
    format!("{:02}:{:02}", t.hour(), t.minute())
}

fn utc_text(unix: i64) -> String {
    let t = zone::civil_at(unix, 0);
    format!("{}T{}Z", t.date(), hh_mm(t))
}

/// To the nearest minute, so that every date and comparison uses the time that is shown.
fn event(quarter: i64, zone: &Zone) -> Event {
    let unix = (astro::phase_unix(quarter) / 60.0).round() as i64 * 60;
    let (local, offset) = zone.at(unix);
    Event {
        phase: PHASES[quarter.rem_euclid(4) as usize],
        date: local.date().to_string(),
        time: hh_mm(local),
        utc_offset: zone::offset_text(offset),
        weekday: weekday(local.weekday()),
        utc: utc_text(unix),
        unix,
    }
}

pub fn calculate(input: &Input, now_unix: Option<i64>) -> Result<Moon, String> {
    let list = match input.list.trim() {
        "" => LISTS[0],
        s => LISTS.into_iter().find(|l| *l == s).ok_or_else(|| {
            format!("list must be all, new, first_quarter, full or last_quarter, not {}.", parse::quote(s))
        })?,
    };
    let count = match input.count {
        None => DEFAULT_COUNT,
        Some(n) if n.fract() == 0.0 && (1.0..=MAX_COUNT as f64).contains(&n) => n as i64,
        Some(_) => return Err(format!("count must be a whole number from 1 to {MAX_COUNT}: how many phases to list.")),
    };
    let entered = parse::when(input.date, input.time)?;
    let mut notes = entered.notes;

    let written = entered.time.and_then(|t| t.offset);
    let zone = match written {
        _ if !input.time_zone.trim().is_empty() => Zone::parse(input.time_zone, &mut notes)?,
        Some(offset) => Zone::fixed(offset),
        None => {
            notes.push("No time zone was entered, so UTC is used. In another time zone, a phase can fall on the day before or after.".into());
            Zone::fixed(0)
        }
    };
    let now = || now_unix.ok_or("The current time is not available here. Enter a date such as 2026-01-03.");
    let date = match entered.day {
        Day::Date(date) => date,
        Day::Now => zone.at(now()?).0.date(),
        Day::Today(days) => {
            let today = zone.at(now()?).0.date();
            let shown = format!("{} is taken from the clock of the device that ran this.", today);
            notes.push(format!("Today's date in {}, {shown}", zone.name));
            today.checked_add(days.days()).map_err(|_| "The date is out of range.")?
        }
    };
    if !(MIN_YEAR..=MAX_YEAR).contains(&date.year()) {
        return Err(format!("The year must be from {MIN_YEAR} to {MAX_YEAR}, not {}.", date.year()));
    }

    // The moment for the illumination, and the moment after which phases are "next".
    let (unix, from) = match (entered.day, entered.time) {
        (Day::Now, _) => {
            let now = now()?;
            notes.push("This is the current time, from the clock of the device that ran this.".into());
            (now, now + 1)
        }
        (_, Some(time)) => {
            let local = date.to_datetime(time.clock);
            let unix = match time.offset {
                Some(offset) => local_unix(local) - offset,
                None => zone.unix(local, &mut notes)?,
            };
            if let Some(offset) = time.offset.filter(|o| *o != i64::from(zone.at(unix).1)) {
                let (there, _) = zone.at(unix);
                notes.push(format!(
                    "Converted from {} {} UTC{} to {} {} in {}.",
                    date,
                    hh_mm(local),
                    zone::offset_text(offset as i32),
                    there.date(),
                    hh_mm(there),
                    zone.name
                ));
            }
            (unix, unix + 1)
        }
        (_, None) => {
            // Phases of the whole date count as "next", also those before noon.
            let start = zone.start_of(date)?;
            let end = zone.start_of(date.tomorrow().map_err(|_| "The date is out of range.")?).unwrap_or(start + 86_400);
            let lit = |unix| round(astro::look(astro::jd_tt(unix)).lit * 100.0, 1);
            notes.push(format!(
                "No time was entered, so illumination, age and distance are for 12:00 (noon). The illumination is {:.1}% at the start of this date and {:.1}% at the end.",
                lit(start),
                lit(end)
            ));
            (zone.noon(date), start)
        }
    };

    let (local, offset) = zone.at(unix);
    let jde = astro::jd_tt(unix);
    let look = astro::look(jde);
    let first = astro::quarter_before(unix);
    let on_date = local.date().to_string();

    let mut last_new = event(first, &zone);
    let mut phase = BETWEEN[0];
    let mut exact = None;
    let mut waxing = true;
    // Four months at most: the first quarter is one to two months back.
    for q in first..first + 16 {
        let e = event(q, &zone);
        if e.unix <= unix {
            phase = BETWEEN[q.rem_euclid(4) as usize];
            waxing = q.rem_euclid(4) < 2;
            if q.rem_euclid(4) == 0 {
                last_new = e.clone();
            }
        }
        if e.date == on_date {
            exact = Some(e);
        }
    }
    if let Some(e) = &exact {
        phase = e.phase;
    }

    let next = |wanted: Option<i64>, count: usize| -> Vec<Event> {
        (first..)
            .filter(|q| wanted.is_none_or(|w| q.rem_euclid(4) == w))
            .map(|q| event(q, &zone))
            .filter(|e| e.unix >= from)
            .take(count)
            .collect()
    };
    let one = |quarter| next(Some(quarter), 1).swap_remove(0);
    let wanted = LISTS.iter().position(|l| *l == list).and_then(|i| i64::try_from(i).ok()).filter(|i| *i > 0).map(|i| i - 1);
    let upcoming = next(wanted, count as usize);
    let (next_new_moon, next_full_moon) = (one(0), one(2));

    let mut close: Vec<&Event> = [&next_new_moon, &next_full_moon].into_iter().chain(&upcoming).chain(&exact).collect();
    close.sort_by_key(|e| e.unix);
    close.dedup();
    let close: Vec<String> = close
        .into_iter()
        .filter(|e| matches!(e.time.as_str(), "23:59" | "00:00" | "00:01"))
        .map(|e| format!("{} at {} {}", e.phase, e.date, e.time))
        .collect();
    if !close.is_empty() {
        notes.push(format!(
            "Within a minute or so of midnight, so another source can give the neighboring date: {}.",
            close.join(", ")
        ));
    }
    if date.year() < 1753 {
        notes.push("This date is read in the Gregorian calendar. Some countries, such as Britain until 1752, still used the Julian calendar.".into());
    }
    if date.year() >= 2150 {
        notes.push("The Earth's rotation cannot be predicted exactly this far ahead, so clock times can be off by several minutes or more.".into());
    }

    Ok(Moon {
        phase,
        illumination_percent: round(look.lit * 100.0, 1),
        waxing,
        date: on_date,
        time: hh_mm(local),
        utc_offset: zone::offset_text(offset),
        weekday: weekday(local.weekday()),
        time_zone: zone.name.clone(),
        utc: utc_text(unix),
        exact_phase_on_date: exact,
        age_days: round((unix - last_new.unix) as f64 / 86_400.0, 1),
        moon_sun_angle_degrees: round(look.angle, 1) % 360.0,
        distance_km: (look.distance_km / 100.0).round() as i64 * 100,
        last_new_moon: last_new,
        next_new_moon,
        next_full_moon,
        upcoming,
        notes,
        list,
    })
}

/// A clock time as if it were UTC.
fn local_unix(t: civil::DateTime) -> i64 {
    jiff::tz::Offset::UTC.to_timestamp(t).map_or(0, |t| t.as_second())
}

/// "UTC" or "UTC-05:00"
fn utc_label(offset: &str) -> String {
    if offset == "+00:00" { "UTC".into() } else { format!("UTC{offset}") }
}

impl Moon {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let show = |e: &Event| format!("{} {}, {} {}", e.weekday, e.date, e.time, utc_label(&e.utc_offset));
        let mut lines = vec![
            format!("{}, {:.1}% illuminated", self.phase, self.illumination_percent),
            String::new(),
            format!("For: {} {}, {} {}", self.weekday, self.date, self.time, utc_label(&self.utc_offset)),
        ];
        if let Some(e) = &self.exact_phase_on_date {
            lines.push(format!("Exact time of the {} on this date: {} {}", e.phase, e.time, utc_label(&e.utc_offset)));
        }
        let trend = if self.waxing { "waxing (more is lit each day)" } else { "waning (less is lit each day)" };
        lines.extend([
            format!("Trend: {trend}"),
            format!("Age: {:.1} days since the New Moon of {}", self.age_days, self.last_new_moon.date),
            format!("Distance: about {} km", thousands(self.distance_km)),
            String::new(),
            format!("Next New Moon: {}", show(&self.next_new_moon)),
            format!("Next Full Moon: {}", show(&self.next_full_moon)),
            String::new(),
        ]);
        let what = LISTS.iter().position(|l| *l == self.list).and_then(|i| PHASES.get(i.wrapping_sub(1)));
        lines.push(match (what, self.upcoming.len()) {
            (Some(name), 1) => format!("Next {name}:"),
            (Some(name), n) => format!("Next {n} dates of the {name}:"),
            (None, 1) => "Next phase:".into(),
            (None, n) => format!("Next {n} phases:"),
        });
        lines.extend(self.upcoming.iter().map(|e| {
            let day: String = e.weekday.chars().take(3).collect();
            format!("{:<13}  {day} {} {} {}", e.phase, e.date, e.time, utc_label(&e.utc_offset))
        }));
        lines.push(String::new());
        lines.push(format!("Dates and times are in the time zone {}.", self.time_zone));
        lines.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        lines.join("\n")
    }
}

/// 384400 as "384,400".
fn thousands(n: i64) -> String {
    format!("{},{:03}", n / 1000, n % 1000)
}

#[cfg(test)]
mod tests;
