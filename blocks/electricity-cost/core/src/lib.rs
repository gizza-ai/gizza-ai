//! What electrical appliances cost to run: kWh = watts x hours / 1000, times the price
//! of one kWh. The method of the US Department of Energy's Energy Saver guide.
mod parse;
#[cfg(test)]
mod tests;

pub use parse::{HIGH_PRICE, MAX_CHARS, SMALL_POWER};
use parse::{plain, Appliance, Currency, Power};
use serde::Serialize;

/// W.
pub const POWER_RANGE: (f64, f64) = (0.01, 100_000.0);
/// kWh per year, for an energy label.
pub const LABEL_RANGE: (f64, f64) = (0.01, 1_000_000.0);
/// Percent.
pub const DUTY_RANGE: (f64, f64) = (0.1, 100.0);
pub const QUANTITY_RANGE: (f64, f64) = (1.0, 10_000.0);
/// Per kWh.
pub const MAX_PRICE: f64 = 1_000_000.0;
/// For the cost of a year. Up to here a double still shows cents exactly.
pub const MAX_TOTAL: f64 = 1e12;
pub const MAX_LINES: usize = 200;
pub const MAX_LIST_BYTES: usize = 20_000;
/// Characters in the name of an appliance.
pub const MAX_NAME: usize = 60;

/// Leap days are not counted.
pub const DAYS_PER_YEAR: f64 = 365.0;
/// A month is one twelfth of a year, 30.42 days.
const MONTHS: f64 = 12.0;
const WEEK: f64 = 7.0;
/// Running this long at this power without a duty cycle is unusual.
const ALWAYS_ON_HOURS: f64 = 20.0;
const ALWAYS_ON_WATTS: f64 = 100.0;
/// W. More than a household socket or a usual fixed appliance gives.
const HIGH_POWER: f64 = 15_000.0;

/// All fields as text; an empty one is not filled in.
#[derive(Default)]
pub struct Input<'a> {
    pub power: &'a str,
    pub hours_per_day: &'a str,
    pub price: &'a str,
    pub quantity: &'a str,
    pub days_of_use: &'a str,
    pub duty_cycle: &'a str,
    pub more_appliances: &'a str,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Use {
    pub kwh: f64,
    pub cost: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct ApplianceCost {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub quantity: u64,
    /// Of one appliance; not for an energy label in kWh.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_w: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours_per_day: Option<f64>,
    pub days_per_year: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duty_cycle_percent: Option<f64>,
    /// While it is switched on, for the whole quantity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_per_hour: Option<f64>,
    pub cost_per_day_of_use: f64,
    pub cost_per_month: f64,
    pub cost_per_year: f64,
    pub kwh_per_year: f64,
    /// Of the electricity of all appliances.
    pub share_percent: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Estimate {
    pub summary: String,
    /// The year divided by 365, also if an appliance is not used every day.
    pub per_day: Use,
    /// The year divided by 12.
    pub per_month: Use,
    pub per_year: Use,
    /// Sign or code as written; None if there was none.
    pub currency: Option<String>,
    pub price_per_kwh: f64,
    pub days_per_month: f64,
    pub days_per_year: f64,
    pub appliances: Vec<ApplianceCost>,
    pub notes: Vec<String>,
    #[serde(skip)]
    lines: Vec<String>,
}

/// To 9 significant digits, for quantities in the JSON result.
fn nine(v: f64) -> f64 {
    format!("{v:.8e}").parse().unwrap_or(v)
}

/// Halves go up. The detour over 15 digits removes the floating-point error that puts
/// results such as 1.005 just below the half.
fn round(v: f64, decimals: usize) -> f64 {
    let step = 10_f64.powi(decimals as i32);
    let scaled = v * step;
    format!("{scaled:.14e}").parse().unwrap_or(scaled).round() / step
}

fn grouped(v: f64, decimals: usize) -> String {
    commas(&format!("{:.decimals$}", round(v, decimals)))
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

fn trimmed(s: String) -> String {
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// Enough decimals for 3 significant digits, and at least `least`.
fn decimals_for(v: f64, least: usize) -> usize {
    if v <= 0.0 { least } else { (2 - v.log10().floor() as i32).clamp(least as i32, 15) as usize }
}

/// A calculated quantity: 2 decimals, or 3 significant digits below 1.
fn quantity(v: f64) -> String {
    trimmed(grouped(v, decimals_for(v, 2)))
}

/// A number as it was entered, up to 6 decimals.
fn entered(v: f64) -> String {
    commas(&plain(v))
}

struct Shown(Option<Currency>);

impl Shown {
    fn decimals(&self) -> usize {
        self.0.as_ref().map_or(2, |c| c.decimals)
    }

    /// The decimals of the currency, or more for 3 significant digits: 0.012, not 0.01.
    fn places(&self, v: f64) -> usize {
        decimals_for(v, self.decimals())
    }

    fn round(&self, v: f64) -> f64 {
        round(v, self.places(v))
    }

    fn sign(&self, digits: String) -> String {
        match &self.0 {
            None => digits,
            Some(c) if c.after => format!("{digits} {}", c.unit),
            Some(c) if c.unit.ends_with(|l: char| l.is_ascii_alphabetic()) && c.unit != "R" => format!("{} {digits}", c.unit),
            Some(c) => format!("{}{digits}", c.unit),
        }
    }

    fn show(&self, v: f64) -> String {
        let digits = grouped(v, self.places(v));
        let decimals = |s: &str| s.split_once('.').map_or(0, |(_, f)| f.len());
        let short = trimmed(digits);
        // 0.075 and 0.0125, but 0.50.
        let missing = self.decimals().saturating_sub(decimals(&short));
        let point = if missing > 0 && !short.contains('.') { "." } else { "" };
        self.sign(format!("{short}{point}{}", "0".repeat(missing)))
    }

    /// As entered: 0.3 as 0.30, but 0.299 in full.
    fn exact(&self, v: f64) -> String {
        let typed = plain(v).split_once('.').map_or(0, |(_, f)| f.len());
        self.sign(grouped(v, if typed == 0 { self.decimals() } else { typed.max(self.decimals()) }))
    }
}

/// "3 h", "1 h 30 min", "45 min" or "10 s".
fn time(hours: f64) -> String {
    let minutes = hours * 60.0;
    if minutes < 1.0 {
        return format!("{} s", quantity(minutes * 60.0));
    }
    if (minutes - minutes.round()).abs() > 1e-6 {
        return if hours < 1.0 { format!("{} min", quantity(minutes)) } else { format!("{} h", quantity(hours)) };
    }
    let minutes = minutes.round() as u64;
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

const HOURS_NEEDED: &str = "hours_per_day (the time in use on one day, such as 3 h or 45 min)";

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// What still has to be filled in, if anything.
pub fn missing(input: &Input) -> Option<String> {
    let only_list = is_blank(input.power) && is_blank(input.hours_per_day) && !is_blank(input.more_appliances);
    // Only a power that was read as kWh in a period can do without the hours. If it cannot
    // be read, `calculate` says why, which is more useful than asking for the hours.
    let power = parse::named("power", input.power).and_then(|(_, text)| parse::power("power", text, false, &mut Vec::new()));
    let needs_time = power.map_or(false, |p| p.is_none_or(|p| p.needs_time()));
    let fields: Vec<&str> = [
        (!only_list && is_blank(input.power), "power (such as 1500 W, or 300 kWh/year from an energy label)"),
        (!only_list && needs_time && is_blank(input.hours_per_day), HOURS_NEEDED),
        (is_blank(input.price), "price (of one kWh, from the electricity bill, such as $0.17 or 28p)"),
    ]
    .into_iter()
    .filter_map(|(is_missing, name)| is_missing.then_some(name))
    .collect();
    (!fields.is_empty()).then(|| format!("Still needed: {}.", fields.join(", ")))
}

/// kWh of all of them on a day of use.
fn kwh_per_day_of_use(a: &Appliance) -> f64 {
    match a.power {
        Power::Watts(w) => w * a.quantity * a.hours * a.duty.unwrap_or(100.0) / 100_000.0,
        Power::Label(kwh) => kwh * a.quantity / DAYS_PER_YEAR,
    }
}

fn kwh_per_year(a: &Appliance) -> f64 {
    match a.power {
        Power::Watts(_) => kwh_per_day_of_use(a) * a.days,
        Power::Label(kwh) => kwh * a.quantity,
    }
}

/// "1,500 W for 3 h, every day".
fn usage(a: &Appliance) -> String {
    let watts = match a.power {
        Power::Label(kwh) => return format!("{} kWh per year{}", quantity(kwh), if a.quantity > 1.0 { " each" } else { "" }),
        Power::Watts(w) => w,
    };
    let duty = a.duty.filter(|d| *d < 100.0).map_or(String::new(), |d| format!(", drawing power {}% of that time", quantity(d)));
    let days = if a.days >= DAYS_PER_YEAR { "every day".into() } else { format!("{} days a year", quantity(a.days)) };
    format!("{} W{} for {}{duty}, {days}", entered(watts), if a.quantity > 1.0 { " each" } else { "" }, time(a.hours))
}

fn check(place: &str, a: &Appliance, notes: &mut Vec<String>) {
    let Power::Watts(w) = a.power else { return };
    if a.duty.is_none() && a.hours >= ALWAYS_ON_HOURS && w >= ALWAYS_ON_WATTS {
        notes.push(format!("{place}: counted as {} W without a break for {}. A fridge, freezer, heater or air conditioner switches itself on and off, so this would be too high. Set duty_cycle to the part of the time it runs (33% is a common estimate for a fridge), or use the kWh/year from its energy label as the power.", entered(w), time(a.hours)));
    }
    if w > HIGH_POWER {
        notes.push(format!("{place}: {} kW is a lot for one household appliance. Check the number and its unit.", entered(w / 1000.0)));
    }
}

pub fn calculate(input: &Input) -> Result<Estimate, String> {
    if let Some(text) = missing(input) {
        return Err(text);
    }
    let mut notes = Vec::new();
    let price = parse::price(input.price, &mut notes)?.ok_or("price is missing.")?;
    let (name, power) = parse::named("power", input.power)?;
    let power = parse::power("power", power, false, &mut notes)?;
    let hours = parse::hours("hours_per_day", input.hours_per_day, &mut notes)?;
    let count = parse::quantity("quantity", input.quantity, &mut notes)?;
    let days = parse::days("days_of_use", input.days_of_use, &mut notes)?;
    let duty = parse::duty_cycle("duty_cycle", input.duty_cycle, &mut notes)?;

    let mut appliances = Vec::new();
    if let Some(power) = power {
        let first = parse::new_appliance("power", name.to_string(), count, power, hours, days, duty, &mut notes)
            .ok_or_else(|| format!("Still needed: {HOURS_NEEDED}."))?;
        check("power", &first, &mut notes);
        appliances.push(first);
    } else if count.is_some_and(|c| c != 1.0) || days.is_some_and(|d| d != DAYS_PER_YEAR) || duty.is_some_and(|d| d != 100.0) {
        return Err("quantity, days_of_use and duty_cycle belong to the appliance in power, which is empty. In more_appliances, write them on the line of each appliance, such as \"Lamps: 10 W, 5 h, x6, 5/week\".".into());
    }
    for (i, a) in parse::appliances(input.more_appliances, &mut notes)?.into_iter().enumerate() {
        check(&format!("more_appliances, line {}", i + 1), &a, &mut notes);
        appliances.push(a);
    }
    if appliances.is_empty() {
        return Err("more_appliances has no appliance. Write one per line, such as \"TV: 100 W, 5 h\".".into());
    }

    let shown = Shown(price.currency);
    let price = price.value;
    let year: f64 = appliances.iter().map(kwh_per_year).sum();
    if year * price > MAX_TOTAL {
        return Err(format!("The cost of a year is over {}, more than this tool can calculate exactly. Check the powers and the price.", entered(MAX_TOTAL)));
    }
    let day = year / DAYS_PER_YEAR;
    let month = year / MONTHS;
    let every_day = appliances.iter().all(|a| a.days >= DAYS_PER_YEAR);
    let single = appliances.len() == 1;

    let mut lines = Vec::new();
    let mut details = Vec::new();
    let (first, day_of_use) = (&appliances[0], kwh_per_day_of_use(&appliances[0]));
    lines.push(match (every_day, single) {
        (true, _) => format!("Cost per day: {}", shown.show(day * price)),
        (false, true) => format!("Cost per day of use: {}", shown.show(day_of_use * price)),
        (false, false) => format!("Cost per day: {} on average over the year", shown.show(day * price)),
    });
    lines.push(format!("Cost per month: {}", shown.show(month * price)));
    lines.push(format!("Cost per year: {}", shown.show(year * price)));
    lines.push(format!("Electricity: {} kWh per day{}, {} kWh per month, {} kWh per year", quantity(day), if every_day { "" } else { " on average" }, quantity(month), quantity(year)));
    lines.push(String::new());

    let costs: Vec<ApplianceCost> = appliances
        .iter()
        .map(|a| {
            let kwh = kwh_per_year(a);
            // Everything can be free, but no appliance uses nothing.
            let share = kwh * 100.0 / year;
            let (power_w, hour) = match a.power {
                Power::Watts(w) => (Some(w), Some(kwh_per_day_of_use(a) / a.hours * price)),
                Power::Label(_) => (None, None),
            };
            if !single {
                let name = if a.name.is_empty() { "Appliance in the first fields" } else { &a.name };
                let name = if a.quantity > 1.0 { format!("{} x {name}", entered(a.quantity)) } else { name.to_string() };
                details.push(format!("- {name}: {} per month, {} per year ({}%): {}", shown.show(kwh / MONTHS * price), shown.show(kwh * price), trimmed(grouped(share, 1)), usage(a)));
            }
            ApplianceCost {
                name: (!a.name.is_empty()).then(|| a.name.clone()),
                quantity: a.quantity as u64,
                power_w: power_w.map(nine),
                hours_per_day: power_w.map(|_| nine(a.hours)),
                days_per_year: nine(a.days),
                duty_cycle_percent: power_w.map(|_| nine(a.duty.unwrap_or(100.0))),
                cost_per_hour: hour.map(|h| shown.round(h)),
                cost_per_day_of_use: shown.round(kwh_per_day_of_use(a) * price),
                cost_per_month: shown.round(kwh / MONTHS * price),
                cost_per_year: shown.round(kwh * price),
                kwh_per_year: nine(kwh),
                share_percent: round(share, 1),
            }
        })
        .collect();
    let mut what = format!("{} appliances", appliances.iter().map(|a| a.quantity).sum::<f64>());
    if single {
        let name = if first.name.is_empty() { "Appliance" } else { &first.name };
        let name = if first.quantity > 1.0 { format!("{} x {name}", entered(first.quantity)) } else { name.to_string() };
        details.push(format!("- {name}: {}", usage(first)));
        if let Power::Watts(_) = first.power {
            details.push(format!("- Cost per hour switched on: {}", shown.show(day_of_use / first.hours * price)));
        }
        if !every_day {
            details.push(format!("- Averaged over the whole year: {} per day", shown.show(day * price)));
        }
        what = format!("{name} ({})", usage(first));
    }
    details.push(format!("- Price: {} per kWh", shown.exact(price)));
    details.push("- A year is 365 days, and a month is a twelfth of that (30.42 days)".into());
    if !single {
        lines.push("By appliance:".into());
    }
    lines.append(&mut details);

    let summary = format!(
        "{what}: {} per day{}, {} per month and {} per year, using {} kWh per year at {} per kWh.",
        shown.show(day * price),
        if every_day { "" } else { " on average" },
        shown.show(month * price),
        shown.show(year * price),
        quantity(year),
        shown.exact(price)
    );
    let per = |kwh: f64| Use { kwh: nine(kwh), cost: shown.round(kwh * price) };
    Ok(Estimate {
        summary,
        per_day: per(day),
        per_month: per(month),
        per_year: per(year),
        price_per_kwh: nine(price),
        days_per_month: nine(DAYS_PER_YEAR / MONTHS),
        days_per_year: DAYS_PER_YEAR,
        appliances: costs,
        currency: shown.0.map(|c| c.unit),
        notes,
        lines,
    })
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
        text
    }
}
