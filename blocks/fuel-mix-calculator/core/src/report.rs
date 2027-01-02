//! Rounded numbers and the text result.
use gizza_ai_number_text::{fixed, group};

use crate::read::{Amount, Country, Unit};
use crate::{Kind, Outcome, Parts};

/// A number as it is shown, and that same rounded number as a value.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// With a point and without separators.
    pub text: String,
    pub value: f64,
}

impl Shown {
    /// "=" or, if the digits were cut, "≈".
    pub fn sign(&self, exact: f64) -> &'static str {
        if (self.value / exact - 1.0).abs() < 1e-9 { "=" } else { "≈" }
    }
}

fn shown(text: String) -> Shown {
    Shown { value: text.parse().unwrap_or(f64::NAN), text }
}

/// 4 digits, but whole numbers stay whole: 2.56, 98.04 and 37854. No zeros at the end.
pub fn show(v: f64) -> Shown {
    let mut decimals = 0;
    while decimals < 12 && v * 10f64.powi(decimals as i32) < 999.95 {
        decimals += 1;
    }
    let text = fixed(v, decimals);
    shown(if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text })
}

/// One volume in all units.
#[derive(Clone, Debug)]
pub struct Volume {
    pub l: Shown,
    pub ml: Shown,
    pub us_gal: Shown,
    pub us_fl_oz: Shown,
    pub imp_gal: Shown,
    pub imp_fl_oz: Shown,
}

const UNITS: [Unit; 6] = [Unit::Litre, Unit::Ml, Unit::Gal(Country::Us), Unit::FlOz(Country::Us), Unit::Gal(Country::Imperial), Unit::FlOz(Country::Imperial)];

/// The number that was typed stays as it is.
pub fn volume(ml: f64, typed: Option<&Amount>) -> Volume {
    let in_unit = |unit: Unit| match typed {
        Some(a) if a.unit == unit => shown(a.text.clone()),
        _ => show(ml / unit.ml()),
    };
    let [l, ml, us_gal, us_fl_oz, imp_gal, imp_fl_oz] = UNITS.map(in_unit);
    Volume { l, ml, us_gal, us_fl_oz, imp_gal, imp_fl_oz }
}

impl Volume {
    fn all(&self) -> [&Shown; 6] {
        [&self.l, &self.ml, &self.us_gal, &self.us_fl_oz, &self.imp_gal, &self.imp_fl_oz]
    }
}

fn with_unit(ml: f64, unit: Unit) -> String {
    format!("{} {}", group(&show(ml / unit.ml()).text), unit.label())
}

/// In the units of the amount that was typed: "98.04 mL", "2.56 US fl oz (75.71 mL)".
fn readable(ml: f64, like: Unit, large_from: f64) -> String {
    let pick = |(small, large): (Unit, Unit)| if ml >= large_from * large.ml() { large } else { small };
    let own = with_unit(ml, pick(like.family()));
    match like {
        Unit::Litre | Unit::Ml => own,
        _ => format!("{own} ({})", with_unit(ml, pick(Unit::Ml.family()))),
    }
}

pub(crate) fn summary(kind: Kind, parts: &Parts, amount: &Amount, ratio: &str) -> String {
    let given = amount.shown();
    // Oil is measured in small units, fuel in large ones.
    let oil = readable(parts.oil, amount.unit, 1.0);
    let fuel = readable(parts.fuel, amount.unit, 0.25);
    match kind {
        Kind::Fuel => format!("Add {oil} of oil to {given} of fuel ({ratio})"),
        Kind::Oil => format!("{given} of oil is enough for {fuel} of fuel ({ratio})"),
        Kind::Mix => format!("For {given} of finished mix, use {oil} of oil and {fuel} of fuel ({ratio})"),
    }
}

pub(crate) fn steps(kind: Kind, parts: &Parts, amount: &Amount, ratio: f64) -> Vec<String> {
    let unit = amount.unit.family().0;
    let text = |ml: f64| with_unit(ml, unit);
    let sign = |ml: f64| show(ml / unit.ml()).sign(ml / unit.ml());
    let given = amount.value * amount.unit.ml();
    let mut steps = Vec::new();
    let start = if amount.unit == unit {
        amount.shown()
    } else {
        steps.push(format!("{} {} {}", amount.shown(), sign(given), text(given)));
        text(given)
    };
    let r = show(ratio);
    let (oil, fuel) = (text(parts.oil), text(parts.fuel));
    // With a rounded number in front of it, the result is not exact either.
    let equals = |ml: f64| if sign(given) == "=" && r.sign(ratio) == "=" { sign(ml) } else { "≈" };
    match kind {
        Kind::Fuel => steps.push(format!("oil = fuel ÷ {} = {start} ÷ {} {} {oil}", r.text, r.text, equals(parts.oil))),
        Kind::Oil => steps.push(format!("fuel = oil × {} = {start} × {} {} {fuel}", r.text, r.text, equals(parts.fuel))),
        Kind::Mix => {
            let all = show(ratio + 1.0).text;
            steps.push(format!("{} parts of fuel + 1 part of oil = {all} parts", r.text));
            steps.push(format!("oil = mix ÷ {all} = {start} ÷ {all} {} {oil}", equals(parts.oil)));
            steps.push(format!("fuel = mix − oil {} {fuel}", equals(parts.fuel)));
        }
    }
    steps
}

impl Outcome {
    pub fn report(&self) -> String {
        let mut lines = vec![self.summary.clone(), String::new()];
        let columns = [("Oil", &self.oil), ("Fuel", &self.fuel), ("Mix", &self.mix)].map(|(name, v)| {
            let cells: Vec<String> = std::iter::once(name.to_string()).chain(v.all().map(|s| group(&s.text))).collect();
            let width = cells.iter().map(String::len).max().unwrap_or(0).min(40);
            (cells, width)
        });
        for row in 0..=UNITS.len() {
            let unit = if row == 0 { "" } else { UNITS[row - 1].label() };
            let mut line = format!("{unit:<9}");
            for (cells, width) in &columns {
                line.push_str(&format!("  {:>width$}", cells[row]));
            }
            lines.push(line);
        }
        lines.push(String::new());
        lines.push(format!("Oil is {}% of the fuel and {}% of the mix", self.oil_percent_of_fuel.text, self.oil_percent_of_mix.text));
        for (title, list) in [("Steps", &self.steps), ("Notes", &self.notes)] {
            if !list.is_empty() {
                lines.push(String::new());
                lines.push(title.into());
                lines.extend(list.iter().map(|s| format!("- {s}")));
            }
        }
        lines.join("\n")
    }
}
