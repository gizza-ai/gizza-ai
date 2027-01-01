//! Swim pace per 100 m and 100 yd, time or distance from the other two, even
//! splits, and critical swim speed (CSS) from a 400 and a 200 time trial.
//!
//! Distances are whole micrometres, times whole milliseconds, and a pace is the
//! fraction time / distance, so every unit is exact (1 yd = 0.9144 m) and only
//! displayed values are rounded (halves up).
mod parse;
#[cfg(test)]
mod tests;

use parse::{Pace, Time};

pub const MAX_CHARS: usize = 100;
pub const MAX_SPLITS: u128 = 500;
pub const POOLS: [&str; 4] = ["none", "25yd", "25m", "50m"];
pub const SPLITS: [&str; 9] = ["auto", "none", "length", "50", "100", "200", "400", "500", "1000"];

pub(crate) const M: u128 = 1_000_000;
pub(crate) const KM: u128 = 1000 * M;
/// International mile, 1609.344 m = 1760 yd exactly.
pub(crate) const MILE: u128 = 1_609_344_000;
/// International yard, 0.9144 m exactly.
pub(crate) const YARD: u128 = 914_400;
pub(crate) const MIN_DISTANCE: u128 = 10 * M;
pub(crate) const MAX_DISTANCE: u128 = 200 * KM;
pub(crate) const HOUR: u128 = 3_600_000;
const MAX_TIME: u128 = 240 * HOUR;

const METRIC: [(&str, u128); 8] = [
    ("100 m", 100 * M), ("200 m", 200 * M), ("400 m", 400 * M), ("800 m", 800 * M),
    ("1500 m", 1500 * M), ("1.9 km", 1900 * M), ("3.8 km", 3800 * M), ("10 km", 10 * KM),
];
const YARDS: [(&str, u128); 8] = [
    ("100 yd", 100 * YARD), ("200 yd", 200 * YARD), ("500 yd", 500 * YARD), ("1000 yd", 1000 * YARD),
    ("1650 yd", 1650 * YARD), ("1 mi (1760 yd)", MILE), ("1.2 mi", 12 * MILE / 10), ("2.4 mi", 24 * MILE / 10),
];

/// Everything as entered; empty fields are not used.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input<'a> {
    pub pace: &'a str,
    pub distance: &'a str,
    pub time: &'a str,
    pub pool: &'a str,
    pub splits: &'a str,
    pub time_400: &'a str,
    pub time_200: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Pool {
    /// One length.
    um: u128,
    yards: bool,
    name: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub distance: String,
    pub time: String,
    pub seconds: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Length {
    pub metres: f64,
    pub yards: f64,
    /// Pool lengths, if a pool is chosen.
    pub lengths: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Splits {
    pub every: String,
    /// Time for one full split.
    pub each: String,
    pub rows: Vec<Row>,
}

/// One speed in every form.
#[derive(Debug, Clone, PartialEq)]
pub struct Rates {
    pub per_100m: String,
    pub per_100yd: String,
    pub seconds_per_100m: f64,
    pub seconds_per_100yd: f64,
    pub per_length: Option<String>,
    pub mps: f64,
    pub kmh: f64,
    pub mph: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Css {
    /// "m" or "yd": the trials were 400 and 200 of these.
    pub unit: &'static str,
    pub rates: Rates,
    /// Pace of each trial per 100 of `unit`.
    pub pace_400: String,
    pub pace_200: String,
}

#[derive(Debug, Clone)]
pub struct Answer {
    /// "pace", "time", "distance", "conversion" or "css".
    pub solved_for: &'static str,
    /// Yards come first.
    pub yards: bool,
    pub pool: Option<&'static str>,
    pub rates: Rates,
    pub time: Option<(String, f64)>,
    pub distance: Option<Length>,
    pub css: Option<Css>,
    pub splits: Option<Splits>,
    pub same_pace: Vec<Row>,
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

/// The number in a distance label, with at most 2 decimals.
fn count(um: u128, unit: u128) -> String {
    decimal(um, unit, 2).to_string()
}

fn unit_of(yards: bool) -> (u128, &'static str) {
    if yards { (YARD, "yd") } else { (M, "m") }
}

#[derive(Clone, Copy)]
struct Speed {
    ms: u128,
    um: u128,
}

impl Speed {
    /// Compares with a limit in cm/s. 1 um/ms is 1 mm/s.
    fn above(&self, cm: u128) -> bool {
        self.um > 10 * cm * self.ms
    }
    fn below(&self, cm: u128) -> bool {
        self.um < 10 * cm * self.ms
    }
    /// Time for a distance, as a fraction of milliseconds.
    fn at(&self, um: u128) -> (u128, u128) {
        (self.ms * um, self.um)
    }
    fn check(&self, hint: &str) -> Result<(), String> {
        let mps = decimal(self.um, self.ms * 1000, 2);
        let (n, d) = self.at(100 * M);
        let pace = clock(n, d, 1);
        if self.above(400) {
            return Err(format!("That is {pace} per 100 m ({mps} m/s), which is above the limit of 4 m/s. {hint}"));
        }
        if self.below(10) {
            return Err(format!("That is {pace} per 100 m, which is below the limit of 0.1 m/s. {hint}"));
        }
        Ok(())
    }
    fn rates(&self, pool: Option<Pool>) -> Rates {
        let ((mn, md), (yn, yd)) = (self.at(100 * M), self.at(100 * YARD));
        Rates {
            per_100m: clock(mn, md, 1),
            per_100yd: clock(yn, yd, 1),
            seconds_per_100m: decimal(mn, md * 1000, 2),
            seconds_per_100yd: decimal(yn, yd * 1000, 2),
            per_length: pool.map(|p| self.at(p.um)).map(|(n, d)| clock(n, d, 2)),
            mps: decimal(self.um, self.ms * 1000, 2),
            kmh: decimal(self.um * HOUR, self.ms * KM, 2),
            mph: decimal(self.um * HOUR, self.ms * MILE, 2),
        }
    }
}

/// 0:01:05
fn full(ms: u128) -> String {
    let s = ms / 1000;
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// "1 min 5 s"; only for whole seconds.
fn spoken(ms: u128) -> String {
    let s = ms / 1000;
    let parts: Vec<String> = [(s / 3600, "h"), (s / 60 % 60, "min"), (s % 60, "s")]
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, unit)| format!("{n} {unit}"))
        .collect();
    if parts.is_empty() { "0 s".into() } else { parts.join(" ") }
}

const TIME_HINT: &str = "Check the distance and the time. Times are minutes:seconds, as in 6:40 or 1:05.3, or hours:minutes:seconds, as in 1:05:00.";

/// "1:05:32" is sometimes meant as 1:05.32.
fn slow_hint(t: &Time) -> String {
    match t.text.rsplit_once(':') {
        Some((start, end)) if start.contains(':') && !t.fraction => {
            format!("\"{}\" was read as hours:minutes:seconds. If it ends in hundredths, write {start}.{end}.", t.text)
        }
        _ => TIME_HINT.into(),
    }
}

/// "1:05" is minutes and seconds unless that is impossible for the distance.
fn time_for_distance(t: &Time, um: u128, notes: &mut Vec<String>) -> Result<u128, String> {
    let (Some(hours), true) = (t.as_hours, t.ms > 0) else { return positive_time(t.ms) };
    let long = Speed { ms: hours, um };
    if !(Speed { ms: t.ms, um }).above(400) || long.above(400) || long.below(25) {
        return positive_time(t.ms);
    }
    notes.push(format!(
        "The time \"{}\" was read as {}, because {} is too fast for this distance. Write {} for the shorter time.",
        t.text, spoken(hours), spoken(t.ms), full(t.ms)
    ));
    positive_time(hours)
}

/// Without a distance nothing shows which reading is meant.
fn time_alone(t: &Time, notes: &mut Vec<String>) -> Result<u128, String> {
    if let Some(hours) = t.as_hours.filter(|_| t.ms > 0) {
        if hours < 10 * HOUR {
            return Err(format!(
                "The time \"{}\" could be {} or {}. Write {} or {}.",
                t.text, spoken(t.ms), spoken(hours), full(t.ms), full(hours)
            ));
        }
        if hours < 25 * HOUR {
            notes.push(format!("The time \"{}\" was read as {}. Write {} for {}.", t.text, spoken(t.ms), full(hours), spoken(hours)));
        }
    }
    positive_time(t.ms)
}

fn positive_time(ms: u128) -> Result<u128, String> {
    match ms {
        0 => Err("The time must be above 0.".into()),
        ms if ms > MAX_TIME => Err("The time must be at most 240 hours.".into()),
        ms => Ok(ms),
    }
}

/// All three were given: they must match to 1%, about the rounding of a pace to
/// whole seconds.
fn agree(swim: &Speed, pace: &Pace, text: &str) -> Result<(), String> {
    let (expected, entered) = (pace.ms * swim.um, swim.ms * pace.um);
    if expected.abs_diff(entered) * 100 <= entered {
        return Ok(());
    }
    Err(format!(
        "The distance, time and pace do not agree: at {text} this distance takes {}, not {}. Leave out the one you want to calculate.",
        clock(expected, pace.um, 1),
        clock(swim.ms, 1, 1)
    ))
}

fn given(s: &str) -> bool {
    !s.trim().is_empty()
}

/// The critical swim speed, and whether decimals of a second were entered.
fn trials(i: &Input, pool: Option<Pool>, notes: &mut Vec<String>) -> Result<Option<(Css, Speed, bool)>, String> {
    match (given(i.time_400), given(i.time_200)) {
        (false, false) => return Ok(None),
        (true, false) => return Err("Also enter the 200 time: critical swim speed needs both trials.".into()),
        (false, true) => return Err("Also enter the 400 time: critical swim speed needs both trials.".into()),
        _ => {}
    }
    let (size, unit) = unit_of(pool.is_some_and(|p| p.yards));
    let mut trial = |what: &str, text: &str, distance: u128| -> Result<(Speed, bool), String> {
        let t = parse::time(what, text, notes)?;
        if t.ms == 0 {
            return Err(format!("The {what} must be above 0."));
        }
        let speed = Speed { ms: t.ms, um: distance * size };
        speed.check(&if speed.below(10) { slow_hint(&t) } else { format!("Check the {what}; it is minutes:seconds, as in 6:40.") })
            .map_err(|e| format!("The {what} \"{}\" cannot be right. {e}", t.text))?;
        Ok((speed, t.fraction))
    };
    let (long, f400) = trial("400 time", i.time_400, 400)?;
    let (short, f200) = trial("200 time", i.time_200, 200)?;
    let show = |ms: u128| clock(ms, 1, 2);
    if long.ms <= short.ms {
        return Err(format!("The 400 time ({}) must be longer than the 200 time ({}). Check that they are not swapped.", show(long.ms), show(short.ms)));
    }
    let css = Speed { ms: long.ms - short.ms, um: 200 * size };
    if css.above(400) || css.below(10) {
        return Err(format!(
            "The trials do not fit together: 400 in {} and 200 in {} give a CSS pace of {} per 100. The 400 time should be a little more than twice the 200 time.",
            show(long.ms), show(short.ms), clock(css.ms, 2, 1)
        ));
    }
    let (pace_400, pace_200) = (clock(long.ms, 4, 1), clock(short.ms, 2, 1));
    if pool.is_none() {
        notes.push("The trials were read as 400 m and 200 m. Choose the 25 yd pool if you swam yards.".into());
    }
    if long.ms <= 2 * short.ms {
        notes.push(format!(
            "The trials do not fit together, so do not train by this CSS. The 400 time ({}) should be more than twice the 200 time ({}); here you held your 200 pace or a faster one for the whole 400. Repeat the 200, or both, at full effort.",
            show(long.ms), show(short.ms)
        ));
    } else if 2 * long.ms > 5 * short.ms {
        notes.push(format!(
            "The 400 time ({}) is more than 2.5 times the 200 time ({}), which is unusual. Check both times, and that they are for 400 and 200.",
            show(long.ms), show(short.ms)
        ));
    }
    Ok(Some((Css { unit, rates: css.rates(pool), pace_400, pace_200 }, css, f400 || f200)))
}

pub fn calculate(i: &Input) -> Result<Answer, String> {
    let mut notes = Vec::new();
    let pool = pool_option(i.pool)?;
    let split = split_option(i.splits, pool)?;
    let css = trials(i, pool, &mut notes)?;
    let distance = if given(i.distance) { Some(parse::distance(i.distance, pool, &mut notes)?) } else { None };
    // The unit of a pace without one: pool and distance must not contradict each other.
    let context = match (pool.map(|p| p.yards), distance.as_ref().map(|d| d.pace_yards)) {
        (Some(a), Some(Some(b))) if a != b => None,
        (Some(a), _) => Some(a),
        (None, d) => d.flatten(),
    };
    let pace = if given(i.pace) {
        let p = parse::pace(i.pace, pool, context, &mut notes)?;
        if p.ms == 0 || p.um == 0 {
            return Err("The pace must be above 0.".into());
        }
        Speed { ms: p.ms, um: p.um }.check("Check the pace, for example 1:40/100m, 1:30/100yd or 1.2 m/s.")?;
        Some(p)
    } else {
        None
    };
    // Without a pace, a distance or a time alone uses the CSS pace.
    let css_pace = css.as_ref().map(|(c, s, fraction)| Pace { ms: s.ms, um: s.um, yards: c.unit == "yd", fraction: *fraction });
    let from_css = |notes: &mut Vec<String>| {
        if pace.is_none() {
            notes.push("Calculated at the CSS pace, because no other pace was entered.".into());
        }
    };
    let speed_of = |p: &Pace| Speed { ms: p.ms, um: p.um };
    let (solved_for, speed, um, ms, yards, fraction) = match (distance, given(i.time), pace.as_ref().or(css_pace.as_ref())) {
        (Some(d), true, _) => {
            let t = parse::time("time", i.time, &mut notes)?;
            let ms = time_for_distance(&t, d.um, &mut notes)?;
            let speed = Speed { ms, um: d.um };
            speed.check(&if speed.below(10) { slow_hint(&t) } else { TIME_HINT.into() })?;
            if let Some(p) = &pace {
                agree(&speed, p, i.pace.trim())?;
                notes.push("The distance, time and pace agree. The result is calculated from the distance and the time.".into());
            }
            ("pace", speed, Some(d.um), Some((ms, 1)), d.yards, t.fraction)
        }
        (Some(d), false, Some(p)) => {
            from_css(&mut notes);
            let t = speed_of(p).at(d.um);
            if t.0 > MAX_TIME * t.1 {
                return Err("The time would be over the limit of 240 hours. Enter a shorter distance or a faster pace.".into());
            }
            ("time", speed_of(p), Some(d.um), Some(t), d.yards, p.fraction)
        }
        (None, true, Some(p)) => {
            let t = parse::time("time", i.time, &mut notes)?;
            let ms = time_alone(&t, &mut notes)?;
            from_css(&mut notes);
            let um = div(ms * p.um, p.ms);
            if !(MIN_DISTANCE..=MAX_DISTANCE).contains(&um) {
                return Err(format!("The distance would be {} m. It must be from 10 m to 200 km. {TIME_HINT}", count(um, M)));
            }
            ("distance", speed_of(p), Some(um), Some((ms, 1)), p.yards, t.fraction)
        }
        (None, false, Some(p)) => (if pace.is_some() { "conversion" } else { "css" }, speed_of(p), None, None, p.yards, p.fraction),
        (Some(_), false, None) => return Err("Also enter the time, to get the pace, or the pace, to get the time.".into()),
        (None, true, None) => return Err("Also enter the distance, to get the pace, or the pace, to get the distance.".into()),
        (None, false, None) => {
            return Err("Enter two of distance, time and pace, for example distance \"400 m\" and time \"6:40\", only a pace such as \"1:40/100m\" to convert it, or a 400 and a 200 time for the critical swim speed.".into())
        }
    };
    let yards = pool.map_or(yards, |p| p.yards);
    if speed.above(265) {
        notes.push("This is faster than the best sprinters, who reach about 2.6 m/s in a race. Check the input.".into());
    }
    if let (Some(um), Some(p)) = (um, pool) {
        whole_lengths(um, p, &mut notes);
    }

    // Tenths, but hundredths if decimals were entered and whole seconds from 1 hour.
    let digits = |(n, d): (u128, u128)| if fraction { 2 } else if n < HOUR * d { 1 } else { 0 };
    let row = |label: String, um: u128, digits: u32| {
        let (n, d) = speed.at(um);
        Row { distance: label, time: clock(n, d, digits), seconds: decimal(n, d * 1000, 2) }
    };
    let splits = match um {
        Some(total) => split_rows(split, total, pool, yards)?.map(|(step, marks)| {
            let (unit, name) = unit_of(yards);
            let d = digits(speed.at(total));
            let (n, den) = speed.at(step);
            Splits {
                every: format!("{} {name}", step / unit),
                each: clock(n, den, 2),
                rows: marks.into_iter().map(|um| row(format!("{} {name}", count(um, unit)), um, d)).collect(),
            }
        }),
        None => {
            if !matches!(split, Split::Auto | Split::None) {
                notes.push("Splits need a distance, so none are listed.".into());
            }
            None
        }
    };
    let events = if yards { &YARDS } else { &METRIC };
    Ok(Answer {
        solved_for,
        yards,
        pool: pool.map(|p| p.name),
        rates: speed.rates(pool),
        time: ms.map(|t| (clock(t.0, t.1, digits(t)), decimal(t.0, t.1 * 1000, 2))),
        distance: um.map(|um| Length { metres: decimal(um, M, 2), yards: decimal(um, YARD, 2), lengths: pool.map(|p| decimal(um, p.um, 2)) }),
        css: css.map(|c| c.0),
        splits,
        same_pace: events.iter().map(|&(name, um)| row(name.into(), um, digits(speed.at(um)))).collect(),
        notes,
    })
}

/// Says so if the swim would end between the walls. 1 mm is rounding.
fn whole_lengths(um: u128, p: Pool, notes: &mut Vec<String>) {
    let (whole, rest) = (um / p.um, um % p.um);
    if rest < 1000 || p.um - rest < 1000 {
        return;
    }
    let (unit, name) = unit_of(p.yards);
    let at = |n: u128| format!("{n} {} {} {name}", if n == 1 { "length is" } else { "lengths are" }, n * p.um / unit);
    let near = if whole == 0 { at(1) } else { format!("{} and {}", at(whole), at(whole + 1)) };
    notes.push(format!("The distance is not a whole number of lengths in a {} pool: {near}.", p.name));
}

fn key(s: &str) -> String {
    s.chars().take(MAX_CHARS).filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase()
}

fn pool_option(s: &str) -> Result<Option<Pool>, String> {
    let (n, name) = match key(s).as_str() {
        "" | "none" => return Ok(None),
        "25yd" => (25, "25 yd"),
        "25m" => (25, "25 m"),
        "50m" => (50, "50 m"),
        _ => return Err(format!("pool must be one of {}.", POOLS.join(", "))),
    };
    let yards = name.ends_with("yd");
    Ok(Some(Pool { um: n * unit_of(yards).0, yards, name }))
}

enum Split {
    Auto,
    None,
    Length,
    Every(u128),
}

fn split_option(s: &str, pool: Option<Pool>) -> Result<Split, String> {
    Ok(match key(s).as_str() {
        "" | "auto" => Split::Auto,
        "none" => Split::None,
        "length" if pool.is_none() => return Err("Choose the pool to list splits per length: 25yd, 25m or 50m.".into()),
        "length" => Split::Length,
        "50" => Split::Every(50),
        "100" => Split::Every(100),
        "200" => Split::Every(200),
        "400" => Split::Every(400),
        "500" => Split::Every(500),
        "1000" => Split::Every(1000),
        _ => return Err(format!("splits must be one of {}.", SPLITS.join(", "))),
    })
}

/// The split distance and the marks up to the full distance.
fn split_rows(split: Split, total: u128, pool: Option<Pool>, yards: bool) -> Result<Option<(u128, Vec<u128>)>, String> {
    let (unit, _) = unit_of(yards);
    // A solved distance can be off by a micrometre.
    let rows = |step: u128| (total - 1).div_ceil(step);
    let step = match split {
        Split::None => return Ok(None),
        Split::Auto if total <= 200 * unit => pool.map_or(50 * unit, |p| p.um),
        Split::Auto => [100, 500, 1000].into_iter().map(|n| n * unit).find(|&step| rows(step) <= 50).unwrap_or(5000 * unit),
        Split::Length => pool.map_or(50 * unit, |p| p.um),
        Split::Every(n) => n * unit,
    };
    if rows(step) > MAX_SPLITS {
        return Err(format!("That would be {} splits; the limit is {MAX_SPLITS}. Choose a longer split, or auto.", rows(step)));
    }
    Ok(Some((step, (1..=rows(step)).map(|i| (i * step).min(total)).collect())))
}

fn both(r: &Rates, yards: bool) -> String {
    let (m, y) = (format!("{} per 100 m", r.per_100m), format!("{} per 100 yd", r.per_100yd));
    if yards { format!("{y} = {m}") } else { format!("{m} = {y}") }
}

fn speeds(r: &Rates) -> String {
    format!("{} m/s = {} km/h = {} mph", r.mps, r.kmh, r.mph)
}

/// The answer as text for the page.
pub fn report(a: &Answer) -> String {
    let r = &a.rates;
    let per_length = |r: &Rates| Some(format!("Per {} length: {}", a.pool?, r.per_length.as_ref()?));
    let mut out: Vec<String> = Vec::new();
    if let Some(c) = &a.css {
        out.push(format!("Critical swim speed (CSS) pace: {}", both(&c.rates, a.yards)));
        out.push(format!("CSS: {}", speeds(&c.rates)));
        out.extend(per_length(&c.rates));
        out.push(format!("Trial paces: 400 {0} at {1} and 200 {0} at {2} per 100 {0}", c.unit, c.pace_400, c.pace_200));
        out.push(String::new());
    }
    if a.solved_for != "css" {
        let pace = Some(format!("Pace: {}", both(r, a.yards)));
        let time = a.time.as_ref().map(|t| format!("Time: {}", t.0));
        let distance = a.distance.as_ref().map(|d| {
            let lengths = d.lengths.map(|n| format!(" = {n} {}", if n == 1.0 { "length" } else { "lengths" })).unwrap_or_default();
            if a.yards { format!("Distance: {} yd = {} m{lengths}", d.yards, d.metres) } else { format!("Distance: {} m = {} yd{lengths}", d.metres, d.yards) }
        });
        let lines = match a.solved_for {
            "time" => [time, distance, pace],
            "distance" => [distance, time, pace],
            _ => [pace, time, distance],
        };
        out.extend(lines.into_iter().flatten());
        out.extend(per_length(r));
        out.push(format!("Speed: {}", speeds(r)));
        out.push(String::new());
    }
    out.extend(a.notes.iter().map(|n| format!("Note: {n}")));
    out.push("Metres and yards are converted by distance only; the effect of more or fewer turns is not included.".into());
    if let Some(s) = &a.splits {
        out.push(format!("\nEven splits, {} per {}:", s.each, s.every));
        table(&s.rows, &mut out);
    }
    out.push(format!("\nThe same pace over other distances{} (not a race prediction):", if a.solved_for == "css" { ", at CSS" } else { "" }));
    table(&a.same_pace, &mut out);
    out.join("\n")
}

fn table(rows: &[Row], out: &mut Vec<String>) {
    let width = |f: fn(&Row) -> &String| rows.iter().map(|r| f(r).chars().count()).max().unwrap_or(0).min(80);
    let (d, t) = (width(|r| &r.distance), width(|r| &r.time));
    out.extend(rows.iter().map(|r| format!("{:<d$}  {:>t$}", r.distance, r.time)));
}
