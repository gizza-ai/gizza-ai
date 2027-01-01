//! The time side of the bond: from two dates, or only from the time to maturity.
use crate::date::{self, Date, DayCount};
use crate::number::{read, short, shorten, trimmed, Kind};
use crate::MAX_YEARS;

#[derive(Clone, Copy)]
pub struct Dates {
    pub settlement: Date,
    pub maturity: Date,
    pub previous: Date,
    pub next: Date,
    pub accrued: i32,
}

pub struct Terms {
    pub dates: Option<Dates>,
    pub day_count: DayCount,
    pub frequency: u32,
    pub payments: u32,
    /// Days in the coupon period.
    pub period: f64,
    /// Parts of the coupon period.
    pub to_next: f64,
    pub passed: f64,
    pub left: Option<Left>,
}

/// The days until the next coupon date.
#[derive(Clone, Copy)]
pub struct Left {
    /// By the day count, as Excel's COUPDAYSNC.
    pub counted: f64,
    /// The period minus the accrued days. Excel's PRICE uses this, and it can be 0 or negative.
    pub rest: f64,
    pub calendar: i32,
    /// Only one payment is left and `rest` is not above 0, so the calendar days are used.
    pub fallback: bool,
}

pub fn times(frequency: u32) -> &'static str {
    match frequency {
        1 => "once a year",
        2 => "twice a year",
        4 => "4 times a year",
        _ => "12 times a year",
    }
}

fn step(frequency: u32) -> i32 {
    match frequency {
        1 => 12,
        2 => 6,
        4 => 3,
        _ => 1,
    }
}

const EXAMPLES: &str = "Write the maturity date, such as 2035-02-15, or the time to maturity, such as \"10 years\" or \"18 months\"";

/// Recognised only to refuse them with advice.
const DAYS: [&str; 7] = ["d", "day", "days", "w", "wk", "week", "weeks"];
const YEARS: [&str; 5] = ["y", "yr", "yrs", "year", "years"];
const MONTHS: [&str; 5] = ["m", "mo", "mos", "month", "months"];

/// The word at the end: the unit of "10.5 years".
fn last_word(text: &str) -> String {
    text.trim().trim_end_matches('.').rsplit(|c: char| !c.is_alphabetic()).next().unwrap_or_default().to_lowercase()
}

/// "15 Nov 2035" and "2035-11-15", but not "10.5 years".
fn is_date(text: &str) -> bool {
    let (text, word) = (text.trim(), last_word(text));
    let unit = [&YEARS[..], &MONTHS[..], &DAYS[..]].iter().any(|units| units.contains(&word.as_str()));
    !unit && (date::looks_like_date(text) || text.starts_with(|c: char| c.is_alphabetic()))
}

/// The time to maturity in months, from "10 years", "18 months" or "10".
fn tenor(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let text = trimmed("maturity", text)?;
    let shown = shorten(text);
    let invalid = || format!("maturity: \"{shown}\" is not clear. {EXAMPLES}.");
    let end = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(text.len());
    let (number, unit) = text.split_at(end);
    if number.is_empty() {
        return Err(if text.starts_with(['-', '\u{2212}', '\u{2013}']) { format!("maturity must be after the settlement date, not {shown}. {EXAMPLES}.") } else { invalid() });
    }
    if DAYS.contains(&last_word(text).as_str()) {
        return Err(format!("maturity: \"{shown}\" is a time in days or weeks, which is not possible here. Write the maturity date itself, such as 2035-02-15, together with the settlement date, or a time in months, such as \"3 months\"."));
    }
    let months = match unit.trim().trim_end_matches('.').to_lowercase().as_str() {
        u if u.is_empty() || YEARS.contains(&u) => 12.0,
        u if MONTHS.contains(&u) => 1.0,
        _ => return Err(invalid()),
    };
    let Some(n) = read("maturity", number, Kind::Rate, notes)? else { return Err(invalid()) };
    if unit.trim().is_empty() {
        if (1900.0..=9999.0).contains(&n.value) {
            return Err(format!("maturity: \"{shown}\" could be a calendar year. Write the full date, such as {shown}-02-15, or the time to maturity, such as \"10 years\"."));
        }
        notes.push(format!("maturity: \"{shown}\" was read as {shown} years from settlement."));
    }
    let total = n.value * months;
    if total <= 0.0 || total > f64::from(MAX_YEARS * 12) {
        return Err(format!("maturity: {shown} is not possible. The time to maturity must be above 0 and at most {MAX_YEARS} years."));
    }
    Ok(total)
}

impl Terms {
    pub fn read(maturity: &str, settlement: &str, day_count: &str, frequency: u32, notes: &mut Vec<String>) -> Result<Terms, String> {
        let count = DayCount::parse(day_count)?;
        trimmed("maturity", maturity)?;
        if maturity.trim().is_empty() {
            return Err(format!("maturity: this is missing. {EXAMPLES}."));
        }
        let settle = match trimmed("settlement", settlement)? {
            "" => None,
            t => Some(date::parse("settlement", t)?),
        };
        if is_date(maturity) {
            let end = date::parse("maturity", maturity)?;
            let Some(start) = settle else {
                return Err(format!("settlement: this is missing. With a maturity date, also give the date on which the bond is paid for, such as 2026-02-15. Without dates, write the time to maturity instead, such as \"10 years\" ({end} was read as the maturity date)."));
            };
            return Terms::from_dates(start, end, count, frequency);
        }
        let months = tenor(maturity, notes)?;
        if let Some(start) = settle {
            let whole = months.round();
            if (months - whole).abs() > 1e-6 || whole < 1.0 {
                return Err(format!("maturity: {} is not a whole number of months. With a settlement date, write the maturity date itself, such as 2035-02-15.", shorten(maturity)));
            }
            let mut left = 0;
            while f64::from(left) < whole {
                left += 1;
            }
            let end = start.add_months(left);
            notes.push(format!("maturity: {end} is {} after the settlement date.", if left % 12 == 0 { plural(left / 12, "year") } else { plural(left, "month") }));
            return Terms::from_dates(start, end, count, frequency);
        }
        // Equal periods, without a calendar.
        let periods = months / f64::from(step(frequency));
        let near = periods.round();
        let periods = if (periods - near).abs() < 1e-9 && near >= 1.0 { near } else { periods };
        let mut payments = 1;
        while f64::from(payments) < periods {
            payments += 1;
        }
        let to_next = periods - f64::from(payments - 1);
        if to_next < 1.0 {
            notes.push(format!("{} years to maturity are {} coupon periods, so {}% of the current period has passed and its interest has accrued.", short(months / 12.0, 6), short(periods, 6), short((1.0 - to_next) * 100.0, 4)));
        }
        if !matches!(count, DayCount::Thirty360Us) {
            notes.push("day_count has no effect without dates.".into());
        }
        Ok(Terms { dates: None, day_count: count, frequency, payments, period: 1.0, to_next, passed: 1.0 - to_next, left: None })
    }

    fn from_dates(settlement: Date, maturity: Date, day_count: DayCount, frequency: u32) -> Result<Terms, String> {
        if settlement >= maturity {
            return Err(format!("maturity must be after the settlement date, but {maturity} is not after {settlement}. If the bond has not matured, check both dates."));
        }
        if maturity > settlement.add_months(MAX_YEARS * 12) {
            return Err(format!("maturity: {maturity} is more than {MAX_YEARS} years after the settlement date {settlement}. The limit is {MAX_YEARS} years."));
        }
        let step = step(frequency);
        let (mut payments, mut back) = (1, step);
        while maturity.coupon_date(back) > settlement {
            (payments, back) = (payments + 1, back + step);
        }
        let (previous, next) = (maturity.coupon_date(back), maturity.coupon_date(back - step));
        let accrued = day_count.accrued(previous, settlement);
        let period = day_count.period(previous, next, f64::from(frequency));
        let passed = f64::from(accrued) / period;
        let rest = period - f64::from(accrued);
        let calendar = settlement.days_until(next);
        let fallback = payments == 1 && rest <= 0.0;
        let counted = if fallback { f64::from(calendar) } else { day_count.left(settlement, next, rest) };
        let to_next = if fallback { f64::from(calendar) / period } else { 1.0 - passed };
        let dates = Dates { settlement, maturity, previous, next, accrued };
        Ok(Terms { dates: Some(dates), day_count, frequency, payments, period, to_next, passed, left: Some(Left { counted, rest, calendar, fallback }) })
    }

    pub fn date_of(&self, payment: u32) -> Option<Date> {
        let left = i32::try_from(self.payments.checked_sub(payment)?).ok()?;
        self.dates.map(|d| d.maturity.coupon_date(left * step(self.frequency)))
    }

    /// Where the day counts of Excel are not what one expects. `other` gives the result with other
    /// parts of the period (to the next coupon, accrued), in words.
    pub fn day_notes(&self, has_coupon: bool, other: impl Fn(f64, f64) -> String) -> Vec<String> {
        let (Some(d), Some(left)) = (self.dates, self.left) else { return Vec::new() };
        let (title, period, rest) = (self.day_count.title(), short(self.period, 4), short(left.rest, 4));
        let counted = days(left.counted);
        let mut notes = Vec::new();
        if self.day_count.differs_from_sifma(d.previous, d.settlement) {
            let days = d.accrued - 1;
            let passed = f64::from(days) / self.period;
            notes.push(format!("By Excel's count {} days have accrued from {} to {}, and this is used here. The published 30/360 US rule (SIFMA) gives {days}, because it moves the end of February to day 30 before it looks at day 31. With {days} days {}.", d.accrued, d.previous, d.settlement, other(1.0 - passed, passed)));
        }
        if left.fallback {
            notes.push(format!("The last payment is {} away. By the formula of Excel's PRICE (days in the period minus accrued days) it would be {rest} days, from which no sensible yield or duration follows, so the calendar days are used here. With {rest} days {}.", plural(left.calendar, "calendar day"), other(1.0 - self.passed, self.passed)));
        } else if (left.counted - left.rest).abs() > 1e-9 {
            let early = if left.rest < 0.0 { " Because this is below 0, the next coupon date counts as a little before the settlement date." } else { "" };
            notes.push(format!("For the time to the next coupon this calculation uses {period} days in the period minus {} accrued days = {rest}, as Excel's PRICE does.{early} The day count itself gives {counted} until the next coupon. With {counted} {}.", d.accrued, other(left.counted / self.period, self.passed)));
        }
        if left.counted == 0.0 {
            notes.push(format!("The next coupon is {} away, but {title} gives every month 30 days and counts 0 days until it.", plural(left.calendar, "calendar day")));
        }
        if has_coupon && left.rest < 0.0 {
            notes.push(format!("{} days have accrued, more than the {period} days that {title} gives a coupon period, so the accrued interest is more than one coupon. Excel's PRICE does the same.", d.accrued));
        }
        notes
    }

    /// The conventions in words.
    pub fn conventions(&self, reading: Option<String>) -> Vec<String> {
        let f = self.frequency;
        let mut list: Vec<String> = reading.into_iter().collect();
        list.push("Prices are per 100 of face value. The clean price is the quoted one. The dirty price, clean plus accrued interest, is what the buyer pays.".into());
        list.push(match f {
            1 => "The yield is compounded once a year, so it is also the effective annual yield.".into(),
            _ => format!("The yield is compounded {}, like the coupon payments. The effective annual yield is (1 + y/{f})^{f} - 1.", times(f)),
        });
        match self.dates {
            Some(d) => {
                list.push(format!("Day count {}: {} of {} days have accrued.", self.day_count.title(), d.accrued, short(self.period, 4)));
                let step = step(f);
                list.push(format!("Coupon dates are counted back from the maturity date in steps of {}{}. They are not moved for weekends and holidays. A coupon due on the settlement date goes to the seller.", if step == 12 { "1 year".into() } else { plural(step, "month") }, if d.maturity.is_month_end() { ". The bond matures on the last day of a month, so every coupon date is a month end" } else { "" }));
            }
            None => list.push("No dates were given, so all coupon periods are equally long and no day count is used.".into()),
        }
        list.push(format!("Modified duration is Macaulay duration / (1 + y/{f}): about the percentage by which the dirty price falls if the yield rises by 1 percentage point."));
        list.push("Convexity is the second derivative of the price to the yield (as a fraction), divided by the dirty price, in years squared. Some sources show it divided by 100. Change in price ≈ dirty price × (-modified duration × Δy + convexity × Δy² / 2).".into());
        list.push("The value of 1 basis point is how much the price falls if the yield rises by 0.01 percentage points, from the derivative of the price.".into());
        list
    }
}

fn days(n: f64) -> String {
    format!("{} day{}", short(n, 4), if n == 1.0 { "" } else { "s" })
}

pub fn plural(n: i32, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}
