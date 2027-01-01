//! The formulas behind Excel's PRICE, YIELD, DURATION and MDURATION. Everything is per 100 of
//! face value, and rates are fractions.

/// A bond seen from its settlement date.
#[derive(Clone, Copy, Debug)]
pub struct Bond {
    /// Coupon of one period, per 100.
    pub coupon: f64,
    pub redemption: f64,
    /// Coupons per year.
    pub frequency: f64,
    /// Coupons still to be paid.
    pub payments: u32,
    /// The part of a coupon period until the next coupon (DSC / E).
    pub to_next: f64,
    /// The part of the period that has passed (A / E).
    pub passed: f64,
}

pub struct Risk {
    pub macaulay: f64,
    pub modified: f64,
    /// Second derivative of the price, divided by the dirty price.
    pub convexity: f64,
    /// Minus the first derivative of the price, divided by the dirty price.
    pub sensitivity: f64,
}

impl Bond {
    pub fn accrued(&self) -> f64 {
        self.coupon * self.passed
    }

    /// Periods until the payment with this number, counted from 1.
    pub fn periods(&self, payment: u32) -> f64 {
        f64::from(payment) - 1.0 + self.to_next
    }

    pub fn amount(&self, payment: u32) -> f64 {
        self.coupon + if payment == self.payments { self.redemption } else { 0.0 }
    }

    /// Excel uses simple interest when one coupon is left.
    pub fn is_simple(&self) -> bool {
        self.payments == 1
    }

    /// Present value of 1, paid with the payment of this number.
    pub fn discount(&self, payment: u32, y: f64) -> f64 {
        let i = y / self.frequency;
        if self.is_simple() { 1.0 / (1.0 + self.to_next * i) } else { (-self.periods(payment) * i.ln_1p()).exp() }
    }

    /// The price with accrued interest. The coupons are summed in closed form, so that a yield
    /// equal to the coupon gives exactly 100 on a coupon date.
    pub fn dirty(&self, y: f64) -> f64 {
        let i = y / self.frequency;
        if self.is_simple() {
            return (self.redemption + self.coupon) / (1.0 + self.to_next * i);
        }
        let n = f64::from(self.payments);
        let log = i.ln_1p();
        let annuity = if i == 0.0 { n } else { -(-n * log).exp_m1() / i };
        // One period before the next coupon, then moved to the settlement date.
        let start = self.coupon * annuity + self.redemption * (-n * log).exp();
        start * ((1.0 - self.to_next) * log).exp()
    }

    /// The yield at this dirty price, if there is one between the limits.
    pub fn solve(&self, dirty: f64, (low, high): (f64, f64)) -> Option<f64> {
        if self.is_simple() {
            let y = ((self.redemption + self.coupon) / dirty - 1.0) * self.frequency / self.to_next;
            return (low..=high).contains(&y).then_some(y);
        }
        let (mut a, mut b) = (low, high);
        if self.dirty(a) < dirty || self.dirty(b) > dirty {
            return None;
        }
        for _ in 0..200 {
            let mid = a + (b - a) / 2.0;
            if mid <= a || mid >= b {
                break;
            }
            if self.dirty(mid) > dirty { a = mid } else { b = mid }
        }
        Some(if (self.dirty(a) - dirty).abs() < (self.dirty(b) - dirty).abs() { a } else { b })
    }

    pub fn risk(&self, y: f64) -> Risk {
        let (f, i) = (self.frequency, y / self.frequency);
        if self.is_simple() {
            let macaulay = self.to_next / f;
            let sensitivity = macaulay / (1.0 + self.to_next * i);
            return Risk { macaulay, modified: macaulay / (1.0 + i), convexity: 2.0 * sensitivity * sensitivity, sensitivity };
        }
        let (mut total, mut first, mut second) = (0.0, 0.0, 0.0);
        for k in 1..=self.payments {
            let (t, value) = (self.periods(k), self.amount(k) * self.discount(k, y));
            total += value;
            first += t * value;
            second += t * (t + 1.0) * value;
        }
        let macaulay = first / total / f;
        let modified = macaulay / (1.0 + i);
        Risk { macaulay, modified, convexity: second / total / (f * f * (1.0 + i) * (1.0 + i)), sensitivity: modified }
    }
}
