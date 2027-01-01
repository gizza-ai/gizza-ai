//! From text to a schedule: which tokens are fields, and which values each one allows.
use crate::{DayRule, MAX_CHARS};

pub const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];
pub const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Second,
    Minute,
    Hour,
    Dom,
    Month,
    Dow,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Second => "second",
            Kind::Minute => "minute",
            Kind::Hour => "hour",
            Kind::Dom => "day of month",
            Kind::Month => "month",
            Kind::Dow => "day of week",
        }
    }

    /// Lowest and highest number that can be written.
    pub fn bounds(self) -> (u8, u8) {
        match self {
            Kind::Second | Kind::Minute => (0, 59),
            Kind::Hour => (0, 23),
            Kind::Dom => (1, 31),
            Kind::Month => (1, 12),
            Kind::Dow => (0, 7),
        }
    }

    pub fn allowed(self) -> &'static str {
        match self {
            Kind::Second | Kind::Minute => "0-59",
            Kind::Hour => "0-23",
            Kind::Dom => "1-31",
            Kind::Month => "1-12 or JAN-DEC",
            Kind::Dow => "0-7 or SUN-SAT (0 and 7 are Sunday)",
        }
    }

    /// How many different values there are.
    pub fn size(self) -> usize {
        match self {
            Kind::Second | Kind::Minute => 60,
            Kind::Hour => 24,
            Kind::Dom => 31,
            Kind::Month => 12,
            Kind::Dow => 7,
        }
    }

    pub fn value_name(self, v: u8) -> Option<&'static str> {
        match self {
            Kind::Month => MONTHS.get(usize::from(v).wrapping_sub(1)).copied(),
            Kind::Dow => DAYS.get(usize::from(v) % 7).copied(),
            _ => None,
        }
    }

    pub fn show(self, v: u8) -> String {
        self.value_name(v).map_or_else(|| v.to_string(), str::to_string)
    }
}

/// One element of a comma list. `lo..=hi` is what the steps run over.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub text: String,
    pub star: bool,
    pub lo: u8,
    pub hi: u8,
    pub step: Option<u32>,
    /// `5/15`: a step on a single value.
    pub open_step: bool,
    /// `FRI-SUN` or `5-0`: the 0 at the end was read as 7.
    pub sunday_end: bool,
}

impl Item {
    pub fn raw_values(&self) -> impl Iterator<Item = u8> {
        (self.lo..=self.hi).step_by(self.step.unwrap_or(1).max(1) as usize)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub kind: Kind,
    pub written: String,
    pub items: Vec<Item>,
    /// Sorted, unique, Sunday as 0.
    pub values: Vec<u8>,
}

impl Field {
    pub fn is_full(&self) -> bool {
        self.values.len() == self.kind.size()
    }

    /// cron looks at the first character only, so `*/2` counts and `1-31` does not.
    pub fn starts_with_star(&self) -> bool {
        self.written.starts_with('*')
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    /// Minute, hour, day of month, month, day of week; a second in front if there are 6.
    pub fields: Vec<Field>,
    /// Text after the fields, which is the command in a crontab line.
    pub command: Option<String>,
}

impl Schedule {
    fn at(&self, from_end: usize) -> &Field {
        &self.fields[self.fields.len() - from_end]
    }
    pub fn second(&self) -> Option<&Field> {
        (self.fields.len() == 6).then(|| &self.fields[0])
    }
    pub fn minute(&self) -> &Field {
        self.at(5)
    }
    pub fn hour(&self) -> &Field {
        self.at(4)
    }
    pub fn dom(&self) -> &Field {
        self.at(3)
    }
    pub fn month(&self) -> &Field {
        self.at(2)
    }
    pub fn dow(&self) -> &Field {
        self.at(1)
    }

    /// Neither day field starts with `*`: a match of either one is enough.
    pub fn is_union(&self) -> bool {
        !self.dom().starts_with_star() && !self.dow().starts_with_star()
    }

    pub fn day_rule(&self) -> DayRule {
        match (self.dom().is_full(), self.dow().is_full()) {
            (true, true) => DayRule::EveryDay,
            (a, b) if self.is_union() => if a || b { DayRule::EveryDay } else { DayRule::Either },
            (true, false) => DayRule::DayOfWeek,
            (false, true) => DayRule::DayOfMonth,
            (false, false) => DayRule::Both,
        }
    }

    /// True if no selected month has any of the selected days. Every date falls on
    /// every weekday sooner or later, so the weekday cannot make it impossible.
    pub fn never_runs(&self) -> bool {
        !self.is_union() && self.no_such_date()
    }

    pub fn no_such_date(&self) -> bool {
        let first = self.dom().values.first().copied().unwrap_or(0);
        self.month().values.iter().all(|&m| first > month_length(m))
    }
}

/// Days in a month, with 29 for February.
pub fn month_length(month: u8) -> u8 {
    match month {
        2 => 29,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// `text` in quotes for a message, cut to 40 characters.
pub fn quote(text: &str) -> String {
    let short: String = text.chars().take(40).collect();
    let more = if text.chars().nth(40).is_some() { "…" } else { "" };
    format!("\"{short}{more}\"")
}

const ORDER: &str = "minute, hour, day of month, month, day of week";

pub fn parse(input: &str) -> Result<Schedule, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The expression is too long: at most {MAX_CHARS} characters."));
    }
    let text = unquote(input.trim());
    if text.is_empty() {
        return Err(format!("Enter a cron expression, such as 0 9 * * MON-FRI. The fields are {ORDER}."));
    }
    if text.lines().filter(|l| !l.trim().is_empty()).count() > 1 {
        return Err("Enter one cron expression at a time: this has more than one line.".into());
    }
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let first = tokens[0];
    if first.starts_with('#') {
        return Err("This line starts with #, so cron treats it as a comment and never runs it. Remove the # to explain the schedule.".into());
    }
    if first.starts_with('@') {
        return shortcut(&tokens);
    }
    let lower = first.to_ascii_lowercase();
    if lower.starts_with("cron(") || lower.starts_with("rate(") || lower.starts_with("at(") {
        return Err("This is an AWS EventBridge schedule, which this tool does not read. Its cron() has 6 fields in the order minute, hour, day of month, month, day of week, year, and counts weekdays from 1 = Sunday.".into());
    }
    if lower.starts_with("tz=") || lower.starts_with("cron_tz=") {
        return Err(format!("Remove {} and enter only the schedule. Its times are then in that time zone.", quote(first)));
    }

    let fields = tokens.iter().take_while(|t| looks_like_field(t)).count();
    // "0, 15 * * * *" and "1 - 5": the spaces would shift every later field.
    if let Some(t) = tokens[..fields].iter().find(|t| {
        let sep = |c: char| matches!(c, ',' | '-' | '/');
        t.starts_with(sep) || t.ends_with(sep)
    }) {
        return Err(format!("{} is incomplete. Write lists, ranges and steps without spaces, such as 0,15 or 1-5 or */10.", quote(t)));
    }
    let count = tokens.len();
    if count < 5 {
        return Err(format!(
            "A cron expression has 5 fields separated by spaces ({ORDER}), but this has {count}. For example, 30 9 * * * is 09:30 every day."
        ));
    }
    if fields >= 7 {
        return Err("This has 7 or more fields. Quartz puts seconds first and a year last; this tool does not read years. Remove the year, and the seconds too if they are 0.".into());
    }
    if count == 6 && fields == 6 && is_year(tokens[5]) {
        return Err(format!(
            "The 6th field, {}, looks like a year, as in AWS EventBridge. Crontab has no year field: remove it to explain the first 5 fields ({ORDER}).",
            quote(tokens[5])
        ));
    }
    if count > 6 && fields == 6 {
        return Err(format!(
            "The first 6 parts look like fields and more text follows, so {} could be the day of week or the start of a command. Enter only the schedule, without the command.",
            quote(tokens[5])
        ));
    }
    // Five fields and then something that is not a field: a crontab line with its command.
    let has_seconds = count == 6 && fields != 5;
    let used = if has_seconds { 6 } else { 5 };
    dialect(&tokens[..used], has_seconds)?;
    let kinds = [Kind::Second, Kind::Minute, Kind::Hour, Kind::Dom, Kind::Month, Kind::Dow];
    let parsed = kinds[6 - used..].iter().zip(&tokens).map(|(&k, t)| parse_field(k, t)).collect::<Result<Vec<_>, _>>().map_err(|e| {
        if has_seconds {
            format!("{e} With 6 fields, the first is read as seconds: second, {ORDER}.")
        } else {
            e
        }
    })?;
    Ok(Schedule { fields: parsed, command: command(&tokens[used..]) })
}

fn command(rest: &[&str]) -> Option<String> {
    (!rest.is_empty()).then(|| rest.join(" "))
}

/// Quotes around the whole expression, as copied from YAML or code.
fn unquote(text: &str) -> &str {
    for (open, close) in [('"', '"'), ('\'', '\''), ('`', '`'), ('“', '”'), ('‘', '’')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            return inner.trim();
        }
    }
    text
}

fn shortcut(tokens: &[&str]) -> Result<Schedule, String> {
    let fields = match tokens[0].to_ascii_lowercase().as_str() {
        "@yearly" | "@annually" => "0 0 1 1 *",
        "@monthly" => "0 0 1 * *",
        "@weekly" => "0 0 * * 0",
        "@daily" | "@midnight" => "0 0 * * *",
        "@hourly" => "0 * * * *",
        "@reboot" => return Err("@reboot runs the job once when cron starts. It has no schedule, so there are no fields to explain.".into()),
        "@every" => return Err("@every is an interval of the Go cron library, not a cron expression: it counts from the moment the program starts, so it has no fields.".into()),
        _ => {
            return Err(format!(
                "Unknown shortcut {}. Use @hourly, @daily (or @midnight), @weekly, @monthly or @yearly (or @annually).",
                quote(tokens[0])
            ))
        }
    };
    let mut s = parse(fields)?;
    s.command = command(&tokens[1..]);
    Ok(s)
}

const EXTRA_WORDS: [&str; 4] = ["L", "W", "LW", "H"];

/// Could this token be meant as a cron field, also one from another dialect or with a
/// typing mistake? Everything else after the fifth field is a command.
fn looks_like_field(token: &str) -> bool {
    if token.starts_with('#') {
        return false;
    }
    let symbol = |c: char| c.is_ascii_digit() || "*,-/?#~()\\".contains(c) || (!c.is_ascii() && !c.is_alphanumeric());
    token.chars().all(|c| symbol(c) || c.is_alphabetic()) && words(token).all(|w| is_word(&w))
}

fn words(token: &str) -> impl Iterator<Item = String> + '_ {
    token.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(str::to_uppercase)
}

fn is_word(w: &str) -> bool {
    EXTRA_WORDS.contains(&w) || three_letters(w).is_some() || w.strip_suffix('L').is_some_and(|d| d.len() == 3 && three_letters(d).is_some())
}

/// "MON", "Monday", "SEPT" or "Thurs" -> "MON", "SEP", "THU"; `w` is in upper case.
fn three_letters(w: &str) -> Option<&str> {
    let short = w.get(..3)?;
    MONTHS.iter().chain(&DAYS).any(|n| n.to_uppercase().starts_with(w)).then_some(short)
}

fn is_year(token: &str) -> bool {
    let digits = token.chars().take_while(char::is_ascii_digit).count();
    digits == 4 && token.get(..4).and_then(|y| y.parse::<u16>().ok()).is_some_and(|y| (1970..=2199).contains(&y))
}

/// Refuse syntax of other schedulers by name instead of guessing.
fn dialect(tokens: &[&str], six: bool) -> Result<(), String> {
    for t in tokens {
        let has = |w: &str| words(t).any(|x| x == w);
        if t.contains('?') {
            let order = if six {
                " With 6 fields the order also differs: Quartz puts seconds first, AWS EventBridge puts a year last."
            } else {
                ""
            };
            return Err(format!(
                "? is Quartz and AWS EventBridge syntax for \"no specific value\", not crontab syntax. Write * instead, and write weekdays as names, because those schedulers count from 1 = Sunday.{order}"
            ));
        }
        if t.contains('#') {
            return Err(format!("{} is Quartz syntax: FRI#2 means the second Friday of the month. Crontab has no such rule, so this tool does not read it.", quote(t)));
        }
        if has("L") || has("LW") || words(t).any(|w| w.len() == 4 && w.ends_with('L')) {
            return Err(format!("{} is Quartz syntax: L means the last day of the month, or the last such weekday. Crontab has no such rule, so this tool does not read it.", quote(t)));
        }
        if has("W") {
            return Err(format!("{} is Quartz syntax: W means the weekday nearest to a date. Crontab has no such rule, so this tool does not read it.", quote(t)));
        }
        if has("H") {
            return Err(format!("{} is Jenkins syntax: H is a value that Jenkins picks for each job, so the time cannot be known here. Replace H with a number.", quote(t)));
        }
        if t.contains('~') {
            return Err(format!("{} uses ~, a random value that some cron versions pick when they load the file, so the time cannot be known here. Replace it with a number.", quote(t)));
        }
    }
    Ok(())
}

fn parse_field(kind: Kind, token: &str) -> Result<Field, String> {
    let items = token.split(',').map(|part| parse_item(kind, part, token)).collect::<Result<Vec<_>, _>>()?;
    let mut values: Vec<u8> = items.iter().flat_map(Item::raw_values).map(|v| if kind == Kind::Dow { v % 7 } else { v }).collect();
    values.sort_unstable();
    values.dedup();
    Ok(Field { kind, written: token.to_string(), items, values })
}

fn parse_item(kind: Kind, part: &str, token: &str) -> Result<Item, String> {
    let name = kind.name();
    let (min, max) = kind.bounds();
    if part.is_empty() {
        return Err(format!("The {name} field {} has an empty list item. Write lists as 1,15.", quote(token)));
    }
    let (range, step) = match part.split_once('/') {
        Some((r, s)) => (r, Some(parse_step(kind, s, part)?)),
        None => (part, None),
    };
    let item = |star, lo, hi| Item { text: part.to_string(), star, lo, hi, step, open_step: false, sunday_end: false };
    if range == "*" {
        return Ok(item(true, min, max));
    }
    let Some((a, b)) = range.split_once('-') else {
        let v = value(kind, range, part)?;
        let open_step = step.is_some();
        return Ok(Item { open_step, ..item(false, v, if open_step { max } else { v }) });
    };
    let (a, b) = (value(kind, a, part)?, value(kind, b, part)?);
    // cronie reads FRI-SUN and 5-0 as 5-7.
    if kind == Kind::Dow && b == 0 && a > 0 {
        return Ok(Item { sunday_end: true, ..item(false, a, 7) });
    }
    if a > b {
        return Err(backwards(kind, part, a, b, step));
    }
    Ok(item(false, a, b))
}

/// `22-6`: cron refuses it, but what was meant is clear enough to suggest.
fn backwards(kind: Kind, part: &str, a: u8, b: u8, step: Option<u32>) -> String {
    let (min, max) = kind.bounds();
    let max = if kind == Kind::Dow { 6 } else { max };
    let wrapped: Vec<u8> = (a..=max).chain(min..=b).step_by(step.unwrap_or(1).max(1) as usize).collect();
    let range = |x: u8, y: u8| if x == y { x.to_string() } else { format!("{x}-{y}") };
    let fix = if a > max {
        range(0, b)
    } else if step.is_some() {
        wrapped.iter().map(u8::to_string).collect::<Vec<_>>().join(",")
    } else {
        format!("{},{}", range(a, max), range(min, b))
    };
    format!("The range {} in the {} field runs backwards, which cron does not accept. If it should continue past {}, write {fix}.", quote(part), kind.name(), kind.show(max))
}

fn parse_step(kind: Kind, text: &str, part: &str) -> Result<u32, String> {
    let bad = || format!("The step in {} ({} field) must be a whole number of at least 1, such as */15.", quote(part), kind.name());
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    match text.parse::<u32>() {
        Ok(0) => Err(bad()),
        Ok(n) if n <= 100_000 => Ok(n),
        _ => Err(format!("The step in {} is too large: at most 100000.", quote(part))),
    }
}

fn value(kind: Kind, text: &str, part: &str) -> Result<u8, String> {
    let name = kind.name();
    let (min, max) = kind.bounds();
    if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
        return match text.parse::<u32>().ok().and_then(|v| u8::try_from(v).ok()) {
            Some(v) if (min..=max).contains(&v) => Ok(v),
            v => {
                let hint = match (kind, v) {
                    (Kind::Hour, Some(24)) => " Midnight is hour 0.",
                    (Kind::Minute | Kind::Second, Some(60)) => " Use 0 for the full hour or minute.",
                    _ => "",
                };
                Err(format!("{} is out of range in the {name} field: use {}.{hint}", quote(text), kind.allowed()))
            }
        };
    }
    let upper = text.to_uppercase();
    let names: &[&str] = match kind {
        Kind::Month => &MONTHS,
        Kind::Dow => &DAYS,
        _ => &[],
    };
    if let Some(short) = three_letters(&upper) {
        let index = names.iter().position(|n| n.to_uppercase().starts_with(short));
        return match index {
            Some(i) if upper.len() == 3 => Ok(i as u8 + min),
            Some(_) => Err(format!("Write {} as {short}: crontab uses the first three letters.", quote(text))),
            None => {
                let what = if DAYS.iter().any(|d| d.to_uppercase().starts_with(short)) { "weekday" } else { "month" };
                Err(format!("{} is a {what} name, but it is in the {name} field. The order is {ORDER}.", quote(text)))
            }
        };
    }
    if part.contains('\\') {
        return Err(format!("Remove the backslash from {}: write * without it.", quote(part)));
    }
    if part.chars().any(|c| !c.is_ascii() && !c.is_alphanumeric()) {
        return Err(format!("{} in the {name} field has a character that only looks like cron syntax, such as a long dash. Type it with a plain - or *.", quote(part)));
    }
    Err(format!("{} is not valid in the {name} field. Use {}, *, a list (1,3), a range (1-5) or a step (*/2).", quote(part), kind.allowed()))
}
