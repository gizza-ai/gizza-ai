//! fuel-mix-calculator core: the oil and the petrol in a two-stroke mix, from the ratio and one
//! of the three volumes. Shared by the skill block and the page.
mod read;
mod report;

pub use report::{Shown, Volume};

use read::{Amount, Country, Unit};
use report::{show, volume};

/// The arguments as text; an empty text is not given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub ratio: &'a str,
    pub amount: &'a str,
    /// "fuel", "oil" or "mix"; empty is "fuel".
    pub amount_is: &'a str,
}

/// Which of the three volumes an amount is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Fuel,
    Oil,
    Mix,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Fuel => "fuel",
            Kind::Oil => "oil",
            Kind::Mix => "mix",
        }
    }
}

/// Every number is rounded as it is shown, so that text and JSON agree.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub summary: String,
    /// "50:1"
    pub ratio: String,
    /// Parts of fuel to 1 part of oil.
    pub parts: Shown,
    pub oil: Volume,
    pub fuel: Volume,
    pub mix: Volume,
    pub oil_percent_of_fuel: Shown,
    pub oil_percent_of_mix: Shown,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
}

/// In mL.
struct Parts {
    oil: f64,
    fuel: f64,
    mix: f64,
}

fn split(kind: Kind, ml: f64, ratio: f64) -> Parts {
    let (oil, fuel) = match kind {
        Kind::Fuel => (ml / ratio, ml),
        Kind::Oil => (ml, ml * ratio),
        // 50:1 is 51 parts together.
        Kind::Mix => (ml / (ratio + 1.0), ml * ratio / (ratio + 1.0)),
    };
    Parts { oil, fuel, mix: if kind == Kind::Mix { ml } else { oil + fuel } }
}

/// What is still missing, for a form that is being filled in. What is there must be right.
pub fn missing(input: &Input) -> Result<Option<&'static str>, String> {
    let (ratio, amount) = (input.ratio.trim().is_empty(), input.amount.trim().is_empty());
    let mut notes = Vec::new();
    if !ratio {
        read::ratio(input.ratio, &mut notes)?;
    }
    if !amount {
        read::amount(input.amount, read::kind(input.amount_is)?, &mut notes)?;
    }
    Ok(match (ratio, amount) {
        (true, false) => Some("ratio"),
        (false, true) => Some("amount"),
        (true, true) => Some("both"),
        (false, false) => None,
    })
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let mut notes = Vec::new();
    let kind = read::kind(input.amount_is)?;
    let ratio = read::ratio(input.ratio, &mut notes)?;
    let amount = read::amount(input.amount, kind, &mut notes)?;
    let ml = amount.value * amount.unit.ml();
    let parts = split(kind, ml, ratio.parts);
    let summary = report::summary(kind, &parts, &amount, &ratio.label);

    if !amount.country_given {
        if let Some(imperial) = amount.unit.imperial() {
            let other = Amount { unit: imperial, ..amount.clone() };
            let parts = split(kind, other.value * imperial.ml(), ratio.parts);
            let (word, us, imp) = if amount.unit == Unit::Gal(Country::Us) { ("gallons", "3.785 L", "4.546 L") } else { ("fluid ounces", "29.57 mL", "28.41 mL") };
            notes.push(format!(
                "No country was given, so US {word} were used ({us} each). For imperial {word} ({imp} each): {}.",
                report::summary(kind, &parts, &other, &ratio.label)
            ));
        }
    }
    if amount.ounce {
        notes.push("An ounce is a fluid ounce here, a volume. It is not the ounce of weight.".into());
    }

    let typed = |k: Kind| (k == kind).then_some(&amount);
    let mut steps = ratio.step.into_iter().collect::<Vec<_>>();
    steps.extend(report::steps(kind, &parts, &amount, ratio.parts));
    Ok(Outcome {
        summary,
        ratio: ratio.label,
        parts: show(ratio.parts),
        oil: volume(parts.oil, typed(Kind::Oil)),
        fuel: volume(parts.fuel, typed(Kind::Fuel)),
        mix: volume(parts.mix, typed(Kind::Mix)),
        oil_percent_of_fuel: show(100.0 / ratio.parts),
        oil_percent_of_mix: show(100.0 / (ratio.parts + 1.0)),
        steps,
        notes,
    })
}

#[cfg(test)]
mod tests;
