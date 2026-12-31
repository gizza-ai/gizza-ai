//! age-calculator core — pure compute, shared by the chat skill block and the web page.
//! No wafer/wasm-bindgen deps.
//!
//! Given a birthdate and a target ("as of") date, computes the exact age as a
//! calendar breakdown (years, months, days) that respects variable month lengths
//! and leap years, plus flat totals (total months / weeks / days / hours), the
//! weekday the person was born on, the countdown to their next birthday, and the
//! Western (tropical) zodiac sign. All math is in naive civil dates — the inputs
//! are interpreted as-is, no time zones.

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use serde::Serialize;

/// Structured age result.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Age {
    /// The birthdate, normalized to `YYYY-MM-DD`.
    pub birthdate: String,
    /// The target / "as of" date, normalized to `YYYY-MM-DD`.
    pub as_of: String,
    /// Calendar breakdown — completed years.
    pub years: i64,
    /// Calendar breakdown — completed months past the last whole year.
    pub months: i64,
    /// Calendar breakdown — completed days past the last whole month.
    pub days: i64,
    /// Flat total — whole months lived.
    pub total_months: i64,
    /// Flat total — whole weeks lived.
    pub total_weeks: i64,
    /// Flat total — whole days lived.
    pub total_days: i64,
    /// Flat total — whole hours lived (days × 24).
    pub total_hours: i64,
    /// Flat total — whole minutes lived (days × 1440).
    pub total_minutes: i64,
    /// Flat total — whole seconds lived (days × 86400).
    pub total_seconds: i64,
    /// Weekday the person was born on (e.g. "Tuesday").
    pub day_of_week_born: String,
    /// The date of the next birthday relative to `as_of` (`YYYY-MM-DD`).
    pub next_birthday: String,
    /// Whole days from `as_of` until the next birthday. 0 means the birthday is
    /// today.
    pub days_until_next_birthday: i64,
    /// Western (tropical) zodiac sign for the birthdate.
    pub zodiac_sign: String,
    /// Chinese zodiac animal, changing at Chinese New Year. Two candidates
    /// ("Rooster or Dog") when the New Year date is not known.
    pub chinese_zodiac: String,
    /// Cultural generation label for the birth year (e.g. "Millennial").
    pub generation: String,
    /// Human-readable one-line summary of the calendar breakdown.
    pub summary: String,
}

/// Parse a flexible date or datetime string into a naive date (time is dropped).
///
/// Accepts (in order):
/// - RFC-3339 with offset/Z (`2024-01-02T03:04:05Z`, `...+02:00`)
/// - `YYYY-MM-DDTHH:MM:SS` / `YYYY-MM-DD HH:MM:SS`
/// - `YYYY-MM-DDTHH:MM` / `YYYY-MM-DD HH:MM`
/// - `YYYY-MM-DD`, `YYYY/MM/DD`, `MM/DD/YYYY`, `DD.MM.YYYY`
///
/// The year needs four digits everywhere, see [`check_year_digits`]. `field` is
/// the parameter name used in error messages.
fn parse_date(field: &str, s: &str) -> Result<NaiveDate, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err(format!("{field} is empty — enter a date such as 1990-05-15"));
    }

    // RFC-3339 / ISO-8601 with timezone: keep the wall-clock date, drop offset.
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(t) {
        return Ok(dt.naive_local().date());
    }

    // Datetime forms — keep the date part.
    for fmt in [
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(t, fmt) {
            check_year_digits(field, t)?;
            return Ok(dt.date());
        }
    }

    // Date-only forms.
    for fmt in ["%Y-%m-%d", "%Y/%m/%d", "%m/%d/%Y", "%d.%m.%Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(t, fmt) {
            check_year_digits(field, t)?;
            return Ok(d);
        }
    }

    Err(format!(
        "could not parse {field} `{t}` as a date — try YYYY-MM-DD (or RFC-3339, YYYY/MM/DD, \
         MM/DD/YYYY, DD.MM.YYYY). Slash dates are read month first; for day first, use \
         DD.MM.YYYY"
    ))
}

/// chrono's `%Y` also takes `90` and reads it as the year 90 AD. No other part
/// of the accepted formats has four digits in a row, so a run of four means the
/// year was written in full.
fn check_year_digits(field: &str, t: &str) -> Result<(), String> {
    if t.split(|c: char| !c.is_ascii_digit()).any(|run| run.len() >= 4) {
        return Ok(());
    }
    Err(format!(
        "{field} `{t}` needs a four-digit year — write it like 1990-05-15"
    ))
}

/// Years the calculator accepts: the ones that fit the four digits of `YYYY`.
const YEARS: std::ops::RangeInclusive<i32> = 1..=9999;

fn check_year_range(field: &str, d: NaiveDate) -> Result<(), String> {
    if YEARS.contains(&d.year()) {
        return Ok(());
    }
    Err(format!(
        "{field} {d} is out of range — the year must be between 0001 and 9999"
    ))
}

/// Western (tropical) zodiac sign for a given month/day.
fn zodiac(month: u32, day: u32) -> &'static str {
    match (month, day) {
        (3, 21..=31) | (4, 1..=19) => "Aries",
        (4, 20..=30) | (5, 1..=20) => "Taurus",
        (5, 21..=31) | (6, 1..=20) => "Gemini",
        (6, 21..=30) | (7, 1..=22) => "Cancer",
        (7, 23..=31) | (8, 1..=22) => "Leo",
        (8, 23..=31) | (9, 1..=22) => "Virgo",
        (9, 23..=30) | (10, 1..=22) => "Libra",
        (10, 23..=31) | (11, 1..=21) => "Scorpio",
        (11, 22..=30) | (12, 1..=21) => "Sagittarius",
        (12, 22..=31) | (1, 1..=19) => "Capricorn",
        (1, 20..=31) | (2, 1..=18) => "Aquarius",
        _ => "Pisces", // Feb 19 – Mar 20
    }
}

/// Chinese New Year as the day of the (Gregorian) year, 1901–2100: 27 is 27
/// January, 32 is 1 February. Source: the Hong Kong Observatory's
/// Gregorian-Lunar Calendar Conversion Tables,
/// <https://www.hko.gov.hk/en/gts/time/conversion1_text.htm>.
const NEW_YEAR_FIRST: i32 = 1901;
#[rustfmt::skip]
const NEW_YEAR_DAY: [u8; 200] = [
    50, 39, 29, 47, 35, 25, 44, 33, 22, 41, // 1901–1910
    30, 49, 37, 26, 45, 34, 23, 42, 32, 51, // 1911–1920
    39, 28, 47, 36, 24, 44, 33, 23, 41, 30, // 1921–1930
    48, 37, 26, 45, 35, 24, 42, 31, 50, 39, // 1931–1940
    27, 46, 36, 25, 44, 33, 22, 41, 29, 48, // 1941–1950
    37, 27, 45, 34, 24, 43, 31, 49, 39, 28, // 1951–1960
    46, 36, 25, 44, 33, 21, 40, 30, 48, 37, // 1961–1970
    27, 46, 34, 23, 42, 31, 49, 38, 28, 47, // 1971–1980
    36, 25, 44, 33, 51, 40, 29, 48, 37, 27, // 1981–1990
    46, 35, 23, 41, 31, 50, 38, 28, 47, 36, // 1991–2000
    24, 43, 32, 22, 40, 29, 49, 38, 26, 45, // 2001–2010
    34, 23, 41, 31, 50, 39, 28, 47, 36, 25, // 2011–2020
    43, 32, 22, 41, 29, 48, 37, 26, 44, 34, // 2021–2030
    23, 42, 31, 50, 39, 28, 46, 35, 24, 43, // 2031–2040
    32, 22, 41, 30, 48, 37, 26, 45, 33, 23, // 2041–2050
    42, 32, 50, 39, 28, 46, 35, 24, 43, 33, // 2051–2060
    21, 40, 29, 48, 36, 26, 45, 34, 23, 42, // 2061–2070
    31, 50, 38, 27, 46, 36, 24, 43, 33, 22, // 2071–2080
    40, 29, 48, 37, 26, 45, 34, 24, 41, 30, // 2081–2090
    49, 38, 27, 46, 36, 25, 43, 32, 21, 40, // 2091–2100
];

/// Animal of the Chinese year that starts in Gregorian `year` (2020 = Rat).
fn animal(year: i32) -> &'static str {
    const ANIMALS: [&str; 12] = [
        "Rat", "Ox", "Tiger", "Rabbit", "Dragon", "Snake", "Horse", "Goat", "Monkey", "Rooster",
        "Dog", "Pig",
    ];
    ANIMALS[(year - 2020).rem_euclid(12) as usize]
}

/// Chinese zodiac animal for a birthdate. The animal changes at Chinese New
/// Year, so births before it belong to the previous year's animal. Outside the
/// table, New Year still falls between 17 January and 22 February; a birth in
/// that window gets both candidates ("Rooster or Dog") instead of a guess.
fn chinese_zodiac(birth: NaiveDate) -> String {
    let year = birth.year();
    let (this, previous) = (animal(year), animal(year - 1));
    let new_year = usize::try_from(year - NEW_YEAR_FIRST)
        .ok()
        .and_then(|i| NEW_YEAR_DAY.get(i));
    match (new_year, birth.ordinal()) {
        (Some(&day), born) if born < u32::from(day) => previous.into(),
        (Some(_), _) => this.into(),
        (None, ..=16) => previous.into(),
        (None, 17..=53) => format!("{previous} or {this}"),
        (None, _) => this.into(),
    }
}

/// Cultural generation label for a birth year, in the Pew Research Center
/// grouping: everyone born before 1928 is "Greatest Generation", and Generation
/// Z ends in 2012. Everyone later is "Generation Alpha".
fn generation(year: i32) -> &'static str {
    match year {
        i32::MIN..=1927 => "Greatest Generation",
        1928..=1945 => "Silent Generation",
        1946..=1964 => "Baby Boomer",
        1965..=1980 => "Generation X",
        1981..=1996 => "Millennial",
        1997..=2012 => "Generation Z",
        _ => "Generation Alpha",
    }
}

/// Number of days in a given month.
fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first_next = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
    let first_this = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    (first_next - first_this).num_days() as u32
}

/// Add `months` calendar months to `d`, clamping the day to the target month's
/// length (e.g. Jan 31 + 1 month = Feb 28/29).
fn add_months(d: NaiveDate, months: i64) -> NaiveDate {
    let total = (d.year() as i64) * 12 + (d.month0() as i64) + months;
    let year = total.div_euclid(12) as i32;
    let month0 = total.rem_euclid(12) as u32;
    let month = month0 + 1;
    let dim = days_in_month(year, month);
    NaiveDate::from_ymd_opt(year, month, d.day().min(dim)).expect("valid clamped date")
}

/// Compute the age of someone born on `birth` as of the date `as_of`.
///
/// `as_of` must not be earlier than `birth`; an earlier `as_of` is an error
/// (you cannot have a negative age). Both years must be in [`YEARS`], and so
/// must the next birthday.
pub fn age_at(birth: NaiveDate, as_of: NaiveDate) -> Result<Age, String> {
    check_year_range("birthdate", birth)?;
    check_year_range("as_of", as_of)?;
    if as_of < birth {
        return Err(format!(
            "the target date ({as_of}) is before the birthdate ({birth}) — age cannot be negative"
        ));
    }

    // Calendar breakdown: count whole years, then whole months, then days.
    // Every step is clamped from the birthdate itself, so a Feb-29 birthday
    // falls on Feb 28 in common years, exactly like `next_birthday`.
    let mut whole_months = (as_of.year() - birth.year()) as i64 * 12
        + (as_of.month() as i64 - birth.month() as i64);
    if add_months(birth, whole_months) > as_of {
        whole_months -= 1;
    }
    let years = whole_months / 12;
    let months = whole_months % 12;
    let days = (as_of - add_months(birth, whole_months)).num_days();

    // Flat totals.
    let total_days = (as_of - birth).num_days();
    let total_weeks = total_days / 7;
    let total_hours = total_days * 24;
    let total_minutes = total_days * 24 * 60;
    let total_seconds = total_days * 24 * 60 * 60;
    let total_months = years * 12 + months;

    // Next birthday relative to as_of.
    let next_bday = next_birthday_on_or_after(birth, as_of);
    if !YEARS.contains(&next_bday.year()) {
        return Err(format!(
            "as_of {as_of} is out of range — the next birthday would fall after the year 9999"
        ));
    }
    let days_until = (next_bday - as_of).num_days();

    let summary = format!(
        "{years} year{} {months} month{} {days} day{} old",
        plural(years),
        plural(months),
        plural(days)
    );

    Ok(Age {
        birthdate: birth.to_string(),
        as_of: as_of.to_string(),
        years,
        months,
        days,
        total_months,
        total_weeks,
        total_days,
        total_hours,
        total_minutes,
        total_seconds,
        day_of_week_born: birth.format("%A").to_string(),
        next_birthday: next_bday.to_string(),
        days_until_next_birthday: days_until,
        zodiac_sign: zodiac(birth.month(), birth.day()).to_string(),
        chinese_zodiac: chinese_zodiac(birth),
        generation: generation(birth.year()).to_string(),
        summary,
    })
}

/// The next occurrence of the birth month/day on or after `as_of`. Handles
/// Feb-29 birthdays by falling back to Feb-28 in non-leap years.
fn next_birthday_on_or_after(birth: NaiveDate, as_of: NaiveDate) -> NaiveDate {
    for year in [as_of.year(), as_of.year() + 1] {
        let dim = days_in_month(year, birth.month());
        let cand = NaiveDate::from_ymd_opt(year, birth.month(), birth.day().min(dim)).unwrap();
        if cand >= as_of {
            return cand;
        }
    }
    add_months(birth, ((as_of.year() - birth.year()) as i64 + 1) * 12)
}

fn plural(n: i64) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

/// Convenience: parse string inputs and compute the age. `as_of` falls back to
/// `default_today` (the caller's resolved "today") when the string is empty.
pub fn age(birth: &str, as_of: &str, default_today: NaiveDate) -> Result<Age, String> {
    let b = parse_date("birthdate", birth)?;
    let a = if as_of.trim().is_empty() {
        default_today
    } else {
        parse_date("as_of", as_of)?
    };
    age_at(b, a)
}

/// Same as [`age`] but returns a pretty-printed JSON string. Used by the web page.
pub fn age_json(birth: &str, as_of: &str, default_today: NaiveDate) -> Result<String, String> {
    let r = age(birth, as_of, default_today)?;
    serde_json::to_string_pretty(&r).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn simple_age_whole_years() {
        let r = age_at(d(2000, 6, 22), d(2026, 6, 22)).unwrap();
        assert_eq!(r.years, 26);
        assert_eq!(r.months, 0);
        assert_eq!(r.days, 0);
        assert_eq!(r.days_until_next_birthday, 0);
        assert_eq!(r.next_birthday, "2026-06-22");
    }

    #[test]
    fn breakdown_years_months_days() {
        let r = age_at(d(1990, 1, 15), d(2026, 6, 22)).unwrap();
        assert_eq!(r.years, 36);
        assert_eq!(r.months, 5);
        assert_eq!(r.days, 7);
        assert_eq!(r.summary, "36 years 5 months 7 days old");
    }

    #[test]
    fn day_before_birthday_is_not_a_full_year() {
        let r = age_at(d(2000, 6, 22), d(2026, 6, 21)).unwrap();
        assert_eq!(r.years, 25);
        assert_eq!(r.months, 11);
        assert_eq!(r.days_until_next_birthday, 1);
        assert_eq!(r.next_birthday, "2026-06-22");
    }

    #[test]
    fn jan31_plus_one_month_clamps_to_feb() {
        let r = age_at(d(2025, 1, 31), d(2025, 2, 28)).unwrap();
        assert_eq!(r.years, 0);
        assert_eq!(r.months, 1);
        assert_eq!(r.days, 0);
    }

    #[test]
    fn leap_day_birthday_in_common_year_uses_feb28() {
        let r = age_at(d(2000, 2, 29), d(2025, 3, 1)).unwrap();
        assert_eq!(r.years, 25);
        assert_eq!(r.next_birthday, "2026-02-28");
    }

    #[test]
    fn totals_match() {
        let r = age_at(d(2026, 6, 1), d(2026, 6, 22)).unwrap();
        assert_eq!(r.total_days, 21);
        assert_eq!(r.total_weeks, 3);
        assert_eq!(r.total_hours, 21 * 24);
        assert_eq!(r.total_minutes, 21 * 24 * 60);
        assert_eq!(r.total_seconds, 21 * 24 * 60 * 60);
        assert_eq!(r.total_months, 0);
    }

    #[test]
    fn day_of_week_and_zodiac() {
        let r = age_at(d(2000, 6, 22), d(2026, 6, 22)).unwrap();
        assert_eq!(r.day_of_week_born, "Thursday");
        assert_eq!(r.zodiac_sign, "Cancer");
        // 2000 = Dragon; born 2000 → Generation Z (1997–2012).
        assert_eq!(r.chinese_zodiac, "Dragon");
        assert_eq!(r.generation, "Generation Z");
    }

    #[test]
    fn chinese_zodiac_and_generation_cycle() {
        assert_eq!(animal(2020), "Rat");
        assert_eq!(animal(2021), "Ox");
        assert_eq!(animal(2008), "Rat");
        assert_eq!(animal(2019), "Pig");
        assert_eq!(generation(1990), "Millennial");
        assert_eq!(generation(2000), "Generation Z");
        assert_eq!(generation(2015), "Generation Alpha");
        assert_eq!(generation(1970), "Generation X");
        assert_eq!(generation(1950), "Baby Boomer");
    }

    #[test]
    fn zodiac_boundaries() {
        assert_eq!(zodiac(3, 21), "Aries");
        assert_eq!(zodiac(3, 20), "Pisces");
        assert_eq!(zodiac(12, 22), "Capricorn");
        assert_eq!(zodiac(1, 19), "Capricorn");
        assert_eq!(zodiac(1, 20), "Aquarius");
    }

    #[test]
    fn future_birthdate_is_error() {
        assert!(age_at(d(2030, 1, 1), d(2026, 6, 22)).is_err());
    }

    #[test]
    fn flexible_parsing_and_default_today() {
        let today = d(2026, 6, 22);
        let r = age("2000-06-22", "", today).unwrap();
        assert_eq!(r.years, 26);
        let r2 = age("06/22/2000", "2026-06-22", today).unwrap();
        assert_eq!(r2.years, 26);
        let r3 = age("2000-06-22T00:00:00Z", "", today).unwrap();
        assert_eq!(r3.years, 26);
    }

    #[test]
    fn bad_input_errors() {
        let today = d(2026, 6, 22);
        assert!(age("not-a-date", "", today).is_err());
        assert!(age("", "", today).is_err());
    }

    #[test]
    fn json_is_pretty_and_parses() {
        let s = age_json("2000-06-22", "2026-06-22", d(2026, 6, 22)).unwrap();
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert_eq!(v["years"], 26);
        assert_eq!(v["zodiac_sign"], "Cancer");
    }

    #[test]
    fn leap_day_birthday_completes_a_year_on_feb_28() {
        let at = |b: &str, a: &str| {
            let r = age(b, a, d(2026, 6, 22)).unwrap();
            (r.years, r.months, r.days, r.days_until_next_birthday)
        };
        assert_eq!(at("2000-02-29", "2025-02-28"), (25, 0, 0, 0));
        assert_eq!(at("2000-02-29", "2025-02-27"), (24, 11, 29, 1));
        assert_eq!(at("2000-02-29", "2024-02-28"), (23, 11, 30, 1));
        assert_eq!(at("2000-02-29", "2024-02-29"), (24, 0, 0, 0));
        // Months keep counting from the 29th, not from the clamped 28th.
        assert_eq!(at("2000-02-29", "2025-03-28").1, 0);
        assert_eq!(at("2000-02-29", "2025-03-29").1, 1);
    }

    #[test]
    fn months_never_reach_twelve() {
        let birth = d(2000, 2, 29);
        for n in 0..3000 {
            let r = age_at(birth, birth + chrono::Duration::days(n)).unwrap();
            assert!((0..12).contains(&r.months) && (0..31).contains(&r.days), "{r:?}");
        }
    }

    #[test]
    fn year_must_have_four_digits() {
        let today = d(2026, 6, 22);
        for bad in [
            "01/02/90", "5.4.90", "90-05-15", "90/5/15", "5/4/12", "990-05-15", "+90-05-15",
            "90-05-15T10:00", "90-05-15 10:00:00",
        ] {
            let e = age(bad, "2026-12-31", today).unwrap_err();
            assert!(e.contains("birthdate") && e.contains("four-digit year"), "{bad}: {e}");
            let e = age("0001-01-01", bad, today).unwrap_err();
            assert!(e.contains("as_of") && e.contains("four-digit year"), "{bad}: {e}");
        }
        // Written in full, an early year is what the user asked for.
        assert_eq!(age("0090-01-02", "", today).unwrap().birthdate, "0090-01-02");
        for ok in ["1990-1-2", "1990/1/2", "1/2/1990", "2.1.1990", "1990-1-2 8:30"] {
            assert_eq!(age(ok, "", today).unwrap().birthdate, "1990-01-02", "{ok}");
        }
    }

    /// New Year dates from the ICU Chinese calendar (Node's `Intl`,
    /// `en-u-ca-chinese`), not from the Observatory table in the code.
    #[test]
    fn chinese_zodiac_changes_at_new_year() {
        for (y, m, day, before, from) in [
            (1920, 2, 20, "Goat", "Monkey"),
            (1966, 1, 21, "Snake", "Horse"),
            (1985, 2, 20, "Rat", "Ox"),
            (1990, 1, 27, "Snake", "Horse"),
            (2000, 2, 5, "Rabbit", "Dragon"),
            (2024, 2, 10, "Rabbit", "Dragon"),
            (2100, 2, 9, "Goat", "Monkey"),
        ] {
            let new_year = d(y, m, day);
            assert_eq!(chinese_zodiac(new_year.pred_opt().unwrap()), before, "{new_year}");
            assert_eq!(chinese_zodiac(new_year), from, "{new_year}");
            assert_eq!(chinese_zodiac(d(y, 1, 1)), before, "{y}");
            assert_eq!(chinese_zodiac(d(y, 12, 31)), from, "{y}");
        }
    }

    /// A Chinese year has 12 or 13 lunar months: 353–355 or 383–385 days.
    #[test]
    fn new_year_table_has_no_impossible_year_length() {
        let dates: Vec<NaiveDate> = (NEW_YEAR_FIRST..)
            .zip(NEW_YEAR_DAY)
            .map(|(y, n)| NaiveDate::from_yo_opt(y, n.into()).unwrap())
            .collect();
        assert_eq!(dates.last().unwrap().year(), 2100);
        for w in dates.windows(2) {
            let len = (w[1] - w[0]).num_days();
            assert!(matches!(len, 353..=355 | 383..=385), "{} is {len} days", w[0]);
        }
    }

    #[test]
    fn chinese_zodiac_outside_the_table_names_both_candidates() {
        // 1850 was a Dog year (it began on 12 February), 1849 a Rooster year.
        assert_eq!(chinese_zodiac(d(1850, 1, 16)), "Rooster");
        assert_eq!(chinese_zodiac(d(1850, 1, 17)), "Rooster or Dog");
        assert_eq!(chinese_zodiac(d(1850, 2, 22)), "Rooster or Dog");
        assert_eq!(chinese_zodiac(d(1850, 2, 23)), "Dog");
        assert_eq!(chinese_zodiac(d(2101, 2, 1)), "Monkey or Rooster");
    }

    #[test]
    fn extreme_years_are_errors_not_panics() {
        let today = d(2026, 6, 22);
        for (b, a) in [
            ("+262142-01-01", "+262142-12-31"),
            ("2000-01-01", "+10000-01-01"),
            ("0000-06-01", "2026-01-01"),
            ("-0001-06-01", "2026-01-01"),
            ("0000-06-01T00:00:00Z", "2026-01-01"),
        ] {
            let e = age(b, a, today).unwrap_err();
            assert!(e.contains("between 0001 and 9999"), "{b} {a}: {e}");
        }
        assert!(age_at(NaiveDate::MIN, NaiveDate::MAX).is_err());
        let e = age("2000-01-01", "9999-12-31", today).unwrap_err();
        assert!(e.contains("after the year 9999"), "{e}");
        let r = age("0001-12-31", "9999-12-31", today).unwrap();
        assert_eq!((r.years, r.next_birthday.as_str()), (9998, "9999-12-31"));
    }

    #[test]
    fn errors_say_what_to_do() {
        let today = d(2026, 6, 22);
        for bad in ["13/01/1990", "15-05-1990"] {
            let e = age(bad, "", today).unwrap_err();
            assert!(e.contains("birthdate") && e.contains("month first"), "{e}");
            assert!(e.contains("DD.MM.YYYY"), "{e}");
        }
        assert!(age(" ", "", today).unwrap_err().starts_with("birthdate is empty"));
        assert!(age("1990-01-01", "junk", today).unwrap_err().contains("as_of `junk`"));
    }

    /// Pew Research Center, "The Whys and Hows of Generations Research" (2015):
    /// the Greatest Generation is everyone born before 1928.
    #[test]
    fn generation_follows_pew() {
        assert_eq!(generation(1890), "Greatest Generation");
        assert_eq!(generation(1927), "Greatest Generation");
        assert_eq!(generation(1928), "Silent Generation");
        assert_eq!(generation(2026), "Generation Alpha");
    }
}
