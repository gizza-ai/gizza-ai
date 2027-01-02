//! Exact decimal numbers, so that 4.7 pF never shows as 4.699999 pF.
use gizza_ai_number_text::group;

/// `m` × 10^`e`, never negative, without zeros at the end of `m`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dec {
    pub m: u128,
    pub e: i32,
}

impl Dec {
    pub fn new(mut m: u128, mut e: i32) -> Dec {
        if m == 0 {
            return Dec { m: 0, e: 0 };
        }
        while m % 10 == 0 {
            m /= 10;
            e += 1;
        }
        Dec { m, e }
    }

    /// Digits with an optional point, at most 30 digits that count.
    pub fn parse(plain: &str) -> Option<Dec> {
        let (whole, fraction) = plain.split_once('.').unwrap_or((plain, ""));
        let digits = format!("{whole}{}", fraction.trim_end_matches('0'));
        let digits = digits.trim_start_matches('0');
        let cut = digits.trim_end_matches('0');
        if cut.len() > 30 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let e = (digits.len() - cut.len()) as i32 - fraction.trim_end_matches('0').len() as i32;
        Some(Dec::new(if cut.is_empty() { 0 } else { cut.parse().ok()? }, e))
    }

    pub fn shift(self, power: i32) -> Dec {
        if self.m == 0 { self } else { Dec { m: self.m, e: self.e + power } }
    }

    pub fn times(self, other: Dec) -> Dec {
        Dec::new(self.m * other.m, self.e + other.e)
    }

    fn aligned(self, other: Dec) -> (u128, u128, i32) {
        let e = self.e.min(other.e);
        (self.m * 10u128.pow((self.e - e) as u32), other.m * 10u128.pow((other.e - e) as u32), e)
    }

    pub fn plus(self, other: Dec) -> Dec {
        let (a, b, e) = self.aligned(other);
        Dec::new(a + b, e)
    }

    /// Not below zero.
    pub fn minus(self, other: Dec) -> Dec {
        let (a, b, e) = self.aligned(other);
        Dec::new(a.saturating_sub(b), e)
    }

    /// Number of digits that count.
    pub fn digits(self) -> i32 {
        self.m.to_string().len() as i32
    }

    /// The power of ten of the first digit: 2 for 470.
    pub fn order(self) -> i32 {
        self.digits() - 1 + self.e
    }

    pub fn less(self, other: Dec) -> bool {
        if self.m == 0 || other.m == 0 || self.order() != other.order() {
            return other.m != 0 && (self.m == 0 || self.order() < other.order());
        }
        let (a, b, _) = self.aligned(other);
        a < b
    }

    /// `0.0047`, without an exponent.
    pub fn plain(self) -> String {
        let digits = self.m.to_string();
        if self.e >= 0 {
            return format!("{digits}{}", "0".repeat(self.e as usize));
        }
        let places = (-self.e) as usize;
        if digits.len() > places {
            format!("{}.{}", &digits[..digits.len() - places], &digits[digits.len() - places..])
        } else {
            format!("0.{}{digits}", "0".repeat(places - digits.len()))
        }
    }

    pub fn grouped(self) -> String {
        group(&self.plain())
    }

    pub fn f64(self) -> f64 {
        format!("{}e{}", self.m, self.e).parse().unwrap_or(f64::NAN)
    }

    /// `1 × 10⁻⁷`
    pub fn scientific(self) -> String {
        let order = self.order();
        let raised: String = order
            .to_string()
            .chars()
            .map(|c| c.to_digit(10).and_then(|d| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(d as usize)).unwrap_or('⁻'))
            .collect();
        format!("{} × 10{raised}", self.shift(-order).plain())
    }
}

/// Picofarads in the unit that people would use.
pub fn show(pf: Dec) -> String {
    let (power, unit) = match pf.order() {
        ..=2 => (0, "pF"),
        3..=5 => (-3, "nF"),
        6..=10 => (-6, "µF"),
        _ => (-12, "F"),
    };
    format!("{} {unit}", pf.shift(power).grouped())
}
