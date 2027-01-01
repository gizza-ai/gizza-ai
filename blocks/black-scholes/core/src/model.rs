//! Black-Scholes-Merton for European options on an asset with a continuous dividend yield.
use std::f64::consts::{FRAC_1_SQRT_2, PI};

/// Rates, yield and volatility per year as decimals (0.05), time in years.
#[derive(Clone, Copy, Debug)]
pub struct Model {
    pub spot: f64,
    pub strike: f64,
    pub time: f64,
    pub rate: f64,
    pub dividend: f64,
    pub volatility: f64,
}

/// Per 1.00 of volatility and rate, per year of time. None where the model has no value: at
/// expiry or without volatility the price has a kink exactly at the money.
#[derive(Clone, Copy, Debug)]
pub struct Values {
    pub price: f64,
    pub delta: Option<f64>,
    pub gamma: Option<f64>,
    pub vega: Option<f64>,
    pub theta: Option<f64>,
    pub rho: Option<f64>,
    pub dividend_rho: Option<f64>,
    /// Risk-neutral.
    pub in_the_money: Option<f64>,
}

/// The normal distribution. erfc keeps its precision far out in the tail.
fn cdf(x: f64) -> f64 {
    0.5 * libm::erfc(-x * FRAC_1_SQRT_2)
}

fn density(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * PI).sqrt()
}

fn sign(call: bool) -> f64 {
    if call { 1.0 } else { -1.0 }
}

impl Model {
    /// The present values of the asset and of the strike.
    pub fn present(&self) -> (f64, f64) {
        (self.spot * (-self.dividend * self.time).exp(), self.strike * (-self.rate * self.time).exp())
    }

    /// `deviation` is volatility × √time.
    fn d(&self, deviation: f64) -> (f64, f64) {
        let forward = (self.spot / self.strike).ln() + (self.rate - self.dividend) * self.time;
        let d1 = forward / deviation + deviation / 2.0;
        (d1, d1 - deviation)
    }

    pub fn d1_d2(&self) -> Option<(f64, f64)> {
        let deviation = self.volatility * self.time.sqrt();
        (deviation > 0.0).then(|| self.d(deviation))
    }

    /// The call or the put, whichever is out of the money: both have the same time value,
    /// and here it is not lost in a large intrinsic value.
    fn time_value(&self, deviation: f64) -> f64 {
        let (asset, strike) = self.present();
        let w = sign(asset < strike);
        let (d1, d2) = self.d(deviation);
        (w * (asset * cdf(w * d1) - strike * cdf(w * d2))).max(0.0)
    }

    pub fn values(&self, call: bool) -> Values {
        let w = sign(call);
        let (asset, strike) = self.present();
        let certain = w * (asset - strike);
        let Some((d1, d2)) = self.d1_d2() else { return self.without_risk(call) };
        let root = self.time.sqrt();
        let (n1, n2, p) = (cdf(w * d1), cdf(w * d2), density(d1));
        Values {
            price: self.time_value(self.volatility * root) + certain.max(0.0),
            delta: Some(w * asset / self.spot * n1),
            gamma: Some(asset / self.spot * p / (self.spot * self.volatility * root)),
            vega: Some(asset * p * root),
            theta: Some(-asset * p * self.volatility / (2.0 * root) + w * (self.dividend * asset * n1 - self.rate * strike * n2)),
            rho: Some(w * self.time * strike * n2),
            dividend_rho: Some(-w * self.time * asset * n1),
            in_the_money: Some(n2),
        }
    }

    /// No volatility or no time left: the outcome is known.
    fn without_risk(&self, call: bool) -> Values {
        let w = sign(call);
        let (asset, strike) = self.present();
        let certain = w * (asset - strike);
        if certain.abs() <= 1e-12 * asset.max(strike) {
            return Values { price: 0.0, delta: None, gamma: None, vega: None, theta: None, rho: None, dividend_rho: None, in_the_money: None };
        }
        let on = if certain > 0.0 { 1.0 } else { 0.0 };
        Values {
            price: certain.max(0.0),
            delta: Some(on * w * asset / self.spot),
            gamma: Some(0.0),
            vega: Some(0.0),
            theta: (self.time > 0.0).then_some(on * w * (self.dividend * asset - self.rate * strike)),
            rho: Some(on * w * self.time * strike),
            dividend_rho: Some(-on * w * self.time * asset),
            in_the_money: Some(on),
        }
    }

    /// A European price lies between these two; at both ends no volatility fits.
    pub fn bounds(&self, call: bool) -> (f64, f64) {
        let (asset, strike) = self.present();
        ((sign(call) * (asset - strike)).max(0.0), if call { asset } else { strike })
    }

    /// The volatility that gives this price, by bisection. The price rises with volatility, so
    /// this cannot run away far from the money, where Newton's method does.
    /// None if it is above `max`. The price must be inside the bounds.
    pub fn implied(&self, call: bool, price: f64, max: f64) -> Option<f64> {
        let target = price - self.bounds(call).0;
        let root = self.time.sqrt();
        let (mut low, mut high) = (0.0, max * root);
        if self.time_value(high) < target {
            return None;
        }
        for _ in 0..200 {
            let middle = 0.5 * (low + high);
            if middle <= low || middle >= high {
                break;
            }
            if self.time_value(middle) < target {
                low = middle;
            } else {
                high = middle;
            }
        }
        Some(high / root)
    }
}
