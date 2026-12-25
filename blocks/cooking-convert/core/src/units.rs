//! Units and their sizes.

/// Which cup and spoons a bare "cup", "tbsp" or "fl oz" means.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum System {
    #[default]
    Us,
    Metric,
    Australia,
    Uk,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Milligram,
    Gram,
    Kilogram,
    Ounce,
    Pound,
    Milliliter,
    Centiliter,
    Deciliter,
    Liter,
    Teaspoon,
    Tablespoon,
    FluidOunce,
    Cup,
    Pint,
    Quart,
    Gallon,
    /// US stick of butter: half a US cup.
    Stick,
}

/// NIST Handbook 44, appendix C: 1 US gallon = 3785.411784 ml.
pub const US_GALLON_ML: f64 = 3785.411784;
pub const US_CUP_ML: f64 = US_GALLON_ML / 16.0;
/// Weights and Measures Act 1985, schedule 1: 1 UK gallon = 4.54609 litres.
const UK_GALLON_ML: f64 = 4546.09;
/// NIST Handbook 44, appendix C: 1 lb = 453.59237 g.
const POUND_G: f64 = 453.59237;

impl System {
    pub fn cup_ml(self) -> f64 {
        match self {
            System::Us => US_CUP_ML,
            System::Metric | System::Australia => 250.0,
            System::Uk => UK_GALLON_ML / 16.0,
        }
    }

    pub fn tablespoon_ml(self) -> f64 {
        match self {
            System::Us => US_CUP_ML / 16.0,
            System::Australia => 20.0,
            System::Metric | System::Uk => 15.0,
        }
    }

    pub fn teaspoon_ml(self) -> f64 {
        match self {
            System::Us => US_CUP_ML / 48.0,
            _ => 5.0,
        }
    }

    pub fn adjective(self) -> &'static str {
        self.cup_name().trim_end_matches(" cup")
    }

    pub fn cup_name(self) -> &'static str {
        match self {
            System::Us => "US cup",
            System::Metric => "metric cup",
            System::Australia => "Australian cup",
            System::Uk => "UK cup",
        }
    }

    /// One line for people.
    pub fn describe(self) -> &'static str {
        match self {
            System::Us => "US (cup 236.6 ml, tablespoon 14.8 ml, teaspoon 4.9 ml, fl oz 29.6 ml)",
            System::Metric => "metric (cup 250 ml, tablespoon 15 ml, teaspoon 5 ml)",
            System::Australia => "Australian (cup 250 ml, tablespoon 20 ml, teaspoon 5 ml)",
            System::Uk => "UK (cup 284.1 ml, tablespoon 15 ml, teaspoon 5 ml, fl oz 28.4 ml)",
        }
    }
}

/// An amount in the unit all others are converted through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Size {
    Grams(f64),
    Milliliters(f64),
}

impl Unit {
    /// Size of one unit.
    pub fn size(self, system: System) -> Result<Size, String> {
        use Unit::*;
        let gallon = match system {
            System::Us => Some(US_GALLON_ML),
            System::Uk => Some(UK_GALLON_ML),
            _ => None,
        };
        let part = |n: f64| {
            gallon.map(|g| g / n).ok_or_else(|| {
                format!(
                    "A {} differs between the US and the UK and has no metric or Australian size. Write \"US {1}\" or \"UK {1}\".",
                    self.name(false),
                    self.symbol()
                )
            })
        };
        Ok(match self {
            Milligram => Size::Grams(0.001),
            Gram => Size::Grams(1.0),
            Kilogram => Size::Grams(1000.0),
            Ounce => Size::Grams(POUND_G / 16.0),
            Pound => Size::Grams(POUND_G),
            Milliliter => Size::Milliliters(1.0),
            Centiliter => Size::Milliliters(10.0),
            Deciliter => Size::Milliliters(100.0),
            Liter => Size::Milliliters(1000.0),
            Teaspoon => Size::Milliliters(system.teaspoon_ml()),
            Tablespoon => Size::Milliliters(system.tablespoon_ml()),
            Cup => Size::Milliliters(system.cup_ml()),
            // 128 US and 160 UK fluid ounces to the gallon.
            FluidOunce => Size::Milliliters(part(if system == System::Uk { 160.0 } else { 128.0 })?),
            Pint => Size::Milliliters(part(8.0)?),
            Quart => Size::Milliliters(part(4.0)?),
            Gallon => Size::Milliliters(part(1.0)?),
            Stick => Size::Milliliters(US_CUP_ML / 2.0),
        })
    }

    pub fn is_metric(self) -> bool {
        use Unit::*;
        matches!(self, Milligram | Gram | Kilogram | Milliliter | Centiliter | Deciliter | Liter)
    }

    /// Short form, as in results.
    pub fn symbol(self) -> &'static str {
        use Unit::*;
        match self {
            Milligram => "mg",
            Gram => "g",
            Kilogram => "kg",
            Ounce => "oz",
            Pound => "lb",
            Milliliter => "ml",
            Centiliter => "cl",
            Deciliter => "dl",
            Liter => "l",
            Teaspoon => "tsp",
            Tablespoon => "tbsp",
            FluidOunce => "fl oz",
            Cup => "cup",
            Pint => "pint",
            Quart => "quart",
            Gallon => "gallon",
            Stick => "stick",
        }
    }

    /// The name in a result: only the longer words have a plural.
    pub fn name(self, plural: bool) -> String {
        use Unit::*;
        match self {
            FluidOunce if !plural => "fluid ounce".into(),
            Cup | Pint | Quart | Gallon | Stick if plural => format!("{}s", self.symbol()),
            _ => self.symbol().into(),
        }
    }

    /// `word` without full stops; the case only matters for T and t.
    pub fn from_word(word: &str) -> Option<Unit> {
        use Unit::*;
        if word == "T" {
            return Some(Tablespoon);
        }
        Some(match word.to_lowercase().as_str() {
            "mg" | "milligram" | "milligrams" => Milligram,
            "g" | "gm" | "gms" | "gr" | "gram" | "grams" | "gramme" | "grammes" => Gram,
            "kg" | "kgs" | "kilo" | "kilos" | "kilogram" | "kilograms" => Kilogram,
            "oz" | "ozs" | "ounce" | "ounces" => Ounce,
            "lb" | "lbs" | "pound" | "pounds" => Pound,
            "ml" | "mls" | "cc" | "milliliter" | "milliliters" | "millilitre" | "millilitres" => Milliliter,
            "cl" | "centiliter" | "centiliters" | "centilitre" | "centilitres" => Centiliter,
            "dl" | "deciliter" | "deciliters" | "decilitre" | "decilitres" => Deciliter,
            "l" | "liter" | "liters" | "litre" | "litres" => Liter,
            "t" | "tsp" | "tsps" | "teaspoon" | "teaspoons" | "teaspoonful" | "teaspoonfuls" => Teaspoon,
            "tb" | "tbs" | "tbl" | "tbsp" | "tbsps" | "tblsp" | "tablespoon" | "tablespoons" | "tablespoonful"
            | "tablespoonfuls" => Tablespoon,
            "floz" => FluidOunce,
            "c" | "cup" | "cups" | "cupful" | "cupfuls" => Cup,
            "pt" | "pts" | "pint" | "pints" => Pint,
            "qt" | "qts" | "quart" | "quarts" => Quart,
            "gal" | "gals" | "gallon" | "gallons" => Gallon,
            "stick" | "sticks" => Stick,
            _ => return None,
        })
    }
}
