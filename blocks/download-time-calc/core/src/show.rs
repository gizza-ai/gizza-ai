//! Writes exact values for people, and says if digits were left out.
use gizza_ai_number_text::group;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};

pub const PREFIXES: [&str; 7] = ["", "k", "M", "G", "T", "P", "E"];

/// A value as shown, and whether that is the exact value.
#[derive(Clone, Debug)]
pub struct Shown {
    pub text: String,
    pub exact: bool,
}

pub fn ratio(n: u64) -> BigRational {
    BigRational::from_integer(BigInt::from(n))
}

/// At most this many decimals, without zeros at the end. Halves go up; values are never negative.
fn decimals(value: &BigRational, places: usize) -> (BigRational, String) {
    let scale = BigRational::from_integer(BigInt::from(10).pow(places as u32));
    let half = BigRational::new(BigInt::one(), BigInt::from(2));
    let units = (value * &scale + half).floor().to_integer();
    let digits = format!("{:0>width$}", units.to_string(), width = places + 1);
    let (whole, fraction) = digits.split_at(digits.len() - places);
    let fraction = fraction.trim_end_matches('0');
    let text = if fraction.is_empty() { whole.to_string() } else { format!("{whole}.{fraction}") };
    (BigRational::from_integer(units) / scale, group(&text))
}

/// Rounded to this many significant digits, but never in front of the point.
fn significant(value: &BigRational, digits: usize) -> (BigRational, String) {
    let mut places = digits.saturating_sub(value.to_integer().to_string().len());
    if value < &BigRational::one() && !value.is_zero() {
        places = digits - 1;
        let mut scaled = value.clone();
        while scaled < BigRational::one() {
            scaled *= ratio(10);
            places += 1;
        }
    }
    decimals(value, places)
}

pub fn number(value: &BigRational, digits: usize) -> Shown {
    let (rounded, text) = significant(value, digits);
    Shown { text, exact: &rounded == value }
}

/// Up to 6 decimals, for the line with the calculation.
pub fn full(value: &BigRational) -> Shown {
    if value < &ratio(1) {
        return number(value, 6);
    }
    let (rounded, text) = decimals(value, 6);
    Shown { text, exact: &rounded == value }
}

/// With the prefix that keeps the number below 1000 (or 1024): `46.5661 GiB`.
pub fn scaled(value: &BigRational, iec: bool, unit: &str) -> (Shown, usize) {
    let base = ratio(if iec { 1024 } else { 1000 });
    let mut value = value.clone();
    let mut prefix = 0;
    // Compares the rounded value, so that it never shows 1000 kbit.
    while prefix + 1 < PREFIXES.len() && significant(&value, 6).0 >= base {
        value /= &base;
        prefix += 1;
    }
    let mut shown = number(&value, 6);
    shown.text = format!("{} {}{unit}", shown.text, symbol(prefix, iec));
    (shown, prefix)
}

/// `M`, or `Mi` for powers of 1024. Kibi has a capital K.
pub fn symbol(prefix: usize, iec: bool) -> String {
    match (PREFIXES[prefix], iec) {
        ("", _) => String::new(),
        ("k", true) => "Ki".into(),
        (p, true) => format!("{p}i"),
        (p, false) => p.into(),
    }
}

/// `1 h 6 min 40 s`: whole seconds from one minute, 4 significant digits below that.
pub fn duration(seconds: &BigRational) -> Shown {
    let (short, text) = significant(seconds, 4);
    if short < ratio(60) {
        return Shown { text: format!("{text} s"), exact: &short == seconds };
    }
    let whole = (seconds + BigRational::new(1.into(), 2.into())).floor();
    let exact = &whole == seconds;
    let mut rest = whole.to_integer();
    let mut parts = Vec::new();
    for (size, name) in [(86_400u32, "days"), (3600, "h"), (60, "min"), (1, "s")] {
        let count: BigInt = &rest / size;
        rest %= size;
        if count.is_zero() {
            continue;
        }
        let name = if name == "days" && count.is_one() { "day" } else { name };
        parts.push(format!("{} {name}", group(&count.to_string())));
    }
    Shown { text: parts.join(" "), exact }
}

/// `50 GB ≈ 46.5661 GiB = 400 Gbit`
pub fn chain(values: &[Shown]) -> String {
    let mut out = String::new();
    for (i, v) in values.iter().enumerate() {
        match (i, v.exact && values[0].exact) {
            (0, true) => {}
            (0, false) => out.push_str("about "),
            (_, true) => out.push_str(" = "),
            (_, false) => out.push_str(" ≈ "),
        }
        out.push_str(&v.text);
    }
    out
}
