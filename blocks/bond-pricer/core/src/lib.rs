//! Price, yield, duration and convexity of a fixed-coupon bond, as Excel's PRICE, YIELD,
//! ACCRINT, DURATION and MDURATION calculate them.
mod bond;
mod date;
mod number;
mod report;
mod terms;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_days;
#[cfg(test)]
mod tests_input;

use bond::Bond;
pub use date::{DAY_COUNTS, FIRST_YEAR, LAST_YEAR};
pub use number::MAX_CHARS;
use number::{clean, fixed, read, short, Kind};
use serde::Serialize;
use terms::Terms;

pub const PRICE_TYPES: [&str; 4] = ["clean_per_100", "dirty_per_100", "clean_amount", "dirty_amount"];
pub const FREQUENCIES: [&str; 4] = ["1", "2", "4", "12"];
pub const MAX_YEARS: i32 = 100;
/// In percent.
pub const YIELD_RANGE: (f64, f64) = (-50.0, 1000.0);
pub const MAX_COUPON: f64 = 100.0;
pub const REDEMPTION_RANGE: (f64, f64) = (10.0, 200.0);
/// A price per 100 above this is surely an amount of money.
pub const MAX_PRICE: f64 = 300.0;
pub const DEFAULT_FACE: f64 = 1000.0;
/// Exclusive.
pub const MAX_FACE: f64 = 1e12;
/// Lowest face amount; it is shown in cents.
pub const MIN_FACE: f64 = 1.0;
/// A bond with a very low yield and a long life has no sensible price.
const MAX_RESULT: f64 = 1e9;

/// Every field as text; empty means not given.
#[derive(Clone, Copy, Default)]
pub struct Input<'a> {
    pub maturity: &'a str,
    pub coupon_rate: &'a str,
    pub yield_rate: &'a str,
    pub price: &'a str,
    pub price_type: &'a str,
    pub settlement: &'a str,
    pub coupons_per_year: &'a str,
    pub day_count: &'a str,
    pub face_amount: &'a str,
    pub redemption: &'a str,
}

#[derive(Serialize, Debug)]
pub struct Days {
    /// Since the previous coupon date.
    pub accrued: i32,
    pub in_coupon_period: f64,
    /// By the day count, as Excel's COUPDAYSNC.
    pub to_next_coupon: f64,
    /// What the price is calculated with: the period minus the accrued days, as in Excel's PRICE.
    pub to_next_coupon_in_price: f64,
}

/// For the whole face amount.
#[derive(Serialize, Debug)]
pub struct Amounts {
    pub face_amount: f64,
    pub clean_price: f64,
    pub accrued_interest: f64,
    pub dirty_price: f64,
    pub coupon_payment: f64,
    pub redemption: f64,
    pub basis_point_value: f64,
}

/// For the whole face amount.
#[derive(Serialize, Debug)]
pub struct CashFlow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    pub years: f64,
    pub payment: f64,
    pub present_value: f64,
}

#[derive(Serialize, Debug)]
pub struct Valuation {
    pub summary: String,
    pub solved_for: &'static str,
    pub clean_price: f64,
    pub accrued_interest: f64,
    pub dirty_price: f64,
    pub yield_to_maturity_percent: f64,
    pub effective_annual_yield_percent: f64,
    pub current_yield_percent: f64,
    pub macaulay_duration_years: f64,
    pub modified_duration_years: f64,
    pub convexity_years_squared: f64,
    pub basis_point_value: f64,
    pub amounts: Amounts,
    pub coupon_rate_percent: f64,
    pub redemption: f64,
    pub coupons_per_year: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settlement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maturity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_coupon_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_coupon_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<Days>,
    /// Payments above 0. A zero-coupon bond has one.
    pub payments_left: u32,
    /// Coupon dates left, as Excel's COUPNUM, also for a zero-coupon bond: the compounding periods.
    pub coupon_periods_left: u32,
    pub years_to_maturity: f64,
    pub conventions: Vec<String>,
    pub notes: Vec<String>,
    pub cash_flows: Vec<CashFlow>,
    #[serde(skip)]
    report: String,
}

impl Valuation {
    /// The result as text, for the page.
    pub fn report(&self) -> &str {
        &self.report
    }
}

fn choice<'a>(field: &str, text: &str, options: &[&'a str], default: &'a str) -> Result<&'a str, String> {
    let key = number::trimmed(field, text)?.to_lowercase();
    if key.is_empty() {
        return Ok(default);
    }
    options.iter().find(|o| **o == key).copied().ok_or_else(|| format!("{field}: \"{}\" is not possible. Use one of: {}.", number::shorten(text), options.join(", ")))
}

fn frequency(text: &str) -> Result<u32, String> {
    let key = text.trim().to_lowercase().replace(['-', ' ', '_'], "");
    let text = match key.as_str() {
        "annual" | "annually" | "yearly" => "1",
        "semiannual" | "semiannually" | "halfyearly" => "2",
        "quarterly" => "4",
        "monthly" => "12",
        "0" => return Err("coupons_per_year: 0 is not possible. For a zero-coupon bond set coupon_rate to 0; coupons_per_year then only says how often the yield is compounded.".into()),
        _ => text,
    };
    Ok(choice("coupons_per_year", text, &FREQUENCIES, "2")?.parse().unwrap_or(2))
}

fn face(text: &str, notes: &mut Vec<String>) -> Result<(f64, Option<String>, bool), String> {
    let Some(n) = read("face_amount", text, Kind::Face, notes)? else { return Ok((DEFAULT_FACE, None, false)) };
    if !(MIN_FACE..MAX_FACE).contains(&n.value) {
        return Err(format!("face_amount must be at least 1 and below 10^12, such as 1000, not {}.", number::shorten(text)));
    }
    Ok((n.value, n.currency, true))
}

fn redemption(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let Some(n) = read("redemption", text, Kind::Per100, notes)? else { return Ok(100.0) };
    if !(REDEMPTION_RANGE.0..=REDEMPTION_RANGE.1).contains(&n.value) {
        return Err(format!("redemption: {} is not possible. It is the amount paid back per 100 of face value, from 10 to 200: 100 if the face amount itself is paid back, also for a face amount of 1000.", number::shorten(text)));
    }
    Ok(n.value)
}

fn coupon(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let Some(v) = number::rate("coupon_rate", text, notes)? else {
        return Err("coupon_rate: this is missing. Write the yearly coupon in percent, such as 5.75, or 0 for a zero-coupon bond.".into());
    };
    if !(0.0..=MAX_COUPON).contains(&v) {
        return Err(format!("coupon_rate must be from 0% to 100% per year, not {}.", number::shorten(text)));
    }
    Ok(v)
}

fn given_yield(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let (low, high) = YIELD_RANGE;
    let y = number::rate("yield_rate", text, notes)?.unwrap_or_default();
    if !(low..=high).contains(&y) {
        return Err(format!("yield_rate must be from {low}% to {high}% per year, not {}.", number::shorten(text)));
    }
    Ok(y)
}

/// The price field as it was entered: per 100, and whether accrued interest is in it.
struct Quote {
    per_100: f64,
    dirty: bool,
    reading: String,
}

fn quote(input: &Input, (face, face_currency, face_given): (f64, Option<&String>, bool), notes: &mut Vec<String>) -> Result<Quote, String> {
    let price_type = choice("price_type", input.price_type, &PRICE_TYPES, "clean_per_100")?;
    let is_amount = price_type.ends_with("amount");
    let dirty = price_type.starts_with("dirty");
    let shown = number::shorten(input.price);
    let Some(n) = read("price", input.price, if is_amount { Kind::Amount } else { Kind::Per100 }, notes)? else {
        return Err("price: this is missing, and there is no yield_rate. Give yield_rate to get the price, such as 6.5, or price to get the yield, such as 94.63.".into());
    };
    if n.value <= 0.0 {
        return Err(format!("price must be above 0, not {shown}."));
    }
    if let (Some(a), Some(b)) = (&n.currency, face_currency) {
        if !number::same_currency(a, b) {
            return Err(format!("price is in {a}, but face_amount is in {b}. Write both in the same currency."));
        }
    }
    let kind = if dirty { "dirty price, with accrued interest" } else { "clean price, without accrued interest" };
    if is_amount && !face_given {
        return Err(format!("face_amount: this is missing. A price as an amount of money needs the face amount it is for, such as 1000. If {shown} is per 100 of face value, set price_type to {}.", if dirty { "dirty_per_100" } else { "clean_per_100" }));
    }
    let per_100 = if is_amount { n.value / face * 100.0 } else { n.value };
    if per_100 > MAX_PRICE {
        return Err(if is_amount {
            format!("price: {shown} is {} per 100 of face value, for a face amount of {}. More than {MAX_PRICE} is not possible. Check price and face_amount.", short(per_100, 4), short(face, 2))
        } else {
            format!("price: {shown} per 100 of face value is not possible; the most is {MAX_PRICE}. If it is an amount of money for the whole bond, set price_type to clean_amount (or dirty_amount) and face_amount to its face value. Otherwise write it per 100: 946.34 for a bond of 1000 is 94.634.")
        });
    }
    if is_amount {
        if per_100 < 20.0 {
            notes.push(format!("price: {shown} is only {} per 100 of face value. If it is already a price per 100, set price_type to {}.", short(per_100, 4), if dirty { "dirty_per_100" } else { "clean_per_100" }));
        }
    } else if per_100 <= 2.0 {
        notes.push(format!("price: {shown} was read as {} per 100 of face value, about {}% of it. If you mean {} per 1 of face value, write {}.", short(per_100, 6), short(per_100, 2), short(per_100, 6), short(per_100 * 100.0, 4)));
    }
    let reading = if is_amount {
        format!("The price you entered was read as an amount of money for the whole face amount of {} ({kind}): {} per 100.", fixed(face, 2), short(per_100, 6))
    } else {
        format!("The price you entered was read per 100 of face value ({kind}).")
    };
    Ok(Quote { per_100, dirty, reading })
}

pub fn calculate(input: &Input) -> Result<Valuation, String> {
    let mut notes = Vec::new();
    let coupon_rate = coupon(input.coupon_rate, &mut notes)?;
    let frequency = frequency(input.coupons_per_year)?;
    let f = f64::from(frequency);
    let (face_amount, currency, face_given) = face(input.face_amount, &mut notes)?;
    let redemption = redemption(input.redemption, &mut notes)?;
    let terms = Terms::read(input.maturity, input.settlement, input.day_count, frequency, &mut notes)?;
    let bond = Bond { coupon: coupon_rate / f, redemption, frequency: f, payments: terms.payments, to_next: terms.to_next, passed: terms.passed };

    let yield_text = number::trimmed("yield_rate", input.yield_rate)?;
    let solve = matches!(yield_text.to_lowercase().as_str(), "" | "solve" | "find" | "?" | "unknown");
    let find_yield = solve || !number::trimmed("price", input.price)?.is_empty();
    let (low, high) = YIELD_RANGE;
    let accrued = bond.accrued();
    // Coupons of 0 are not payments.
    let paid = if coupon_rate == 0.0 { 1 } else { bond.payments };
    let (y, clean_price, dirty, quoted) = if find_yield {
        let q = quote(input, (face_amount, currency.as_ref(), face_given), &mut notes)?;
        let (clean_price, dirty) = if q.dirty { (q.per_100 - accrued, q.per_100) } else { (q.per_100, q.per_100 + accrued) };
        if clean_price <= 0.0 {
            return Err(format!("price: a dirty price of {} per 100 is not more than the accrued interest of {} in it. Check the price, or set price_type to a clean price.", short(dirty, 6), short(accrued, 6)));
        }
        let Some(y) = bond.solve(dirty, (low / 100.0, high / 100.0)) else {
            return Err(format!(
                "No yield from {low}% to {high}% gives this price. {} per 100 with accrued interest is paid, and {} per 100 comes back in {}. Check price, price_type and the dates; close to maturity a small difference in price is a very large yearly yield.",
                short(dirty, 6), short(bond.coupon * f64::from(bond.payments) + redemption, 6), if paid == 1 { "1 payment".to_string() } else { format!("{paid} payments") }
            ));
        };
        if !solve {
            let given = given_yield(input.yield_rate, &mut notes)?;
            notes.push(format!("yield_rate and price were both given. The price was used, and the yield follows from it. At your yield of {}% the clean price would be {} per 100.", short(given, 6), short(bond.dirty(given / 100.0) - accrued, 6)));
        }
        (y * 100.0, clean_price, dirty, Some(q))
    } else {
        let y = given_yield(input.yield_rate, &mut notes)?;
        if !input.price_type.trim().is_empty() {
            choice("price_type", input.price_type, &PRICE_TYPES, "")?;
        }
        let dirty = bond.dirty(y / 100.0);
        if dirty > MAX_RESULT {
            return Err(format!("yield_rate: at {}% this bond would cost more than 10^9 per 100 of face value. Check the yield and the maturity.", short(y, 6)));
        }
        (y, dirty - accrued, dirty, None)
    };
    let fraction = y / 100.0;
    let risk = bond.risk(fraction);
    let basis_point_value = risk.sensitivity * dirty * 1e-4;
    let solved_for = if find_yield { "yield" } else { "price" };

    if bond.is_simple() {
        notes.push(format!(
            "Only one payment is left. As in Excel, simple interest is used for it: dirty price = payment / (1 + {} × y / {frequency}).{}",
            short(bond.to_next, 6),
            if y == 0.0 || bond.to_next == 1.0 { String::new() } else { format!(" LibreOffice compounds here too, so its price differs slightly. The modified duration is that of Excel's MDURATION; the sensitivity of this price itself is {} years, and the convexity and the value of 1 basis point are based on it.", short(risk.sensitivity, 6)) }
        ));
    }
    notes.extend(terms.day_notes(coupon_rate > 0.0, |to_next, passed| {
        let other = Bond { to_next, passed, ..bond };
        let interest = other.accrued();
        let result = match &quoted {
            None => format!("the clean price would be {} per 100", short(other.dirty(fraction) - interest, 6)),
            Some(q) => match other.solve(if q.dirty { q.per_100 } else { q.per_100 + interest }, (low / 100.0, high / 100.0)) {
                _ if to_next <= 0.0 => "no yield could be calculated".into(),
                Some(y) => format!("the yield would be {}%", short(y * 100.0, 6)),
                None => format!("no yield from {low}% to {high}% would give this price"),
            },
        };
        if interest == accrued { result } else { format!("the accrued interest would be {} and {result}", short(interest, 6)) }
    }));
    if clean_price <= 0.0 {
        notes.push("The clean price is not above 0: at this yield the bond is worth less than its accrued interest.".into());
    }
    if coupon_rate == 0.0 {
        notes.push(format!("This is a zero-coupon bond. Its yield is compounded {} here; coupons_per_year changes that.{}", terms::times(frequency), if bond.is_simple() { String::new() } else { format!(" Its one payment is {} compounding periods away ({} when the current one is counted in full), so compound interest is used, not the simple interest of a last coupon period.{}", short(bond.periods(bond.payments), 6), bond.payments, if terms.dates.is_some() { " The coupon dates only mark these periods." } else { "" }) }));
    }
    if redemption != 100.0 {
        notes.push("The durations use your redemption amount. Excel's DURATION and MDURATION have no such input and always use 100.".into());
    }
    notes.dedup();

    let amount = |per_100: f64| clean(per_100 / 100.0 * face_amount, 8);
    let cash_flows = (bond.payments - paid + 1..=bond.payments)
        .map(|k| CashFlow {
            date: terms.date_of(k).map(|d| d.to_string()),
            years: clean(bond.periods(k) / f, 10),
            payment: amount(bond.amount(k)),
            present_value: amount(bond.amount(k) * bond.discount(k, fraction)),
        })
        .collect();
    let mut v = Valuation {
        summary: String::new(),
        solved_for,
        clean_price: clean(clean_price, 12),
        accrued_interest: clean(accrued, 12),
        dirty_price: clean(dirty, 12),
        yield_to_maturity_percent: clean(y, 10),
        effective_annual_yield_percent: clean((f * (fraction / f).ln_1p()).exp_m1() * 100.0, 10),
        current_yield_percent: if clean_price > 0.0 { clean(coupon_rate / clean_price * 100.0, 10) } else { 0.0 },
        macaulay_duration_years: clean(risk.macaulay, 12),
        modified_duration_years: clean(risk.modified, 12),
        convexity_years_squared: clean(risk.convexity, 10),
        basis_point_value: clean(basis_point_value, 12),
        amounts: Amounts {
            face_amount,
            clean_price: amount(clean_price),
            accrued_interest: amount(accrued),
            dirty_price: amount(dirty),
            coupon_payment: amount(bond.coupon),
            redemption: amount(redemption),
            basis_point_value: amount(basis_point_value),
        },
        coupon_rate_percent: coupon_rate,
        redemption,
        coupons_per_year: frequency,
        settlement: terms.dates.map(|d| d.settlement.to_string()),
        maturity: terms.dates.map(|d| d.maturity.to_string()),
        previous_coupon_date: terms.dates.map(|d| d.previous.to_string()),
        next_coupon_date: terms.dates.map(|d| d.next.to_string()),
        days: terms.dates.zip(terms.left).map(|(d, left)| Days {
            accrued: d.accrued,
            in_coupon_period: terms.period,
            to_next_coupon: clean(left.counted, 6),
            to_next_coupon_in_price: clean(if left.fallback { left.counted } else { left.rest }, 6),
        }),
        payments_left: paid,
        coupon_periods_left: bond.payments,
        years_to_maturity: clean(bond.periods(bond.payments) / f, 10),
        conventions: terms.conventions(quoted.map(|q| q.reading)),
        notes,
        cash_flows,
        report: String::new(),
    };
    v.summary = report::summary(&v);
    v.report = report::text(&v);
    Ok(v)
}
