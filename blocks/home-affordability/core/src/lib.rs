//! The highest home price whose monthly cost stays within two debt-to-income limits:
//! housing alone (front end) and housing plus other debts (back end).
//!
//! With loan L = price - down payment, the monthly cost is L * k + price * (tax + insurance)
//! / 12 + fixed costs, where k = i / (1 - (1 + i)^-n) is the payment of a fixed-rate loan per
//! unit borrowed. That is linear in the price, so it is solved exactly.
mod parse;
#[cfg(test)]
mod tests;

use parse::{plain, Context, Cost, Currency};
pub use parse::{MAX_AMOUNT, MAX_CHARS, MAX_PARTS};
use serde::Serialize;

/// Percent of the price.
pub const DOWN_PERCENT: (f64, f64) = (0.0, 90.0);
pub const YEARS_RANGE: (u32, u32) = (1, 50);
pub const DEFAULT_YEARS: u32 = 30;
/// Percent per year.
pub const MAX_INTEREST: f64 = 100.0;
/// Property tax and insurance, each: percent of the price per year.
pub const MAX_COST_PERCENT: f64 = 10.0;
/// Percent of the loan per year.
pub const MAX_PMI: f64 = 5.0;
/// Percent of income.
pub const LIMIT_RANGE: (f64, f64) = (1.0, 100.0);
pub const FRONT_END: f64 = 28.0;
pub const BACK_END: f64 = 36.0;
/// Mortgage insurance is counted below this down payment, as a part of the price.
const PMI_BELOW: f64 = 0.2;
/// Percent. Lenders rarely accept more.
const HIGH_BACK_END: f64 = 50.0;

/// All fields as text; an empty one is not filled in.
#[derive(Default)]
pub struct Input<'a> {
    pub income: &'a str,
    pub monthly_debts: &'a str,
    pub down_payment: &'a str,
    pub interest_rate: &'a str,
    pub loan_term: &'a str,
    pub property_tax: &'a str,
    pub home_insurance: &'a str,
    pub hoa_fees: &'a str,
    pub pmi_rate: &'a str,
    pub front_end_limit: &'a str,
    pub back_end_limit: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Binding {
    FrontEnd,
    BackEnd,
    Both,
    /// One more unit of price would need mortgage insurance, which does not fit.
    MortgageInsurance,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Monthly {
    pub total: f64,
    pub principal_and_interest: f64,
    pub property_tax: f64,
    pub home_insurance: f64,
    pub hoa_fees: f64,
    pub mortgage_insurance: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Estimate {
    pub summary: String,
    /// False if no price fits the limits; the price is 0 then.
    pub affordable: bool,
    pub max_home_price: f64,
    pub loan_amount: f64,
    pub down_payment: f64,
    pub down_payment_percent: f64,
    /// None if no price fits.
    pub monthly_cost: Option<Monthly>,
    pub binding_limit: Binding,
    /// Per month; None without this limit.
    pub front_end_max_housing: Option<f64>,
    /// Per month, after debts; 0 if the debts are above the limit.
    pub back_end_max_housing: f64,
    pub housing_percent_of_income: f64,
    pub total_debt_percent_of_income: f64,
    pub monthly_income: f64,
    pub monthly_debts: f64,
    pub currency: Option<String>,
    pub notes: Vec<String>,
    #[serde(skip)]
    lines: Vec<String>,
}

/// Halves go up. The detour over 15 digits removes the floating-point error that puts
/// results such as 1.005 just below the half.
fn round(v: f64, decimals: usize) -> f64 {
    let step = 10_f64.powi(decimals as i32);
    let scaled = v * step;
    format!("{scaled:.14e}").parse().unwrap_or(scaled).round() / step
}

/// Down to a whole unit, so that the cost stays within the limit. 399,999.9999999 is 400,000.
fn floor(v: f64) -> f64 {
    let near = v.round();
    if (near - v).abs() <= (v * 4e-15).max(1e-6) { near } else { v.floor() }
}

/// With commas between thousands.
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

fn percent(v: f64) -> String {
    format!("{}%", plain(round(v, 2)))
}

struct Shown(Option<Currency>);

impl Shown {
    fn decimals(&self) -> usize {
        self.0.as_ref().map_or(2, |c| c.decimals)
    }

    fn sign(&self, digits: String) -> String {
        match &self.0 {
            None => digits,
            Some(c) if c.after => format!("{digits} {}", c.unit),
            Some(c) if c.unit.ends_with(|l: char| l.is_ascii_alphabetic()) => format!("{} {digits}", c.unit),
            Some(c) => format!("{}{digits}", c.unit),
        }
    }

    /// With the decimals of the currency.
    fn money(&self, v: f64) -> String {
        let d = self.decimals();
        self.sign(commas(&format!("{:.d$}", round(v, d))))
    }

    /// Without decimals if it is whole.
    fn short(&self, v: f64) -> String {
        let v = round(v, self.decimals());
        if v.fract() == 0.0 { self.sign(commas(&format!("{v:.0}"))) } else { self.money(v) }
    }

    fn round(&self, v: f64) -> f64 {
        round(v, self.decimals())
    }
}

/// What still has to be filled in, if anything.
pub fn missing(input: &Input) -> Option<String> {
    let fields: Vec<&str> = [
        (input.income, "income (before tax, such as 90000/year or 7500/month)"),
        (input.down_payment, "down_payment (such as 60000 or 20%; 0 if there is none)"),
        (input.interest_rate, "interest_rate (of the mortgage per year, such as 6.5%)"),
    ]
    .into_iter()
    .filter_map(|(text, name)| text.trim().is_empty().then_some(name))
    .collect();
    (!fields.is_empty()).then(|| format!("Still needed: {}.", fields.join(", ")))
}

/// Monthly payment per unit borrowed.
fn payment_factor(interest: f64, months: u32) -> f64 {
    let i = interest / 1200.0;
    if i == 0.0 {
        return 1.0 / f64::from(months);
    }
    // ln_1p and exp_m1 stay exact for tiny rates.
    i / -(-f64::from(months) * i.ln_1p()).exp_m1()
}

/// Everything that decides the price.
struct Terms {
    down: Cost,
    /// Payment per unit borrowed.
    loan: f64,
    /// Tax and insurance per month and unit of price.
    by_price: f64,
    /// Tax, insurance and fees that do not depend on the price, per month.
    fixed: f64,
    /// Per month and unit borrowed.
    pmi: f64,
}

impl Terms {
    /// The highest price that costs `budget` a month, and whether mortgage insurance stops it.
    /// `budget` is more than `fixed`.
    fn price(&self, budget: f64) -> (f64, bool) {
        let room = budget - self.fixed;
        match self.down {
            Cost::Percent(p) => {
                let part = 1.0 - p / 100.0;
                let pmi = if p / 100.0 < PMI_BELOW { self.pmi } else { 0.0 };
                (room / (part * (self.loan + pmi) + self.by_price), false)
            }
            // Tax and insurance alone use up the budget before the price reaches the down payment.
            Cost::Amount(down) if room < down * self.by_price => (room / self.by_price, false),
            Cost::Amount(down) => {
                let without = (room + down * self.loan) / (self.loan + self.by_price);
                let edge = down / PMI_BELOW;
                if self.pmi == 0.0 || without <= edge {
                    return (without, false);
                }
                let loan = self.loan + self.pmi;
                let with = (room + down * loan) / (loan + self.by_price);
                if with > edge { (with, false) } else { (edge, true) }
            }
        }
    }
}

fn split(cost: Option<Cost>) -> (f64, f64) {
    match cost {
        None => (0.0, 0.0),
        Some(Cost::Amount(a)) => (a, 0.0),
        Some(Cost::Percent(p)) => (0.0, p / 1200.0),
    }
}

pub fn calculate(input: &Input) -> Result<Estimate, String> {
    if let Some(text) = missing(input) {
        return Err(text);
    }
    let mut context = Context::default();
    let c = &mut context;
    let income = parse::income(input.income, c)?.ok_or("income is missing.")?;
    let debts_given = parse::per_month("monthly_debts", input.monthly_debts, c)?;
    let down = parse::down_payment(input.down_payment, c)?.ok_or("down_payment is missing.")?;
    let interest = parse::interest_rate(input.interest_rate, c)?.ok_or("interest_rate is missing.")?;
    let months = parse::loan_term(input.loan_term, c)?;
    let tax = parse::yearly_cost("property_tax", input.property_tax, c)?;
    let insurance = parse::yearly_cost("home_insurance", input.home_insurance, c)?;
    let hoa = parse::per_month("hoa_fees", input.hoa_fees, c)?.unwrap_or(0.0);
    let pmi_given = parse::pmi_rate(input.pmi_rate, c)?;
    let front = parse::limit("front_end_limit", input.front_end_limit, FRONT_END, c)?;
    let back = parse::limit("back_end_limit", input.back_end_limit, BACK_END, c)?.unwrap_or(BACK_END);
    let Context { currency, mut notes } = context;
    let shown = Shown(currency);
    let debts = debts_given.unwrap_or(0.0);

    let front_room = front.map(|f| income * f / 100.0);
    let back_total = income * back / 100.0;
    let back_room = back_total - debts;
    let same = front_room.is_some_and(|f| (f - back_room).abs() <= income * 1e-9);
    let budget = front_room.map_or(back_room, |f| f.min(back_room));
    let limit = match front_room {
        _ if same => Binding::Both,
        Some(f) if f < back_room => Binding::FrontEnd,
        _ => Binding::BackEnd,
    };

    let (tax_fixed, tax_part) = split(tax);
    let (insurance_fixed, insurance_part) = split(insurance);
    let terms = Terms {
        down,
        loan: payment_factor(interest, months),
        by_price: tax_part + insurance_part,
        fixed: tax_fixed + insurance_fixed + hoa,
        pmi: pmi_given.unwrap_or(0.0) / 1200.0,
    };
    // Without the tolerance, floating-point noise could leave room for a home of 0.
    let (price, stopped) = if budget - terms.fixed > income * 1e-12 { terms.price(budget) } else { (0.0, false) };
    let price = floor(price);

    if debts_given.is_none() {
        notes.push("No debts were entered, so none are counted. Loan, card and support payments lower the price.".into());
    }
    let left_out: Vec<&str> = [(tax.is_none(), "property tax (property_tax)"), (insurance.is_none(), "home insurance (home_insurance)")].into_iter().filter_map(|(is_missing, name)| is_missing.then_some(name)).collect();
    if !left_out.is_empty() {
        notes.push(format!("Not counted, because nothing was entered: {}. Lenders do count it, so the real price is lower.", left_out.join(" and ")));
    }
    if back > HIGH_BACK_END {
        notes.push(format!("A back-end limit of {} is more than lenders usually accept.", percent(back)));
    }

    let counted = {
        let mut lines = vec![String::new(), "Counted with:".into()];
        lines.push(format!("- Income before tax: {} per month ({} per year)", shown.short(income), shown.short(income * 12.0)));
        lines.push(format!("- Debts: {} per month", shown.short(debts)));
        lines.push(format!("- Down payment: {}", match down { Cost::Amount(a) => shown.short(a), Cost::Percent(p) => format!("{} of the price", plain(p) + "%") }));
        let term = if months % 12 == 0 { format!("{} year{}", months / 12, if months == 12 { "" } else { "s" }) } else { format!("{months} months") };
        lines.push(format!("- Loan: {term} at a fixed {}% a year", plain(interest)));
        for (name, cost) in [("Property tax", tax), ("Home insurance", insurance)] {
            lines.push(match cost {
                None => format!("- {name}: not counted"),
                Some(Cost::Amount(a)) => format!("- {name}: {} per year, whatever the price", shown.short(a * 12.0)),
                Some(Cost::Percent(p)) => format!("- {name}: {}% of the price per year", plain(p)),
            });
        }
        if let Some(p) = pmi_given.filter(|p| *p > 0.0) {
            lines.push(format!("- Mortgage insurance: {}% of the loan per year, only if the down payment is under 20%", plain(p)));
        }
        lines.push(format!("- Limits: {}{}% for housing plus debts", front.map_or(String::new(), |f| format!("{}% of income for housing, ", plain(f))), plain(back)));
        lines
    };

    let mut result = Estimate {
        summary: String::new(),
        affordable: price > 0.0,
        max_home_price: price,
        loan_amount: 0.0,
        down_payment: 0.0,
        down_payment_percent: 0.0,
        monthly_cost: None,
        binding_limit: limit,
        front_end_max_housing: front_room.map(|f| shown.round(f)),
        back_end_max_housing: shown.round(back_room.max(0.0)),
        housing_percent_of_income: 0.0,
        total_debt_percent_of_income: round(debts / income * 100.0, 2),
        monthly_income: shown.round(income),
        monthly_debts: shown.round(debts),
        currency: shown.0.as_ref().map(|c| c.unit.clone()),
        notes: Vec::new(),
        lines: Vec::new(),
    };

    if price <= 0.0 {
        let share = format!("{} of {}", percent(back), shown.short(income));
        let reason = if back_room <= income * 1e-12 {
            let over = debts - back_total;
            let fall = if shown.round(over) > 0.0 { format!("They would have to fall by more than {} a month.", shown.money(over)) } else { "They would have to fall.".into() };
            format!("Debts of {} a month use up the whole back-end limit of {} a month ({share}), so nothing is left for housing. {fall} Enter monthly payments, not what is still owed.", shown.money(debts), shown.money(back_total))
        } else if terms.fixed > 0.0 {
            format!("The limits leave {} a month for housing, but the HOA fees, property tax and insurance entered as amounts already cost {} a month.", shown.money(budget), shown.money(terms.fixed))
        } else {
            format!("The limits leave only {} a month for housing. Check the income and its period.", shown.money(budget))
        };
        result.summary = format!("No home price fits these limits. {reason}");
        result.lines = vec!["No home price fits these limits".into(), String::new(), reason];
        result.lines.extend(counted);
        result.notes = notes;
        return Ok(result);
    }

    // From the whole price, so that the parts match any mortgage calculator.
    let down_paid = match down {
        Cost::Amount(a) => a.min(price),
        Cost::Percent(p) => price * p / 100.0,
    };
    let loan = price - down_paid;
    let down_percent = match down {
        Cost::Amount(_) => down_paid / price * 100.0,
        Cost::Percent(p) => p,
    };
    // As in `Terms::price`: exactly 20% does not count as below.
    let below = loan > 0.0 && down_percent < PMI_BELOW * 100.0 - 1e-9;
    let repay = loan * terms.loan;
    let tax_cost = tax_fixed + price * tax_part;
    let insurance_cost = insurance_fixed + price * insurance_part;
    let pmi = if below { loan * terms.pmi } else { 0.0 };
    let total = repay + tax_cost + insurance_cost + hoa + pmi;
    let binding = if stopped { Binding::MortgageInsurance } else { limit };

    if below && pmi_given.is_none() {
        notes.push(format!("The down payment is {} of the price. Below 20% most lenders ask for mortgage insurance, which lowers the price. Enter its yearly rate in pmi_rate to count it.", percent(down_percent)));
    }
    let entered_down = match down { Cost::Amount(a) => a, Cost::Percent(_) => down_paid };
    if loan <= 0.0 {
        notes.push(format!("At this price no loan is needed: {} of the down payment of {} is enough. A higher price would push its tax, insurance and fees over the limit.", shown.short(down_paid), shown.short(entered_down)));
    }

    let front_text = front.zip(front_room).map(|(f, room)| format!("{} of {} = {} a month for housing", percent(f), shown.short(income), shown.money(room)));
    let back_text = format!("{} of {} = {}, minus {} of debts = {} a month for housing", percent(back), shown.short(income), shown.money(back_total), shown.short(debts), shown.money(back_room));
    let name = match binding {
        Binding::FrontEnd => "the front-end limit (housing alone)",
        Binding::BackEnd => "the back-end limit (housing plus debts)",
        Binding::Both => "both limits, which allow the same",
        Binding::MortgageInsurance => "the 20% down payment",
    };
    let mut lines = vec![
        format!("Highest home price: {}", shown.short(price)),
        format!("Loan: {} after a down payment of {} ({})", shown.short(loan), shown.short(down_paid), percent(down_percent)),
        format!("Monthly housing cost: {} ({} of income; with debts {})", shown.money(total), percent(total / income * 100.0), percent((total + debts) / income * 100.0)),
        String::new(),
        format!("What sets the price: {name}"),
    ];
    lines.extend(front_text.map(|t| format!("- Front end: {t}")));
    lines.push(format!("- Back end: {back_text}"));
    if stopped {
        lines.push("- A higher price would make the down payment less than 20%, and the mortgage insurance on top would not fit the limits".into());
    }
    lines.push(String::new());
    lines.push("Monthly housing cost:".into());
    lines.push(format!("- Loan payment (principal and interest): {}", shown.money(repay)));
    for (label, value) in [("Property tax", tax_cost), ("Home insurance", insurance_cost), ("HOA fees", hoa), ("Mortgage insurance", pmi)] {
        if value > 0.0 {
            lines.push(format!("- {label}: {}", shown.money(value)));
        }
    }
    lines.extend(counted);

    result.summary = format!(
        "Highest home price: {}, with a loan of {} and a down payment of {}. Housing costs {} a month, {} of income. The price is set by {name}. An estimate, not a lender's decision.",
        shown.short(price), shown.short(loan), shown.short(down_paid), shown.money(total), percent(total / income * 100.0)
    );
    result.loan_amount = shown.round(loan);
    result.down_payment = shown.round(down_paid);
    result.down_payment_percent = round(down_percent, 2);
    result.housing_percent_of_income = round(total / income * 100.0, 2);
    result.total_debt_percent_of_income = round((total + debts) / income * 100.0, 2);
    result.binding_limit = binding;
    result.monthly_cost = Some(Monthly {
        total: shown.round(total),
        principal_and_interest: shown.round(repay),
        property_tax: shown.round(tax_cost),
        home_insurance: shown.round(insurance_cost),
        hoa_fees: shown.round(hoa),
        mortgage_insurance: shown.round(pmi),
    });
    result.lines = lines;
    result.notes = notes;
    Ok(result)
}

impl Estimate {
    /// The result as text, for the page.
    pub fn report(&self) -> String {
        let mut text = self.lines.join("\n");
        if !self.notes.is_empty() {
            text += "\n\nNotes:";
            for note in &self.notes {
                text += &format!("\n- {note}");
            }
        }
        text + "\n\nThis is an estimate, not a lender's decision."
    }
}
