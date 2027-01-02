//! Dollar-cost averaging. Two independent parts: a projection of regular purchases at an
//! assumed constant return, and the shares and average cost at prices the user pastes. Both
//! are compared with investing the same total at once.
mod parse;
#[cfg(test)]
mod tests;

use parse::{percent, Context, Currency, Unit};
pub use parse::{MAX_CHARS, MAX_DECIMALS, MAX_INT_DIGITS, MAX_LIST_CHARS, MAX_PRICES, MAX_PRICE_DECIMALS};
use serde::Serialize;

pub const MAX_YEARS: f64 = 100.0;
/// Weekly for 100 years.
pub const MAX_PURCHASES: f64 = 5200.0;
/// In percent.
pub const RETURN_RANGE: (f64, f64) = (-99.0, 1000.0);
pub const CASH_RANGE: (f64, f64) = (0.0, 100.0);
/// Totals above this are refused: f64 could no longer show the cents.
pub const MAX_VALUE: f64 = 1e12;
/// Longer price lists get no table.
pub const MAX_ROWS: usize = 100;

pub const FREQUENCIES: [&str; 5] = ["weekly", "every_two_weeks", "monthly", "quarterly", "annually"];
/// Purchases per year, and the name of the period.
const PERIODS: [(u32, &str); 5] = [(52, "week"), (26, "two weeks"), (12, "month"), (4, "quarter"), (1, "year")];

/// Used, with a note, if there are no prices.
pub const DEFAULT_YEARS: f64 = 10.0;
pub const DEFAULT_RETURN: f64 = 7.0;

/// All fields as text. Only amount is required. With prices there is a projection only if
/// duration and annual_return are set.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub amount: &'a str,
    pub amount_is: &'a str,
    pub frequency: &'a str,
    pub duration: &'a str,
    pub duration_unit: &'a str,
    pub annual_return: &'a str,
    pub return_type: &'a str,
    pub timing: &'a str,
    pub cash_return: &'a str,
    pub prices: &'a str,
    pub current_price: &'a str,
    pub show_table: &'a str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct YearRow {
    /// Years since the start.
    pub year: f64,
    pub invested: f64,
    pub regular_value: f64,
    /// The part of the total that is still waiting, with interest.
    pub not_yet_invested: f64,
    pub lump_sum_value: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Projection {
    pub amount_per_purchase: f64,
    pub purchases: u32,
    pub years: f64,
    pub total_invested: f64,
    pub regular_value: f64,
    pub regular_gain: f64,
    pub regular_gain_percent: f64,
    pub lump_sum_value: f64,
    pub lump_sum_gain: f64,
    pub lump_sum_gain_percent: f64,
    /// Lump sum minus regular investing.
    pub lump_sum_advantage: f64,
    pub return_per_period_percent: f64,
    pub effective_annual_return_percent: f64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub by_year: Vec<YearRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PriceRow {
    pub purchase: usize,
    pub price: f64,
    pub shares: f64,
    pub total_shares: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AtPrices {
    pub amount_per_purchase: f64,
    pub purchases: usize,
    pub total_invested: f64,
    pub shares: f64,
    /// Total ÷ shares: the harmonic mean of the prices.
    pub average_cost: f64,
    /// The arithmetic mean.
    pub average_price: f64,
    pub valued_at_price: f64,
    pub regular_value: f64,
    pub regular_gain: f64,
    pub regular_gain_percent: f64,
    /// Everything at the first price.
    pub lump_sum_shares: f64,
    pub lump_sum_value: f64,
    pub lump_sum_gain: f64,
    pub lump_sum_gain_percent: f64,
    pub lump_sum_advantage: f64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub by_purchase: Vec<PriceRow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projection: Option<Projection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_prices: Option<AtPrices>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    pub assumptions: Vec<String>,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Plan {
    /// The result as text for the page.
    pub fn report(&self) -> &str {
        &self.report
    }
}

fn round(v: f64, decimals: i32) -> f64 {
    let step = 10_f64.powi(decimals);
    let r = (v * step).round() / step;
    if r == 0.0 { 0.0 } else { r }
}

/// Decimals that show a price or number of shares: 4, or 6 significant digits below 1.
fn fine_decimals(v: f64) -> usize {
    let v = v.abs();
    if v >= 1.0 || v == 0.0 { 4 } else { (5 - v.log10().floor() as i32).clamp(4, 24) as usize }
}

/// For the JSON result: 12 significant digits, without floating-point noise.
fn significant(v: f64) -> f64 {
    format!("{v:.11e}").parse().unwrap_or(v)
}

/// 1234567.5 as "1,234,567.50", with at least `min` and at most `max` decimals.
fn grouped(v: f64, min: usize, max: usize) -> String {
    let digits = format!("{:.max$}", v.abs());
    let (whole, fraction) = digits.split_once('.').unwrap_or((&digits, ""));
    let mut text = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(c);
    }
    let kept = fraction.trim_end_matches('0').len().max(min.min(fraction.len()));
    if kept > 0 {
        text += &format!(".{}", &fraction[..kept]);
    }
    let zero = text.bytes().all(|b| matches!(b, b'0' | b'.'));
    if v < 0.0 && !zero { format!("-{text}") } else { text }
}

fn count(v: f64) -> String {
    grouped(v, 0, fine_decimals(v))
}

struct Money {
    currency: Option<Currency>,
    decimals: usize,
}

impl Money {
    fn round(&self, v: f64) -> f64 {
        round(v, self.decimals as i32)
    }

    fn unit(&self, digits: String) -> String {
        let Some(c) = &self.currency else { return digits };
        let (sign, digits) = match digits.strip_prefix('-') {
            Some(d) => ("-", d),
            None => ("", digits.as_str()),
        };
        let gap = if c.gap { " " } else { "" };
        if c.before { format!("{sign}{}{gap}{digits}", c.unit) } else { format!("{sign}{digits}{gap}{}", c.unit) }
    }

    /// Whole amounts without ".00".
    fn show(&self, v: f64) -> String {
        let v = self.round(v);
        self.unit(grouped(v, if v.fract() == 0.0 { 0 } else { self.decimals }, self.decimals))
    }

    /// For columns: all with the same decimals.
    fn cell(&self, v: f64, decimals: usize) -> String {
        self.unit(grouped(v, decimals, decimals))
    }

    fn price(&self, v: f64) -> String {
        self.unit(grouped(v, if v.fract() == 0.0 { 0 } else { self.decimals.min(2) }, fine_decimals(v)))
    }
}

fn choice(field: &str, text: &str, options: &[&str], default: usize) -> Result<usize, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(default);
    }
    options.iter().position(|o| o.eq_ignore_ascii_case(text)).ok_or_else(|| {
        let list = options.join(", ");
        if field == "frequency" && matches!(text.to_lowercase().as_str(), "biweekly" | "bi-weekly" | "bimonthly" | "bi-monthly") {
            format!("frequency: \"{text}\" can mean twice in a period or every second one. Choose one of: {list}.")
        } else {
            format!("{field} must be one of: {list}.")
        }
    })
}

/// Growth factor of one purchase period.
struct Rate {
    /// Natural logarithm of the factor.
    log: f64,
}

impl Rate {
    fn new(percent: f64, nominal: bool, per_year: f64) -> Rate {
        let r = percent / 100.0;
        Rate { log: if nominal { (r / per_year).ln_1p() } else { r.ln_1p() / per_year } }
    }

    fn over(&self, periods: f64) -> f64 {
        (self.log * periods).exp()
    }

    fn percent(&self, periods: f64) -> f64 {
        (self.log * periods).exp_m1() * 100.0
    }
}

struct Model {
    amount: f64,
    /// 1 if purchases are at the end of each period.
    delay: u32,
    purchases: u32,
    growth: Rate,
    cash: Rate,
}

impl Model {
    /// The value of the purchases after `t` periods, and of the money that still waits.
    fn at(&self, t: u32) -> (f64, f64) {
        let mut value = 0.0;
        for i in 0..t {
            // Waits until its period, then grows until t.
            let bought = i + self.delay;
            value += self.cash.over(f64::from(bought)) * self.growth.over(f64::from(t - bought));
        }
        let waiting = f64::from(self.purchases - t) * self.cash.over(f64::from(t));
        (self.amount * value, self.amount * waiting)
    }

    fn lump_sum(&self, t: u32) -> f64 {
        self.amount * f64::from(self.purchases) * self.growth.over(f64::from(t))
    }
}

/// How many purchases fit in the duration. Never rounds.
fn purchases(duration: f64, unit: Unit, per_year: u32, every: &str) -> Result<u32, String> {
    let exact = match unit {
        Unit::Years => duration * f64::from(per_year),
        Unit::Months => duration * f64::from(per_year) / 12.0,
        Unit::Purchases => duration,
    };
    let years = exact / f64::from(per_year);
    if years > MAX_YEARS + 1e-9 {
        return Err(match unit {
            Unit::Years => format!("duration is more than {MAX_YEARS} years. If you mean months or purchases, set duration_unit."),
            _ => format!("duration is {} years with a purchase every {every}. At most {MAX_YEARS} years are possible.", percent(years)),
        });
    }
    let whole = exact.round();
    if (exact - whole).abs() > 1e-6 || whole < 1.0 {
        let (low, high) = (exact.floor(), exact.floor() + 1.0);
        let options = if low < 1.0 { format!("{high}") } else { format!("{low} or {high}") };
        return Err(format!("duration: {} {} with a purchase every {every} is {} purchases, which is not a whole number. Set duration_unit to purchases and enter {options}.", duration, unit.name(), percent(exact)));
    }
    Ok(whole as u32)
}

fn table(cells: &[Vec<String>]) -> String {
    let columns = cells.first().map_or(0, Vec::len);
    let widths: Vec<usize> = (0..columns).map(|i| cells.iter().map(|r| r[i].chars().count()).max().unwrap_or(0).min(80)).collect();
    cells.iter().map(|row| {
        let line: Vec<String> = row.iter().zip(&widths).map(|(c, w)| format!("{c:>w$}")).collect();
        format!("\n{}", line.join("  "))
    }).collect()
}

fn plural(n: usize, one: &str) -> String {
    format!("{} {one}{}", grouped(n as f64, 0, 0), if n == 1 { "" } else { "s" })
}

pub fn calculate(input: &Input) -> Result<Plan, String> {
    let mut context = Context::default();
    let amount = parse::amount(input.amount, &mut context)?.ok_or("amount is missing. Enter what you invest each time, such as 500.")?;
    let is_total = choice("amount_is", input.amount_is, &["per_purchase", "total"], 0)? == 1;
    let (per_year, every) = PERIODS[choice("frequency", input.frequency, &FREQUENCIES, 2)?];
    let nominal = choice("return_type", input.return_type, &["effective", "nominal"], 0)? == 1;
    let at_end = choice("timing", input.timing, &["start", "end"], 0)? == 1;
    let show_table = choice("show_table", input.show_table, &["true", "false"], 0)? == 0;
    let mut duration = parse::duration(input.duration, input.duration_unit, &mut context.notes)?;
    let mut annual_return = parse::rate("annual_return", input.annual_return, RETURN_RANGE, &mut context.notes)?;
    let cash_return = parse::rate("cash_return", input.cash_return, CASH_RANGE, &mut context.notes)?;
    let (prices, current) = parse::prices(input.prices, input.current_price, &mut context)?;
    if prices.is_empty() {
        if duration.is_none() {
            duration = Some((DEFAULT_YEARS, Unit::Years));
            context.notes.push(format!("duration is not set, so {DEFAULT_YEARS} years are used."));
        }
        if annual_return.is_none() {
            annual_return = Some(DEFAULT_RETURN);
            context.notes.push(format!("annual_return is not set, so {DEFAULT_RETURN}% a year is assumed. Set the return you want to assume."));
        }
    }
    let plan = match (duration, annual_return) {
        (Some((d, unit)), Some(r)) => Some((purchases(d, unit, per_year, every)?, r)),
        (None, None) => None,
        (Some(_), None) => return Err("annual_return is missing. Enter the return per year you want to assume, such as 7, or remove duration to use only the prices.".into()),
        (None, Some(_)) => return Err("duration is missing. Enter how long you invest, such as 10 years, or remove annual_return to use only the prices.".into()),
    };
    if let (Some((n, _)), true, true) = (plan, is_total, !prices.is_empty()) {
        if n as usize != prices.len() {
            return Err(format!("With amount_is total the amount is divided by the number of purchases, but the duration has {} and the price list {}. Make them the same, or calculate one part at a time.", n, prices.len()));
        }
    }
    let Context { currency, mut notes } = context;
    let money = Money { decimals: currency.as_ref().map_or(2, |c| c.decimals), currency };
    let too_large = |v: f64, hint: &str| {
        if v.is_finite() && v <= MAX_VALUE { Ok(()) } else { Err(format!("The result would be more than 1 trillion (10^12), which is too large to calculate to the cent. Check {hint}, or enter the amount in thousands.")) }
    };
    // What is invested each time, and in total.
    let split = |n: usize| if is_total { (amount / n as f64, amount) } else { (amount, amount * n as f64) };
    let each_text = |each: f64| {
        let shown = if is_total { money.show(each) } else { money.unit(grouped(each, if each.fract() == 0.0 { 0 } else { money.decimals }, MAX_DECIMALS)) };
        if (money.round(each) - each).abs() > 1e-7 && is_total { format!("about {shown}") } else { shown }
    };
    let gain = |v: f64, total: f64| {
        // The percentage from the exact value, for tiny amounts.
        (money.round(money.round(v) - total), round((v - total) / total * 100.0, 2))
    };
    let gain_text = |(g, p): (f64, f64)| format!("{}: {} ({}% of what you invested)", if g < 0.0 { "Loss" } else { "Gain" }, money.show(g.abs()), grouped(p.abs(), 0, 2));

    let mut summary = String::new();
    let mut report = String::new();
    let mut assumptions = Vec::new();
    let mut projection = None;
    if let Some((n, r)) = plan {
        let (each, total) = split(n as usize);
        let p = f64::from(per_year);
        let idle = cash_return.unwrap_or(0.0);
        let model = Model { amount: each, delay: u32::from(at_end), purchases: n, growth: Rate::new(r, nominal, p), cash: Rate::new(idle, nominal, p) };
        let (value, _) = model.at(n);
        let lump = model.lump_sum(n);
        too_large(value.max(lump).max(total), "amount, duration and annual_return")?;
        let years = f64::from(n) / p;
        let (regular_gain, lump_gain) = (gain(value, total), gain(lump, total));
        let advantage = money.round(money.round(lump) - money.round(value));
        let when = if at_end { "end" } else { "start" };
        let length = match duration {
            Some((d, unit @ (Unit::Years | Unit::Months))) => format!("{d} {}", if d == 1.0 { &unit.name()[..unit.name().len() - 1] } else { unit.name() }),
            _ => plural(n as usize, "purchase"),
        };
        let (value_text, lump_text) = (money.show(value), money.show(lump));

        summary += &format!(
            "Projection: {} at the {when} of every {every} for {length} ({}, {} in total) at an assumed {}% a year becomes {value_text}. The same total invested at once on the first day becomes {lump_text}",
            each_text(each), plural(n as usize, "purchase"), money.show(total), percent(r)
        );
        summary += &if advantage == 0.0 { ", the same.".to_string() } else { format!(", {} {}.", money.show(advantage.abs()), if advantage > 0.0 { "more" } else { "less" }) };
        report += &format!("Regular investing: {value_text}\n- You invest {} at the {when} of every {every}, {}: {}\n- {}", each_text(each), if n == 1 { "once".into() } else { format!("{} times", grouped(f64::from(n), 0, 0)) }, money.show(total), gain_text(regular_gain));
        report += &format!("\n\nSame total at once, on the first day: {lump_text}\n- {}", gain_text(lump_gain));
        report += &match advantage {
            a if a > 0.0 => format!("\n- {} more than regular investing", money.show(a)),
            a if a < 0.0 => format!("\n- {} less than regular investing", money.show(-a)),
            _ => "\n- The same as regular investing".into(),
        };
        let why = if advantage > 0.0 {
            "The lump sum comes out ahead because this calculation assumes the same positive return every year, so money invested earlier always earns more. That is an assumption, not a finding: with real prices, either can win."
        } else if advantage < 0.0 && r < 0.0 {
            "Regular investing comes out ahead because this calculation assumes the same loss every year, so money invested later always loses less. That is an assumption, not a finding: with real prices, either can win."
        } else if advantage < 0.0 {
            "Regular investing comes out ahead because the assumed return is lower than what the waiting money earns. That is an assumption, not a finding: with real prices, either can win."
        } else {
            "With these assumptions the time of the purchases makes no difference to the result. With real prices it does."
        };
        summary += &format!(" {why}");
        report += &format!("\n\n{why}");

        let mut by_year = Vec::new();
        if show_table && n > per_year {
            for t in (per_year..n).step_by(per_year as usize).chain([n]) {
                let (v, waiting) = model.at(t);
                by_year.push(YearRow {
                    year: round(f64::from(t) / p, 2),
                    invested: money.round(each * f64::from(t)),
                    regular_value: money.round(v),
                    not_yet_invested: money.round(waiting),
                    lump_sum_value: money.round(model.lump_sum(t)),
                });
            }
            // Without cents the table fits on a phone.
            let d = if value.max(lump).max(total) >= 10_000.0 { 0 } else { money.decimals };
            let mut cells = vec![["Year", "Invested", "Regular", "Waiting", "At once"].map(String::from).to_vec()];
            cells.extend(by_year.iter().map(|r| vec![grouped(r.year, 0, 2), money.cell(r.invested, d), money.cell(r.regular_value, d), money.cell(r.not_yet_invested, d), money.cell(r.lump_sum_value, d)]));
            report += &format!("\n\nValue at the end of each year (Waiting: the part of the total not yet invested){}", table(&cells));
        }

        let effective = model.growth.percent(p);
        let per_period = model.growth.percent(1.0);
        assumptions.push(if nominal {
            format!("Return: {}% a year divided by {per_year}, which is {}% every {every} and {}% over a full year", percent(r), percent(per_period), percent(effective))
        } else if per_year == 1 {
            format!("Return: {}% a year", percent(r))
        } else {
            format!("Return: {}% over a full year, which is {}% every {every} (not {}% divided by {per_year})", percent(r), percent(per_period), percent(r))
        });
        assumptions.push(if at_end {
            format!("Purchases at the end of every {every}, so the last one is on the final day. The lump sum is invested one period before the first purchase")
        } else {
            format!("Purchases at the start of every {every}, the first one today together with the lump sum. The value is one period after the last purchase")
        });
        if matches!(per_year, 52 | 26) {
            assumptions.push(format!("A year has {per_year} purchases"));
        }
        assumptions.push(if idle > 0.0 {
            format!("Money that waits to be invested earns {}% a year, and this interest is invested with it", percent(idle))
        } else {
            "Money that waits to be invested earns nothing".into()
        });
        assumptions.push("The same return in every period; real returns go up and down. The comparison assumes that you have the whole total on the first day".into());
        if r > 15.0 {
            notes.push(format!("annual_return: {}% every year is a very optimistic assumption. Try a lower value too.", percent(r)));
        }
        projection = Some(Projection {
            amount_per_purchase: significant(each),
            purchases: n,
            years: round(years, 4),
            total_invested: money.round(total),
            regular_value: money.round(value),
            regular_gain: regular_gain.0,
            regular_gain_percent: regular_gain.1,
            lump_sum_value: money.round(lump),
            lump_sum_gain: lump_gain.0,
            lump_sum_gain_percent: lump_gain.1,
            lump_sum_advantage: advantage,
            return_per_period_percent: round(per_period, 6),
            effective_annual_return_percent: round(effective, 6),
            by_year,
        });
    }

    let mut at_prices = None;
    if !prices.is_empty() {
        let n = prices.len();
        let (each, total) = split(n);
        let mut rows = Vec::with_capacity(n);
        let mut shares = 0.0;
        for (i, price) in prices.iter().enumerate() {
            shares += each / price;
            rows.push(PriceRow { purchase: i + 1, price: *price, shares: significant(each / price), total_shares: significant(shares) });
        }
        let average_cost = total / shares;
        let average_price = prices.iter().sum::<f64>() / n as f64;
        let last = current.unwrap_or(prices[n - 1]);
        let lump_shares = total / prices[0];
        let (value, lump) = (shares * last, lump_shares * last);
        too_large(value.max(lump).max(total), "amount and prices")?;
        let (regular_gain, lump_gain) = (gain(value, total), gain(lump, total));
        let advantage = money.round(money.round(lump) - money.round(value));
        let valued = if current.is_some() { "the current price" } else { "the last price in the list" };

        if !summary.is_empty() {
            summary.push(' ');
            report += "\n\n";
        }
        summary += &format!(
            "At your prices: {} at each of {} ({} in total) bought {} shares at an average cost of {} (average price {}). At {valued}, {}, they are worth {}; everything invested at the first price would be worth {}.",
            each_text(each), plural(n, "price"), money.show(total), count(shares), money.price(average_cost), money.price(average_price), money.price(last), money.show(value), money.show(lump)
        );
        report += &format!(
            "Average cost per share at your prices: {}\n- You invest {} at each of {}: {}\n- Shares bought: {}\n- Average price: {}",
            money.price(average_cost), each_text(each), plural(n, "price"), money.show(total), count(shares), money.price(average_price)
        );
        // Not for rounding noise when all prices are the same.
        if average_price - average_cost > average_price * 1e-9 {
            report += "\n- The average cost is lower because the same amount buys more shares when the price is low. This is always so and does not mean a profit";
        }
        report += &format!("\n\nValue at {valued}, {}\n- Regular investing: {}. {}", money.price(last), money.show(value), gain_text(regular_gain));
        report += &format!("\n- Same total at once at the first price, {}: {} shares, {}. {}", money.price(prices[0]), count(lump_shares), money.show(lump), gain_text(lump_gain));
        report += &match advantage {
            a if a > 0.0 => format!("\n- At these prices, investing at once gives {} more", money.show(a)),
            a if a < 0.0 => format!("\n- At these prices, regular investing gives {} more", money.show(-a)),
            _ => "\n- At these prices, both give the same".into(),
        };
        if !show_table || n > MAX_ROWS {
            rows.clear();
            if show_table {
                notes.push(format!("The table of purchases is left out, because there are more than {MAX_ROWS} prices."));
            }
        } else {
            let mut cells = vec![["No.", "Price", "Shares", "All shares"].map(String::from).to_vec()];
            cells.extend(rows.iter().map(|r| {
                let fixed = |v: f64| grouped(v, fine_decimals(v), fine_decimals(v));
                vec![r.purchase.to_string(), money.price(r.price), fixed(r.shares), fixed(r.total_shares)]
            }));
            report += &format!("\n\nPurchases{}", table(&cells));
        }
        assumptions.push("At your prices: one purchase of the same amount at each price, in the order of the list, with fractions of a share".into());
        if cash_return.is_some() && projection.is_none() {
            notes.push("cash_return was not used. It only counts in the projection, which needs duration and annual_return.".into());
        }
        at_prices = Some(AtPrices {
            amount_per_purchase: significant(each),
            purchases: n,
            total_invested: money.round(total),
            shares: significant(shares),
            average_cost: significant(average_cost),
            average_price: significant(average_price),
            valued_at_price: last,
            regular_value: money.round(value),
            regular_gain: regular_gain.0,
            regular_gain_percent: regular_gain.1,
            lump_sum_shares: significant(lump_shares),
            lump_sum_value: money.round(lump),
            lump_sum_gain: lump_gain.0,
            lump_sum_gain_percent: lump_gain.1,
            lump_sum_advantage: advantage,
            by_purchase: rows,
        });
    }
    if projection.is_some() && at_prices.is_some() {
        notes.push("The projection and the result at your prices are two separate calculations. The projection does not use the prices.".into());
    }
    assumptions.push("No taxes, fees or inflation".into());

    report += "\n\nAssumptions";
    for line in &assumptions {
        report += &format!("\n- {line}");
    }
    if !notes.is_empty() {
        report += "\n\nNotes";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(Plan { summary, projection, at_prices, currency: money.currency.map(|c| c.unit), assumptions, notes, report })
}
