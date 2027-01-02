//! Splits a wind into crosswind and headwind or tailwind for one or more runways.
//!
//! angle = direction the wind comes from − runway heading; crosswind = speed × sin(angle),
//! positive from the right; headwind = speed × cos(angle), negative is a tailwind.

mod read;
#[cfg(test)]
mod tests;

use gizza_ai_number_text::{fixed, plain};
pub use read::{filled, Runway, Speed, Unit, Wind, MAX_CHARS, MAX_RUNWAYS};

/// True in every case in which there is a direction to correct.
pub const NO_CORRECTION: &str = "Directions are used as entered, without a correction for magnetic variation. Runway numbers are magnetic. The wind in a METAR or TAF is true, and the wind from a tower or ATIS is magnetic.";

#[derive(Debug, PartialEq)]
pub enum Problem {
    /// A field is still empty: on the page this is a hint, not an error.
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

/// Rounded to 0.1, so that text and JSON agree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parts {
    /// Never negative.
    pub crosswind: f64,
    /// "right", "left", "none" (0 after rounding) or "either" (variable wind).
    pub from: &'static str,
    /// Negative is a tailwind. For a variable wind it is the worst case, a full tailwind.
    pub headwind: f64,
}

#[derive(Debug)]
pub struct Row {
    pub runway: Runway,
    /// From -180 (excluded) to 180 degrees, positive if the wind comes from the right.
    /// None for a variable or calm wind.
    pub angle: Option<f64>,
    pub steady: Parts,
    pub gust: Option<Parts>,
}

#[derive(Debug)]
pub struct Answer {
    pub wind: Wind,
    pub rows: Vec<Row>,
    /// Labels of the runways with the most headwind, several if they are equal after
    /// rounding. Empty for one runway, and for a calm or variable wind.
    pub best: Vec<String>,
    pub notes: Vec<String>,
}

fn tenth(value: f64) -> f64 {
    // 12 digits first: 15 × sin 30° is 7.499999999999999 for the computer.
    fixed(plain(value, 12).parse().unwrap_or(value), 1).parse().unwrap_or(value)
}

/// Wind and heading in hundredths of a degree, so that the difference is exact.
fn angle(wind: i64, heading: i64) -> i64 {
    let a = (wind - heading).rem_euclid(36_000);
    if a > 18_000 { a - 36_000 } else { a }
}

fn split(speed: f64, angle: i64) -> Parts {
    let radians = (angle as f64 / 100.0).to_radians();
    let across = tenth(speed * radians.sin());
    let from = if across > 0.0 { "right" } else if across < 0.0 { "left" } else { "none" };
    Parts { crosswind: across.abs(), from, headwind: tenth(speed * radians.cos()) + 0.0 }
}

pub fn calculate(wind: &str, runway: &str, heading: &str) -> Result<Answer, Problem> {
    let mut notes = Vec::new();
    if !filled(wind) {
        return Err(Problem::Missing("Enter the wind: the direction it comes from and its speed, such as \"300 at 20\" or \"30020G30KT\".".into()));
    }
    let wind = read::wind(wind, &mut notes).map_err(Problem::Invalid)?;
    let runways = match (filled(runway), filled(heading)) {
        (false, false) => return Err(Problem::Missing("Enter the runway, such as 27, 09L or 09/27, or its exact heading in degrees.".into())),
        (true, true) => {
            return Err(Problem::Invalid(
                "Fill in the runway or the heading, not both. For the exact heading of a runway, use only the heading field (and \"none\" or nothing as the runway).".into(),
            ))
        }
        (true, false) => read::runways(runway, &mut notes).map_err(Problem::Invalid)?,
        (false, true) => vec![read::heading(heading, &mut notes).map_err(Problem::Invalid)?],
    };
    let Speed { steady, gust, .. } = wind.speed;
    let rows: Vec<Row> = runways
        .into_iter()
        .map(|runway| match wind.direction {
            _ if steady == 0.0 => Row { runway, angle: None, steady: split(0.0, 0), gust: None },
            None => {
                let worst = |speed: f64| Parts { crosswind: tenth(speed), from: "either", headwind: -tenth(speed) + 0.0 };
                Row { runway, angle: None, steady: worst(steady), gust: gust.map(worst) }
            }
            Some(direction) => {
                let a = angle(direction, runway.heading);
                Row { runway, angle: Some(a as f64 / 100.0), steady: split(steady, a), gust: gust.map(|g| split(g, a)) }
            }
        })
        .collect();
    let mut best = Vec::new();
    if rows.len() > 1 && rows.iter().all(|r| r.angle.is_some()) {
        let most = rows.iter().map(|r| r.steady.headwind).fold(f64::NEG_INFINITY, f64::max);
        best = rows.iter().filter(|r| r.steady.headwind == most).map(|r| r.runway.label.clone()).collect();
    }
    if wind.direction.is_some() && steady > 0.0 {
        notes.insert(0, NO_CORRECTION.into());
    }
    Ok(Answer { wind, rows, best, notes })
}

/// 300 as `300°`, 5 as `005°`, 93.1 as `093.1°`.
pub(crate) fn degrees(hundredths: i64) -> String {
    let text = plain(hundredths as f64 / 100.0, 12);
    let whole = text.split('.').next().unwrap_or("").len();
    format!("{}{text}°", "0".repeat(3usize.saturating_sub(whole)))
}

impl Parts {
    fn text(&self, unit: &str) -> String {
        if self.from == "either" {
            let most = plain(self.crosswind, 12);
            return format!("crosswind up to {most} {unit} from either side, headwind or tailwind up to {most} {unit}");
        }
        let from = match self.from {
            "none" => String::new(),
            side => format!(" from the {side}"),
        };
        let along = if self.headwind < 0.0 { "tailwind" } else { "headwind" };
        format!("crosswind {} {unit}{from}, {along} {} {unit}", fixed(self.crosswind, 1), fixed(self.headwind.abs(), 1))
    }
}

impl Answer {
    fn unit(&self) -> &'static str {
        self.wind.speed.unit.name()
    }

    /// The runway, with its heading if that is not said elsewhere.
    fn row(&self, row: &Row, with_heading: bool) -> String {
        let name = match (row.runway.exact, with_heading) {
            (true, _) => format!("Heading {}", row.runway.label),
            (false, false) => format!("Runway {}", row.runway.label),
            (false, true) => format!("Runway {} ({})", row.runway.label, degrees(row.runway.heading)),
        };
        if self.wind.speed.steady == 0.0 {
            return format!("{name}: no crosswind, headwind or tailwind");
        }
        let mut text = format!("{name}: {}", row.steady.text(self.unit()));
        if let Some(gust) = row.gust {
            text += &format!("\nIn gusts: {}", gust.text(self.unit()));
        }
        text
    }

    /// The answer in a line, or two with gusts.
    pub fn headline(&self) -> String {
        let [row] = &self.rows[..] else {
            let Some(first) = self.rows.iter().find(|r| self.best.contains(&r.runway.label)) else {
                return if self.wind.speed.steady == 0.0 {
                    "The wind is calm, so no runway has a crosswind, headwind or tailwind".into()
                } else {
                    "The wind has no fixed direction, so no runway has the most headwind".into()
                };
            };
            let value = first.steady.headwind;
            let what = if value > 0.0 {
                "Most headwind"
            } else if value < 0.0 {
                "No runway with a headwind. Least tailwind"
            } else {
                "No runway with a headwind. No tailwind either"
            };
            let each = if self.best.len() > 1 { " each" } else { "" };
            let plural = if self.best.len() > 1 { "s" } else { "" };
            return format!("{what}: runway{plural} {}, {} {}{each}", self.best.join(", "), fixed(value.abs(), 1), self.unit());
        };
        self.row(row, false)
    }

    /// The wind as it was read.
    pub fn wind_text(&self) -> String {
        let Speed { steady, gust, .. } = self.wind.speed;
        if steady == 0.0 {
            return "calm".into();
        }
        let from = self.wind.direction.map_or("variable direction".into(), |d| format!("from {}", degrees(d)));
        let gust = gust.map_or(String::new(), |g| format!(", gusting {} {}", plain(g, 12), self.unit()));
        format!("{from} at {} {}{gust}", plain(steady, 12), self.unit())
    }

    pub fn report(&self) -> String {
        let mut text = format!("{}\n\nWind: {}\n", self.headline(), self.wind_text());
        match &self.rows[..] {
            [row] => {
                text += &format!("Runway heading: {}\n", degrees(row.runway.heading));
                if let Some(a) = row.angle {
                    text += &format!("Angle between wind and runway: {}°\n", plain(a.abs(), 12));
                }
            }
            rows => {
                let blank = if self.wind.speed.gust.is_some() { "\n" } else { "" };
                text += if blank.is_empty() { "\n" } else { "" };
                for row in rows {
                    text += &format!("{blank}{}\n", self.row(row, true));
                }
            }
        }
        for note in &self.notes {
            text += &format!("\n{note}");
        }
        text.trim_end().to_string()
    }
}
