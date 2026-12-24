//! Break-even point of one product: fixed costs ÷ (price − variable cost per unit), in
//! exact decimal arithmetic. Optional: units for a target profit, and profit and margin
//! of safety at an expected number of units.
mod parse;
#[cfg(test)]
mod tests;

pub use parse::{MAX_CHARS, MAX_DECIMALS, MAX_INT_DIGITS, MAX_PARTS};
use parse::{Context, Currency, Sum};

/// Amounts and units are counted in millionths.
const MICRO: i128 = 1_000_000;
/// 100% in millionths of a percent.
const HUNDRED: i128 = 100 * MICRO;
/// More units than this are refused.
pub const MAX_UNITS: i128 = 1_000_000_000_000_000;

/// All fields as text. `target_profit` and `expected_units` can be blank.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub fixed_costs: &'a str,
    pub price: &'a str,
    pub variable_cost: &'a str,
    pub target_profit: &'a str,
    pub expected_units: &'a str,
}

/// A number of units with its revenue.
#[derive(Debug, Clone, PartialEq)]
pub struct Volume {
    /// Rounded up to whole units.
    pub units: f64,
    pub units_exact: f64,
    /// For `units_exact`.
    pub revenue: f64,
    /// For `units`.
    pub revenue_whole_units: f64,
}

/// What happens at the expected number of units.
#[derive(Debug, Clone, PartialEq)]
pub struct Expected {
    pub units: f64,
    pub revenue: f64,
    pub total_costs: f64,
    /// Negative for a loss.
    pub profit: f64,
    /// Units that sales can fall by without a loss. Negative: units that are missing.
    pub margin_of_safety_units: f64,
    pub margin_of_safety_revenue: f64,
    /// Of the expected sales. None for 0 units.
    pub margin_of_safety_percent: Option<f64>,
    /// The lowest price without a loss at this number of units, rounded up.
    pub break_even_price: Option<f64>,
}

/// Amounts are rounded to the decimals of the currency, 2 if none is known.
#[derive(Debug)]
pub struct BreakEven {
    /// One sentence with the answer.
    pub summary: String,
    pub break_even: Volume,
    pub variable_cost_per_unit: f64,
    pub contribution_margin_per_unit: f64,
    pub contribution_margin_percent: f64,
    pub target: Option<Volume>,
    pub expected: Option<Expected>,
    /// As written, if any.
    pub currency: Option<String>,
    pub calculation: Vec<String>,
    pub notes: Vec<String>,
    report: String,
}

impl BreakEven {
    /// The result as text for the page.
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// a × b ÷ c with the remainder, for a, b ≥ 0 and c > 0, without overflow in a × b.
/// The quotient must be below 2^126 and c below 2^126.
fn mul_div(a: i128, b: i128, c: i128) -> (i128, i128) {
    let (whole, part) = (a / c, a % c);
    let (mut q, mut r) = (0, 0);
    for bit in (0..i128::BITS - b.leading_zeros()).rev() {
        (q, r) = (2 * q, 2 * r);
        if b >> bit & 1 == 1 {
            (q, r) = (q + whole, r + part);
        }
        (q, r) = (q + r / c, r % c);
    }
    (q, r)
}

fn nearest(a: i128, b: i128, c: i128) -> i128 {
    let (q, r) = mul_div(a, b, c);
    q + i128::from(r >= c - r)
}

fn ceil(a: i128, b: i128, c: i128) -> i128 {
    let (q, r) = mul_div(a, b, c);
    q + i128::from(r > 0)
}

/// Rounds millionths to `decimals`, half away from zero. Still in millionths.
fn round(micros: i128, decimals: usize) -> i128 {
    let step = 10_i128.pow((MAX_DECIMALS - decimals) as u32);
    (micros.abs() + step / 2) / step * step * micros.signum()
}

fn to_f64(micros: i128) -> f64 {
    let sign = if micros < 0 { "-" } else { "" };
    let m = micros.abs();
    format!("{sign}{}.{:06}", m / MICRO, m % MICRO).parse().unwrap_or(0.0)
}

/// "1,234.5" from millionths: thousands commas, no zeros at the end beyond `min` decimals,
/// and no decimals at all for a whole number.
fn number(micros: i128, min: usize) -> String {
    let m = micros.abs();
    let whole = (m / MICRO).to_string();
    let mut text = String::from(if micros < 0 { "-" } else { "" });
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(c);
    }
    if m % MICRO > 0 {
        let fraction = format!("{:06}", m % MICRO);
        let trimmed = fraction.trim_end_matches('0');
        text += &format!(".{trimmed:0<min$}");
    }
    text
}

struct Money {
    currency: Option<Currency>,
    decimals: usize,
}

impl Money {
    fn show(&self, micros: i128) -> String {
        let digits = number(micros.abs(), self.decimals);
        let sign = if micros < 0 { "-" } else { "" };
        match &self.currency {
            None => format!("{sign}{digits}"),
            Some(c) => {
                let gap = if c.gap { " " } else { "" };
                if c.before {
                    format!("{sign}{}{gap}{digits}", c.unit)
                } else {
                    format!("{sign}{digits}{gap}{}", c.unit)
                }
            }
        }
    }

    fn total(&self, micros: i128) -> String {
        self.show(round(micros, self.decimals))
    }

    fn profit(&self, micros: i128) -> String {
        match round(micros, self.decimals) {
            0 if micros < 0 => "a loss of almost 0".into(),
            0 if micros > 0 => "a profit of almost 0".into(),
            0 => "no profit and no loss".into(),
            p if p < 0 => format!("a loss of {}", self.show(-p)),
            p => format!("a profit of {}", self.show(p)),
        }
    }
}

fn units_text(units: i128) -> String {
    format!("{} unit{}", number(units, 0), if units == MICRO { "" } else { "s" })
}

/// Units before rounding up, with 4 decimals, or 6 if 4 would hide the fraction.
fn exact_text(exact: i128) -> String {
    let short = round(exact, 4);
    match (short % MICRO, exact % MICRO) {
        (0, 0) => format!("just over {}", number(exact, 0)),
        (0, _) => number(exact, 0),
        _ => number(short, 0),
    }
}

/// Price, variable cost and margin of one unit.
struct Unit {
    price: i128,
    cost: Sum,
    /// Price − variable cost, in millionths × HUNDRED, because of percentages.
    margin: i128,
}

impl Unit {
    /// Units that bring in `amount` after their variable costs.
    fn volume(&self, amount: i128, decimals: usize) -> Result<(i128, i128, Volume, i128), String> {
        // In whole units first, to see whether the rest fits.
        if mul_div(amount, HUNDRED, self.margin).0 >= MAX_UNITS {
            return Err("The price is so close to the variable cost that more than 10^15 units would be needed. Check price and variable_cost: both are for one unit.".into());
        }
        let whole = ceil(amount, HUNDRED, self.margin) * MICRO;
        let exact = nearest(amount, HUNDRED * MICRO, self.margin);
        // amount × price ÷ margin.
        let revenue = nearest(amount * HUNDRED, self.price, self.margin);
        let whole_revenue = whole / MICRO * self.price;
        let rounded = |m| to_f64(round(m, decimals));
        let volume = Volume { units: to_f64(whole), units_exact: to_f64(exact), revenue: rounded(revenue), revenue_whole_units: rounded(whole_revenue) };
        Ok((whole, exact, volume, revenue))
    }

    fn revenue(&self, units: i128) -> i128 {
        nearest(units, self.price, MICRO)
    }

    fn profit(&self, units: i128, fixed: i128) -> i128 {
        nearest(units, self.margin, HUNDRED * MICRO) - fixed
    }
}

fn required(field: &str, value: Option<Sum>, hint: &str) -> Result<Sum, String> {
    value.ok_or_else(|| format!("{field} is missing. {hint}"))
}

pub fn calculate(input: &Input) -> Result<BreakEven, String> {
    let mut context = Context::default();
    let fixed = required("fixed_costs", parse::sum("fixed_costs", input.fixed_costs, &mut context)?, "Enter the costs that stay the same however much you sell, such as 18000 for one month.")?;
    let price = required("price", parse::sum("price", input.price, &mut context)?, "Enter the selling price of one unit, such as 100.")?.amount;
    let cost = required("variable_cost", parse::sum("variable_cost", input.variable_cost, &mut context)?, "Enter the cost of one unit, such as 20, or 40% for a part of the price. Enter 0 if there is none.")?;
    let target = parse::sum("target_profit", input.target_profit, &mut context)?.map(|t| t.amount);
    let expected = parse::sum("expected_units", input.expected_units, &mut context)?.map(|e| e.amount);
    let Context { currency, mut notes } = context;
    let money = Money { decimals: currency.as_ref().map_or(2, |c| c.decimals), currency };
    if price == 0 {
        return Err("price is 0, so sales cannot cover any costs. Enter the selling price of one unit.".into());
    }

    let break_even_price = expected.filter(|n| *n > 0 && cost.percent < HUNDRED).map(|n| {
        let micros = ceil(cost.amount * n + fixed.amount * MICRO, HUNDRED, n * (HUNDRED - cost.percent));
        // Up to the next cent, or finer if the price is.
        let used = number(price, 0).split_once('.').map_or(0, |(_, f)| f.len());
        let step = 10_i128.pow((MAX_DECIMALS - used.max(money.decimals)) as u32);
        (n, (micros + step - 1) / step * step)
    });
    let percent_cost = nearest(price, cost.percent, HUNDRED);
    let variable = cost.amount + percent_cost;
    let unit = Unit { price, margin: (price - cost.amount) * HUNDRED - price * cost.percent, cost };
    if unit.margin <= 0 {
        let way_out = match break_even_price {
            Some((n, p)) => format!(" With {} the price would have to be at least {}.", units_text(n), money.show(p)),
            None if unit.cost.percent >= HUNDRED => " The percentages in variable_cost are 100% or more of the price, so no price is high enough.".into(),
            None => String::new(),
        };
        let problem = if unit.margin == 0 { "the same as".to_string() } else { "higher than".to_string() };
        return Err(format!(
            "There is no break-even point: the variable cost ({}) is {problem} the price ({}), so no number of units can pay the fixed costs.{way_out} Check that variable_cost is for one unit and not the total for all units.",
            money.show(variable),
            money.show(price)
        ));
    }

    let margin = nearest(unit.margin, 1, HUNDRED);
    // In millionths of a percent, rounded to 4 decimals.
    let ratio = round(nearest(unit.margin, 1, price), 4);
    let ratio_text = if ratio == 0 { "less than 0.0001%".to_string() } else { format!("{}%", number(ratio, 0)) };
    let (whole, exact, break_even, revenue) = unit.volume(fixed.amount, money.decimals)?;
    let whole_text = units_text(whole);
    let is_whole = |whole: i128, exact: i128| whole == exact || round(exact, 4) == whole;

    let mut calculation = Vec::new();
    if !fixed.parts.is_empty() {
        let parts: Vec<String> = fixed.parts.iter().map(|p| money.show(p.value)).collect();
        calculation.push(format!("Fixed costs = {} = {}", parts.join(" + "), money.show(fixed.amount)));
    }
    if !unit.cost.parts.is_empty() {
        let parts: Vec<String> = unit.cost.parts.iter().map(|p| if p.is_percent { format!("{}% of {}", number(p.value, 0), money.show(price)) } else { money.show(p.value) }).collect();
        calculation.push(format!("Variable cost per unit = {} = {}", parts.join(" + "), money.show(variable)));
    }
    calculation.push(format!("Contribution margin per unit = price − variable cost = {} − {} = {}", money.show(price), money.show(variable), money.show(margin)));
    let approx = |whole, exact| if is_whole(whole, exact) { format!("= {}", units_text(whole)) } else { format!("≈ {}, rounded up to {}", exact_text(exact), units_text(whole)) };
    calculation.push(format!("Break-even units = fixed costs ÷ contribution margin = {} ÷ {} {}", money.show(fixed.amount), money.show(margin), approx(whole, exact)));
    calculation.push(format!("Break-even revenue = fixed costs × price ÷ contribution margin = {} × {} ÷ {} = {}", money.show(fixed.amount), money.show(price), money.show(margin), money.total(revenue)));

    let revenue_line = |whole: i128, exact: i128, revenue: i128| {
        let mut line = money.total(revenue);
        if !is_whole(whole, exact) {
            line += &format!(" ({} bring in {})", units_text(whole), money.total(unit.revenue(whole)));
        }
        line
    };
    let mut report = format!("Break-even point: {whole_text}");
    if !is_whole(whole, exact) {
        report += &format!(" ({} rounded up)", exact_text(exact));
    }
    report += &format!("\nBreak-even revenue: {}\n", revenue_line(whole, exact, revenue));
    report += &format!("\nVariable cost per unit: {}\nContribution margin per unit: {} ({ratio_text} of the price)", money.show(variable), money.show(margin));
    let mut summary = format!("Break-even at {whole_text} or {} of revenue.", money.total(revenue));

    let mut target_volume = None;
    if let Some(t) = target {
        let (w, e, volume, r) = unit.volume(fixed.amount + t, money.decimals)?;
        report += &format!("\n\nFor a profit of {}: {}\nRevenue for that: {}", money.show(t), units_text(w), revenue_line(w, e, r));
        summary += &format!(" A profit of {} takes {} or {} of revenue.", money.show(t), units_text(w), money.total(r));
        calculation.push(format!("Units for the target profit = (fixed costs + target profit) ÷ contribution margin = ({} + {}) ÷ {} {}", money.show(fixed.amount), money.show(t), money.show(margin), approx(w, e)));
        target_volume = Some(volume);
    }

    let mut at_expected = None;
    if let Some(n) = expected {
        let (sales, profit) = (unit.revenue(n), unit.profit(n, fixed.amount));
        let safety_revenue = sales - revenue;
        // Whole units, down: 375.76 units above break-even can lose 375.
        let safety_units = (n - exact).div_euclid(MICRO) * MICRO;
        let safety_percent = (n > 0).then(|| {
            let part = nearest((n - exact).abs(), HUNDRED, n);
            round(if n < exact { -part } else { part }, 2)
        });
        report += &format!("\n\nAt {}: revenue {}, total costs {}, {}", units_text(n), money.total(sales), money.total(sales - profit), money.profit(profit));
        summary += &format!(" At {}: {}.", units_text(n), money.profit(profit));
        if n >= exact {
            report += &format!("\nMargin of safety: {}, {}", units_text(safety_units), money.total(safety_revenue));
            if let Some(p) = safety_percent {
                report += &format!(" or {}% of these sales", number(p, 0));
            }
        } else {
            report += &format!("\nBelow break-even by {}, {} of revenue", units_text(-safety_units), money.total(-safety_revenue));
        }
        if let Some((n, p)) = break_even_price {
            report += &format!("\nLowest price without a loss at {}: {}", units_text(n), money.show(p));
        }
        let rounded = |m| to_f64(round(m, money.decimals));
        at_expected = Some(Expected {
            units: to_f64(n),
            revenue: rounded(sales),
            total_costs: rounded(sales - profit),
            profit: rounded(profit),
            margin_of_safety_units: to_f64(safety_units),
            margin_of_safety_revenue: rounded(safety_revenue),
            margin_of_safety_percent: safety_percent.map(to_f64),
            break_even_price: break_even_price.map(|(_, p)| to_f64(p)),
        });
    }

    if fixed.amount == 0 {
        notes.push("The fixed costs are 0, so there is nothing to earn back: every unit sold makes a profit.".into());
    } else {
        report += "\n\nProfit at other sales:";
        let count = whole / MICRO;
        let mut volumes = vec![0, count / 2, count, count + count / 2, 2 * count];
        volumes.dedup();
        for v in volumes {
            let v = v * MICRO;
            report += &format!("\n- {}: revenue {}, {}", units_text(v), money.total(unit.revenue(v)), money.profit(unit.profit(v, fixed.amount)));
        }
    }
    report += "\n\nCalculation:";
    for line in &calculation {
        report += &format!("\n- {line}");
    }
    if !notes.is_empty() {
        report += "\n\nNotes:";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(BreakEven {
        summary,
        break_even,
        variable_cost_per_unit: to_f64(variable),
        contribution_margin_per_unit: to_f64(margin),
        contribution_margin_percent: to_f64(ratio),
        target: target_volume,
        expected: at_expected,
        currency: money.currency.map(|c| c.unit),
        calculation,
        notes,
        report,
    })
}
