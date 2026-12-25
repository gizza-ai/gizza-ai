//! Compares the dimensions of two tires and what the change does to the speedometer.
mod size;
#[cfg(test)]
mod tests;

use serde::Serialize;
use size::{plain, speed_rank, Kind, Tire, MM_PER_IN};
pub use size::MAX_CHARS;

/// Exact, NIST SP 811.
const MM_PER_MI: f64 = 1_609_344.0;
const MM_PER_KM: f64 = 1_000_000.0;
pub const DEFAULT_SPEED: f64 = 60.0;
pub const SPEED: (f64, f64) = (1.0, 500.0);
/// Percent. A common rule of thumb for the change in diameter.
pub const RULE_OF_THUMB: f64 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpeedUnit {
    Mph,
    Kmh,
}

pub const SPEED_UNITS: [&str; 2] = ["mph", "km/h"];

impl SpeedUnit {
    fn name(self) -> &'static str {
        match self {
            Self::Mph => "mph",
            Self::Kmh => "km/h",
        }
    }

    fn table(self) -> [f64; 7] {
        match self {
            Self::Mph => [20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0],
            Self::Kmh => [30.0, 50.0, 70.0, 80.0, 100.0, 120.0, 130.0],
        }
    }
}

/// All fields as text; an empty one is not filled in.
#[derive(Default)]
pub struct Input<'a> {
    pub original_size: &'a str,
    pub new_size: &'a str,
    pub speed: &'a str,
    pub speed_unit: &'a str,
}

/// Of one tire, or what they change by.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dimensions {
    pub diameter_mm: f64,
    pub diameter_in: f64,
    pub circumference_mm: f64,
    pub circumference_in: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width_in: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sidewall_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sidewall_in: Option<f64>,
    pub revolutions_per_mile: f64,
    pub revolutions_per_km: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Side {
    pub size: String,
    pub read_as: String,
    #[serde(flatten)]
    pub dimensions: Dimensions,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Change {
    /// Of diameter, circumference and true speed at the same reading.
    pub diameter_percent: f64,
    /// Half of the change in diameter.
    pub ground_clearance_mm: f64,
    pub ground_clearance_in: f64,
    #[serde(flatten)]
    pub dimensions: Dimensions,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reading {
    pub shown: f64,
    pub true_speed: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Speedometer {
    pub unit: &'static str,
    pub shown: f64,
    /// While the speedometer shows `shown`.
    pub true_speed: f64,
    /// What it shows while driving at a true speed of `shown`.
    pub shown_at_that_true_speed: f64,
    /// (shown - true) / true: negative if it shows too little.
    pub error_percent: f64,
    /// too low, too high or unchanged.
    pub reads: &'static str,
    /// Really driven for 100 on the odometer.
    pub distance_per_100_shown: f64,
    pub table: Vec<Reading>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Comparison {
    pub summary: String,
    pub original: Side,
    pub new: Side,
    pub change: Change,
    pub speedometer: Speedometer,
    pub notes: Vec<String>,
    /// Not rounded, for the report: original, new and change.
    #[serde(skip)]
    exact: [Dimensions; 3],
}

/// Half away from zero. The factor lifts results such as 1.005, which floating point stores
/// just below.
fn round(v: f64, decimals: i32) -> f64 {
    let step = 10_f64.powi(decimals);
    // + 0.0 turns -0 into 0.
    (v * step * (1.0 + 4e-15)).round() / step + 0.0
}

fn fixed(v: f64, decimals: usize) -> String {
    format!("{:.decimals$}", round(v, decimals as i32))
}

/// With + or -, except for 0.
fn signed(v: f64, decimals: usize) -> String {
    let text = fixed(v, decimals);
    if round(v, decimals as i32) > 0.0 { format!("+{text}") } else { text }
}

/// A calculated speed or percentage without zeros at the end.
fn short(v: f64, decimals: i32) -> String {
    plain(round(v, decimals))
}

impl Dimensions {
    fn of(tire: &Tire) -> Dimensions {
        let circumference = tire.diameter_mm * std::f64::consts::PI;
        let sidewall = tire.rim_mm.map(|rim| (tire.diameter_mm - rim) / 2.0);
        Self::exact(tire.diameter_mm, tire.width_mm, sidewall, MM_PER_MI / circumference, MM_PER_KM / circumference)
    }

    fn exact(diameter: f64, width: Option<f64>, sidewall: Option<f64>, revolutions_per_mile: f64, revolutions_per_km: f64) -> Dimensions {
        let circumference = diameter * std::f64::consts::PI;
        Dimensions {
            diameter_mm: diameter,
            diameter_in: diameter / MM_PER_IN,
            circumference_mm: circumference,
            circumference_in: circumference / MM_PER_IN,
            width_mm: width,
            width_in: width.map(|v| v / MM_PER_IN),
            sidewall_mm: sidewall,
            sidewall_in: sidewall.map(|v| v / MM_PER_IN),
            revolutions_per_mile,
            revolutions_per_km,
        }
    }

    /// From `old` to `self`.
    fn minus(&self, old: &Dimensions) -> Dimensions {
        let difference = |new: Option<f64>, old: Option<f64>| Some(new? - old?);
        Self::exact(
            self.diameter_mm - old.diameter_mm,
            difference(self.width_mm, old.width_mm),
            difference(self.sidewall_mm, old.sidewall_mm),
            self.revolutions_per_mile - old.revolutions_per_mile,
            self.revolutions_per_km - old.revolutions_per_km,
        )
    }

    fn rounded(&self) -> Dimensions {
        let mm = |v: f64| round(v, 2);
        let inches = |v: f64| round(v, 3);
        Dimensions {
            diameter_mm: mm(self.diameter_mm),
            diameter_in: inches(self.diameter_in),
            circumference_mm: mm(self.circumference_mm),
            circumference_in: inches(self.circumference_in),
            width_mm: self.width_mm.map(mm),
            width_in: self.width_in.map(inches),
            sidewall_mm: self.sidewall_mm.map(mm),
            sidewall_in: self.sidewall_in.map(inches),
            revolutions_per_mile: round(self.revolutions_per_mile, 1),
            revolutions_per_km: round(self.revolutions_per_km, 1),
        }
    }
}

/// The speed and its unit. The unit in the text wins.
fn speed(input: &Input, notes: &mut Vec<String>) -> Result<(f64, SpeedUnit), String> {
    let chosen = match input.speed_unit.trim() {
        "" => None,
        "mph" => Some(SpeedUnit::Mph),
        "km/h" => Some(SpeedUnit::Kmh),
        other => return Err(format!("speed_unit must be mph or km/h, not \"{}\".", size::shorten(other))),
    };
    if input.speed.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("speed is too long. At most {MAX_CHARS} characters are possible."));
    }
    let typed = input.speed.trim();
    if typed.is_empty() {
        return Ok((DEFAULT_SPEED, chosen.unwrap_or(SpeedUnit::Mph)));
    }
    let shown = size::shorten(typed);
    let bad = || format!("speed: \"{shown}\" is not a speed. Write one number from 1 to 500, such as 60, 62.5 or \"100 km/h\".");
    let end = typed.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(typed.len());
    let (number, unit) = typed.split_at(end);
    let unit: String = unit.to_lowercase().chars().filter(|c| !c.is_whitespace() && *c != '.').collect();
    let written = match unit.as_str() {
        "" => None,
        "mph" | "mi/h" | "milesperhour" | "miles/h" | "miles/hour" => Some(SpeedUnit::Mph),
        "km/h" | "kmh" | "kph" | "kmph" | "km/hr" | "kilometersperhour" | "kilometresperhour" => Some(SpeedUnit::Kmh),
        _ => return Err(bad()),
    };
    let value: f64 = number.replace(',', ".").parse().map_err(|_| bad())?;
    if !(SPEED.0..=SPEED.1).contains(&value) {
        return Err(bad());
    }
    // 1,000 could be a thousand.
    if number.split(['.', ',']).nth(1).is_some_and(|decimals| decimals.len() > 2) {
        return Err(format!("speed: \"{shown}\" has more than 2 decimals. A comma is read as a decimal comma. Write one number from 1 to 500 with at most 2 decimals, such as 62.5."));
    }
    if number.contains(',') {
        notes.push(format!("speed: {number} was read as {}, with a decimal comma.", plain(value)));
    }
    if let (Some(written), Some(chosen)) = (written, chosen) {
        if written != chosen {
            notes.push(format!("speed: {} was used as written, not speed_unit {}.", written.name(), chosen.name()));
        }
    }
    Ok((value, written.or(chosen).unwrap_or(SpeedUnit::Mph)))
}

pub fn compare(input: &Input) -> Result<Comparison, String> {
    let mut notes = Vec::new();
    let missing = |field: &str| format!("{field} is missing. Enter a tire size as on the sidewall, such as 225/45R17, LT265/70R17 or 31x10.50R15.");
    let old = size::parse("original_size", input.original_size, &mut notes)?.ok_or_else(|| missing("original_size"))?;
    let new = size::parse("new_size", input.new_size, &mut notes)?.ok_or_else(|| missing("new_size"))?;
    let (shown, unit) = speed(input, &mut notes)?;

    let (a, b) = (Dimensions::of(&old), Dimensions::of(&new));
    let c = b.minus(&a);
    let ratio = b.diameter_mm / a.diameter_mm;
    let percent = Some(c.diameter_mm / a.diameter_mm * 100.0).filter(|p| p.abs() > 1e-9).unwrap_or(0.0);
    let change = Change {
        diameter_percent: round(percent, 2),
        ground_clearance_mm: round(c.diameter_mm / 2.0, 2),
        ground_clearance_in: round(c.diameter_in / 2.0, 3),
        dimensions: c.rounded(),
    };
    let reads = if percent > 0.0 { "too low" } else if percent < 0.0 { "too high" } else { "unchanged" };
    let speedometer = Speedometer {
        unit: unit.name(),
        shown,
        true_speed: round(shown * ratio, 2),
        shown_at_that_true_speed: round(shown / ratio, 2),
        error_percent: round((1.0 / ratio - 1.0) * 100.0, 2),
        reads,
        distance_per_100_shown: round(100.0 * ratio, 2),
        table: unit.table().map(|v| Reading { shown: v, true_speed: round(v * ratio, 1) }).to_vec(),
    };

    let size = if percent == 0.0 {
        format!("{} and {} have the same diameter, so the speedometer is not affected", new.name, old.name)
    } else {
        let word = if percent > 0.0 { "larger" } else { "smaller" };
        let amount = if round(percent, 2) == 0.0 { "less than 0.01".into() } else { short(percent.abs(), 2) };
        format!("{} is {amount}% {word} in diameter than {}", new.name, old.name)
    };
    // The same text in both fields gives the same note twice.
    let mut seen = Vec::new();
    notes.retain(|n| !seen.contains(n) && { seen.push(n.clone()); true });
    let u = unit.name();
    let shown_text = plain(shown);
    let mut summary = size;
    if percent != 0.0 {
        summary += &format!(": at {shown_text} {u} on the speedometer you really drive {} {u}", short(shown * ratio, 1));
    }
    summary.push('.');

    let nominal: Vec<&str> = [&old, &new].into_iter().filter(|t| t.kind == Kind::Flotation).map(|t| t.name.as_str()).collect();
    if !nominal.is_empty() {
        notes.push(format!("{}: the first number is a nominal diameter. Real tires often measure about 0.5 in (12 mm) less. For a closer result enter the overall diameter from the maker's data sheet.", nominal.join(" and ")));
    }
    if percent.abs() > RULE_OF_THUMB {
        notes.push(format!("The diameter changes by more than {}%, a common rule of thumb for a replacement. Check clearance, brakes and electronics such as ABS, and have the speedometer calibrated.", plain(RULE_OF_THUMB)));
    }
    if let (Some(x), Some(y)) = (old.rim_mm, new.rim_mm) {
        if x != y {
            notes.push("The rim diameter is different, so the new tire needs other wheels.".into());
        }
    }
    if let (Some(x), Some(y)) = (old.load_index, new.load_index) {
        if y < x {
            notes.push(format!("The new tire has a lower load index ({y} instead of {x}): it can carry less weight."));
        }
    }
    if let (Some(x), Some(y)) = (old.speed_rating, new.speed_rating) {
        if speed_rank(y) < speed_rank(x) {
            notes.push(format!("The new tire has a lower speed rating ({y} instead of {x})."));
        }
    }
    notes.push("Revolutions are calculated from the diameter without load. Figures from tire makers are for a loaded tire that flattens at the bottom, usually about 3% higher.".into());
    notes.push("Assumes that the speedometer is exact with the original tires. Most show a little more than the true speed.".into());

    let side = |tire: &Tire, exact: &Dimensions| Side { size: tire.name.clone(), read_as: tire.read_as.clone(), dimensions: exact.rounded() };
    Ok(Comparison { summary, original: side(&old, &a), new: side(&new, &b), change, speedometer, notes, exact: [a, b, c] })
}

impl Comparison {
    /// For the page.
    pub fn report(&self) -> String {
        let [a, b, c] = &self.exact;
        let s = &self.speedometer;
        let mut lines = vec![self.summary.clone()];
        if s.reads != "unchanged" {
            lines.push(format!("To really drive {} {u}, the speedometer must show {} {u}.", plain(s.shown), short(s.shown * a.diameter_mm / b.diameter_mm, 1), u = s.unit));
        }
        lines.push(String::new());
        lines.push(format!("Original: {} ({})", self.original.size, self.original.read_as));
        lines.push(format!("New: {} ({})", self.new.size, self.new.read_as));
        lines.push(String::new());

        lines.push(format!("{:<21}{:>9}{:>9}{:>9}{:>9}", "", "Original", "New", "Change", "%"));
        type Get = fn(&Dimensions) -> Option<f64>;
        let rows: [(&str, usize, Get); 10] = [
            ("Diameter, in", 2, |d| Some(d.diameter_in)),
            ("Diameter, mm", 1, |d| Some(d.diameter_mm)),
            ("Circumference, in", 2, |d| Some(d.circumference_in)),
            ("Circumference, mm", 0, |d| Some(d.circumference_mm)),
            ("Sidewall, in", 2, |d| d.sidewall_in),
            ("Sidewall, mm", 1, |d| d.sidewall_mm),
            ("Width, in", 2, |d| d.width_in),
            ("Width, mm", 0, |d| d.width_mm),
            ("Revolutions per mile", 0, |d| Some(d.revolutions_per_mile)),
            ("Revolutions per km", 0, |d| Some(d.revolutions_per_km)),
        ];
        for (label, decimals, get) in rows {
            let show = |v: Option<f64>| v.map_or("?".into(), |v| fixed(v, decimals));
            let share = match (get(c), get(a)) {
                (Some(change), Some(old)) if old != 0.0 => signed(change / old * 100.0, 1),
                _ => "?".into(),
            };
            // From the values shown, so that the row adds up.
            let shown = |d| get(d).map(|v| round(v, decimals as i32));
            let change = shown(b).zip(shown(a)).map_or("?".into(), |(new, old)| signed(new - old, decimals));
            lines.push(format!("{:<21}{:>9}{:>9}{:>9}{:>9}", label, show(get(a)), show(get(b)), change, share));
        }
        lines.push(String::new());

        let row = |label: &str, cells: Vec<String>| cells.iter().fold(format!("{label:<21}"), |line, c| format!("{line}{c:>6}"));
        lines.push(row(&format!("Speedometer, {}", s.unit), s.table.iter().map(|r| plain(r.shown)).collect()));
        lines.push(row(&format!("True speed, {}", s.unit), s.table.iter().map(|r| fixed(r.true_speed, 1)).collect()));
        lines.push(String::new());

        let distance = if s.unit == "mph" { "miles" } else { "km" };
        lines.push(format!("- Speedometer error: {}% (shown speed compared with true speed)", signed(s.error_percent, 2)));
        lines.push(format!("- Odometer: 100 {distance} shown are {} {distance} driven", short(s.distance_per_100_shown, 2)));
        lines.push(format!("- Ground clearance: {} in ({} mm)", signed(c.diameter_in / 2.0, 2), signed(c.diameter_mm / 2.0, 1)));
        lines.extend(self.notes.iter().map(|n| format!("- {n}")));
        lines.join("\n")
    }
}
