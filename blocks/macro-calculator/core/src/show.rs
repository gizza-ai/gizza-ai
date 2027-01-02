//! Numbers and the report for people.
use crate::Answer;
use gizza_ai_number_text::{fixed, group, plain};

/// At most 2 decimals; a smaller amount that is not zero keeps 2 digits.
pub fn round(value: f64) -> f64 {
    // 12 digits first, against the noise of the calculation
    let clean: f64 = plain(value, 12).parse().unwrap_or(value);
    let short: f64 = fixed(clean, 2).parse().unwrap_or(value);
    if short == 0.0 && clean > 0.0 { plain(clean, 2).parse().unwrap_or(value) } else { short }
}

pub fn num(value: f64) -> String {
    group(&plain(round(value), 15))
}

/// A value that somebody entered, with all its decimals.
pub fn entered(value: f64) -> String {
    group(&plain(value, 12))
}

/// `a, b and c`
pub fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

impl Answer {
    /// The result as text, for the page.
    pub fn report(&self) -> String {
        let mut out = format!("{}\n\nPer day:\n", self.summary);
        for m in &self.macros {
            out += &format!("{}: {} g = {} kcal ({}%)\n", m.name, num(m.grams), num(m.kcal), num(m.percent));
        }
        out += &format!("Total: {} kcal ({} kJ)\n", num(self.total_kcal), num(self.total_kj));
        if self.meals > 1 {
            out += &format!("\nPer meal ({} equal meals):\n", self.meals);
            for m in &self.macros {
                out += &format!("{}: {} g\n", m.name, num(m.grams_per_meal));
            }
            out += &format!("Total: {} kcal\n", num(self.kcal_per_meal));
        }
        out += &format!("\nCalculation:\n{}", self.calculation.join("\n"));
        if !self.notes.is_empty() {
            out += "\n\nNotes:";
            for n in &self.notes {
                out += &format!("\n- {n}");
            }
        }
        out
    }
}
