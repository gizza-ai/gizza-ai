//! pregnancy-due-date core: due date, gestational age and trimester from the last
//! period, conception, an IVF transfer or a known due date. Shared by the chat
//! skill block and the web page. No wafer or wasm-bindgen dependencies and no
//! clock: the caller passes today's date.
//!
//! ACOG Committee Opinion 700: the due date is 280 days after the first day of the
//! last period, in a 28-day cycle with ovulation on day 14; for IVF it is 261 days
//! after the transfer of a day-5 embryo and 263 days after that of a day-3 embryo,
//! which is 266 days less the age of the embryo. Trimesters: 14 weeks 0 days and
//! 28 weeks 0 days. Term (ACOG Committee Opinion 579): early 37, full 39, late 41,
//! postterm 42 weeks.

mod date;

pub use date::{Day, MAX_CHARS, MAX_YEAR, MIN_YEAR};
use date::{parse, quote};

pub const METHODS: [&str; 6] = ["last_period", "conception", "ivf_day3", "ivf_day5", "ivf_day6", "due_date"];
pub const MIN_CYCLE: i64 = 20;
pub const MAX_CYCLE: i64 = 45;
/// From here on (44 weeks), no gestational age is given.
pub const TOO_LATE: i64 = 44 * 7;

const TERM: i64 = 280;
/// From the start of the last period to conception, in a 28-day cycle.
const TO_CONCEPTION: i64 = 14;
const SECOND_TRIMESTER: i64 = 14 * 7;
const THIRD_TRIMESTER: i64 = 28 * 7;
const EARLY_TERM: i64 = 37 * 7;
const FULL_TERM: i64 = 39 * 7;
const POSTTERM: i64 = 42 * 7;

/// Everything as text, the way it was entered. Blank means the default.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input<'a> {
    pub date: &'a str,
    pub method: &'a str,
    pub cycle_length: &'a str,
    pub as_of: &'a str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Estimate {
    pub method: &'static str,
    /// The date that was entered.
    pub date: Day,
    /// Only used with last_period.
    pub cycle_length: Option<i64>,
    pub due_date: Day,
    pub as_of: Day,
    /// Completed days on as_of, or None if the pregnancy has not started or is long over.
    pub age_days: Option<i64>,
    /// 1, 2 or 3
    pub trimester: Option<i64>,
    /// Negative after the due date.
    pub days_until_due: i64,
    /// Week 0 day 0: the first day of the last period in a 28-day cycle.
    pub counted_from: Day,
    pub conception: Day,
    pub second_trimester: Day,
    pub third_trimester: Day,
    pub early_term: Day,
    pub full_term: Day,
    pub postterm: Day,
    pub notes: Vec<String>,
}

pub fn count(n: i64, unit: &str) -> String {
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

/// "14 weeks 1 day"
pub fn age(days: i64) -> String {
    format!("{} {}", count(days / 7, "week"), count(days % 7, "day"))
}

fn cycle(text: &str) -> Result<i64, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(28);
    }
    let n = Some(text).filter(|t| t.len() <= 4 && t.bytes().all(|b| b.is_ascii_digit())).and_then(|t| t.parse().ok());
    n.filter(|n| (MIN_CYCLE..=MAX_CYCLE).contains(n)).ok_or_else(|| {
        format!(
            "cycle_length: {} is not a whole number of days from {MIN_CYCLE} to {MAX_CYCLE}. Count from the first day of one period to the day before the next one starts, not the days of bleeding. The usual value is 28. If your cycles vary a lot or are outside this range, use the due date from an ultrasound scan with method due_date.",
            quote(text)
        )
    })
}

pub fn calculate(input: &Input, today: Day) -> Result<Estimate, String> {
    let method = match input.method.trim() {
        "" => METHODS[0],
        m => METHODS.into_iter().find(|name| *name == m).ok_or_else(|| {
            format!("method must be {}, not {}. It says what the date is.", METHODS.join(", "), quote(m))
        })?,
    };
    let (date, note) = parse("date", input.date)?;
    let mut notes: Vec<String> = note.into_iter().collect();
    let as_of = match input.as_of.trim() {
        "" => today,
        t if t.eq_ignore_ascii_case("today") => today,
        t => {
            let (day, note) = parse("as_of", t)?;
            notes.extend(note);
            day
        }
    };
    let cycle = cycle(input.cycle_length)?;

    // The day that counts as the start of the last period, relative to the date.
    let (shift, event) = match method {
        "last_period" => (cycle - 28, "last period"),
        "conception" => (-TO_CONCEPTION, "conception"),
        "ivf_day3" => (-TO_CONCEPTION - 3, "transfer"),
        "ivf_day5" => (-TO_CONCEPTION - 5, "transfer"),
        "ivf_day6" => (-TO_CONCEPTION - 6, "transfer"),
        _ => (-TERM, "due date"),
    };
    let start = date.plus(shift);
    let due_date = start.plus(TERM);
    let conception = start.plus(TO_CONCEPTION);
    let days = as_of.0 - start.0;
    let from_period = method == "last_period";

    if from_period && shift != 0 {
        let (n, way) = (count(shift.abs(), "day"), if shift > 0 { "later" } else { "earlier" });
        let elapsed = as_of.0 - date.0;
        let plain = if (0..TOO_LATE).contains(&elapsed) { format!(" and {} on {}", age(elapsed), as_of.iso()) } else { String::new() };
        notes.push(format!(
            "For a {cycle}-day cycle, the due date and the start of the count are {n} {way}. Without this adjustment, the results are {}{plain}.",
            date.plus(TERM).iso()
        ));
    } else if !from_period && cycle != 28 {
        notes.push(format!("The cycle length of {cycle} days was not used. It only matters with method last_period."));
    }

    let ahead = date > as_of && method != "due_date";
    let age_days = (!ahead && (0..TOO_LATE).contains(&days)).then_some(days);
    if ahead {
        notes.push(format!(
            "The {event} date, {}, is after {}, so there is no gestational age yet. If that is not what you meant, check both dates.",
            date.iso(),
            as_of.iso()
        ));
    } else if days < 0 {
        notes.push(format!(
            "The count starts on {}, after {}, so there is no gestational age yet. If that is not what you meant, check the dates.",
            start.iso(),
            as_of.iso()
        ));
    } else if days >= TOO_LATE {
        notes.push(format!(
            "{} is {} or more after the count started, longer than a pregnancy lasts, so no gestational age is given. If the pregnancy is current, check the year.",
            as_of.iso(),
            count(TOO_LATE / 7, "week")
        ));
    } else if days >= POSTTERM {
        notes.push("A pregnancy of 42 weeks or more is postterm. If it is ongoing, contact your midwife or doctor now.".into());
    } else if conception > as_of {
        notes.push(format!(
            "Weeks are counted from the last period, so the first two are before conception, here estimated on {}.",
            conception.iso()
        ));
    }

    Ok(Estimate {
        method,
        date,
        cycle_length: from_period.then_some(cycle),
        due_date,
        as_of,
        age_days,
        trimester: age_days.map(|d| 1 + i64::from(d >= SECOND_TRIMESTER) + i64::from(d >= THIRD_TRIMESTER)),
        days_until_due: due_date.0 - as_of.0,
        counted_from: start,
        conception,
        second_trimester: start.plus(SECOND_TRIMESTER),
        third_trimester: start.plus(THIRD_TRIMESTER),
        early_term: start.plus(EARLY_TERM),
        full_term: start.plus(FULL_TERM),
        postterm: start.plus(POSTTERM),
        notes,
    })
}

impl Estimate {
    /// The result as text for the page.
    pub fn report(&self, today: Day) -> String {
        let full = |d: Day| format!("{}, {}", d.weekday(), d.long());
        let mut lines = vec![format!("Due date: {}", full(self.due_date)), String::new()];
        let other_day = if self.as_of == today { "today" } else { "not today" };
        lines.push(format!("On {} ({other_day}):", full(self.as_of)));
        if let (Some(days), Some(trimester)) = (self.age_days, self.trimester) {
            lines.push(format!("Gestational age: {} (in week {})", age(days), days / 7 + 1));
            lines.push(format!("Trimester: {}", ["first", "second", "third"][(trimester - 1) as usize]));
        } else {
            lines.push("Gestational age: none, see the note".into());
        }
        lines.push(match self.days_until_due {
            0 => "This is the due date".into(),
            n if n > 0 => format!("{} until the due date", count(n, "day")),
            n => format!("{} after the due date", count(-n, "day")),
        });
        lines.push(String::new());
        for (name, day) in [
            ("Weeks are counted from", self.counted_from),
            ("Conception (estimated)", self.conception),
            ("Second trimester starts (14 weeks)", self.second_trimester),
            ("Third trimester starts (28 weeks)", self.third_trimester),
            ("Early term starts (37 weeks)", self.early_term),
            ("Full term starts (39 weeks)", self.full_term),
            ("Postterm starts (42 weeks)", self.postterm),
        ] {
            let name = if name.starts_with("Conception") && self.method == "conception" { "Conception (entered)" } else { name };
            lines.push(format!("{name}: {}", day.long()));
        }
        if !self.notes.is_empty() {
            lines.push(String::new());
            lines.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests;
