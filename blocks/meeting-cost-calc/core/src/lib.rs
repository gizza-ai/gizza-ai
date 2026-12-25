//! What a meeting costs, from who attends, what they are paid and how long it takes.
mod parse;
#[cfg(test)]
mod tests;

pub use parse::{BARE_MINUTES, MAX_CHARS};
use parse::{plain, Currency, Group, Period, Rate};
use serde::Serialize;

/// For `attendees`, each group and all groups together.
pub const PEOPLE_RANGE: (f64, f64) = (1.0, 100_000.0);
/// For `duration` and `prep_time`.
pub const MAX_HOURS: f64 = 100.0;
/// Percent.
pub const MAX_OVERHEAD: f64 = 300.0;
/// Paid hours in a year.
pub const HOURS_RANGE: (f64, f64) = (500.0, 4000.0);
pub const MEETINGS_RANGE: (f64, f64) = (1.0, 10_000.0);
/// For one rate or extra_costs, as entered.
pub const MAX_MONEY: f64 = 1e10;
/// For any result. Up to here a double still shows cents exactly.
pub const MAX_TOTAL: f64 = 1e12;
/// Amounts from here need a period: they could be hourly pay or a salary.
pub const NEEDS_PERIOD: f64 = 1000.0;
pub const MAX_GROUPS: usize = 200;
pub const MAX_GROUPS_BYTES: usize = 20_000;

/// 40 hours a week for 52 weeks.
pub const DEFAULT_HOURS: f64 = 2080.0;
const WEEKS: f64 = 52.0;
const MONTHS: f64 = 12.0;
/// Pay per day covers this many hours.
pub const HOURS_PER_DAY: f64 = 8.0;

/// The names are the values of frequency, with the meetings in a year.
pub const FREQUENCIES: [(&str, f64); 6] = [("once", 1.0), ("every_workday", 260.0), ("weekly", 52.0), ("every_2_weeks", 26.0), ("monthly", 12.0), ("quarterly", 4.0)];

/// All fields as text; an empty one is not filled in.
#[derive(Default)]
pub struct Input<'a> {
    pub attendees: &'a str,
    pub rate: &'a str,
    pub duration: &'a str,
    pub other_attendees: &'a str,
    pub overhead: &'a str,
    pub prep_time: &'a str,
    pub extra_costs: &'a str,
    pub frequency: &'a str,
    pub meetings_per_year: &'a str,
    pub hours_per_year: &'a str,
}

/// Before rounding, the parts add up to cost_per_meeting.
#[derive(Debug, PartialEq, Serialize)]
pub struct Breakdown {
    /// Pay for the meeting itself, without overhead.
    pub meeting_time: f64,
    /// Pay for prep_time, without overhead.
    pub preparation: f64,
    pub overhead: f64,
    pub extra_costs: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct GroupCost {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub people: u64,
    /// As entered, such as "$120,000.00 per year".
    pub rate: String,
    /// For one person, with overhead.
    pub hourly_cost_per_person: f64,
    /// For the group and one meeting, with overhead and preparation.
    pub cost: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Yearly {
    pub meetings: u64,
    pub cost: f64,
    pub person_hours: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Estimate {
    pub summary: String,
    pub cost_per_meeting: f64,
    /// Sign or code as written; None if there was none.
    pub currency: Option<String>,
    /// Everyone's time in the meeting, with overhead.
    pub cost_per_minute: f64,
    /// cost_per_meeting divided by the people.
    pub cost_per_person: f64,
    pub people: u64,
    pub duration_minutes: f64,
    /// With preparation.
    pub person_hours: f64,
    pub breakdown: Breakdown,
    pub groups: Vec<GroupCost>,
    /// Only for a repeated meeting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_year: Option<Yearly>,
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

/// Up to 2 decimals.
fn quantity(v: f64) -> String {
    commas(&plain(round(v, 2)))
}

struct Shown(Option<Currency>);

impl Shown {
    fn decimals(&self) -> usize {
        self.0.as_ref().map_or(2, |c| c.decimals)
    }

    /// More decimals for amounts below the smallest coin.
    fn places(&self, v: f64) -> usize {
        let d = self.decimals();
        if v > 0.0 && round(v, d) == 0.0 { ((2.0 - v.log10().floor()) as usize).clamp(d, 15) } else { d }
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
        self.sign(grouped(v, self.places(v)))
    }

    /// As entered: 0.3 as 0.30, but 0.299 in full.
    fn exact(&self, v: f64) -> String {
        let typed = plain(v).split_once('.').map_or(0, |(_, f)| f.len());
        self.sign(grouped(v, if typed == 0 { self.decimals() } else { typed.max(self.decimals()) }))
    }
}

/// Minutes as "1 h 30 min".
fn time(minutes: f64) -> String {
    let hours = (round(minutes, 2) / 60.0).floor();
    let rest = round(minutes - hours * 60.0, 2);
    match (hours > 0.0, rest > 0.0) {
        (true, true) => format!("{} h {} min", plain(hours), plain(rest)),
        (true, false) => format!("{} h", plain(hours)),
        _ => format!("{} min", plain(rest)),
    }
}

fn people(n: f64) -> String {
    format!("{} {}", quantity(n), if n == 1.0 { "person" } else { "people" })
}

fn hourly(rate: &Rate, hours_per_year: f64) -> f64 {
    match rate.period {
        Period::Hour => rate.amount,
        Period::Day => rate.amount / HOURS_PER_DAY,
        Period::Week => rate.amount * WEEKS / hours_per_year,
        Period::Month => rate.amount * MONTHS / hours_per_year,
        Period::Year => rate.amount / hours_per_year,
    }
}

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// What still has to be filled in, if anything.
pub fn missing(input: &Input) -> Option<String> {
    let fields: Vec<&str> = [
        (input.attendees, "attendees (the number of people, such as 8)"),
        (input.rate, "rate (what one person costs, such as $60/hour or $120,000/year)"),
        (input.duration, "duration (such as 45 min or 1.5 h)"),
    ]
    .into_iter()
    .filter_map(|(text, name)| is_blank(text).then_some(name))
    .collect();
    (!fields.is_empty()).then(|| format!("Still needed: {}.", fields.join(", ")))
}

pub fn calculate(input: &Input) -> Result<Estimate, String> {
    if let Some(text) = missing(input) {
        return Err(text);
    }
    let mut notes = Vec::new();
    let attendees = parse::count("attendees", input.attendees, PEOPLE_RANGE, &["people", "person", "persons", "attendees", "participants"], "8", &mut notes)?;
    let rate = parse::rate("rate", input.rate, &mut notes)?;
    let minutes = parse::duration("duration", input.duration, &mut notes)?.unwrap_or(0.0);
    let others = parse::groups(input.other_attendees, &mut notes)?;
    let overhead = parse::overhead(input.overhead, &mut notes)?.unwrap_or(0.0);
    let prep = parse::duration("prep_time", input.prep_time, &mut notes)?.unwrap_or(0.0);
    let extra = parse::extra_costs(input.extra_costs, &mut notes)?;
    let frequency = parse::choice("frequency", input.frequency, &FREQUENCIES)?;
    let per_year = parse::count("meetings_per_year", input.meetings_per_year, MEETINGS_RANGE, &["meetings", "times"], "46", &mut notes)?;
    let hours_text = input.hours_per_year.trim();
    if hours_text.parse::<f64>().is_ok_and(|h| (10.0..=80.0).contains(&h)) {
        return Err(format!("hours_per_year: {hours_text} looks like the hours of one week. For 52 paid weeks enter {}.", plain(hours_text.parse::<f64>().unwrap_or(40.0) * WEEKS)));
    }
    let given_hours = parse::count("hours_per_year", hours_text, HOURS_RANGE, &["h", "hours"], "2080", &mut notes)?;
    let hours_per_year = given_hours.unwrap_or(DEFAULT_HOURS);

    let mut groups = Vec::new();
    if let (Some(people), Some(rate)) = (attendees, rate) {
        if !others.is_empty() {
            let added: f64 = others.iter().map(|g| g.people).sum();
            notes.push(format!("other_attendees were added to attendees: {} + {} = {}.", quantity(people), quantity(added), quantity(people + added)));
        }
        groups.push(Group { label: String::new(), people, rate });
    }
    groups.extend(others);
    let total_people: f64 = groups.iter().map(|g| g.people).sum();
    if total_people > PEOPLE_RANGE.1 {
        return Err(format!("The attendees add up to {}. At most {} are possible.", quantity(total_people), quantity(PEOPLE_RANGE.1)));
    }

    let mut currency = None;
    for group in &groups {
        currency = parse::same_currency(currency, group.rate.currency.clone())?;
    }
    let (extra, extra_currency) = extra.unwrap_or((0.0, None));
    currency = parse::same_currency(currency, extra_currency)?;
    // Yen have no decimals, yuan do. An hour of work is over 500 yen and rarely over 500 yuan.
    if let Some(c) = currency.as_mut().filter(|c| c.unit == "¥") {
        c.decimals = if groups.iter().any(|g| hourly(&g.rate, hours_per_year) >= 500.0) { 0 } else { 2 };
    }
    let shown = Shown(currency);

    let has = |periods: &[Period]| groups.iter().any(|g| periods.contains(&g.rate.period));
    if has(&[Period::Week, Period::Month, Period::Year]) {
        if given_hours.is_none() {
            notes.push(format!("hours_per_year is empty, so {} paid hours were assumed (40 hours for 52 weeks).", quantity(DEFAULT_HOURS)));
        }
    } else if hours_per_year != DEFAULT_HOURS {
        notes.push("hours_per_year was not used, because no pay is per week, month or year.".into());
    }
    if has(&[Period::Day]) {
        notes.push(format!("Pay per day was divided by {} hours.", plain(HOURS_PER_DAY)));
    }
    let strong = shown.0.as_ref().is_none_or(|c| matches!(c.code.as_str(), "USD" | "EUR" | "GBP" | "CAD" | "AUD" | "NZD" | "CHF" | "SGD") || c.unit == "$");
    for group in &groups {
        let h = hourly(&group.rate, hours_per_year);
        if strong && (h > 2000.0 || h > 0.0 && h < 2.0) {
            let entered = format!("{} per {}", shown.exact(group.rate.amount), group.rate.period.name());
            let hourly = if group.rate.period == Period::Hour { String::new() } else { format!("{} per hour, which is ", shown.show(h)) };
            notes.push(format!("{entered} is {hourly}unusual pay for one person. Check the amount and its period."));
        }
    }

    let factor = 1.0 + overhead / 100.0;
    let pay_per_hour: f64 = groups.iter().map(|g| g.people * hourly(&g.rate, hours_per_year)).sum();
    let meeting_time = pay_per_hour * minutes / 60.0;
    let preparation = pay_per_hour * prep / 60.0;
    let overhead_cost = (meeting_time + preparation) * overhead / 100.0;
    let total = meeting_time + preparation + overhead_cost + extra;
    let per_minute = pay_per_hour * factor / 60.0;
    let person_hours = total_people * (minutes + prep) / 60.0;
    if per_year.is_some() && frequency.is_some_and(|f| f != 1.0) {
        notes.push("meetings_per_year was used instead of frequency.".into());
    }
    let meetings = per_year.or(frequency).unwrap_or(1.0);
    if total * meetings > MAX_TOTAL {
        return Err(format!("The cost is over {}, more than this tool can calculate exactly. Check the rates and their periods.", quantity(MAX_TOTAL)));
    }

    let length = time(minutes);
    let mut lines = vec![format!("Cost per meeting: {}", shown.show(total))];
    let included: Vec<String> = [
        (prep > 0.0, format!("{} of preparation per person", time(prep))),
        (overhead > 0.0, format!("{}% overhead", plain(overhead))),
        (extra > 0.0, format!("{} of extra costs", shown.show(extra))),
    ]
    .into_iter()
    .filter_map(|(is_included, text)| is_included.then_some(text))
    .collect();
    let mut summary = format!("A meeting of {length} with {} costs {}", people(total_people), shown.show(total));
    if !included.is_empty() {
        summary += &format!(" including {}", included.join(", "));
    }
    if meetings > 1.0 {
        lines.push(format!("Cost per year: {} for {} meetings", shown.show(total * meetings), quantity(meetings)));
        summary += &format!(", or {} per year for {} meetings", shown.show(total * meetings), quantity(meetings));
        if per_year.is_none() && meetings > 12.0 {
            notes.push(format!("{} meetings per year leaves out no holidays or vacation. If some are skipped, set meetings_per_year.", quantity(meetings)));
        }
    }
    lines.push(format!("Cost per minute: {}", shown.show(per_minute)));
    lines.push(format!("Average per person: {}", shown.show(total / total_people)));
    lines.push(format!("Working time: {} person-hours{}", quantity(person_hours), if meetings > 1.0 { format!(", {} per year", quantity(person_hours * meetings)) } else { String::new() }));
    lines.push(String::new());
    lines.push(format!("How the {} is made up:", shown.show(total)));
    lines.push(format!("- Time in the meeting: {} for {length}", shown.show(meeting_time)));
    if prep > 0.0 {
        lines.push(format!("- Preparation: {} for {} per person", shown.show(preparation), time(prep)));
    }
    if overhead > 0.0 {
        lines.push(format!("- Overhead: {} ({}% on top of pay)", shown.show(overhead_cost), commas(&plain(overhead))));
    } else {
        lines.push("- Overhead: none added".into());
    }
    if extra > 0.0 {
        lines.push(format!("- Extra costs: {}", shown.show(extra)));
    }
    lines.push(String::new());
    lines.push(format!("Attendees{}:", match (prep > 0.0, overhead > 0.0) {
        (true, true) => ", with preparation and overhead",
        (true, false) => ", with preparation",
        (false, true) => ", with overhead",
        _ => "",
    }));

    let hours_each = (minutes + prep) / 60.0;
    let groups: Vec<GroupCost> = groups
        .into_iter()
        .map(|g| {
            let h = hourly(&g.rate, hours_per_year);
            let rate = format!("{} per {}", shown.exact(g.rate.amount), g.rate.period.name());
            let who = if g.label.is_empty() { people(g.people) } else { format!("{} x {}", quantity(g.people), g.label) };
            let per_hour = if g.rate.period == Period::Hour { String::new() } else { format!(" ({} per hour)", shown.show(h)) };
            let cost = g.people * h * factor * hours_each;
            lines.push(format!("- {who} at {rate}{per_hour}: {}", shown.show(cost)));
            GroupCost { label: (!g.label.is_empty()).then_some(g.label), people: g.people as u64, rate, hourly_cost_per_person: shown.round(h * factor), cost: shown.round(cost) }
        })
        .collect();

    Ok(Estimate {
        summary: summary + ".",
        cost_per_meeting: shown.round(total),
        cost_per_minute: shown.round(per_minute),
        cost_per_person: shown.round(total / total_people),
        people: total_people as u64,
        duration_minutes: nine(minutes),
        person_hours: nine(person_hours),
        breakdown: Breakdown { meeting_time: shown.round(meeting_time), preparation: shown.round(preparation), overhead: shown.round(overhead_cost), extra_costs: shown.round(extra) },
        groups,
        per_year: (meetings > 1.0).then(|| Yearly { meetings: meetings as u64, cost: shown.round(total * meetings), person_hours: nine(person_hours * meetings) }),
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
