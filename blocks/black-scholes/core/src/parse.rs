//! Reads the fields. Text with two plausible readings is an error, or is read the usual way
//! with a note. `<spot>` in a message stands for the name of a field; see `Names`.

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Before and after the decimal point of a price.
pub const MAX_DIGITS: usize = 12;
pub const MAX_YEARS: f64 = 100.0;
pub const MAX_VOLATILITY: f64 = 1000.0;
pub const RATE_RANGE: (f64, f64) = (-20.0, 200.0);
/// A volatility below this, without a % sign, could be a decimal: 1.5 is 1.5% or 150%.
pub const UNCLEAR_VOLATILITY: f64 = 3.0;
const UNCLEAR_RATE: f64 = 1.0;

const SYMBOLS: [&str; 5] = ["$", "€", "£", "¥", "₹"];
const CODES: [&str; 12] = ["USD", "EUR", "GBP", "JPY", "INR", "CHF", "CAD", "AUD", "NZD", "HKD", "SGD", "BRL"];

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", s.get(..end).unwrap_or_default()),
        None => s.to_string(),
    }
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2014}')
}

fn cleaned<'a>(field: &str, text: &'a str) -> Result<&'a str, String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible.")),
        None => Ok(text.trim()),
    }
}

/// Only digits and at most one point, with at least one digit.
fn is_plain(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit() || b == b'.') && s.bytes().filter(|b| *b == b'.').count() <= 1 && s.bytes().any(|b| b.is_ascii_digit())
}

/// Without noise and without zeros at the end.
pub fn trim(v: f64) -> String {
    let s = format!("{v:.10}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// One price as it was written.
pub struct Price<'a> {
    field: &'static str,
    shown: String,
    number: &'a str,
    currency: Option<&'static str>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Commas {
    None,
    Decimal,
    Thousands,
    /// 1,500
    Open,
}

fn currency(s: &str) -> Option<&'static str> {
    let code = SYMBOLS.iter().chain(&CODES).copied().find(|c| *c == s)?;
    Some(match code {
        "$" => "USD",
        "€" => "EUR",
        "£" => "GBP",
        "¥" => "JPY",
        "₹" => "INR",
        c => c,
    })
}

/// 1,234,567 or, as in India, 12,34,567.
fn grouped(parts: &[&str]) -> bool {
    let Some((last, before)) = parts.split_last() else { return false };
    let Some((first, middle)) = before.split_first() else { return false };
    let size = if middle.iter().all(|p| p.len() == 3) { 3 } else { 2 };
    last.len() == 3 && (1..=size).contains(&first.len()) && *first != "0" && middle.iter().all(|p| p.len() == size)
}

impl<'a> Price<'a> {
    /// None if the field is empty.
    pub fn read(field: &'static str, text: &'a str) -> Result<Option<Self>, String> {
        let text = cleaned(field, text)?;
        if text.is_empty() {
            return Ok(None);
        }
        let shown = shorten(text);
        let invalid = |hint: &str| Err(format!("{field}: \"{shown}\" is not a price this tool can read. Enter one number per share, such as 42 or 4.76{hint}."));
        if text.starts_with(is_minus) || text.starts_with('(') {
            return Err(format!("{field} must be above 0, not {shown}."));
        }
        let is_mark = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',');
        let Some(start) = text.find(is_mark) else { return invalid("") };
        let (before, rest) = text.split_at(start);
        let end = rest.find(|c| !is_mark(c)).unwrap_or(rest.len());
        let (number, after) = rest.split_at(end);
        let (before, after) = (before.trim(), after.trim());
        if after.contains('/') {
            return invalid(". Write fractions as decimals: 5 1/4 is 5.25");
        }
        if after.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '\'' | '\u{2019}')) {
            return invalid(". Leave out spaces and apostrophes inside a number: 1500");
        }
        if after == "%" {
            return invalid(", not a percentage");
        }
        if matches!(after, "k" | "K" | "m" | "M") {
            return invalid(". Write the number in full: 5k is 5000");
        }
        let currency = match (before, after) {
            ("", "") => None,
            ("", c) | (c, "") => match currency(c) {
                Some(c) => Some(c),
                None => return invalid(", with nothing else except a sign such as $ or a code such as EUR"),
            },
            _ => return invalid(""),
        };
        Ok(Some(Price { field, shown, number, currency }))
    }

    /// What the commas mean, from this number alone.
    fn commas(&self) -> Result<Commas, String> {
        let unclear = || Err(format!("{}: \"{}\" is not clear. Write the number without a thousands separator and with a decimal point, such as 1234.50.", self.field, self.shown));
        let (commas, points) = (self.number.matches(',').count(), self.number.matches('.').count());
        let parts: Vec<&str> = self.number.split([',', '.']).collect();
        if commas == 0 && points <= 1 {
            return Ok(Commas::None);
        }
        if commas == 0 {
            // 1.234.567
            return if grouped(&parts) { Ok(Commas::Decimal) } else { unclear() };
        }
        if points > 0 {
            let decimal_comma = self.number.rfind(',') > self.number.rfind('.');
            if (if decimal_comma { commas } else { points }) != 1 {
                return unclear();
            }
            return match parts.split_last() {
                Some((_, whole)) if grouped(whole) => Ok(if decimal_comma { Commas::Decimal } else { Commas::Thousands }),
                _ => unclear(),
            };
        }
        if grouped(&parts) {
            return Ok(if commas == 1 { Commas::Open } else { Commas::Thousands });
        }
        if commas == 1 { Ok(Commas::Decimal) } else { unclear() }
    }
}

/// A price and the number of its decimals, without zeros at the end.
pub type Read = (f64, usize);

/// The prices together, because "1,500" depends on how the others are written.
pub fn prices(list: &[Option<Price>], notes: &mut Vec<String>) -> Result<Vec<Option<Read>>, String> {
    let given = || list.iter().flatten();
    let mut currencies = given().filter_map(|p| p.currency.map(|c| (p.field, c)));
    if let Some((first, a)) = currencies.next() {
        if let Some((other, b)) = currencies.find(|(_, c)| *c != a) {
            return Err(format!("{first} is in {a}, but {other} is in {b}. Write all prices in the same currency. For a currency option, enter the exchange rates without a currency."));
        }
    }
    let commas = given().map(Price::commas).collect::<Result<Vec<_>, _>>()?;
    let decimal = commas.contains(&Commas::Decimal);
    let mut kinds = commas.iter();
    list.iter()
        .map(|p| {
            let (Some(p), Some(kind)) = (p, p.as_ref().and_then(|_| kinds.next())) else { return Ok(None) };
            if *kind == Commas::Open && decimal {
                let (a, b) = (p.number.replace(',', ""), p.number.replace(',', "."));
                return Err(format!("{}: \"{}\" could be {a} or {b}, because another price has a decimal comma. Write {a} or {b}.", p.field, p.shown));
            }
            let number = match kind {
                Commas::Decimal => p.number.replace('.', "").replace(',', "."),
                _ => p.number.replace(',', ""),
            };
            let (whole, fraction) = number.split_once('.').unwrap_or((&number, ""));
            // 1.500, where a comma would be 1500 for others.
            let could_be_thousands = *kind == Commas::None && fraction.len() == 3 && (1..=3).contains(&whole.len()) && whole != "0";
            if could_be_thousands && decimal {
                let b = p.number.replace('.', "");
                return Err(format!("{}: \"{}\" could be {b} or {}, because another price has a decimal comma. Write {b}, or {number}0.", p.field, p.shown, trim(number.parse().unwrap_or(0.0))));
            }
            let fraction = fraction.trim_end_matches('0');
            if whole.trim_start_matches('0').len() > MAX_DIGITS || fraction.len() > MAX_DIGITS {
                return Err(format!("{}: {} has too many digits. At most {MAX_DIGITS} before and {MAX_DIGITS} after the decimal point are possible.", p.field, p.shown));
            }
            let value: f64 = number.parse().map_err(|_| format!("{}: \"{}\" is not a price this tool can read. Enter one number per share, such as 42 or 4.76.", p.field, p.shown))?;
            if value <= 0.0 {
                return Err(format!("{} must be above 0.", p.field));
            }
            match kind {
                Commas::Open => notes.push(format!("{}: {} was read as {}, with a thousands comma. Write {} if you meant that.", p.field, p.number, number, p.number.replace(',', "."))),
                Commas::Decimal => notes.push(format!("{}: {} was read as {}.", p.field, p.number, trim(value))),
                Commas::None if could_be_thousands => {
                    notes.push(format!("{}: {} was read with a decimal point, not as {}.", p.field, p.number, p.number.replace('.', "")));
                }
                _ => {}
            }
            Ok(Some((value, fraction.len())))
        })
        .collect()
}

/// A percentage per year, as 6 for 6%. None if the field is empty.
pub fn percentage(field: &str, text: &str, volatility: bool, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let example = if volatility { "20 or 20%" } else { "5 or 4.25%" };
    let invalid = || format!("{field}: \"{shown}\" is not a percentage this tool can read. Enter one number per year, such as {example}.");
    let lower = text.to_lowercase();
    let (number, signed) = match lower.strip_suffix('%').or_else(|| lower.strip_suffix("percent")) {
        Some(n) => (n.trim(), true),
        None => (lower.as_str(), false),
    };
    let (negative, digits) = match number.strip_prefix(is_minus) {
        Some(r) => (true, r.trim_start()),
        None => (false, number.strip_prefix('+').unwrap_or(number)),
    };
    if let Some((whole, fraction)) = digits.split_once(',') {
        if fraction.len() == 3 && whole.bytes().any(|b| b != b'0') {
            return Err(format!("{field}: \"{shown}\" is not clear. Write the percentage with a decimal point and without a thousands separator."));
        }
    }
    let plain = digits.replacen(',', ".", 1);
    if !is_plain(&plain) {
        return Err(invalid());
    }
    let size: f64 = plain.parse().map_err(|_| invalid())?;
    let value = if negative && size > 0.0 { -size } else { size };
    let unclear = if volatility { UNCLEAR_VOLATILITY } else { UNCLEAR_RATE };
    if !signed && size > 0.0 && size < unclear {
        let (part, whole) = (trim(value), trim(value * 100.0));
        return Err(format!("{field}: \"{shown}\" could be {part}% or {whole}%. Write {part}% or {whole}%, with the % sign."));
    }
    let (min, max) = if volatility { (0.0, MAX_VOLATILITY) } else { RATE_RANGE };
    if !(min..=max).contains(&value) {
        return Err(format!("{field} must be from {min}% to {max}% per year, not {shown}. Enter percent, not basis points."));
    }
    if digits.contains(',') {
        notes.push(format!("{field}: {shown} was read as {}%, with a decimal comma.", trim(value)));
    }
    Ok(Some(value))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Days,
    Weeks,
    Months,
    Years,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Time {
    pub years: f64,
    /// "30 trading days"
    pub text: String,
}

/// `days_per_year` is 365 or 252 and only applies to days. None if the field is empty.
pub fn time(text: &str, unit: &str, days_per_year: f64, notes: &mut Vec<String>) -> Result<Option<Time>, String> {
    let chosen = match unit.trim().to_lowercase().as_str() {
        "" => None,
        "days" => Some(Unit::Days),
        "weeks" => Some(Unit::Weeks),
        "months" => Some(Unit::Months),
        "years" => Some(Unit::Years),
        _ => return Err("<time_unit> must be days, weeks, months or years.".into()),
    };
    let text = cleaned("<time>", text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let invalid = || format!("<time>: \"{shown}\" could not be read. Enter one number with its unit, such as 30 days, 6 months or 0.5 years.");
    if text.starts_with(is_minus) {
        return Err(format!("<time> must be 0 or more, not {shown}. An option that has expired has no price."));
    }
    let end = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(text.len());
    let (number, rest) = text.split_at(end);
    let rest = rest.trim().to_lowercase();
    if !number.is_empty() && rest.starts_with(|c: char| is_minus(c) || c == '/') {
        return Err(format!("<time>: \"{shown}\" is a date or a calculation. Enter the time from today until expiry, such as 30 days."));
    }
    let written = match rest.as_str() {
        "" => None,
        "d" | "day" | "days" => Some(Unit::Days),
        "w" | "wk" | "wks" | "week" | "weeks" => Some(Unit::Weeks),
        "mo" | "mos" | "month" | "months" => Some(Unit::Months),
        "y" | "yr" | "yrs" | "year" | "years" => Some(Unit::Years),
        "m" => return Err(format!("<time>: \"{shown}\" could be months or minutes. Write the unit in full, such as 6 months.")),
        "h" | "hour" | "hours" | "min" | "minutes" => return Err(format!("<time>: \"{shown}\": write hours as a part of a day. 6 hours are 0.25 days.")),
        r if r.contains("calendar") || r.contains("trading") || r.contains("business") => {
            return Err(format!("<time>: \"{shown}\": write only the number of days, and choose calendar or trading days with <day_count>."));
        }
        _ => return Err(invalid()),
    };
    if let Some((whole, fraction)) = number.split_once(',') {
        if fraction.len() == 3 && whole != "0" {
            return Err(format!("<time>: \"{shown}\" is not clear. Write the number without a thousands separator, or with a decimal point."));
        }
    }
    let plain = number.replacen(',', ".", 1);
    if !is_plain(&plain) {
        return Err(invalid());
    }
    let value: f64 = plain.parse().map_err(|_| invalid())?;
    if value == 0.0 {
        return Ok(Some(Time { years: 0.0, text: "none, the option expires now".into() }));
    }
    let unit = match (written, chosen) {
        (Some(w), Some(c)) if w != c => {
            notes.push(format!("<time>: the unit you wrote in \"{shown}\" was used, not <time_unit>."));
            w
        }
        (Some(w), _) => w,
        (None, Some(c)) => {
            if c == Unit::Days && value < 1.0 {
                return Err(format!("<time>: {shown} days is less than one day. Write \"{0} years\" or \"{0} days\", whichever you mean.", trim(value)));
            }
            c
        }
        (None, None) => return Err(format!("<time>: is \"{shown}\" in days or in years? Write the unit, such as \"{0} days\" or \"{0} years\", or set <time_unit>.", trim(value))),
    };
    let (per_year, name) = match unit {
        Unit::Days if days_per_year == 252.0 => (252.0, "trading day"),
        Unit::Days => (365.0, "calendar day"),
        Unit::Weeks => (365.0 / 7.0, "week"),
        Unit::Months => (12.0, "month"),
        Unit::Years => (1.0, "year"),
    };
    let years = value / per_year;
    if years > MAX_YEARS {
        let hint = if unit == Unit::Years { " Enter the time until expiry, not a calendar year." } else { "" };
        return Err(format!("<time> must be at most {MAX_YEARS} years, not {shown}.{hint}"));
    }
    if years < 1e-7 {
        return Err(format!("<time>: {shown} is too short. Enter 0 for an option that expires now."));
    }
    if number.contains(',') {
        notes.push(format!("<time>: {shown} was read as {}, with a decimal comma.", trim(value)));
    }
    let plural = if value == 1.0 { "" } else { "s" };
    let mut text = format!("{} {name}{plural}", trim(value));
    if unit != Unit::Years {
        text += &format!(" = {} years", trim((years * 1e6).round() / 1e6));
    }
    Ok(Some(Time { years, text }))
}
