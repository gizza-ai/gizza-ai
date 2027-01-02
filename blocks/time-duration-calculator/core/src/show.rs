//! Writes durations and clock times. Everything is rounded once, to thousandths of a second.
use crate::{int, Q};
use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive};

const DAY_MS: i64 = 86_400_000;

/// Whole thousandths of a second; halves go away from zero.
pub fn milliseconds(seconds: &Q) -> i64 {
    (seconds * int(1000)).round().to_integer().to_i64().unwrap_or(0)
}

pub fn is_rounded(seconds: &Q) -> bool {
    !(seconds * int(1000)).is_integer()
}

/// Decimals without zeros at the end. Halves go away from zero.
pub fn decimal(value: &Q, places: u32) -> String {
    let scaled: BigInt = (value * Q::from_integer(BigInt::from(10).pow(places))).round().to_integer();
    let digits = format!("{:0>1$}", scaled.abs().to_string(), places as usize + 1);
    let (whole, rest) = digits.split_at(digits.len() - places as usize);
    let rest = rest.trim_end_matches('0');
    format!("{}{whole}{}{rest}", if scaled.is_negative() { "-" } else { "" }, if rest.is_empty() { "" } else { "." })
}

/// 4 decimals, and 6 for small values so that one second is not lost.
pub fn short(value: &Q) -> String {
    decimal(value, if value.abs() < Q::new(1.into(), 10.into()) { 6 } else { 4 })
}

/// `.5`, or nothing for whole seconds
fn fraction(ms: i64) -> String {
    match ms % 1000 {
        0 => String::new(),
        f => format!(".{f:03}").trim_end_matches('0').to_string(),
    }
}

/// `-0:37:55`; hours go on past 24.
pub fn hms(seconds: &Q) -> String {
    let ms = milliseconds(seconds);
    let (sign, ms) = (if ms < 0 { "-" } else { "" }, ms.abs());
    let s = ms / 1000;
    format!("{sign}{}:{:02}:{:02}{}", s / 3600, s / 60 % 60, s % 60, fraction(ms))
}

fn parts(ms: i64, days: bool) -> String {
    let s = ms / 1000;
    let hours = s / 3600;
    let (d, h) = if days { (hours / 24, hours % 24) } else { (0, hours) };
    let mut out = Vec::new();
    if d > 0 {
        out.push(format!("{d} {}", if d == 1 { "day" } else { "days" }));
    }
    for (n, unit) in [(h, "h"), (s / 60 % 60, "min")] {
        if n > 0 {
            out.push(format!("{n} {unit}"));
        }
    }
    if s % 60 > 0 || ms % 1000 > 0 || out.is_empty() {
        out.push(format!("{}{} s", s % 60, fraction(ms)));
    }
    out.join(" ")
}

/// `23 h 5 min`
pub fn words(seconds: &Q) -> String {
    let ms = milliseconds(seconds);
    format!("{}{}", if ms < 0 { "-" } else { "" }, parts(ms.abs(), false))
}

/// `1 day 3 h 15 min`, from 24 hours on
pub fn day_words(seconds: &Q) -> Option<String> {
    let ms = milliseconds(seconds);
    (ms.abs() >= DAY_MS).then(|| format!("{}{}", if ms < 0 { "minus " } else { "" }, parts(ms.abs(), true)))
}

/// The time of day `seconds` after midnight, and the days that it moved.
pub fn split_days(ms: i64) -> (i64, i64) {
    (ms.rem_euclid(DAY_MS), ms.div_euclid(DAY_MS))
}

/// `02:15`, with seconds only if there are any. 24:00 stays 24:00.
pub fn clock(ms: i64) -> String {
    let s = ms / 1000;
    let tail = if ms % 60_000 == 0 { String::new() } else { format!(":{:02}{}", s % 60, fraction(ms)) };
    format!("{:02}:{:02}{tail}", s / 3600, s / 60 % 60)
}

/// `2:15 AM`
pub fn clock_12(ms: i64) -> String {
    let h = ms / 3_600_000;
    let text = clock(ms);
    let hour = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{hour}{} {}", &text[text.find(':').unwrap_or(0)..], if h % 24 < 12 { "AM" } else { "PM" })
}

pub fn day(shift: i64) -> String {
    match shift {
        0 => "the same day".into(),
        1 => "the next day".into(),
        -1 => "the day before".into(),
        n if n > 0 => format!("{n} days later"),
        n => format!("{} days earlier", -n),
    }
}
