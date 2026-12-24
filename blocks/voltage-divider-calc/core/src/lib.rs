//! Resistive voltage divider: Vout = Vin × R2 ÷ (R1 + R2), solved for any of the four
//! values, with an optional load in parallel with R2.
mod parse;
mod series;
mod show;
#[cfg(test)]
mod tests;

pub use parse::{MAX_CHARS, MAX_OHMS, MAX_VOLTS, MIN_OHMS, MIN_VOLTS, NOTE_OHMS};
use show::{amps, ohms, round, volts, watts};

/// Standard values are suggested in this range, in Ω.
pub const STANDARD_RANGE: (f64, f64) = (1.0, 1e7);
/// In W: what the most common resistors can stand.
pub const COMMON_RATING: f64 = 0.25;
/// Part of the unloaded voltage that a load may take away without a note.
pub const NOTE_DROP: f64 = 0.1;
/// Differences smaller than this part of a value are mostly rounding errors.
const TOO_CLOSE: f64 = 1e-9;

/// All fields as text. The one to calculate is blank or "solve". `load` can be blank.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub vin: &'a str,
    pub r1: &'a str,
    pub r2: &'a str,
    pub vout: &'a str,
    pub load: &'a str,
}

/// A resistor that can be bought in place of the calculated one.
#[derive(Debug, Clone, PartialEq)]
pub struct Standard {
    pub series: &'static str,
    pub ohms: f64,
    /// The output voltage with it.
    pub vout: f64,
    /// How far that is from the wanted voltage.
    pub error_percent: f64,
}

/// V, Ω, A and W, rounded to 6 significant digits. Currents have no sign.
#[derive(Debug)]
pub struct Solution {
    /// "vin", "r1", "r2" or "vout".
    pub solved_for: &'static str,
    /// The answer with its unit.
    pub result: String,
    pub vin: f64,
    pub r1: f64,
    pub r2: f64,
    /// With the load connected, if there is one.
    pub vout: f64,
    pub load: Option<f64>,
    pub vout_without_load: Option<f64>,
    /// Through R1, from the source.
    pub current: f64,
    pub r2_current: f64,
    pub load_current: Option<f64>,
    pub r1_power: f64,
    pub r2_power: f64,
    pub load_power: Option<f64>,
    pub total_power: f64,
    /// R1 and R2 in parallel.
    pub output_resistance: f64,
    /// For a calculated resistor.
    pub standard: Vec<Standard>,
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

fn parallel(a: f64, b: Option<f64>) -> f64 {
    b.map_or(a, |b| a / (1.0 + a / b))
}

/// What only voltages can get wrong.
fn check_voltages(vin: f64, vout: f64) -> Result<(), String> {
    let (i, o) = (volts(vin), volts(vout));
    if vin * vout < 0.0 {
        return Err(format!("vin ({i}) and vout ({o}) have opposite signs. A divider between vin and ground (0 V) cannot do that. Enter both with the same sign, measured from ground."));
    }
    if (vin - vout).abs() <= TOO_CLOSE * vin.abs() {
        return Err(format!("vout is practically the same as vin ({i}), so no divider is needed. Enter a vout between 0 V and vin."));
    }
    if vout.abs() > vin.abs() {
        return Err(format!("vout ({o}) is larger than vin ({i}). Resistors can only lower a voltage. Check the units and whether the two are swapped; a higher voltage needs a boost converter."));
    }
    Ok(())
}

pub fn calculate(input: &Input) -> Result<Solution, String> {
    let mut notes = Vec::new();
    let vin = parse::voltage("vin", input.vin, &mut notes)?;
    let r1 = parse::resistance("r1", input.r1, &mut notes)?;
    let r2 = parse::resistance("r2", input.r2, &mut notes)?;
    let vout = parse::voltage("vout", input.vout, &mut notes)?;
    let load = parse::load(input.load, &mut notes)?;
    if let (Some(i), Some(o)) = (vin, vout) {
        check_voltages(i, o)?;
    }

    // With a load, R2 and the load in parallel take the place of R2.
    let lower_name = if load.is_some() { "(R2 ∥ load)" } else { "R2" };
    let lower_text = |r2: f64| match load {
        Some(l) => format!("R2 ∥ load = {} ∥ {} = {}. ", ohms(r2), ohms(l), ohms(parallel(r2, load))),
        None => String::new(),
    };
    let (solved_for, vin, r1, r2, vout, calculation) = match (vin, r1, r2, vout) {
        (Some(vin), Some(r1), Some(r2), None) => {
            let lower = parallel(r2, load);
            let vout = vin * (lower / (r1 + lower));
            let text = format!("{}Vout = Vin × {lower_name} ÷ (R1 + {lower_name}) = {} × {} ÷ ({} + {}) = {}", lower_text(r2), volts(vin), ohms(lower), ohms(r1), ohms(lower), volts(vout));
            ("vout", vin, r1, r2, vout, text)
        }
        (None, Some(r1), Some(r2), Some(vout)) => {
            let lower = parallel(r2, load);
            let vin = vout * (1.0 + r1 / lower);
            let text = format!("{}Vin = Vout × (R1 + {lower_name}) ÷ {lower_name} = {} × ({} + {}) ÷ {} = {}", lower_text(r2), volts(vout), ohms(r1), ohms(lower), ohms(lower), volts(vin));
            ("vin", vin, r1, r2, vout, text)
        }
        (Some(vin), None, Some(r2), Some(vout)) => {
            let lower = parallel(r2, load);
            let r1 = lower * ((vin - vout) / vout);
            let text = format!("{}R1 = {lower_name} × (Vin − Vout) ÷ Vout = {} × ({} − {}) ÷ {} = {}", lower_text(r2), ohms(lower), volts(vin), volts(vout), volts(vout), ohms(r1));
            ("r1", vin, r1, r2, vout, text)
        }
        (Some(vin), Some(r1), None, Some(vout)) => {
            let lower = r1 * (vout / (vin - vout));
            let mut text = format!("{lower_name} = R1 × Vout ÷ (Vin − Vout) = {} × {} ÷ ({} − {}) = {}", ohms(r1), volts(vout), volts(vin), volts(vout), ohms(lower));
            let r2 = match load {
                None => lower,
                Some(l) => {
                    let rest = 1.0 - lower / l;
                    if rest <= TOO_CLOSE {
                        return Err(format!(
                            "No r2 can give {} with this load. R1 and the load alone already give {}, and r2 can only lower that. Use an r1 below {}, or a load with a higher resistance.",
                            volts(vout),
                            volts(vin * (l / (r1 + l))),
                            ohms(l * ((vin - vout) / vout))
                        ));
                    }
                    let r2 = lower / rest;
                    text += &format!(". R2 = 1 ÷ (1 ÷ {} − 1 ÷ {}) = {}", ohms(lower), ohms(l), ohms(r2));
                    r2
                }
            };
            ("r2", vin, r1, r2, vout, text)
        }
        (Some(_), Some(_), Some(_), Some(_)) => {
            return Err("All four values are given, so there is nothing to calculate. Empty the one you want to calculate (vin, r1, r2 or vout), or write solve in it.".into());
        }
        (Some(vin), None, None, Some(vout)) => {
            let ratio = (vin - vout) / vout;
            let lower = parallel(1e4, load);
            return Err(format!(
                "r1 and r2 are both missing, and many pairs give {}. Choose one of them; the other is calculated. For example, r2 = 10k needs r1 = {}. R1 is always {} × {lower_name}.",
                volts(vout),
                ohms(lower * ratio),
                show::number(ratio)
            ));
        }
        _ => {
            let missing: Vec<&str> = [("vin", vin.is_none()), ("r1", r1.is_none()), ("r2", r2.is_none()), ("vout", vout.is_none())].iter().filter(|(_, m)| *m).map(|(n, _)| *n).collect();
            return Err(format!("Too many unknown values: {} are empty or \"solve\". Enter three of vin, r1, r2 and vout; the fourth is calculated.", missing.join(", ")));
        }
    };

    let output_with = |r1: f64, r2: f64, load: Option<f64>| {
        let lower = parallel(r2, load);
        vin * (lower / (r1 + lower))
    };
    let vout_without_load = load.map(|_| output_with(r1, r2, None));
    let drop = (vin - vout).abs();
    let (r1_power, r2_power, load_power) = (drop * drop / r1, vout * vout / r2, load.map(|l| vout * vout / l));

    let calculated = match solved_for {
        "r1" => Some(r1),
        "r2" => Some(r2),
        _ => None,
    };
    let mut standard = Vec::new();
    let mut standard_text = String::new();
    if let Some(r) = calculated {
        let name = solved_for.to_uppercase();
        if (STANDARD_RANGE.0..=STANDARD_RANGE.1).contains(&round(r)) {
            standard_text = format!("\n\nStandard values for {name}:");
            for (series, tolerance, values) in series::all() {
                let output = |s: f64| if solved_for == "r1" { output_with(s, r2, load) } else { output_with(r1, s, load) };
                let off = |s: f64| (output(s) - vout) / vout * 100.0;
                let [low, high] = series::around(&values, round(r));
                let best = if off(low).abs() <= off(high).abs() { low } else { high };
                // To hundredths of a percent, and never -0.
                let error_percent = (off(best) * 100.0).round() / 100.0 + 0.0;
                let error = match error_percent {
                    _ if (best - r).abs() <= TOO_CLOSE * r => "exactly the calculated value".to_string(),
                    0.0 => "less than 0.01% off".to_string(),
                    e => format!("{e:+}%"),
                };
                standard_text += &format!("\n- {series} ({tolerance}): {} gives Vout = {} ({error})", ohms(best), volts(output(best)));
                standard.push(Standard { series, ohms: round(best), vout: round(output(best)), error_percent });
            }
        } else {
            notes.push(format!("{name} would be {}, outside the 1 Ω to 10 MΩ of common resistors, so no standard value is shown. Choose another value for the other resistor.", ohms(r)));
        }
    }
    for (name, power) in [("R1", r1_power), ("R2", r2_power)] {
        if power > COMMON_RATING * (1.0 + TOO_CLOSE) {
            notes.push(format!("{name} turns {} into heat, more than a common 1/4 W resistor can stand. Use a higher power rating, or larger values for R1 and R2.", watts(power)));
        }
    }
    if let Some(free) = vout_without_load {
        let lost = 1.0 - vout / free;
        if lost > NOTE_DROP {
            notes.push(format!("The load lowers the output by {:.0}%, from {} to {}. If the load changes, so does the voltage. Smaller R1 and R2, or a voltage regulator or buffer, keep it steadier.", lost * 100.0, volts(free), volts(vout)));
        }
    }

    let with_load = if load.is_some() { ", with the load" } else { "" };
    let lines = [
        ("vin", "Input voltage (Vin)".to_string(), volts(vin)),
        ("r1", "R1 (top, from input to output)".to_string(), ohms(r1)),
        ("r2", "R2 (bottom, from output to ground)".to_string(), ohms(r2)),
        ("vout", format!("Output voltage (Vout, across R2{with_load})"), volts(vout)),
    ];
    let result = lines.iter().find(|l| l.0 == solved_for).map(|l| l.2.clone()).unwrap_or_default();
    let mut report = String::new();
    for (_, name, value) in lines.iter().filter(|l| l.0 == solved_for) {
        report += &format!("{name}: {value}\n");
    }
    for (_, name, value) in lines.iter().filter(|l| l.0 != solved_for) {
        report += &format!("\n{name}: {value}");
    }
    let (current, r2_current, load_current) = (drop / r1, vout.abs() / r2, load.map(|l| vout.abs() / l));
    if let (Some(l), Some(free), Some(i)) = (load, vout_without_load, load_current) {
        report += &format!("\nLoad (parallel to R2): {}\nOutput voltage without the load: {}\n\nCurrent from the source: {}\nCurrent through R2: {}\nCurrent through the load: {}", ohms(l), volts(free), amps(current), amps(r2_current), amps(i));
    } else {
        report += &format!("\n\nCurrent: {}", amps(current));
    }
    let total_power = r1_power + r2_power + load_power.unwrap_or(0.0);
    report += &format!("\nPower: R1 {}, R2 {}", watts(r1_power), watts(r2_power));
    if let Some(p) = load_power {
        report += &format!(", load {}", watts(p));
    }
    let output_resistance = parallel(r1, Some(r2));
    report += &format!(", total {}\nOutput resistance (R1 ∥ R2): {}", watts(total_power), ohms(output_resistance));
    report += &standard_text;
    report += &format!("\n\nCalculation: {calculation}");
    if !notes.is_empty() {
        report += "\n\nNotes:";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(Solution {
        solved_for,
        result,
        vin: round(vin),
        r1: round(r1),
        r2: round(r2),
        vout: round(vout),
        load: load.map(round),
        vout_without_load: vout_without_load.map(round),
        current: round(current),
        r2_current: round(r2_current),
        load_current: load_current.map(round),
        r1_power: round(r1_power),
        r2_power: round(r2_power),
        load_power: load_power.map(round),
        total_power: round(total_power),
        output_resistance: round(output_resistance),
        standard,
        calculation,
        notes,
        report,
    })
}
