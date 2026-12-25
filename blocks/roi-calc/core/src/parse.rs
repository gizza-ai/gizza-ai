//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Digits before the decimal point of an amount.
pub const MAX_INT_DIGITS: usize = 12;
pub const MAX_DECIMALS: usize = 8;

/// ISO 4217 currencies without decimals, and with 3.
const NO_DECIMALS: &str = "BIF CLP DJF GNF ISK JPY KMF KRW PYG RWF UGX VND VUV XAF XOF XPF";
const THREE_DECIMALS: &str = "BHD IQD JOD KWD LYD OMR TND";
const TWO_DECIMALS: &str = "AED AFN ALL AMD ANG AOA ARS AUD AWG AZN BAM BBD BDT BGN BMD BND BOB BRL BSD BTN BWP BYN BZD CAD CDF CHF CNY COP CRC CUP CVE CZK DKK DOP DZD EGP ERN ETB EUR FJD FKP GBP GEL GHS GIP GMD GTQ GYD HKD HNL HTG HUF IDR ILS INR IRR JMD KES KGS KHR KYD KZT LAK LBP LKR LRD LSL MAD MDL MGA MKD MMK MNT MOP MRU MUR MVR MWK MXN MYR MZN NAD NGN NIO NOK NPR NZD PAB PEN PGK PHP PKR PLN QAR RON RSD RUB SAR SBD SCR SDG SEK SGD SHP SLE SOS SRD SSP STN SVC SYP SZL THB TJS TMT TOP TRY TTD TWD TZS UAH USD UYU UZS VES WST XCD YER ZAR ZMW";
const SYMBOLS: [&str; 30] = [
    "US$", "NZ$", "HK$", "A$", "C$", "R$", "S$", "$", "€", "£", "¥", "₹", "₩", "₫", "₺", "₽", "₴", "₪", "₱", "฿", "₦", "₵", "₡", "Rs", "zł", "Kč", "kr", "Ft", "lei", "R",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Currency {
    /// A symbol, or a code in capitals.
    pub unit: String,
    pub decimals: usize,
    pub before: bool,
    pub gap: bool,
}

/// The first currency that was written. All others must be the same.
#[derive(Default)]
pub struct Context {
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

fn currency(unit: &str, any_case: bool) -> Option<(String, usize)> {
    if SYMBOLS.contains(&unit) {
        return Some((unit.to_string(), if matches!(unit, "₩" | "₫") { 0 } else { 2 }));
    }
    if unit == "Rs." {
        return Some(("Rs".into(), 2));
    }
    let code = if any_case { unit.to_ascii_uppercase() } else { unit.to_string() };
    let listed = |list: &str| code.len() == 3 && list.split(' ').any(|c| c == code);
    let decimals = match () {
        _ if listed(TWO_DECIMALS) => 2,
        _ if listed(NO_DECIMALS) => 0,
        _ if listed(THREE_DECIMALS) => 3,
        _ => return None,
    };
    Some((code, decimals))
}

/// The code for signs that stand for one currency. A bare $ next to USD is a US dollar.
fn iso(unit: &str) -> &str {
    match unit {
        "$" | "US$" => "USD",
        "€" => "EUR",
        "£" => "GBP",
        _ => unit,
    }
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2014}')
}

/// No-break and thin spaces only ever separate thousands.
fn is_group_space(c: char) -> bool {
    matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}')
}

fn cleaned<'a>(field: &str, text: &'a str) -> Result<&'a str, String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible.")),
        None => Ok(text.trim()),
    }
}

/// An amount in units of 10^-8. None if the field is empty. Only `signed` ones can be negative.
pub fn amount(field: &str, text: &str, signed: bool, context: &mut Context) -> Result<Option<i128>, String> {
    let full = cleaned(field, text)?;
    if full.is_empty() {
        return Ok(None);
    }
    let shown = shorten(full);
    let invalid = || format!("{field}: \"{shown}\" is not an amount this field can use. Enter one number such as 5000.");
    let mut negative = false;
    let mut text = full;
    if let Some(inner) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        if !signed {
            return Err(format!("{field}: \"{shown}\" is in brackets, which can mean a negative amount. Enter it without brackets."));
        }
        (negative, text) = (true, inner.trim());
        if text.contains(is_minus) {
            return Err(invalid());
        }
    }
    let first = text.find(|c: char| c.is_ascii_digit() || c == '.' || c == ',').ok_or_else(invalid)?;
    let (before, rest) = text.split_at(first);
    // "Rs.500": this point belongs to the currency.
    let (before, rest) = match rest.strip_prefix('.') {
        Some(r) if before.ends_with("Rs") => (format!("{before}."), r.trim_start()),
        _ => (before.to_string(), rest),
    };
    let signs = before.chars().filter(|c| is_minus(*c) || *c == '+').count();
    if signs > 1 {
        return Err(invalid());
    }
    if before.contains(is_minus) {
        if !signed {
            return Err(format!("{field} is negative ({shown}). {}", match field {
                "cost" => "Enter what you invested as a positive number, such as 10000.",
                _ => "A total is 0 or more. If this is your loss, set returned_is to profit.",
            }));
        }
        negative = true;
    }
    let spaced_before = before.ends_with(char::is_whitespace);
    let before: String = before.chars().filter(|c| !is_minus(*c) && *c != '+').collect();
    let before = before.trim();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '\'' | '\u{2019}') || is_group_space(c))).unwrap_or(rest.len());
    let (typed, after) = rest.split_at(end);
    let typed_len = typed.trim_end_matches(is_group_space).len();
    let (typed, spaced) = (&typed[..typed_len], typed_len < typed.len() || after.starts_with(char::is_whitespace));
    let after = after.trim();

    let total = "Enter one total amount, such as 5000; add several amounts up first.";
    if after.starts_with(|c: char| c.is_ascii_digit()) || (spaced && (after.starts_with([',', '.']) || typed.ends_with([',', '.']))) {
        return Err(format!("{field}: \"{shown}\" could be one number or several. Write one number without spaces, such as 1500."));
    }
    if after.starts_with(|c| is_minus(c) || matches!(c, '+' | '*' | '×' | '~')) || after.starts_with("to ") {
        return Err(format!("{field}: \"{shown}\" is a range or a calculation. {total}"));
    }
    if after.starts_with('%') || after.to_lowercase().starts_with("percent") {
        return Err(format!("{field}: \"{shown}\" is a percentage. Enter an amount of money: a 20% gain on a cost of 5000 is a profit of 1000."));
    }
    let lower = after.to_lowercase();
    if after.contains('/') || lower.split(|c: char| !c.is_alphabetic()).any(|w| matches!(w, "per" | "a" | "each" | "month" | "monthly" | "week" | "weekly" | "year" | "yearly" | "annual" | "annually" | "mo" | "yr" | "pa" | "pm")) {
        return Err(format!("{field}: \"{shown}\" is an amount for each period. Enter the total for the whole time you held the investment."));
    }

    let (mut factor, mut suffix, mut unit) = (1, "", after);
    if currency(after, true).is_none() {
        const MILLION: i128 = 1_000_000;
        for (name, value) in [("thousand", 1000), ("million", MILLION), ("billion", 1000 * MILLION), ("bn", 1000 * MILLION), ("mn", MILLION), ("k", 1000), ("K", 1000), ("m", MILLION), ("M", MILLION)] {
            let Some(r) = after.strip_prefix(name) else { continue };
            // KR is more likely kroner than thousands of rand.
            if r.is_empty() || r != "R" && currency(r.trim(), false).is_some() {
                (factor, suffix, unit) = (value, name, r.trim());
                break;
            }
        }
    }
    let found = match (before, unit) {
        ("", "") => None,
        ("", u) | (u, "") => {
            let (name, decimals) = currency(u, true).ok_or_else(|| {
                if !u.contains(|c: char| c.is_ascii_digit()) && (u.contains(char::is_alphabetic) || !u.is_ascii()) {
                    format!("{field}: \"{}\" is not a currency this tool knows. Enter only the number, or use a sign or code such as $ or EUR.", shorten(u))
                } else {
                    invalid()
                }
            })?;
            let is_code = name.len() == 3 && name.bytes().all(|b| b.is_ascii_uppercase());
            let is_before = !before.is_empty();
            let gap = is_code || if is_before { spaced_before } else { spaced };
            Some(Currency { unit: name, decimals, before: is_before, gap })
        }
        _ => return Err(invalid()),
    };

    let gap = if suffix.len() > 1 { " " } else { "" };
    // Where these are used, a comma separates thousands.
    let comma = found.as_ref().is_some_and(|c| matches!(iso(&c.unit), "USD" | "GBP" | "¥" | "JPY"));
    let three = if comma { Three::Thousands } else { Three::Unclear };
    let (whole, fraction) = digits(field, typed, &format!("{gap}{suffix}"), three, &mut context.notes)?.ok_or_else(invalid)?;
    let whole = whole.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    if fraction.len() > MAX_DECIMALS {
        return Err(format!("{field}: \"{shown}\" has {} decimals. At most {MAX_DECIMALS} are possible, so round it first.", fraction.len()));
    }
    let too_large = || format!("{field} is too large. It must be below 10^{MAX_INT_DIGITS} (a trillion).");
    if whole.len() > MAX_INT_DIGITS {
        return Err(too_large());
    }
    let units = format!("0{whole}{fraction:0<MAX_DECIMALS$}").parse::<i128>().map_err(|_| invalid())? * factor;
    if units >= 10_i128.pow((MAX_INT_DIGITS + MAX_DECIMALS) as u32) {
        return Err(too_large());
    }
    if matches!(suffix, "m" | "M") {
        context.notes.push(format!("{field}: {shown} was read as {} million.", plain(units as f64 / 1e14)));
    }
    if full.starts_with('(') {
        context.notes.push(format!("{field}: {shown} was read as a loss, because brackets mean a negative amount in accounting."));
    }
    if let Some(new) = found {
        match &context.currency {
            Some(old) if iso(&old.unit) != iso(&new.unit) => {
                return Err(format!("{field} is in {}, but cost is in {}. Convert them to one currency and write it the same way in both.", new.unit, old.unit));
            }
            Some(_) => {}
            None => context.currency = Some(new),
        }
    }
    Ok(Some(if negative { -units } else { units }))
}

/// Up to 4 decimals, without zeros at the end.
pub fn plain(v: f64) -> String {
    let s = format!("{v:.4}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[derive(Clone, Copy, PartialEq)]
enum Unit {
    Years,
    Quarters,
    Months,
    Weeks,
    Days,
}

impl Unit {
    fn name(self) -> &'static str {
        match self {
            Self::Years => "year",
            Self::Quarters => "quarter",
            Self::Months => "month",
            Self::Weeks => "week",
            Self::Days => "day",
        }
    }

    fn in_years(self, n: f64) -> f64 {
        match self {
            Self::Years => n,
            Self::Quarters => n / 4.0,
            Self::Months => n / 12.0,
            Self::Weeks => n * 7.0 / crate::DAYS_PER_YEAR,
            Self::Days => n / crate::DAYS_PER_YEAR,
        }
    }
}

pub struct Held {
    pub years: f64,
    /// Between two dates.
    pub days: Option<i64>,
    pub text: String,
}

fn count(n: f64, unit: &str) -> String {
    format!("{} {unit}{}", plain(n), if n == 1.0 { "" } else { "s" })
}

/// The length of time, from "18 months", "1 year 6 months" or a number and period_unit.
pub fn period(text: &str, chosen: &str, notes: &mut Vec<String>) -> Result<Option<Held>, String> {
    let field = "period";
    let chosen = match cleaned("period_unit", chosen)?.to_ascii_lowercase().as_str() {
        "" => None,
        "years" => Some(Unit::Years),
        "months" => Some(Unit::Months),
        "weeks" => Some(Unit::Weeks),
        "days" => Some(Unit::Days),
        other => return Err(format!("period_unit: \"{}\" is not possible. Use one of: years, months, weeks, days.", shorten(other))),
    };
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let invalid = || format!("{field}: \"{shown}\" could not be read. Enter a length such as \"3 years\", \"18 months\", \"90 days\" or \"1 year 6 months\".");
    if text.starts_with(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter how long you held the investment, such as 3 years."));
    }
    let lower = text.to_lowercase();
    let mut rest = lower.as_str();
    let mut parts: Vec<(String, Option<Unit>)> = Vec::new();
    while !rest.is_empty() {
        let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '\'' | '\u{2019}'))).unwrap_or(rest.len());
        let number = &rest[..end];
        if !number.contains(|c: char| c.is_ascii_digit()) {
            return Err(invalid());
        }
        rest = rest[end..].trim_start();
        // "3-year"
        if let Some(r) = rest.strip_prefix(is_minus) {
            if !r.starts_with(char::is_alphabetic) {
                return Err(format!("{field}: \"{shown}\" is a range or a date. Enter one length, such as 3 years, or use start_date and end_date."));
            }
            rest = r;
        }
        let end = rest.find(|c: char| !c.is_alphabetic()).unwrap_or(rest.len());
        let unit = match &rest[..end] {
            "" => None,
            "y" | "yr" | "yrs" | "year" | "years" => Some(Unit::Years),
            "qtr" | "qtrs" | "quarter" | "quarters" => Some(Unit::Quarters),
            "m" | "mo" | "mos" | "mth" | "mths" | "month" | "months" => Some(Unit::Months),
            "w" | "wk" | "wks" | "week" | "weeks" => Some(Unit::Weeks),
            "d" | "day" | "days" => Some(Unit::Days),
            "to" | "or" => return Err(format!("{field}: \"{shown}\" is a range. Enter one length, such as 3 years.")),
            other => return Err(format!("{field}: \"{}\" is not a unit this field knows. Use years, months, weeks or days.", shorten(other))),
        };
        rest = rest[end..].trim_start_matches(['.', ',', '&', ' ', '\u{a0}']);
        if let Some(r) = rest.strip_prefix("and ") {
            rest = r.trim_start();
        }
        parts.push((number.to_string(), unit));
    }
    if parts.len() > 1 && parts.iter().any(|(_, u)| u.is_none()) {
        return Err(format!("{field}: \"{shown}\" has a number without a unit, or a space inside a number. Write it like \"1 year 6 months\" or \"1500 days\"."));
    }
    let mut years = 0.0;
    let mut words = Vec::new();
    let mut last: Option<Unit> = None;
    let single = parts.len() == 1;
    for (number, typed) in parts {
        let Some(unit) = typed.or(chosen) else {
            return Err(format!("{field}: {number} could be years, months or days. Write {number} years, {number} months or {number} days, or set period_unit."));
        };
        if last.is_some_and(|l| l as u8 >= unit as u8) {
            return Err(invalid());
        }
        last = Some(unit);
        if let (Some(t), Some(c), true) = (typed, chosen, single) {
            if t != c {
                notes.push(format!("{field}: used {}s, as written with the number, instead of period_unit {}s.", t.name(), c.name()));
            }
        }
        // 1.125 years cannot be 1125 years.
        let (whole, fraction) = digits(field, &number, &format!(" {}s", unit.name()), if unit == Unit::Years { Three::Decimals } else { Three::Unclear }, notes)?.ok_or_else(invalid)?;
        let n: f64 = format!("0{whole}.{fraction}0").parse().map_err(|_| invalid())?;
        if typed.is_none() && unit == Unit::Years && (1900.0..=2200.0).contains(&n) {
            return Err(format!("{field}: {number} looks like a calendar year. Enter how long you held the investment, such as 3 years, or use start_date and end_date."));
        }
        years += unit.in_years(n);
        words.push(count(n, unit.name()));
    }
    if years == 0.0 {
        return Err(format!("{field} is 0. Enter at least 1 day, or leave it empty to see only the ROI."));
    }
    if years < crate::MIN_YEARS || years > crate::MAX_YEARS {
        return Err(format!("{field} must be from 1 day to {} years, not {shown}.", crate::MAX_YEARS));
    }
    let mut text = words.join(" ");
    if !(single && last == Some(Unit::Years)) {
        text += &format!(" ({})", count(years, "year"));
    } else if years.fract() != 0.0 {
        text += &format!(" ({})", count(years * 12.0, "month"));
    }
    Ok(Some(Held { years, days: None, text }))
}

struct Date {
    text: String,
    day_number: i64,
}

fn date(field: &str, text: &str) -> Result<Option<Date>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let b = text.as_bytes();
    let shape = b.len() == 10 && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() });
    if !shape {
        return Err(format!("{field}: \"{shown}\" is not a date this field can use. Write year-month-day, such as 2024-03-31; other orders can be read in two ways."));
    }
    let part = |from: usize, to: usize| text[from..to].parse::<i64>().unwrap_or(0);
    let (y, m, d) = (part(0, 4), part(5, 7), part(8, 10));
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let length = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    if d < 1 || d > length {
        return Err(format!("{field}: {shown} does not exist. Check the month and the day; the order is year-month-day."));
    }
    if !(1800..=2400).contains(&y) {
        return Err(format!("{field}: the year must be from 1800 to 2400, not {y}."));
    }
    // Days in the civil calendar, with the year starting in March.
    let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let day_number = y * 365 + y / 4 - y / 100 + y / 400 + (m * 153 + 2) / 5 + d;
    Ok(Some(Date { text: text.to_string(), day_number }))
}

/// The time between two dates; the start day itself does not count.
pub fn dates(start: &str, end: &str, notes: &mut Vec<String>) -> Result<Option<Held>, String> {
    let (start, end) = match (date("start_date", start)?, date("end_date", end)?) {
        (None, None) => return Ok(None),
        (Some(_), None) => return Err("end_date is missing. Enter the day you sold, or today's date if you still hold the investment.".into()),
        (None, Some(_)) => return Err("start_date is missing. Enter the day you invested.".into()),
        (Some(s), Some(e)) => (s, e),
    };
    let days = end.day_number - start.day_number;
    if days == 0 {
        return Err("start_date and end_date are the same day. The holding period must be at least 1 day; clear both to see only the ROI.".into());
    }
    if days < 0 {
        return Err(format!("end_date ({}) is before start_date ({}). Swap them.", end.text, start.text));
    }
    let years = days as f64 / crate::DAYS_PER_YEAR;
    // Calendar years, with leap days.
    if days as f64 > crate::MAX_YEARS * 365.25 {
        return Err(format!("The dates are more than {} years apart.", crate::MAX_YEARS));
    }
    // The same day in another year: a visitor may expect whole years.
    if start.text[4..] == end.text[4..] && years.fract() != 0.0 {
        let whole = count(years.round(), "year");
        notes.push(format!("Between dates a year counts as 365 days, as in Excel's XIRR, so leap days make this slightly more than {whole}. For exactly {whole}, clear the dates and enter it as the period."));
    }
    let text = format!("{} ({}), from {} to {}", count(days as f64, "day"), count(years, "year"), start.text, end.text);
    Ok(Some(Held { years, days: Some(days), text }))
}

/// What 1,500 is.
#[derive(Clone, Copy, PartialEq)]
enum Three {
    /// 1500 with a note.
    Unclear,
    /// 1500.
    Thousands,
    /// 1.5.
    Decimals,
}

/// Digits before and after the decimal mark of "1,234.50", "1.234,50", "1'234.50" or
/// "1,23,456". Ok(None) stands for text that is not a number.
fn digits(field: &str, text: &str, k: &str, three: Three, notes: &mut Vec<String>) -> Result<Option<(String, String)>, String> {
    let mut groups = vec![String::new()];
    let mut seps = Vec::new();
    for c in text.chars() {
        if c.is_ascii_digit() {
            groups.last_mut().unwrap().push(c);
        } else {
            seps.push(match c {
                '\u{2019}' => '\'',
                c if is_group_space(c) => ' ',
                c => c,
            });
            groups.push(String::new());
        }
    }
    let Some(&last) = seps.last() else {
        return Ok((!groups[0].is_empty()).then(|| (groups[0].clone(), String::new())));
    };
    let is_mark = |c: char| c == '.' || c == ',';
    if seps.len() == 1 && is_mark(last) {
        let (whole, rest) = (&groups[0], &groups[1]);
        if rest.is_empty() {
            return Ok(None);
        }
        if rest.len() == 3 && !whole.is_empty() && !whole.starts_with('0') && three != Three::Decimals {
            if last == ',' && whole.len() <= 3 {
                // Nobody writes 10,000 for ten.
                if rest != "000" && three != Three::Thousands {
                    notes.push(format!("{field}: {text}{k} was read as {whole}{rest}{k}, with a thousands comma. If you mean {whole}.{rest}{k}, write {whole}.{rest}0{k}."));
                }
                return Ok(Some((format!("{whole}{rest}"), String::new())));
            }
            if last == ',' || whole.len() <= 3 {
                return Err(format!("{field}: {text}{k} could be {whole}{rest}{k} or {whole}.{rest}{k}. Write {whole}{rest}{k} for the first, or {whole}.{rest}0{k} for the second."));
            }
        }
        if last == ',' {
            let w = if whole.is_empty() { "0" } else { whole };
            notes.push(format!("{field}: {text}{k} was read as {w}.{rest}{k}, with a decimal comma."));
        }
        return Ok(Some((whole.clone(), rest.clone())));
    }
    // With two kinds of separator, the last one is the decimal mark: 1.234,50.
    let has_fraction = is_mark(last) && seps[..seps.len() - 1].iter().all(|s| *s != last);
    let (grouped, group_seps, fraction) = if has_fraction { (&groups[..groups.len() - 1], &seps[..seps.len() - 1], groups[groups.len() - 1].clone()) } else { (&groups[..], &seps[..], String::new()) };
    let same = group_seps.iter().all(|s| *s == group_seps[0]);
    if !same || has_fraction && fraction.is_empty() || !well_grouped(grouped, group_seps[0] == ',') {
        return Err(format!("{field}: \"{}\" is not one number. Use separators only between groups of three digits, as in 1,234.50, or leave them out.", shorten(text)));
    }
    Ok(Some((grouped.concat(), fraction)))
}

/// 1,234,567 or, for commas, the Indian 12,34,567.
fn well_grouped(groups: &[String], commas: bool) -> bool {
    let [first, middle @ .., last] = groups else { return false };
    let start = |max: usize| (1..=max).contains(&first.len()) && !first.starts_with('0') && last.len() == 3;
    start(3) && middle.iter().all(|g| g.len() == 3) || commas && !middle.is_empty() && start(2) && middle.iter().all(|g| g.len() == 2)
}
