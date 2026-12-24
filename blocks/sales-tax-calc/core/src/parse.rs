//! Reads the amount and the rate. Text with two plausible readings is an error, or
//! is read the usual way with a note.
use crate::{decimals_text, pow10, trimmed, MAX_DECIMALS};

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Digits before the decimal point: 15 keeps every product far inside i128.
pub const MAX_INT_DIGITS: usize = 15;
/// In percent, for the total of all parts.
pub const MAX_RATE: i128 = 1000;
pub const MAX_PARTS: usize = 10;

/// ISO 4217 currencies without decimals, and with 3.
const NO_DECIMALS: &str = "BIF CLP DJF GNF ISK JPY KMF KRW PYG RWF UGX VND VUV XAF XOF XPF";
const THREE_DECIMALS: &str = "BHD JOD KWD LYD OMR TND";
const TWO_DECIMALS: &str = "AED AFN ALL AMD ANG AOA ARS AUD AWG AZN BAM BBD BDT BGN BMD BND BOB BRL BSD BTN BWP BYN BZD CAD CDF CHF CNY COP CRC CUP CVE CZK DKK DOP DZD EGP ERN ETB EUR FJD FKP GBP GEL GHS GIP GMD GTQ GYD HKD HNL HTG HUF IDR ILS INR IRR JMD KES KGS KHR KYD KZT LAK LBP LKR LRD LSL MAD MDL MGA MKD MMK MNT MOP MRU MUR MVR MWK MXN MYR MZN NAD NGN NIO NOK NPR NZD PAB PEN PGK PHP PKR PLN QAR RON RSD RUB SAR SBD SCR SDG SEK SGD SHP SLE SOS SRD SSP STN SVC SYP SZL THB TJS TMT TOP TRY TTD TWD TZS UAH USD UYU UZS VES WST XCD YER ZAR ZMW";
const SYMBOLS: [&str; 30] = [
    "US$", "NZ$", "HK$", "A$", "C$", "R$", "S$", "$", "€", "£", "¥", "₹", "₩", "₫", "₺", "₽", "₴", "₪", "₱", "฿", "₦", "₵", "₡", "Rs", "zł", "Kč", "kr", "Ft", "lei", "R",
];

pub struct Amount {
    pub negative: bool,
    pub millionths: i128,
    /// Used by the amount, without zeros at the end.
    pub decimals: u32,
    pub currency_decimals: u32,
    /// The currency as typed, with its space.
    pub prefix: String,
    pub suffix: String,
}

struct Number {
    millionths: i128,
    /// Without zeros at the end.
    decimals: u32,
    /// Decimals were written, even if they are all zero: 198.00.
    has_fraction: bool,
}

/// In millionths of a percent.
pub struct Rate {
    pub total: i128,
    pub parts: Vec<i128>,
}

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

fn check_length(field: &str, s: &str) -> Result<(), String> {
    match s.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field} is too long. Enter one {field}, at most {MAX_CHARS} characters.")),
        None => Ok(()),
    }
}

/// Decimals of a currency symbol or code, None if it is not one.
fn currency(s: &str) -> Option<u32> {
    let upper = s.to_ascii_uppercase();
    let listed = |list: &str| s.len() == 3 && list.split(' ').any(|code| code == upper);
    match s {
        "¥" | "₩" | "₫" => Some(0),
        _ if SYMBOLS.contains(&s) || listed(TWO_DECIMALS) => Some(2),
        _ if listed(NO_DECIMALS) => Some(0),
        _ if listed(THREE_DECIMALS) => Some(3),
        _ => None,
    }
}

fn strip_minus(s: &str) -> Option<&str> {
    s.strip_prefix(['-', '\u{2212}']).map(str::trim_start)
}

/// `is_number`: the caller sent a number and not text, so a point is a decimal point.
pub fn amount(input: &str, is_number: bool, notes: &mut Vec<String>) -> Result<Amount, String> {
    if !is_number {
        check_length("amount", input)?;
    }
    let text = input.trim();
    if text.is_empty() {
        return Err("amount is missing. Enter a price such as 100 or 49.99.".into());
    }
    let shown = shorten(text);
    if text.contains('%') {
        return Err(format!("The amount \"{shown}\" has a % sign. Enter the price as amount and the percentage as rate."));
    }
    if text.starts_with('(') && text.ends_with(')') {
        return Err(format!("\"{shown}\" could be a negative amount or just an amount in brackets. Write a minus sign for a negative amount, and no brackets."));
    }
    let invalid = || format!("\"{shown}\" is not an amount. Enter one number, such as 49.99, $1,234.50 or 100 EUR.");

    // Not a decimal point: Rs.500 is 500 rupees.
    let rupees = text.strip_prefix("Rs.").map(|rest| format!("Rs{rest}"));
    let text = rupees.as_deref().unwrap_or(text);
    let in_number = |c: char| c.is_ascii_digit() || c == '.' || c == ',';
    let first = text.find(in_number).ok_or_else(invalid)?;
    let last = text.rfind(|c: char| c.is_ascii_digit()).ok_or_else(invalid)?;
    if last < first {
        return Err(invalid());
    }
    // The last digit is one byte long.
    let (before, number, after) = (&text[..first], &text[first..=last], &text[last + 1..]);
    // One sign: -$5, $-5, - 5 or +5.
    let is_sign = |c: char| matches!(c, '+' | '-' | '\u{2212}');
    let (mut sign, mut before) = match before.chars().next().filter(|c| is_sign(*c)) {
        Some(c) => (Some(c), before[c.len_utf8()..].trim_start()),
        None => (None, before),
    };
    if let Some(c) = before.chars().next_back().filter(|c| is_sign(*c)) {
        if sign.is_some() {
            return Err(invalid());
        }
        (sign, before) = (Some(c), &before[..before.len() - c.len_utf8()]);
    }
    let negative = sign.is_some_and(|c| c != '+');
    let (left, right) = (before.trim(), after.trim());
    let unit = match (left, right) {
        ("", "") => "",
        (unit, "") | ("", unit) => unit,
        _ => return Err(invalid()),
    };
    let known = if unit.is_empty() { Some(2) } else { currency(unit) };
    let Some(mut currency_decimals) = known else {
        if !unit.contains(char::is_alphabetic) {
            return Err(invalid());
        }
        return Err(format!(
            "\"{}\" in the amount is not a currency sign or code that this tool knows. Enter only the number, or a currency such as $ or EUR.",
            shorten(unit)
        ));
    };
    let parsed = match number.split_once('.') {
        Some((whole, fraction)) if is_number => units(whole, fraction),
        _ => number_with_groups(number, unit.is_empty(), currency_decimals, notes),
    };
    let Number { millionths, decimals, has_fraction } = parsed.map_err(|e| e.unwrap_or_else(invalid))?;
    if unit == "¥" {
        // Yen have no decimals, yuan have 2.
        if has_fraction {
            currency_decimals = 2;
            notes.push("¥ was read as yuan, because the amount has decimals. For yen write JPY.".into());
        } else {
            notes.push("¥ was read as yen, which has no decimals. For yuan write CNY.".into());
        }
    }
    let unit = if unit.len() == 3 && currency(&unit.to_ascii_uppercase()).is_some() { unit.to_ascii_uppercase() } else { unit.to_string() };
    let gap = if before.ends_with(char::is_whitespace) || after.starts_with(char::is_whitespace) || (unit.len() == 3 && unit.chars().all(|c| c.is_ascii_uppercase())) { " " } else { "" };
    let (prefix, suffix) = match (left, right) {
        ("", "") => (String::new(), String::new()),
        (_, "") => (format!("{unit}{gap}"), String::new()),
        _ => (String::new(), format!("{gap}{unit}")),
    };
    Ok(Amount { negative, millionths, decimals, currency_decimals, prefix, suffix })
}

/// Millionths and decimals of "1,234.50", "1.234,50", "1 234,50", "1'234.50" or
/// "1,23,456". Err(None) stands for text that is not a number.
fn number_with_groups(text: &str, bare: bool, currency_decimals: u32, notes: &mut Vec<String>) -> Result<Number, Option<String>> {
    let mut groups = vec![String::new()];
    let mut seps = Vec::new();
    for c in text.chars() {
        match c {
            '0'..='9' => groups.last_mut().unwrap().push(c),
            '.' | ',' | ' ' => seps.push(c),
            // No-break and thin spaces only ever separate thousands.
            '\u{a0}' | '\u{202f}' | '\u{2009}' => seps.push('\u{a0}'),
            '\'' | '\u{2019}' => seps.push('\''),
            _ => return Err(None),
        }
        if seps.len() == groups.len() {
            groups.push(String::new());
        }
    }
    let decimal_mark = |c: char| c == '.' || c == ',';
    let Some(&last_sep) = seps.last() else {
        return units(&groups[0], "");
    };
    let count = |c: char| seps.iter().filter(|s| **s == c).count();
    let only = count(last_sep) == seps.len();

    if only && seps.len() == 1 && decimal_mark(last_sep) {
        let (whole, rest) = (&groups[0], &groups[1]);
        let could_be_thousands = rest.len() == 3 && (1..=3).contains(&whole.len()) && !whole.starts_with('0');
        // 1.500 KWD is an ordinary price.
        let point_is_decimal = last_sep == '.' && currency_decimals == 3;
        if !could_be_thousands || point_is_decimal {
            return units(whole, rest);
        }
        if last_sep == ',' && currency_decimals != 3 {
            notes.push(format!("{text} was read as {whole}{rest}, with a thousands comma. If you mean {whole}.{rest}, write {whole}.{rest}0."));
            return units(&format!("{whole}{rest}"), "");
        }
        return Err(Some(format!("The amount {text} could be {whole}{rest} or {whole}.{rest}. Write {whole}{rest} for the first, or {whole}.{rest}0 for the second.")));
    }

    // With two kinds of separator, the last one is the decimal mark: 1.234,50.
    let (grouped, fraction) = if only { (&groups[..], "") } else { (&groups[..groups.len() - 1], groups[groups.len() - 1].as_str()) };
    let group_sep = seps[0];
    let same = seps[..grouped.len() - 1].iter().all(|s| *s == group_sep);
    if !only && (!decimal_mark(last_sep) || count(last_sep) > 1 || fraction.is_empty()) || !same || !well_grouped(grouped, group_sep == ',') {
        return Err(if seps.contains(&' ') || seps.contains(&',') {
            Some(format!("\"{}\" is not one number. Enter one amount at a time, with separators only between groups of three digits, as in 1,234.50.", shorten(text)))
        } else {
            None
        });
    }
    let whole = grouped.concat();
    if group_sep == ' ' {
        // A currency or decimals at the end show that it is one number.
        if bare && only {
            return Err(Some(format!("\"{text}\" could be the number {whole} or {} amounts. Write {whole} for one number, or enter one amount at a time.", grouped.len())));
        }
        notes.push(format!("\"{text}\" was read as one number, {whole}{}{fraction}.", if fraction.is_empty() { "" } else { "." }));
    }
    units(&whole, fraction)
}

/// 1,234,567 or, for commas, the Indian 12,34,567.
fn well_grouped(groups: &[String], commas: bool) -> bool {
    let (Some(first), Some(last)) = (groups.first(), groups.last()) else { return false };
    let middle = &groups[1..groups.len() - 1];
    let start = |max: usize| (1..=max).contains(&first.len()) && !first.starts_with('0') && last.len() == 3;
    start(3) && middle.iter().all(|g| g.len() == 3) || commas && !middle.is_empty() && start(2) && middle.iter().all(|g| g.len() == 2)
}

fn units(whole: &str, fraction: &str) -> Result<Number, Option<String>> {
    if whole.is_empty() && fraction.is_empty() {
        return Err(None);
    }
    let has_fraction = !fraction.is_empty();
    let whole = whole.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    if whole.len() > MAX_INT_DIGITS {
        return Err(Some(format!("That number is too large. At most {MAX_INT_DIGITS} digits before the decimal point are possible.")));
    }
    let decimals = fraction.len() as u32;
    if fraction.len() > MAX_DECIMALS as usize {
        return Err(Some(format!("That number has {}. At most {MAX_DECIMALS} are possible, so round it first.", decimals_text(decimals))));
    }
    let digits = format!("{whole}{fraction}");
    let value: i128 = if digits.is_empty() { 0 } else { digits.parse().map_err(|_| None)? };
    Ok(Number { millionths: value * pow10(MAX_DECIMALS - decimals), decimals, has_fraction })
}

pub fn rate(input: &str, notes: &mut Vec<String>) -> Result<Rate, String> {
    check_length("rate", input)?;
    let text = input.trim();
    if text.is_empty() {
        return Err("rate is missing. Enter the tax rate in percent, such as 20 or 8.875. No rate is assumed.".into());
    }
    // A plus at the start is a sign: +20.
    let typed: Vec<&str> = text.strip_prefix('+').unwrap_or(text).split('+').map(str::trim).collect();
    let mut parts = Vec::new();
    for part in &typed {
        parts.push(one_rate(part, notes)?);
    }
    if parts.len() > MAX_PARTS {
        return Err(format!("rate has too many parts. At most {MAX_PARTS} rates can be added up."));
    }
    let total: i128 = parts.iter().sum();
    let one = pow10(MAX_DECIMALS);
    if total > MAX_RATE * one {
        let subject = if parts.len() > 1 { "The rates add up to" } else { "The rate is" };
        return Err(format!("{subject} {}%, but at most {MAX_RATE}% is possible. Enter it in percent, such as 8.25 for 8.25%.", trimmed(total)));
    }
    if !text.contains('%') {
        if total > 0 && parts.iter().all(|p| *p < one) {
            let join = |f: &dyn Fn(usize) -> String| (0..parts.len()).map(f).collect::<Vec<_>>().join(" + ");
            let as_typed = join(&|i| typed[i].to_string());
            let small = join(&|i| format!("{}%", typed[i]));
            let large = join(&|i| format!("{}%", trimmed(parts[i] * 100)));
            let subject = if parts.len() > 1 { "rates" } else { "rate" };
            return Err(format!("The {subject} {as_typed} could mean {small} or {large}. Write {small} for the first, or {} for the second.", large.replace('%', "")));
        }
        if parts.len() == 1 && total > one && total < 2 * one {
            notes.push(format!("The rate was read as {}%. If {} is the factor for price with tax, the rate is {}.", trimmed(total), trimmed(total), trimmed((total - one) * 100)));
        }
    }
    Ok(Rate { total, parts })
}

fn one_rate(part: &str, notes: &mut Vec<String>) -> Result<i128, String> {
    if strip_minus(part).is_some() {
        return Err("rate cannot be negative. To take tax out of a price, use mode remove with a positive rate.".into());
    }
    let number = part.strip_suffix('%').unwrap_or(part).trim_end();
    let invalid = || {
        let hint = if part.contains('/') { " For a fraction, write the decimal: 7.25 for 7 1/4. A VAT fraction such as 1/6 is not a rate; 1/6 belongs to 20%." } else { "" };
        format!("The rate \"{}\" is not a percentage. Enter a number such as 20 or 8.875, or several to add up, such as 5 + 9.975.{hint}", shorten(part))
    };
    let mut pieces = number.split(['.', ',']);
    let (whole, fraction) = (pieces.next().unwrap_or(""), pieces.next().unwrap_or(""));
    let has_mark = number.contains(['.', ',']);
    let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    if pieces.next().is_some() || !digits(whole) || !digits(fraction) || (has_mark && fraction.is_empty()) {
        return Err(invalid());
    }
    let value = units(whole, fraction).map_err(|e| e.map_or_else(invalid, |e| format!("rate: {e}")))?.millionths;
    if number.contains(',') && fraction.len() == 3 {
        notes.push(format!("The comma in the rate {number} was read as a decimal mark: {}%.", trimmed(value)));
    }
    Ok(value)
}
