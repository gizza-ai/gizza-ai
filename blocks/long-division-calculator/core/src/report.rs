//! The written work and the texts.

use gizza_ai_number_text::group;

use crate::{divide::Work, read::Num, Repeat, Solution, MAX_DECIMALS, MAX_PERIOD, MAX_WORK_DECIMALS};

/// Longer decimals are cut in the summary.
const SUMMARY_CHARS: usize = 40;

pub struct Parts<'a> {
    pub dividend: &'a Num,
    pub divisor: &'a Num,
    pub by: u128,
    pub written: &'a Work,
    /// The written work goes on to the end, or to where the digits repeat.
    pub ended: bool,
    pub both_whole: bool,
    pub decimal: &'a str,
    pub repeat: Option<&'a Repeat>,
    pub whole: Option<&'a (String, String)>,
    pub negative: bool,
}

fn minus(s: &str) -> String {
    s.replace('-', "−")
}

/// Negative numbers get brackets after a sign.
fn bracket(s: &str) -> String {
    if s.starts_with('-') { format!("({})", minus(s)) } else { s.to_string() }
}

fn count(n: impl std::fmt::Display, word: &str) -> String {
    let n = n.to_string();
    if n == "1" { format!("1 {word}") } else { format!("{n} {word}s") }
}

/// What is left, at its place after the decimal point.
fn left(w: &Work) -> String {
    let n = w.decimals();
    if n == 0 || w.rest == 0 {
        return w.rest.to_string();
    }
    let text = format!("{:0>width$}", w.rest, width = n + 1);
    let (a, b) = text.split_at(text.len() - n);
    trim(&format!("{a}.{b}"))
}

impl Parts<'_> {
    pub fn summary(&self) -> String {
        let (a, b) = (self.dividend.show(), self.divisor.show());
        let short = if self.decimal.chars().count() > SUMMARY_CHARS {
            // The whole part stays complete.
            let whole = self.decimal.split('.').next().unwrap_or("").len();
            let cut: String = self.decimal.chars().filter(|c| *c != '(').take(whole + 21).collect();
            format!("{}…", minus(cut.trim_end_matches('…')))
        } else {
            minus(self.decimal)
        };
        match self.whole {
            Some((q, r)) if r == "0" => format!("{a} ÷ {b} = {}", minus(q)),
            Some((q, r)) => format!("{a} ÷ {b} = {} remainder {}, or {short} as a decimal", minus(q), minus(r)),
            None => format!("{a} ÷ {b} = {short}"),
        }
    }

    pub fn check(&self) -> String {
        let (a, b) = (self.dividend.show(), bracket(&self.divisor.plain()));
        match (self.whole, self.repeat) {
            (Some((q, r)), _) if r == "0" => format!("{b} × {} = {a}", bracket(q)),
            (Some((q, r)), _) => format!("{b} × {} + {} = {a}", bracket(q), bracket(r)),
            (None, None) => format!("{b} × {} = {a}", bracket(self.decimal)),
            (None, Some(_)) => {
                let w = self.written;
                let signs = if self.dividend.negative || self.divisor.negative { ", without the minus signs" } else { "" };
                format!("{} × {} + {} = {} (the written work{signs})", self.by, trim(&w.quotient_text()), left(w), trim(&w.dividend_text()))
            }
        }
    }

    pub fn steps(&self) -> Vec<String> {
        let (w, by) = (self.written, self.by);
        let mut out = Vec::new();
        let places = self.divisor.fraction.len();
        let own = trim(&w.dividend_text());
        if places > 0 {
            out.push(format!(
                "Move the decimal point of both numbers {} to the right, so that the divisor is a whole number: {} ÷ {} becomes {own} ÷ {by}.",
                count(places, "place"), self.dividend.size(), self.divisor.size()
            ));
        }
        if self.dividend.negative || self.divisor.negative {
            let sign = if self.dividend.is_zero() { "0 has no sign" } else if self.negative { "one of the numbers is negative, so the quotient is negative" } else { "both numbers are negative, so the quotient is positive" };
            out.push(format!("Divide without the minus signs: {own} ÷ {by}. At the end, {sign}."));
        }
        let rest_whole = w.digits[..w.point].iter().try_fold(0u128, |r, d| Some((r * 10 + u128::from(*d)) % by)).unwrap_or(0);
        let whole_end = self.both_whole && w.decimals() > 0;
        let first = w.steps.first().map(|s| s.at);
        match w.steps.first() {
            None if self.dividend.is_zero() => out.push(format!("{by} goes into 0 zero times, so the quotient is 0 and nothing is left.")),
            None if w.decimals() == 0 => out.push(format!("{by} does not go into {own}, so the quotient is 0.")),
            None => out.push(format!("{by} does not go into the number, also with the zeros up to {}, so the quotient is {} so far.", count(w.decimals(), "decimal"), w.quotient_text())),
            Some(s) if s.at >= w.point => {
                let end = if whole_end { format!(", and the remainder is {rest_whole}") } else { String::new() };
                out.push(format!("{by} does not go into {}, so the whole part of the quotient is 0{end}.", digits(&w.digits[..w.point])));
                let zeros = s.at - w.point;
                let zeros = if zeros == 0 { String::new() } else { format!(" and {}", count(zeros, "zero")) };
                out.push(format!("Write the decimal point{zeros} in the quotient, and use digits after the point until {by} goes into the number: {}.", s.part));
            }
            Some(s) if s.at > 0 => out.push(format!("Use digits of {own} from the left until {by} goes into the number: {}.", s.part)),
            Some(_) => {}
        }
        for (i, s) in w.steps.iter().enumerate() {
            let mut line = if s.digit == 0 {
                format!("Divide: {by} does not go into {}, so write 0 in the quotient.", s.part)
            } else {
                format!("Divide: {} ÷ {by} gives {}. Multiply: {} × {by} = {}. Subtract: {} − {} = {}.", s.part, s.digit, s.digit, s.product, s.part, s.product, s.rest)
            };
            if s.at + 1 == w.point && whole_end && first.is_some_and(|f| f < w.point) {
                line += &format!(" All digits are used: the whole part is {} and the remainder is {}.", digits(&w.quotient[w.start()..w.point]), s.rest);
            }
            if let Some(next) = w.steps.get(i + 1) {
                let point = if next.at == w.point { "Write the decimal point in the quotient. " } else { "" };
                line += &format!(" {point}Bring down the {}: {}.", w.digits[next.at], next.part);
            }
            out.push(line);
        }
        out.push(self.ending());
        out
    }

    fn ending(&self) -> String {
        let w = self.written;
        let answer = format!("{} ÷ {} = {}", self.dividend.show(), self.divisor.show(), minus(self.decimal));
        if let (true, Some(Repeat { digits: Some(d), after, .. })) = (self.ended, self.repeat) {
            let when = if *after == 0 { "as before the first decimal".to_string() } else { format!("as after {}", count(after, "decimal")) };
            return format!("{} is left again, {when}. So {d} repeats without end: {answer}.", w.rest);
        }
        if w.rest == 0 {
            return format!("Nothing is left, so the division is complete: {answer}.");
        }
        match self.whole {
            Some((q, r)) if w.decimals() == 0 => format!("All digits are used: {} ÷ {} = {} remainder {}.", self.dividend.show(), self.divisor.show(), minus(q), minus(r)),
            _ => format!("The written work stops here, after {}, with {} left.", count(w.decimals(), "decimal"), left(w)),
        }
    }
}

fn digits(d: &[u8]) -> String {
    d.iter().map(|d| char::from(b'0' + d)).collect()
}

/// Without zeros at the end of the decimals.
fn trim(s: &str) -> String {
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() }
}

/// The work as it is written on paper. With a decimal point, each digit has two columns, so that
/// the point has a place and all digits still stand under each other.
pub fn layout(w: &Work, by: u128) -> String {
    let wide = if w.decimals() > 0 { 2 } else { 1 };
    let front = format!("{by} ) ");
    let column = |i: usize| front.len() + i * wide;
    let last = w.digits.len() - 1;
    let place = |row: &mut Vec<char>, text: &str, end: usize| {
        let start = end + 1 - text.len();
        for (i, c) in text.chars().enumerate() {
            row[column(start + i)] = c;
        }
        column(start)
    };
    let blank = || vec![' '; column(last) + 1];
    let mut rows = Vec::new();
    let point = |mut row: Vec<char>| {
        if wide == 2 {
            row[column(w.point) - 1] = '.';
        }
        row
    };
    let mut quotient = blank();
    place(&mut quotient, &digits(&w.quotient[w.start()..]), last);
    rows.push(point(quotient));
    let mut bar = blank();
    bar[front.len() - 1..].fill('_');
    rows.push(bar);
    let mut dividend = blank();
    place(&mut dividend, &digits(&w.digits), last);
    for (i, c) in front.chars().enumerate() {
        dividend[i] = c;
    }
    rows.push(point(dividend));
    // A digit 0 needs no row: the next digit is brought down at once.
    let written: Vec<_> = w.steps.iter().filter(|s| s.digit != 0).collect();
    for (i, s) in written.iter().enumerate() {
        let mut row = blank();
        let start = place(&mut row, &s.product.to_string(), s.at);
        row[start - 1] = '−';
        rows.push(row);
        let mut line = blank();
        let length = s.part.to_string().len();
        line[column(s.at + 1 - length)..=column(s.at)].fill('-');
        rows.push(line);
        let mut row = blank();
        let (value, at) = written.get(i + 1).map_or((w.rest, last), |n| (n.part, n.at));
        place(&mut row, &value.to_string(), at);
        rows.push(row);
    }
    rows.iter().map(|r| r.iter().collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

/// The other remainder of a division with a negative number. The remainder is not 0.
pub fn convention(w: &Work, dividend: &Num, divisor: &Num, by: u128) -> String {
    let q: i128 = w.quotient_text().parse().unwrap_or(0);
    let (r, by) = (w.rest as i128, by as i128);
    let here = "The quotient is rounded toward 0 here, so the remainder has the sign of the dividend";
    let text = match (dividend.negative, divisor.negative) {
        (true, false) => format!("{here}. The other convention, a remainder that is never negative, gives {} remainder {}. Python and the MOD function of spreadsheets do that too.", -q - 1, by - r),
        (false, true) => format!("{here}. Python and the MOD function of spreadsheets round the quotient down instead: {} remainder {}.", -q - 1, r - by),
        _ => format!("{here}. The other convention, a remainder that is never negative, gives {} remainder {}.", q + 1, by - r),
    };
    minus(&text)
}

/// The written work stops before the end. `all` is how many decimals the end needs.
pub fn stopped(w: &Work, all: Option<usize>) -> String {
    let stop = format!("The written work stops after {}", count(w.decimals(), "decimal"));
    match all {
        Some(n) if n <= MAX_WORK_DECIMALS => format!("{stop}. To see all of it, set work_decimals to {n}."),
        Some(n) => format!("{stop}. All of it needs {n} decimals, more than the limit of {MAX_WORK_DECIMALS}."),
        None => format!("{stop}."),
    }
}

/// The decimal result is longer than what is shown.
pub fn cut(repeat: Option<&Repeat>) -> String {
    let Some(r) = repeat else { return String::new() };
    format!("The decimal result is cut off after {MAX_DECIMALS} decimals, not rounded. {}", sentence(r))
}

fn most() -> String {
    group(&MAX_PERIOD.to_string())
}

fn sentence(r: &Repeat) -> String {
    let from = r.after + 1;
    match r.length {
        Some(n) => format!("Its repeating part has {} and starts at decimal {from}.", count(n, "digit")),
        None => format!("Its repeating part starts at decimal {from} and has more than {} digits.", most()),
    }
}

pub fn text(s: &Solution) -> String {
    let mut rows = Vec::new();
    if let Some((q, r)) = &s.whole {
        rows.push(("Quotient", minus(q)));
        rows.push(("Remainder", minus(r)));
    }
    rows.push(("Decimal", minus(&s.decimal)));
    if let Some(r) = &s.repeat {
        rows.push(("Repeating", match (&r.digits, r.length) {
            (Some(d), Some(n)) => format!("{d} ({}), shown in brackets", count(n, "digit")),
            (_, Some(n)) => format!("{}, from decimal {}", count(n, "digit"), r.after + 1),
            _ => format!("more than {} digits, from decimal {}", most(), r.after + 1),
        }));
    }
    rows.push(("Fraction", s.mixed.as_ref().map_or(minus(&s.fraction), |m| format!("{} = {}", minus(&s.fraction), minus(m)))));
    rows.push(("Check", s.check.clone()));
    let mut out = format!("{}\n\n", s.summary);
    for (name, value) in rows {
        out += &format!("{name:<11}{value}\n");
    }
    out += &format!("\nLong division\n\n{}\n\nSteps\n", s.layout);
    for (i, step) in s.steps.iter().enumerate() {
        out += &format!("{}. {step}\n", i + 1);
    }
    if !s.notes.is_empty() {
        out += "\nNotes\n";
        for n in &s.notes {
            out += &format!("- {n}\n");
        }
    }
    out.trim_end().to_string()
}
