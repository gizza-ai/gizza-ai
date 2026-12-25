//! Reads the list of dated amounts. What could be read in two ways is an error, or is
//! read the usual way with a note.

pub const MAX_CHARS: usize = 100_000;
pub const MAX_FLOWS: usize = 2_000;
/// Digits before the decimal mark of an amount.
pub const MAX_INT_DIGITS: usize = 12;
/// Amounts are rounded to this many decimals.
pub const MAX_DECIMALS: usize = 8;
pub const YEARS: std::ops::RangeInclusive<i64> = 1800..=2400;

const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
const SYMBOLS: [&str; 26] = [
    "US$", "NZ$", "HK$", "A$", "C$", "R$", "S$", "$", "€", "£", "¥", "₹", "₩", "₫", "₺", "₽", "₴", "₪", "₱", "฿", "₦", "Rs", "zł", "Kč", "kr", "Ft",
];
const CODES: &str = "AED ARS AUD BDT BGN BHD BRL CAD CHF CLP CNY COP CZK DKK EGP EUR GBP HKD HUF IDR ILS INR ISK JPY KES KRW KWD LKR MAD MXN MYR NGN NOK NZD PEN PHP PKR PLN QAR RON RUB SAR SEK SGD THB TRY TWD UAH USD VND ZAR";

#[derive(Clone, Debug, PartialEq)]
pub struct Currency {
    pub unit: String,
    pub before: bool,
    pub gap: bool,
}

impl Currency {
    /// A bare $ next to USD is a US dollar.
    fn iso(&self) -> &str {
        match self.unit.as_str() {
            "$" | "US$" => "USD",
            "€" => "EUR",
            "£" => "GBP",
            "₹" | "Rs" => "INR",
            unit => unit,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i64,
    pub month: i64,
    pub day: i64,
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl Date {
    fn new(year: i64, month: i64, day: i64) -> Option<Date> {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let length = match month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => 0,
        };
        (1..=length).contains(&day).then_some(Date { year, month, day })
    }

    /// Days in the civil calendar, with the year starting in March.
    pub fn number(self) -> i64 {
        let (y, m) = if self.month > 2 { (self.year, self.month - 3) } else { (self.year - 1, self.month + 9) };
        y * 365 + y / 4 - y / 100 + y / 400 + (m * 153 + 2) / 5 + self.day
    }
}

#[derive(Debug)]
pub struct Flow {
    pub date: Date,
    /// In units of 10^-8.
    pub units: i128,
}

#[derive(Debug, Default)]
pub struct Flows {
    pub flows: Vec<Flow>,
    pub currency: Option<Currency>,
    pub notes: Vec<String>,
}

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2014}')
}

/// No-break and thin spaces only ever separate thousands.
fn is_group_space(c: char) -> bool {
    matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}')
}

/// The digits at the start, and the rest.
fn digits(s: &str) -> (&str, &str) {
    s.split_at(s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len()))
}

fn int(s: &str) -> i64 {
    s.parse().unwrap_or(i64::MAX)
}

#[derive(Clone, Copy, PartialEq)]
enum Written {
    Known { year: i64, month: i64, day: i64 },
    /// 03/04/2024: the order of the first two is open.
    Open { first: i64, second: i64, year: i64 },
    /// 03/04/24
    Short,
}

struct Found<'a> {
    date: Written,
    /// The year had two digits.
    two_digits: bool,
    /// Had a time of day.
    time: bool,
    text: &'a str,
}

fn month(s: &str) -> Option<(i64, &str)> {
    let (name, rest) = s.split_at(s.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(s.len()));
    let name = name.to_ascii_lowercase();
    let known = |m: &&str| **m == name || name.len() == 3 && m.starts_with(&name) || name == "sept" && m.starts_with("sept");
    Some((MONTHS.iter().position(|m| known(&m))? as i64 + 1, rest))
}

fn ordinal(s: &str) -> &str {
    ["st", "nd", "rd", "th"].iter().find_map(|o| s.strip_prefix(o)).unwrap_or(s)
}

/// A date at the start of the text, and the rest.
fn date_at(s: &str) -> Option<(Written, bool, &str)> {
    let known = |year: &str, month: i64, day: &str| Written::Known { year: int(year), month, day: int(day) };
    let (a, rest) = digits(s);
    if a.is_empty() {
        // Jan 31, 2024
        let (m, rest) = month(s)?;
        let rest = rest.strip_prefix('.').unwrap_or(rest);
        let (d, rest) = digits(rest.strip_prefix([' ', '-'])?);
        let rest = ordinal(rest);
        let rest = rest.strip_prefix(',').unwrap_or(rest);
        let (y, rest) = digits(rest.strip_prefix([' ', '-']).unwrap_or(rest));
        return ((1..=2).contains(&d.len()) && y.len() == 4).then(|| (known(y, m, d), false, rest));
    }
    let sep = rest.chars().next()?;
    if matches!(sep, '-' | '/' | '.') {
        let (b, after) = digits(rest.get(1..)?);
        if (1..=2).contains(&b.len()) {
            let (c, after) = digits(after.strip_prefix(sep)?);
            return match (a.len(), c.len()) {
                (4, 1..=2) => Some((known(a, int(b), c), false, after)),
                (1..=2, 4) => Some((Written::Open { first: int(a), second: int(b), year: int(c) }, false, after)),
                (1..=2, 2) if sep != '.' => Some((Written::Short, false, after)),
                _ => None,
            };
        }
    }
    if a.len() > 2 {
        return None;
    }
    // 31 Jan 2024, 31-Jan-24
    let rest = ordinal(rest);
    let (m, rest) = month(rest.strip_prefix([' ', '-', '/']).unwrap_or(rest))?;
    let rest = rest.strip_prefix(['.', ',']).unwrap_or(rest);
    let sep = rest.chars().next()?;
    let (y, rest) = digits(rest.strip_prefix([' ', '-', '/']).unwrap_or(rest));
    match y.len() {
        4 => Some((known(y, m, a), false, rest)),
        // As Excel reads it.
        2 if matches!(sep, '-' | '/') => {
            let year = int(y) + if int(y) < 30 { 2000 } else { 1900 };
            Some((Written::Known { year, month: m, day: int(a) }, true, rest))
        }
        _ => None,
    }
}

/// Skips "T10:30:00.000+02:00", " 10:30 PM" or nothing.
fn after_time(s: &str) -> &str {
    let clock = |s: &str| -> Option<usize> {
        let (h, r) = digits(s);
        let (m, r) = digits(r.strip_prefix(':')?);
        if !(1..=2).contains(&h.len()) || m.len() != 2 {
            return None;
        }
        let mut r = r;
        if let Some(q) = r.strip_prefix(':') {
            r = digits(q).1;
            if let Some(q) = r.strip_prefix('.') {
                r = digits(q).1;
            }
        }
        Some(s.len() - r.len())
    };
    let Some(t) = s.strip_prefix(['T', ' ']) else { return s };
    let Some(end) = clock(t) else { return s };
    let mut rest = &t[end..];
    for half in [" AM", " PM", " am", " pm", "AM", "PM", "Z", " UTC", " GMT"] {
        rest = rest.strip_prefix(half).unwrap_or(rest);
    }
    // An offset: with a colon, or +0200 right after the time.
    let offset = rest.strip_prefix(' ').unwrap_or(rest);
    if let Some(o) = offset.strip_prefix(['+', '-']) {
        if let Some(end) = clock(o) {
            return &o[end..];
        }
        let (hhmm, after) = digits(o);
        if offset.len() == rest.len() && hhmm.len() == 4 {
            return after;
        }
    }
    rest
}

/// Every date in a line, with the text before and between them, and after the last one.
fn split(line: &str) -> (Vec<Found<'_>>, Vec<&str>) {
    let (mut dates, mut texts) = (Vec::new(), Vec::new());
    let mut from = 0;
    let mut previous = ' ';
    let mut skip = 0;
    for (i, c) in line.char_indices() {
        if i < skip {
            continue;
        }
        let boundary = !previous.is_alphanumeric() && !matches!(previous, '-' | '/' | '.' | ':' | '+' | '\'');
        previous = c;
        if !boundary || !c.is_ascii_alphanumeric() {
            continue;
        }
        let Some((date, two_digits, rest)) = date_at(&line[i..]) else { continue };
        let end = after_time(rest);
        if end.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '-' | '/')) {
            continue;
        }
        let stop = line.len() - end.len();
        texts.push(&line[from..i]);
        dates.push(Found { date, two_digits, time: end.len() < rest.len(), text: &line[i..line.len() - rest.len()] });
        (from, skip, previous) = (stop, stop, ' ');
    }
    texts.push(&line[from..]);
    (dates, texts)
}

/// An amount as it was written.
struct Amount<'a> {
    /// For messages.
    place: String,
    negative: bool,
    number: &'a str,
    /// After a comma that separates it from the date, a further comma is a new column.
    after_comma: bool,
}

struct Reader {
    currency: Option<Currency>,
    brackets: bool,
}

const SEPARATORS: [char; 5] = [',', ';', '\t', '|', ':'];

impl Reader {
    /// `text` is what stands on one side of the date.
    fn amount<'a>(&mut self, place: String, text: &'a str, date_first: bool) -> Result<Amount<'a>, String> {
        let edge = |c: char| c.is_whitespace() || c == '"';
        // The separator next to the date.
        let (sep, text) = if date_first {
            let t = text.trim_start_matches(|c| edge(c) && c != '\t');
            (t.chars().next().filter(|c| SEPARATORS.contains(c)), t.strip_prefix(SEPARATORS).unwrap_or(t))
        } else {
            let t = text.trim_end_matches(|c| edge(c) && c != '\t');
            (t.chars().next_back().filter(|c| SEPARATORS.contains(c)), t.strip_suffix(SEPARATORS).unwrap_or(t))
        };
        let quoted = if date_first { text.trim_start().starts_with('"') } else { text.trim_end().ends_with('"') };
        let text = if date_first {
            text.trim_end_matches(|c| edge(c) || matches!(c, ',' | ';' | '|'))
        } else {
            text.trim_start_matches(|c| edge(c) || c == ';' || c == '|')
        };
        let text = text.trim_matches(edge);
        let shown = shorten(text);
        let bad = |why: &str| Err(format!("{place}: \"{shown}\" {why}"));
        if text.is_empty() {
            return Err(format!("{place}: the amount is missing. Write the date and the amount on one line, such as 2024-01-31, -1000."));
        }
        let Some(first) = text.find(|c: char| c.is_ascii_digit()) else {
            return bad("is not an amount. Write a number such as -1000 or 250.50, and 0 for nothing.");
        };
        let last = text.rfind(|c: char| c.is_ascii_digit()).map_or(first, |i| i + 1);
        // ".5", but not the point of "Rs.500"
        let start = match text[..first].strip_suffix(['.', ',']) {
            Some(b) if !b.ends_with(char::is_alphabetic) => b.len(),
            _ => first,
        };
        let (before, number, after) = (&text[..start], &text[start..last], &text[last..]);
        let minus = before.chars().filter(|c| is_minus(*c)).count();
        let plus = before.matches('+').count();
        let open = before.matches('(').count();
        if after.contains(is_minus) {
            return bad("has the minus sign at the end. Write it in front, such as -1000.");
        }
        if minus + plus + open > 1 || open != after.matches(')').count() {
            return bad("has more than one sign or an unmatched bracket. Write -1000 for money you paid in and 1000 for money you received.");
        }
        if sep.is_none() && minus == 1 && text.strip_prefix(is_minus).is_some_and(|t| t.starts_with(' ')) {
            return bad("can be a negative amount or a dash between the date and the amount. Write -500 without a space for money you paid in, or 500 for money you received.");
        }
        self.brackets |= open == 1;
        if after.trim_start().starts_with('%') {
            return bad("is a percentage. Enter the amount of money.");
        }
        let clean = |s: &str| s.chars().filter(|c| !is_minus(*c) && !matches!(c, '+' | '(' | ')')).collect::<String>().trim().to_string();
        let (left, right) = (clean(before), clean(after));
        let left = left.strip_suffix('.').unwrap_or(&left);
        for (unit, is_before) in [(left, true), (right.as_str(), false)] {
            if unit.is_empty() {
                continue;
            }
            if !SYMBOLS.contains(&unit) && !(unit.len() == 3 && CODES.split(' ').any(|c| c == unit)) {
                if matches!(unit.to_lowercase().as_str(), "k" | "m" | "mn" | "bn" | "b" | "l" | "lakh" | "cr" | "crore" | "million" | "thousand") {
                    return bad("has a short form that can be misread. Write the amount in full, such as 5000.");
                }
                return Err(format!("{place}: \"{}\" next to the amount could not be read. Only a date, an amount and a currency are possible, such as 2024-01-31, -1000. Remove other columns and text.", shorten(unit)));
            }
            let gap = if is_before { before.trim_end_matches(is_minus).ends_with(' ') } else { after.starts_with(char::is_whitespace) };
            let new = Currency { unit: unit.to_string(), before: is_before, gap: gap || unit.chars().all(char::is_alphabetic) };
            match &self.currency {
                Some(old) if old.iso() != new.iso() => {
                    return Err(format!("{place}: this amount is in {}, but an earlier one is in {}. Convert all amounts to one currency.", new.unit, old.unit));
                }
                Some(_) => {}
                None => self.currency = Some(new),
            }
        }
        if let Some(other) = number.chars().find(|c| !c.is_ascii_digit() && !matches!(c, '.' | ',' | '\'' | '\u{2019}') && !is_group_space(*c)) {
            return bad(match other {
                ' ' | '\t' | ';' | '|' | '"' => "could be one number or several. Write one amount per date, without spaces inside it, such as 1500.",
                'e' | 'E' => "has an exponent. Write the amount in full, such as 100000.",
                _ => "is not one number. Write one amount per date, such as -1000; add up sums first.",
            });
        }
        Ok(Amount { place, negative: minus + open > 0, number, after_comma: sep == Some(',') && !quoted })
    }
}

/// What is known about the decimal mark from one amount.
enum Mark {
    /// No mark, or it does not matter.
    None,
    Known(char),
    /// 1,500 or 1.500
    Open(char),
}

/// Splits "1,234.50" into groups and separators.
fn groups(number: &str) -> (Vec<&str>, Vec<char>) {
    let seps = number.chars().filter(|c| !c.is_ascii_digit()).map(|c| if c == '\u{2019}' { '\'' } else if is_group_space(c) { ' ' } else { c }).collect();
    (number.split(|c: char| !c.is_ascii_digit()).collect(), seps)
}

fn other(mark: char) -> char {
    if mark == ',' { '.' } else { ',' }
}

fn mark(number: &str) -> Mark {
    let (groups, seps) = groups(number);
    let marks: Vec<char> = seps.iter().copied().filter(|c| matches!(c, '.' | ',')).collect();
    let Some(last) = marks.last().copied() else { return Mark::None };
    if marks.iter().any(|c| *c != last) || marks.len() == 1 && seps.len() > 1 {
        return Mark::Known(last);
    }
    if marks.len() > 1 {
        return Mark::Known(other(last));
    }
    let (whole, fraction) = (groups[0], groups[1]);
    if fraction.len() == 3 && (1..=3).contains(&whole.len()) && !whole.starts_with('0') {
        // Nobody writes 10,000 for ten.
        if last == ',' && fraction == "000" { Mark::Known('.') } else { Mark::Open(last) }
    } else {
        Mark::Known(last)
    }
}

/// 1,234,567 or, for commas, the Indian 12,34,567.
fn well_grouped(groups: &[&str], sep: char) -> bool {
    let [first, middle @ .., last] = groups else { return false };
    let start = |max: usize| (1..=max).contains(&first.len()) && !first.starts_with('0') && last.len() == 3;
    start(3) && middle.iter().all(|g| g.len() == 3) || sep == ',' && !middle.is_empty() && start(2) && middle.iter().all(|g| g.len() == 2)
}

/// The amount in units of 10^-8, given the decimal mark.
fn units(a: &Amount, decimal: char) -> Result<i128, String> {
    let shown = shorten(a.number);
    let (groups, seps) = groups(a.number);
    let (whole, fraction, inner) = match seps.last() {
        Some(last) if *last == decimal => (&groups[..groups.len() - 1], groups[groups.len() - 1], &seps[..seps.len() - 1]),
        _ => (&groups[..], "", &seps[..]),
    };
    if !inner.is_empty() && (inner.iter().any(|s| *s != inner[0] || *s == decimal) || !well_grouped(whole, inner[0])) {
        return Err(format!("{}: \"{shown}\" is not one number. Use separators only between groups of three digits, as in 1,234.50, or leave them out.", a.place));
    }
    let whole = whole.concat();
    if whole.len() > 1 && whole.starts_with('0') {
        return Err(format!("{}: \"{shown}\" starts with a zero. Check that the whole amount is there, and write it without the zero.", a.place));
    }
    if whole.len() > MAX_INT_DIGITS {
        return Err(format!("{}: \"{shown}\" is too large. Amounts must be below 1,000,000,000,000; enter all of them in thousands, which gives the same rate.", a.place));
    }
    // Up to one digit more, to round.
    let mut value: i128 = whole.parse().unwrap_or(0);
    for i in 0..=MAX_DECIMALS {
        value = value * 10 + fraction.as_bytes().get(i).map_or(0, |d| i128::from(d - b'0'));
    }
    let value = (value + 5) / 10;
    Ok(if a.negative { -value } else { value })
}

pub fn flows(text: &str, date_format: &str) -> Result<Flows, String> {
    let mut day_first = match date_format.trim().to_ascii_lowercase().as_str() {
        "" | "auto" => None,
        "day_first" => Some(true),
        "month_first" => Some(false),
        other => return Err(format!("date_format: \"{}\" is not possible. Use auto, day_first or month_first.", shorten(other))),
    };
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The list is too long. At most {MAX_CHARS} characters and {MAX_FLOWS} cash flows are possible."));
    }
    // A line break that was escaped once too often; a backslash has no other meaning here.
    let text = text.replace("\\r", "").replace("\\n", "\n").replace("\\t", "\t");
    let text = text.trim_start_matches('\u{feff}');
    let mut reader = Reader { currency: None, brackets: false };
    let mut dates: Vec<(String, Found)> = Vec::new();
    let mut amounts: Vec<Amount> = Vec::new();
    let mut seen_line = false;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let header = !seen_line && !line.contains(|c: char| c.is_ascii_digit());
        seen_line = true;
        let (found, texts) = split(line);
        if found.is_empty() {
            if header {
                continue;
            }
            let number = digits(line).0;
            let serial = number.len() == 5 && (20_000..80_000).contains(&int(number));
            return Err(format!(
                "Line {}: no date found in \"{}\". {}",
                i + 1,
                shorten(line),
                if serial { "If the number at the start is a spreadsheet's date number, format that column as a date first." } else { "Write one cash flow per line: the date and the amount, such as 2024-01-31, -1000." }
            ));
        }
        let date_first = texts[0].trim_matches(|c: char| c.is_whitespace() || c == '"').is_empty();
        if amounts.len() + found.len() > MAX_FLOWS {
            return Err(format!("There are more than {MAX_FLOWS} cash flows. Add up the amounts of each week or month first."));
        }
        let texts = if date_first {
            &texts[1..]
        } else {
            let end = texts[texts.len() - 1];
            if !end.trim_matches(|c: char| c.is_whitespace() || matches!(c, '"' | ',' | ';' | '|')).is_empty() {
                return Err(format!("Line {}: \"{}\" has text on both sides of the date. Write only the date and one amount, such as 2024-01-31, -1000.", i + 1, shorten(line)));
            }
            &texts[..texts.len() - 1]
        };
        for (date, text) in found.into_iter().zip(texts) {
            let place = format!("Line {} ({})", i + 1, date.text);
            amounts.push(reader.amount(place.clone(), text, date_first)?);
            dates.push((place, date));
        }
    }
    if amounts.is_empty() {
        return Err("There are no cash flows yet. Write one per line, the date and the amount: 2024-01-31, -1000 for money you paid in and 2025-01-31, 1100 for money you received.".into());
    }

    let mut notes = Vec::new();
    // The order of day and month, if one of the dates shows it.
    let order_given = day_first.is_some();
    let mut shows: [Option<&str>; 2] = [None, None];
    let mut open: Option<(&str, i64, i64, i64)> = None;
    for (place, date) in &dates {
        match date.date {
            Written::Short => return Err(format!("{place}: write the year with four digits, such as 2024-01-31.")),
            Written::Open { first, second, .. } if first > 12 => shows[1] = shows[1].or((second <= 12).then_some(date.text)),
            Written::Open { second, .. } if second > 12 => shows[0] = shows[0].or(Some(date.text)),
            Written::Open { first, second, year } if first != second => open = open.or(Some((date.text, first, second, year))),
            _ => {}
        }
    }
    if !order_given {
        match (shows, open) {
            ([Some(a), Some(b)], _) => return Err(format!("{a} has the month first, but {b} has the day first. Write all dates as year-month-day, such as 2024-01-31.")),
            ([m, d], Some((text, first, second, year))) => {
                let Some(proof) = m.or(d) else {
                    let read = |month, day| Date { year, month, day };
                    return Err(format!("{text} could be {} or {}. Set date_format to day_first or month_first, or write dates as year-month-day.", read(second, first), read(first, second)));
                };
                day_first = Some(d.is_some());
                let (order, month, day) = if d.is_some() { ("day", second, first) } else { ("month", first, second) };
                notes.push(format!("Dates were read with the {order} first, because {proof} can only be read that way. So {text} is {}.", Date { year, month, day }));
            }
            ([_, d], None) => day_first = Some(d.is_some()),
        }
    }
    let mut result = Vec::with_capacity(dates.len());
    for (place, date) in &dates {
        let (year, month, day) = match date.date {
            Written::Known { year, month, day } => (year, month, day),
            Written::Open { first, second, year } if day_first == Some(true) => (year, second, first),
            Written::Open { first, second, year } => (year, first, second),
            Written::Short => unreachable!("refused above"),
        };
        let Some(d) = Date::new(year, month, day) else {
            let hint = match date.date {
                Written::Open { .. } if order_given => "with the chosen date_format. Check the day and the month, or change date_format.",
                Written::Open { .. } => "in the calendar. Check the day and the month.",
                _ => "in the calendar. Check the day and the month; after a year the order is year-month-day.",
            };
            return Err(format!("{place}: this date does not exist {hint}"));
        };
        if !YEARS.contains(&year) {
            return Err(format!("{place}: the year must be from {} to {}.", YEARS.start(), YEARS.end()));
        }
        result.push(d);
    }
    if let Some(i) = dates.iter().position(|(_, d)| d.two_digits) {
        notes.push(format!("Years with two digits were read as in Excel, 00 to 29 as 2000 to 2029 and 30 to 99 as 1930 to 1999. So {} is {}.", dates[i].1.text, result[i]));
    }
    if dates.iter().any(|(_, d)| d.time) {
        notes.push("Times of day and UTC offsets were ignored. The dates count as written.".into());
    }

    // The decimal mark, if one of the amounts shows it.
    let mut proof: [Option<&str>; 2] = [None, None];
    let mut unclear: Option<(&Amount, char)> = None;
    for a in &amounts {
        match mark(a.number) {
            Mark::Known(',') if a.after_comma => {
                return Err(format!("{}: \"{}\" could be one amount with a decimal comma or two columns. Write a decimal point, such as 12.50, or put a semicolon or a tab between date and amount.", a.place, shorten(a.number)));
            }
            Mark::Known(c) => {
                let slot = &mut proof[usize::from(c == ',')];
                *slot = slot.or(Some(a.number));
            }
            Mark::Open(c) => unclear = unclear.or(Some((a, c))),
            Mark::None => {}
        }
    }
    let decimal = match proof {
        [Some(point), Some(comma)] => {
            return Err(format!("\"{}\" has a decimal point or thousands commas, but \"{}\" the other way round. Write all amounts the same way, such as 1234.50.", shorten(point), shorten(comma)));
        }
        [_, Some(_)] => ',',
        _ => '.',
    };
    if let Some((a, c)) = unclear {
        let (whole, rest) = a.number.split_at(a.number.find(c).unwrap_or(0));
        let rest = &rest[1..];
        match proof[0].or(proof[1]) {
            // 1,500 next to 12.50 is the usual way.
            Some(_) if c == ',' && decimal == '.' => {}
            Some(p) => {
                let read = if c == decimal { format!("{whole}.{rest}") } else { format!("{whole}{rest}") };
                notes.push(format!("{} was read as {read}, because {} shows which mark is the decimal one.", a.number, shorten(p)));
            }
            None if c == '.' => {
                return Err(format!("{}: {} could be {whole}{rest} or {whole}.{rest}. Write {whole}{rest} for the first, or {whole}.{rest}0 for the second.", a.place, a.number));
            }
            None if unclear_both(&amounts) => {
                return Err(format!("{} has a comma and other amounts have a point before three digits, so it is not clear which one is the decimal mark. Write all amounts without thousands separators, such as 1234.50.", a.number));
            }
            None => notes.push(format!("{} was read as {whole}{rest}, with a thousands comma. If you mean {whole}.{rest}, write {whole}.{rest}0.", a.number)),
        }
    } else if let (',', Some(p)) = (decimal, proof[1]) {
        notes.push(format!("Amounts were read with a decimal comma, as in {}.", shorten(p)));
    }
    let mut list = Vec::with_capacity(amounts.len());
    for (a, date) in amounts.iter().zip(result) {
        list.push(Flow { date, units: units(a, decimal)? });
    }
    if reader.brackets {
        notes.push("Amounts in brackets were read as negative.".into());
    }
    Ok(Flows { flows: list, currency: reader.currency, notes })
}

/// 1,500 and 1.500 in the same list.
fn unclear_both(amounts: &[Amount]) -> bool {
    amounts.iter().any(|a| matches!(mark(a.number), Mark::Open('.')))
}
