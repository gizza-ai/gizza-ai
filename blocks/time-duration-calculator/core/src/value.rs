//! One value as it was typed: a duration, a clock time, a plain number, or a form such as
//! `9:00` that can be a duration and a clock time. The calculation decides which it is.
use crate::lex::{Kind, Token};
use crate::{int, Q};
use num_bigint::BigInt;

pub const DAY: i64 = 86_400;
/// About 31,700 years
pub const MAX_SECONDS: i64 = 1_000_000_000_000;

#[derive(Clone, Debug)]
pub enum Shape {
    /// With am or pm, noon or midnight
    Clock(i64),
    Colon(Colon),
    /// `7h45`
    HourForm { hours: i64, minutes: i64 },
    /// `2h 15m`. `hours_only` is the number in front of a single "h".
    Units { seconds: Q, hours_only: Option<String>, note: Option<String>, days: bool },
    /// Without a unit. `thousands` is 1500 for `1.500`.
    Number { value: Q, thousands: Option<String> },
}

#[derive(Clone, Debug)]
pub struct Colon {
    first: i64,
    second: i64,
    third: Option<i64>,
    /// Decimals of the last part
    fraction: Option<Q>,
    /// Followed by "h", so never minutes and seconds
    hours: bool,
    short: bool,
}

#[derive(Clone, Debug)]
pub struct Value {
    pub text: String,
    pub shape: Shape,
    pub start: usize,
    pub end: usize,
}

pub fn unit(word: &str) -> Option<i64> {
    Some(match word {
        "w" | "wk" | "wks" | "week" | "weeks" => 7 * DAY,
        "d" | "day" | "days" => DAY,
        "h" | "hr" | "hrs" | "hour" | "hours" => 3600,
        "m" | "min" | "mins" | "minute" | "minutes" => 60,
        "s" | "sec" | "secs" | "second" | "seconds" => 1,
        _ => return None,
    })
}

pub fn is_unit(word: &str) -> bool {
    unit(word).is_some()
}

/// An exact fraction from plain decimal text such as `12.50`.
fn exact(plain: &str) -> Q {
    let (whole, decimals) = plain.split_once('.').unwrap_or((plain, ""));
    let digits: BigInt = format!("0{whole}{decimals}").parse().unwrap_or_default();
    Q::new(digits, BigInt::from(10).pow(decimals.len() as u32))
}

/// The names and the usual short forms
pub fn is_day_name(word: &str) -> bool {
    matches!(word, "mon" | "monday" | "tue" | "tues" | "tuesday" | "wed" | "wednesday" | "thu" | "thur" | "thurs" | "thursday" | "fri" | "friday" | "sat" | "saturday" | "sun" | "sunday")
}

/// The number, and what it is if its point separates thousands
fn number(text: &str) -> Result<(Q, Option<String>), String> {
    if text.len() > 15 {
        return Err(format!("\"{}\" has too many digits. Use at most 15 characters for a number.", gizza_ai_number_text::shorten(text, 24)));
    }
    let n = gizza_ai_number_text::read(text)?;
    Ok((exact(&n.plain), n.alternative))
}

fn colon(text: &str) -> Result<Colon, String> {
    let (main, decimals) = text.split_once('.').map_or((text, None), |(m, d)| (m, Some(d)));
    let parts: Vec<&str> = main.split(':').collect();
    if parts.len() > 3 {
        return Err(format!("\"{text}\" has too many parts. Write days separately, such as \"1 day + 2:30:00\"."));
    }
    if parts[1..].iter().any(|p| p.len() != 2) {
        return Err(format!("\"{text}\" needs two digits after each colon, such as 1:05 or 1:05:09."));
    }
    if parts[0].len() > 9 || decimals.is_some_and(|d| d.len() > 6) {
        return Err(format!("\"{}\" has too many digits. Use at most 9 before the colon and 6 decimals.", gizza_ai_number_text::shorten(text, 24)));
    }
    let n: Vec<i64> = parts.iter().map(|p| p.parse().unwrap_or(0)).collect();
    if n[1..].iter().any(|&p| p > 59) {
        return Err(format!("\"{text}\" has more than 59 after a colon. Use 00 to 59, or write it with units, such as \"1 h 75 min\"."));
    }
    Ok(Colon {
        first: n[0],
        second: n[1],
        third: n.get(2).copied(),
        fraction: decimals.map(|d| exact(&format!("0.{d}"))),
        hours: false,
        short: parts[0].len() <= 2,
    })
}

impl Colon {
    fn seconds_of_day(&self) -> i64 {
        self.first * 3600 + self.second * 60 + self.third.unwrap_or(0)
    }
}

/// A 24-hour time without a colon: `1945`
fn four_digits(text: &str) -> Option<i64> {
    if text.len() != 4 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: i64 = text.parse().ok()?;
    let (h, m) = (n / 100, n % 100);
    (h < 24 && m < 60 || n == 2400).then_some(h * 3600 + m * 60)
}

fn twelve_hour(text: &str, pm: bool) -> Result<i64, String> {
    let bad = || format!("\"{text}\" with am or pm is not a clock time. Write the hour as 1 to 12, such as 7 PM, 7:45 PM or 12:30 AM, or leave out am and pm for 24-hour times such as 19:45.");
    let (hour, rest) = text.split_once([':', '.']).unwrap_or((text, ""));
    let parts: Vec<&str> = if rest.is_empty() { vec![] } else { rest.split(':').collect() };
    if hour.is_empty() || hour.len() > 2 || parts.len() > 2 || parts.iter().any(|p| p.len() != 2) {
        return Err(bad());
    }
    let h: i64 = hour.parse().map_err(|_| bad())?;
    let mut seconds = h % 12 * 3600 + if pm { 12 * 3600 } else { 0 };
    for (part, size) in parts.iter().zip([60, 1]) {
        let n: i64 = part.parse().map_err(|_| bad())?;
        if n > 59 {
            return Err(bad());
        }
        seconds += n * size;
    }
    if !(1..=12).contains(&h) {
        return Err(bad());
    }
    Ok(seconds)
}

/// Numbers with units from `at` on: `2h 15m`, `1.5 h`, `7h45`.
fn units(tokens: &[Token], at: usize) -> Result<(Shape, usize), String> {
    let mut i = at;
    let mut total = int(0);
    let mut last = i64::MAX;
    let mut parts = 0;
    let mut days = false;
    let mut decimal = false;
    let mut first = None;
    let mut note = None;
    while let Some(t) = tokens.get(i).filter(|t| t.kind == Kind::Number) {
        let text = t.text;
        let Some(Kind::Word(word)) = tokens.get(i + 1).map(|t| &t.kind) else {
            // 7h45
            if last == 3600 && parts == 1 && !decimal && text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit()) {
                let minutes: i64 = text.parse().unwrap_or(0);
                if minutes > 59 {
                    return Err(format!("\"{text}\" after the hours is more than 59 minutes. Add the unit: \"{text} min\"."));
                }
                let hours = total / int(3600);
                let hours = i64::try_from(hours.to_integer()).map_err(|_| too_large())?;
                return Ok((Shape::HourForm { hours, minutes }, i + 1));
            }
            return Err(format!("\"{text}\" has no unit. Write it as in \"2 h 15 min\" or \"2h 15m 30s\", and put + or a comma between two values."));
        };
        let Some(size) = unit(word) else {
            return Err(unknown(word));
        };
        if size >= last {
            return Err(format!("\"{} {word}\" follows a unit that is not larger. Write units from large to small, once each (\"2 h 15 min\"), and put + or a comma between two values.", text));
        }
        if decimal {
            return Err("only the last number of a value can have decimals. Write 1 h 30 min or 1.5 h.".into());
        }
        if size == 3600 && text.len() == 4 && text.starts_with('0') && !text.contains('.') {
            return Err(format!("\"{text} {word}\" looks like a clock time. Write it as {}:{} without the unit.", &text[..2], &text[2..]));
        }
        let (n, thousands) = number(text)?;
        note = note.or(thousands.map(|t| point_note(&format!("{text} {word}"), &format!("{t} {word}"))));
        decimal = text.contains('.');
        total += n * int(size);
        if total > int(MAX_SECONDS) {
            return Err(too_large());
        }
        first = (size == 3600).then(|| text.to_string());
        last = size;
        days |= size >= DAY;
        parts += 1;
        i += 2;
        // `1 hour 30 minutes and 15 seconds`
        let is_word = |i: usize, known: fn(&str) -> bool| matches!(tokens.get(i).map(|t| &t.kind), Some(Kind::Word(w)) if known(w));
        if is_word(i, |w| w == "and") && tokens.get(i + 1).is_some_and(|t| t.kind == Kind::Number) && is_word(i + 2, is_unit) {
            i += 1;
        }
    }
    let hours_only = if parts == 1 { first } else { None };
    Ok((Shape::Units { seconds: total, hours_only, note, days }, i))
}

pub fn too_large() -> String {
    "a time is too large. The limit is 1,000,000,000,000 seconds (about 277 million hours).".into()
}

/// The note for `1.500`
pub fn point_note(text: &str, thousands: &str) -> String {
    format!("The point in {text} was read as a decimal point. If it separates thousands, write {thousands}.")
}

pub fn unknown(word: &str) -> String {
    match word {
        "and" => return "\"and\" can only join the units of one duration, such as 1 h 30 min and 15 s. Between two values, write + to add them or \"to\" for the time between them.".into(),
        "p" | "pt" => return "durations such as PT1H30M (ISO 8601) are not read here. Write 1 h 30 min.".into(),
        _ if is_day_name(word) => return format!("the day name \"{word}\" can only stand at the start of a line, before the first time, as in \"Mon 9:00 to 17:30\". For the same hours on more days, write \"9:00 to 17:30 × 5\". For a time more than one day later, add the days: \"9:00 to 17:30 + 1 day\"."),
        _ => {}
    }
    if is_unit(word) || matches!(word, "am" | "pm") {
        return format!("there is no number in front of \"{word}\". Write for example 2h 15m or 9:15 PM, and leave out headings.");
    }
    let word = gizza_ai_number_text::shorten(word, 30);
    format!("\"{word}\" is not a unit or word that is known here. Use w, d, h, min or s for durations (2h 15m), am, pm, noon or midnight for clock times, and \"to\" between two clock times. Leave out names, dates and remarks.")
}

/// Reads the value that starts at token `at`. Gives it with the position after it.
pub fn value(line: &str, tokens: &[Token], at: usize) -> Result<(Value, usize), String> {
    let t = &tokens[at];
    let next = tokens.get(at + 1).and_then(|t| match &t.kind {
        Kind::Word(w) => Some(w.as_str()),
        _ => None,
    });
    let (shape, end) = match (&t.kind, next) {
        (Kind::Word(w), _) if w == "noon" => (Shape::Clock(DAY / 2), at + 1),
        (Kind::Word(w), _) if w == "midnight" => (Shape::Clock(0), at + 1),
        (Kind::Word(w), _) => return Err(unknown(w)),
        (Kind::Number | Kind::Colon, Some(w @ ("am" | "pm"))) => (Shape::Clock(twelve_hour(t.text, w == "pm")?), at + 2),
        (Kind::Number, Some(w @ ("noon" | "midnight"))) if t.text == "12" => (Shape::Clock(if w == "noon" { DAY / 2 } else { 0 }), at + 2),
        (Kind::Colon, None) => (Shape::Colon(colon(t.text)?), at + 1),
        (Kind::Colon, Some(w)) if unit(w).is_none() && !tokens[at + 1].space_before && w != "and" => {
            return Err(format!("\"{}{}\" has letters after the number that are not a unit. Write a time such as 1:30, 1:30 h or 9:15 PM.", t.text, tokens[at + 1].text));
        }
        (Kind::Colon, Some(w)) => {
            if unit(w).is_none() {
                return Err(unknown(w));
            }
            let c = colon(t.text)?;
            match unit(w) {
                Some(3600) => (Shape::Colon(Colon { hours: true, ..c }), at + 2),
                _ => return Err(format!("\"{} {w}\" mixes two forms. Write it with units, such as \"1 min 30 s\" or \"1 h 30 min\".", t.text)),
            }
        }
        (Kind::Number, Some(_)) => units(tokens, at)?,
        (Kind::Number, None) => {
            let (value, thousands) = number(t.text)?;
            (Shape::Number { value, thousands }, at + 1)
        }
        (Kind::Op(_) | Kind::Separator, _) => return Err(format!("there is no time before or after \"{}\". Write a time on both sides, such as 1:30 + 2:45.", t.text)),
    };
    let (start, stop) = (t.start, tokens[end - 1].end);
    Ok((Value { text: line[start..stop].to_string(), shape, start, end: stop }, end))
}

impl Value {
    /// Written with units, so it cannot be a clock time
    pub fn has_units(&self) -> bool {
        matches!(self.shape, Shape::Units { .. } | Shape::HourForm { .. })
    }

    /// Can only be a clock time: with am or pm, or `1945`
    pub fn surely_clock(&self) -> bool {
        match self.shape {
            Shape::Clock(_) => true,
            Shape::Number { .. } => self.four_digits().is_some(),
            _ => false,
        }
    }

    pub fn four_digits(&self) -> Option<i64> {
        four_digits(&self.text)
    }

    pub fn is_colon(&self) -> bool {
        matches!(self.shape, Shape::Colon(_))
    }

    /// `1:30`, which is h:mm or mm:ss
    pub fn two_parts(&self) -> bool {
        matches!(&self.shape, Shape::Colon(c) if c.third.is_none() && !c.hours)
    }

    /// The seconds after midnight, if `9:00` or `7h45` can be a clock time. 24:00 is one
    /// only as the end of a range.
    pub fn maybe_clock(&self, minutes_seconds: bool) -> Option<i64> {
        let s = match &self.shape {
            Shape::Colon(c) if c.hours || c.fraction.is_some() || !c.short => return None,
            Shape::Colon(c) if c.third.is_none() && minutes_seconds => return None,
            Shape::Colon(c) => c.seconds_of_day(),
            Shape::HourForm { hours, minutes } if *hours <= 24 => hours * 3600 + minutes * 60,
            _ => return None,
        };
        (s <= DAY).then_some(s)
    }

    pub fn clock(&self) -> Result<i64, String> {
        if let Shape::Clock(s) = self.shape {
            return Ok(s);
        }
        if let Some(s) = self.maybe_clock(false).or(self.four_digits()) {
            return Ok(s);
        }
        let text = &self.text;
        Err(match self.shape {
            Shape::Colon(_) | Shape::HourForm { .. } => format!("\"{text}\" is not a clock time. A clock time goes from 0:00 to 23:59, without decimals or units."),
            Shape::Number { .. } => format!("\"{text}\" is not a clear clock time. Write 9:00, 17:30, 0900, 9 AM or 9:30 PM."),
            _ => format!("\"{text}\" is a duration, not a clock time. Write clock times such as 9:00 or 9 PM."),
        })
    }

    /// `9`, `17` or `17.30`, which are not accepted as clock times but are meant as such
    /// next to "to". For suggestions only.
    pub fn loose_clock(&self) -> Option<i64> {
        if let Ok(s) = self.clock() {
            return Some(s);
        }
        let Shape::Number { .. } = self.shape else { return None };
        let (h, m) = self.text.split_once('.').unwrap_or((&self.text, "00"));
        if h.is_empty() || h.len() > 2 || m.len() != 2 {
            return None;
        }
        let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
        (m < 60 && h * 60 + m <= 24 * 60).then_some(h * 3600 + m * 60)
    }

    /// The hour is 1 to 12 and nothing says which half of the day it is.
    pub fn half_unknown(&self) -> bool {
        !matches!(self.shape, Shape::Clock(_)) && self.clock().is_ok_and(|s| (3600..13 * 3600).contains(&s))
    }

    pub fn has_half(&self) -> bool {
        matches!(self.shape, Shape::Clock(_))
    }

    /// The seconds of a duration
    pub fn duration(&self, minutes_seconds: bool) -> Result<Q, String> {
        let text = &self.text;
        let seconds = match &self.shape {
            Shape::Clock(_) => return Err(format!("\"{text}\" is a clock time, not a duration. In the mode auto, write \"9:15 PM to 6:40 AM\" for the time between two of them, or add durations to one or subtract them from it, on one line: \"9:15 PM + 1:30\".")),
            Shape::Colon(c) => {
                let two_as_minutes = c.third.is_none() && minutes_seconds && !c.hours;
                if c.fraction.is_some() && c.third.is_none() && !two_as_minutes {
                    return Err(format!("\"{text}\" has decimals after the minutes. Write h:mm:ss, such as 0:01:30.5, or choose mm:ss as the colon format (colon_format)."));
                }
                let whole = if two_as_minutes { c.first * 60 + c.second } else { c.seconds_of_day() };
                int(whole) + c.fraction.clone().unwrap_or_else(|| int(0))
            }
            Shape::HourForm { hours, minutes } => int(hours * 3600 + minutes * 60),
            Shape::Units { seconds, .. } => seconds.clone(),
            Shape::Number { value, .. } if text.contains('.') => value * int(3600),
            Shape::Number { .. } => {
                let clock = match self.four_digits() {
                    Some(_) => format!(" As a clock time, write {}:{}.", &text[..2], &text[2..]),
                    None => String::new(),
                };
                return Err(format!("\"{text}\" has no unit. Write \"{text} min\", \"{text} h\" or \"{text} s\".{clock}"));
            }
        };
        if seconds > int(MAX_SECONDS) {
            return Err(too_large());
        }
        Ok(seconds)
    }
}
