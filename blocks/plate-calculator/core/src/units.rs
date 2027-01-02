//! Weights as whole thousandths of a kg or lb. 1 lb = 0.45359237 kg exactly, so a step of
//! 0.00000000001 kg holds both without rounding.
use gizza_ai_number_text::plain;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Kg,
    Lb,
}

impl Unit {
    /// Steps in a thousandth of this unit.
    pub fn steps(self) -> i64 {
        match self {
            Unit::Kg => 100_000_000,
            Unit::Lb => 45_359_237,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Unit::Kg => "kg",
            Unit::Lb => "lb",
        }
    }

    pub fn other(self) -> Unit {
        match self {
            Unit::Kg => Unit::Lb,
            Unit::Lb => Unit::Kg,
        }
    }

    pub fn read(word: &str) -> Option<Unit> {
        match word.to_lowercase().as_str() {
            "kg" | "kgs" | "kilo" | "kilos" | "kilogram" | "kilograms" | "kilogramme" | "kilogrammes" => Some(Unit::Kg),
            "lb" | "lbs" | "pound" | "pounds" | "#" => Some(Unit::Lb),
            _ => None,
        }
    }

    pub fn pick(self, kg: i64, lb: i64) -> i64 {
        match self {
            Unit::Kg => kg,
            Unit::Lb => lb,
        }
    }
}

/// In steps, so that weights in kg and lb can be added and compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Steps(pub i64);

/// Thousandths of a unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weight {
    pub milli: i64,
    pub unit: Unit,
}

impl Weight {
    pub fn steps(self) -> Steps {
        Steps(self.milli * self.unit.steps())
    }

    pub fn show(self) -> String {
        format!("{} {}", thousandths(self.milli), self.unit.name())
    }

    pub fn value(self) -> f64 {
        float(&thousandths(self.milli))
    }
}

/// 102500 is "102.5".
pub fn thousandths(milli: i64) -> String {
    plain(milli as f64 / 1000.0, 15)
}

pub fn float(text: &str) -> f64 {
    text.parse().unwrap_or(0.0)
}

impl Steps {
    /// Exact if it has at most 3 decimals in this unit, otherwise rounded to 2 decimals, or to two
    /// digits if that would be (nearly) nothing.
    pub fn number(self, unit: Unit) -> String {
        let per = unit.steps();
        if self.0 % per == 0 {
            return thousandths(self.0 / per);
        }
        let value = self.0 as f64 / per as f64 / 1000.0;
        if value.abs() < 0.095 {
            return plain(value, 2);
        }
        let cents = (2 * self.0 + 10 * per * self.0.signum()) / (20 * per);
        thousandths(cents * 10)
    }

    pub fn show(self, unit: Unit) -> String {
        format!("{} {}", self.number(unit), unit.name())
    }
}
