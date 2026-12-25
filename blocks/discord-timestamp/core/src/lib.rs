//! gizza-ai/discord-timestamp core: a date and time, a Unix number or an existing code in,
//! all of Discord's timestamp codes out. The caller supplies the current time.
mod parse;
#[cfg(test)]
mod tests;
mod zone;

use jiff::{civil, tz, Timestamp};
use parse::Moment;
use serde::Serialize;
use zone::Zone;

pub const MAX_CHARS: usize = 200;
/// From here on every country's dates could be Gregorian; the end is one year inside what jiff can hold.
pub const MIN_YEAR: i64 = 1600;
pub const MAX_YEAR: i64 = 9998;
/// 1600-01-01 00:00:00 and 9998-12-31 23:59:59 UTC.
const MIN_UNIX: i64 = -11_676_096_000;
const MAX_UNIX: i64 = 253_370_764_799;

/// Style letters as in the table "Timestamp Styles" of Discord's developer documentation,
/// https://docs.discord.com/developers/reference#message-formatting-timestamp-styles
pub const STYLES: [&str; 9] = ["F", "f", "D", "d", "T", "t", "S", "s", "R"];
const NAMES: [&str; 9] = [
    "Full date, short time", "Long date, short time", "Long date", "Short date", "Medium time", "Short time",
    "Short date, medium time", "Short date, short time", "Relative time",
];

/// An index into STYLES.
#[derive(Clone, Copy, PartialEq)]
struct Style(usize);

impl Style {
    /// What Discord uses for a code without a letter: f.
    const DEFAULT: Style = Style(1);

    fn from_letter(letter: &str) -> Option<Style> {
        STYLES.iter().position(|s| *s == letter).map(Style)
    }

    fn letters() -> String {
        STYLES.join(", ")
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Code {
    pub style: &'static str,
    pub name: &'static str,
    pub code: String,
    pub example: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Stamp {
    /// The code in the requested style.
    pub code: String,
    pub unix: i64,
    pub utc: String,
    /// The same moment in `timezone`, with its offset.
    pub local: String,
    pub timezone: String,
    pub codes: Vec<Code>,
    pub notes: Vec<String>,
}

/// Input in an error message, cut short.
fn quoted(s: &str) -> String {
    let short: String = s.chars().take(40).collect();
    if short.len() < s.len() { format!("\"{short}…\"") } else { format!("\"{short}\"") }
}

fn check_range(unix: i64) -> Result<i64, String> {
    match (MIN_UNIX..=MAX_UNIX).contains(&unix) {
        true => Ok(unix),
        false => Err(format!("this moment is outside the years {MIN_YEAR} to {MAX_YEAR}.")),
    }
}

fn timestamp(unix: i64) -> Result<Timestamp, String> {
    Timestamp::from_second(unix).map_err(|e| e.to_string())
}

fn clock(dt: civil::DateTime) -> String {
    dt.strftime("%Y-%m-%d %H:%M:%S").to_string()
}

/// The moment at which clocks in the zone show this time.
fn resolve(dt: civil::DateTime, zone: &Zone, notes: &mut Vec<String>) -> Result<i64, String> {
    let unix = |offset: tz::Offset| offset.to_timestamp(dt).map(|t| t.as_second()).map_err(|e| e.to_string());
    match zone.tz.to_ambiguous_timestamp(dt).offset() {
        tz::AmbiguousOffset::Unambiguous { offset } => unix(offset),
        tz::AmbiguousOffset::Gap { before, after } => {
            // With the offset from before the change the time lands after it, and the other way round.
            let (late, early) = (before.to_timestamp(dt), after.to_timestamp(dt));
            let (late, early) = (late.map_err(|e| e.to_string())?, early.map_err(|e| e.to_string())?);
            Err(format!(
                "{} does not exist in {}: the clocks go forward and skip it. Use {} or {}.",
                clock(dt), zone.name, clock(before.to_datetime(early)), clock(after.to_datetime(late))
            ))
        }
        tz::AmbiguousOffset::Fold { before, after } => {
            let (first, second) = (unix(before)?, unix(after)?);
            notes.push(format!(
                "{} happens twice in {}, because the clocks go back. The first one is used (UTC{}); the second one (UTC{}) is <t:{second}>.",
                clock(dt), zone.name, zone::offset_text(before.seconds()), zone::offset_text(after.seconds())
            ));
            Ok(first)
        }
    }
}

/// The largest unit, rounded, as in "in 3 days".
fn relative(unix: i64, now: i64) -> String {
    let distance = unix.abs_diff(now);
    let round = |unit: u64| (distance + unit / 2) / unit;
    let (n, unit) = if distance < 60 {
        (distance, "second")
    } else if round(60) < 60 {
        (round(60), "minute")
    } else if round(3600) < 24 {
        (round(3600), "hour")
    } else if round(86_400) < 30 {
        (round(86_400), "day")
    // Average lengths in the Gregorian calendar: 365.2425 days, and a twelfth of it.
    } else if round(2_629_746) < 12 {
        (round(2_629_746).max(1), "month")
    } else {
        (round(31_556_952).max(1), "year")
    };
    let s = if n == 1 { "" } else { "s" };
    match unix.cmp(&now) {
        std::cmp::Ordering::Equal => "now".to_string(),
        std::cmp::Ordering::Greater => format!("in {n} {unit}{s}"),
        std::cmp::Ordering::Less => format!("{n} {unit}{s} ago"),
    }
}

/// `timezone` and `style` may be blank for UTC and F. `now` is the current Unix time in seconds.
pub fn convert(datetime: &str, timezone: &str, style: &str, now: i64) -> Result<Stamp, String> {
    let style = match style.trim() {
        "" => Style(0),
        s => Style::from_letter(s).ok_or_else(|| {
            format!("style {} does not exist. Use one of {}; capitals matter.", quoted(s), Style::letters())
        })?,
    };
    let timezone = timezone.trim();
    let given = match timezone {
        "" => None,
        t if t.chars().count() > MAX_CHARS => return Err(format!("timezone is longer than {MAX_CHARS} characters.")),
        t => Some(zone::read_zone(t).unwrap_or_else(|| Err(zone::unknown_zone(t))).map_err(|e| format!("timezone: {e}"))?),
    };
    let utc = Zone::fixed(0);
    let base = given.as_ref().unwrap_or(&utc);
    let now_utc = timestamp(now)?;
    let now_local = base.tz.to_datetime(now_utc);
    let today = |written: Option<&Zone>| written.unwrap_or(base).tz.to_datetime(now_utc).date();

    let mut notes = Vec::new();
    let mut written_zone = None;
    let unix = match parse::read(datetime, &today, &mut notes)? {
        Moment::Unix(unix, pasted) => {
            if let Some(pasted) = pasted {
                notes.push(format!("The code you entered has the style {} ({}).", STYLES[pasted.0], NAMES[pasted.0].to_lowercase()));
            }
            unix
        }
        Moment::FromNow { days, seconds } => {
            let too_far = || format!("this moment is outside the years {MIN_YEAR} to {MAX_YEAR}.");
            let start = match days {
                0 => now,
                _ => {
                    // The same clock time on another day, which is not always 24 hours away.
                    let day = jiff::Span::new().try_days(days).ok().and_then(|s| now_local.checked_add(s).ok()).ok_or_else(too_far)?;
                    let moment = base.tz.to_ambiguous_timestamp(day).compatible().map_err(|_| too_far())?.as_second();
                    if moment - now != days * 86_400 {
                        notes.push(format!(
                            "The clocks in {} change in between, so days were counted by the calendar: the same time of day, not a multiple of 24 hours.",
                            base.name
                        ));
                    }
                    moment
                }
            };
            notes.push(format!("Counted from the current time, {} in {}.", clock(now_local), base.name));
            check_range(start.saturating_add(seconds))?
        }
        Moment::Clock { date, time, zone } => {
            let dt = date.to_datetime(time);
            let unix = resolve(dt, zone.as_ref().unwrap_or(base), &mut notes)?;
            match (&zone, &given) {
                (None, None) => notes.push("No time zone was given, so the time was read as UTC.".to_string()),
                (Some(z), Some(g)) if z.name != g.name => {
                    notes.push(format!("The time was read in {}, as written with it, and not in {}.", z.name, g.name));
                }
                _ => {}
            }
            notes.extend(zone::reversed_sign(zone.as_ref().unwrap_or(base), unix));
            written_zone = zone;
            check_range(unix)?
        }
    };

    let shown = given.or(written_zone).unwrap_or(utc);
    let moment = timestamp(unix)?;
    let offset = shown.tz.to_offset(moment);
    let dt = offset.to_datetime(moment);
    // The formats are those of the examples in Discord's documentation.
    let f = |format: &str| dt.strftime(format).to_string();
    let example = |letter: &str| match letter {
        "F" => f("%A, %B %-d, %Y at %H:%M"),
        "f" => f("%B %-d, %Y at %H:%M"),
        "D" => f("%B %-d, %Y"),
        "d" => f("%d/%m/%Y"),
        "T" => f("%H:%M:%S"),
        "t" => f("%H:%M"),
        "S" => f("%d/%m/%Y, %H:%M:%S"),
        "s" => f("%d/%m/%Y, %H:%M"),
        _ => relative(unix, now),
    };
    let codes: Vec<Code> = STYLES
        .into_iter()
        .zip(NAMES)
        .map(|(style, name)| Code { style, name, code: format!("<t:{unix}:{style}>"), example: example(style) })
        .collect();
    Ok(Stamp {
        code: codes[style.0].code.clone(),
        unix,
        utc: moment.strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
        local: format!("{}{}", dt.strftime("%Y-%m-%dT%H:%M:%S"), zone::offset_text(offset.seconds())),
        timezone: shown.name,
        codes,
        notes,
    })
}
