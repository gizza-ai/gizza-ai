//! Easter by the Western and the Orthodox reckoning, and dates in both calendars.
//! A day is a Julian Day Number, so that the two calendars can be compared.

use serde::{Serialize, Serializer};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Date {
    pub year: i64,
    pub month: i64,
    pub day: i64,
}

const MONTHS: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
#[cfg(test)]
const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

impl Date {
    fn month_name(self) -> &'static str {
        MONTHS[(self.month - 1) as usize]
    }
    /// 28 March
    pub fn long(self) -> String {
        format!("{} {}", self.day, self.month_name())
    }
    /// 28 Mar
    pub fn short(self) -> String {
        format!("{} {}", self.day, &self.month_name()[..3])
    }
}

impl Serialize for Date {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(&format_args!("{:04}-{:02}-{:02}", self.year, self.month, self.day))
    }
}

/// The name of the weekday of a Julian Day Number. Day 0 was a Monday. The weekday of each day
/// in DAYS is fixed, and the tests check it with this.
#[cfg(test)]
pub fn weekday(jdn: i64) -> &'static str {
    WEEKDAYS[jdn.rem_euclid(7) as usize]
}

/// Days since 1 March of year -4800, for a year that begins in March: its leap day is the last day.
fn from_march(d: Date) -> (i64, i64) {
    let before_march = i64::from(d.month < 3);
    let year = d.year + 4800 - before_march;
    let month = d.month + 12 * before_march - 3;
    (year, d.day - 1 + (153 * month + 2) / 5 + 365 * year + year / 4)
}

pub fn gregorian_to_jdn(d: Date) -> i64 {
    let (year, days) = from_march(d);
    days - year / 100 + year / 400 - 32044
}

pub fn julian_to_jdn(d: Date) -> i64 {
    from_march(d).1 - 32082
}

/// `days` is counted from 1 March of a year divisible by 4 in the Julian calendar.
fn to_date(days: i64, offset: i64) -> Date {
    let year = (4 * days + 3) / 1461;
    let rest = days - 1461 * year / 4;
    let month = (5 * rest + 2) / 153;
    Date { year: offset + year - 4800 + month / 10, month: month + 3 - 12 * (month / 10), day: rest - (153 * month + 2) / 5 + 1 }
}

pub fn jdn_to_gregorian(jdn: i64) -> Date {
    let days = jdn + 32044;
    let centuries = (4 * days + 3) / 146_097;
    to_date(days - 146_097 * centuries / 4, 100 * centuries)
}

pub fn jdn_to_julian(jdn: i64) -> Date {
    to_date(jdn + 32082, 0)
}

/// The "anonymous Gregorian algorithm": Meeus, Astronomical Algorithms, chapter 8.
pub fn western_easter(year: i64) -> i64 {
    let a = year % 19;
    let (b, c) = (year / 100, year % 100);
    let (d, e) = (b / 4, b % 4);
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l - 7 * m + 114;
    gregorian_to_jdn(Date { year, month: n / 31, day: n % 31 + 1 })
}

/// Meeus, the same chapter, for the Julian calendar.
pub fn orthodox_easter(year: i64) -> i64 {
    let (a, b, c) = (year % 4, year % 7, year % 19);
    let d = (19 * c + 15) % 30;
    let e = (2 * a + 4 * b - d + 34) % 7;
    let f = d + e + 114;
    julian_to_jdn(Date { year, month: f / 31, day: f % 31 + 1 })
}
