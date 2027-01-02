//! What a reader could get wrong about a valid expression.
use crate::describe::join;
use crate::parse::{month_length, quote, Field, Item, Kind, Schedule};

/// A list can hold hundreds of odd items; a few are enough to make the point.
const MAX_PER_FIELD: usize = 4;

pub fn warnings(s: &Schedule) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(c) = &s.command {
        out.push(format!("Only the schedule was read. The text after it, {}, was ignored as the command of a crontab line.", quote(c)));
    }
    if s.second().is_some() {
        out.push(six_fields(s));
    }
    for f in &s.fields {
        let mut own = Vec::new();
        for (n, i) in f.items.iter().enumerate() {
            if !f.items[..n].contains(i) {
                item_warnings(f, i, &mut own);
            }
        }
        if own.len() > MAX_PER_FIELD {
            own.truncate(MAX_PER_FIELD);
            own.push(format!("The {} field has more list items like these. The values listed for the field are complete.", f.kind.name()));
        }
        out.append(&mut own);
    }
    often(s, &mut out);
    days(s, &mut out);
    dates(s, &mut out);
    out
}

fn six_fields(s: &Schedule) -> String {
    let mut w = "6 fields were read as second, minute, hour, day of month, month, day of week. A normal crontab has no seconds: there the first field is the minute and the 6th part starts the command.".to_string();
    if s.dow().written.bytes().any(|b| b.is_ascii_digit()) {
        w.push_str(" Weekday numbers were read as in cron, with 1 = Monday; Quartz counts from 1 = Sunday.");
    }
    w
}

fn item_warnings(f: &Field, i: &Item, out: &mut Vec<String>) {
    let name = f.kind.name();
    let text = &i.text;
    if i.open_step {
        let step = i.step.unwrap_or(1);
        out.push(format!(
            "{text} in the {name} field was read as {}-{}/{step}. Linux cron does not accept a step after a single value; write {}-{}/{step}.",
            i.lo, i.hi, i.lo, i.hi
        ));
    }
    if i.sunday_end {
        let fixed = format!("{}-7{}", i.lo, i.step.map_or(String::new(), |s| format!("/{s}")));
        out.push(format!("{text} in the {name} field was read as {fixed}, ending on Sunday. Some cron versions refuse a range that ends in SUN or 0; {fixed} works everywhere."));
    }
    let Some(step) = i.step.filter(|&s| s > 1) else { return };
    let mut values: Vec<u8> = i.raw_values().map(|v| if f.kind == Kind::Dow { v % 7 } else { v }).collect();
    values.sort_unstable();
    values.dedup();
    let (first, last) = (values[0], values[values.len() - 1]);
    let (unit, whole) = match f.kind {
        Kind::Second => ("seconds", "minute"),
        Kind::Minute => ("minutes", "hour"),
        Kind::Hour => ("hours", "day"),
        Kind::Dom => ("days", "month"),
        Kind::Month => ("months", "year"),
        Kind::Dow => ("days", "week"),
    };
    let show = |v: u8| match f.kind {
        Kind::Month | Kind::Dow => f.kind.show(v),
        Kind::Dom => format!("day {v}"),
        _ => format!("{} {v}", f.kind.name()),
    };
    if values.len() == 1 {
        // */60 minutes or */24 hours does come down to one value every 60 minutes or 24 hours.
        let as_expected = f.kind != Kind::Dom && step as usize == f.kind.size();
        let why = if as_expected { String::new() } else { format!(": the step is longer than the range, so it does not mean every {step} {unit}") };
        out.push(format!("{text} in the {name} field matches only {}{why}.", show(first)));
        return;
    }
    if !(i.star || i.open_step) {
        return;
    }
    if f.kind == Kind::Dom {
        let week = if step == 7 { " For once a week, set a day of week instead, such as 0 0 * * MON." } else { "" };
        out.push(format!("{text} in the {name} field is not every {step} days: it starts again at {} each month, after {} or the last match in a shorter month.{week}", show(first), show(last)));
        return;
    }
    let gap = f.kind.size() + usize::from(first) - usize::from(last);
    if gap != step as usize {
        let unit = if gap == 1 { unit.trim_end_matches('s') } else { unit };
        out.push(format!("{text} in the {name} field starts again each {whole}: from {} to the next {} is {gap} {unit}, not {step}.", show(last), show(first)));
    }
}

/// `* 5 * * *`, written by people who want one run at 05:00.
fn often(s: &Schedule, out: &mut Vec<String>) {
    let mut check = |small: &Field, large: &Field, what: &str| {
        if small.is_full() && !large.is_full() {
            out.push(format!(
                "The {0} field is {1}, so the job runs 60 times in each matching {what}. For one run per {what}, set the {0} to 0.",
                small.kind.name(),
                quote(&small.written)
            ));
        }
    };
    check(s.minute(), s.hour(), "hour");
    if let Some(sec) = s.second() {
        check(sec, s.minute(), "minute");
    }
}

fn days(s: &Schedule, out: &mut Vec<String>) {
    let (dom, dow) = (s.dom(), s.dow());
    let six = s.second().is_some();
    if s.is_union() {
        let spring = if six { " Spring and NCRONTAB (Azure Functions) differ: they need both to match." } else { "" };
        match (dom.is_full(), dow.is_full()) {
            (true, true) => {}
            (false, false) => out.push(format!(
                "Day of month and day of week are both set. Cron then runs on days that match either one, not only on days that match both.{spring}"
            )),
            (all, _) => {
                let (full, other) = if all { (dom, dow) } else { (dow, dom) };
                out.push(format!(
                    "{} in the {} field covers every day, and cron runs when either day field matches, so the {} has no effect. Write * instead of {0} to use only the {2}.{spring}",
                    full.written, full.kind.name(), other.kind.name()
                ));
            }
        }
    } else if !dom.is_full() && !dow.is_full() {
        let star = if dom.starts_with_star() { dom } else { dow };
        // Only useful if every starred field can be rewritten.
        let rewrites: Option<Vec<String>> = [dom, dow]
            .into_iter()
            .filter(|f| f.starts_with_star())
            .map(|f| match (f.items.as_slice(), f.kind.bounds()) {
                ([Item { step: Some(n), .. }], (lo, hi)) => Some(format!("{lo}-{hi}/{n} in the {} field", f.kind.name())),
                _ => None,
            })
            .collect();
        let alternative = rewrites.map_or(String::new(), |r| format!(" For days that match either one, write {}.", join(&r, "and")));
        out.push(format!(
            "Both day fields must match, because {} starts with *. This is what Linux cron does. Others, such as Kubernetes CronJobs and the cron-next-runs tool, run when either one matches.{alternative}",
            star.written
        ));
    }
}

fn dates(s: &Schedule, out: &mut Vec<String>) {
    let (dom, months) = (s.dom(), &s.month().values);
    // With *, */2 and 1-31 nobody expects a 31st in every month.
    if dom.starts_with_star() || dom.is_full() {
        return;
    }
    let missing: Vec<String> = dom
        .values
        .iter()
        .filter_map(|&d| {
            let short: Vec<String> = months.iter().filter(|&&m| d > month_length(m)).map(|&m| Kind::Month.show(m)).collect();
            (!short.is_empty()).then(|| format!("no day {d} in {}", join(&short, "or")))
        })
        .collect();
    if !missing.is_empty() {
        let effect = match (s.no_such_date(), s.is_union()) {
            (true, false) => "so this schedule never runs",
            (true, true) => "so only the day of week counts",
            _ => "and cron does not run on the last day of the month instead",
        };
        out.push(format!("There is {}, {effect}.", missing.join(", and ")));
    }
    if months.contains(&2) && dom.values.contains(&29) {
        out.push("February 29 exists only in leap years.".into());
    }
}
