//! Reaction stoichiometry: limiting reagent, amounts used, left and formed, and
//! percent yield. The equation is balanced first; the coefficients typed in are
//! never used unless they balance.
mod amounts;
mod gas;
mod report;
mod scan;
mod substance;
#[cfg(test)]
mod tests;

pub use amounts::{MAX_CHARS, MAX_VALUE, MIN_VALUE};
use amounts::{Amount, Entry};
pub use report::{report, round};
use substance::Species;

/// Two reagents run out together if they differ by less than this. Hides only
/// floating-point noise, not rounding in the entered amounts.
const SAME: f64 = 1e-9;

/// All fields as text. Empty gas fields mean 0 °C and 1 atm.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub equation: &'a str,
    pub amounts: &'a str,
    pub actual_yield: &'a str,
    pub gas_temperature: &'a str,
    pub gas_pressure: &'a str,
}

/// An amount in every unit that applies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quantity {
    pub mol: f64,
    /// None for electrons.
    pub grams: Option<f64>,
    /// Gas volume at the conditions used, if this substance is a gas.
    pub liters: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Row {
    pub formula: String,
    pub pretty: String,
    pub coefficient: u64,
    pub molar_mass: Option<f64>,
    /// The entered amount as it was read, or "excess".
    pub given: Option<String>,
    /// Entered amount of a reactant.
    pub start: Option<Quantity>,
    /// Moles divided by the coefficient; the smallest one limits.
    pub per_coefficient: Option<f64>,
    /// Used for a reactant, formed for a product.
    pub change: Quantity,
    pub left: Option<Quantity>,
    pub limiting: bool,
}

#[derive(Debug, Clone)]
pub struct PercentYield {
    pub formula: String,
    pub pretty: String,
    pub given: String,
    pub actual: Quantity,
    pub theoretical: Quantity,
    pub percent: f64,
}

#[derive(Debug, Clone)]
pub struct Answer {
    pub equation: String,
    pub pretty: String,
    pub entered_balanced: bool,
    /// The product whose amount was entered, if it was not worked out from reactants.
    pub target: Option<String>,
    pub reactants: Vec<Row>,
    pub products: Vec<Row>,
    pub percent_yield: Option<PercentYield>,
    /// Present if a gas volume was read or is shown.
    pub gas: Option<GasConditions>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct GasConditions {
    /// "0 °C and 1 atm"
    pub text: String,
    pub liters_per_mol: f64,
}

pub fn calculate(input: &Input) -> Result<Answer, String> {
    let balanced = substance::balance(input.equation)?;
    let species = substance::species(&balanced)?;
    let split = balanced.reactants.len();
    let mut notes = balanced.notes.clone();
    notes.extend(substance::mass_number_note(&species));
    let conditions = gas::conditions(input.gas_temperature, input.gas_pressure, &mut notes)?;
    let entries = amounts::entries(input.amounts, &species, &conditions, &mut notes)?;
    let actual = amounts::actual(input.actual_yield, &species, split, &conditions, &mut notes)?;

    let given = |i: usize| entries.iter().find(|e| e.species == i);
    let moles = |e: &Entry| e.amount.moles(&species[e.species], &conditions);
    let (on_left, on_right): (Vec<&Entry>, Vec<&Entry>) = entries.iter().partition(|e| e.species < split);
    let names = |list: &[&Entry]| -> String {
        let all: Vec<&str> = list.iter().map(|e| species[e.species].bare.as_str()).collect();
        all.join(", ")
    };

    // How many times the balanced equation runs, in mol.
    let (extent, target) = match (on_left.is_empty(), on_right.as_slice()) {
        (false, []) => {
            let mut extent = f64::INFINITY;
            for e in &on_left {
                if let Some(n) = moles(e)? {
                    extent = extent.min(n / species[e.species].coefficient as f64);
                }
            }
            if extent.is_infinite() {
                return Err("Every amount is \"excess\", so nothing limits the reaction. Enter a measured amount for at least one reactant, such as 10 g H2.".into());
            }
            (extent, None)
        }
        (true, [one]) => {
            let s = &species[one.species];
            let Some(n) = moles(one)? else {
                return Err(format!("{} is a product, so it cannot be in excess. Enter an amount such as 10 g {}.", s.bare, s.bare));
            };
            if actual.is_some() {
                return Err(format!("A percent yield needs the amount of a reactant. amounts has only the product {}. Enter what you started with in amounts, and what you obtained in actual_yield.", s.bare));
            }
            (n / s.coefficient as f64, Some(s))
        }
        (true, _) => {
            return Err(format!("More than one product has an amount ({}). Enter one product to see what it takes to make it, or enter the reactants.", names(&on_right)));
        }
        (false, _) => {
            return Err(format!("{} is a product, but amounts also has reactants ({}). If it is what you obtained, put it in actual_yield. To see what is needed to make it, leave the reactants out.", names(&on_right), names(&on_left)));
        }
    };

    let mut shows_gas = false;
    let mut quantity = |s: &Species, mol: f64, grams: Option<f64>| {
        let as_gas = s.is_gas() || entries.iter().chain(actual.as_ref()).any(|e| species[e.species].formula == s.formula && matches!(e.amount, Amount::Gas(_)));
        let liters = (as_gas && !(s.is_water() && conditions.below_boiling())).then(|| mol * conditions.liters_per_mol);
        shows_gas |= liters.is_some();
        Quantity { mol, grams: grams.or(s.molar_mass.map(|m| m * mol)), liters }
    };
    let mut rows = Vec::with_capacity(species.len());
    for (i, s) in species.iter().enumerate() {
        let used = extent * s.coefficient as f64;
        let mut row = Row {
            formula: s.formula.clone(),
            pretty: s.pretty.clone(),
            coefficient: s.coefficient,
            molar_mass: s.molar_mass,
            given: given(i).map(|e| e.shown.clone()),
            start: None,
            per_coefficient: None,
            change: quantity(s, used, None),
            left: None,
            limiting: false,
        };
        if let Some(e) = given(i) {
            if let Some(n) = moles(e)? {
                // The entered mass itself, not one that went through a division and back.
                let entered = match e.amount {
                    Amount::Grams(g) => Some(g),
                    _ => None,
                };
                let start = quantity(s, n, entered);
                if i < split {
                    row.per_coefficient = Some(n / s.coefficient as f64);
                    row.limiting = n - used <= n * SAME;
                    row.change = if row.limiting { start } else { row.change };
                    let left = if row.limiting { 0.0 } else { n - used };
                    row.left = Some(quantity(s, left, None));
                    row.start = Some(start);
                } else {
                    row.change = start;
                }
            }
        }
        rows.push(row);
    }
    if entries.iter().any(|e| matches!(e.amount, Amount::Gas(_)) && species[e.species].is_water()) && conditions.below_boiling() {
        notes.push(format!("Water is not a gas at {}, so a gas volume of it is only a calculation. Set the real gas temperature and pressure.", conditions.text));
    } else if conditions.below_boiling() && species.iter().any(|s| s.is_gas() && s.is_water()) {
        notes.push(format!("No gas volume is given for water, because it is not a gas at {}. For steam set the real gas temperature and pressure.", conditions.text));
    }
    let percent_yield = match &actual {
        Some(e) => {
            let s = &species[e.species];
            let n = moles(e)?.unwrap_or(0.0);
            let theoretical = rows[e.species].change;
            let percent = report::round_percent(n / theoretical.mol * 100.0);
            if percent > 100.0 {
                notes.push("Warning: the percent yield is above 100, which is not possible for a pure product. The product may be wet or impure, or an amount or the equation is wrong.".into());
            }
            let entered = match e.amount {
                Amount::Grams(g) => Some(g),
                _ => None,
            };
            Some(PercentYield {
                formula: s.formula.clone(),
                pretty: s.pretty.clone(),
                given: e.shown.clone(),
                actual: quantity(s, n, entered),
                theoretical,
                percent,
            })
        }
        None => None,
    };
    let products = rows.split_off(split);
    let assumed: Vec<&str> = rows.iter().filter(|r| r.given.is_none()).map(|r| r.pretty.as_str()).collect();
    if target.is_none() && !assumed.is_empty() {
        notes.push(format!("No amount was entered for {}, so it was assumed that there is enough.", assumed.join(", ")));
    }
    shows_gas |= entries.iter().chain(actual.as_ref()).any(|e| matches!(e.amount, Amount::Gas(_)));
    if shows_gas && conditions.atm > 10.0 {
        notes.push("Gas volumes are for an ideal gas. At this pressure real gases differ noticeably.".into());
    }
    Ok(Answer {
        equation: balanced.equation,
        pretty: balanced.pretty,
        entered_balanced: balanced.already_balanced,
        target: target.map(|s| s.formula.clone()),
        reactants: rows,
        products,
        percent_yield,
        gas: shows_gas.then(|| GasConditions { text: conditions.text, liters_per_mol: conditions.liters_per_mol }),
        notes,
    })
}
