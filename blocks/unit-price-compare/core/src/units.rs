//! The units, count words and currencies that are known. Everything else is refused.
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::pow;

/// What is never converted into something else. Each count word is a kind of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Weight,
    Volume,
    /// Index in [`COUNTED`].
    Count(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Metric,
    /// oz and lb, and US volumes that say US.
    Us,
    /// A volume without US or UK, which is read as US.
    AssumedUs,
    Uk,
    None,
}

#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub kind: Kind,
    pub system: System,
    pub one: &'static str,
    pub many: &'static str,
    /// Grams, millilitres or pieces in one unit: this number with the point moved by `decimals`.
    digits: u64,
    decimals: usize,
    /// So small that `1,000` of them is a thousand, not one.
    pub small: bool,
}

impl Unit {
    pub fn factor(&self) -> BigRational {
        BigRational::new(self.digits.into(), pow(BigInt::from(10), self.decimals))
    }

    /// A dozen is counted as 12 pieces.
    pub fn is_dozen(&self) -> bool {
        matches!(self.kind, Kind::Count(_)) && self.digits == 12
    }
}

const fn unit(kind: Kind, system: System, name: &'static str, digits: u64, decimals: usize, small: bool) -> Unit {
    Unit { kind, system, one: name, many: name, digits, decimals, small }
}

use Kind::{Volume, Weight};
use System::{Metric, Uk, Us};

/// NIST Handbook 44, Appendix C: 1 lb = 453.59237 g, 1 oz = 28.349523125 g.
pub const OZ: Unit = unit(Weight, Us, "oz", 28_349_523_125, 9, false);
pub const LB: Unit = unit(Weight, Us, "lb", 45_359_237, 5, false);
pub const G: Unit = unit(Weight, Metric, "g", 1, 0, true);
pub const KG: Unit = unit(Weight, Metric, "kg", 1000, 0, false);
const MG: Unit = unit(Weight, Metric, "mg", 1, 3, true);
pub const ML: Unit = unit(Volume, Metric, "ml", 1, 0, true);
const CL: Unit = unit(Volume, Metric, "cl", 10, 0, true);
const DL: Unit = unit(Volume, Metric, "dl", 100, 0, false);
pub const L: Unit = unit(Volume, Metric, "L", 1000, 0, false);
/// A US gallon is 231 cubic inches, 3785.411784 ml; the others are 1/128, 1/8 and 1/4 of it.
pub const US_FL_OZ: Unit = unit(Volume, Us, "US fl oz", 295_735_295_625, 10, false);
const US_PINT: Unit = unit(Volume, Us, "US pt", 473_176_473, 6, false);
const US_QUART: Unit = unit(Volume, Us, "US qt", 946_352_946, 6, false);
const US_GALLON: Unit = unit(Volume, Us, "US gal", 3_785_411_784, 6, false);
/// A UK gallon is 4546.09 ml (Weights and Measures Act 1985); 1/160, 1/8 and 1/4 of it.
const UK_FL_OZ: Unit = unit(Volume, Uk, "UK fl oz", 284_130_625, 7, false);
const UK_PINT: Unit = unit(Volume, Uk, "UK pt", 56_826_125, 5, false);
const UK_QUART: Unit = unit(Volume, Uk, "UK qt", 11_365_225, 4, false);
const UK_GALLON: Unit = unit(Volume, Uk, "UK gal", 454_609, 2, false);

/// A word for counted things: one, many, other spellings.
pub const COUNTED: &[(&str, &str, &[&str])] = &[
    ("piece", "pieces", &["pc", "pcs", "ct", "count", "unit", "units", "item", "items"]),
    ("pack", "packs", &["packet", "packets", "package", "packages", "pks"]),
    ("roll", "rolls", &[]),
    ("sheet", "sheets", &[]),
    ("tablet", "tablets", &[]),
    ("capsule", "capsules", &[]),
    ("pill", "pills", &[]),
    ("egg", "eggs", &[]),
    ("can", "cans", &[]),
    ("bottle", "bottles", &[]),
    ("bag", "bags", &[]),
    ("box", "boxes", &[]),
    ("bar", "bars", &[]),
    ("pod", "pods", &[]),
    ("wash", "washes", &[]),
    ("load", "loads", &[]),
    ("diaper", "diapers", &[]),
    ("nappy", "nappies", &[]),
    ("battery", "batteries", &[]),
];

/// The things that a weight or a volume can come in: `330 ml cans`.
const CONTAINERS: &[&str] = &["pack", "can", "bottle", "bag", "box", "bar"];

/// A word for counted things, as an index in [`COUNTED`].
pub fn counted(word: &str) -> Option<usize> {
    COUNTED.iter().position(|(one, many, other)| word == *one || word == *many || other.contains(&word))
}

pub fn count_unit(index: usize) -> Unit {
    let (one, many, _) = COUNTED[index];
    Unit { kind: Kind::Count(index), system: System::None, one, many, digits: 1, decimals: 0, small: true }
}

/// Is this word a container, and is it plural?
pub fn container(word: &str) -> Option<bool> {
    let (one, many, _) = COUNTED[counted(word)?];
    (CONTAINERS.contains(&one) && (word == one || word == many)).then(|| word == many)
}

/// The unit at the start of these words (in lower case), and how many words it takes.
pub fn read_unit(words: &[&str]) -> Option<(Unit, usize)> {
    let word = |i: usize| words.get(i).copied().unwrap_or("");
    let region = |w: &str| match w {
        "us" => Some(Us),
        "uk" | "imperial" | "imp" => Some(Uk),
        _ => None,
    };
    let before = region(word(0));
    let start = usize::from(before.is_some());
    let (us, uk, mut used) = match (word(start), word(start + 1)) {
        ("fl", "oz") | ("fluid", "ounce" | "ounces" | "oz") => (US_FL_OZ, UK_FL_OZ, start + 2),
        ("floz", _) => (US_FL_OZ, UK_FL_OZ, start + 1),
        ("pint" | "pints" | "pt" | "pts", _) => (US_PINT, UK_PINT, start + 1),
        ("quart" | "quarts" | "qt" | "qts", _) => (US_QUART, UK_QUART, start + 1),
        ("gallon" | "gallons" | "gal" | "gals", _) => (US_GALLON, UK_GALLON, start + 1),
        _ if start > 0 => return None,
        (first, _) => {
            let unit = match first {
                "mg" | "milligram" | "milligrams" => MG,
                "g" | "gram" | "grams" | "gramme" | "grammes" => G,
                "kg" | "kgs" | "kilo" | "kilos" | "kilogram" | "kilograms" => KG,
                "oz" | "ounce" | "ounces" => OZ,
                "lb" | "lbs" | "pound" | "pounds" => LB,
                "ml" | "milliliter" | "milliliters" | "millilitre" | "millilitres" => ML,
                "cl" | "centiliter" | "centiliters" | "centilitre" | "centilitres" => CL,
                "dl" | "deciliter" | "deciliters" | "decilitre" | "decilitres" => DL,
                "l" | "ltr" | "liter" | "liters" | "litre" | "litres" => L,
                // 12 pieces, or 12 eggs
                "dozen" => {
                    let thing = counted(word(1));
                    let unit = Unit { digits: 12, ..count_unit(thing.unwrap_or(0)) };
                    return Some((unit, 1 + usize::from(thing.is_some())));
                }
                _ => count_unit(counted(first)?),
            };
            return Some((unit, 1));
        }
    };
    let after = if before.is_none() { region(word(used)) } else { None };
    used += usize::from(after.is_some());
    Some((
        match before.or(after) {
            Some(Uk) => uk,
            Some(_) => us,
            None => Unit { system: System::AssumedUs, ..us },
        },
        used,
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Currency {
    /// What is shown: a sign in front of the price, or a code after it.
    pub shown: &'static str,
    /// `$` and CAD can be the same, CAD and USD cannot.
    family: &'static str,
    pub cents: bool,
    /// Decimals that a price always shows.
    pub decimals: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Money {
    Main(Currency),
    Cent,
    Pence,
}

const fn currency(shown: &'static str, family: &'static str, cents: bool, decimals: usize) -> Currency {
    Currency { shown, family, cents, decimals }
}

pub const POUND: Currency = currency("£", "£", false, 2);

/// A currency sign, code or word, in lower case.
pub fn money(text: &str) -> Option<Money> {
    Some(Money::Main(match text {
        "¢" | "c" | "cent" | "cents" => return Some(Money::Cent),
        "p" | "pence" => return Some(Money::Pence),
        "$" | "dollar" | "dollars" => currency("$", "$", true, 2),
        "€" | "eur" | "euro" | "euros" => currency("€", "€", true, 2),
        "£" | "gbp" => POUND,
        "¥" => currency("¥", "¥", false, 0),
        "jpy" => currency("JPY", "¥", false, 0),
        "cny" => currency("CNY", "¥", false, 2),
        "₹" | "inr" => currency("₹", "₹", false, 2),
        "₩" | "krw" => currency("₩", "₩", false, 0),
        "usd" | "us$" => currency("USD", "$", true, 2),
        "cad" | "c$" | "ca$" => currency("CAD", "$", true, 2),
        "aud" | "a$" | "au$" => currency("AUD", "$", true, 2),
        "nzd" | "nz$" => currency("NZD", "$", true, 2),
        "sgd" | "s$" => currency("SGD", "$", true, 2),
        "hkd" | "hk$" => currency("HKD", "$", true, 2),
        "brl" | "r$" => currency("BRL", "BRL", false, 2),
        "chf" => currency("CHF", "CHF", false, 2),
        "zar" => currency("ZAR", "ZAR", true, 2),
        "kr" => currency("kr", "kr", false, 2),
        "sek" => currency("SEK", "kr", false, 2),
        "nok" => currency("NOK", "kr", false, 2),
        "dkk" => currency("DKK", "kr", false, 2),
        "zł" | "pln" => currency("PLN", "PLN", false, 2),
        "czk" | "kč" => currency("CZK", "CZK", false, 2),
        _ => return None,
    }))
}

impl Currency {
    pub fn is_sign(&self) -> bool {
        matches!(self.shown, "$" | "€" | "£" | "¥" | "₹" | "₩")
    }

    /// The one currency that both can be.
    pub fn merge(self, other: Currency) -> Option<Currency> {
        let general = |c: Currency| c.shown == c.family;
        if self == other || (self.family == other.family && general(other)) {
            Some(self)
        } else if self.family == other.family && general(self) {
            Some(other)
        } else {
            None
        }
    }
}
