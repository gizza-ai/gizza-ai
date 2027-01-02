//! Numbers with about 31 digits, as the sum of two f64. With them 1 - r² is known exactly
//! enough to tell points on a line from points that are almost on a line.
use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Dd(pub f64, pub f64);

fn two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    let t = s - a;
    Dd(s, (a - (s - t)) + (b - t))
}

/// Only if a is not the smaller one.
fn quick(a: f64, b: f64) -> Dd {
    let s = a + b;
    Dd(s, b - (s - a))
}

fn two_product(a: f64, b: f64) -> Dd {
    let split = |v: f64| {
        let t = 134_217_729.0 * v;
        let high = t - (t - v);
        (high, v - high)
    };
    let p = a * b;
    let ((ah, al), (bh, bl)) = (split(a), split(b));
    Dd(p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

impl From<f64> for Dd {
    fn from(v: f64) -> Dd {
        Dd(v, 0.0)
    }
}

impl Add for Dd {
    type Output = Dd;
    fn add(self, o: Dd) -> Dd {
        let (s, t) = (two_sum(self.0, o.0), two_sum(self.1, o.1));
        let s = quick(s.0, s.1 + t.0);
        quick(s.0, s.1 + t.1)
    }
}

impl Neg for Dd {
    type Output = Dd;
    fn neg(self) -> Dd {
        Dd(-self.0, -self.1)
    }
}

impl Sub for Dd {
    type Output = Dd;
    fn sub(self, o: Dd) -> Dd {
        self + -o
    }
}

impl Mul for Dd {
    type Output = Dd;
    fn mul(self, o: Dd) -> Dd {
        let p = two_product(self.0, o.0);
        quick(p.0, p.1 + self.0 * o.1 + self.1 * o.0)
    }
}

impl Div for Dd {
    type Output = Dd;
    fn div(self, o: Dd) -> Dd {
        let a = self.0 / o.0;
        let rest = self - o * Dd::from(a);
        let b = rest.0 / o.0;
        let rest = rest - o * Dd::from(b);
        quick(a, b) + Dd::from(rest.0 / o.0)
    }
}

impl Dd {
    pub const ZERO: Dd = Dd(0.0, 0.0);

    /// By a power of two, which is exact.
    pub fn scale(self, by: f64) -> Dd {
        Dd(self.0 * by, self.1 * by)
    }

    /// Plain decimal text such as `-1234.50`. The same value always gives the same result,
    /// however many zeros it is written with: ties depend on that.
    pub fn parse(plain: &str) -> Dd {
        let (negative, body) = plain.strip_prefix('-').map_or((false, plain), |b| (true, b));
        let (whole, fraction) = body.split_once('.').unwrap_or((body, ""));
        let fraction = fraction.trim_end_matches('0');
        let digits = format!("{whole}{fraction}");
        let digits = digits.trim_start_matches('0');
        // Digits after the 40th are far below the precision.
        let kept = &digits[..digits.len().min(40)];
        let power = (digits.len() - kept.len()) as i32 - fraction.len() as i32;
        let ten = Dd::from(10.0);
        let mut v = kept.bytes().fold(Dd::ZERO, |v, b| v * ten + Dd::from(f64::from(b - b'0')));
        let factor = (0..power.abs()).fold(Dd::from(1.0), |f, _| f * ten);
        v = if power < 0 { v / factor } else { v * factor };
        if negative { -v } else { v }
    }
}
