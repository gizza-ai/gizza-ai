//! Numbers for people.
use gizza_ai_number_text::plain;

/// More would show the noise of the calculation.
pub const MOST_DIGITS: usize = 12;

/// This many decimals; below 1 as many digits as 1.23 would have, so that 0.0001234 does
/// not become 0. Very large and very small numbers have an exponent.
pub fn number(v: f64, decimals: usize) -> String {
    let size = v.abs();
    if size != 0.0 && !(1e-6..1e12).contains(&size) {
        let after = if size < 1.0 { decimals.min(MOST_DIGITS - 1) } else { MOST_DIGITS - 1 };
        let text = format!("{v:.after$e}");
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let mantissa = if mantissa.contains('.') { mantissa.trim_end_matches('0').trim_end_matches('.') } else { mantissa };
        return format!("{mantissa}e{exponent}");
    }
    let whole = if size >= 1.0 { size.log10().floor() as usize + 1 } else { 1 };
    plain(v, (whole + decimals).min(MOST_DIGITS))
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub decimals: usize,
    pub radians: bool,
    /// Empty, or a symbol such as cm.
    pub unit: &'static str,
}

impl Style {
    pub fn number(&self, v: f64) -> String {
        number(v, self.decimals)
    }

    pub fn length(&self, v: f64) -> String {
        format!("{} {}", self.number(v), self.unit).trim_end().to_string()
    }

    pub fn area(&self, v: f64) -> String {
        if self.unit.is_empty() { self.number(v) } else { format!("{} {}²", self.number(v), self.unit) }
    }

    /// Never 180 for an angle that is less.
    pub fn degrees(&self, v: f64) -> String {
        let all = (self.decimals..=10).map(|d| number(v, d));
        all.into_iter().find(|t| t != "180" || v == 180.0).unwrap_or_else(|| "180".into())
    }

    pub fn radians(&self, v: f64) -> String {
        self.number(v.to_radians())
    }

    /// In the unit that was chosen.
    pub fn angle(&self, v: f64) -> String {
        if self.radians { format!("{} rad", self.radians(v)) } else { format!("{}°", self.degrees(v)) }
    }

    pub fn half_turn(&self) -> &'static str {
        if self.radians { "π" } else { "180°" }
    }
}
