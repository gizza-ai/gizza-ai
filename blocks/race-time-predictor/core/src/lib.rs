//! Race times at other distances from one race: the power law of Riegel (1981) and the
//! equations of Daniels and Gilbert (1979), with a range measured on real runners.
pub mod parse;
#[cfg(test)]
mod tests;

use gizza_ai_number_text::{fixed, read, shorten};
use parse::Distance;

/// Longest text that is read, in characters.
pub const MAX_CHARS: usize = 60;
pub const MIN_M: f64 = 800.0;
pub const MAX_M: f64 = 100_000.0;
pub const MILE: f64 = 1609.344;
pub const HALF: f64 = 21_097.5;
pub const MARATHON: f64 = 42_195.0;
pub const EXPONENT: f64 = 1.06;
pub const MIN_EXPONENT: f64 = 1.0;
pub const MAX_EXPONENT: f64 = 1.25;
/// The world records from 800 m to the marathon are at 83 to 88.
pub const MAX_VDOT: f64 = 90.0;
pub const MIN_KMH: f64 = 3.0;
/// Minutes for which Riegel fitted his formula.
const RIEGEL_RANGE: (f64, f64) = (3.5, 230.0);

pub const RACES: [(&str, f64); 9] = [
    ("1500 m", 1500.0),
    ("1 mile", MILE),
    ("3K", 3000.0),
    ("5K", 5000.0),
    ("10K", 10_000.0),
    ("15K", 15_000.0),
    ("10 miles", 10.0 * MILE),
    ("Half marathon", HALF),
    ("Marathon", MARATHON),
];

/// One time for one distance. Everything is rounded to whole seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub time: String,
    pub seconds: u64,
    pub per_km: String,
    pub per_mile: String,
}

#[derive(Debug, Clone)]
pub struct Prediction {
    pub distance: String,
    pub metres: f64,
    pub riegel: Run,
    pub daniels: Run,
    pub fastest: Run,
    pub slowest: Run,
}

#[derive(Debug)]
pub struct Answer {
    pub summary: String,
    pub distance: String,
    pub metres: f64,
    pub time: String,
    pub seconds: f64,
    /// The time in words, so that minutes and hours cannot be confused.
    pub time_read_as: String,
    pub per_km: String,
    pub per_mile: String,
    pub vdot: f64,
    pub exponent: f64,
    pub target: Option<Prediction>,
    /// The usual race distances and the target, without the distance that was entered.
    pub predictions: Vec<Prediction>,
    pub notes: Vec<String>,
}

/// Daniels and Gilbert: the oxygen cost of the speed, divided by the fraction of the
/// VO2max that can be held for that long.
pub fn vdot(metres: f64, seconds: f64) -> f64 {
    let t = seconds / 60.0;
    let v = metres / t;
    let cost = -4.60 + 0.182258 * v + 0.000104 * v * v;
    let fraction = 0.8 + 0.1894393 * (-0.012778 * t).exp() + 0.2989558 * (-0.1932605 * t).exp();
    cost / fraction
}

/// The time in seconds with this VDOT. It falls steadily as the time grows.
fn daniels(vdot_wanted: f64, metres: f64) -> f64 {
    // 1000 m/min is far above, 25 m/min far below everything that is accepted.
    let (mut fast, mut slow) = (metres / 1000.0 * 60.0, metres / 25.0 * 60.0);
    for _ in 0..80 {
        let middle = (fast + slow) / 2.0;
        if vdot(metres, middle) > vdot_wanted {
            fast = middle;
        } else {
            slow = middle;
        }
    }
    (fast + slow) / 2.0
}

fn riegel(from: f64, seconds: f64, to: f64, exponent: f64) -> f64 {
    seconds * (to / from).powf(exponent)
}

/// How far runners finish from the prediction, as factors for the fast and slow end.
///
/// Fitted to the race times of the 2,164 recreational runners in the data of Vickers and
/// Vertosick (BMC Sports Sci Med Rehabil 2016, 8:26, additional file 2, CC BY), 5K to
/// marathon, as adjusted there for fast and difficult courses. 80% of 6,764 pairs of
/// races are inside, 75 to 84% for each pair of distances.
fn spread(from: f64, to: f64) -> (f64, f64) {
    let (short, long) = (from.min(to), from.max(to));
    let ratio = (long / short).ln();
    // No difference for the same distance; the 5% is reached at a ratio of 1.31.
    let near = (ratio / 0.27).min(1.0);
    // The marathon is slower than the formulas say, which starts beyond the half.
    let far = |m: f64| ((m - HALF) / HALF).clamp(0.0, 1.0);
    let marathon = far(long) - far(short);
    let low = 1.0 - (0.05 - 0.04 * marathon) * near;
    let high = 1.0 + (0.05 + 0.03 * marathon) * near + 0.06 * ratio;
    if to >= from { (low, high) } else { (1.0 / high, 1.0 / low) }
}

/// 3:45 or 1:50:19, from whole seconds.
pub fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

fn whole(seconds: f64) -> u64 {
    seconds.round() as u64
}

fn run(metres: f64, seconds: f64) -> Run {
    let pace = |unit: f64| clock(whole(seconds * unit / metres));
    Run { time: clock(whole(seconds)), seconds: whole(seconds), per_km: pace(1000.0), per_mile: pace(MILE) }
}

/// The exponent as text: empty is the default.
pub fn exponent(text: &str) -> Result<f64, String> {
    if text.trim().is_empty() {
        return Ok(EXPONENT);
    }
    let help = "Write a number from 1 to 1.25, such as 1.06.";
    // "1,060" would be 1060, which the limits refuse.
    let value = read(text).and_then(|n| n.to_f64()).map_err(|_| format!("exponent: \"{}\" is not a number. {help}", shorten(text.trim(), 30)))?;
    check_exponent(value)
}

fn check_exponent(value: f64) -> Result<f64, String> {
    if (MIN_EXPONENT..=MAX_EXPONENT).contains(&value) {
        return Ok(value);
    }
    Err(format!("exponent: it must be from {MIN_EXPONENT} to {MAX_EXPONENT}. Riegel's value is {EXPONENT}."))
}

/// For the middle of a sentence: "half marathon", but "10K".
fn lower(label: &str) -> String {
    if label.starts_with(|c: char| c.is_ascii_digit()) { label.into() } else { label.to_lowercase() }
}

pub fn predict(distance: &str, time: &str, target: &str, exponent: f64) -> Result<Answer, String> {
    let exponent = check_exponent(exponent)?;
    let mut notes = Vec::new();
    let from = parse::distance("distance", distance, &mut notes)?;
    let t = parse::time(time, &from, &mut notes)?;
    let target = if target.trim().is_empty() { None } else { Some(parse::distance("target", target, &mut notes)?) };
    let same = |a: f64, b: f64| (a - b).abs() < 0.05;
    if target.as_ref().is_some_and(|d| same(d.metres, from.metres)) {
        return Err("target: it is the same as the distance of your race. Write another distance, or leave it empty for the usual ones.".into());
    }
    let score = vdot(from.metres, t.seconds);
    let to = |d: &Distance| {
        let r = riegel(from.metres, t.seconds, d.metres, exponent);
        let g = daniels(score, d.metres);
        let (low, high) = spread(from.metres, d.metres);
        Prediction {
            distance: d.label.clone(),
            metres: d.metres,
            riegel: run(d.metres, r),
            daniels: run(d.metres, g),
            fastest: run(d.metres, r.min(g) * low),
            slowest: run(d.metres, r.max(g) * high),
        }
    };
    let mut all: Vec<Distance> = RACES.iter().map(|&(label, metres)| Distance { label: label.into(), metres }).collect();
    all.retain(|d| !same(d.metres, from.metres) && !target.as_ref().is_some_and(|t| same(d.metres, t.metres)));
    all.extend(target.clone());
    all.sort_by(|a, b| a.metres.total_cmp(&b.metres));
    let predictions: Vec<Prediction> = all.iter().map(to).collect();
    let target = target.as_ref().map(to);

    let own = format!("{} in {}", lower(&from.label), t.shown);
    let both = |p: &Prediction| format!("{} {} (Riegel) or {} (Daniels-Gilbert)", lower(&p.distance), p.riegel.time, p.daniels.time);
    let summary = match &target {
        Some(p) => format!("From {own}: {}, likely between {} and {}", both(p), p.fastest.time, p.slowest.time),
        None => {
            let mut main: Vec<&Prediction> = predictions.iter().filter(|p| [10_000.0, HALF, MARATHON].contains(&p.metres)).collect();
            main.drain(..main.len().saturating_sub(2));
            format!("From {own}: {}", main.into_iter().map(both).collect::<Vec<_>>().join(", "))
        }
    };
    method_notes(&from, t.seconds, score, exponent, &predictions, &mut notes);
    let pace = run(from.metres, t.seconds);
    Ok(Answer {
        summary,
        distance: from.label,
        metres: from.metres,
        time: t.shown,
        seconds: t.seconds,
        time_read_as: t.words,
        per_km: pace.per_km,
        per_mile: pace.per_mile,
        vdot: (score * 100.0).round() / 100.0,
        exponent,
        target,
        predictions,
        notes,
    })
}

/// What limits these predictions, only where it applies.
fn method_notes(from: &Distance, seconds: f64, score: f64, exponent: f64, predictions: &[Prediction], notes: &mut Vec<String>) {
    let names = |outside: &dyn Fn(&Prediction) -> bool| predictions.iter().filter(|p| outside(p)).map(|p| lower(&p.distance)).collect::<Vec<_>>();
    if from.metres < MARATHON - 1.0 {
        notes.push("A marathon time predicted from a shorter race is too optimistic for most runners. In a survey of 2,164 recreational runners the typical marathon was 4 to 8% slower than the Riegel time (exponent 1.06) from their 5K, 10K, 10 mile or half marathon. The range allows for that.".into());
    }
    let mut ultra = names(&|p| p.metres > MARATHON + 1.0);
    if from.metres > MARATHON + 1.0 {
        ultra.insert(0, "your race".into());
    }
    if !ultra.is_empty() {
        notes.push(format!("Longer than a marathon: {}. Neither the survey nor Daniels' tables go that far, so the predictions and the range are rough.", ultra.join(", ")));
    }
    // "About 3.5 to 230 minutes": half a minute more or less is not outside.
    let outside = |s: f64| s < RIEGEL_RANGE.0 * 60.0 - 3.0 || s > RIEGEL_RANGE.1 * 60.0 + 30.0;
    let mut riegel = names(&|p| outside(p.riegel.seconds as f64));
    if outside(seconds) {
        riegel.insert(0, "your race".into());
    }
    if !riegel.is_empty() {
        notes.push(format!("Riegel fitted his formula to times from about 3.5 to 230 minutes. Outside that, so less certain: {}.", riegel.join(", ")));
    }
    if !(30.0..=85.0).contains(&score) {
        notes.push(format!("The main table in Daniels' book covers VDOT 30 to 85. Yours is {}, so the Daniels-Gilbert times are less certain.", fixed(score, 2)));
    }
    let too_fast = names(&|p| vdot(p.metres, p.riegel.seconds as f64) > MAX_VDOT);
    if !too_fast.is_empty() {
        notes.push(format!("With the exponent {exponent} the Riegel time is faster than any runner for: {}.", too_fast.join(", ")));
    }
    if exponent != EXPONENT {
        notes.push(format!("You changed the exponent from {EXPONENT} to {exponent}. The width of the range was measured with {EXPONENT}."));
    }
}

impl Answer {
    pub fn report(&self) -> String {
        let w = self.predictions.iter().map(|p| p.distance.chars().count()).max().unwrap_or(0).clamp(8, 20);
        let mut out = vec![self.summary.clone(), String::new()];
        out.push(format!("Your race: {} in {} ({})", self.distance, self.time, self.time_read_as));
        out.push(format!("Pace: {}/km, {}/mi", self.per_km, self.per_mile));
        out.push(format!("VDOT: {}", fixed(self.vdot, 2)));
        out.push(String::new());
        let range = |p: &Prediction| format!("{}-{}", p.fastest.time, p.slowest.time);
        // As narrow as the times allow, for phones.
        let width = |title: &str, text: &dyn Fn(&Prediction) -> usize| self.predictions.iter().map(text).max().unwrap_or(0).max(title.len()).min(30);
        let (a, b, c) = (width("Riegel", &|p| p.riegel.time.len()), width("Daniels", &|p| p.daniels.time.len()), width("Likely range", &|p| range(p).len()));
        out.push(format!("{:<w$} {:>a$} {:>b$} {:>c$}", "Time", "Riegel", "Daniels", "Likely range"));
        for p in &self.predictions {
            out.push(format!("{:<w$} {:>a$} {:>b$} {:>c$}", p.distance, p.riegel.time, p.daniels.time, range(p)));
        }
        out.push(String::new());
        out.push(format!("{:<w$} {:>13} {:>13}", "Pace", "Riegel", "Daniels"));
        out.push(format!("{:<w$} {:>6} {:>6} {:>6} {:>6}", "", "/km", "/mi", "/km", "/mi"));
        for p in &self.predictions {
            out.push(format!("{:<w$} {:>6} {:>6} {:>6} {:>6}", p.distance, p.riegel.per_km, p.riegel.per_mile, p.daniels.per_km, p.daniels.per_mile));
        }
        out.push(String::new());
        out.push(format!("Riegel: exponent {}. Daniels: the same VDOT, by Daniels and Gilbert.", self.exponent));
        out.push("Likely range: about 8 of 10 recreational runners in a survey (5K to marathon) finished inside it.".into());
        if !self.notes.is_empty() {
            out.push(String::new());
            out.push("Notes:".into());
            out.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        out.join("\n")
    }
}
