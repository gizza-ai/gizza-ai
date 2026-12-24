//! Pressure, volume, amount or temperature of an ideal gas from the other three:
//! P × V = n × R × T. With a mass also the molar mass, and the density.
mod parse;
mod show;
#[cfg(test)]
mod tests;
mod units;

use parse::{Gas, Value};
pub use parse::{is_solve, MAX_CHARS, MAX_VALUE, MIN_VALUE};
use show::{number, round};

/// J/(mol·K), which is the same as L·kPa/(mol·K). Exact in the SI since 2019.
pub const R: f64 = 8.31446261815324;
/// In L/mol. A usual rule: from here on up, the error is below about 1% for gases of
/// two atoms such as N2.
pub const REAL_GAS: f64 = 5.0;
/// In L/mol. Liquid nitrogen has 0.035.
const LIQUID: f64 = 0.035;
/// g/mol of H2, less no gas has.
const LIGHTEST: f64 = 2.0;

/// All fields as text. The one to calculate is blank or "solve".
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub pressure: &'a str,
    pub volume: &'a str,
    pub amount: &'a str,
    pub temperature: &'a str,
    /// A number, a formula or a name. Needed only if the amount is a mass.
    pub molar_mass: &'a str,
}

/// Numbers are rounded to 6 significant digits.
#[derive(Debug)]
pub struct Solution {
    /// "pressure", "volume", "amount", "temperature" or "molar_mass".
    pub solved_for: &'static str,
    /// The answer with its unit.
    pub result: String,
    pub other_units: Vec<String>,
    /// Absolute.
    pub kilopascals: f64,
    pub liters: f64,
    pub moles: f64,
    pub kelvin: f64,
    pub grams: Option<f64>,
    pub molar_mass: Option<f64>,
    pub formula: Option<String>,
    /// g/L, the same number as kg/m³.
    pub density: Option<f64>,
    pub molecules: String,
    /// L/mol
    pub molar_volume: f64,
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
    let pressure = parse::pressure(input.pressure, &mut notes)?;
    let volume = parse::volume(input.volume, &mut notes)?;
    let given_mm = parse::molar_mass(input.molar_mass, &mut notes)?;
    let gas = parse::amount(input.amount, given_mm.is_some(), &mut notes)?;
    let temperature = parse::temperature(input.temperature, &mut notes)?;

    let mut missing: Vec<&str> = [("pressure", pressure.is_none()), ("volume", volume.is_none()), ("amount", gas.is_none()), ("temperature", temperature.is_none())]
        .iter()
        .filter(|(_, m)| *m)
        .map(|(n, _)| *n)
        .collect();
    let mut mm = given_mm.as_ref().map(|m| m.value);
    if is_solve(input.molar_mass) {
        missing.push("molar_mass");
        if missing.len() == 1 && matches!(gas, Some(Gas::Moles(_))) {
            return Err("The molar mass can only be calculated from a mass. Enter the amount in g, such as 5 g.".into());
        }
    }
    if missing.len() > 1 {
        let (last, rest) = missing.split_last().ok_or("Enter three values.")?;
        return Err(format!("Too many unknown values: {} and {last} are empty or \"solve\". Enter all but one of pressure, volume, amount and temperature; the remaining one is calculated.", rest.join(", ")));
    }
    if missing.is_empty() && !(mm.is_none() && matches!(gas, Some(Gas::Grams(_)))) {
        return Err("All values are filled in, so there is nothing to calculate. Empty the field you want to calculate, or write solve in it.".into());
    }

    // kPa, L, mol, K and g everywhere.
    let mut steps = Vec::new();
    let moles = match &gas {
        Some(Gas::Moles(n)) => Some(n.value),
        Some(Gas::Grams(g)) => match mm {
            Some(mm) => {
                let n = g.value / mm;
                steps.push(format!("n = m ÷ M = {} g ÷ {} g/mol = {} mol", number(g.value), number(mm), number(n)));
                Some(n)
            }
            None if missing.iter().all(|m| *m == "molar_mass") => None,
            None => return Err("The molar mass is missing. It is needed to convert grams to moles. Enter it in g/mol, such as 44.01, or as a formula, such as CO2. Or enter the amount in mol.".into()),
        },
        None => None,
    };
    let (known_p, known_v, known_t) = (pressure.as_ref().map(|v| v.value), volume.as_ref().map(|v| v.value), temperature.as_ref().map(|v| v.value));
    let (p_text, v_text, t_text) = (known_p.map(|p| format!("{} kPa", number(p))), known_v.map(|v| format!("{} L", number(v))), known_t.map(|t| format!("{} K", number(t))));
    let (p_text, v_text, t_text) = (p_text.unwrap_or_default(), v_text.unwrap_or_default(), t_text.unwrap_or_default());
    let r = "8.314462618";
    let (mut solved_for, p, v, n, t) = match (known_p, known_v, moles, known_t) {
        (None, Some(v), Some(n), Some(t)) => {
            let p = n * R * t / v;
            steps.push(format!("P = n × R × T ÷ V = {} mol × {r} × {t_text} ÷ {v_text} = {} kPa", number(n), number(p)));
            ("pressure", p, v, n, t)
        }
        (Some(p), None, Some(n), Some(t)) => {
            let v = n * R * t / p;
            steps.push(format!("V = n × R × T ÷ P = {} mol × {r} × {t_text} ÷ {p_text} = {} L", number(n), number(v)));
            ("volume", p, v, n, t)
        }
        (Some(p), Some(v), None, Some(t)) => {
            let n = p * v / (R * t);
            steps.push(format!("n = P × V ÷ (R × T) = {p_text} × {v_text} ÷ ({r} × {t_text}) = {} mol", number(n)));
            ("amount", p, v, n, t)
        }
        (Some(p), Some(v), Some(n), None) => {
            let t = p * v / (n * R);
            steps.push(format!("T = P × V ÷ (n × R) = {p_text} × {v_text} ÷ ({} mol × {r}) = {} K", number(n), number(t)));
            ("temperature", p, v, n, t)
        }
        _ => return Err("Enter all but one of pressure, volume, amount and temperature.".into()),
    };
    if let (Some(Gas::Grams(g)), None) = (&gas, mm) {
        let found = g.value / n;
        steps.push(format!("M = m ÷ n = {} g ÷ {} mol = {} g/mol", number(g.value), number(n), number(found)));
        mm = Some(found);
        solved_for = "molar_mass";
    }
    let grams = match (&gas, mm) {
        (Some(Gas::Grams(g)), _) => Some(g.value),
        (_, Some(mm)) => Some(n * mm),
        _ => None,
    };
    let density = grams.map(|g| g / v);
    let molar_volume = v / n;

    if molar_volume < LIQUID {
        notes.push(format!("With {} L per mole the molecules would be packed as closely as in a liquid, so this is not a gas. Check the numbers and units.", number(molar_volume)));
    } else if molar_volume < REAL_GAS {
        notes.push(format!("With {} L per mole this gas is dense, and real gases can differ from the ideal gas law by 1% or much more. For exact work use the van der Waals equation or tables.", number(molar_volume)));
    }
    if let Some(m) = mm {
        if m < LIGHTEST {
            notes.push(format!("The lightest gas is hydrogen, H2, with 2.016 g/mol, so a molar mass of {} g/mol is not possible for one. Check the numbers and units.", number(m)));
        }
    }

    let formula = given_mm.and_then(|m| m.formula);
    let mm_text = mm.map(|m| format!("{} g/mol", number(m)) + &formula.as_ref().map_or(String::new(), |f| format!(" ({f})")));
    let (label, (result, other_units)) = match solved_for {
        "pressure" => ("Pressure (absolute)", show::pressure(p)),
        "volume" => ("Volume", show::volume(v)),
        "amount" => ("Amount", show::amount(n, grams)),
        "temperature" => ("Temperature", show::temperature(t)),
        _ => ("Molar mass", (mm_text.clone().unwrap_or_default(), Vec::new())),
    };

    let mut report = format!("{label}: {result}\n");
    if !other_units.is_empty() {
        report += &format!("= {}\n", other_units.join("\n= "));
    }
    let mut line = |key: &str, name: &str, value: &str, typed: Option<&String>| {
        if key != solved_for {
            let typed = typed.map_or(String::new(), |t| format!("{t} = "));
            report += &format!("\n{name}: {typed}{value}");
        }
    };
    let typed = |v: &Option<Value>| v.as_ref().and_then(|v| v.typed.clone());
    line("pressure", "Pressure (absolute)", &p_text, typed(&pressure).as_ref());
    line("volume", "Volume", &v_text, typed(&volume).as_ref());
    let amount_typed = match &gas {
        Some(Gas::Moles(n)) => n.typed.clone(),
        _ => None,
    };
    line("amount", "Amount", &format!("{} mol", number(n)), amount_typed.as_ref());
    line("temperature", "Temperature", &t_text, typed(&temperature).as_ref());
    if let Some(m) = &mm_text {
        line("molar_mass", "Molar mass", m, None);
    }
    if let (Some(g), true) = (grams, solved_for != "amount") {
        let typed = match &gas {
            Some(Gas::Grams(g)) => g.typed.clone(),
            _ => None,
        };
        line("", "Mass", &format!("{} g", number(g)), typed.as_ref());
    }
    if let Some(d) = density {
        line("", "Density", &format!("{} g/L (= kg/m³)", number(d)), None);
    }
    line("", "Molar volume", &format!("{} L/mol", number(molar_volume)), None);
    let molecules = show::molecules(n);
    if solved_for != "amount" {
        line("", "Molecules", &molecules, None);
    }
    let calculation = format!("{}, with R = {r} L·kPa/(mol·K)", steps.join("; "));
    report += &format!("\n\nCalculation:\n{}\nR = {r} L·kPa/(mol·K)", steps.join("\n"));
    if !notes.is_empty() {
        report += "\n\nNotes:";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(Solution {
        solved_for,
        result,
        other_units,
        kilopascals: round(p),
        liters: round(v),
        moles: round(n),
        kelvin: round(t),
        grams: grams.map(round),
        molar_mass: mm.map(round),
        formula,
        density: density.map(round),
        molecules,
        molar_volume: round(molar_volume),
        calculation,
        notes,
        report,
    })
}
