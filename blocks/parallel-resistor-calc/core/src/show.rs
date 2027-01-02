//! Writes values in a unit of convenient size.
use crate::Component;
use gizza_ai_number_text::plain;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};

pub fn ten(power: i32) -> BigRational {
    let size = BigRational::from_integer(BigInt::from(10).pow(power.unsigned_abs()));
    if power < 0 { size.recip() } else { size }
}

/// For JSON: 12 significant digits.
pub fn number(value: &BigRational) -> f64 {
    plain(value.to_f64().unwrap_or(0.0), 12).parse().unwrap_or(0.0)
}

/// Such as 4.2e15, for values outside the range.
pub fn short(value: &BigRational) -> String {
    format!("{:e}", format!("{:.1e}", value.to_f64().unwrap_or(f64::INFINITY)).parse::<f64>().unwrap_or(f64::INFINITY))
}

/// Plain digits such as "1234.5" as a fraction.
pub fn fraction(digits: &str) -> Option<BigRational> {
    let (whole, rest) = digits.split_once('.').unwrap_or((digits, ""));
    let all: BigInt = format!("{whole}{rest}").parse().ok()?;
    Some(BigRational::from_integer(all) * ten(-(rest.len() as i32)))
}

/// Prefixes with the smallest value that gets them, both as a power of ten.
fn prefixes(component: Component) -> &'static [(&'static str, i32, i32)] {
    match component {
        Component::Resistor => &[("G", 9, 9), ("M", 6, 6), ("k", 3, 3), ("", 0, -1), ("m", -3, -3), ("µ", -6, -6), ("n", -9, -99)],
        // Not mF: many people read it as µF.
        Component::Capacitor => &[("", 0, -1), ("µ", -6, -6), ("n", -9, -9), ("p", -12, -99)],
        Component::Inductor => &[("", 0, 0), ("m", -3, -3), ("µ", -6, -6), ("n", -9, -9), ("p", -12, -99)],
    }
}

/// "4.7 kΩ", and whether that is exact.
pub fn amount(value: &BigRational, component: Component, digits: usize) -> (String, bool) {
    let unit = component.unit();
    if value.is_zero() {
        return (format!("0 {unit}"), true);
    }
    for (prefix, power, from) in prefixes(component) {
        let scaled = value / ten(*power);
        let text = plain(scaled.to_f64().unwrap_or(0.0), digits);
        let shown = fraction(&text).unwrap_or_else(BigRational::zero);
        // The rounded value decides, so 999.9999 Ω is 1 kΩ.
        if &shown * ten(*power) >= ten(*from) {
            return (format!("{text} {prefix}{unit}"), shown == scaled);
        }
    }
    (format!("{} {unit}", short(value)), false)
}

/// Six digits, with "about" if it is rounded.
pub fn about(value: &BigRational, component: Component) -> String {
    let (text, exact) = amount(value, component, 6);
    if exact { text } else { format!("about {text}") }
}

/// Two values with enough digits to tell them apart.
pub fn pair(a: &BigRational, b: &BigRational, component: Component) -> (String, String) {
    let at = |digits| (amount(a, component, digits).0, amount(b, component, digits).0);
    let (x, y) = at(6);
    let b_exact = amount(b, component, 6).1;
    if (x != y && b_exact) || a == b { (x, amount(b, component, 15).0) } else { at(15) }
}

/// A share from 0 to 1 as a percentage with four digits.
pub fn percent(share: &BigRational) -> String {
    let p = share * ten(2);
    if p.is_zero() {
        return "0%".into();
    }
    if p < ten(-3) {
        return "under 0.001%".into();
    }
    let text = plain(p.to_f64().unwrap_or(0.0), 4);
    if text == "100" && p != ten(2) { "over 99.99%".into() } else { format!("{text}%") }
}
