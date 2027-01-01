//! 555 timer: frequency, period and duty cycle (astable) or pulse width (monostable)
//! from resistors and a capacitor, and the resistors for a wanted result.
//!
//! Formulas: Texas Instruments NE555 (SLFS022K) and LM555 (SNAS548D) datasheets, with
//! ln 2 and ln 3 in place of their rounded 0.693, 1.44 and 1.1.
mod parse;
mod report;
mod series;
mod show;
#[cfg(test)]
mod tests;

pub use parse::{is_empty, BARE_FARADS, DUTY, FARADS, HERTZ, MAX_CHARS, OHMS, SECONDS, TOLERANCE};
pub use series::NAMES as SERIES;

use std::f64::consts::LN_2;

pub const MODES: [&str; 3] = ["astable", "astable_diode", "monostable"];
pub const LN_3: f64 = 1.098_612_288_668_109_8;
/// Forward voltage of a common silicon diode such as the 1N4148.
pub const DIODE_VOLTS: f64 = 0.7;

// Limits for the warnings, all from the two datasheets.
/// LM555: timing is specified for RA and RB from 1 kΩ to 100 kΩ.
pub const LOW_OHMS: f64 = 1e3;
/// NE555: largest RA + RB at a supply of 5 V and of 15 V.
pub const HIGH_OHMS: (f64, f64) = (3.4e6, 1e7);
/// NE555: the graphs of pulse duration and frequency go from 0.001 µF to 100 µF.
pub const GRAPH_FARADS: (f64, f64) = (1e-9, 1e-4);
/// NE555: use at 100 kHz or below.
pub const HIGH_HERTZ: f64 = 1e5;
/// NE555: shortest monostable pulse.
pub const SHORT_PULSE: f64 = 1e-5;

/// Every field as it was typed. Empty means not given.
#[derive(Clone, Copy, Default)]
pub struct Input<'a> {
    pub mode: &'a str,
    pub r1: &'a str,
    pub r2: &'a str,
    pub c: &'a str,
    pub frequency: &'a str,
    pub duty: &'a str,
    pub pulse_width: &'a str,
    pub e_series: &'a str,
    pub r_tolerance: &'a str,
    pub c_tolerance: &'a str,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Astable,
    Diode,
    Monostable,
}
use Mode::{Astable, Diode, Monostable};

/// The parts of one circuit. `r2` is 0 in monostable mode.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Parts {
    pub r1: f64,
    pub r2: f64,
    pub c: f64,
}

/// In monostable mode only `high` counts: the pulse width.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Timing {
    pub high: f64,
    pub low: f64,
}

impl Timing {
    pub fn period(&self) -> f64 {
        self.high + self.low
    }
    pub fn frequency(&self) -> f64 {
        1.0 / self.period()
    }
    /// High time over period, in percent.
    pub fn duty(&self) -> f64 {
        100.0 * self.high / self.period()
    }
}

/// Lowest and highest values if every part is at the worst end of its tolerance.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spread {
    pub r_tolerance: f64,
    pub c_tolerance: f64,
    pub frequency: (f64, f64),
    pub duty: (f64, f64),
    pub pulse_width: (f64, f64),
}

/// What was asked for, if the resistors were calculated.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wanted {
    pub frequency: f64,
    pub duty: f64,
    pub pulse_width: f64,
}

/// The nearest standard resistors and what they give.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Standard {
    pub series: &'static str,
    pub parts: Parts,
    pub timing: Timing,
    /// Error of the frequency, or of the pulse width in monostable mode.
    pub error_percent: f64,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Solution {
    pub mode: Mode,
    /// As entered, or as calculated for the wanted result.
    pub parts: Parts,
    pub timing: Timing,
    pub wanted: Option<Wanted>,
    pub standard: Option<Standard>,
    /// For the standard values if there are any, otherwise for the entered ones.
    pub spread: Option<Spread>,
    pub notes: Vec<String>,
}

impl Mode {
    fn find(name: &str) -> Result<Mode, String> {
        match name.trim().to_ascii_lowercase().replace(['-', ' '], "_").as_str() {
            "" | "astable" => Ok(Astable),
            "astable_diode" => Ok(Diode),
            "monostable" => Ok(Monostable),
            _ => Err(format!("Mode: \"{}\" is unknown. Choose astable, astable_diode or monostable.", gizza_ai_number_text::shorten(name, 40))),
        }
    }

    pub fn name(self) -> &'static str {
        MODES[self as usize]
    }

    pub fn timing(self, p: Parts) -> Timing {
        match self {
            Astable => Timing { high: LN_2 * (p.r1 + p.r2) * p.c, low: LN_2 * p.r2 * p.c },
            Diode => Timing { high: LN_2 * p.r1 * p.c, low: LN_2 * p.r2 * p.c },
            Monostable => Timing { high: LN_3 * p.r1 * p.c, low: 0.0 },
        }
    }

    /// Frequency with 1.44, or pulse width with 1.1, as the datasheets print it.
    pub fn datasheet(self, p: Parts) -> f64 {
        match self {
            Astable => 1.44 / ((p.r1 + 2.0 * p.r2) * p.c),
            Diode => 1.44 / ((p.r1 + p.r2) * p.c),
            Monostable => 1.1 * p.r1 * p.c,
        }
    }
}

/// Time high with a diode across R2, in units of R1 × C: ln((2 Vcc − 3 Vd) ÷ (Vcc − 3 Vd)).
/// Wikipedia, "555 timer IC", section "Shorter duty cycle".
pub fn diode_factor(supply: f64, diode: f64) -> f64 {
    ((2.0 * supply - 3.0 * diode) / (supply - 3.0 * diode)).ln()
}

pub fn calculate(input: &Input) -> Result<Solution, String> {
    let mode = Mode::find(input.mode)?;
    let (series, step) = series::find(input.e_series)?;
    let mut notes = Vec::new();
    let r1 = parse::ohms("R1", input.r1, &mut notes)?;
    let r2 = parse::ohms("R2", input.r2, &mut notes)?;
    let c = parse::farads("C", input.c, &mut notes)?;
    let frequency = parse::hertz("Frequency", input.frequency, &mut notes)?;
    let duty = parse::duty("Duty cycle", input.duty, &mut notes)?;
    let pulse = parse::seconds("Pulse width", input.pulse_width, &mut notes)?;
    let r_tolerance = parse::tolerance("Resistor tolerance", input.r_tolerance, &mut notes)?;
    let c_tolerance = parse::tolerance("Capacitor tolerance", input.c_tolerance, &mut notes)?;

    fields_fit(mode, [r1, r2, frequency, duty, pulse].map(|f| f.is_some()))?;
    let Some(c) = c else {
        return Err("C is missing. Enter the capacitor, such as 100n or 10 uF. To get resistors, choose a capacitor first: about 1 nF to 1 µF for frequencies above 1 Hz, with the smaller values for the higher frequencies.".into());
    };

    let wanted = match mode {
        Monostable => pulse.map(|pulse_width| Wanted { frequency: 0.0, duty: 0.0, pulse_width }),
        _ => frequency.zip(duty).map(|(frequency, duty)| Wanted { frequency, duty, pulse_width: 0.0 }),
    };
    let (parts, standard) = match wanted {
        None => (Parts { r1: r1.unwrap_or(0.0), r2: r2.unwrap_or(0.0), c }, None),
        Some(wanted) => {
            let parts = resistors(mode, &wanted, c)?;
            let near = |ohms: f64| if ohms > 0.0 { series::nearest(step, ohms) } else { 0.0 };
            let rounded = Parts { r1: near(parts.r1), r2: near(parts.r2), c };
            let timing = mode.timing(rounded);
            let ratio = match mode {
                Monostable => timing.high / wanted.pulse_width,
                _ => timing.frequency() / wanted.frequency,
            };
            (parts, Some(Standard { series, parts: rounded, timing, error_percent: (ratio - 1.0) * 100.0 }))
        }
    };
    let built = standard.map_or(parts, |s| s.parts);
    let spread = (r_tolerance.is_some() || c_tolerance.is_some()).then(|| spread(mode, built, r_tolerance.unwrap_or(0.0), c_tolerance.unwrap_or(0.0)));
    warnings(mode, built, wanted.is_some(), &mut notes);
    Ok(Solution { mode, parts, timing: mode.timing(parts), wanted, standard, spread, notes })
}

/// Refuses fields that the mode does not use, and a question that is not clear.
fn fields_fit(mode: Mode, [r1, r2, frequency, duty, pulse]: [bool; 5]) -> Result<(), String> {
    let error = |text: &str| Err(text.to_string());
    if mode == Monostable {
        return match (r1, pulse) {
            _ if r2 => error("Monostable mode has only one resistor. Enter it as R1 and leave R2 empty, or choose the mode astable."),
            _ if frequency || duty => error("Monostable mode gives one pulse, so it has no frequency or duty cycle. Leave both empty and enter R1 or a pulse width, or choose the mode astable."),
            (true, true) => error("Enter either R1, to get the pulse width, or the pulse width, to get R1. Leave the other one empty."),
            (false, false) => error("Enter R1, to get the pulse width, or a pulse width, to get R1."),
            _ => Ok(()),
        };
    }
    match (r1, r2, frequency, duty) {
        _ if pulse => error("A pulse width is for the mode monostable. Choose that mode, or leave the pulse width empty and enter a frequency and a duty cycle."),
        (false, false, false, false) => error("Enter R1 and R2, to get the frequency and duty cycle, or a frequency and a duty cycle, to get R1 and R2."),
        (true, true, false, false) | (false, false, true, true) => Ok(()),
        (true, false, false, false) => error("R2 is missing. An oscillator needs R1 and R2. For one pulse with one resistor choose the mode monostable."),
        (false, true, false, false) => error("R1 is missing. Enter R1 and R2."),
        (false, false, true, false) => error("The duty cycle is missing. Enter the share of the time that the output is high, such as 60%."),
        (false, false, false, true) => error("The frequency is missing. Enter it, such as 1 kHz."),
        _ => error("Enter either R1 and R2, to get the frequency and duty cycle, or a frequency and a duty cycle, to get R1 and R2. Leave the other two fields empty."),
    }
}

/// The exact resistors for the wanted result.
fn resistors(mode: Mode, wanted: &Wanted, c: f64) -> Result<Parts, String> {
    let duty = wanted.duty / 100.0;
    // Resistance that gives one period with ln 2.
    let total = 1.0 / (wanted.frequency * LN_2 * c);
    let parts = match mode {
        Monostable => Parts { r1: wanted.pulse_width / (LN_3 * c), r2: 0.0, c },
        Diode => Parts { r1: duty * total, r2: (1.0 - duty) * total, c },
        Astable if duty <= 0.5 => {
            return Err(format!(
                "Duty cycle: the standard astable circuit is always above 50%, because C charges through R1 + R2 and discharges through R2 only. Enter more than 50%, such as 51%, or choose the mode astable_diode (a diode across R2) for {}%.",
                gizza_ai_number_text::plain(wanted.duty, show::ECHO)
            ));
        }
        // 2d − 1 written as a difference of percentages keeps 60% at exactly 20%.
        Astable => Parts { r1: (2.0 * wanted.duty - 100.0) / 100.0 * total, r2: (1.0 - duty) * total, c },
    };
    for (name, ohms) in [("R1", parts.r1), ("R2", parts.r2)] {
        if name == "R2" && mode == Monostable {
            continue;
        }
        if ohms < OHMS.0 || ohms > OHMS.1 {
            let (size, other) = if ohms < OHMS.0 { ("below 1 Ω", "smaller") } else { ("above 100 MΩ", "larger") };
            let duty = if mode == Monostable { "" } else { ", or a duty cycle that is less extreme" };
            return Err(format!("With C = {}, {name} would be {size}. Choose a {other} capacitor{duty}.", show::farads_twice(c)));
        }
    }
    Ok(parts)
}

fn spread(mode: Mode, p: Parts, r_tolerance: f64, c_tolerance: f64) -> Spread {
    let (r, c) = (r_tolerance / 100.0, c_tolerance / 100.0);
    let at = |r1: f64, r2: f64, c1: f64| mode.timing(Parts { r1: p.r1 * (1.0 + r1), r2: p.r2 * (1.0 + r2), c: p.c * (1.0 + c1) });
    let (small, large) = (at(-r, -r, -c), at(r, r, c));
    Spread {
        r_tolerance,
        c_tolerance,
        frequency: (large.frequency(), small.frequency()),
        // The duty cycle depends on the ratio of R1 and R2 only.
        duty: (at(-r, r, 0.0).duty(), at(r, -r, 0.0).duty()),
        pulse_width: (small.high, large.high),
    }
}

/// Where the real circuit will not follow the formula well.
fn warnings(mode: Mode, p: Parts, calculated: bool, notes: &mut Vec<String>) {
    let timing = mode.timing(p);
    let shown = |ohms: f64| show::ohms(ohms, show::ECHO);
    let mut low = false;
    if p.r1 < LOW_OHMS {
        low = true;
        notes.push(format!(
            "R1 = {} is below 1 kΩ, the lowest value for which the LM555 datasheet specifies the timing. While the output is low, pin 7 also has to take the current through R1: about {} at a 5 V supply and {} at 15 V.",
            shown(p.r1), show::amps(5.0 / p.r1), show::amps(15.0 / p.r1)
        ));
    }
    if mode != Monostable && p.r2 < LOW_OHMS {
        low = true;
        notes.push(format!(
            "R2 = {} is below 1 kΩ, the lowest value for which the LM555 datasheet specifies the timing. C discharges through R2 and pin 7, so the voltage that stays on pin 7 makes the low time longer than calculated.",
            shown(p.r2)
        ));
    }
    if low && calculated {
        notes.push("A smaller capacitor gives larger resistors for the same result.".into());
    }
    let (charge, name) = match mode {
        Astable => (p.r1 + p.r2, "R1 + R2"),
        Diode if p.r2 > p.r1 => (p.r2, "R2"),
        _ => (p.r1, "R1"),
    };
    if charge > HIGH_OHMS.0 {
        let which = if charge > HIGH_OHMS.1 { "too large even at 15 V" } else { "too large for a 5 V supply" };
        notes.push(format!(
            "{name} = {} is {which}: the NE555 datasheet limits the timing resistance to about 3.4 MΩ at 5 V and 10 MΩ at 15 V, because the inputs of the timer take a small current themselves. {}",
            shown(charge), if p.c > GRAPH_FARADS.1 { "Such a long time is hardly practical with one 555." } else if calculated { "A larger capacitor gives smaller resistors." } else { "Use smaller resistors and a larger capacitor." }
        ));
    }
    if p.c < GRAPH_FARADS.0 * (1.0 - 1e-9) {
        notes.push(format!("C = {} is below 1 nF, where the graphs in the NE555 datasheet begin. The capacitance of the board and the pins, often 10 pF or more, adds to C and makes the real times longer.", show::farads(p.c)));
    }
    if p.c > GRAPH_FARADS.1 * (1.0 + 1e-9) {
        notes.push(format!("C = {} is above 100 µF, where the graphs in the NE555 datasheet end. Large electrolytic capacitors leak, which makes the real times longer, and with large resistors the timer may never switch.", show::farads(p.c)));
    }
    if mode == Monostable {
        if timing.high < SHORT_PULSE * (1.0 - 1e-9) {
            notes.push(format!("A pulse of {} is shorter than 10 µs, the shortest that the NE555 datasheet gives. The real pulse can be longer.", show::seconds(timing.high)));
        }
    } else if timing.frequency() > HIGH_HERTZ * (1.0 + 1e-9) {
        notes.push(format!("{} is above 100 kHz, the highest frequency that the NE555 datasheet advises. The real frequency will be lower than calculated. The datasheet suggests a CMOS timer such as the TLC555 for more.", show::hertz(timing.frequency())));
    }
    if mode == Diode {
        let high = |supply: f64| show::seconds(diode_factor(supply, DIODE_VOLTS) * p.r1 * p.c);
        notes.push(format!(
            "The formulas for the diode circuit leave out the voltage across the diode, so they are approximate. With 0.7 V across it, as for a 1N4148, the time high is about {} at a 5 V supply (45% longer) and {} at 15 V (11% longer). The time low stays the same.",
            high(5.0), high(15.0)
        ));
    }
}
