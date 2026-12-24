//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.
use crate::{DistanceUnit, EfficiencyUnit, PriceUnit};

/// Per field.
pub const MAX_CHARS: usize = 100;

/// Prices per litre in these are far above 100, so 1,599 has a thousands comma. No cents.
const LOW_VALUE: &str = "BIF CLP COP DJF GNF HUF IDR IRR ISK JPY KHR KMF KRW LAK LBP MGA MMK PYG RWF TZS UGX UZS VND VUV XAF XOF XPF";
/// The same, but shown with cents.
const LOW_VALUE_CENTS: &str = "AOA ARS CDF IQD MNT MWK NGN SDG SOS SSP SYP YER";
/// A litre costs less than 20 in these, so 1,599 has a decimal comma.
const HIGH_VALUE: &str = "AED AUD AWG AZN BAM BBD BGN BMD BND BRL BSD BYN BZD CAD CHF CNY EUR FJD GBP GEL HKD ILS KYD MYR NZD PAB PEN PLN QAR RON SAR SGD TOP USD XCD";
const THREE_DECIMALS: &str = "BHD JOD KWD LYD OMR TND";
const OTHERS: &str = "AFN ALL AMD ANG BDT BOB BTN BWP CRC CUP CVE CZK DKK DOP DZD EGP ERN ETB FKP GHS GIP GMD GTQ GYD HNL HTG INR JMD KES KGS KZT LKR LRD LSL MAD MDL MKD MOP MRU MUR MVR MXN MZN NAD NIO NOK NPR PGK PHP PKR RSD RUB SBD SCR SEK SHP SLE SRD STN SVC SZL THB TJS TMT TRY TTD TWD UAH UYU VES WST ZAR ZMW";

/// Sign, the currency it stands for (empty if there are several), written after the amount.
const SIGNS: [(&str, &str, bool); 34] = [
    ("US$", "USD", false), ("CA$", "CAD", false), ("AU$", "AUD", false), ("NZ$", "NZD", false), ("HK$", "HKD", false),
    ("A$", "AUD", false), ("C$", "CAD", false), ("R$", "BRL", false), ("S$", "SGD", false), ("$", "", false),
    ("€", "EUR", false), ("£", "GBP", false), ("¥", "", false), ("₹", "INR", false), ("₩", "KRW", false),
    ("₫", "VND", true), ("₺", "TRY", false), ("₽", "RUB", true), ("₴", "UAH", true), ("₪", "ILS", false),
    ("₱", "PHP", false), ("฿", "THB", false), ("₦", "NGN", false), ("₵", "GHS", false), ("₡", "CRC", false),
    ("₸", "KZT", true), ("zł", "PLN", true), ("Kč", "CZK", true), ("kr", "", true), ("Ft", "HUF", true),
    ("lei", "RON", true), ("Rs.", "", false), ("Rs", "", false), ("R", "ZAR", false),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Level {
    Low,
    High,
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Currency {
    /// A sign, or a code in capitals.
    pub unit: String,
    pub decimals: usize,
    pub after: bool,
}

pub struct Price {
    pub value: f64,
    pub currency: Option<Currency>,
    pub unit: PriceUnit,
}

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

fn currency(text: &str) -> Option<(Currency, Level)> {
    let (unit, code, after) = match SIGNS.iter().find(|(sign, _, _)| *sign == text) {
        Some((sign, code, after)) => (sign.to_string(), code.to_string(), *after),
        None => (text.to_ascii_uppercase(), text.to_ascii_uppercase(), false),
    };
    let listed = |list: &str| code.len() == 3 && list.split(' ').any(|c| c == code);
    let (decimals, level) = match () {
        _ if code.is_empty() => (2, Level::Unknown),
        _ if listed(LOW_VALUE) => (0, Level::Low),
        _ if listed(LOW_VALUE_CENTS) => (2, Level::Low),
        _ if listed(HIGH_VALUE) => (2, Level::High),
        _ if listed(THREE_DECIMALS) => (3, Level::High),
        _ if listed(OTHERS) => (2, Level::Unknown),
        _ => return None,
    };
    Some((Currency { unit, decimals, after }, level))
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2014}')
}

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}')
}

pub fn cleaned<'a>(field: &str, text: &'a str) -> Result<&'a str, String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible.")),
        None => Ok(text.trim()),
    }
}

/// Text before the number, the number as typed, and the text after it.
fn split(text: &str) -> Option<(&str, &str, &str)> {
    let first = text.find(|c: char| c.is_ascii_digit())?;
    // ".5" and ",5" start at the mark, "Rs.500" does not.
    let start = match text[..first].chars().next_back() {
        Some(c @ ('.' | ',')) if !text[..first].ends_with("Rs.") => first - c.len_utf8(),
        _ => first,
    };
    let (before, rest) = text.split_at(start);
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '\'' | '\u{2019}') || is_space(c))).unwrap_or(rest.len());
    let number = rest[..end].trim_end();
    Some((before.trim(), number, rest[number.len()..].trim()))
}

/// How to read one comma or point with three digits after it, as in 1,500.
#[derive(Clone, Copy, PartialEq)]
enum Three {
    /// A comma or space separates thousands; a point is refused.
    Thousands,
    Decimals,
    /// A price without a currency that settles it.
    Price,
}

fn number(field: &str, typed: &str, three: Three, notes: &mut Vec<String>) -> Result<f64, String> {
    let bad = || format!("{field}: \"{}\" is not one number. Write it without separators, such as 1234.5.", shorten(typed));
    let mut groups = vec![String::new()];
    let mut marks = Vec::new();
    for c in typed.chars() {
        if c.is_ascii_digit() {
            groups.last_mut().unwrap().push(c);
        } else {
            marks.push(match c {
                '.' | ',' => c,
                '\'' | '\u{2019}' => '\'',
                _ => ' ',
            });
            groups.push(String::new());
        }
    }
    let value = |whole: &str, fraction: &str| format!("0{whole}.{fraction}0").parse::<f64>().map_err(|_| bad());
    let Some(&last) = marks.last() else { return value(&groups[0], "") };
    let last_group = groups[groups.len() - 1].clone();
    let is_point = matches!(last, '.' | ',');
    if marks.len() == 1 && is_point {
        let whole = groups[0].as_str();
        if last_group.is_empty() {
            return Err(bad());
        }
        let shown = format!("{}.{last_group}", if whole.is_empty() { "0" } else { whole });
        if last_group.len() == 3 && (1..=3).contains(&whole.len()) && !whole.starts_with('0') {
            let refuse = || Err(format!("{field}: {typed} could be {whole}{last_group} or {shown}. Write {whole}{last_group} for the first, or {shown}0 for the second."));
            match (three, last) {
                (Three::Thousands, ',') => {
                    notes.push(format!("{field}: {typed} was read as {whole}{last_group}, with a thousands comma. If you mean {shown}, write {shown}0."));
                    return value(&format!("{whole}{last_group}"), "");
                }
                (Three::Thousands, _) | (Three::Price, ',') => return refuse(),
                // Pump prices such as 3.599 are common; 25.000 is more likely 25 thousand.
                (Three::Price, _) if whole.len() > 1 => return refuse(),
                _ => {}
            }
        }
        if last == ',' {
            notes.push(format!("{field}: {typed} was read as {shown}, with a decimal comma."));
        }
        return value(whole, &last_group);
    }
    // With two kinds of separator, the last one is the decimal mark: 1.234,50.
    let has_fraction = is_point && marks[..marks.len() - 1].iter().all(|m| *m != last);
    let grouped = if has_fraction { &groups[..groups.len() - 1] } else { &groups[..] };
    let group_marks = if has_fraction { &marks[..marks.len() - 1] } else { &marks[..] };
    let one_kind = group_marks.iter().all(|m| *m == group_marks[0]);
    let first = &grouped[0];
    let threes = grouped[1..].iter().all(|g| g.len() == 3);
    // 1,23,456 is the Indian way to write 123456.
    let indian = group_marks[0] == ',' && grouped.len() > 2 && first.len() < 3 && grouped[grouped.len() - 1].len() == 3 && grouped[1..grouped.len() - 1].iter().all(|g| g.len() == 2);
    if !one_kind || first.is_empty() || first.len() > 3 || first.starts_with('0') || !(threes || indian) || has_fraction && last_group.is_empty() {
        return Err(bad());
    }
    // A single space can also stand between two numbers.
    if group_marks[0] == ' ' {
        if three != Three::Thousands {
            return Err(bad());
        }
        notes.push(format!("{field}: {typed} was read as one number, {}{}.", grouped.concat(), if has_fraction { format!(".{last_group}") } else { String::new() }));
    }
    value(&grouped.concat(), if has_fraction { &last_group } else { "" })
}

/// Lower case, without spaces, brackets and points, and with short unit names.
fn simplify(unit: &str) -> String {
    let mut s: String = unit.to_lowercase().chars().filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')' | '.')).collect();
    for (long, short) in [
        ("kilometres", "km"), ("kilometers", "km"), ("kilometre", "km"), ("kilometer", "km"), ("kms", "km"),
        ("litres", "l"), ("liters", "l"), ("litre", "l"), ("liter", "l"), ("ltr", "l"),
        ("miles", "mi"), ("mile", "mi"), ("gallons", "gal"), ("gallon", "gal"), ("imperial", "uk"), ("imp", "uk"),
        ("kilowatt-hours", "kwh"), ("kilowatt-hour", "kwh"), ("kilowatthours", "kwh"), ("kilowatthour", "kwh"),
        ("per", "/"),
    ] {
        s = s.replace(long, short);
    }
    s
}

/// A choice from a list; None if it is empty.
pub fn choice<T: Copy>(field: &str, text: &str, all: &[(&str, T)]) -> Result<Option<T>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    match all.iter().find(|(name, _)| *name == text) {
        Some((_, unit)) => Ok(Some(*unit)),
        None => {
            let names: Vec<&str> = all.iter().map(|(name, _)| *name).collect();
            Err(format!("{field}: \"{}\" is not possible. Use one of: {}.", shorten(text), names.join(", ")))
        }
    }
}

/// The typed unit wins over the list, because it was written for this number.
fn settle<T: Copy + PartialEq>(field: &str, typed: Option<T>, chosen: Option<T>, name: fn(T) -> &'static str, notes: &mut Vec<String>) -> Option<T> {
    if let (Some(t), Some(c)) = (typed, chosen) {
        if t != c {
            notes.push(format!("{field}: used {}, as written with the number, instead of {field}_unit {}.", name(t), name(c)));
        }
    }
    typed.or(chosen)
}

/// The number and its unit, for distance and efficiency.
fn parts<'a>(field: &str, text: &'a str, example: &str) -> Result<(&'a str, &'a str), String> {
    let text = cleaned(field, text)?;
    let shown = shorten(text);
    if text.is_empty() {
        return Err(format!("{field} is missing. Enter a number with its unit, such as {example}."));
    }
    let (before, typed, after) = split(text).ok_or_else(|| format!("{field}: \"{shown}\" has no number. Enter one such as {example}."))?;
    if before.ends_with(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter a number above 0."));
    }
    if !matches!(before, "" | "+") {
        return Err(format!("{field}: \"{shown}\" could not be read. Start with the number, such as {example}."));
    }
    if after.starts_with(|c| is_minus(c) || matches!(c, '+' | '*' | '×' | '~')) || after.starts_with("to ") || after.starts_with("or ") {
        return Err(format!("{field}: \"{shown}\" is a range or a calculation. Enter one number, such as {example}."));
    }
    if after.strip_prefix('/').is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit())) {
        return Err(format!("{field}: \"{shown}\" has two numbers. Enter one; for city and highway use the combined figure."));
    }
    Ok((typed, after))
}

fn within(field: &str, value: f64, min: f64, max: f64, unit: &str) -> Result<f64, String> {
    if value == 0.0 {
        return Err(format!("{field} is 0. Enter a number above 0."));
    }
    if !(min..=max).contains(&value) {
        return Err(format!("{field} must be from {min} to {max} {unit}."));
    }
    Ok(value)
}

pub fn distance(text: &str, chosen: Option<DistanceUnit>, notes: &mut Vec<String>) -> Result<(f64, DistanceUnit), String> {
    let field = "distance";
    let (typed, after) = parts(field, text, "300 miles or 480 km")?;
    let unit = match simplify(after).as_str() {
        "" => None,
        "km" => Some(DistanceUnit::Km),
        "mi" => Some(DistanceUnit::Mi),
        "m" => return Err(format!("{field}: \"{}\" could be miles or metres. Write mi or km.", shorten(text.trim()))),
        _ => return Err(format!("{field}: \"{}\" is not a unit this field knows. Use km or miles.", shorten(after))),
    };
    let value = number(field, typed, Three::Thousands, notes)?;
    let unit = settle(field, unit, chosen, DistanceUnit::short, notes)
        .ok_or_else(|| format!("{field}: {typed} could be miles or kilometres. Write {typed} mi or {typed} km, or set distance_unit."))?;
    Ok((within(field, value, crate::MIN_DISTANCE, crate::MAX_DISTANCE, unit.short())?, unit))
}

pub fn efficiency(text: &str, chosen: Option<EfficiencyUnit>, notes: &mut Vec<String>) -> Result<(f64, EfficiencyUnit), String> {
    use EfficiencyUnit::*;
    let field = "efficiency";
    let (typed, after) = parts(field, text, "30 mpg (US) or 7.5 L/100 km")?;
    let unit = match simplify(after).as_str() {
        "" => None,
        "mpgus" | "usmpg" | "mi/galus" | "mi/usgal" => Some(MpgUs),
        "mpguk" | "ukmpg" | "mi/galuk" | "mi/ukgal" => Some(MpgUk),
        "mpg" | "mi/gal" => match chosen {
            Some(MpgUs | MpgUk) => chosen,
            _ => return Err(format!("{field}: \"{}\" could be US or UK miles per gallon, and a UK gallon is 20% larger. Write {typed} mpg (US) or {typed} mpg (UK), or set efficiency_unit to mpg_us or mpg_uk.", shorten(text.trim()))),
        },
        "l/100km" | "l/100" => Some(LPer100Km),
        "km/l" | "kmpl" | "kpl" => Some(KmPerL),
        "galus/100mi" | "usgal/100mi" => Some(GalUsPer100Mi),
        "gal/100mi" if chosen == Some(GalUsPer100Mi) => chosen,
        "gal/100mi" => return Err(format!("{field}: this could be US or UK gallons. For US gallons write {typed} US gal/100 mi; for UK gallons enter mpg (UK) instead.")),
        "kwh/100km" => Some(KwhPer100Km),
        "kwh/100mi" => Some(KwhPer100Mi),
        "wh/km" => Some(WhPerKm),
        "wh/mi" => Some(WhPerMi),
        "km/kwh" => Some(KmPerKwh),
        "mi/kwh" => Some(MiPerKwh),
        "mpge" | "mpg-e" => Some(Mpge),
        _ => return Err(format!("{field}: \"{}\" is not a unit this field knows. Use mpg (US), mpg (UK), L/100 km, km/L, kWh/100 km, kWh/100 mi, Wh/km, Wh/mi, km/kWh, mi/kWh, MPGe or US gal/100 mi.", shorten(after))),
    };
    let unit = settle(field, unit, chosen, EfficiencyUnit::short, notes)
        .ok_or_else(|| format!("{field}: {typed} has no unit. Write {typed} mpg (US), {typed} mpg (UK) or {typed} L/100 km, or set efficiency_unit."))?;
    // Only watt-hours go above 1000, so elsewhere 7,125 cannot be 7125.
    let watt_hours = matches!(unit, WhPerKm | WhPerMi);
    let value = number(field, typed, if watt_hours { Three::Thousands } else { Three::Decimals }, notes)?;
    let (min, max) = if watt_hours { crate::WH_RANGE } else { crate::EFFICIENCY_RANGE };
    Ok((within(field, value, min, max, unit.short())?, unit))
}

/// None if the field is empty: then only the fuel is calculated.
pub fn price(text: &str, chosen: Option<PriceUnit>, efficiency: EfficiencyUnit, notes: &mut Vec<String>) -> Result<Option<Price>, String> {
    let field = "price";
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let invalid = || format!("{field}: \"{shown}\" could not be read. Enter the price of one unit of fuel, such as 3.50, $3.50/US gal, €1.65 per litre or 28p/kWh.");
    let (before, typed, after) = split(text).ok_or_else(invalid)?;
    if before.contains(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter 0 or more."));
    }
    let before = before.strip_prefix('+').unwrap_or(before).trim();
    if after.starts_with(is_minus) || after.starts_with("to ") {
        return Err(format!("{field}: \"{shown}\" is a range. Enter one price, such as 3.50."));
    }

    let per = after.char_indices().find_map(|(i, c)| {
        let rest = &after[i..];
        let starts_word = i == 0 || after[..i].ends_with(char::is_whitespace);
        if c == '/' {
            Some((i, i + 1))
        } else {
            (starts_word && rest.get(..4).is_some_and(|w| w.eq_ignore_ascii_case("per "))).then_some((i, i + 4))
        }
    });
    let (money, unit) = match per {
        Some((end, start)) => (after[..end].trim(), Some(after[start..].trim())),
        None => (after, None),
    };
    let unit = match unit.map(simplify).as_deref() {
        None => None,
        Some("l") => Some(PriceUnit::Litre),
        Some("usgal" | "galus") => Some(PriceUnit::UsGallon),
        Some("ukgal" | "galuk") => Some(PriceUnit::UkGallon),
        Some("kwh") => Some(PriceUnit::Kwh),
        Some("gal") => match (chosen, efficiency) {
            (Some(PriceUnit::UsGallon | PriceUnit::UkGallon), _) => chosen,
            (_, EfficiencyUnit::MpgUs | EfficiencyUnit::GalUsPer100Mi) => {
                notes.push("price: the gallon was read as a US gallon, as in the efficiency.".into());
                Some(PriceUnit::UsGallon)
            }
            (_, EfficiencyUnit::MpgUk) => {
                notes.push("price: the gallon was read as a UK gallon, as in the efficiency.".into());
                Some(PriceUnit::UkGallon)
            }
            _ => return Err(format!("{field}: \"{shown}\" could be per US or UK gallon, and a UK gallon is 20% larger. Write US gal or UK gal, or set price_unit to us_gallon or uk_gallon.")),
        },
        Some(_) => return Err(format!("{field}: \"{shown}\" has a unit this field does not know. Use the price per litre, US gallon, UK gallon or kWh.")),
    };
    let unit = settle(field, unit, chosen, PriceUnit::short, notes)
        .ok_or_else(|| format!("{field}: {shown} has no unit. Write it as {shown} per litre, per US gallon, per UK gallon or per kWh, or set price_unit."))?;

    let pence = matches!(money, "p" | "pence" | "penny");
    let cents = matches!(money.to_lowercase().as_str(), "¢" | "c" | "ct" | "cts" | "cent" | "cents");
    let unknown = |s: &str| format!("{field}: \"{}\" is not a currency or unit this field knows. Enter only the number, or use a sign or code such as $ or EUR.", shorten(s));
    let found = match (before, money) {
        ("", "") => None,
        ("", _) if pence => currency("£"),
        ("", _) if cents => None,
        ("$", code) if code.len() == 3 => Some(currency(code).ok_or_else(|| unknown(code))?),
        ("", s) | (s, "") => Some(currency(s).ok_or_else(|| unknown(s))?),
        _ => return Err(invalid()),
    };
    let level = found.as_ref().map(|(_, level)| *level);
    let three = match level {
        _ if pence || cents => Three::Decimals,
        Some(Level::Low) => Three::Thousands,
        Some(Level::High) => Three::Decimals,
        _ => Three::Price,
    };
    let mut value = number(field, typed, three, notes)?;
    let mut currency = found.map(|(c, _)| c);
    let kwh = unit == PriceUnit::Kwh;
    let high = value >= if kwh { 5.0 } else { 50.0 };
    if pence || cents {
        value /= 100.0;
        notes.push(if pence { format!("price: {shown} was read as £{}.", plain(value)) } else { format!("price: {shown} was read as {} of the main unit (100 cents).", plain(value)) });
    } else if high && currency.is_none() {
        return Err(format!("{field}: {typed} per {} could be pence or cents, or a price in a currency such as yen or rupees. Write {typed}p or {typed} ct, or add the currency, such as JPY {typed}.", unit.long()));
    } else if high && currency.as_ref().is_some_and(|c| matches!(c.unit.as_str(), "$" | "€" | "£" | "USD" | "EUR" | "GBP" | "US$")) {
        notes.push(format!("price: {shown} per {} is unusually high. If you mean cents or pence, write {typed} ct or {typed}p.", unit.long()));
    }
    if let Some(c) = currency.as_mut().filter(|c| c.unit == "¥") {
        // Yen have no decimals, yuan do. A litre is about 170 yen or 8 yuan.
        c.decimals = if high { 0 } else { 2 };
    }
    if value > crate::MAX_PRICE {
        return Err(format!("{field} must be from 0 to {}.", crate::MAX_PRICE));
    }
    Ok(Some(Price { value, currency, unit }))
}

/// Up to 6 decimals, without zeros at the end.
pub fn plain(v: f64) -> String {
    let s = format!("{v:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// A whole number from 1. Empty means 1.
pub fn count(field: &str, text: &str, max: u32) -> Result<u32, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(1);
    }
    let whole = match text.split_once('.') {
        Some((w, f)) if !f.is_empty() && f.bytes().all(|b| b == b'0') => w,
        _ => text,
    };
    let digits = !whole.is_empty() && whole.bytes().all(|b| b.is_ascii_digit());
    match whole.parse::<u32>() {
        Ok(n) if digits && (1..=max).contains(&n) => Ok(n),
        _ => Err(format!("{field} must be a whole number from 1 to {max}, not \"{}\".", shorten(text))),
    }
}
