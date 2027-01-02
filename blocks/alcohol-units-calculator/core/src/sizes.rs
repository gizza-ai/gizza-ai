//! Volumes: units, pints of two countries and the named measures.
use gizza_ai_number_text::plain;

pub const US_FL_OZ: f64 = 29.573_529_562_5;
pub const UK_FL_OZ: f64 = 28.413_062_5;
const US_SHOT_ML: f64 = 1.5 * US_FL_OZ;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Country {
    NotGiven,
    Uk,
    Us,
    Australia,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum System {
    Uk,
    Us,
}

impl System {
    pub fn name(self) -> &'static str {
        match self {
            System::Uk => "UK",
            System::Us => "US",
        }
    }

    /// As printed on glasses, cans and in the NHS tables, without the fraction of a ml.
    pub fn pint_ml(self) -> f64 {
        match self {
            System::Uk => 568.0,
            System::Us => 473.0,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Size {
    Fixed { ml: f64, label: String },
    /// `amount` pints, or one half pint. Without a system it is not known which pint.
    Pint { amount: f64, half: bool, system: Option<System> },
}

/// At most 2 decimals, for a volume in brackets.
fn ml_text(ml: f64) -> String {
    format!("{} ml", plain((ml * 100.0).round() / 100.0, 12))
}

impl Size {
    /// `12 US fl oz (354.88 ml)`
    pub fn of(label: &str, ml: f64) -> Size {
        Size::Fixed { ml, label: format!("{label} ({})", ml_text(ml)) }
    }

    pub fn us_shot() -> Size {
        Size::of("US shot", US_SHOT_ML)
    }

    pub fn is_open(&self) -> bool {
        matches!(self, Size::Pint { system: None, .. })
    }

    /// The volume in ml and how to call it. `pints` is for pints whose country is not known.
    pub fn resolve(&self, pints: Option<System>) -> (f64, String) {
        match self {
            Size::Fixed { ml, label } => (*ml, label.clone()),
            Size::Pint { amount, half, system } => {
                let system = system.or(pints).unwrap_or(System::Uk);
                let ml = system.pint_ml() * if *half { 0.5 } else { *amount };
                let name = system.name();
                let label = match (*half, *amount) {
                    (true, _) => format!("{name} half pint"),
                    (false, 1.0) => format!("{name} pint"),
                    (false, n) => format!("{} {name} pint{}", plain(n, 7), if n < 1.0 { "" } else { "s" }),
                };
                (ml, format!("{label} ({})", ml_text(ml)))
            }
        }
    }

    /// For messages.
    pub fn short(&self) -> String {
        match self {
            Size::Fixed { label, .. } => label.clone(),
            Size::Pint { half: true, .. } => "half pint".into(),
            Size::Pint { amount, .. } if *amount == 1.0 => "pint".into(),
            Size::Pint { amount, .. } => format!("{} pints", plain(*amount, 7)),
        }
    }
}

/// ml in one metric unit, and how to write it.
pub fn metric(word: &str) -> Option<(f64, &'static str)> {
    Some(match word {
        "ml" | "mls" | "millilitre" | "millilitres" | "milliliter" | "milliliters" => (1.0, "ml"),
        "cl" | "centilitre" | "centilitres" | "centiliter" | "centiliters" => (10.0, "cl"),
        "dl" | "decilitre" | "decilitres" | "deciliter" | "deciliters" => (100.0, "dl"),
        "l" | "litre" | "litres" | "liter" | "liters" | "ltr" => (1000.0, "L"),
        _ => return None,
    })
}
