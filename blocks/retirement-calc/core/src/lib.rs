//! Retirement projection, month by month: savings and contributions grow until
//! retirement, then a withdrawal rate turns them into an income that rises with
//! inflation. Optional: what a desired income takes.
mod parse;
#[cfg(test)]
mod tests;

pub use parse::{MAX_CHARS, MAX_DECIMALS, MAX_INT_DIGITS};
use parse::{percent, Context, Currency};
use serde::Serialize;

pub const MAX_RETIREMENT_AGE: u32 = 100;
pub const MAX_PLAN_AGE: u32 = 120;
/// In percent.
pub const RETURN_RANGE: (f64, f64) = (-50.0, 50.0);
pub const INFLATION_RANGE: (f64, f64) = (-10.0, 50.0);
pub const GROWTH_RANGE: (f64, f64) = (0.0, 50.0);
pub const WITHDRAWAL_RANGE: (f64, f64) = (0.1, 100.0);
/// Savings above this are refused: f64 could no longer show the cents.
pub const MAX_BALANCE: f64 = 1e13;

pub const DEFAULT_RETURN: f64 = 6.0;
pub const DEFAULT_INFLATION: f64 = 3.0;
pub const DEFAULT_WITHDRAWAL: f64 = 4.0;
pub const DEFAULT_PLAN_AGE: u32 = 95;

/// All fields as text. The two ages and current_savings are required.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub current_age: &'a str,
    pub retirement_age: &'a str,
    pub current_savings: &'a str,
    pub contribution: &'a str,
    pub contribution_frequency: &'a str,
    pub contribution_growth: &'a str,
    pub annual_return: &'a str,
    pub inflation: &'a str,
    pub withdrawal_rate: &'a str,
    pub desired_income: &'a str,
    pub retirement_return: &'a str,
    pub plan_to_age: &'a str,
    pub compounding: &'a str,
    pub schedule: &'a str,
}

/// "today" is money with the buying power it has now.
#[derive(Debug, Clone, Serialize)]
pub struct Income {
    pub first_year: f64,
    pub first_year_today: f64,
    pub monthly: f64,
    pub monthly_today: f64,
    pub lasts_to_plan_age: bool,
    /// The age at which a full monthly withdrawal is no longer possible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs_out_age: Option<f64>,
    pub balance_at_plan_age: f64,
    pub balance_at_plan_age_today: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Goal {
    pub desired_income_today: f64,
    pub desired_income_at_retirement: f64,
    pub savings_needed: f64,
    pub savings_needed_today: f64,
    pub on_track: bool,
    /// Negative if savings are missing.
    pub surplus: f64,
    pub surplus_today: f64,
    /// Per month or year, as set. None if retirement is now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contribution_needed: Option<f64>,
    /// None if the goal is not reached by age 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earliest_retirement_age: Option<u32>,
    pub lasts_to_plan_age: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs_out_age: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub age: u32,
    pub balance: f64,
    pub balance_today: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Projection {
    pub summary: String,
    pub years_to_retirement: u32,
    pub savings_at_retirement: f64,
    pub savings_at_retirement_today: f64,
    pub starting_savings: f64,
    pub total_contributions: f64,
    pub total_growth: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub income: Option<Income>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal: Option<Goal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub schedule: Vec<Row>,
    pub assumptions: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Projection {
    /// The result as text for the page.
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// The interest rate of one month.
fn monthly_rate(percent: f64, monthly_compounding: bool) -> f64 {
    let r = percent / 100.0;
    if monthly_compounding { r / 12.0 } else { (r.ln_1p() / 12.0).exp_m1() }
}

struct Saving {
    rate: f64,
    monthly: bool,
    /// Factor per year.
    raise: f64,
}

/// Balance and total contributions after each year, starting with now.
fn save(start: f64, contribution: f64, plan: &Saving, years: u32) -> Vec<(f64, f64)> {
    let (mut balance, mut paid, mut deposit) = (start, 0.0, contribution);
    let mut out = vec![(balance, paid)];
    for _ in 0..years {
        for month in 1..=12 {
            balance += balance * plan.rate;
            if plan.monthly || month == 12 {
                balance += deposit;
                paid += deposit;
            }
        }
        deposit *= plan.raise;
        out.push((balance, paid));
    }
    out
}

struct Spending {
    /// Balance at the start of each year of retirement, before that month's withdrawal.
    balances: Vec<f64>,
    /// Full monthly withdrawals that were possible, if the money ran out.
    ran_out: Option<u32>,
}

/// Takes `first_year` ÷ 12 at the start of each month, raised once a year.
fn spend(start: f64, first_year: f64, rate: f64, raise: f64, years: u32) -> Spending {
    let (mut balance, mut payment) = (start, first_year / 12.0);
    let mut balances = vec![balance];
    let mut ran_out = None;
    for month in 0..years * 12 {
        if month > 0 && month % 12 == 0 {
            payment *= raise;
        }
        // The tolerance is for rounding noise when the last payment empties the account.
        if ran_out.is_none() && balance + start * 1e-9 < payment {
            ran_out = Some(month);
        }
        balance = if ran_out.is_some() { 0.0 } else { (balance - payment).max(0.0) };
        balance += balance * rate;
        if month % 12 == 11 {
            balances.push(balance);
        }
    }
    Spending { balances, ran_out }
}

struct Money {
    currency: Option<Currency>,
    decimals: usize,
    /// Decimals in text. Cents say nothing about a balance decades from now.
    shown: usize,
}

impl Money {
    fn round(&self, v: f64) -> f64 {
        let step = 10_f64.powi(self.decimals as i32);
        let r = (v * step).round() / step;
        if r == 0.0 { 0.0 } else { r }
    }

    fn with(&self, v: f64, decimals: usize) -> String {
        let digits = format!("{:.decimals$}", v.abs());
        let (whole, fraction) = digits.split_once('.').unwrap_or((&digits, ""));
        let mut text = String::new();
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i) % 3 == 0 {
                text.push(',');
            }
            text.push(c);
        }
        if fraction.bytes().any(|b| b != b'0') {
            text += &format!(".{fraction}");
        }
        let sign = if v < 0.0 && text != "0" { "-" } else { "" };
        match &self.currency {
            None => format!("{sign}{text}"),
            Some(c) => {
                let gap = if c.gap { " " } else { "" };
                if c.before { format!("{sign}{}{gap}{text}", c.unit) } else { format!("{sign}{text}{gap}{}", c.unit) }
            }
        }
    }

    fn show(&self, v: f64) -> String {
        self.with(v, if v.abs() < 1.0 { self.decimals } else { self.shown })
    }

    /// As entered.
    fn exact(&self, v: f64) -> String {
        let fine = (v * 100.0 - (v * 100.0).round()).abs() > 1e-6;
        self.with(v, if fine { MAX_DECIMALS } else { self.decimals.max(2) })
    }
}

fn choice<'a>(field: &str, text: &str, options: [&'a str; 2]) -> Result<&'a str, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(options[0]);
    }
    options.into_iter().find(|o| o.eq_ignore_ascii_case(text)).ok_or_else(|| format!("{field} must be {} or {}.", options[0], options[1]))
}

fn age_text(retirement_age: u32, months: u32) -> String {
    let (years, months) = (retirement_age + months / 12, months % 12);
    match months {
        0 => format!("age {years}"),
        1 => format!("age {years} and 1 month"),
        m => format!("age {years} and {m} months"),
    }
}

fn age_number(retirement_age: u32, months: u32) -> f64 {
    ((f64::from(retirement_age) + f64::from(months) / 12.0) * 100.0).round() / 100.0
}

pub fn calculate(input: &Input) -> Result<Projection, String> {
    let current = parse::age("current_age", input.current_age, 0, MAX_RETIREMENT_AGE)?.ok_or("current_age is missing. Enter your age in years, such as 35.")?;
    let retire = parse::age("retirement_age", input.retirement_age, 0, MAX_RETIREMENT_AGE)?.ok_or("retirement_age is missing. Enter the age at which you want to retire, such as 65.")?;
    if retire < current {
        return Err(format!("retirement_age ({retire}) is lower than current_age ({current}). Enter the age at which you retire, not the number of years until then. If you are already retired, enter {current} for both."));
    }
    let plan_age = parse::age("plan_to_age", input.plan_to_age, 1, MAX_PLAN_AGE)?.unwrap_or(DEFAULT_PLAN_AGE);
    if plan_age <= retire {
        return Err(format!("plan_to_age ({plan_age}) must be higher than retirement_age ({retire}). It is the age your money should last to, at most {MAX_PLAN_AGE}."));
    }

    let mut context = Context::default();
    let savings = parse::amount("current_savings", input.current_savings, &mut context)?.ok_or("current_savings is missing. Enter what you have saved for retirement so far, such as 50000, or 0 if nothing.")?;
    let contribution = parse::amount("contribution", input.contribution, &mut context)?.unwrap_or(0.0);
    let desired = parse::amount("desired_income", input.desired_income, &mut context)?.filter(|d| *d > 0.0);
    let Context { currency, mut notes } = context;
    let mut rate = |field, text, (min, max): (f64, f64)| parse::rate(field, text, min, max, &mut notes);
    let growth = rate("contribution_growth", input.contribution_growth, GROWTH_RANGE)?.unwrap_or(0.0);
    let annual_return = rate("annual_return", input.annual_return, RETURN_RANGE)?.unwrap_or(DEFAULT_RETURN);
    let inflation = rate("inflation", input.inflation, INFLATION_RANGE)?.unwrap_or(DEFAULT_INFLATION);
    let withdrawal = rate("withdrawal_rate", input.withdrawal_rate, WITHDRAWAL_RANGE)?.unwrap_or(DEFAULT_WITHDRAWAL);
    let later_return = rate("retirement_return", input.retirement_return, RETURN_RANGE)?.unwrap_or(annual_return);
    let monthly = choice("contribution_frequency", input.contribution_frequency, ["monthly", "annually"])? == "monthly";
    let monthly_compounding = choice("compounding", input.compounding, ["annually", "monthly"])? == "monthly";
    let step = match input.schedule.trim().to_ascii_lowercase().as_str() {
        "" | "five_years" => 5,
        "yearly" => 1,
        "none" => 0,
        _ => return Err("schedule must be five_years, yearly or none.".into()),
    };
    if savings == 0.0 && contribution == 0.0 && desired.is_none() {
        return Err("There is nothing to project. Enter current_savings above 0, a contribution, or a desired_income to see what it takes.".into());
    }

    let years = retire - current;
    if years == 0 && contribution > 0.0 {
        notes.push("current_age and retirement_age are the same, so no contributions are counted.".into());
    }
    let plan = Saving { rate: monthly_rate(annual_return, monthly_compounding), monthly, raise: 1.0 + growth / 100.0 };
    let later_rate = monthly_rate(later_return, monthly_compounding);
    let raise = 1.0 + inflation / 100.0;
    let prices = |years: u32| raise.powi(years as i32);

    // To the highest age, to look for the earliest age that reaches the goal.
    let path = save(savings, contribution, &plan, MAX_RETIREMENT_AGE - current);
    let (balance, paid) = path[years as usize];
    if balance > MAX_BALANCE {
        return Err("The savings at retirement would be more than 10 trillion (10^13), which is too large to calculate to the cent. Check annual_return and the amounts, or enter them in thousands.".into());
    }

    let decimals = currency.as_ref().map_or(2, |c| c.decimals);
    let largest = balance.max(desired.unwrap_or(0.0));
    let money = Money { decimals, shown: if largest >= 10_000.0 { 0 } else { decimals }, currency };
    let today = |v: f64| money.round(v / prices(years));
    let every = if monthly { "month" } else { "year" };

    let mut summary = format!("At age {retire} you have {}.", money.show(balance));
    let mut report = format!("Savings at age {retire}: {}", money.show(balance));
    // Retired now: both kinds of money are the same.
    if years > 0 {
        summary = format!("At age {retire} you would have {}, worth {} in today's money.", money.show(balance), money.show(balance / prices(years)));
        report += &format!("\nIn today's money: {}", money.show(balance / prices(years)));
    }

    let lasting = |s: &Spending| match s.ran_out {
        Some(m) => format!("runs out at {}", age_text(retire, m)),
        None => format!("lasts to at least age {plan_age}"),
    };
    let mut income = None;
    let mut spending = None;
    if balance > 0.0 {
        let first = balance * withdrawal / 100.0;
        let s = spend(balance, first, later_rate, raise, plan_age - retire);
        let left = s.balances[s.balances.len() - 1];
        let left_today = left / prices(plan_age - current);
        summary += &format!(
            " Taking out {}% in the first year gives {} a month{}, and the money {}.",
            percent(withdrawal),
            money.show(first / 12.0),
            if years > 0 { format!(" ({} in today's money)", money.show(first / 12.0 / prices(years))) } else { String::new() },
            lasting(&s)
        );
        report += &format!(
            "\n\nIncome at a withdrawal rate of {}%\n- First year: {}, or {} a month",
            percent(withdrawal), money.show(first), money.show(first / 12.0)
        );
        if years > 0 {
            report += &format!("\n- In today's money: {}, or {} a month", money.show(first / prices(years)), money.show(first / 12.0 / prices(years)));
        }
        report += &format!("\n- The money {}", lasting(&s));
        if s.ran_out.is_none() {
            report += &format!(", with {} left ({} in today's money)", money.show(left), money.show(left_today));
        }
        income = Some(Income {
            first_year: money.round(first),
            first_year_today: today(first),
            monthly: money.round(first / 12.0),
            monthly_today: today(first / 12.0),
            lasts_to_plan_age: s.ran_out.is_none(),
            runs_out_age: s.ran_out.map(|m| age_number(retire, m)),
            balance_at_plan_age: money.round(left),
            balance_at_plan_age_today: money.round(left_today),
        });
        spending = Some(s);
    }

    let mut goal = None;
    if let Some(wanted) = desired {
        let needed_after = |years: u32| wanted * prices(years) / (withdrawal / 100.0);
        // Half a cent, for rounding noise.
        let reached = |have: f64, need: f64| have + 0.005 >= need;
        let (at_retirement, needed) = (wanted * prices(years), needed_after(years));
        if needed > MAX_BALANCE {
            return Err("The savings needed for desired_income would be more than 10 trillion (10^13), which is too large to calculate to the cent. Check desired_income, inflation and withdrawal_rate.".into());
        }
        let on_track = reached(balance, needed);
        let contribution_needed = (years > 0).then(|| {
            let (alone, _) = save(savings, 0.0, &plan, years)[years as usize];
            let (each, _) = save(0.0, 1.0, &plan, years)[years as usize];
            let unit = 10_f64.powi(money.decimals as i32);
            // Up to the next cent, so that it is enough.
            (((needed - alone) / each).max(0.0) * unit - 1e-6).ceil().max(0.0) / unit
        });
        let earliest = (0..path.len()).find(|n| reached(path[*n].0, needed_after(*n as u32))).map(|n| current + n as u32);
        let s = spend(balance, at_retirement, later_rate, raise, plan_age - retire);

        summary += &if on_track {
            format!(" That is enough for {} a year in today's money.", money.exact(wanted))
        } else {
            format!(" That is {} short of the {} needed for {} a year in today's money.", money.show(needed - balance), money.show(needed), money.exact(wanted))
        };
        report += &format!("\n\nGoal: {} a year in today's money", money.exact(wanted));
        if years > 0 {
            report += &format!("\n- At age {retire} that is {} a year", money.show(at_retirement));
        }
        let now = |v: f64| if years > 0 { format!(" ({} in today's money)", money.show(v / prices(years))) } else { String::new() };
        report += &format!("\n- Savings needed at {}%: {}{}", percent(withdrawal), money.show(needed), now(needed));
        report += &if on_track {
            format!("\n- You would have enough, with {} to spare", money.show((balance - needed).max(0.0)))
        } else {
            format!("\n- You would be {} short{}", money.show(needed - balance), now(needed - balance))
        };
        if let Some(c) = contribution_needed {
            report += &if c == 0.0 {
                "\n- Contribution needed: none, your savings are enough by themselves".to_string()
            } else {
                let rising = if growth > 0.0 { format!(" in the first year, then rising {}% a year", percent(growth)) } else { String::new() };
                format!("\n- Contribution needed: {} a {every}{rising} (you entered {})", money.with(c, money.decimals), money.exact(contribution))
            };
        }
        report += &match earliest {
            Some(a) => format!("\n- Earliest age that reaches the goal with your contributions: {a}"),
            None => format!("\n- Your contributions do not reach the goal by age {MAX_RETIREMENT_AGE}"),
        };
        if balance > 0.0 {
            report += &format!("\n- If you retire at {retire} and take this income, the money {}", lasting(&s));
        }
        goal = Some(Goal {
            desired_income_today: wanted,
            desired_income_at_retirement: money.round(at_retirement),
            savings_needed: money.round(needed),
            savings_needed_today: today(needed),
            on_track,
            surplus: money.round(balance - needed),
            surplus_today: today(balance - needed),
            contribution_needed,
            earliest_retirement_age: earliest,
            lasts_to_plan_age: s.ran_out.is_none(),
            runs_out_age: s.ran_out.map(|m| age_number(retire, m)),
        });
    }

    // The parts add up to the balance as shown.
    let at = |v: f64, decimals: usize| { let p = 10_f64.powi(decimals as i32); (v * p).round() / p };
    let growth_shown = at(balance, money.shown) - at(savings, money.shown) - at(paid, money.shown);
    if years > 0 {
        report += &format!("\n\nWhere the savings at age {retire} come from\n- Savings today: {}\n- Contributions: {}\n- Growth: {}", money.show(savings), money.show(paid), money.show(growth_shown));
    }

    let mut schedule = Vec::new();
    if step > 0 && largest > 0.0 {
        let mut push = |age: u32, balance: f64| {
            schedule.push(Row { age, balance: money.round(balance), balance_today: money.round(balance / prices(age - current)) });
        };
        for n in (0..=years).filter(|n| n % step == 0 || *n == years) {
            push(current + n, path[n as usize].0);
        }
        if let Some(s) = &spending {
            let last = s.balances.len() as u32 - 1;
            for n in (1..=last).filter(|n| n % step == 0 || *n == last) {
                push(retire + n, s.balances[n as usize]);
                if s.balances[n as usize] == 0.0 {
                    break;
                }
            }
        }
        let cells: Vec<[String; 3]> = std::iter::once(["Age".to_string(), "Savings".to_string(), "In today's money".to_string()])
            .chain(schedule.iter().map(|r| [r.age.to_string(), money.show(r.balance), money.show(r.balance_today)]))
            .collect();
        let width = |i: usize| cells.iter().map(|c| c[i].chars().count()).max().unwrap_or(0).min(80);
        let (a, b, c) = (width(0), width(1), width(2));
        report += "\n\nSavings by age";
        if spending.is_some() {
            report += &format!(", with {}% withdrawn from age {retire}", percent(withdrawal));
        }
        for row in &cells {
            report += &format!("\n{:>a$}  {:>b$}  {:>c$}", row[0], row[1], row[2]);
        }
    }

    let real = |r: f64| {
        let effective = if monthly_compounding { (1.0 + r / 1200.0).powi(12) } else { 1.0 + r / 100.0 };
        percent(((effective / raise - 1.0) * 1e4).round() / 1e2)
    };
    let compounding = if monthly_compounding { "compounded monthly" } else { "as the growth over a full year" };
    let mut assumptions = Vec::new();
    if years > 0 {
        assumptions.push(format!("Return until retirement: {}% a year before inflation, {compounding}; {}% after inflation", percent(annual_return), real(annual_return)));
    }
    assumptions.push(format!("Return in retirement: {}% a year before inflation, {compounding}; {}% after inflation", percent(later_return), real(later_return)));
    assumptions.push(format!("Inflation: {}% a year", percent(inflation)));
    if years > 0 && contribution > 0.0 {
        let raised = if growth > 0.0 { format!("raised {}% every year", percent(growth)) } else { "never raised".into() };
        let yearly = if monthly { format!(" ({} a year)", money.exact(contribution * 12.0)) } else { String::new() };
        assumptions.push(format!("Contributions: {} at the end of every {every}{yearly}, {raised}", money.exact(contribution)));
    }
    assumptions.push(format!("Withdrawals: {}% of the savings in the first year, taken monthly at the start of the month, then raised with inflation once a year", percent(withdrawal)));
    assumptions.push("No taxes, fees, pension or other income. Returns are the same every year; real markets go up and down, so this is an estimate and not a guarantee".into());

    if annual_return > 12.0 && years > 0 {
        notes.push(format!("annual_return: {}% every year is a very optimistic assumption for a long period. Try a lower value too.", percent(annual_return)));
    }
    if years > 0 && annual_return < inflation {
        notes.push("The return is lower than inflation, so the savings lose buying power.".into());
    }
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
    let (balance_out, savings_out, paid_out) = (money.round(balance), money.round(savings), money.round(paid));
    Ok(Projection {
        summary,
        years_to_retirement: years,
        savings_at_retirement: balance_out,
        savings_at_retirement_today: today(balance),
        starting_savings: savings_out,
        total_contributions: paid_out,
        total_growth: money.round(balance_out - savings_out - paid_out),
        income,
        goal,
        currency: money.currency.map(|c| c.unit),
        schedule,
        assumptions,
        notes,
        report,
    })
}
