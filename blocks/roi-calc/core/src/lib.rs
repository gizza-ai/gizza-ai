//! Return on investment, and the yearly rate it stands for.
mod parse;
#[cfg(test)]
mod tests;

use parse::{Context, Currency};
pub use parse::{MAX_CHARS, MAX_DECIMALS, MAX_INT_DIGITS};
use serde::Serialize;

/// As in Excel's XIRR.
pub const DAYS_PER_YEAR: f64 = 365.0;
pub const MIN_YEARS: f64 = 1.0 / DAYS_PER_YEAR;
pub const MAX_YEARS: f64 = 200.0;
/// In days, between a period and dates that are both given. Months differ in length.
const MAX_DIFFERENCE: f64 = 3.0;
/// An annualized ROI above this, in percent, is not shown.
pub const MAX_ANNUALIZED: f64 = 1e6;

/// All fields as text; an empty one is not filled in.
#[derive(Default)]
pub struct Input<'a> {
    pub cost: &'a str,
    pub returned: &'a str,
    /// total (default) or profit.
    pub returned_is: &'a str,
    pub period: &'a str,
    pub period_unit: &'a str,
    pub start_date: &'a str,
    pub end_date: &'a str,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Roi {
    pub summary: String,
    pub roi_percent: f64,
    /// Compounded. None without a holding period, or if there is no such rate.
    pub annualized_roi_percent: Option<f64>,
    /// ROI divided by the years.
    pub simple_annual_roi_percent: Option<f64>,
    pub profit: f64,
    pub cost: f64,
    pub total_returned: f64,
    /// total_returned divided by cost.
    pub multiple: f64,
    /// Sign or code as written; None if there was none.
    pub currency: Option<String>,
    pub holding_years: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holding_days: Option<i64>,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Roi {
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// To 12 significant digits, to drop floating-point noise.
fn twelve(v: f64) -> f64 {
    format!("{v:.11e}").parse().unwrap_or(v)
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

/// Two decimals, or more for very small values and for a loss that is not quite -100%.
fn two(v: f64) -> String {
    let size = v.abs();
    if size >= 1e9 {
        // Two more digits would only be floating-point noise.
        return format!("{}{}", if v < 0.0 { "-" } else { "" }, commas(&size.round().to_string()));
    }
    let left = if v < 0.0 && v > -100.0 { size.min(100.0 + v) } else { size };
    let decimals = if left > 0.0 && left < 0.01 { (-left.log10()).ceil() as usize + 1 } else { 2 };
    let step = 10_f64.powi(decimals as i32);
    // The factor lifts results such as 1.005, which floating point stores just below.
    let digits = commas(&format!("{:.decimals$}", (size * step * (1.0 + 2e-15)).round() / step));
    format!("{}{digits}", if v < 0.0 { "-" } else { "" })
}

/// Amounts are whole numbers of 10^-8, so that adding them is exact.
const UNIT: i128 = 10_i128.pow(MAX_DECIMALS as u32);

fn decimal(units: i128) -> String {
    let size = units.unsigned_abs();
    let unit = UNIT.unsigned_abs();
    format!("{}{}.{:0MAX_DECIMALS$}", if units < 0 { "-" } else { "" }, size / unit, size % unit)
}

fn number(units: i128) -> f64 {
    decimal(units).parse().unwrap_or(units as f64 / UNIT as f64)
}

fn ratio(a: i128, b: i128) -> f64 {
    a as f64 / b as f64
}

struct Money {
    currency: Option<Currency>,
    decimals: usize,
}

impl Money {
    /// No decimals if all amounts are whole, otherwise enough to show each one exactly.
    fn new(currency: Option<Currency>, amounts: [i128; 3]) -> Self {
        let needed = amounts.iter().map(|a| decimal(*a).trim_end_matches('0').split_once('.').map_or(0, |(_, f)| f.len())).max().unwrap_or(0);
        let usual = currency.as_ref().map_or(2, |c| c.decimals);
        Money { currency, decimals: if needed == 0 { 0 } else { needed.max(usual) } }
    }

    /// Without the sign.
    fn size(&self, units: i128) -> String {
        let text = decimal(units.abs());
        let point = text.len() - MAX_DECIMALS - 1;
        let end = if self.decimals == 0 { point } else { point + 1 + self.decimals };
        let digits = commas(&text[..end]);
        match &self.currency {
            None => digits,
            Some(c) => {
                let gap = if c.gap { " " } else { "" };
                if c.before { format!("{}{gap}{digits}", c.unit) } else { format!("{digits}{gap}{}", c.unit) }
            }
        }
    }

    fn show(&self, units: i128) -> String {
        format!("{}{}", if units < 0 { "-" } else { "" }, self.size(units))
    }
}

pub fn calculate(input: &Input) -> Result<Roi, String> {
    let mut context = Context::default();
    let cost = parse::amount("cost", input.cost, false, &mut context)?.ok_or("cost is missing. Enter the total amount you invested, such as 10000.")?;
    let is_profit = match input.returned_is.trim().to_ascii_lowercase().as_str() {
        "" | "total" => false,
        "profit" => true,
        _ => return Err("returned_is must be total (everything you got back, including the amount you invested) or profit (only the gain or loss).".into()),
    };
    let returned = parse::amount("returned", input.returned, is_profit, &mut context)?
        .ok_or("returned is missing. Enter everything you got back, including the amount you invested, such as 12500; or set returned_is to profit and enter only the gain or loss.")?;
    let Context { currency, mut notes } = context;
    if cost == 0 {
        return Err("cost is 0. ROI is a percentage of the cost, so it only exists for a cost above 0.".into());
    }
    let (total, profit) = if is_profit { (cost + returned, returned) } else { (returned, returned - cost) };
    let length = parse::period(input.period, input.period_unit, &mut notes)?;
    let mut date_notes = Vec::new();
    let between = parse::dates(input.start_date, input.end_date, &mut date_notes)?;
    let held = match (length, between) {
        (Some(p), Some(d)) => {
            let days = d.days.unwrap_or(0) as f64;
            // A period in days was turned into years of 365 days, calendar years are longer.
            if [DAYS_PER_YEAR, 365.2425].iter().all(|year| (days - p.years * year).abs() > MAX_DIFFERENCE) {
                return Err(format!("period is {}, but the dates are {} days apart. Clear one of them.", p.text, days));
            }
            notes.push(format!("period and the dates agree, so {} was used.", p.text));
            Some(p)
        }
        (a, b) => {
            notes.append(&mut date_notes);
            a.or(b)
        }
    };

    let money = Money::new(currency, [cost, total, profit]);
    let gain = ratio(profit, cost);
    let roi = twelve(gain * 100.0);
    let multiple = twelve(ratio(total, cost));

    if !is_profit && profit < 0 {
        notes.push(format!("This is a loss, because the total returned is lower than the cost. If {} is only your profit, set returned_is to profit.", money.show(total)));
    }
    if is_profit && profit > cost {
        notes.push(format!("The profit is higher than the cost. If {} is everything you got back, including the cost, set returned_is to total.", money.show(profit)));
    }

    let mut annualized = None;
    // What to say if there is no annualized ROI.
    let mut reason = "enter a holding period to see it";
    if let Some(h) = &held {
        // Each form is the exact one where the other loses digits.
        let log = if gain < -0.5 { ratio(total, cost).ln() } else { gain.ln_1p() };
        let rate = twelve((log / h.years).exp_m1() * 100.0);
        if total == 0 {
            annualized = Some(-100.0);
        } else if total < 0 {
            reason = "does not exist, because you lost more than you invested";
            notes.push("You lost more than you invested. No yearly rate of growth leads below 0, so there is no annualized ROI.".into());
        } else if rate > MAX_ANNUALIZED {
            reason = "not shown, above 1,000,000% per year";
            notes.push("The annualized ROI is above 1,000,000% per year, which says nothing useful. The return is very large for this holding period.".into());
        } else {
            annualized = Some(rate);
        }
        if h.years < 1.0 && annualized.is_some() {
            notes.push("You held this for less than a year. The yearly figures assume that the same return goes on for a full year; you have not earned that.".into());
        }
    }
    let simple = held.as_ref().map(|h| twelve(gain * 100.0 / h.years));

    let result = match profit {
        0 => "you broke even".to_string(),
        p if p > 0 => format!("a profit of {}", money.size(p)),
        p => format!("a loss of {}", money.size(p)),
    };
    let mut summary = format!("ROI is {}%: {result} on a cost of {}.", two(roi), money.show(cost));
    if let Some(h) = &held {
        summary += &match annualized {
            Some(a) => format!(" Annualized (compounded) that is {}% per year over {}.", two(a), h.text),
            None => format!(" The annualized ROI {}.", reason.replace("not shown", "is not shown")),
        };
    }

    let mut report = format!("ROI: {}%\nAnnualized ROI: ", two(roi));
    report += &match annualized {
        Some(a) => format!("{}% per year", two(a)),
        None => reason.to_string(),
    };
    report += &format!(
        "\n\n- {}: {}\n- Cost: {}\n- Total returned: {} ({}x the cost)",
        if profit < 0 { "Loss" } else { "Profit" },
        money.size(profit),
        money.show(cost),
        money.show(total),
        two(multiple)
    );
    if let (Some(h), Some(s)) = (&held, simple) {
        report += &format!("\n- Held for: {}\n- Simple average: {}% per year (ROI ÷ years, without compounding)", h.text, two(s));
    }
    if !notes.is_empty() {
        report += "\n\nNotes";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(Roi {
        summary,
        roi_percent: roi,
        annualized_roi_percent: annualized,
        simple_annual_roi_percent: simple,
        profit: number(profit),
        cost: number(cost),
        total_returned: number(total),
        multiple,
        currency: money.currency.map(|c| c.unit),
        holding_years: held.as_ref().map(|h| twelve(h.years)),
        holding_days: held.as_ref().and_then(|h| h.days),
        notes,
        report,
    })
}
