//! Battery runtime from capacity and load, the capacity for a runtime, mAh to Wh, and the
//! average of an active and a sleep load.
//!
//! hours = capacity × usable × efficiency ÷ load, and Wh = Ah × V. Which one is calculated
//! follows from the fields that are filled in.
mod notes;
pub mod read;
mod show;
#[cfg(test)]
mod tests;

pub use notes::{CAUTION, LONG_YEARS, POWER_BANK_MAH};
use read::{Kind, Quantity};
pub use read::{MAX_CHARS, YEAR_HOURS};
pub use show::round;

/// Smallest and largest capacity (Ah or Wh), load (A or W), voltage (V) and runtime (h).
pub const CAPACITY_RANGE: (f64, f64) = (1e-6, 1e6);
pub const LOAD_RANGE: (f64, f64) = (1e-9, 1e6);
pub const VOLTAGE_RANGE: (f64, f64) = (0.1, 1500.0);
pub const RUNTIME_RANGE: (f64, f64) = (1.0 / 3600.0, 100.0 * YEAR_HOURS);
pub const MIN_SHARE: f64 = 1.0;

#[derive(Default)]
pub struct Input<'a> {
    pub capacity: &'a str,
    pub load: &'a str,
    pub voltage: &'a str,
    pub usable: &'a str,
    pub efficiency: &'a str,
    pub sleep_load: &'a str,
    pub active_share: &'a str,
    pub runtime: &'a str,
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    /// Nothing is wrong with what is filled in, but something is missing.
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

impl From<String> for Problem {
    fn from(message: String) -> Self {
        Problem::Invalid(message)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Solved {
    Runtime,
    Capacity,
    Conversion,
    AverageLoad,
}

/// All values in h, Ah, Wh, V, A, W and percent, not rounded.
#[derive(Debug)]
pub struct Answer {
    pub solved: Solved,
    /// The answer with its unit.
    pub result: String,
    pub hours: Option<f64>,
    pub ah: Option<f64>,
    pub wh: Option<f64>,
    pub volts: Option<f64>,
    /// Only where a capacity takes part.
    pub usable: Option<f64>,
    pub efficiency: Option<f64>,
    /// The average, if there is a sleep load.
    pub amps: Option<f64>,
    pub watts: Option<f64>,
    pub calculation: String,
    /// For a conversion: what the usable share and the efficiency leave of it.
    pub left: Option<String>,
    pub caution: Option<&'static str>,
    pub notes: Vec<String>,
    lines: Vec<String>,
}

impl Answer {
    pub fn report(&self) -> String {
        let title = match self.solved {
            Solved::Runtime => "Runtime",
            Solved::Capacity => "Capacity needed",
            Solved::Conversion => "Converted",
            Solved::AverageLoad => "Average load",
        };
        let mut out = format!("{title}: {}\n", self.result);
        for note in &self.notes {
            out.push_str(&format!("\nNote: {note}"));
        }
        if !self.notes.is_empty() {
            out.push('\n');
        }
        for line in &self.lines {
            out.push_str(&format!("\n{line}"));
        }
        out.push_str(&format!("\n\nCalculation: {}", self.calculation));
        if let Some(caution) = self.caution {
            out.push_str(&format!("\n\n{caution}"));
        }
        out
    }
}

struct Load {
    /// The average, in A or W.
    kind: Kind,
    value: f64,
    line: String,
    /// For a load that changes: how the average was calculated.
    average: Option<String>,
}

fn within(value: f64, range: (f64, f64), name: &str, limits: &str) -> Result<(), Problem> {
    if value < range.0 || value > range.1 {
        return Err(Problem::Invalid(format!("{name} must be {limits}.")));
    }
    Ok(())
}

fn show_load(kind: Kind, value: f64) -> String {
    if kind == Kind::Power { show::power(value) } else { show::current(value) }
}

const LOAD_LIMITS: &str = "above 0: from 0.001 µA to 1,000,000 A, or from 0.001 µW to 1,000 kW";

/// Without the voltage a charge and a power cannot be compared. It is never assumed.
fn volts_for(volts: Option<f64>, what: &str) -> Result<f64, Problem> {
    volts.ok_or_else(|| Problem::Missing(format!("{what}, so the battery voltage is needed. Add voltage as printed on the battery, such as 3.7 V or 12 V.")))
}

fn read_load(i: &Input, volts: Option<f64>, notes: &mut Vec<String>) -> Result<Option<Load>, Problem> {
    let kinds = [Kind::Current, Kind::Power];
    let active = filled(i.load).then(|| read::quantity(i.load, &read::LOAD, &kinds, notes)).transpose()?;
    let sleep = filled(i.sleep_load).then(|| read::quantity(i.sleep_load, &read::SLEEP, &kinds, notes)).transpose()?;
    let share = filled(i.active_share).then(|| read::percent(i.active_share, &read::ACTIVE, true, notes)).transpose()?;
    if let Some(a) = active {
        within(a.value, LOAD_RANGE, "load", LOAD_LIMITS)?;
    }
    if let Some(s) = sleep.filter(|s| s.value != 0.0) {
        within(s.value, LOAD_RANGE, "sleep_load", "0, or from 0.001 µA to 1,000,000 A, or from 0.001 µW to 1,000 kW")?;
    }
    let (active, sleep, share) = match (active, sleep, share) {
        (None, None, None) => return Ok(None),
        (Some(a), None, None) => {
            let line = format!("Load: {}", show_load(a.kind, a.value));
            return Ok(Some(Load { kind: a.kind, value: a.value, line, average: None }));
        }
        (Some(a), Some(s), Some(d)) => (a, s, d),
        (None, ..) => return Err(Problem::Missing("load is empty. With sleep_load and active_share, load is the load while the device is active, such as 80 mA.".into())),
        (_, None, _) => return Err(Problem::Missing("sleep_load is empty. Add the load between the active times, such as 10 µA, or 0 if the device is off then. For a constant load, leave active_share empty.".into())),
        (_, _, None) => return Err(Problem::Missing("active_share is empty. Add the part of the time in which the device is active: active time ÷ whole cycle × 100, such as 1%. For a constant load, leave sleep_load empty.".into())),
    };
    // 0 has no kind of its own.
    let sleep = if sleep.value == 0.0 { Quantity { kind: active.kind, ..sleep } } else { sleep };
    let (kind, a, s) = if active.kind == sleep.kind {
        (active.kind, active.value, sleep.value)
    } else {
        let v = volts_for(volts, "One load is a current and the other one a power")?;
        let watts = |q: Quantity| if q.kind == Kind::Power { q.value } else { q.value * v };
        (Kind::Power, watts(active), watts(sleep))
    };
    if s > a {
        notes.push("sleep_load is larger than load. Check that they are not swapped.".into());
    }
    let value = (a * share + s * (100.0 - share)) / 100.0;
    if value <= 0.0 {
        return Err(Problem::Invalid("With an active_share of 0% and a sleep_load of 0 there is no load. Write for example 1%.".into()));
    }
    let (on, off) = (gizza_ai_number_text::plain(share, 12), gizza_ai_number_text::plain(100.0 - share, 12));
    let (a, s) = (show_load(kind, a), show_load(kind, s));
    Ok(Some(Load {
        kind,
        value,
        line: format!("Load: {a} for {on}% of the time, {s} for {off}%\nAverage load: {}", show_load(kind, value)),
        average: Some(format!("{a} × {on}% + {s} × {off}% = {}", show_load(kind, value))),
    }))
}

/// These words say that a field is empty on purpose.
pub fn filled(text: &str) -> bool {
    !["", "none", "solve", "?"].iter().any(|w| text.trim().eq_ignore_ascii_case(w))
}

pub fn calculate(i: &Input) -> Result<Answer, Problem> {
    let mut notes = Vec::new();

    let capacity = filled(i.capacity).then(|| read::quantity(i.capacity, &read::CAPACITY, &[Kind::Charge, Kind::Energy], &mut notes)).transpose()?;
    if let Some(c) = capacity {
        within(c.value, CAPACITY_RANGE, "capacity", "above 0: from 0.001 mAh to 1,000,000 Ah, or from 0.001 mWh to 1,000 kWh")?;
    }
    let volts = filled(i.voltage).then(|| read::quantity(i.voltage, &read::VOLTAGE, &[Kind::Voltage], &mut notes)).transpose()?.map(|q| q.value);
    if let Some(v) = volts {
        within(v, VOLTAGE_RANGE, "voltage", "from 0.1 V to 1,500 V")?;
    }
    let mut share = |text: &str, field: &read::Field| -> Result<f64, Problem> {
        if text.trim().is_empty() {
            return Ok(100.0);
        }
        let value = read::percent(text, field, false, &mut notes)?;
        within(value, (MIN_SHARE, 100.0), field.name, "from 1% to 100%")?;
        Ok(value)
    };
    let usable = share(i.usable, &read::USABLE)?;
    let efficiency = share(i.efficiency, &read::EFFICIENCY)?;
    let load = read_load(i, volts, &mut notes)?;
    let hours = filled(i.runtime).then(|| read::runtime(i.runtime, &mut notes)).transpose()?;
    if let Some(h) = hours {
        within(h, RUNTIME_RANGE, "runtime", "from 1 second to 100 years")?;
    }

    let load_kind = load.as_ref().map(|l| l.kind);
    let factor = usable * efficiency / 10000.0;
    let (u, e) = (gizza_ai_number_text::plain(usable, 12), gizza_ai_number_text::plain(efficiency, 12));
    let shares = [format!("Usable share: {u}%"), format!("Efficiency: {e}%")];
    let mut answer = Answer {
        solved: Solved::Runtime,
        result: String::new(),
        hours,
        ah: None,
        wh: None,
        volts,
        usable: Some(usable),
        efficiency: Some(efficiency),
        amps: None,
        watts: None,
        calculation: String::new(),
        left: None,
        caution: None,
        notes: Vec::new(),
        lines: Vec::new(),
    };
    if let Some(c) = capacity {
        let charge = c.kind == Kind::Charge;
        answer.ah = if charge { Some(c.value) } else { volts.map(|v| c.value / v) };
        answer.wh = if charge { volts.map(|v| c.value * v) } else { Some(c.value) };
    }
    if let Some(l) = &load {
        let current = l.kind == Kind::Current;
        answer.amps = if current { Some(l.value) } else { volts.map(|v| l.value / v) };
        answer.watts = if current { volts.map(|v| l.value * v) } else { Some(l.value) };
    }
    // "2,000 mAh" as it was entered, and the same in the other unit.
    let own = |c: Quantity| if c.kind == Kind::Charge { show::charge(c.value, c.milli) } else { show::energy(c.value) };
    let other = |c: Quantity, a: &Answer| match c.kind {
        Kind::Charge => a.wh.map(show::energy),
        _ => a.ah.map(show::both_charges),
    };
    let capacity_line = |c: Quantity, a: &Answer| match (other(c, a), volts) {
        (Some(o), Some(v)) => format!("Capacity: {} at {} V = {o}", own(c), show::sig(v)),
        _ => format!("Capacity: {}", own(c)),
    };
    let load_line = |l: &Load| match l.kind {
        Kind::Current => format!("{} (drawn from the battery)", l.line),
        _ => l.line.clone(),
    };

    match (capacity, load, hours) {
        (Some(_), Some(_), Some(_)) => return Err(Problem::Invalid("capacity, load and runtime are all filled in, so there is nothing to calculate. Leave runtime empty to get the runtime, or capacity to get the capacity.".into())),
        (Some(c), Some(l), None) => {
            let (value, unit_text) = match (c.kind, l.kind) {
                (Kind::Charge, Kind::Current) | (Kind::Energy, Kind::Power) => (c.value, own(c)),
                (Kind::Charge, _) => {
                    let v = volts_for(volts, "The capacity is in mAh or Ah and the load in W")?;
                    (c.value * v, show::energy(c.value * v))
                }
                _ => {
                    let v = volts_for(volts, "The capacity is in Wh and the load is a current")?;
                    (c.value / v, show::charge(c.value / v, c.value / v < 10.0))
                }
            };
            let h = value * factor / l.value;
            answer.hours = Some(h);
            answer.result = show::time(h);
            answer.lines = vec![capacity_line(c, &answer)];
            answer.lines.extend(shares);
            answer.lines.push(load_line(&l));
            answer.calculation = format!("{unit_text} × {u}% × {e}% ÷ {} = {} h", show_load(l.kind, l.value), show::sig(h));
            answer.caution = Some(CAUTION);
        }
        (None, Some(l), Some(h)) => {
            answer.solved = Solved::Capacity;
            let needed = l.value * h / factor;
            let text = if l.kind == Kind::Current {
                answer.ah = Some(needed);
                answer.wh = volts.map(|v| needed * v);
                show::both_charges(needed)
            } else {
                answer.wh = Some(needed);
                answer.ah = volts.map(|v| needed / v);
                show::energy(needed)
            };
            let second = if l.kind == Kind::Current { answer.wh.map(show::energy) } else { answer.ah.map(show::both_charges) };
            answer.result = match (second, volts) {
                (Some(s), Some(v)) if l.kind == Kind::Current => format!("{text}, {s} at {} V", show::sig(v)),
                (Some(s), Some(v)) => format!("{text}, or {s} at {} V", show::sig(v)),
                _ => text.clone(),
            };
            answer.lines = vec![format!("Wanted runtime: {}", show::time(h))];
            answer.lines.extend(shares);
            answer.lines.push(load_line(&l));
            answer.calculation = format!("{} × {} h ÷ {u}% ÷ {e}% = {text}", show_load(l.kind, l.value), show::sig(h));
            answer.caution = Some(CAUTION);
        }
        (Some(c), None, None) => {
            let Some(v) = volts else {
                return Err(Problem::Missing("Add load, such as 50 mA or 60 W, to get the runtime, or voltage to convert between mAh and Wh.".into()));
            };
            answer.solved = Solved::Conversion;
            let o = other(c, &answer).unwrap_or_default();
            answer.result = format!("{} at {} V = {o}", own(c), show::sig(v));
            answer.calculation = if c.kind == Kind::Charge {
                format!("{} × {} V = {o}", show::charge(c.value, false), show::sig(v))
            } else {
                format!("{} ÷ {} V = {o}", own(c), show::sig(v))
            };
            answer.lines = shares.to_vec();
            let left = c.value * factor;
            let left = Quantity { value: left, ..c };
            let second = if c.kind == Kind::Charge { show::energy(left.value * v) } else { show::both_charges(left.value / v) };
            let left = format!("{} = {second}", own(left));
            answer.lines.push(format!("Left for the device: {left}"));
            answer.left = (factor != 1.0).then_some(left);
        }
        (None, Some(l), None) => {
            let Some(average) = l.average else {
                return Err(Problem::Missing("Add capacity, such as 2000 mAh, to get the runtime, or runtime, such as 24 h, to get the capacity. For an average load, add sleep_load and active_share.".into()));
            };
            answer.solved = Solved::AverageLoad;
            (answer.usable, answer.efficiency) = (None, None);
            answer.result = show_load(l.kind, l.value);
            if let (Some(a), Some(w), Some(v)) = (answer.amps, answer.watts, volts) {
                let second = if l.kind == Kind::Current { show::power(w) } else { show::current(a) };
                answer.result = format!("{}, {second} at {} V", answer.result, show::sig(v));
            }
            answer.lines = vec![l.line.lines().next().unwrap_or_default().to_string()];
            answer.calculation = average;
        }
        (Some(_), None, Some(_)) => return Err(Problem::Missing("load is empty. Add it and leave either capacity or runtime empty: that one is calculated.".into())),
        (None, None, _) => return Err(Problem::Missing("Fill in capacity and load to get the runtime, such as capacity 2000 mAh and load 50 mA, or load and runtime to get the capacity. Capacity and voltage convert between mAh and Wh.".into())),
    }
    notes::add(&mut notes, &answer, capacity, load_kind);
    answer.notes = notes;
    Ok(answer)
}
