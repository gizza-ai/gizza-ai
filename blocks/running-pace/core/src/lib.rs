//! Running pace, time or distance from the other two, with even splits.
//!
//! Distances are whole micrometres, times whole milliseconds, and a pace is the
//! fraction time / distance, so every unit is exact and only displayed values are
//! rounded (halves up).
mod parse;
#[cfg(test)]
mod tests;

use parse::{Pace, Time};

pub const MAX_CHARS: usize = 100;
pub const MAX_SPLITS: u128 = 500;
/// `auto` takes a longer split instead of listing more than this.
const AUTO_SPLITS: u128 = 100;
pub const SPLITS: [&str; 10] = ["auto", "none", "200m", "400m", "800m", "1km", "5km", "10km", "1mi", "5mi"];

pub(crate) const M: u128 = 1_000_000;
pub(crate) const KM: u128 = 1000 * M;
/// International mile, 1609.344 m exactly.
pub(crate) const MILE: u128 = 1_609_344_000;
pub(crate) const YARD: u128 = 914_400;
/// World Athletics: 42.195 km.
pub(crate) const MARATHON: u128 = 42_195 * M;
pub(crate) const HALF: u128 = MARATHON / 2;
pub(crate) const MIN_DISTANCE: u128 = 50 * M;
pub(crate) const MAX_DISTANCE: u128 = 5000 * KM;
pub(crate) const HOUR: u128 = 3_600_000;
const MAX_TIME: u128 = 2000 * HOUR;

const RACES: [(&str, u128); 6] =
    [("1 km", KM), ("1 mile", MILE), ("5K", 5 * KM), ("10K", 10 * KM), ("Half marathon", HALF), ("Marathon", MARATHON)];

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub distance: String,
    pub time: String,
    pub seconds: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Length {
    pub text: String,
    pub km: f64,
    pub miles: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Splits {
    pub every: String,
    /// Time for one full split.
    pub each: String,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone)]
pub struct Answer {
    /// "pace", "time", "distance" or "conversion".
    pub solved_for: &'static str,
    pub pace_per_km: String,
    pub pace_per_mile: String,
    pub pace_per_400m: String,
    pub seconds_per_km: f64,
    pub seconds_per_mile: f64,
    pub kmh: f64,
    pub mph: f64,
    pub mps: f64,
    pub time: Option<(String, f64)>,
    pub distance: Option<Length>,
    pub splits: Option<Splits>,
    pub races: Vec<Row>,
    pub notes: Vec<String>,
}

/// a / b, rounded half up.
fn div(a: u128, b: u128) -> u128 {
    (2 * a + b) / (2 * b)
}

/// n / d as a number with at most `digits` decimals.
fn decimal(n: u128, d: u128, digits: u32) -> f64 {
    let scale = 10u128.pow(digits);
    div(n * scale, d) as f64 / scale as f64
}

/// n / d milliseconds as m:ss or h:mm:ss, with at most `digits` decimals.
fn clock(n: u128, d: u128, digits: u32) -> String {
    let scale = 10u128.pow(digits);
    let units = div(n * scale, d * 1000);
    let (total, fraction) = (units / scale, units % scale);
    let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
    let mut text = if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") };
    if fraction > 0 {
        let f = format!("{fraction:0width$}", width = digits as usize);
        text.push('.');
        text.push_str(f.trim_end_matches('0'));
    }
    text
}

/// The number in a distance label, with at most 3 decimals: "42.195".
fn count(um: u128, unit: u128) -> String {
    decimal(um, unit, 3).to_string()
}

struct Speed {
    ms: u128,
    um: u128,
}

impl Speed {
    /// km/h as a fraction.
    fn kmh(&self) -> (u128, u128) {
        (self.um * HOUR, self.ms * KM)
    }
    fn above(&self, limit: u128) -> bool {
        let (n, d) = self.kmh();
        n > limit * d
    }
    fn check(&self, hint: &str) -> Result<(), String> {
        let (n, d) = self.kmh();
        let kmh = decimal(n, d, 2);
        if self.above(100) {
            return Err(format!("That is {kmh} km/h, which is above the limit of 100 km/h. {hint}"));
        }
        if 2 * n < d {
            return Err(format!("That is {kmh} km/h, which is below the limit of 0.5 km/h. {hint}"));
        }
        Ok(())
    }
}

/// "3:45" is minutes and seconds unless that is impossible for the distance.
fn time_for_distance(t: &Time, um: u128, notes: &mut Vec<String>) -> Result<u128, String> {
    let Some(hours) = t.as_hours else { return Ok(t.ms) };
    let short = Speed { ms: t.ms.max(1), um };
    if t.ms > 0 && !short.above(45) {
        return Ok(t.ms);
    }
    let text = &t.text;
    if t.ms > 0 && !short.above(100) {
        return Err(format!(
            "The time \"{text}\" could be {} or {}. Write {} or {}.",
            spoken(t.ms), spoken(hours), full(t.ms), full(hours)
        ));
    }
    notes.push(format!(
        "The time \"{text}\" was read as {}, because {} is too fast for this distance. Write {} for the shorter time.",
        spoken(hours), spoken(t.ms), full(t.ms)
    ));
    Ok(hours)
}

/// Without a distance nothing shows which reading is meant.
fn time_alone(t: &Time, notes: &mut Vec<String>) -> Result<u128, String> {
    let Some(hours) = t.as_hours else { return Ok(t.ms) };
    if hours < 10 * HOUR {
        return Err(format!(
            "The time \"{}\" could be {} or {}. Write {} or {}.",
            t.text, spoken(t.ms), spoken(hours), full(t.ms), full(hours)
        ));
    }
    if hours < 25 * HOUR {
        notes.push(format!("The time \"{}\" was read as {}. Write {} for {}.", t.text, spoken(t.ms), full(hours), spoken(hours)));
    }
    Ok(t.ms)
}

/// 0:03:45
fn full(ms: u128) -> String {
    let s = ms / 1000;
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// "3 min 45 s"; only for whole seconds.
fn spoken(ms: u128) -> String {
    let s = ms / 1000;
    let parts: Vec<String> = [(s / 3600, "h"), (s / 60 % 60, "min"), (s % 60, "s")]
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, unit)| format!("{n} {unit}"))
        .collect();
    if parts.is_empty() { "0 s".into() } else { parts.join(" ") }
}

/// All three were given: they must match to 0.2%, about the rounding of a pace to
/// whole seconds.
fn agree(run: &Speed, pace: &Pace, text: &str) -> Result<(), String> {
    let (expected, entered) = (pace.ms * run.um, run.ms * pace.um);
    if expected.abs_diff(entered) * 500 <= entered {
        return Ok(());
    }
    Err(format!(
        "The distance, time and pace do not agree: at {text} this distance takes {}, not {}. Leave out the one you want to calculate.",
        clock(expected, pace.um, 0),
        clock(run.ms, 1, 0)
    ))
}

/// Two of distance, time and pace, or a pace alone to convert it.
pub fn calculate(distance: &str, time: &str, pace: &str, splits: &str) -> Result<Answer, String> {
    let mut notes = Vec::new();
    let split = split_option(splits)?;
    let given = |s: &str| !s.trim().is_empty();
    let hint = "Check the distance and the time. Times are hours:minutes:seconds, as in 1:45:00, or minutes:seconds, as in 25:30.";
    let (solved_for, speed, um, ms, miles, fraction) = match (given(distance), given(time), given(pace)) {
        (true, true, with_pace) => {
            let d = parse::distance(distance, &mut notes)?;
            let t = parse::time(time, &mut notes)?;
            let ms = positive_time(time_for_distance(&t, d.um, &mut notes)?)?;
            let speed = Speed { ms, um: d.um };
            speed.check(hint)?;
            if with_pace {
                agree(&speed, &pace_of(pace, &mut notes)?, pace.trim())?;
                notes.push("The distance, time and pace agree. The result is calculated from the distance and the time.".into());
            }
            ("pace", speed, Some(d.um), Some((ms, 1)), d.miles.unwrap_or(false), t.fraction)
        }
        (true, false, true) => {
            let d = parse::distance(distance, &mut notes)?;
            let p = pace_of(pace, &mut notes)?;
            // The exact time is (ms × distance) / um milliseconds.
            let t = (p.ms * d.um, p.um);
            if t.0 > MAX_TIME * t.1 {
                return Err("The time would be over the limit of 2000 hours. Enter a shorter distance or a faster pace.".into());
            }
            ("time", Speed { ms: p.ms, um: p.um }, Some(d.um), Some(t), d.miles.unwrap_or(p.miles), p.fraction)
        }
        (false, true, true) => {
            let t = parse::time(time, &mut notes)?;
            let p = pace_of(pace, &mut notes)?;
            let ms = positive_time(time_alone(&t, &mut notes)?)?;
            let um = div(ms * p.um, p.ms);
            if !(MIN_DISTANCE..=MAX_DISTANCE).contains(&um) {
                return Err(format!(
                    "The distance would be {} km. It must be from 50 m to 5000 km. Check the time: 25:30 is minutes and seconds, 1:45:00 is hours, minutes and seconds.",
                    count(um, KM)
                ));
            }
            ("distance", Speed { ms: p.ms, um: p.um }, Some(um), Some((ms, 1)), p.miles, t.fraction)
        }
        (false, false, true) => {
            let p = pace_of(pace, &mut notes)?;
            ("conversion", Speed { ms: p.ms, um: p.um }, None, None, p.miles, p.fraction)
        }
        (true, false, false) => return Err("Also enter the time, to get the pace, or the pace, to get the time.".into()),
        (false, true, false) => return Err("Also enter the distance, to get the pace, or the pace, to get the distance.".into()),
        (false, false, false) => {
            return Err("Enter two of distance, time and pace, for example distance \"10 km\" and time \"50:00\", or only a pace such as \"5:00/km\" to convert it.".into())
        }
    };
    if speed.above(45) {
        notes.push("This is faster than any runner: the top speed measured in a sprint is about 45 km/h.".into());
    }

    let at = |um: u128| (speed.ms * um, speed.um);
    // Whole seconds, but hundredths for short runs and if they were entered.
    let digits = |(n, d): (u128, u128)| if fraction || n < 600_000 * d { 2 } else { 0 };
    let row = |label: String, um: u128, digits: u32| {
        let (n, d) = at(um);
        Row { distance: label, time: clock(n, d, digits), seconds: decimal(n, d * 1000, 2) }
    };
    let (kn, kd) = at(KM);
    let (mn, md) = at(MILE);
    let (ln, ld) = at(400 * M);

    if let (Some(um), "pace") = (um, solved_for) {
        let (unit, name, (n, d)) = if miles { (MILE, "mile", (mn, md)) } else { (KM, "km", (kn, kd)) };
        let whole = div(n, d * 1000).max(1) * 1000;
        let finish = clock(whole * um, unit, 0);
        if digits((speed.ms, 1)) == 0 && finish != clock(speed.ms, 1, 0) {
            notes.push(format!("The pace is rounded to whole seconds. At exactly {} per {name} the time would be {finish}.", clock(whole, 1, 0)));
        }
    }

    let splits = match um {
        Some(total) => split_rows(split, total, miles)?.map(|(step, marks)| {
            let d = digits(at(total));
            let (n, den) = at(step.0);
            Splits {
                every: format!("{} {}", step.0 / step.1, step.2),
                each: clock(n, den, digits((n, den))),
                rows: marks.into_iter().map(|um| row(format!("{} {}", count(um, step.1), step.2), um, d)).collect(),
            }
        }),
        None => None,
    };
    let (sn, sd) = speed.kmh();
    Ok(Answer {
        solved_for,
        pace_per_km: clock(kn, kd, 0),
        pace_per_mile: clock(mn, md, 0),
        pace_per_400m: clock(ln, ld, 1),
        seconds_per_km: decimal(kn, kd * 1000, 2),
        seconds_per_mile: decimal(mn, md * 1000, 2),
        kmh: decimal(sn, sd, 2),
        mph: decimal(speed.um * HOUR, speed.ms * MILE, 2),
        mps: decimal(speed.um * 1000, speed.ms * M, 2),
        time: ms.map(|t| (clock(t.0, t.1, digits(t)), decimal(t.0, t.1 * 1000, 2))),
        distance: um.map(|um| Length {
            text: if miles { format!("{} mi", count(um, MILE)) } else { format!("{} km", count(um, KM)) },
            km: decimal(um, KM, 4),
            miles: decimal(um, MILE, 4),
        }),
        splits,
        races: RACES.iter().map(|&(name, um)| row(name.into(), um, 0)).collect(),
        notes,
    })
}

fn positive_time(ms: u128) -> Result<u128, String> {
    match ms {
        0 => Err("The time must be above 0.".into()),
        ms if ms > MAX_TIME => Err("The time must be at most 2000 hours.".into()),
        ms => Ok(ms),
    }
}

fn pace_of(text: &str, notes: &mut Vec<String>) -> Result<Pace, String> {
    let p = parse::pace(text, notes)?;
    if p.ms == 0 || p.um == 0 {
        return Err("The pace must be above 0.".into());
    }
    Speed { ms: p.ms, um: p.um }.check("Check the pace, for example 5:00/km, 8:03/mi or 12 km/h.")?;
    Ok(p)
}

/// Length, unit and unit name of a split.
type Step = (u128, u128, &'static str);

enum Split {
    Auto,
    None,
    Every(Step),
}

fn split_option(s: &str) -> Result<Split, String> {
    let key: String = s.chars().take(MAX_CHARS).filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
    Ok(match key.as_str() {
        "" | "auto" => Split::Auto,
        "none" => Split::None,
        "200m" => Split::Every((200 * M, M, "m")),
        "400m" => Split::Every((400 * M, M, "m")),
        "800m" => Split::Every((800 * M, M, "m")),
        "1km" => Split::Every((KM, KM, "km")),
        "5km" => Split::Every((5 * KM, KM, "km")),
        "10km" => Split::Every((10 * KM, KM, "km")),
        "1mi" => Split::Every((MILE, MILE, "mi")),
        "5mi" => Split::Every((5 * MILE, MILE, "mi")),
        _ => return Err(format!("splits must be one of {}.", SPLITS.join(", "))),
    })
}

fn split_rows(split: Split, total: u128, miles: bool) -> Result<Option<(Step, Vec<u128>)>, String> {
    let rows = |step: u128| total.div_ceil(step);
    let step = match split {
        Split::None => return Ok(None),
        Split::Auto if total < 3 * KM => (400 * M, M, "m"),
        Split::Auto => {
            let (unit, name) = if miles { (MILE, "mi") } else { (KM, "km") };
            let times = [1, 5, 10].into_iter().find(|n| rows(n * unit) <= AUTO_SPLITS).unwrap_or(50);
            (times * unit, unit, name)
        }
        Split::Every(step) => step,
    };
    if rows(step.0) > MAX_SPLITS {
        return Err(format!("That would be {} splits; the limit is {MAX_SPLITS}. Choose a longer split, or auto.", rows(step.0)));
    }
    Ok(Some((step, (1..=rows(step.0)).map(|i| (i * step.0).min(total)).collect())))
}

/// The answer as text for the page.
pub fn report(a: &Answer) -> String {
    let pace = format!("Pace: {} per km = {} per mile", a.pace_per_km, a.pace_per_mile);
    let time = a.time.as_ref().map(|t| format!("Time: {}", t.0));
    let distance = a.distance.as_ref().map(|d| format!("Distance: {} km = {} mi", d.km, d.miles));
    let mut lines = match a.solved_for {
        "time" => vec![time, distance, Some(pace)],
        "distance" => vec![distance, time, Some(pace)],
        _ => vec![Some(pace), time, distance],
    };
    lines.push(Some(format!("Speed: {} km/h = {} mph = {} m/s", a.kmh, a.mph, a.mps)));
    lines.push(Some(format!("400 m lap: {}", a.pace_per_400m)));
    let mut out: Vec<String> = lines.into_iter().flatten().collect();
    if !a.notes.is_empty() {
        out.push(String::new());
        out.extend(a.notes.iter().map(|n| format!("Note: {n}")));
    }
    if let Some(s) = &a.splits {
        out.push(format!("\nEven splits, {} per {}:", s.each, s.every));
        table(&s.rows, &mut out);
    }
    out.push("\nThe same pace over other distances (not a race prediction):".into());
    table(&a.races, &mut out);
    out.join("\n")
}

fn table(rows: &[Row], out: &mut Vec<String>) {
    let width = |f: fn(&Row) -> &String| rows.iter().map(|r| f(r).chars().count()).max().unwrap_or(0).min(80);
    let (d, t) = (width(|r| &r.distance), width(|r| &r.time));
    out.extend(rows.iter().map(|r| format!("{:<d$}  {:>t$}", r.distance, r.time)));
}
