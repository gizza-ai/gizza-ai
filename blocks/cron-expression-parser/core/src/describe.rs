//! The plain-English description. It is built from the matching values and not from the
//! text, so different spellings of one schedule read the same.
use crate::parse::{Kind, Schedule, DAYS, MONTHS};
use crate::DayRule;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Clock {
    H24,
    H12,
}

/// The pattern in a set of values.
#[derive(Debug, PartialEq)]
enum Shape {
    All,
    /// Evenly spaced through the whole range, with no jump at the end.
    Every(u8),
    /// Three or more in a row.
    Run,
    /// Three or more, evenly spaced, from the first to the last.
    Step(u8),
    List,
}

fn shape(values: &[u8], size: usize) -> Shape {
    let n = values.len();
    if n == size {
        return Shape::All;
    }
    if n < 2 {
        return Shape::List;
    }
    let gap = values[1] - values[0];
    if values.windows(2).any(|w| w[1] - w[0] != gap) {
        return Shape::List;
    }
    if values[0] == 0 && n * usize::from(gap) == size {
        Shape::Every(gap)
    } else if n < 3 {
        Shape::List
    } else if gap == 1 {
        Shape::Run
    } else {
        Shape::Step(gap)
    }
}

pub fn join<T: AsRef<str>>(items: &[T], last: &str) -> String {
    match items {
        [] => String::new(),
        [one] => one.as_ref().to_string(),
        [rest @ .., end] => {
            let rest: Vec<&str> = rest.iter().map(AsRef::as_ref).collect();
            format!("{} {last} {}", rest.join(", "), end.as_ref())
        }
    }
}

fn numbers(values: &[u8]) -> String {
    join(&values.iter().map(u8::to_string).collect::<Vec<_>>(), "and")
}

fn ordinal(n: u8) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

fn time(clock: Clock, h: u8, m: u8, s: Option<u8>) -> String {
    let sec = s.map_or(String::new(), |s| format!(":{s:02}"));
    match clock {
        Clock::H24 => format!("{h:02}:{m:02}{sec}"),
        Clock::H12 => format!("{}:{m:02}{sec} {}", (h + 11) % 12 + 1, if h < 12 { "AM" } else { "PM" }),
    }
}

/// "every 15 minutes", "minutes 5 and 9": (text, whether it fills the whole unit).
fn unit_phrase(values: &[u8], unit: &str) -> (String, bool) {
    let (first, last) = (values[0], values[values.len() - 1]);
    match shape(values, 60) {
        Shape::All => (format!("Every {unit}"), true),
        Shape::Every(n) => (format!("Every {n} {unit}s"), true),
        Shape::Run => (format!("Every {unit} from {unit} {first} through {last}"), false),
        Shape::Step(n) => (format!("Every {n} {unit}s from {unit} {first} through {last}"), false),
        Shape::List if values.len() == 1 => (format!("At {unit} {first}"), false),
        Shape::List => (format!("At {unit}s {}", numbers(values)), false),
    }
}

/// The minutes and hours. `sec` holds the first and last second to show in clock times.
fn hours_minutes(m: &[u8], h: &[u8], clock: Clock, sec: Option<(u8, u8)>) -> String {
    let (m1, m2) = (m[0], m[m.len() - 1]);
    let start = |hour| time(clock, hour, m1, sec.map(|s| s.0));
    let end = |hour| time(clock, hour, m2, sec.map(|s| s.1));
    let (h1, h2) = (h[0], h[h.len() - 1]);
    let hours = shape(h, 24);

    if m.len() == 1 {
        return match hours {
            Shape::All if m1 == 0 => "Every hour, on the hour".into(),
            Shape::All => format!("At {m1} minute{} past every hour", if m1 == 1 { "" } else { "s" }),
            Shape::Run => format!("Every hour from {} through {}", start(h1), end(h2)),
            Shape::Every(n) | Shape::Step(n) => format!("Every {n} hours from {} through {}", start(h1), end(h2)),
            Shape::List => format!("At {}", join(&h.iter().map(|&x| start(x)).collect::<Vec<_>>(), "and")),
        };
    }
    let (minutes, whole) = unit_phrase(m, "minute");
    match hours {
        Shape::All if whole => minutes,
        Shape::All => format!("{minutes} of every hour"),
        Shape::Every(n) | Shape::Step(n) if h.len() > 2 => format!("{minutes} of every {} hour, from {} through {}", ordinal(n), start(h1), end(h2)),
        Shape::Run if !whole => format!("{minutes} of every hour, from {} through {}", start(h1), end(h2)),
        _ if whole => {
            // Hours in a row make one stretch of time.
            let mut stretches: Vec<(u8, u8)> = Vec::new();
            for &x in h {
                match stretches.last_mut() {
                    Some(s) if s.1 + 1 == x => s.1 = x,
                    _ => stretches.push((x, x)),
                }
            }
            let parts: Vec<String> = stretches.iter().map(|&(a, b)| format!("{} through {}", start(a), end(b))).collect();
            format!("{minutes} from {}", join(&parts, "and"))
        }
        _ => format!("{minutes} past {}", join(&h.iter().map(|&x| time(clock, x, 0, None)).collect::<Vec<_>>(), "and")),
    }
}

/// The exact times if there are only a few a day.
fn few_times(s: &[u8], m: &[u8], h: &[u8], clock: Clock) -> Option<String> {
    let count = m.len() * h.len();
    let list = m.len() == 1 && shape(h, 24) == Shape::List;
    if s.len() != 1 || h.len() == 24 || (count > 4 && !list) {
        return None;
    }
    let second = (s[0] != 0).then_some(s[0]);
    let times: Vec<String> = h.iter().flat_map(|&x| m.iter().map(move |&y| time(clock, x, y, second))).collect();
    Some(format!("At {}", join(&times, "and")))
}

fn time_phrase(s: &[u8], m: &[u8], h: &[u8], clock: Clock) -> String {
    if let Some(times) = few_times(s, m, h, clock) {
        return times;
    }
    if s == [0] {
        return hours_minutes(m, h, clock, None);
    }
    let (seconds, whole) = unit_phrase(s, "second");
    if m.len() == 60 {
        let base = hours_minutes(m, h, clock, Some((s[0], s[s.len() - 1])));
        let rest = base.strip_prefix("Every minute").unwrap_or("");
        return if whole { format!("{seconds}{rest}") } else { format!("{seconds} of every minute{rest}") };
    }
    let base = few_times(&[0], m, h, clock).unwrap_or_else(|| hours_minutes(m, h, clock, None));
    let link = if whole { "during" } else { "of" };
    let mut chars = base.chars();
    let base: String = chars.next().into_iter().flat_map(char::to_lowercase).chain(chars).collect();
    format!("{seconds} {link} these minutes: {base}")
}

/// First and last weekday of three or more in a row, also across the weekend.
fn day_run(days: &[u8]) -> Option<(&'static str, &'static str)> {
    if !(3..7).contains(&days.len()) {
        return None;
    }
    let mut starts = days.iter().filter(|&&d| !days.contains(&((d + 6) % 7)));
    match (starts.next(), starts.next()) {
        (Some(&a), None) => Some((DAYS[usize::from(a)], DAYS[(usize::from(a) + days.len() - 1) % 7])),
        _ => None,
    }
}

/// Weekday names from Monday to Sunday.
fn day_names(days: &[u8], last: &str) -> String {
    let mut sorted = days.to_vec();
    sorted.sort_by_key(|d| (d + 6) % 7);
    join(&sorted.iter().map(|&d| DAYS[usize::from(d)]).collect::<Vec<_>>(), last)
}

fn month_days(d: &[u8]) -> String {
    let (first, last) = (d[0], d[d.len() - 1]);
    match shape(d, 31) {
        Shape::Run => format!("on days {first} through {last} of the month"),
        Shape::Step(n) if d.len() > 5 => format!("on every {} day of the month from day {first} through {last}", ordinal(n)),
        _ if d.len() == 1 => format!("on day {first} of the month"),
        _ => format!("on days {} of the month", numbers(d)),
    }
}

pub fn describe(s: &Schedule, clock: Clock) -> String {
    let second = s.second().map_or(&[0][..], |f| &f.values);
    let mut out = time_phrase(second, &s.minute().values, &s.hour().values, clock);
    let (dom, dow) = (&s.dom().values[..], &s.dow().values[..]);
    let every_month = s.month().is_full();

    let weekdays = || match day_run(dow) {
        Some((a, b)) => format!("{a} through {b}"),
        None => format!("every {}", day_names(dow, "and")),
    };
    let day = match s.day_rule() {
        DayRule::EveryDay if every_month && s.hour().is_full() => String::new(),
        DayRule::EveryDay => ", every day".into(),
        DayRule::DayOfMonth => format!(", {}", month_days(dom)),
        DayRule::DayOfWeek => format!(", {}", weekdays()),
        DayRule::Either => format!(", {}, plus {}", month_days(dom), weekdays()),
        DayRule::Both => {
            let only = match day_run(dow) {
                Some((a, b)) => format!("is {a} through {b}"),
                None => format!("is a {}", day_names(dow, "or")),
            };
            format!(", {}, but only if that day {only}", month_days(dom))
        }
    };
    out.push_str(&day);
    if !every_month {
        let months = &s.month().values;
        let name = |m: u8| Kind::Month.show(m);
        if shape(months, 12) == Shape::Run {
            out.push_str(&format!(", from {} through {}", name(months[0]), name(months[months.len() - 1])));
        } else {
            let names: Vec<&str> = months.iter().map(|&m| MONTHS[usize::from(m) - 1]).collect();
            out.push_str(&format!(", in {}", join(&names, "and")));
        }
    }
    if s.never_runs() {
        out.push_str(" (no such date exists, so it never runs)");
    }
    out
}
