//! Ohm's law and power of a resistor: V = I × R and P = V × I, solved for the other two
//! from any two of voltage, current, resistance and power.
mod parse;
mod show;
#[cfg(test)]
mod tests;

pub use parse::{is_unknown, MAX, MAX_CHARS, MIN, NOTE_AMPS};
use parse::{field, Kind, KINDS};
use show::{amps, ohms, round, volts, watts};

/// All fields as text. The two to calculate are blank or "solve".
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub voltage: &'a str,
    pub current: &'a str,
    pub resistance: &'a str,
    pub power: &'a str,
}

/// V, A, Ω and W, rounded to 6 significant digits.
#[derive(Debug)]
pub struct Solution {
    /// The names of the two calculated values.
    pub solved_for: [&'static str; 2],
    /// Both answers with their units.
    pub result: String,
    pub voltage: f64,
    pub current: f64,
    pub resistance: f64,
    pub power: f64,
    /// One formula with its numbers for each answer.
    pub calculation: [String; 2],
    pub notes: Vec<String>,
    /// The given values with their units.
    given: String,
}

impl Solution {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut report = format!("{}\n\nGiven:\n{}\n\nCalculation:", self.result.replace(", ", "\n"), self.given);
        for line in &self.calculation {
            report += &format!("\n- {line}");
        }
        if !self.notes.is_empty() {
            report += "\n\nNotes:";
            for note in &self.notes {
                report += &format!("\n- {note}");
            }
        }
        report
    }
}

fn show(kind: Kind, x: f64) -> String {
    match kind {
        Kind::Voltage => volts(x),
        Kind::Current => amps(x),
        Kind::Resistance => ohms(x),
        Kind::Power => watts(x),
    }
}

fn title(kind: Kind) -> &'static str {
    ["Voltage", "Current", "Resistance", "Power"][kind as usize]
}

/// Values that contradict each other, or leave the others open.
fn check(v: Option<f64>, i: Option<f64>, r: Option<f64>, p: Option<f64>) -> Result<(), String> {
    let zero = Some(0.0);
    let not_zero = |x: Option<f64>| x.is_some_and(|x| x != 0.0);
    let message = if v == zero && i == zero {
        "Voltage and current are both 0, which is true for every resistance. Enter the resistance and one other value."
    } else if v == zero && r == zero {
        "Voltage and resistance are both 0, so the current can be anything. Enter the current instead of one of them."
    } else if v == zero && p == zero {
        "Voltage and power are both 0, so current and resistance can be anything. Enter the current or the resistance instead of the power."
    } else if i == zero && p == zero {
        "Current and power are both 0, so voltage and resistance can be anything. Enter the voltage or the resistance instead of the power."
    } else if r == zero && p == zero {
        "Resistance and power are both 0, so the current can be anything. Enter the current instead of the power."
    } else if not_zero(v) && (i == zero || p == zero) {
        "There is a voltage but no current. That is an open circuit with infinite resistance, which cannot be calculated. Enter a current or power above 0."
    } else if not_zero(v) && r == zero {
        "The resistance is 0 Ω, a short circuit. With a voltage, the current would be infinite. Enter a resistance above 0, such as that of the wires."
    } else if not_zero(p) && (v == zero || i == zero || r == zero) {
        "The power is above 0, but one of the other values is 0. A resistor takes up power only if voltage, current and resistance are all above 0. Check the value that is 0."
    } else {
        match (v, i) {
            (Some(v), Some(i)) if v * i < 0.0 => {
                return Err(format!("Voltage ({}) and current ({}) have opposite signs, so the resistance would be negative. For a resistor both have the same sign. Leave out the minus sign if the direction does not matter.", volts(v), amps(i)));
            }
            _ => return Ok(()),
        }
    };
    Err(message.into())
}

pub fn calculate(input: &Input) -> Result<Solution, String> {
    let mut notes = Vec::new();
    let v = field(Kind::Voltage, input.voltage, &mut notes)?;
    let i = field(Kind::Current, input.current, &mut notes)?;
    let r = field(Kind::Resistance, input.resistance, &mut notes)?;
    let p = field(Kind::Power, input.power, &mut notes)?;
    let known: Vec<(Kind, f64)> = KINDS.into_iter().zip([v, i, r, p]).filter_map(|(k, x)| Some((k, x?))).collect();
    let names = known.iter().map(|(k, _)| k.name()).collect::<Vec<_>>().join(", ");
    match known.len() {
        0 => return Err("Enter two of voltage, current, resistance and power. The other two are calculated.".into()),
        1 => return Err(format!("Only {names} is given. Enter one more of voltage, current, resistance and power. The other two are calculated.")),
        2 => {}
        n => return Err(format!("{n} values are given ({names}), but two are enough and more can contradict each other. Keep two, and empty the others or write solve in them.")),
    }
    check(v, i, r, p)?;

    let (vt, it, rt, pt) = (volts(v.unwrap_or(0.0)), amps(i.unwrap_or(0.0)), ohms(r.unwrap_or(0.0)), watts(p.unwrap_or(0.0)));
    // A square of a negative value needs brackets as well, so all have them.
    let (v, i, r, p, first, second) = match (v, i, r, p) {
        (Some(v), Some(i), _, _) => (v, i, v / i, v * i, format!("R = V ÷ I = {vt} ÷ {it}"), format!("P = V × I = {vt} × {it}")),
        (Some(v), _, Some(r), _) => (v, v / r, r, v * v / r, format!("I = V ÷ R = {vt} ÷ {rt}"), format!("P = V² ÷ R = ({vt})² ÷ {rt}")),
        (Some(v), _, _, Some(p)) => (v, p / v, v * v / p, p, format!("I = P ÷ V = {pt} ÷ {vt}"), format!("R = V² ÷ P = ({vt})² ÷ {pt}")),
        (_, Some(i), Some(r), _) => (i * r, i, r, i * i * r, format!("V = I × R = {it} × {rt}"), format!("P = I² × R = ({it})² × {rt}")),
        (_, Some(i), _, Some(p)) => (p / i, i, p / (i * i), p, format!("V = P ÷ I = {pt} ÷ {it}"), format!("R = P ÷ I² = {pt} ÷ ({it})²")),
        (_, _, Some(r), Some(p)) => {
            if p > 0.0 {
                notes.push("Power and resistance do not tell the direction of the current, so voltage and current are given as positive.".into());
            }
            ((p * r).sqrt(), (p / r).sqrt(), r, p, format!("V = √(P × R) = √({pt} × {rt})"), format!("I = √(P ÷ R) = √({pt} ÷ {rt})"))
        }
        _ => return Err("Enter two of voltage, current, resistance and power.".into()),
    };
    let all = [v, i, r, p].map(round);
    let line = |k: Kind| format!("{}: {}", title(k), show(k, all[k as usize]));
    let solved: Vec<Kind> = KINDS.into_iter().filter(|k| known.iter().all(|(g, _)| g != k)).collect();
    let (a, b) = (solved[0], solved[1]);
    Ok(Solution {
        solved_for: [a.name(), b.name()],
        result: format!("{}, {}", line(a), line(b)),
        voltage: all[0],
        current: all[1],
        resistance: all[2],
        power: all[3],
        calculation: [format!("{first} = {}", show(a, all[a as usize])), format!("{second} = {}", show(b, all[b as usize]))],
        notes,
        given: known.iter().map(|(k, _)| line(*k)).collect::<Vec<_>>().join("\n"),
    })
}
