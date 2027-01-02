//! Writes exact lengths for people, in millimetres or inches.
use crate::parse::{inch, int, ratio, Rat};
use gizza_ai_number_text::fixed;
use num_traits::{Signed, ToPrimitive, Zero};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Metric,
    Imperial,
}

/// Zeros at the end of the decimals are left out.
fn trim(text: &str) -> &str {
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { text }
}

/// A value from a square root or an angle.
pub fn real(value: f64, decimals: usize) -> String {
    trim(&fixed(value, decimals)).to_string()
}

/// Exact, so that halves really go up. For values that are not negative.
pub fn decimal(value: &Rat, decimals: usize) -> String {
    let scale = int(10i64.pow(decimals as u32));
    let digits = (value * scale + ratio(1, 2)).floor().to_integer().to_string();
    let digits = format!("{digits:0>width$}", width = decimals + 1);
    let (whole, rest) = digits.split_at(digits.len() - decimals);
    trim(&format!("{whole}.{rest}")).to_string()
}

fn mixed(value: &Rat) -> String {
    let (whole, part) = (value.to_integer(), value.fract());
    match (whole.is_zero(), part.is_zero()) {
        (_, true) => whole.to_string(),
        (true, false) => format!("{}/{}", part.numer(), part.denom()),
        _ => format!("{whole} {}/{}", part.numer(), part.denom()),
    }
}

impl System {
    pub fn unit(self) -> &'static str {
        match self {
            System::Metric => "mm",
            System::Imperial => "in",
        }
    }

    pub fn from_mm(self, mm: &Rat) -> Rat {
        match self {
            System::Metric => mm.clone(),
            System::Imperial => mm / inch(),
        }
    }

    /// The number only, with at most three decimals.
    pub fn number(self, mm: &Rat) -> String {
        decimal(&self.from_mm(mm), 3)
    }

    /// `173.333 mm`, without thousands separators: a comma has two meanings.
    pub fn length(self, mm: &Rat) -> String {
        format!("{} {}", self.number(mm), self.unit())
    }

    /// Long imperial lengths also in feet: `130 in (10' 10")`.
    pub fn long(self, mm: &Rat) -> String {
        format!("{}{}", self.length(mm), self.feet(mm))
    }

    pub fn feet(self, mm: &Rat) -> String {
        if self == System::Metric || self.from_mm(mm) < int(24) {
            return String::new();
        }
        let marked = self.mark(mm);
        let inches = self.from_mm(&marked);
        let feet = (&inches / int(12)).to_integer();
        let rest = &inches - Rat::from_integer(feet.clone()) * int(12);
        // 9' 0 1/2", because 9' 1/2" is easily taken for 9 1/2 feet
        let zero = if rest < int(1) && !rest.is_zero() { "0 " } else { "" };
        let about = if marked == *mm { "" } else { "about " };
        format!(" ({about}{feet}' {zero}{}\")", mixed(&rest))
    }

    /// The nearest mark on a tape: 1 mm or 1/16 in. In mm.
    pub fn mark(self, mm: &Rat) -> Rat {
        let (value, parts) = (self.from_mm(mm), int(if self == System::Metric { 1 } else { 16 }));
        let marked = (value.abs() * &parts + ratio(1, 2)).floor() / parts;
        match self {
            System::Metric => marked,
            System::Imperial => marked * inch(),
        }
    }

    /// A length on a mark: `7 11/16` or `180`.
    pub fn mark_text(self, mm: &Rat) -> String {
        mixed(&self.from_mm(&self.mark(mm)))
    }

    pub fn mark_name(self) -> &'static str {
        match self {
            System::Metric => "1 mm",
            System::Imperial => "1/16 in",
        }
    }
}

pub fn to_f64(value: &Rat) -> f64 {
    value.to_f64().unwrap_or(f64::NAN)
}

/// The number that is shown, so that text and data agree.
pub fn shown(text: &str) -> f64 {
    text.parse().unwrap_or(f64::NAN)
}

/// Text in a column, to the right.
pub fn right(text: &str, width: usize) -> String {
    format!("{text:>w$}", w = width.min(80))
}
