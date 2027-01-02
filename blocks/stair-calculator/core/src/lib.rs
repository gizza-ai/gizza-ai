//! A straight flight of stairs from the floor-to-floor height. All lengths are exact
//! fractions of a millimetre; only what is shown is rounded.
mod options;
mod parse;
mod report;
mod show;

pub use options::{Choice, Options, LISTED_MM};
pub use parse::{MAX_CHARS, MAX_DECIMALS};

use num_traits::{Signed, ToPrimitive, Zero};
use parse::{int, Length, Rat};
use show::{real, shown, to_f64, System};

pub const TOP_STEPS: [&str; 2] = ["upper_floor", "level_tread"];
pub const UNITS: [&str; 3] = ["auto", "metric", "imperial"];
pub const MIN_RISERS: i64 = 2;
pub const MAX_RISERS: i64 = 200;
/// A riser or a going, entered or calculated, in mm. This is not a rule for stairs: it
/// finds a wrong unit.
pub const PART_MM: (i64, i64) = (10, 1000);
/// Total rise and run, in mm.
pub const TOTAL_MM: (i64, i64) = (20, 200_000);
/// Blondel's rule of thumb for 2 × riser + going, in mm.
pub const COMFORT_MM: (i64, i64) = (600, 640);

/// Every field as text. Empty is not filled in.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub rise: &'a str,
    pub max_riser: &'a str,
    pub risers: &'a str,
    pub going: &'a str,
    pub run: &'a str,
    pub min_going: &'a str,
    pub top_step: &'a str,
    pub units: &'a str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub step: i64,
    /// From the finished lower floor to the top of this step.
    pub height: f64,
    /// The height on the nearest 1 mm or 1/16 in.
    pub mark: String,
    /// From the front of the first riser to the front of this one.
    pub distance: f64,
}

/// A limit that the user entered.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub limit: &'static str,
    pub met: bool,
    /// A whole sentence.
    pub detail: String,
}

/// Lengths are in `unit`, and the same numbers as in `report`.
#[derive(Clone, Debug)]
pub struct Stair {
    pub unit: &'static str,
    pub risers: i64,
    pub treads: i64,
    pub total_rise: f64,
    pub riser_height: f64,
    pub going: f64,
    pub total_run: f64,
    /// √(rise² + run²)
    pub stringer_length: f64,
    /// Treads × √(riser² + going²): the same if the top tread is level with the floor.
    pub pitch_line_length: f64,
    pub angle_degrees: f64,
    pub comfort_value: f64,
    pub comfort_mm: f64,
    /// within, below or above
    pub comfort: &'static str,
    pub steps: Vec<Step>,
    pub checks: Vec<Check>,
    pub notes: Vec<String>,
    pub report: String,
}

#[derive(Clone, Debug)]
pub enum Outcome {
    Stair(Stair),
    /// Only the total rise was given.
    Options(Options),
}

impl Outcome {
    pub fn report(&self) -> &str {
        match self {
            Outcome::Stair(s) => &s.report,
            Outcome::Options(o) => &o.report,
        }
    }
}

/// The exact lengths in mm.
pub(crate) struct Flight {
    pub system: System,
    pub level: bool,
    pub risers: i64,
    pub treads: i64,
    pub rise: Rat,
    pub riser: Rat,
    pub going: Rat,
    pub run: Rat,
    /// How the number of risers and the going were found.
    pub risers_from: String,
    pub going_from: String,
}

const CODE: &str = "This is geometry only. Limits for riser, going, headroom and width differ by country, type of building and year: check the local building code.";

fn bounded(name: &str, example: &str, text: &str, (low, high): (i64, i64), notes: &mut Vec<String>) -> Result<Option<Length>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let length = parse::length(name, example, text, notes)?;
    if length.mm < int(low) || length.mm > int(high) {
        let (system, other) = if length.metric { (System::Metric, System::Imperial) } else { (System::Imperial, System::Metric) };
        return Err(format!(
            "{name}: {} ({}) is not between {low} mm and {}. Check the unit. Write {example}.",
            system.length(&length.mm),
            other.length(&length.mm),
            if high >= 10_000 { format!("{} m", high / 1000) } else { format!("{high} mm") },
        ));
    }
    Ok(Some(length))
}

fn count(text: &str) -> Result<Option<i64>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let wrong = || {
        format!(
            "risers: \"{}\" is not a whole number from {MIN_RISERS} to {MAX_RISERS}. Write only the number, for example 15. Count the last riser, up to the upper floor, too.",
            gizza_ai_number_text::shorten(text.trim(), 30)
        )
    };
    let number = gizza_ai_number_text::read(text).map_err(|_| wrong())?;
    if number.alternative.is_some() {
        return Err(wrong());
    }
    number.to_i64().ok().filter(|n| (MIN_RISERS..=MAX_RISERS).contains(n)).map(Some).ok_or_else(wrong)
}

/// Rounded up or down, as a small whole number.
fn whole(value: Rat) -> i64 {
    value.to_integer().to_i64().unwrap_or(i64::MAX)
}

fn choose<'a>(name: &str, text: &str, all: &[&'a str]) -> Result<&'a str, String> {
    let text = if text.trim().is_empty() { all[0] } else { text.trim() };
    all.iter().copied().find(|o| *o == text).ok_or_else(|| format!("{name} must be {}.", all.join(" or ")))
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let level = choose("top_step", input.top_step, &TOP_STEPS)? == "level_tread";
    let units = choose("units", input.units, &UNITS)?;
    let mut notes = Vec::new();
    let n = &mut notes;
    let Some(rise) = bounded("rise", "2700 mm, 2.7 m, 108 in or 9 ft", input.rise, TOTAL_MM, n)? else {
        return Err("rise is empty. Enter the height from finished floor to finished floor, for example 2700 mm or 9 ft.".into());
    };
    let max_riser = bounded("max_riser", "180 mm or 7 3/4 in", input.max_riser, PART_MM, n)?.map(|l| l.mm);
    let risers = count(input.risers)?;
    let going = bounded("going", "250 mm or 10 in", input.going, PART_MM, n)?.map(|l| l.mm);
    let run = bounded("run", "3500 mm or 11 ft 6 in", input.run, TOTAL_MM, n)?.map(|l| l.mm);
    let min_going = bounded("min_going", "220 mm or 10 in", input.min_going, PART_MM, n)?.map(|l| l.mm);
    let system = match units {
        "metric" => System::Metric,
        "imperial" => System::Imperial,
        _ if rise.metric => System::Metric,
        _ => System::Imperial,
    };
    let rise = rise.mm;
    if max_riser.is_none() && risers.is_none() && going.is_none() && run.is_none() && min_going.is_none() {
        if let Some(options) = options::options(&rise, system, n.clone()) {
            return Ok(Outcome::Options(options));
        }
    }
    // Treads are one fewer than risers, unless the top tread is level with the floor.
    let fewer = i64::from(!level);

    let (risers, risers_from) = match (risers, &max_riser, &run, going.as_ref().or(min_going.as_ref())) {
        (Some(count), ..) => (count, "as entered".to_string()),
        (None, Some(max), ..) => {
            let exact = &rise / max;
            let count = whole(exact.ceil());
            let sum = format!("{} ÷ {}", system.number(&rise), system.number(max));
            let from = if exact.is_integer() { sum } else { format!("{sum}, rounded up") };
            if count > 2 && &rise / int(count - 1) - max < Rat::new(1.into(), 2.into()) {
                let one_less = &rise / int(count - 1);
                n.push(format!("{} risers of {} would be {} your maximum riser. If the maximum was rounded, set the number of risers to {}.", count - 1, system.length(&one_less), over(system, &(&one_less - max), "over"), count - 1));
            }
            (count, from)
        }
        (None, None, Some(run), Some(depth)) => {
            let treads = whole((run / depth).floor());
            if treads < 1 {
                return Err(format!("run: {} is less than one tread of {}. Enter a longer run or a smaller going.", system.length(run), system.length(depth)));
            }
            (treads + fewer, format!("the most that fit in a run of {}", system.length(run)))
        }
        _ => {
            return Err("The number of steps is not known yet. Add max_riser (for example 180 mm or 7 3/4 in) or risers (for example 15), or both run and going.".into());
        }
    };
    if risers < MIN_RISERS {
        return Err(format!("{} is a single step with this input, not a flight. A flight has at least {MIN_RISERS} risers: enter a larger rise, a smaller max_riser, a longer run, or risers = 2.", system.length(&rise)));
    }
    if risers > MAX_RISERS {
        return Err(format!("This gives {risers} risers, and this tool goes up to {MAX_RISERS}. Check the units of rise, max_riser, run and going."));
    }
    let treads = risers - fewer;
    let (going, going_from) = match (going, &run, &min_going) {
        (Some(going), ..) => (going, "as entered".to_string()),
        (None, Some(run), _) => (run / int(treads), format!("{} ÷ {treads}", system.number(run))),
        (None, None, Some(min)) => (min.clone(), "your minimum going".to_string()),
        _ => return Err("The going is not known yet. Add going, the tread depth without nosing (for example 250 mm or 10 in), or run, the available horizontal length.".into()),
    };
    let riser = &rise / int(risers);
    for (what, value, advice) in [("riser", &riser, "rise and the number of risers"), ("going", &going, "run and the number of risers")] {
        if *value < int(PART_MM.0) || *value > int(PART_MM.1) {
            return Err(format!("This gives {risers} risers with a {what} of {}, which is not between {} mm and {} mm. Check {advice}, and the units.", system.length(value), PART_MM.0, PART_MM.1));
        }
    }
    let flight = Flight { system, level, risers, treads, run: &going * int(treads), rise, riser, going, risers_from, going_from };
    let checks = checks(&flight, max_riser.as_ref(), min_going.as_ref(), run.as_ref());
    flight.warnings(&mut notes);
    notes.push(CODE.into());
    Ok(Outcome::Stair(flight.stair(checks, notes)))
}

/// "0.3 mm over", and words where the number would be 0.
fn over(system: System, difference: &Rat, word: &str) -> String {
    let text = system.number(difference);
    if text == "0" { format!("just {word}") } else { format!("{text} {} {word}", system.unit()) }
}

fn checks(f: &Flight, max_riser: Option<&Rat>, min_going: Option<&Rat>, run: Option<&Rat>) -> Vec<Check> {
    let s = f.system;
    let mut out = Vec::new();
    if let Some(max) = max_riser {
        let met = f.riser <= *max;
        let detail = if met {
            format!("Maximum riser {}: met.", s.length(max))
        } else {
            format!("Maximum riser {}: NOT met, the riser is {} it. It takes at least {} risers.", s.length(max), over(s, &(&f.riser - max), "over"), (&f.rise / max).ceil().to_integer())
        };
        out.push(Check { limit: "max_riser", met, detail });
    }
    if let Some(min) = min_going {
        let met = f.going >= *min;
        let detail = if met {
            format!("Minimum going {}: met.", s.length(min))
        } else {
            format!("Minimum going {}: NOT met, the going is {} it. With {} treads that takes a run of {}.", s.length(min), over(s, &(min - &f.going), "under"), f.treads, s.long(&(min * int(f.treads))))
        };
        out.push(Check { limit: "min_going", met, detail });
    }
    if let Some(run) = run {
        let left = run - &f.run;
        let met = !left.is_negative();
        let detail = if left.is_zero() {
            format!("Available run {}: met, all of it is used.", s.long(run))
        } else if met {
            format!("Available run {}: met, {}.", s.long(run), over(s, &left, "left over"))
        } else {
            format!("Available run {}: NOT met, the flight is {} it. With {} treads a going of {} uses the run exactly.", s.long(run), over(s, &-left, "over"), f.treads, s.length(&(run / int(f.treads))))
        };
        out.push(Check { limit: "run", met, detail });
    }
    out
}

impl Flight {
    fn warnings(&self, notes: &mut Vec<String>) {
        let s = self.system;
        let mark = s.mark(&self.riser);
        let total = &mark * int(self.risers);
        if total != self.rise {
            let (difference, word) = if total < self.rise { (&self.rise - &total, "short of") } else { (&total - &self.rise, "over") };
            notes.push(format!(
                "Do not repeat one rounded riser: {} times {} {} is {}, {} the total rise. All risers are equal; mark each step at its own height from the floor.",
                self.risers,
                s.mark_text(&self.riser),
                s.unit(),
                s.length(&total),
                over(s, &difference, word),
            ));
        }
        if self.riser < int(75) || self.riser > int(300) || self.going < int(150) || self.going > int(600) {
            notes.push(format!("A riser of {} with a going of {} is unusual for stairs. Check the input and its units.", s.length(&self.riser), s.length(&self.going)));
        }
    }

    fn stair(self, checks: Vec<Check>, notes: Vec<String>) -> Stair {
        let s = self.system;
        let long = if s == System::Metric { 1 } else { 2 };
        let stringer = to_f64(&s.from_mm(&self.rise)).hypot(to_f64(&s.from_mm(&self.run)));
        let line = self.treads as f64 * to_f64(&s.from_mm(&self.riser)).hypot(to_f64(&s.from_mm(&self.going)));
        let angle = to_f64(&self.riser).atan2(to_f64(&self.going)).to_degrees();
        // Compared as shown, so that the text never says that 640 mm is above 640 mm.
        let comfort = int(2) * &self.riser + &self.going;
        let comfort_mm = shown(&show::decimal(&comfort, 1));
        let steps = (1..=self.risers)
            .map(|step| {
                let height = &self.rise * int(step) / int(self.risers);
                Step { step, height: shown(&s.number(&height)), mark: s.mark_text(&height), distance: shown(&s.number(&(&self.going * int(step - 1)))) }
            })
            .collect();
        let mut stair = Stair {
            unit: s.unit(),
            risers: self.risers,
            treads: self.treads,
            total_rise: shown(&s.number(&self.rise)),
            riser_height: shown(&s.number(&self.riser)),
            going: shown(&s.number(&self.going)),
            total_run: shown(&s.number(&self.run)),
            stringer_length: shown(&real(stringer, long)),
            pitch_line_length: shown(&real(line, long)),
            angle_degrees: shown(&real(angle, 2)),
            comfort_value: shown(&s.number(&comfort)),
            comfort_mm,
            comfort: if comfort_mm < COMFORT_MM.0 as f64 {
                "below"
            } else if comfort_mm > COMFORT_MM.1 as f64 {
                "above"
            } else {
                "within"
            },
            steps,
            checks,
            notes,
            report: String::new(),
        };
        stair.report = report::report(&self, &stair);
        stair
    }
}

#[cfg(test)]
mod tests;
