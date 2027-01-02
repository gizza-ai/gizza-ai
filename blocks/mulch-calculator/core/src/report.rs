//! The result as text.
use crate::beds::{Bed, Side};
use crate::fields::Bag;
use crate::text::{float, q, Q};
use crate::units::{cubic_foot, foot, pound, square_foot};
use gizza_ai_number_text::{fixed, group, plain};
use num_traits::{ToPrimitive, Zero};

const MAX_SHOWN_BEDS: usize = 20;

/// Two decimals, or three digits of a small number.
pub fn number(v: &Q) -> String {
    let v = float(v);
    if v != 0.0 && v < 0.1 {
        return plain(v, 3);
    }
    let text = fixed(v, 2);
    group(text.trim_end_matches('0').trim_end_matches('.'))
}

pub fn area(v: &Q, is_us: bool) -> String {
    if is_us { format!("{} sq ft", number(&(v / square_foot()))) } else { format!("{} m²", number(v)) }
}

pub fn bags(n: u64) -> String {
    format!("{} {}", group(&n.to_string()), if n == 1 { "bag" } else { "bags" })
}

/// Halves go up.
fn whole_cents(v: &Q) -> Q {
    (v * q(100, 1)).round()
}

pub fn cents(v: &Q) -> f64 {
    (whole_cents(v) / q(100, 1)).to_f64().unwrap_or(f64::NAN)
}

pub fn money(v: &Q, currency: &str) -> String {
    let digits = format!("{:0>3}", whole_cents(v).to_integer().to_string());
    let (whole, cents) = digits.split_at(digits.len() - 2);
    format!("{currency}{}.{cents}", group(whole))
}

/// A quotient that is rounded up: it must not look whole if it is not.
fn quotient(v: &Q) -> String {
    if v.is_integer() {
        return format!("= {}", number(v));
    }
    let up = group(&v.ceil().to_integer().to_string());
    let shown = (2..=6).map(|d| fixed(float(v), d)).find(|t| t.split_once('.').is_some_and(|(_, f)| f.bytes().any(|b| b != b'0')));
    match shown {
        Some(text) => format!("= {}, rounded up to {up}", group(text.trim_end_matches('0'))),
        None => format!("is not exactly whole, rounded up to {up}"),
    }
}

pub struct Numbers<'a> {
    pub beds: &'a [Bed],
    pub area: &'a Q,
    pub depth: &'a Side,
    pub volume: &'a Q,
    pub bag: &'a Bag,
    pub is_default_bag: bool,
    pub bags: u64,
    /// The amount and what it is for.
    pub cost: Option<(String, &'a str)>,
    /// Kilograms, and the density as it was read.
    pub weight: Option<(&'a Q, &'a str)>,
    pub notes: &'a [String],
    pub is_us: bool,
}

impl Numbers<'_> {
    /// Cubic feet, cubic yards, cubic metres and litres.
    fn volumes(&self) -> [String; 4] {
        let feet = self.volume / cubic_foot();
        [
            format!("{} cu ft", number(&feet)),
            format!("{} cu yd", number(&(feet / q(27, 1)))),
            format!("{} m³", number(self.volume)),
            format!("{} L", number(&(self.volume * q(1000, 1)))),
        ]
    }

    fn headline(&self) -> String {
        let [_, yards, metres, _] = self.volumes();
        format!("{}, or {} of {}", if self.is_us { yards } else { metres }, bags(self.bags), self.bag.shown)
    }

    fn cost_line(&self) -> Option<String> {
        self.cost.as_ref().map(|(amount, what)| format!("{amount} for {what}"))
    }

    fn weight_text(&self) -> Option<String> {
        let (kg, _) = self.weight?;
        let lb = kg / pound();
        let (us, metric) = (format!("{} lb", number(&lb)), format!("{} kg", number(kg)));
        let mut text = if self.is_us { format!("{us} ({metric})") } else { format!("{metric} ({us})") };
        if lb >= q(2000, 1) {
            text += &format!(", or {} US tons of 2,000 lb", number(&(lb / q(2000, 1))));
        }
        Some(text)
    }

    pub fn summary(&self) -> String {
        let [feet, yards, metres, litres] = self.volumes();
        let volumes = if self.is_us { [yards, feet, metres, litres] } else { [metres, litres, yards, feet] };
        let mut text = format!("{} of material for {} at {} deep. That is {} of {}.", volumes.join(" = "), area(self.area, self.is_us), self.depth.shown, bags(self.bags), self.bag.shown);
        if let Some(cost) = self.cost_line() {
            text += &format!(" Cost: {cost}.");
        }
        if let Some(weight) = self.weight_text() {
            text += &format!(" Weight: {weight}.");
        }
        text
    }

    pub fn report(&self) -> String {
        let mut lines = vec![self.headline()];
        lines.extend(self.cost_line().map(|c| format!("Cost: {c}")));
        lines.push(String::new());
        lines.push(format!("Volume: {}", self.volumes().join(" = ")));
        lines.push(format!("Area: {} ({})", area(self.area, self.is_us), area(self.area, !self.is_us)));
        let depth = &self.depth.value;
        let (inches, cm) = (format!("{} in", number(&(depth / foot() * q(12, 1)))), format!("{} cm", number(&(depth * q(100, 1)))));
        lines.push(if self.depth.unit.is_us { format!("Depth: {inches} ({cm})") } else { format!("Depth: {cm} ({inches})") });
        let in_bag_unit = self.volume / &self.bag.unit.factor;
        let about = if (&in_bag_unit * q(100, 1)).is_integer() { "" } else { "about " };
        lines.push(format!("Bags: {about}{} ÷ {} {}", number(&in_bag_unit), self.bag.shown, quotient(&(self.volume / &self.bag.volume))));
        lines.push(format!(
            "At this depth, 1 cu yd covers {} and 1 m³ covers {}",
            area(&(cubic_foot() * q(27, 1) / depth), true),
            area(&depth.recip(), false)
        ));
        lines.extend(self.weight_text().map(|w| format!("Weight: {w}")));

        lines.extend([String::new(), "Read as".into()]);
        for (i, bed) in self.beds.iter().take(MAX_SHOWN_BEDS).enumerate() {
            let name = if self.beds.len() == 1 { "Bed".to_string() } else { format!("Bed {}", i + 1) };
            lines.push(format!("- {name}: {}", bed.text()));
        }
        if self.beds.len() > MAX_SHOWN_BEDS {
            lines.push(format!("- And {} more beds", self.beds.len() - MAX_SHOWN_BEDS));
        }
        lines.push(format!("- Depth: {}", self.depth.shown));
        lines.push(format!("- Bag: {}{}", self.bag.shown, if self.is_default_bag { ", because no other size was given" } else { "" }));
        lines.extend(self.weight.map(|(_, density)| format!("- Density: {density}")));

        debug_assert!(!self.volume.is_zero());
        lines.extend([String::new(), "Notes".into()]);
        lines.extend(self.notes.iter().map(|n| format!("- {n}")));
        lines.join("\n")
    }
}
