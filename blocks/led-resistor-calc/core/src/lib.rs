//! Series resistor for one LED or several in series: R = (supply − LEDs × forward voltage) ÷ current,
//! with the preferred values around it.
mod parse;
mod series;
mod show;
#[cfg(test)]
mod tests;

pub use parse::{AMPS, MAX_CHARS, MAX_LEDS, VOLTS};
pub use series::NAMES;
use parse::Field;
use show::{amps, number, ohms, round, volts, watts};

/// Standard values are suggested in this range, in Ω.
pub const STANDARD_RANGE: (f64, f64) = (0.1, 1e7);
/// Common power ratings in W.
const RATINGS: [(f64, &str); 8] = [(0.125, "1/8 W"), (0.25, "1/4 W"), (0.5, "1/2 W"), (1.0, "1 W"), (2.0, "2 W"), (3.0, "3 W"), (5.0, "5 W"), (10.0, "10 W")];
/// The rating is at least this many times the power.
pub const RATING_FACTOR: f64 = 2.0;
/// In W: above this, a note suggests an LED driver.
pub const HOT: f64 = 1.0;
/// If a forward voltage 0.1 V lower raises the current by more than this part, a note says so.
pub const NOTE_RISE: f64 = 0.2;
/// In V: with several LEDs, a higher forward voltage may be meant for all of them together.
pub const NOTE_FORWARD: f64 = 4.0;
/// In V: single LEDs need more.
pub const LOW_FORWARD: f64 = 1.0;
/// In V: a higher supply is dangerous to touch.
pub const DANGER: f64 = 60.0;
const TOO_CLOSE: f64 = 1e-9;

/// All fields as text. A blank `leds` is 1, a blank `e_series` is E24.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub supply: &'a str,
    pub forward_voltage: &'a str,
    pub current: &'a str,
    pub leds: &'a str,
    pub e_series: &'a str,
}

/// A resistor that can be bought, and what happens with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Standard {
    pub ohms: f64,
    pub current: f64,
    /// How far that is from the wanted current.
    pub error_percent: f64,
    pub resistor_power: f64,
}

/// V, Ω, A and W, rounded to 6 significant digits.
#[derive(Debug)]
pub struct Solution {
    pub result: String,
    pub resistance: f64,
    pub series: &'static str,
    pub nearest: Option<Standard>,
    /// The lowest standard value that keeps the current at or below the wanted one.
    pub next_higher: Option<Standard>,
    pub supply: f64,
    pub forward_voltage: f64,
    pub leds: u32,
    pub current: f64,
    /// Of all LEDs together.
    pub led_voltage: f64,
    pub resistor_voltage: f64,
    pub resistor_power: f64,
    /// In W. None if it would have to be above 10 W.
    pub rating: Option<f64>,
    /// Of one LED.
    pub led_power: f64,
    pub total_power: f64,
    pub efficiency_percent: f64,
    pub calculation: String,
    pub notes: Vec<String>,
    report: String,
}

impl Solution {
    /// The result as text for the page.
    pub fn report(&self) -> &str {
        &self.report
    }
}

pub fn calculate(input: &Input) -> Result<Solution, String> {
    let mut notes = Vec::new();
    let supply = parse::voltage(Field::Supply, input.supply, &mut notes)?;
    let forward = parse::voltage(Field::Forward, input.forward_voltage, &mut notes)?;
    let current = parse::current(input.current, &mut notes)?;
    let leds = parse::leds(input.leds)?;
    let (series, tolerance, values) = series::find(input.e_series)?;

    let count = f64::from(leds);
    let led_voltage = count * forward;
    let drop = supply - led_voltage;
    if drop <= TOO_CLOSE * supply {
        let needs = if leds == 1 { format!("The LED needs {}", volts(forward)) } else { format!("{leds} LEDs in series need {leds} × {} = {}", volts(forward), volts(led_voltage)) };
        // The most that still leaves some voltage for the resistor.
        let fit = (supply / forward - TOO_CLOSE).ceil() - 1.0;
        let advice = if fit >= 1.0 {
            format!("At most {fit} of these LEDs can be in series here. Make several strings, each with its own resistor, and calculate one string at a time.")
        } else {
            "Use a higher supply voltage or a boost LED driver, and check that supply and forward_voltage are not swapped.".to_string()
        };
        return Err(format!("{needs}, but the supply is {}. It must be higher, so that some voltage is left for the resistor. {advice}", volts(supply)));
    }

    let resistance = drop / current;
    let power = drop * current;
    let standard = STANDARD_RANGE.0 <= round(resistance) && round(resistance) <= STANDARD_RANGE.1;
    let with = |r: f64| Standard {
        ohms: round(r),
        current: round(drop / r),
        // To hundredths of a percent, and never -0.
        error_percent: ((resistance / r - 1.0) * 1e4).round() / 100.0 + 0.0,
        resistor_power: round(drop * drop / r),
    };
    let pair = standard.then(|| series::around(&values, round(resistance)));
    let (nearest, next_higher) = (pair.map(|p| with(p.0)), pair.map(|p| with(p.1)));
    // The lowest resistance gets the hottest.
    let most = nearest.as_ref().map_or(power, |n| n.resistor_power.max(power));
    let rating = RATINGS.into_iter().find(|(w, _)| *w * (1.0 + TOO_CLOSE) >= RATING_FACTOR * most);

    if leds > 1 && forward > NOTE_FORWARD {
        notes.push(format!("forward_voltage was read as {} for each LED, {} for all {leds}. If {} is for all of them together, set leds to 1.", volts(forward), volts(led_voltage), volts(forward)));
    }
    if forward < LOW_FORWARD {
        notes.push(format!("A forward voltage of {} is unusually low for an LED. Most need 1.2 V (infrared) to 3.6 V (blue, white).", volts(forward)));
    }
    let rise = 0.1 * count / drop;
    if rise > NOTE_RISE * (1.0 + TOO_CLOSE) {
        let each = if leds == 1 { "the LED needs" } else { "each LED needs" };
        notes.push(format!("Only {} is left for the resistor, so the current is hard to predict: if {each} 0.1 V less than entered, it rises by {:.0}%. A higher supply voltage, fewer LEDs in series or a constant-current driver is better.", volts(drop), rise * 100.0));
    }
    if most > HOT * (1.0 + TOO_CLOSE) {
        notes.push(format!("The resistor turns {} into heat and gets hot. A constant-current LED driver wastes less.", watts(most)));
    }
    if supply > DANGER {
        notes.push("A supply above 60 V DC can be dangerous to touch. Check the voltage rating of the resistor too, not only its power.".into());
    }
    if !standard {
        notes.push(format!("{} is outside the 0.1 Ω to 10 MΩ of common resistors, so no standard value is shown.", ohms(resistance)));
    }

    let mut result = ohms(resistance);
    let mut standard_text = String::new();
    if let (Some(n), Some(h)) = (&nearest, &next_higher) {
        let describe = |s: &Standard| {
            let error = match s.error_percent {
                _ if (s.ohms - resistance).abs() <= 1e-6 * resistance => "exactly the calculated value".to_string(),
                0.0 => "less than 0.01% off".to_string(),
                e => format!("{e:+}%"),
            };
            format!("{} gives {} ({error})", ohms(s.ohms), amps(s.current))
        };
        result += &format!(" (nearest {series} value: {}", ohms(n.ohms));
        standard_text += &format!("\nNearest {series} value ({tolerance}): {}", describe(n));
        if h != n {
            result += &format!("; next higher: {}", ohms(h.ohms));
            standard_text += &format!(", more than you want\nNext higher {series} value: {}, the safer choice", describe(h));
        }
        result += ")";
    }
    let calculation = if leds == 1 {
        format!("R = (supply − forward voltage) ÷ current = ({} − {}) ÷ {} = {}", volts(supply), volts(forward), amps(current), ohms(resistance))
    } else {
        format!("R = (supply − LEDs × forward voltage) ÷ current = ({} − {leds} × {}) ÷ {} = {}", volts(supply), volts(forward), amps(current), ohms(resistance))
    };
    let (led_power, total_power, efficiency) = (forward * current, supply * current, round(led_voltage / supply * 100.0));
    let string = if leds == 1 { format!("1 LED, {}", volts(forward)) } else { format!("{leds} LEDs in series, {leds} × {} = {}", volts(forward), volts(led_voltage)) };
    let rating_text = match rating {
        Some((_, text)) => format!("use a resistor rated {text} or more"),
        None => "more than a 10 W resistor should take".to_string(),
    };
    let each = if leds == 1 { "the LED" } else { "each LED" };
    let mut report = format!(
        "Resistor: {}{standard_text}\n\nSupply: {}\nLEDs: {string}\nCurrent: {}\nVoltage across the resistor: {}\n\nPower in the resistor: {} ({rating_text})\nPower in {each}: {}\nTotal power: {}, {}% of it in the LED{}\n\nCalculation: {calculation}",
        ohms(resistance),
        volts(supply),
        amps(current),
        volts(drop),
        watts(power),
        watts(led_power),
        watts(total_power),
        number((efficiency * 10.0).round() / 10.0),
        if leds == 1 { "" } else { "s" },
    );
    if !notes.is_empty() {
        report += "\n\nNotes:";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(Solution {
        result,
        resistance: round(resistance),
        series,
        nearest,
        next_higher,
        supply: round(supply),
        forward_voltage: round(forward),
        leds,
        current: round(current),
        led_voltage: round(led_voltage),
        resistor_voltage: round(drop),
        resistor_power: round(power),
        rating: rating.map(|r| r.0),
        led_power: round(led_power),
        total_power: round(total_power),
        efficiency_percent: efficiency,
        calculation,
        notes,
        report,
    })
}
