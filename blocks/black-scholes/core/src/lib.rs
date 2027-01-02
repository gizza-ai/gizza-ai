//! Prices and Greeks of European options with the Black-Scholes-Merton model, and the implied
//! volatility of a market price.
mod model;
mod parse;
#[cfg(test)]
mod tests;

use model::{Model, Values};
use parse::{prices, trim, Price};
pub use parse::{MAX_CHARS, MAX_DIGITS, MAX_VOLATILITY, MAX_YEARS, RATE_RANGE, UNCLEAR_VOLATILITY};
use serde::Serialize;

pub const OPTION_TYPES: [&str; 2] = ["call", "put"];
pub const TIME_UNITS: [&str; 4] = ["days", "weeks", "months", "years"];
pub const DAY_COUNTS: [&str; 2] = ["calendar_365", "trading_252"];

/// Every field as it was typed; empty if it was left out.
#[derive(Clone, Copy, Default)]
pub struct Input<'a> {
    pub spot: &'a str,
    pub strike: &'a str,
    pub time: &'a str,
    pub time_unit: &'a str,
    pub day_count: &'a str,
    pub rate: &'a str,
    pub dividend_yield: &'a str,
    pub volatility: &'a str,
    pub market_price: &'a str,
    pub option_type: &'a str,
}

/// One option. null: not defined, because the price has a kink there.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Side {
    pub price: f64,
    pub delta: Option<f64>,
    pub gamma: Option<f64>,
    pub vega_per_point: Option<f64>,
    pub theta_per_day: Option<f64>,
    pub theta_per_year: Option<f64>,
    pub rho_per_point: Option<f64>,
    pub dividend_rho_per_point: Option<f64>,
    pub intrinsic_value: f64,
    pub time_value: f64,
    pub break_even: Option<f64>,
    pub probability_in_the_money_percent: Option<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Implied {
    pub option_type: &'static str,
    pub market_price: f64,
    pub volatility_percent: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Inputs {
    pub spot: f64,
    pub strike: f64,
    pub time_years: f64,
    pub days_per_year: f64,
    pub rate_percent: f64,
    pub dividend_yield_percent: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Quote {
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implied_volatility: Option<Implied>,
    /// What call and put are calculated with.
    pub volatility_percent: f64,
    /// "volatility" or "market_price"
    pub volatility_from: &'static str,
    pub call: Side,
    pub put: Side,
    pub d1: Option<f64>,
    pub d2: Option<f64>,
    pub inputs: Inputs,
    pub assumptions: &'static str,
    pub notes: Vec<String>,
    #[serde(skip)]
    time: String,
}

const ASSUMPTIONS: &str = "European exercise only: an American option can be worth more. Constant volatility, continuously compounded rate and dividend yield, no costs. All prices are per share.";

/// Rounded to 10 digits, so that no floating-point noise is shown.
fn round(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return 0.0;
    }
    format!("{v:.9e}").parse().unwrap_or(v)
}

fn thousands(s: &str) -> String {
    let (sign, s) = s.strip_prefix('-').map_or(("", s), |r| ("-", r));
    let (whole, fraction) = s.split_once('.').unwrap_or((s, ""));
    let mut out = String::from(sign);
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if !fraction.is_empty() {
        out.push('.');
        out += fraction;
    }
    out
}

/// 2 decimals from 1000 upwards, 4 from 1 upwards, 4 digits below.
fn show(v: f64) -> String {
    let size = v.abs();
    if size == 0.0 {
        "0".into()
    } else if !(1e-9..1e12).contains(&size) {
        format!("{v:.3e}")
    } else if size >= 1000.0 {
        thousands(&format!("{v:.2}"))
    } else if size >= 0.99995 {
        thousands(&format!("{v:.4}"))
    } else {
        let decimals = (3 - size.log10().floor() as i32).clamp(4, 12) as usize;
        format!("{v:.decimals$}")
    }
}

/// As typed, with thousands commas.
fn plain(v: f64) -> String {
    if v < 1e-9 { format!("{v:e}") } else { thousands(&trim(v)) }
}

fn percent(v: f64) -> String {
    if v != 0.0 && v.abs() < 0.0001 { format!("{:e}", round(v)) } else { thousands(&trim((v * 1e4).round() / 1e4)) }
}

fn side(m: &Model, call: bool, days: f64) -> Side {
    let Values { price, delta, gamma, vega, theta, rho, dividend_rho, in_the_money } = m.values(call);
    let w = if call { 1.0 } else { -1.0 };
    let intrinsic = (w * (m.spot - m.strike)).max(0.0);
    let break_even = m.strike + w * price;
    // price - intrinsic is noise if they agree to 13 digits.
    let time_value = if (price - intrinsic).abs() <= 1e-13 * m.spot.max(m.strike) && intrinsic > 0.0 { 0.0 } else { price - intrinsic };
    let point = |v: Option<f64>| v.map(|v| round(v / 100.0));
    Side {
        price: round(price),
        delta: delta.map(round),
        gamma: gamma.map(round),
        vega_per_point: point(vega),
        theta_per_day: theta.map(|v| round(v / days)),
        theta_per_year: theta.map(round),
        rho_per_point: point(rho),
        dividend_rho_per_point: point(dividend_rho),
        intrinsic_value: round(intrinsic),
        time_value: round(time_value),
        break_even: (break_even > 0.0).then(|| round(break_even)),
        probability_in_the_money_percent: in_the_money.map(|v| round(v * 100.0)),
    }
}

/// None if the field is empty.
fn choice(field: &str, text: &str, options: &[&'static str]) -> Result<Option<&'static str>, String> {
    let wanted = text.trim().to_lowercase();
    if wanted.is_empty() {
        return Ok(None);
    }
    options.iter().copied().find(|o| *o == wanted).map(Some).ok_or_else(|| format!("{field} must be one of: {}.", options.join(", ")))
}

/// The implied volatility in percent, or why there is none.
fn implied(m: &Model, call: bool, (price, decimals): (f64, usize), notes: &mut Vec<String>) -> Result<f64, String> {
    let name = if call { "call" } else { "put" };
    if m.time == 0.0 {
        return Err("<market_price>: an option that expires now has no implied volatility, because its price no longer depends on volatility. Enter a time above 0.".into());
    }
    let (low, high) = m.bounds(call);
    let near = 1e-12 * low.max(price);
    // A quote is rounded.
    let half = 0.5 * 10f64.powi(-(decimals.max(2) as i32));
    if price <= low + near || price >= high {
        let contract = price / 100.0;
        let hint = if price >= high && contract > low && contract < high {
            format!(" If {} is the price of a contract for 100 shares, enter the price per share, {}.", plain(price), plain(contract))
        } else if price <= low + near {
            " The quote may be old or from another moment than the price of the asset, the option may be American, or the rate or dividend yield may differ from what the market uses.".into()
        } else {
            " Check that it is the price per share, of the right option type.".into()
        };
        let relation = if (price - low).abs() <= near.max(half) { "at the lower limit" } else if price < low { "too low" } else { "too high" };
        let limit = |v: f64| if decimals < 4 { show(v) } else { plain(format!("{v:.12e}").parse().unwrap_or(v)) };
        return Err(format!("<market_price>: no volatility gives {} for this {name}; the price is {relation}. Without arbitrage a European {name} here costs more than {} and less than {}.{hint}", plain(price), limit(low), limit(high)));
    }
    let max = MAX_VOLATILITY / 100.0;
    let Some(volatility) = m.implied(call, price, max) else {
        return Err(format!("<market_price>: {} for this {name} needs a volatility above {MAX_VOLATILITY}% per year, the most this tool looks for. Check the price, the time and its unit.", plain(price)));
    };
    // Far in or out of the money the rounding alone can change the result a lot.
    let from = if price - half <= low { 0.0 } else { m.implied(call, price - half, max).unwrap_or(max) };
    let to = if price + half >= high { None } else { m.implied(call, price + half, max) };
    if to.is_none_or(|to| to - from > 0.01) {
        let to = to.map_or(format!("more than {MAX_VOLATILITY}%"), |v| format!("{}%", percent(v * 100.0)));
        notes.push(format!("The implied volatility is uncertain: if the market price was rounded to {} decimals, anything from {}% to {to} fits. The price of this option hardly depends on volatility.", decimals.max(2), percent(from * 100.0)));
    }
    Ok(volatility * 100.0)
}

fn quote(input: &Input) -> Result<Quote, String> {
    let mut notes = Vec::new();
    let option_type = choice("<option_type>", input.option_type, &OPTION_TYPES)?;
    let days = if choice("<day_count>", input.day_count, &DAY_COUNTS)? == Some("trading_252") { 252.0 } else { 365.0 };
    let list = [
        Price::read("<spot>", input.spot)?,
        Price::read("<strike>", input.strike)?,
        Price::read("<market_price>", input.market_price)?,
    ];
    let list = prices(&list, &mut notes)?;
    let (spot, strike, market) = (list[0], list[1], list[2]);
    let time = parse::time(input.time, input.time_unit, days, &mut notes)?;
    let rate = parse::percentage("<rate>", input.rate, false, &mut notes)?;
    let dividend = parse::percentage("<dividend_yield>", input.dividend_yield, false, &mut notes)?.unwrap_or(0.0);
    let solve = input.volatility.trim().eq_ignore_ascii_case("implied");
    let volatility = parse::percentage("<volatility>", if solve { "" } else { input.volatility }, true, &mut notes)?;

    let (Some((spot, _)), Some((strike, _)), Some(time), Some(rate), true) = (spot, strike, time.clone(), rate, volatility.is_some() || market.is_some()) else {
        let missing: Vec<&str> = [
            (spot.is_none(), "<spot>"),
            (strike.is_none(), "<strike>"),
            (time.is_none(), "<time>"),
            (rate.is_none(), "<rate> (0 to ignore interest)"),
            (volatility.is_none() && market.is_none(), "<volatility> for a price, or <market_price> for the implied volatility"),
        ]
        .into_iter()
        .filter_map(|(missing, name)| missing.then_some(name))
        .collect();
        return Err(format!("Missing: {}.", missing.join("; ")));
    };
    let mut m = Model { spot, strike, time: time.years, rate: rate / 100.0, dividend: dividend / 100.0, volatility: 0.0 };

    let implied_volatility = match (market, option_type) {
        (None, _) => None,
        (Some(_), None) => return Err("<option_type>: is <market_price> the price of a call or of a put? Choose call or put.".into()),
        (Some(price), Some(option_type)) => Some(Implied { option_type, market_price: price.0, volatility_percent: implied(&m, option_type == "call", price, &mut notes)? }),
    };
    let used = volatility.or(implied_volatility.as_ref().map(|i| i.volatility_percent)).unwrap_or(0.0);
    m.volatility = used / 100.0;
    let (call, put) = (side(&m, true, days), side(&m, false, days));

    if [&call, &put].iter().any(|s| s.delta.is_none()) {
        notes.push("Without volatility or time left, the price has a kink exactly at the money, so the Greeks have no value there.".into());
    } else if time.years == 0.0 {
        notes.push("The option expires now: its price is its intrinsic value, and theta has no value because no time is left.".into());
    } else if used == 0.0 {
        notes.push("With a volatility of 0% the price is the certain payoff at expiry, discounted to today.".into());
    }
    if [&call, &put].iter().any(|s| s.time_value < 0.0) {
        notes.push("The time value is negative: a European option cannot be exercised early, so it can cost less than its intrinsic value. An American option cannot.".into());
    }

    let mut parts = Vec::new();
    if let Some(i) = &implied_volatility {
        parts.push(format!("Implied volatility of the {} at a market price of {}: {}% per year.", i.option_type, plain(i.market_price), percent(i.volatility_percent)));
    }
    for (name, s) in [("call", &call), ("put", &put)] {
        if volatility.is_some() {
            parts.push(format!("European {name} at {}% volatility: {}.", percent(used), show(s.price)));
        }
    }
    let d = m.d1_d2();
    Ok(Quote {
        summary: parts.join(" "),
        implied_volatility: implied_volatility.map(|i| Implied { volatility_percent: round(i.volatility_percent), ..i }),
        volatility_percent: round(used),
        volatility_from: if volatility.is_some() { "volatility" } else { "market_price" },
        call,
        put,
        d1: d.map(|d| round(d.0)),
        d2: d.map(|d| round(d.1)),
        inputs: Inputs { spot, strike, time_years: round(time.years), days_per_year: days, rate_percent: rate, dividend_yield_percent: dividend },
        assumptions: ASSUMPTIONS,
        notes,
        time: time.text,
    })
}

impl Quote {
    /// For the page.
    pub fn report(&self) -> String {
        let mut out = format!("{}\n\n", self.summary.replace(". ", ".\n"));
        let given = self.volatility_from == "volatility";
        out += &format!("At {}{}% volatility per year:\n\n", if given { "" } else { "the implied " }, percent(self.volatility_percent));
        let day = if self.inputs.days_per_year == 252.0 { "Theta per trading day" } else { "Theta per calendar day" };
        type Row = (&'static str, fn(&Side) -> Option<f64>);
        let rows: [Row; 12] = [
            ("Price per share", |s| Some(s.price)),
            ("Delta", |s| s.delta),
            ("Gamma", |s| s.gamma),
            ("Vega per 1% point", |s| s.vega_per_point),
            (day, |s| s.theta_per_day),
            ("Theta per year", |s| s.theta_per_year),
            ("Rho per 1% point", |s| s.rho_per_point),
            ("Dividend rho per 1%", |s| s.dividend_rho_per_point),
            ("Intrinsic value", |s| Some(s.intrinsic_value)),
            ("Time value", |s| Some(s.time_value)),
            ("Break-even at expiry", |s| s.break_even),
            ("Chance in the money, %", |s| s.probability_in_the_money_percent),
        ];
        let cell = |get: fn(&Side) -> Option<f64>, s: &Side| get(s).map_or("none".into(), show);
        let cells: Vec<(&str, [String; 2])> = std::iter::once(("", ["Call".into(), "Put".into()]))
            .chain(rows.iter().map(|(name, get)| (*name, [cell(*get, &self.call), cell(*get, &self.put)])))
            .collect();
        let width = cells.iter().flat_map(|c| &c.1).map(String::len).max().unwrap_or(0).clamp(9, 40);
        for (name, values) in cells {
            let line: String = values.iter().map(|v| format!("  {v:>width$}")).collect();
            out += &format!("{name:<22}{line}\n");
        }
        let i = &self.inputs;
        out += &format!("\nAsset price {}, strike {}, time {}\nInterest rate {}%, dividend yield {}%\n", plain(i.spot), plain(i.strike), self.time, percent(i.rate_percent), percent(i.dividend_yield_percent));
        if let (Some(d1), Some(d2)) = (self.d1, self.d2) {
            out += &format!("d1 = {}, d2 = {}\n", show(d1), show(d2));
        }
        if !self.notes.is_empty() {
            out += "\nPlease check:\n";
            for note in &self.notes {
                out += &format!("- {note}\n");
            }
        }
        out + "\n" + ASSUMPTIONS
    }
}

/// What the fields are called where the result is shown, in the order of `FIELDS`.
pub type Names = [&'static str; 10];
const FIELDS: Names = ["spot", "strike", "time", "time_unit", "day_count", "rate", "dividend_yield", "volatility", "market_price", "option_type"];
/// The names of the parameters.
pub const PARAMETERS: Names = FIELDS;

pub fn calculate(input: &Input, names: &Names) -> Result<Quote, String> {
    let named = |text: String| FIELDS.iter().zip(names).fold(text, |t, (field, name)| t.replace(&format!("<{field}>"), name));
    let mut quote = quote(input).map_err(named)?;
    quote.notes = quote.notes.into_iter().map(named).collect();
    Ok(quote)
}
