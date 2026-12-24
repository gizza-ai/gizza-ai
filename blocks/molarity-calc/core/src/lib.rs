//! Molarity, mass, volume or molar mass of a solution from the other values:
//! m = c × V × M.
mod parse;
mod show;
#[cfg(test)]
mod tests;

pub use parse::{ASK_MOLARITY, ASK_VOLUME, MAX_CHARS, MAX_VALUE, MIN_VALUE};
use parse::{MolarMass, Solute};
use show::{number, quantity, round, Kind};

/// More mol/L than pure water has (55.5) with some margin.
const DOUBTFUL_MOLARITY: f64 = 60.0;
/// In g/L. The densest solutions, of thallium salts, are near 4250 g/L.
const DOUBTFUL_CONCENTRATION: f64 = 5000.0;

/// All fields as text. The one to calculate is blank or "solve".
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub molarity: &'a str,
    pub mass: &'a str,
    pub volume: &'a str,
    pub molar_mass: &'a str,
}

/// Numbers are rounded to 6 significant digits.
#[derive(Debug)]
pub struct Solution {
    /// "molarity", "mass", "amount", "volume" or "molar_mass".
    pub solved_for: &'static str,
    /// The answer with its unit.
    pub result: String,
    pub molarity: f64,
    pub moles: f64,
    pub liters: f64,
    pub grams: Option<f64>,
    pub molar_mass: Option<f64>,
    /// Atoms of the formula, if one was entered.
    pub formula: Option<String>,
    /// g/L, the same number as mg/mL.
    pub mass_concentration: Option<f64>,
    pub calculation: String,
    pub preparation: Option<String>,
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
    let molarity = parse::molarity(input.molarity, &mut notes)?;
    let solute = parse::mass(input.mass, &mut notes)?;
    let volume = parse::volume(input.volume, &mut notes)?;
    let given_mm = parse::molar_mass(input.molar_mass, &mut notes)?;
    let mm = given_mm.as_ref().map(|m| m.value);
    let mm_text = |m: f64| format!("{} g/mol", number(m));

    let missing: Vec<&str> = [("molarity", molarity.is_none()), ("mass", solute.is_none()), ("volume", volume.is_none())]
        .iter()
        .filter(|(_, m)| *m)
        .map(|(n, _)| *n)
        .collect();
    if missing.len() > 1 {
        let list = match missing.as_slice() {
            [a, b] => format!("{a} and {b} are"),
            _ => "molarity, mass and volume are".into(),
        };
        return Err(format!("Too many unknown values: {list} empty or \"solve\". Enter two of molarity, mass and volume, and the molar mass; the remaining one is calculated."));
    }
    let need_mm = || String::from("The molar mass is missing. It is needed to convert between grams and moles. Enter it in g/mol, such as 58.44, or as a formula, such as NaCl. Or enter the mass as an amount in mol.");

    // Base units everywhere: mol/L, mol, L, g, g/mol.
    let moles_of = |s: &Solute| match (s, mm) {
        (Solute::Moles(n), _) => Ok(*n),
        (Solute::Grams(g), Some(mm)) => Ok(g / mm),
        (Solute::Grams(_), None) => Err(need_mm()),
    };
    let (solved_for, c, n, v, mm, calculation) = match (molarity, &solute, volume) {
        (Some(c), Some(Solute::Grams(g)), Some(v)) if mm.is_none() => {
            let found = g / (c * v);
            let text = format!("molar mass = mass ÷ (molarity × volume) = {} g ÷ ({} mol/L × {} L) = {}", number(*g), number(c), number(v), mm_text(found));
            ("molar_mass", c, c * v, v, Some(found), text)
        }
        (Some(_), Some(_), Some(_)) => {
            return Err(if mm.is_some() {
                "All values are filled in, so there is nothing to calculate. Empty the field you want to calculate, or write solve in it.".into()
            } else {
                "Molarity, amount in mol and volume are all given. The molar mass cannot be calculated from an amount in mol: enter the mass in g for that, or empty the field you want to calculate.".into()
            })
        }
        (None, Some(s), Some(v)) => {
            let n = moles_of(s)?;
            let c = n / v;
            let text = match (s, mm) {
                (Solute::Grams(g), Some(mm)) => format!("molarity = mass ÷ (molar mass × volume) = {} g ÷ ({} × {} L) = {} mol/L", number(*g), mm_text(mm), number(v), number(c)),
                _ => format!("molarity = amount ÷ volume = {} mol ÷ {} L = {} mol/L", number(n), number(v), number(c)),
            };
            ("molarity", c, n, v, mm, text)
        }
        (Some(c), Some(s), None) => {
            let n = moles_of(s)?;
            let v = n / c;
            let text = match (s, mm) {
                (Solute::Grams(g), Some(mm)) => format!("volume = mass ÷ (molar mass × molarity) = {} g ÷ ({} × {} mol/L) = {} L", number(*g), mm_text(mm), number(c), number(v)),
                _ => format!("volume = amount ÷ molarity = {} mol ÷ {} mol/L = {} L", number(n), number(c), number(v)),
            };
            ("volume", c, n, v, mm, text)
        }
        (Some(c), None, Some(v)) => {
            let n = c * v;
            match mm {
                Some(mm) => {
                    let text = format!("mass = molarity × volume × molar mass = {} mol/L × {} L × {} = {} g", number(c), number(v), mm_text(mm), number(n * mm));
                    ("mass", c, n, v, Some(mm), text)
                }
                None => {
                    notes.push("Without a molar mass only the amount in mol can be calculated. For the mass, enter the molar mass in g/mol or a formula such as NaCl.".into());
                    ("amount", c, n, v, None, format!("amount = molarity × volume = {} mol/L × {} L = {} mol", number(c), number(v), number(n)))
                }
            }
        }
        // More than one missing: handled above.
        _ => return Err(need_mm()),
    };
    // The entered mass, not one that went through a division and back.
    let grams = match (&solute, mm) {
        (Some(Solute::Grams(g)), _) => Some(*g),
        (_, Some(mm)) => Some(n * mm),
        _ => None,
    };
    let density = grams.map(|g| g / v);

    if solved_for == "molar_mass" && mm.is_some_and(|m| m < parse::MIN_MOLAR_MASS) {
        notes.push("This molar mass is less than that of hydrogen atoms (1.008 g/mol), so it is not possible. Check the numbers and units.".into());
    }
    if c > DOUBTFUL_MOLARITY {
        notes.push(format!("{} is more than the 55.5 M of pure water, so it is unlikely for a solution. Check the units.", quantity(c, Kind::Molarity)));
    } else if let Some(d) = density.filter(|d| *d > DOUBTFUL_CONCENTRATION) {
        notes.push(format!("This is {} g of solute per mL, which is more than any ordinary solution can hold. Check the units.", number(d / 1000.0)));
    }

    let formula = given_mm.and_then(|MolarMass { atoms, .. }| atoms);
    let volume_text = quantity(v, Kind::Volume);
    let (label, result) = match solved_for {
        "molarity" => ("Molarity", show::both(c, Kind::Molarity)),
        "volume" => ("Volume of solution", show::both(v, Kind::Volume)),
        "molar_mass" => ("Molar mass", mm_text(mm.unwrap_or(0.0))),
        "amount" => ("Amount", show::both(n, Kind::Amount)),
        _ => ("Mass", show::both(grams.unwrap_or(0.0), Kind::Mass)),
    };
    let preparation = match (solved_for, grams) {
        ("mass" | "volume", Some(g)) => Some(format!("Dissolve {} in less solvent than you need, then fill up to {volume_text} of solution.", quantity(g, Kind::Mass))),
        _ => None,
    };

    let mut report = format!("{label}: {result}\n");
    let mut line = |key: &str, name: &str, value: String| {
        if key != solved_for {
            report += &format!("\n{name}: {value}");
        }
    };
    line("molarity", "Molarity", quantity(c, Kind::Molarity));
    if let Some(g) = grams {
        line("mass", "Mass", quantity(g, Kind::Mass));
    }
    line("volume", "Volume of solution", volume_text);
    line("amount", "Amount", quantity(n, Kind::Amount));
    if let Some(mm) = mm {
        let from = formula.as_ref().map_or(String::new(), |f| format!(" ({f})"));
        line("molar_mass", "Molar mass", mm_text(mm) + &from);
    }
    if let Some(d) = density {
        line("", "Mass concentration", format!("{} g/L (= mg/mL)", number(d)));
    }
    report += &format!("\n\nCalculation: {calculation}");
    if let Some(p) = &preparation {
        report += &format!("\n\nTo prepare it: {p}");
    }
    if !notes.is_empty() {
        report += "\n\nNotes:";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(Solution {
        solved_for,
        result,
        molarity: round(c),
        moles: round(n),
        liters: round(v),
        grams: grams.map(round),
        molar_mass: mm.map(round),
        formula,
        mass_concentration: density.map(round),
        calculation,
        preparation,
        notes,
        report,
    })
}
