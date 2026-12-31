//! cron-expression-parser core: explains a cron expression, shared by the chat skill
//! block, the CLI and the web page.
//!
//! The rules are those of crontab(5) as cronie and Debian's cron implement them,
//! including the one the man page gets wrong: a day field that *starts* with `*`
//! (such as `*/2`) makes cron require both day fields, otherwise either is enough.
//! The field syntax is that of the cron-next-runs block, whose parser is private; the
//! tests check that both tools agree, and list where they do not.
mod describe;
mod parse;
#[cfg(test)]
mod tests;
mod warnings;

pub use describe::Clock;
use parse::Schedule;

/// Longest accepted input, in characters. The output does not grow with it: a field
/// has at most 60 values.
pub const MAX_CHARS: usize = 1000;
pub const CLOCKS: [&str; 2] = ["24h", "12h"];

/// One field of the expression, as read.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub name: &'static str,
    /// The field as written, or as the shortcut expands.
    pub written: String,
    pub allowed: &'static str,
    /// Every matching value in ascending order. Sunday is 0.
    pub values: Vec<u8>,
    /// Month or weekday names of `values`; empty for the other fields.
    pub names: Vec<&'static str>,
    pub every_value: bool,
}

/// How the two day fields decide on which days the job runs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DayRule {
    EveryDay,
    DayOfMonth,
    DayOfWeek,
    Either,
    Both,
}

impl DayRule {
    pub fn name(self) -> &'static str {
        match self {
            DayRule::EveryDay => "every day",
            DayRule::DayOfMonth => "day of month",
            DayRule::DayOfWeek => "day of week",
            DayRule::Either => "either day field",
            DayRule::Both => "both day fields",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Explanation {
    pub description: String,
    /// The 5 or 6 fields that were read, without a command and with shortcuts expanded.
    pub expression: String,
    pub fields: Vec<Field>,
    pub day_rule: DayRule,
    pub never_runs: bool,
    pub warnings: Vec<String>,
    pub notes: Vec<String>,
}

/// Explain `expression`. `clock` is "24h" (also when empty) or "12h".
pub fn explain(expression: &str, clock: &str) -> Result<Explanation, String> {
    let clock = match clock.trim() {
        "" | "24h" => Clock::H24,
        "12h" => Clock::H12,
        other => return Err(format!("clock must be 24h or 12h, not {}.", parse::quote(other))),
    };
    let s = parse::parse(expression)?;
    Ok(Explanation {
        description: describe::describe(&s, clock),
        expression: s.fields.iter().map(|f| f.written.as_str()).collect::<Vec<_>>().join(" "),
        day_rule: s.day_rule(),
        never_runs: s.never_runs(),
        warnings: warnings::warnings(&s),
        notes: notes(&s),
        fields: s.fields.iter().map(field).collect(),
    })
}

fn notes(s: &Schedule) -> Vec<String> {
    let mut notes = Vec::new();
    if s.dow().items.iter().any(|i| i.lo == 7 || i.hi == 7 && !i.star) {
        notes.push("Day of week 7 is Sunday, the same as 0.".to_string());
    }
    notes.push(
        "Times are in the time zone of the server or service that runs the job. On days when the clocks change, a time can be skipped or happen twice."
            .to_string(),
    );
    notes.push("To list the next run times, use the cron-next-runs tool.".to_string());
    notes
}

fn field(f: &parse::Field) -> Field {
    let names = f.values.iter().filter_map(|&v| f.kind.value_name(v)).collect();
    Field {
        name: f.kind.name(),
        written: f.written.clone(),
        allowed: f.kind.allowed(),
        values: f.values.clone(),
        names,
        every_value: f.is_full(),
    }
}

/// The page's plain-text result.
pub fn report(e: &Explanation) -> String {
    let mut out = format!("{}\n\n", e.description);
    let width = |s: &str| s.chars().count();
    let written = e.fields.iter().map(|f| width(&f.written)).max().unwrap_or(0).min(24);
    for f in &e.fields {
        let values = if f.every_value {
            format!("every value, {}", f.allowed)
        } else if f.names.is_empty() {
            f.values.iter().map(u8::to_string).collect::<Vec<_>>().join(", ")
        } else {
            f.names.join(", ")
        };
        out.push_str(&format!("{:<13} {:<written$}  {values}\n", f.name, f.written));
    }
    for (title, lines) in [("Check this", &e.warnings), ("Notes", &e.notes)] {
        if !lines.is_empty() {
            out.push_str(&format!("\n{title}:\n"));
            for l in lines {
                out.push_str(&format!("- {l}\n"));
            }
        }
    }
    out.trim_end().to_string()
}
