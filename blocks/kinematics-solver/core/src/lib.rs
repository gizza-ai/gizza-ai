//! Motion in a line with constant acceleration: from three of displacement s, initial
//! velocity u, final velocity v, acceleration a and time t to the other two.

mod read;
mod show;
mod solve;
#[cfg(test)]
mod tests;

pub use read::{Quantity, Unit, Value, LARGEST, MAX_CHARS, SMALLEST};
pub use show::clean;
use read::float;
use show::{number, with_unit};
use solve::Solved;
pub use solve::{Motion, Solution};
use num_traits::Zero;
use Quantity::*;

const LIGHT: f64 = 299_792_458.0;

#[derive(Debug, PartialEq)]
pub enum Problem {
    /// Too few values: on the page this is a hint, not an error.
    Missing(String),
    Invalid(String),
}

impl Problem {
    pub fn message(self) -> String {
        match self {
            Problem::Missing(m) | Problem::Invalid(m) => m,
        }
    }
}

#[derive(Debug)]
pub struct Answer {
    /// As entered, in the order of `Quantity::ALL`.
    pub given: [Option<Value>; 5],
    /// In SI units, the calculated ones rounded to 12 digits. The shortest time first.
    pub solutions: Vec<Solution>,
    /// The quantities that were not entered: two.
    pub calculated: Vec<Quantity>,
    pub notes: Vec<String>,
    seconds: [Option<Unit>; 5],
}

/// Fields in the order s, u, v, a, t.
pub fn calculate(fields: [&str; 5]) -> Result<Answer, Problem> {
    let mut notes = Vec::new();
    let mut given = [const { None }; 5];
    for (i, quantity) in Quantity::ALL.into_iter().enumerate() {
        given[i] = read::value(fields[i], quantity, &mut notes).map_err(Problem::Invalid)?;
    }
    same_kind_of_unit(&given).map_err(Problem::Invalid)?;
    let count = given.iter().flatten().count();
    if count < 3 {
        let more = 3 - count;
        return Err(Problem::Missing(format!(
            "Enter three of the five values: displacement, initial velocity, final velocity, acceleration and time. {count} so far, so {more} more. An object that starts or ends at rest has a velocity of 0 there."
        )));
    }
    if count > 3 {
        return Err(Problem::Invalid(format!("{count} of the five values are filled in, and the calculation needs exactly three. Keep the three that you know best and empty the others (or write \"none\").")));
    }
    let Solved { mut solutions, before_start } = solve::solve(&given.each_ref().map(|v| v.as_ref().map(|v| v.si.clone()))).map_err(Problem::Invalid)?;
    let calculated: Vec<Quantity> = Quantity::ALL.into_iter().filter(|q| given[*q as usize].is_none()).collect();
    for s in &mut solutions {
        for q in &calculated {
            s.motion[*q as usize] = clean(s.motion[*q as usize]);
        }
    }
    for m in before_start {
        let (q, i) = if given[1].is_some() { (Final, 2) } else { (Initial, 1) };
        notes.push(format!("The equations have a second answer, t = {} s with {} = {} m/s. It is left out, because it is before the start.", number(m[4]), q.symbol(), number(m[i])));
    }
    bare(&given, &mut notes);
    if solutions.iter().any(|s| s.motion[1].abs().max(s.motion[2].abs()) > 0.1 * LIGHT) {
        notes.push("This is more than 10% of the speed of light. These equations leave out relativity, so they are not accurate here.".into());
    }
    Ok(Answer { seconds: second_units(&given), given, solutions, calculated, notes })
}

/// `50` next to `100 km/h` is probably not 50 m/s.
fn same_kind_of_unit(given: &[Option<Value>; 5]) -> Result<(), String> {
    for (i, j) in [(1, 2), (2, 1)] {
        if let (Some(Value { si, unit: None }), Some(Value { unit: Some(other), .. })) = (&given[i], &given[j]) {
            if !si.is_zero() && other.name != "m/s" {
                return Err(format!("The {} has no unit, and the {} is in {}. Write the unit with both velocities, such as \"50 km/h\" or \"20 m/s\".", Quantity::ALL[i].name(), Quantity::ALL[j].name(), other.name));
            }
        }
    }
    Ok(())
}

fn bare(given: &[Option<Value>; 5], notes: &mut Vec<String>) {
    let read: Vec<String> = Quantity::ALL
        .into_iter()
        .zip(given)
        .filter_map(|(q, v)| match v {
            Some(Value { si, unit: None }) if !si.is_zero() => Some(format!("{} = {}", q.symbol(), with_unit(q, float(si), None))),
            _ => None,
        })
        .collect();
    if !read.is_empty() {
        notes.push(format!("Numbers without a unit were read in SI units: {}.", read.join(", ")));
    }
}

/// The unit to show next to the SI unit: the one that was entered, or one that goes with the others.
fn second_units(given: &[Option<Value>; 5]) -> [Option<Unit>; 5] {
    let own = given.each_ref().map(|v| v.as_ref().and_then(|v| v.unit));
    let name = |i: usize| own[i].map_or("", |u| u.name);
    let speed = if own[1].is_some_and(|u| u != Initial.si()) { own[1] } else { own[2] }.filter(|u| *u != Initial.si());
    let miles = name(0) == "mi" || speed.is_some_and(|u| u.name == "mph") || name(3) == "mph/s";
    let feet = miles || ["ft", "yd", "in"].contains(&name(0)) || speed.is_some_and(|u| u.name == "ft/s") || name(3) == "ft/s²";
    let kilometres = name(0) == "km" || name(3) == "km/h/s" || ["min", "h"].contains(&name(4));
    let speed = speed.or(Initial.unit_named(if miles { "mph" } else if feet { "ft/s" } else if kilometres { "km/h" } else { "" }));
    [
        own[0].or(Displacement.unit_named(if feet { "ft" } else { "" })),
        own[1].or(speed),
        own[2].or(speed),
        own[3].or(Acceleration.unit_named(if feet { "ft/s²" } else { "" })),
        own[4],
    ]
}

/// Where an object turns back: time, displacement and the distance that it has travelled at the end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn {
    pub time: f64,
    pub displacement: f64,
    pub travelled: f64,
}

impl Solution {
    /// None if the velocity keeps its sign.
    pub fn turn(&self) -> Option<Turn> {
        let [s, u, v, a, _] = self.motion;
        if !((u > 0.0 && v < 0.0) || (u < 0.0 && v > 0.0)) {
            return None;
        }
        let far = -u / a * u / 2.0;
        Some(Turn { time: clean(-u / a), displacement: clean(far), travelled: clean(far.abs() + (s - far).abs()) })
    }

    /// The length of the path, which is more than the displacement if the object turns back.
    pub fn travelled(&self) -> f64 {
        self.turn().map_or(self.motion[0].abs(), |t| t.travelled)
    }
}

fn capital(text: &str) -> String {
    let mut c = text.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

impl Answer {
    fn show(&self, q: Quantity, si: f64) -> String {
        let i = q as usize;
        // Large values also in a larger unit, if no other one fits.
        let second = self.seconds[i].filter(|u| *u != q.si()).or(match q {
            Time if si >= 3600.0 => Time.unit_named("h"),
            Time if si >= 60.0 => Time.unit_named("min"),
            Displacement if si.abs() >= 1000.0 => Displacement.unit_named("km"),
            _ => None,
        });
        let second = match second {
            Some(u) if u.name == "ft" && self.given[i].is_none() && si.abs() >= 1609.344 => Displacement.unit_named("mi"),
            other => other,
        };
        with_unit(q, si, second)
    }

    /// The calculated values of one solution: `final velocity v = 29.43 m/s`.
    fn values(&self, solution: &Solution) -> Vec<String> {
        self.calculated.iter().map(|q| format!("{} {} = {}", q.name(), q.symbol(), self.show(*q, solution.motion[*q as usize]))).collect()
    }

    /// The answer in one line.
    pub fn headline(&self) -> String {
        match &self.solutions[..] {
            [one] => capital(&self.values(one).join(", ")),
            many => {
                let each: Vec<String> = many.iter().enumerate().map(|(i, s)| format!("({}) {}", i + 1, self.values(s).join(", "))).collect();
                format!("Two answers: {}", each.join("; "))
            }
        }
    }

    /// What the signs mean for this motion.
    pub fn motion_text(&self, solution: &Solution) -> Option<String> {
        let [_, u, v, a, t] = solution.motion;
        if let Some(turn) = solution.turn() {
            return Some(format!(
                "It stops at t = {}, s = {}, and then goes back. Distance travelled: {}.",
                self.show(Time, turn.time), self.show(Displacement, turn.displacement), self.show(Displacement, turn.travelled)
            ));
        }
        if t == 0.0 {
            return Some("This is the start itself.".into());
        }
        if u * a < 0.0 {
            let end = if v == 0.0 { " until it stops" } else { "" };
            return Some(format!("The acceleration is against the motion, so the object slows down{end}."));
        }
        None
    }

    pub fn report(&self) -> String {
        let mut text = String::new();
        let many = self.solutions.len() > 1;
        if many {
            text += "Two answers\n";
        }
        for (i, solution) in self.solutions.iter().enumerate() {
            for (j, line) in self.values(solution).into_iter().enumerate() {
                let lead = if !many { "" } else if j == 0 { ["1. ", "2. "][i] } else { "   " };
                text += &format!("{lead}{}\n", capital(&line));
            }
        }
        let given: Vec<String> = Quantity::ALL
            .into_iter()
            .zip(&self.given)
            .filter_map(|(q, v)| v.as_ref().map(|v| format!("{} = {}", q.symbol(), self.show(q, float(&v.si)))))
            .collect();
        text += &format!("\nGiven: {}\n", given.join(", "));
        for (i, solution) in self.solutions.iter().enumerate() {
            text += &if many { format!("\nAnswer {}\n", i + 1) } else { "\nEquations\n".into() };
            for step in &solution.steps {
                text += &format!("{step}\n");
            }
            if let Some(motion) = self.motion_text(solution) {
                text += &format!("{motion}\n");
            }
        }
        if !self.notes.is_empty() {
            text += &format!("\nNotes\n{}\n", self.notes.join("\n"));
        }
        text.trim_end().to_string()
    }
}
