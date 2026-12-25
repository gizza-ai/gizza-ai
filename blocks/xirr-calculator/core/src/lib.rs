//! Money-weighted yearly return (XIRR) of dated cash flows.
mod parse;
mod solve;
#[cfg(test)]
mod tests;

use parse::{Currency, Date};
pub use parse::{MAX_CHARS, MAX_DECIMALS, MAX_FLOWS, MAX_INT_DIGITS, YEARS};
use serde::Serialize;
pub use solve::{HIGHEST, LOWEST};
use std::collections::BTreeMap;

/// As in Excel's XIRR, also in leap years.
pub const DAYS_PER_YEAR: f64 = 365.0;
/// With several rates, the one closest to this is the main result.
const USUAL: f64 = 0.1;
/// Rates listed in a text.
const LISTED: usize = 10;

#[derive(Debug, PartialEq, Serialize)]
pub struct Xirr {
    pub summary: String,
    /// None if no rate was found.
    pub xirr_percent: Option<f64>,
    /// Every rate that fits, ascending.
    pub rates_percent: Vec<f64>,
    /// xirr_percent over the whole time instead of per year.
    pub period_return_percent: Option<f64>,
    pub paid_in: f64,
    pub received: f64,
    pub net: f64,
    /// Sign or code as written; None if there was none.
    pub currency: Option<String>,
    pub first_date: String,
    pub last_date: String,
    pub days: i64,
    /// Lines read, with zeros.
    pub cash_flows: usize,
    pub sign_changes: usize,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Xirr {
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// To 10 significant digits, counted from 0% or from -100%, whichever is closer. The rest can
/// be floating-point noise.
fn rounded(v: f64) -> f64 {
    let left = distance(v);
    if left < 1e-10 {
        return if v < -50.0 { v } else { 0.0 };
    }
    if left >= 1e9 {
        return v.round();
    }
    let decimals = (9.0 - left.log10().floor()).min(14.0) as usize;
    format!("{v:.decimals$}").parse().unwrap_or(v)
}

/// From 0% or from -100%, whichever is closer.
fn distance(v: f64) -> f64 {
    if v < 0.0 { v.abs().min(100.0 + v) } else { v }
}

fn commas(digits: &str) -> String {
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let mut text = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(c);
    }
    if fraction.is_empty() { text } else { format!("{text}.{fraction}") }
}

/// Two decimals, or more for a rate that is not quite 0% or -100%.
fn percent(v: f64) -> String {
    let left = distance(v);
    let decimals = if left > 0.0 && left < 0.01 { (-left.log10()).ceil() as usize + 1 } else { 2 };
    let sign = if v < 0.0 { "-" } else { "" };
    format!("{sign}{}%", commas(&format!("{:.decimals$}", v.abs())))
}

const UNIT: i128 = 10_i128.pow(MAX_DECIMALS as u32);

fn decimal(units: i128) -> String {
    let (size, unit) = (units.unsigned_abs(), UNIT.unsigned_abs());
    format!("{}{}.{:0MAX_DECIMALS$}", if units < 0 { "-" } else { "" }, size / unit, size % unit)
}

fn number(units: i128) -> f64 {
    decimal(units).parse().unwrap_or(units as f64 / UNIT as f64)
}

/// Without the minus sign. Whole amounts without decimals, others with two, or all if below 1.
fn money(units: i128, currency: Option<&Currency>) -> String {
    let size = units.abs();
    let digits = if size % UNIT == 0 {
        (size / UNIT).to_string()
    } else if size >= UNIT {
        let cents = (size + UNIT / 200) / (UNIT / 100);
        format!("{}.{:02}", cents / 100, cents % 100)
    } else {
        decimal(size).trim_end_matches('0').to_string()
    };
    let digits = commas(&digits);
    match currency {
        None => digits,
        Some(c) => {
            let gap = if c.gap { " " } else { "" };
            if c.before { format!("{}{gap}{digits}", c.unit) } else { format!("{digits}{gap}{}", c.unit) }
        }
    }
}

fn plural(n: i64, one: &str) -> String {
    format!("{} {one}{}", commas(&n.to_string()), if n == 1 { "" } else { "s" })
}

pub fn calculate(cash_flows: &str, date_format: &str) -> Result<Xirr, String> {
    let parse::Flows { flows, currency, mut notes } = parse::flows(cash_flows, date_format)?;
    let mut dated: BTreeMap<i64, (Date, i128)> = BTreeMap::new();
    let (mut paid, mut received) = (0, 0);
    for f in &flows {
        dated.entry(f.date.number()).or_insert((f.date, 0)).1 += f.units;
        *(if f.units < 0 { &mut paid } else { &mut received }) += f.units;
    }
    if flows.len() == 1 {
        return Err("There is only one cash flow. Add at least one more, such as the value of the investment today: 2025-01-31, 1100.".into());
    }
    if paid == 0 && received == 0 {
        return Err("All amounts are 0. Enter money you paid in with a minus, such as -1000, and money you received without one.".into());
    }
    if paid == 0 {
        return Err("All amounts are positive or 0, so there is no rate. Put a minus in front of the money you paid in, such as -1000.".into());
    }
    if received == 0 {
        return Err("All amounts are negative or 0, so there is no rate. Add what you received as positive amounts. If you still hold the investment, add its value today, such as 2025-01-31, 1100. If it is worth nothing and you received nothing, the return is -100%.".into());
    }
    if dated.len() == 1 {
        return Err("All cash flows are on the same date. A yearly rate needs at least two dates.".into());
    }
    // Amounts on the same day count together.
    let flowing: Vec<(i64, Date, i128)> = dated.into_iter().filter(|(_, (_, units))| *units != 0).map(|(n, (d, units))| (n, d, units)).collect();
    let amounts: Vec<f64> = flowing.iter().map(|f| f.2 as f64).collect();
    let sign_changes = solve::sign_changes(&amounts);
    if sign_changes == 0 {
        return Err("After adding up the amounts of each day, all of them have the same sign or are 0, so there is no rate. Check the signs and the dates: minus for money you paid in, no sign for money you received.".into());
    }
    let ((start, first_date, first), (end, last_date, _)) = (flowing[0], flowing[flowing.len() - 1]);
    let days = end - start;
    let years: Vec<f64> = flowing.iter().map(|f| (f.0 - start) as f64 / DAYS_PER_YEAR).collect();
    let solve::Solutions { logs, below, above } = solve::solve(&years, &amounts);

    let rate = |log: f64| rounded(log.exp_m1() * 100.0);
    let mut rates: Vec<f64> = logs.iter().map(|log| rate(*log)).collect();
    rates.dedup();
    let from_usual = |log: &f64| (log.exp_m1() - USUAL).abs();
    let main = logs.iter().copied().min_by(|a, b| from_usual(a).total_cmp(&from_usual(b)));
    let xirr = main.map(rate);
    let period = main.map(|log| rate(log * days as f64 / DAYS_PER_YEAR)).filter(|p| *p <= HIGHEST * 100.0);

    let (lowest, highest) = ("-99.9999999%", "1,000,000,000%");
    let headline = match xirr {
        Some(x) if rates.len() == 1 => format!("XIRR: {} per year", percent(x)),
        Some(x) => format!("XIRR: {} per year, but {} different rates fit", percent(x), rates.len()),
        None if above => format!("XIRR: above {highest} per year, not shown"),
        None if below => format!("XIRR: below {lowest} per year, nearly everything was lost"),
        None => "XIRR: no rate exists for these cash flows".to_string(),
    };
    let mut important = Vec::new();
    if rates.len() > 1 {
        let mut list = rates.iter().take(LISTED).map(|r| percent(*r)).collect::<Vec<_>>().join(", ");
        if rates.len() > LISTED {
            list += ", …";
        }
        important.push(format!(
            "Several rates bring these cash flows to zero: {list}. The amounts change between minus and plus {sign_changes} times, which makes this possible. The one closest to 10% is shown as the XIRR, because spreadsheets start their search there, but none of them is a reliable measure of the return. Excel may show another one."
        ));
    }
    if xirr.is_none() && !above && !below {
        important.push(format!("The amounts change between minus and plus {sign_changes} times, and no yearly rate brings them to zero. Excel gives #NUM! when it finds no rate. Check the signs and the dates; otherwise compare the net amount instead."));
    }
    if xirr.is_none() && above {
        important.push("The gain is very large for the short time between the dates. Check the dates.".into());
    }
    if xirr.is_some() && (above || below) {
        important.push(format!(
            "At least one more rate fits, {}. It has no practical meaning.",
            match (below, above) {
                (true, true) => format!("below {lowest} and above {highest}"),
                (true, false) => format!("below {lowest}"),
                _ => format!("above {highest}"),
            }
        ));
    }
    if first > 0 {
        important.push("The first cash flow is money received, so this was read as a loan, and the rate is what it costs you. If plus means money paid in in your list, the rate is the same, but paid in and received are swapped.".into());
    }
    if let (true, Some(p)) = (days < 365, period) {
        important.push(format!("The cash flows cover less than a year. The yearly rate assumes that the same return goes on for a full year; over the {} from the first to the last one it is {}.", plural(days, "day"), percent(p)));
    }
    notes.splice(0..0, important);

    let net = paid + received;
    let unit = currency.as_ref();
    let result = match net {
        0 => "no gain or loss".to_string(),
        n if n > 0 => format!("a net gain of {}", money(n, unit)),
        n => format!("a net loss of {}", money(n, unit)),
    };
    let span = format!("{first_date} to {last_date} ({})", plural(days, "day"));
    let summary = format!("{headline}. Paid in {}, received {}: {result}, from {span}.", money(paid, unit), money(received, unit));
    let mut report = headline;
    if let Some(p) = period {
        report += &format!("\nAt that rate over the whole time: {}", percent(p));
    }
    report += &format!(
        "\n\n- Paid in: {}\n- Received: {}\n- {}: {}\n- Time: {span}\n- Cash flows: {}",
        money(paid, unit),
        money(received, unit),
        if net < 0 { "Net loss" } else { "Net gain" },
        money(net, unit),
        commas(&flows.len().to_string())
    );
    if !notes.is_empty() {
        report += "\n\nNotes";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(Xirr {
        summary,
        xirr_percent: xirr,
        rates_percent: rates,
        period_return_percent: period,
        paid_in: number(-paid),
        received: number(received),
        net: number(net),
        currency: currency.map(|c| c.unit),
        first_date: first_date.to_string(),
        last_date: last_date.to_string(),
        days,
        cash_flows: flows.len(),
        sign_changes,
        notes,
        report,
    })
}
