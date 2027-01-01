//! Year-by-year depreciation schedule of one asset.
//!
//! Amounts are whole cents in the result. In between they are fixed-point numbers with 15 more
//! digits, so that no binary rounding reaches the cents.

mod number;
#[cfg(test)]
mod tests;

pub use number::{MAX_CHARS, MAX_FACTOR, MAX_INT_DIGITS, MAX_LIST_CHARS, MAX_YEARS};
use number::{money_text, units_text, MONTH, UNIT, YEAR};
use serde::Serialize;

pub const METHODS: [&str; 6] = ["straight_line", "declining_balance", "sum_of_years_digits", "units_of_production", "macrs", "excel_db"];

/// Years, if the method needs a useful life and none was given.
pub const DEFAULT_LIFE: i128 = 10;

/// Every field as text. Empty means: not given.
#[derive(Clone, Copy, Default)]
pub struct Input<'a> {
    pub cost: &'a str,
    pub salvage_value: &'a str,
    pub method: &'a str,
    pub useful_life: &'a str,
    pub factor: &'a str,
    pub switch_to_straight_line: &'a str,
    pub recovery_period: &'a str,
    pub total_units: &'a str,
    pub units_per_year: &'a str,
    pub first_year_months: &'a str,
    pub start_year: &'a str,
}

#[derive(Debug, Serialize)]
pub struct Year {
    pub year: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_year: Option<i32>,
    pub depreciation: f64,
    pub accumulated_depreciation: f64,
    /// At the end of the year.
    pub book_value: f64,
    pub rate: String,
}

#[derive(Debug, Serialize)]
pub struct Schedule {
    pub summary: String,
    pub method: &'static str,
    pub cost: f64,
    /// Null for macrs, which ignores it.
    pub salvage_value: Option<f64>,
    pub depreciable_amount: f64,
    pub rate: String,
    pub years: Vec<Year>,
    pub total_depreciation: f64,
    pub final_book_value: f64,
    /// What the method leaves above the salvage value.
    pub not_depreciated: f64,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Schedule {
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// Parts of a cent.
const S: i128 = 1_000_000_000_000_000;

/// a * num / den, to the nearest part. Divides first: a can have 30 digits.
fn muldiv(a: i128, num: i128, den: i128) -> i128 {
    a / den * num + (a % den * num + den / 2) / den
}

/// Half a cent goes up, also if it was calculated as just below.
fn to_cents(x: i128) -> i128 {
    (x + S / 2 + S / 1_000_000) / S
}

fn dollars(cents: i128) -> f64 {
    cents as f64 / 100.0
}

/// num / den as a percentage with at most 4 decimals.
fn percent(num: i128, den: i128) -> String {
    format!("{}%", units_text((num * 200 * UNIT + den) / (2 * den)))
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// One year before rounding.
struct Row {
    amount: i128,
    rate: String,
}

/// What a method gives.
struct Plan {
    rows: Vec<Row>,
    /// The rate for the whole schedule, in words.
    rate: String,
    /// The row that was cut at the salvage value, and what it would have been.
    cut: Option<(usize, i128)>,
    /// The first row with straight line.
    switched: Option<usize>,
    notes: Vec<String>,
}

impl Plan {
    fn new(rows: Vec<Row>, rate: String) -> Plan {
        Plan { rows, rate, cut: None, switched: None, notes: Vec::new() }
    }
}

/// The part of each year in which the asset is in use.
fn lengths(life: i128, first: i128) -> Vec<i128> {
    let mut out = vec![life.min(first)];
    let mut left = life - out[0];
    while left > 0 {
        out.push(left.min(YEAR));
        left -= left.min(YEAR);
    }
    out
}

/// "20%", or "20% × 6/12" for a part of a year.
fn part(rate: &str, length: i128) -> String {
    if length == YEAR { rate.to_string() } else { format!("{rate} × {}/12", units_text((length * UNIT + MONTH / 2) / MONTH)) }
}

fn years_text(life: i128) -> String {
    let n = units_text((life * UNIT + YEAR / 2) / YEAR);
    format!("{n} year{}", if n == "1" { "" } else { "s" })
}

fn straight_line(base: i128, life: i128, first: i128) -> Plan {
    let rate = percent(YEAR, life);
    let rows = lengths(life, first).into_iter().map(|l| Row { amount: muldiv(base * S, l, life), rate: part(&rate, l) }).collect();
    let text = format!("{rate} of the cost minus the salvage value per year ({})", money_text(to_cents(muldiv(base * S, YEAR, life))));
    Plan::new(rows, text)
}

/// The rate per year is num / den, at most 1. Calculated per year of use, from the day the asset
/// is first used, and then divided over the book years, as Excel's VDB does with parts of years.
fn declining(cost: i128, salvage: i128, life: i128, first: i128, (num, den): (i128, i128), switch: bool) -> Plan {
    let rate = percent(num, den);
    let (mut book, floor) = (cost * S, salvage * S);
    let mut plan = Plan::new(Vec::new(), format!("{rate} of the book value per year"));
    // Start, length and amount of each year of use
    let mut uses = Vec::new();
    for (i, length) in lengths(life, YEAR).into_iter().enumerate() {
        let start = i as i128 * YEAR;
        let available = book - floor;
        let declining = muldiv(book, num * length, den * YEAR);
        let linear = muldiv(available, length, life - start);
        let amount = if available > 0 && switch && (plan.switched.is_some() || linear >= declining) {
            plan.switched.get_or_insert(i);
            linear
        } else {
            // Less than a small part of a cent is only rounding.
            if declining - available > S / 1_000_000 && available > 0 {
                plan.cut = Some((i, declining));
            }
            declining.min(available)
        };
        book -= amount;
        uses.push((start, length, amount));
    }
    let (mut book, mut from) = (cost * S, 0);
    for (i, length) in lengths(life, first).into_iter().enumerate() {
        let to = from + length;
        let mut amount = 0;
        for (start, used, all) in &uses {
            let overlap = to.min(start + used) - from.max(*start);
            if overlap > 0 {
                amount += muldiv(*all, overlap, *used);
            }
        }
        let text = match plan.switched {
            _ if amount == 0 => "-".to_string(),
            Some(s) if from >= s as i128 * YEAR => "straight line".into(),
            Some(s) if to > s as i128 * YEAR => "partly straight line".into(),
            _ if i == 0 && plan.cut.map_or(true, |c| c.0 > 0) => part(&rate, length),
            _ => percent(amount / 1000, book / 1000),
        };
        book -= amount;
        from = to;
        plan.rows.push(Row { amount, rate: text });
    }
    plan
}

/// Excel's DB: the rate is in thousandths. Every year takes the rate of the book value at its
/// start, also the part of a year at the end.
fn excel_db(cost: i128, salvage: i128, life: i128, first: i128, rate: i128) -> Plan {
    let text = percent(rate, 1000);
    let mut book = cost * S;
    let mut plan = Plan::new(Vec::new(), format!("{text} of the book value per year"));
    for (i, length) in lengths(life, first).into_iter().enumerate() {
        let available = book - salvage * S;
        let amount = muldiv(book, rate * length, 1000 * YEAR);
        if amount > available && available > 0 {
            plan.cut = Some((i, amount));
        }
        let amount = amount.min(available);
        book -= amount;
        plan.rows.push(Row { amount, rate: if amount == 0 { "-".into() } else { part(&text, length) } });
    }
    plan
}

fn sum_of_years_digits(base: i128, life: i128, months: i128) -> Plan {
    let n = life / YEAR;
    let sum = n * (n + 1) / 2;
    let digit = |y: i128| if (1..=n).contains(&y) { n - y + 1 } else { 0 };
    let rows = (1..=n + i128::from(months < 12))
        .map(|y| {
            let weight = months * digit(y) + (12 - months) * digit(y - 1);
            Row { amount: muldiv(base * S, weight, 12 * sum), rate: format!("{}/{sum}", units_text((weight * UNIT + 6) / 12)) }
        })
        .collect();
    Plan::new(rows, format!("{n}/{sum} of the cost minus the salvage value for the first full year of use, then {}", if n == 1 { "nothing".to_string() } else { format!("{}/{sum} and so on", n - 1) }))
}

/// Units that are possible in each year, and the total for the life of the asset.
fn read_units(input: &Input, notes: &mut Vec<String>) -> Result<(Vec<i128>, i128), String> {
    let (list_field, total_field) = ("units_per_year", "total_units");
    let items = number::unit_list(list_field, input.units_per_year)?;
    if items.iter().all(|i| i.is_empty()) {
        return Err(format!("{list_field}: this method needs the units of each year, such as 1500; 1200; 1000, or one number if every year is the same."));
    }
    let mut readings = Vec::new();
    let mut units = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let name = if items.len() > 1 { format!("{list_field}, year {}", i + 1) } else { list_field.to_string() };
        units.push(number::units(&name, item, &mut readings)?);
    }
    // One example of a reading is enough; the table shows all numbers.
    notes.extend(readings.into_iter().take(1));
    let sum: i128 = units.iter().sum();
    if sum == 0 {
        return Err(format!("{list_field}: at least one year needs more than 0 units."));
    }
    let total = if input.total_units.trim().is_empty() { None } else { Some(number::units(total_field, input.total_units, notes)?) };
    match total {
        Some(0) => Err(format!("{total_field}: it must be above 0. Enter all the units the asset can make in its life.")),
        None if units.len() == 1 => Err(format!("{total_field}: this is needed if units_per_year is one number. Enter all the units the asset can make in its life, such as 100000.")),
        None => {
            notes.push(format!("{total_field} was not given, so the asset is taken to last exactly the {} units of the listed years.", units_text(sum)));
            Ok((units, sum))
        }
        Some(total) if units.len() == 1 => {
            let years = (total + sum - 1) / sum;
            if years > MAX_YEARS as i128 {
                return Err(format!("With {} units a year, {} units take {years} years. At most {MAX_YEARS} years are possible. Check units_per_year and total_units.", units_text(sum), units_text(total)));
            }
            notes.push(format!("{list_field} is one number, so every year has {} units until the total is reached. For different years enter a list, such as 1500; 1200.", units_text(sum)));
            Ok((vec![sum; years as usize], total))
        }
        Some(total) => Ok((units, total)),
    }
}

fn units_of_production(base: i128, units: &[i128], total: i128) -> Plan {
    let mut left = total;
    let mut rows = Vec::with_capacity(units.len());
    let mut over = None;
    for (i, &u) in units.iter().enumerate() {
        let used = u.min(left);
        if used < u && over.is_none() {
            over = Some((i, used));
        }
        left -= used;
        rows.push(Row { amount: muldiv(base * S, used, total), rate: if used < u { format!("{} of {} units", units_text(used), units_text(u)) } else { format!("{} units", units_text(u)) } });
    }
    // To 6 decimals: a unit often costs less than a cent.
    let micro = muldiv(base * 10_000 * UNIT, 1, total);
    let per_unit = match format!("{:06}", micro % 1_000_000).trim_end_matches('0') {
        "" => units_text(micro / 1_000_000 * UNIT),
        f => format!("{}.{f}", units_text(micro / 1_000_000 * UNIT)),
    };
    let mut plan = Plan::new(rows, format!("{per_unit} per unit (cost minus salvage value, divided by {} units)", units_text(total)));
    if over.is_some() {
        plan.notes.push(format!("The units add up to more than the total of {}. Only units up to that total count, so that the book value does not fall below the salvage value.", units_text(total)));
    }
    plan
}

/// Table A-1 of IRS Publication 946: 200% declining balance (150% for 15 and 20 years) with a
/// switch to straight line and half a year in the first and last year. Every percentage is
/// rounded before the next one is calculated, which gives exactly the printed table. The unit
/// is 0.001%.
fn macrs_percentages(period: i128) -> Vec<i128> {
    let (num, step) = match period {
        15 => (3, 10),
        20 => (3, 1),
        _ => (4, 10),
    };
    let mut left = 100_000;
    (0..=period)
        .map(|i| {
            // In half years
            let (length, rest) = (if i == 0 || i == period { 1 } else { 2 }, if i == 0 { 2 * period } else { 2 * (period - i) + 1 });
            // num / 2 / period per year
            let (declining, linear) = ((left * num * length, 4 * period), (left * length, rest));
            let (n, d) = if declining.0 * linear.1 >= linear.0 * declining.1 { declining } else { linear };
            let rounded = (2 * n + d * step) / (2 * d * step) * step;
            left -= rounded;
            rounded
        })
        .collect()
}

fn macrs(cost: i128, period: i128) -> Plan {
    let rows = macrs_percentages(period)
        .into_iter()
        .map(|p| Row { amount: muldiv(cost * S, p, 100_000), rate: if period == 20 { format!("{}.{:03}%", p / 1000, p % 1000) } else { format!("{}.{:02}%", p / 1000, p % 1000 / 10) } })
        .collect();
    let mut plan = Plan::new(rows, format!("{}% declining balance over {period} years with a switch to straight line, half-year convention", if period >= 15 { 150 } else { 200 }));
    plan.notes.push(format!("The percentages are those of IRS Publication 946, Table A-1. That table rounds them so that they add up to 100%, so unrounded formulas differ slightly. Half a year counts in the first year and half in the last, so the schedule has {} years.", period + 1));
    plan.notes.push("Not included: the mid-quarter convention, which is required if more than 40% of the year's purchases were placed in service in its last 3 months, and Section 179 and bonus depreciation. This is not tax advice.".into());
    plan
}

/// The rate of Excel's DB function in thousandths: 1 - (salvage / cost)^(1 / life), rounded.
fn excel_rate(cost: i128, salvage: i128, years: i128) -> i128 {
    let rate = 1.0 - (salvage as f64 / cost as f64).powf(1.0 / years as f64);
    (rate * 1000.0).round() as i128
}

fn flag(text: &str) -> Result<bool, String> {
    match text.trim().to_lowercase().as_str() {
        "" | "false" | "no" | "0" | "off" => Ok(false),
        "true" | "yes" | "1" | "on" => Ok(true),
        _ => Err(format!("switch_to_straight_line: \"{}\" is not possible. Use true or false.", number::shorten(text.trim()))),
    }
}

/// Fields that only some methods use.
fn given(input: &Input, switch: bool) -> Vec<&'static str> {
    let fields = [
        ("useful_life", input.useful_life),
        ("factor", input.factor),
        ("switch_to_straight_line", if switch { "true" } else { "" }),
        ("recovery_period", input.recovery_period),
        ("total_units", input.total_units),
        ("units_per_year", input.units_per_year),
        ("first_year_months", input.first_year_months),
    ];
    fields.iter().filter(|(_, v)| !v.trim().is_empty()).map(|(name, _)| *name).collect()
}

fn method(input: &Input, given: &[&str]) -> Result<&'static str, String> {
    let text = number::trimmed("method", input.method)?;
    if text.is_empty() {
        // Without this, a forgotten method would quietly give straight line.
        let other = given.iter().find(|f| !matches!(**f, "useful_life" | "first_year_months"));
        return match other {
            Some(f) => Err(format!("method: this is missing, and {f} is not for straight line. Use one of: {}.", METHODS.join(", "))),
            None => Ok("straight_line"),
        };
    }
    let name = text.to_lowercase().replace([' ', '-'], "_");
    METHODS.into_iter().find(|m| *m == name).ok_or_else(|| {
        let hint = if name.contains("double") || name.contains("ddb") || name.contains("150") { " For double-declining balance use declining_balance with factor 2, and for 150% use factor 1.5." } else { "" };
        format!("method: \"{}\" is not possible. Use one of: {}.{hint}", number::shorten(text), METHODS.join(", "))
    })
}

fn title(method: &str) -> &'static str {
    match method {
        "straight_line" => "Straight line",
        "declining_balance" => "Declining balance",
        "sum_of_years_digits" => "Sum of the years' digits",
        "units_of_production" => "Units of production",
        "macrs" => "MACRS",
        _ => "Excel's DB function",
    }
}

pub fn calculate(input: &Input) -> Result<Schedule, String> {
    let switch = flag(input.switch_to_straight_line)?;
    let given = given(input, switch);
    let method = method(input, &given)?;
    let mut notes = Vec::new();

    let mut currency = None;
    let cost = number::money("cost", input.cost, &mut currency, &mut notes)?.ok_or("cost: no cost was given. Enter what the asset cost, such as 30000.")?;
    if cost == 0 {
        return Err("cost: it must be above 0. Enter what the asset cost, such as 30000.".into());
    }
    let salvage = read_salvage(input.salvage_value, cost, &mut currency, &mut notes)?;
    let start = number::start_year(input.start_year)?;
    let label = |i: usize| match start {
        Some(y) => format!("year {} ({})", i + 1, y + i as i32),
        None => format!("year {}", i + 1),
    };

    let is_macrs = method == "macrs";
    if is_macrs && salvage > 0 {
        notes.push(format!("MACRS ignores the salvage value, so {} is not used: the whole cost is depreciated.", money_text(salvage)));
    }
    if !is_macrs && salvage > cost {
        return Err(format!("salvage_value: {} is more than the cost of {}. The salvage value is what the asset is still worth after its useful life, so it cannot be above the cost.", money_text(salvage), money_text(cost)));
    }
    let salvage = if is_macrs { 0 } else { salvage };
    let base = cost - salvage;

    let uses: &[&str] = match method {
        "straight_line" | "sum_of_years_digits" | "excel_db" => &["useful_life", "first_year_months"],
        "declining_balance" => &["useful_life", "first_year_months", "factor", "switch_to_straight_line"],
        "units_of_production" => &["total_units", "units_per_year"],
        _ => &["recovery_period"],
    };
    let unused: Vec<&str> = given.iter().copied().filter(|f| !uses.contains(f)).collect();

    let plan = match method {
        "units_of_production" => {
            let (units, total) = read_units(input, &mut notes)?;
            units_of_production(base, &units, total)
        }
        "macrs" => macrs(cost, number::recovery(input.recovery_period)?),
        _ => by_life(input, method, switch, cost, salvage, &mut notes)?,
    };

    // Rounding to cents
    let whole_years = method == "excel_db" || matches!(number::months(input.first_year_months, &mut Vec::new()), Ok(None | Some(12)));
    let remainder = base * S - plan.rows.iter().map(|r| r.amount).sum::<i128>();
    let complete = remainder < S / 2;
    let last = plan.rows.iter().rposition(|r| r.amount > S / 1_000_000);
    let (mut left, mut cents) = (base, Vec::with_capacity(plan.rows.len()));
    for (i, row) in plan.rows.iter().enumerate() {
        let own = to_cents(row.amount);
        let amount = if complete && Some(i) == last { left } else { own.min(left) };
        let cut = plan.cut.filter(|(year, _)| *year == i);
        if let Some((_, calculated)) = cut.filter(|_| whole_years) {
            notes.push(format!("In {} the calculated {} was cut to {}, because the book value may not fall below the salvage value.", label(i), money_text(to_cents(calculated)), money_text(amount)));
        } else if cut.is_some() {
            notes.push(format!("From {} the depreciation is less than the rate gives. Each year of use, counted from the first month, is calculated first, may not end below the salvage value, and is then divided over two book years. Applying the rate to each book year instead gives other amounts at the end, with the same total.", label(i)));
        }
        if amount != own && complete && Some(i) == last && !(whole_years && cut.is_some()) {
            notes.push(format!("Every year is rounded to cents. The last depreciation, in {}, is {} instead of {}, so that the total is exact.", label(i), money_text(amount), money_text(own)));
        }
        left -= amount;
        cents.push(amount);
    }

    notes.extend(plan.notes);
    if base == 0 {
        notes.push("The salvage value is equal to the cost, so there is nothing to depreciate.".into());
    }
    if let Some(i) = plan.switched {
        notes.push(format!("Straight line is used from {} on, because from then it gives at least as much as the declining balance.", label(i)));
    }
    if let Some(i) = last.filter(|i| complete && i + 1 < plan.rows.len()) {
        notes.push(format!("The asset is fully depreciated in {}, before the end of the schedule.", label(i)));
    }
    if left > 0 {
        let above = if salvage > 0 { " above the salvage value" } else { "" };
        notes.push(match method {
            "declining_balance" => format!("After {}, {}{above} is not depreciated: a declining balance does not end at the salvage value by itself. Set switch_to_straight_line to true to depreciate all of it.", label(cents.len() - 1), money_text(left)),
            "excel_db" => format!("After {}, {}{above} is not depreciated. Excel's DB has this difference too, because of its rounded rate{}.", label(cents.len() - 1), money_text(left), if given.contains(&"first_year_months") { " and the partial years" } else { "" }),
            _ => format!("After {}, {}{above} is not depreciated yet, because not all of total_units are used.", label(cents.len() - 1), money_text(left)),
        });
    }
    if !unused.is_empty() {
        let why = if is_macrs && unused.contains(&"first_year_months") { ". The half-year convention counts half a year, whatever the month" } else { "" };
        notes.push(format!("Not used by this method: {}{why}.", unused.join(", ")));
    }

    let mut accumulated = 0;
    let years: Vec<Year> = cents
        .iter()
        .zip(&plan.rows)
        .enumerate()
        .map(|(i, (c, row))| {
            accumulated += c;
            Year {
                year: i + 1,
                calendar_year: start.map(|y| y + i as i32),
                depreciation: dollars(*c),
                accumulated_depreciation: dollars(accumulated),
                book_value: dollars(cost - accumulated),
                rate: row.rate.clone(),
            }
        })
        .collect();

    let end = if left == 0 && salvage > 0 { ", the salvage value" } else { "" };
    let summary = format!(
        "{}: {} in {}, {} in total over {}. The book value at the end is {}{end}.",
        title(method),
        money_text(cents[0]),
        label(0),
        money_text(accumulated),
        plural(cents.len(), "year"),
        money_text(cost - accumulated),
    );
    let mut report = format!("{summary}\n\nCost: {}\n", money_text(cost));
    if !is_macrs {
        report += &format!("Salvage value: {}\nTo depreciate: {}\n", money_text(salvage), money_text(base));
    }
    report += &format!("Rate: {}\n\n", plan.rate);
    report += &table(&cents, &plan.rows, cost, start);
    if !notes.is_empty() {
        report += &format!("\n\nNotes:\n- {}", notes.join("\n- "));
    }
    Ok(Schedule {
        summary,
        method,
        cost: dollars(cost),
        salvage_value: (!is_macrs).then(|| dollars(salvage)),
        depreciable_amount: dollars(base),
        rate: plan.rate,
        years,
        total_depreciation: dollars(accumulated),
        final_book_value: dollars(cost - accumulated),
        not_depreciated: dollars(left),
        notes,
        report,
    })
}

/// The methods that spread the cost over a useful life.
fn by_life(input: &Input, method: &str, switch: bool, cost: i128, salvage: i128, notes: &mut Vec<String>) -> Result<Plan, String> {
    let life = match number::life(input.useful_life, notes)? {
        Some(life) => life,
        None => {
            notes.insert(0, format!("useful_life was not given, so {DEFAULT_LIFE} years were used. It decides the result: enter the real one."));
            DEFAULT_LIFE * YEAR
        }
    };
    let months = number::months(input.first_year_months, notes)?.unwrap_or(12);
    let first = months * MONTH;
    let whole = life % YEAR == 0;
    let mut plan = match method {
        "straight_line" => straight_line(cost - salvage, life, first),
        "declining_balance" => {
            let factor = number::factor(input.factor, notes)?;
            if life < YEAR {
                return Err("useful_life: a declining balance needs at least 1 year. Use straight_line for a shorter life.".into());
            }
            // factor / life in years
            let (num, den) = (factor * YEAR, UNIT * life);
            let mut plan = declining(cost, salvage, life, first, (num.min(den), den), switch);
            plan.rate = format!("{} (factor {} divided by {})", plan.rate, units_text(factor), years_text(life));
            if num > den {
                plan.notes.push("The factor is larger than the useful life, so the rate is limited to 100% a year.".into());
            }
            plan
        }
        "sum_of_years_digits" => {
            if !whole {
                return Err(format!("useful_life: {} is not a whole number of years. The sum of the years' digits is 1 + 2 + 3 and so on up to the life, so it needs whole years. Use straight_line or declining_balance, or round the life.", years_text(life)));
            }
            sum_of_years_digits(cost - salvage, life, months)
        }
        _ => {
            if !whole {
                return Err(format!("useful_life: {} is not a whole number of years. Excel's DB works with whole periods. Use declining_balance, or round the life.", years_text(life)));
            }
            let years = life / YEAR;
            let rate = excel_rate(cost, salvage, years);
            let mut plan = excel_db(cost, salvage, life, first, rate);
            plan.rate = format!("{}: 1 - (salvage / cost)^(1 / {years}), rounded to 3 decimals as in Excel", plan.rate);
            if salvage == 0 {
                plan.notes.push("With a salvage value of 0 the rate of Excel's DB is 100%. Another method, or a small salvage value, spreads the cost.".into());
            } else if rate == 0 && salvage < cost {
                plan.notes.push("The rate of Excel's DB rounds to 0 here, so it gives no depreciation at all. Use another method.".into());
            }
            if plan.cut.is_some() && salvage > 0 {
                plan.notes.push("Excel's DB does not stop at the salvage value: it gives the amount before the cut, and its rounded rate ends slightly below the salvage value.".into());
            }
            plan
        }
    };
    if months < 12 {
        let extra = if plan.rows.len() as i128 > (life + YEAR - 1) / YEAR { ". The rest moves to an extra year at the end" } else { "" };
        plan.notes.insert(0, format!("The first year counts {months} of 12 months{extra}. {months} is the number of months in use, not the month of the year."));
    }
    Ok(plan)
}

/// An amount, or a percentage of the cost.
fn read_salvage(text: &str, cost: i128, currency: &mut Option<String>, notes: &mut Vec<String>) -> Result<i128, String> {
    let field = "salvage_value";
    let text = number::trimmed(field, text)?;
    let shown = number::shorten(text);
    if let Some(body) = text.strip_suffix('%') {
        let plain = body.trim().replacen(',', ".", 1);
        let share = plain.parse::<f64>().ok().filter(|p| plain.bytes().all(|b| b.is_ascii_digit() || b == b'.') && (0.0..=100.0).contains(p));
        let share = share.ok_or_else(|| format!("{field}: \"{shown}\" is not a percentage from 0% to 100% of the cost. Enter an amount, such as 5000, or a percentage such as 10%."))?;
        let value = to_cents(muldiv(cost * S, (share * 1e6).round() as i128, 100_000_000));
        notes.push(format!("{field}: {shown} was read as a percentage of the cost: {}.", money_text(value)));
        return Ok(value);
    }
    let value = number::money(field, text, currency, notes)?.unwrap_or(0);
    if (1..100).contains(&value) && cost >= 10_000 {
        notes.push(format!("{field}: {shown} was read as an amount of {}. For a share of the cost write a percentage, such as 10%.", money_text(value)));
    }
    Ok(value)
}

fn table(cents: &[i128], rows: &[Row], cost: i128, start: Option<i32>) -> String {
    let mut lines = vec![["Year".to_string(), "Depreciation".into(), "Accumulated".into(), "Book value".into(), "Rate".into()]];
    let mut accumulated = 0;
    for (i, (c, row)) in cents.iter().zip(rows).enumerate() {
        accumulated += c;
        let year = start.map_or_else(|| (i + 1).to_string(), |y| (y + i as i32).to_string());
        lines.push([year, money_text(*c), money_text(accumulated), money_text(cost - accumulated), row.rate.clone()]);
    }
    let mut widths = [0; 4];
    for line in &lines {
        for (w, cell) in widths.iter_mut().zip(line) {
            *w = (*w).max(cell.chars().count()).min(80);
        }
    }
    let text = |l: &[String; 5]| format!("{:>a$}  {:>b$}  {:>c$}  {:>d$}  {}", l[0], l[1], l[2], l[3], l[4], a = widths[0], b = widths[1], c = widths[2], d = widths[3]);
    lines.iter().map(text).collect::<Vec<_>>().join("\n")
}
