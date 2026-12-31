//! Regular, overtime and double-time hours of one workweek, pay, and the balance against a schedule.
//!
//! Every hour has exactly one rate. First the hours of each day are split by the daily limits (and
//! the seventh-day rule). Only the hours that are still regular then count towards the weekly
//! limit: "these daily overtime hours would not be counted for the purpose of any other overtime
//! payment, such as weekly overtime hours" (DLSE opinion letter 2000.01.19).
mod read;
#[cfg(test)]
mod tests;

use read::{clock, Hours, DAY, DAYS, HOUR, MILLION, WEEK};
use serde::Serialize;

pub use read::{FORMAT, MAX_CHARS, MAX_RATE};
pub const RULES: [&str; 3] = ["us-federal", "california", "custom"];
pub const WEEK_STARTS: [&str; 8] = ["first-listed", "sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];
/// Minutes.
pub const MAX_BREAK: i64 = 240;
/// Hours.
pub const MAX_BALANCE: i64 = 10_000;

/// Every parameter as text; empty means not given.
#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub hours: &'a str,
    pub rules: &'a str,
    pub rate: &'a str,
    pub unpaid_break_minutes: &'a str,
    pub scheduled: &'a str,
    pub opening_balance: &'a str,
    pub workweek_start: &'a str,
    pub daily_overtime_after: &'a str,
    pub daily_double_time_after: &'a str,
    pub weekly_overtime_after: &'a str,
    pub overtime_rate: &'a str,
    pub double_time_rate: &'a str,
}

/// How messages name the parameters, in the same order.
pub type Names = Input<'static>;

pub const PARAMETERS: Names = Input {
    hours: "hours",
    rules: "rules",
    rate: "rate",
    unpaid_break_minutes: "unpaid_break_minutes",
    scheduled: "scheduled",
    opening_balance: "opening_balance",
    workweek_start: "workweek_start",
    daily_overtime_after: "daily_overtime_after",
    daily_double_time_after: "daily_double_time_after",
    weekly_overtime_after: "weekly_overtime_after",
    overtime_rate: "overtime_rate",
    double_time_rate: "double_time_rate",
};

struct Rules {
    daily: Option<i64>,
    daily_double: Option<i64>,
    weekly: Option<i64>,
    seventh_day: bool,
    /// In millionths of the regular rate.
    overtime: i64,
    double: i64,
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct Split {
    regular: i64,
    overtime: i64,
    double: i64,
}

impl Split {
    fn total(self) -> i64 {
        self.regular + self.overtime + self.double
    }
}

/// The hours of the days of one workweek, first day first.
fn split_week(days: &[i64], rules: &Rules) -> Vec<Split> {
    let all_seven = days.len() == 7 && days.iter().all(|h| *h > 0);
    let mut straight = 0;
    days.iter()
        .enumerate()
        .map(|(i, &worked)| {
            if rules.seventh_day && all_seven && i == 6 {
                let overtime = worked.min(8 * HOUR);
                return Split { regular: 0, overtime, double: worked - overtime };
            }
            let below_double = worked.min(rules.daily_double.unwrap_or(DAY));
            let below_overtime = below_double.min(rules.daily.unwrap_or(DAY));
            let regular = below_overtime.min(rules.weekly.unwrap_or(WEEK) - straight);
            straight += regular;
            Split { regular, overtime: below_double - regular, double: worked - below_double }
        })
        .collect()
}

#[derive(Serialize, Debug)]
pub struct Day {
    pub day: String,
    pub worked_hours: f64,
    pub regular_hours: f64,
    pub overtime_hours: f64,
    pub double_time_hours: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_hours: Option<f64>,
    #[serde(skip)]
    exact: Split,
    #[serde(skip)]
    exact_scheduled: i64,
}

#[derive(Serialize, Debug)]
pub struct Pay {
    pub currency: String,
    pub rate: f64,
    pub regular_pay: f64,
    pub overtime_pay: f64,
    pub double_time_pay: f64,
    pub total_pay: f64,
    #[serde(skip)]
    cents: [i64; 3],
}

#[derive(Serialize, Debug)]
pub struct Schedule {
    pub scheduled_hours: f64,
    /// Hours above and below the schedule, added up over the days, or for the week as a whole.
    pub over_schedule_hours: f64,
    pub undertime_hours: f64,
    pub compared: &'static str,
    /// Worked minus scheduled.
    pub difference_hours: f64,
    pub opening_balance_hours: f64,
    /// Opening balance plus difference.
    pub flex_balance_hours: f64,
    /// The same without the overtime and double-time hours.
    pub flex_balance_without_overtime_hours: f64,
    #[serde(skip)]
    exact: [i64; 6],
}

#[derive(Serialize, Debug)]
pub struct Week {
    pub summary: String,
    pub rules: &'static str,
    pub rules_applied: String,
    pub total_hours: f64,
    pub regular_hours: f64,
    pub overtime_hours: f64,
    pub double_time_hours: f64,
    pub overtime_rate: f64,
    /// Only if the rules have double time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub double_time_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay: Option<Pay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Schedule>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<Day>,
    pub notes: Vec<String>,
    pub disclaimer: String,
    #[serde(skip)]
    exact: Split,
}

/// Hours with at most 4 decimals.
fn decimal_hours(units: i64) -> f64 {
    let sign = units.signum();
    ((units.abs() * 10_000 + HOUR / 2) / HOUR * sign) as f64 / 10_000.0
}

fn millionths(n: i64) -> f64 {
    n as f64 / MILLION as f64
}

/// Half cents are rounded up.
fn cents(units: i64, rate: i64, multiplier: i64) -> i64 {
    let scale = i128::from(HOUR) * i128::from(MILLION) * i128::from(MILLION);
    let exact = i128::from(units) * i128::from(rate) * i128::from(multiplier) * 100;
    // At most 168 h x 10,000 x 10 x 100 cents.
    ((exact + scale / 2) / scale) as i64
}

fn money(currency: &str, cents: i64) -> String {
    let whole = (cents / 100).to_string();
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    format!("{currency}{grouped}.{:02}", cents % 100)
}

/// "46 h" or "7:20 h (7.3333)"
fn both(units: i64) -> String {
    format!("{} ({} h)", clock(units), decimal_hours(units))
}

fn signed_clock(units: i64) -> String {
    let text = clock(units);
    if units > 0 { format!("+{text}") } else { text }
}

fn is_given(s: &str) -> bool {
    !s.trim().is_empty()
}

fn custom_rules(input: &Input, names: &Names, notes: &mut Vec<String>) -> Result<Rules, String> {
    let limit = |name: &str, text: &str, max: i64, notes: &mut Vec<String>| -> Result<Option<i64>, String> {
        if !is_given(text) {
            return Ok(None);
        }
        let units = read::single(name, text, max == WEEK, notes)?;
        if units <= 0 || units > max {
            return Err(format!("{name} must be above 0 and at most {} hours. Leave it empty for no such limit.", max / HOUR));
        }
        Ok(Some(units))
    };
    let daily = limit(names.daily_overtime_after, input.daily_overtime_after, DAY, notes)?;
    let daily_double = limit(names.daily_double_time_after, input.daily_double_time_after, DAY, notes)?;
    let weekly = limit(names.weekly_overtime_after, input.weekly_overtime_after, WEEK, notes)?;
    if daily.or(daily_double).or(weekly).is_none() {
        return Err(format!("Custom rules need at least one limit in hours: {}, {} or {}.", names.daily_overtime_after, names.daily_double_time_after, names.weekly_overtime_after));
    }
    if let (Some(d), Some(dd)) = (daily, daily_double) {
        if dd <= d {
            return Err(format!("{} must be more than {}.", names.daily_double_time_after, names.daily_overtime_after));
        }
    }
    let mut multiplier = |name: &str, text: &str, default: i64| if is_given(text) { read::multiplier(name, text, notes) } else { Ok(default) };
    let overtime = multiplier(names.overtime_rate, input.overtime_rate, 3 * MILLION / 2)?;
    let double = multiplier(names.double_time_rate, input.double_time_rate, 2 * MILLION)?;
    if daily_double.is_some() && double < overtime {
        return Err(format!("{} must not be below {}.", names.double_time_rate, names.overtime_rate));
    }
    Ok(Rules { daily, daily_double, weekly, seventh_day: false, overtime, double })
}

fn applied(rules: &str, r: &Rules) -> String {
    match rules {
        "us-federal" => "US federal: 1.5 times the rate over 40 hours in the workweek".into(),
        "california" => "California: 1.5 times the rate over 8 hours in a day, over 40 regular hours in the workweek and for the first 8 hours of the seventh consecutive day; 2 times over 12 hours in a day and over 8 on that seventh day".into(),
        _ => {
            let mut parts = Vec::new();
            let hours = |u: i64| if u % HOUR == 0 { format!("{} hours", u / HOUR) } else { clock(u) };
            if let Some(d) = r.daily {
                parts.push(format!("{} times the rate over {} in a day", millionths(r.overtime), hours(d)));
            }
            if let Some(w) = r.weekly {
                parts.push(format!("{} times the rate over {} regular hours in the week", millionths(r.overtime), hours(w).trim_end_matches(" hours")));
            }
            if let Some(d) = r.daily_double {
                parts.push(format!("{} times the rate over {} in a day", millionths(r.double), hours(d)));
            }
            format!("Custom: {}", parts.join("; "))
        }
    }
}

/// Puts worked and scheduled hours on the same days, in the order of the workweek.
/// Returns the names of the days and both lists.
fn align(worked: (Vec<i64>, Vec<usize>), scheduled: Option<(Vec<i64>, Vec<usize>)>, start: Option<usize>, names: &Names) -> Result<(Vec<String>, Vec<i64>, Vec<i64>), String> {
    let (hours, mut days) = worked;
    let (plan, mut plan_days) = scheduled.unwrap_or_default();
    if let Some(start) = start {
        let from_start = |n: usize| (0..n).map(|i| (start + i) % 7).collect::<Vec<_>>();
        if days.is_empty() {
            days = from_start(hours.len());
        }
        if plan_days.is_empty() {
            plan_days = from_start(plan.len());
        }
    } else if days.is_empty() != plan_days.is_empty() && !plan.is_empty() {
        if hours.len() != plan.len() {
            return Err(format!("{} and {} do not match: only one of them has the names of the days. Name the days in both.", names.hours, names.scheduled));
        }
        if days.is_empty() {
            days.clone_from(&plan_days);
        } else {
            plan_days.clone_from(&days);
        }
    }
    let first = start.or(days.first().copied()).unwrap_or(0);
    let named = !days.is_empty();
    let place = |hours: &[i64], days: &[usize]| {
        let mut week = [None; 7];
        for (i, h) in hours.iter().enumerate() {
            let at = days.get(i).map_or(i, |d| (d + 7 - first) % 7);
            if let Some(slot) = week.get_mut(at) {
                *slot = Some(*h);
            }
        }
        week
    };
    let (worked, planned) = (place(&hours, &days), place(&plan, &plan_days));
    let used = (0..7).rev().find(|i| worked[*i].or(planned[*i]).is_some()).map_or(0, |i| i + 1);
    let labels = (0..used).map(|i| if named { DAYS[(first + i) % 7].to_string() } else { format!("Day {}", i + 1) }).collect();
    let fill = |week: [Option<i64>; 7]| week.iter().take(used).map(|h| h.unwrap_or(0)).collect();
    Ok((labels, fill(worked), fill(planned)))
}

pub fn calculate(input: &Input, names: &Names) -> Result<Week, String> {
    let mut notes = Vec::new();
    let rules_name = RULES
        .into_iter()
        .find(|r| *r == input.rules.trim())
        .ok_or_else(|| format!("{} must be us-federal, california or custom. For other states and countries use custom with the limits that apply there.", names.rules))?;
    let start = match input.workweek_start.trim() {
        "" | "first-listed" => None,
        day => Some(DAYS.iter().position(|d| d.eq_ignore_ascii_case(day)).ok_or_else(|| format!("{} must be first-listed or a day, such as sunday.", names.workweek_start))?),
    };
    if !is_given(input.hours) {
        return Err(format!("{}: enter the hours worked on each day of one workweek. {FORMAT}", names.hours));
    }
    let worked = read::hours(names.hours, input.hours, &mut notes)?;
    let scheduled = if is_given(input.scheduled) { Some(read::hours(names.scheduled, input.scheduled, &mut notes)?) } else { None };

    let rules = match rules_name {
        "us-federal" => Rules { daily: None, daily_double: None, weekly: Some(40 * HOUR), seventh_day: false, overtime: 3 * MILLION / 2, double: 2 * MILLION },
        "california" => Rules { daily: Some(8 * HOUR), daily_double: Some(12 * HOUR), weekly: Some(40 * HOUR), seventh_day: true, overtime: 3 * MILLION / 2, double: 2 * MILLION },
        _ => custom_rules(input, names, &mut notes)?,
    };
    if rules_name != "custom" {
        let unused: Vec<&str> = [
            (input.daily_overtime_after, names.daily_overtime_after),
            (input.daily_double_time_after, names.daily_double_time_after),
            (input.weekly_overtime_after, names.weekly_overtime_after),
            (input.overtime_rate, names.overtime_rate),
            (input.double_time_rate, names.double_time_rate),
        ]
        .into_iter()
        .filter_map(|(value, name)| is_given(value).then_some(name))
        .collect();
        if !unused.is_empty() {
            notes.push(format!("Not used, because they are only for custom rules: {}.", unused.join(", ")));
        }
    }
    let rate = if is_given(input.rate) { Some(read::rate(names.rate, input.rate, &mut notes)?) } else { None };
    let pause = if is_given(input.unpaid_break_minutes) { read::minutes(names.unpaid_break_minutes, input.unpaid_break_minutes, MAX_BREAK)? } else { 0 };

    if let (Some(Hours::List { hours, days }), Hours::List { hours: w, .. }) = (&scheduled, &worked) {
        if hours.len() == 1 && days.is_empty() && w.len() > 1 {
            return Err(format!("{}: is {} for each day or for the whole week? Write one value for each day, as in Mon-Fri 8, or the total, as in 20 per week.", names.scheduled, clock(hours[0])));
        }
    }
    if let (Some(Hours::List { hours, days }), Hours::Total(_)) = (&scheduled, &worked) {
        if hours.len() == 1 && days.is_empty() {
            return Err(format!("{}: is {} for each day or for the whole week? Write the total, as in 20 per week.", names.scheduled, clock(hours[0])));
        }
    }

    // Worked hours as days, or only as a total.
    let mut days: Vec<Day> = Vec::new();
    let mut plan_by_day = false;
    let planned_total = scheduled.as_ref().map(|s| match s {
        Hours::Total(t) => *t,
        Hours::List { hours, .. } => hours.iter().sum(),
    });
    let split = match worked {
        Hours::Total(total) => {
            if rules.daily.or(rules.daily_double).is_some() {
                return Err(format!("{}: these rules have a daily limit, so the total of {} hours is not enough. {FORMAT}", names.hours, clock(total)));
            }
            if pause > 0 {
                return Err(format!("{} is subtracted from each day worked, so {} must be given for each day.", names.unpaid_break_minutes, names.hours));
            }
            let regular = total.min(rules.weekly.unwrap_or(WEEK));
            Split { regular, overtime: total - regular, double: 0 }
        }
        Hours::List { mut hours, days: worked_days } => {
            for h in hours.iter_mut().filter(|h| **h > 0) {
                if *h <= pause {
                    return Err(format!("{}: the break is as long as a day of {} or longer. Enter {} for that day without the break.", names.unpaid_break_minutes, clock(*h), names.hours));
                }
                *h -= pause;
            }
            let plan = match scheduled {
                Some(Hours::List { hours, days }) => Some((hours, days)),
                _ => None,
            };
            plan_by_day = plan.is_some();
            let was_named = !worked_days.is_empty();
            let (labels, hours, plan) = align((hours, worked_days), plan, start, names)?;
            for (label, h) in labels.iter().zip(&hours) {
                if *h > 16 * HOUR {
                    notes.push(format!("{label} has {} hours of work. Please check that this is not a time of day.", clock(*h)));
                }
            }
            let daily = rules.daily.or(rules.daily_double).unwrap_or(read::DAY);
            if let ([only], false, true) = (&hours[..], was_named, hours.iter().any(|h| *h > daily)) {
                notes.push(format!("The hours were read as ONE day of {} hours, not as the total of a week. For a week, enter each day, such as Mon-Thu 4.", clock(*only)));
            }
            if rules.seventh_day && hours.len() == 7 && hours.iter().all(|h| *h > 0) {
                let last = &labels[6];
                notes.push(if start.is_none() && was_named {
                    format!("All seven days have work, so {last} was paid as the seventh consecutive day. This takes {} as the first day of the employer's workweek, because it is listed first. If the workweek starts on another day, choose it in {}.", labels[0], names.workweek_start)
                } else {
                    format!("All seven days have work, so {last}, the last day of the workweek, was paid as the seventh consecutive day.")
                });
            }
            let splits = split_week(&hours, &rules);
            days = labels
                .into_iter()
                .zip(&splits)
                .zip(plan)
                .map(|((day, s), planned)| Day {
                    day,
                    worked_hours: decimal_hours(s.total()),
                    regular_hours: decimal_hours(s.regular),
                    overtime_hours: decimal_hours(s.overtime),
                    double_time_hours: decimal_hours(s.double),
                    scheduled_hours: plan_by_day.then(|| decimal_hours(planned)),
                    exact: *s,
                    exact_scheduled: planned,
                })
                .collect();
            splits.iter().fold(Split::default(), |a, s| Split { regular: a.regular + s.regular, overtime: a.overtime + s.overtime, double: a.double + s.double })
        }
    };
    if pause > 0 {
        notes.push(format!("{} minutes of unpaid break were subtracted from each day with work.", pause * 60 / HOUR));
        if pause <= HOUR / 3 {
            notes.push("Under US federal rules breaks of 20 minutes or less normally count as working time and are paid.".into());
        }
    }

    let total = split.total();
    let schedule = match planned_total {
        None if is_given(input.opening_balance) => return Err(format!("{} needs {}: the balance is what you worked minus what was scheduled.", names.opening_balance, names.scheduled)),
        None => None,
        Some(planned) => {
            if planned > WEEK {
                return Err(format!("{} is more than the 168 hours of a week.", names.scheduled));
            }
            let opening = if is_given(input.opening_balance) { read::signed(names.opening_balance, input.opening_balance, &mut notes)? } else { 0 };
            if opening.abs() > MAX_BALANCE * HOUR {
                return Err(format!("{} must be from -{MAX_BALANCE} to {MAX_BALANCE} hours.", names.opening_balance));
            }
            let difference = total - planned;
            let (over, under) = if plan_by_day {
                days.iter().map(|d| d.exact.total() - d.exact_scheduled).fold((0, 0), |(o, u), d| (o + d.max(0), u + (-d).max(0)))
            } else {
                (difference.max(0), (-difference).max(0))
            };
            let balance = opening + difference;
            let premium = split.overtime + split.double;
            if premium > 0 {
                notes.push(format!("The flex-time balance counts all hours worked. Hours that are paid as overtime cannot be taken as time off as well: without them the balance is {}.", signed_clock(balance - premium)));
            }
            let exact = [planned, over, under, difference, opening, balance];
            Some(Schedule {
                scheduled_hours: decimal_hours(planned),
                over_schedule_hours: decimal_hours(over),
                undertime_hours: decimal_hours(under),
                compared: if plan_by_day { "day by day" } else { "whole week" },
                difference_hours: decimal_hours(difference),
                opening_balance_hours: decimal_hours(opening),
                flex_balance_hours: decimal_hours(balance),
                flex_balance_without_overtime_hours: decimal_hours(balance - premium),
                exact,
            })
        }
    };

    let mut disclaimer = String::from("An estimate for one workweek, not legal advice. Employees who are exempt under US law get no overtime.");
    disclaimer.push_str(match rules_name {
        "us-federal" => " State law can give more, for example for long days: for California choose its rules.",
        "california" => " Alternative workweek schedules, union contracts and some occupations have other rules.",
        _ => " Check which limits apply to you.",
    });
    let pay = rate.map(|(currency, rate)| {
        disclaimer.push_str(" Overtime is paid on the regular rate, which includes shift differentials and most bonuses, not only the base wage.");
        let c = [cents(split.regular, rate, MILLION), cents(split.overtime, rate, rules.overtime), cents(split.double, rate, rules.double)];
        let amount = |c: i64| c as f64 / 100.0;
        Pay { currency, rate: millionths(rate), regular_pay: amount(c[0]), overtime_pay: amount(c[1]), double_time_pay: amount(c[2]), total_pay: amount(c.iter().sum()), cents: c }
    });

    let mut summary = format!("{} worked: {} regular, {} overtime", clock(total), clock(split.regular), clock(split.overtime));
    let has_double = rules.daily_double.is_some();
    if has_double {
        summary.push_str(&format!(", {} double time", clock(split.double)));
    }
    if let Some(p) = &pay {
        summary.push_str(&format!(". Pay: {}", money(&p.currency, p.cents.iter().sum())));
    }
    if let Some(s) = &schedule {
        summary.push_str(&format!(". Flex-time balance: {}", signed_clock(s.exact[5])));
    }
    summary.push('.');

    Ok(Week {
        summary,
        rules: rules_name,
        rules_applied: applied(rules_name, &rules),
        total_hours: decimal_hours(total),
        regular_hours: decimal_hours(split.regular),
        overtime_hours: decimal_hours(split.overtime),
        double_time_hours: decimal_hours(split.double),
        overtime_rate: millionths(rules.overtime),
        double_time_rate: has_double.then(|| millionths(rules.double)),
        pay,
        schedule,
        days,
        notes,
        disclaimer,
        exact: split,
    })
}

impl Week {
    /// Plain text for the page.
    pub fn report(&self) -> String {
        let mut lines = vec![self.summary.clone(), String::new()];
        let s = self.exact;
        let mut rows = vec![("Regular".to_string(), s.regular), (format!("Overtime x {}", self.overtime_rate), s.overtime)];
        if let Some(rate) = self.double_time_rate {
            rows.push((format!("Double time x {rate}"), s.double));
        }
        rows.push(("Total".into(), s.total()));
        let last = rows.len() - 1;
        for (i, (label, units)) in rows.into_iter().enumerate() {
            let pay = self.pay.as_ref().map_or(String::new(), |p| money(&p.currency, if i == last { p.cents.iter().sum() } else { p.cents[i] }));
            lines.push(format!("{label:<18}{:<20}{pay:>12}", both(units)).trim_end().to_string());
        }

        if !self.days.is_empty() {
            let planned = self.days.iter().any(|d| d.scheduled_hours.is_some());
            let mut head = format!("{:<5} {:>7} {:>7} {:>8}", "Day", "Worked", "Regular", "Overtime");
            if self.double_time_rate.is_some() {
                head.push_str(&format!(" {:>6}", "Double"));
            }
            if planned {
                head.push_str(&format!(" {:>6} {:>6}", "Sched.", "+/-"));
            }
            lines.extend([String::new(), head]);
            for d in &self.days {
                // Short names, so that the table fits on a phone.
                let day = if d.day.starts_with("Day ") { d.day.clone() } else { d.day.chars().take(3).collect() };
                let mut row = format!("{day:<5} {:>7} {:>7} {:>8}", clock(d.exact.total()), clock(d.exact.regular), clock(d.exact.overtime));
                if self.double_time_rate.is_some() {
                    row.push_str(&format!(" {:>6}", clock(d.exact.double)));
                }
                if planned {
                    row.push_str(&format!(" {:>6} {:>6}", clock(d.exact_scheduled), signed_clock(d.exact.total() - d.exact_scheduled)));
                }
                lines.push(row);
            }
        }

        if let Some(sch) = &self.schedule {
            let [planned, over, under, difference, opening, balance] = sch.exact;
            lines.push(String::new());
            let by = if sch.compared == "day by day" { "sum of the days" } else { "week as a whole" };
            for (label, value) in [
                ("Scheduled", clock(planned)),
                ("Over schedule", format!("{} ({by})", clock(over))),
                ("Undertime", format!("{} ({by})", clock(under))),
                ("Worked - scheduled", signed_clock(difference)),
                ("Opening balance", signed_clock(opening)),
                ("Flex-time balance", signed_clock(balance)),
            ] {
                lines.push(format!("{label:<20}{value}"));
            }
        }
        lines.extend([String::new(), format!("Rules: {}.", self.rules_applied)]);
        if !self.notes.is_empty() {
            lines.extend([String::new(), "Please check:".into()]);
            lines.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        lines.extend([String::new(), self.disclaimer.clone()]);
        lines.join("\n")
    }
}
