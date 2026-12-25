//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.
use crate::{ConsumptionUnit, KM_PER_MI};

/// Per field.
pub const MAX_CHARS: usize = 100;

/// Shown without decimals.
const NO_DECIMALS: &str = "BIF CLP COP DJF GNF HUF IDR IRR ISK JPY KHR KMF KRW LAK LBP MGA MMK PYG RWF TZS UGX UZS VND VUV XAF XOF XPF";
/// A kWh costs less than 5 in these, so 1,599 has a decimal comma.
const HIGH_VALUE: &str = "AED AUD AWG AZN BAM BBD BGN BMD BND BRL BSD BYN BZD CAD CHF CNY EUR FJD GBP GEL HKD ILS KYD MYR NZD PAB PEN PLN QAR RON SAR SGD TOP USD XCD";
const THREE_DECIMALS: &str = "BHD JOD KWD LYD OMR TND";
const OTHERS: &str = "AFN ALL AMD ANG BDT BOB BTN BWP CRC CUP CVE CZK DKK DOP DZD EGP ERN ETB FKP GHS GIP GMD GTQ GYD HNL HTG INR JMD KES KGS KZT LKR LRD LSL MAD MDL MKD MOP MRU MUR MVR MXN MZN NAD NIO NOK NPR PGK PHP PKR RSD RUB SBD SCR SEK SHP SLE SRD STN SVC SZL THB TJS TMT TRY TTD TWD UAH UYU VES WST ZAR ZMW AOA ARS CDF IQD MNT MWK NGN SDG SOS SSP SYP YER";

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

#[derive(Clone, Debug, PartialEq)]
pub struct Currency {
    /// A sign, or a code in capitals.
    pub unit: String,
    /// Empty for a sign that several currencies share.
    code: String,
    pub decimals: usize,
    pub after: bool,
}

impl Currency {
    /// $ and USD can be the same money, $ and EUR cannot.
    fn fits(&self, other: &Currency) -> bool {
        let shared = |sign: &Currency, c: &Currency| {
            let codes = match sign.unit.as_str() {
                "$" => "USD CAD AUD NZD SGD HKD TWD MXN ARS CLP COP UYU DOP JMD TTD BBD BSD BZD BMD BND FJD GYD KYD LRD NAD SBD SRD XCD CVE NIO",
                "¥" => "JPY CNY",
                "kr" => "SEK NOK DKK ISK",
                "Rs" | "Rs." => "INR PKR LKR NPR MUR SCR",
                _ => "",
            };
            !c.code.is_empty() && codes.split(' ').any(|code| code == c.code)
        };
        self.unit == other.unit || (!self.code.is_empty() && self.code == other.code) || shared(self, other) || shared(other, self)
    }
}

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

fn currency(text: &str) -> Option<Currency> {
    let (unit, code, after) = match SIGNS.iter().find(|(sign, _, _)| *sign == text) {
        Some((sign, code, after)) => (sign.to_string(), code.to_string(), *after),
        None => (text.to_ascii_uppercase(), text.to_ascii_uppercase(), false),
    };
    let listed = |list: &str| code.len() == 3 && list.split(' ').any(|c| c == code);
    let decimals = match () {
        _ if code.is_empty() || listed(HIGH_VALUE) || listed(OTHERS) => 2,
        _ if listed(NO_DECIMALS) => 0,
        _ if listed(THREE_DECIMALS) => 3,
        _ => return None,
    };
    Some(Currency { unit, code, decimals, after })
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
    /// The reading that lies in this range; if both do, it is refused.
    Within(f64, f64),
    Decimals,
    Refuse,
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
            let thousands = value(&format!("{whole}{last_group}"), "")?;
            let decimal = value(whole, &last_group)?;
            let (as_thousands, as_decimal) = match three {
                Three::Within(min, max) => ((min..=max).contains(&thousands), (min..=max).contains(&decimal)),
                Three::Decimals => (false, true),
                Three::Refuse => (true, true),
            };
            if as_thousands && as_decimal {
                return Err(format!("{field}: {typed} could be {whole}{last_group} or {shown}. Write {whole}{last_group} for the first, or {shown}0 for the second."));
            }
            if as_thousands {
                notes.push(format!("{field}: {typed} was read as {whole}{last_group}, with a thousands separator."));
                return Ok(thousands);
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
    if !one_kind || first.is_empty() || first.len() > 3 || first.starts_with('0') || !threes || has_fraction && last_group.is_empty() {
        return Err(bad());
    }
    // A space can also stand between two numbers.
    if group_marks[0] == ' ' {
        notes.push(format!("{field}: {typed} was read as one number, {}{}.", grouped.concat(), if has_fraction { format!(".{last_group}") } else { String::new() }));
    }
    value(&grouped.concat(), if has_fraction { &last_group } else { "" })
}

/// Lower case, without spaces, brackets and points, and with short unit names.
fn simplify(unit: &str) -> String {
    let mut s: String = unit.to_lowercase().chars().filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')' | '.')).collect();
    for (long, short) in [
        ("kilometres", "km"), ("kilometers", "km"), ("kilometre", "km"), ("kilometer", "km"), ("kms", "km"),
        ("miles", "mi"), ("mile", "mi"), ("hours", "hour"), ("kilowatt-hour", "kwh"), ("kilowatthour", "kwh"), ("watt-hour", "wh"), ("watthour", "wh"),
        ("kilowatts", "kw"), ("kilowatt", "kw"), ("watts", "w"), ("watt", "w"), ("per", "/"),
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

/// The number and the text after it. None if the field is empty.
fn parts<'a>(field: &str, text: &'a str, example: &str) -> Result<Option<(&'a str, &'a str)>, String> {
    let text = cleaned(field, text)?;
    let shown = shorten(text);
    if text.is_empty() {
        return Ok(None);
    }
    let (before, typed, after) = split(text).ok_or_else(|| format!("{field}: \"{shown}\" has no number. Enter one such as {example}."))?;
    if before.ends_with(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter a number such as {example}."));
    }
    if !matches!(before, "" | "+") {
        return Err(format!("{field}: \"{shown}\" could not be read. Start with the number, such as {example}."));
    }
    let next_is_digit = |mark: char| after.strip_prefix(mark).is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit()));
    if after.starts_with(|c| is_minus(c) || matches!(c, '+' | '*' | '×' | '~')) || after.starts_with("to ") || after.starts_with("or ") || next_is_digit('/') {
        return Err(format!("{field}: \"{shown}\" is a range or a calculation. Enter one number, such as {example}."));
    }
    Ok(Some((typed, after)))
}

fn within(field: &str, value: f64, (min, max): (f64, f64), unit: &str, hint: &str) -> Result<f64, String> {
    if (min..=max).contains(&value) {
        return Ok(value);
    }
    Err(format!("{field} must be from {} to {} {unit}, not {}.{hint}", plain(min), plain(max), shorten(&plain(value))))
}

/// In kWh.
pub fn battery(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let field = "battery";
    let (typed, after) = parts(field, text, "75 kWh")?.ok_or("battery is missing. Enter the usable capacity, such as 75 kWh.")?;
    let shown = shorten(text.trim());
    let size = match simplify(after).as_str() {
        "" | "kwh" => 1.0,
        "wh" => 1000.0,
        "kw" => return Err(format!("battery: \"{shown}\" is a power. A battery is measured in kWh. Write {typed} kWh if you mean its capacity.")),
        "ah" => return Err(format!("battery: \"{shown}\" is not enough to know the energy. Multiply the amp-hours by the volts and divide by 1000 to get kWh.")),
        _ => return Err(format!("battery: \"{}\" is not a unit this field knows. Use kWh, such as 75 kWh.", shorten(after))),
    };
    let (min, max) = crate::BATTERY_RANGE;
    let value = number(field, typed, Three::Within(min * size, max * size), notes)?;
    let hint = if after.is_empty() && value > max { format!(" If you mean watt-hours, write {typed} Wh.") } else { String::new() };
    within(field, value / size, crate::BATTERY_RANGE, "kWh", &hint)
}

/// The number, and whether it had a percent sign.
fn percent(field: &str, text: &str, example: &str, notes: &mut Vec<String>) -> Result<Option<(f64, bool)>, String> {
    let Some((typed, after)) = parts(field, text, example)? else { return Ok(None) };
    let signed = match simplify(after).as_str() {
        "" => false,
        "%" | "\u{ff05}" | "/cent" | "pct" => true,
        _ => return Err(format!("{field}: \"{}\" is not a percentage. Enter one such as {example}.", shorten(text.trim()))),
    };
    Ok(Some((number(field, typed, Three::Decimals, notes)?, signed)))
}

/// A battery level in percent. None if the field is empty.
pub fn level(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let example = if field == "start" { "20%" } else { "80%" };
    let Some((value, signed)) = percent(field, text, example, notes)? else { return Ok(None) };
    // 0.8 is 80% to a spreadsheet. A start of 1 can only be 1%, because 100% is full.
    if !signed && (value > 0.0 && value < 1.0 || value == 1.0 && field == "target") {
        let typed = shorten(text.trim());
        return Err(format!("{field}: {typed} could be {typed}% or {}%. Write it with the percent sign.", plain(value * 100.0)));
    }
    within(field, value, (0.0, 100.0), "percent", "").map(Some)
}

/// In percent. None if the field is empty.
pub fn charging_efficiency(text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let field = "charging_efficiency";
    let Some((mut value, signed)) = percent(field, text, "90%", notes)? else { return Ok(None) };
    let (min, max) = crate::CHARGING_EFFICIENCY_RANGE;
    if !signed && (min..=max).contains(&(value * 100.0)) {
        notes.push(format!("{field}: {} was read as {}%.", plain(value), plain(value * 100.0)));
        value *= 100.0;
    }
    let hint = if value > 0.0 && value < min { format!(" It is the part that reaches the battery: for losses of {}%, enter {}%.", plain(value), plain(100.0 - value)) } else { String::new() };
    within(field, value, (min, max), "percent", &hint).map(Some)
}

/// "240 V 32 A" in any order: the volts and amps.
fn volts_and_amps(text: &str) -> Option<(f64, f64)> {
    let text = text.to_lowercase();
    let (mut volts, mut amps) = (None, None);
    let mut rest = text.as_str();
    while let Some(start) = rest.find(|c: char| c.is_ascii_digit()) {
        if !rest[..start].trim().chars().all(|c| matches!(c, '/' | 'x' | '×' | '*' | '@' | ',' | '-')) {
            return None;
        }
        let from = &rest[start..];
        let end = from.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(from.len());
        let value = from[..end].parse::<f64>().ok()?;
        let after = from[end..].trim_start_matches([' ', '-', '\u{a0}']);
        let word = after.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(after.len());
        // In "240vx32a" the x belongs to neither unit.
        let word = if after[..word].ends_with('x') { word - 1 } else { word };
        let slot = match &after[..word] {
            "v" | "volt" | "volts" => &mut volts,
            "a" | "amp" | "amps" => &mut amps,
            _ => return None,
        };
        if slot.replace(value).is_some() {
            return None;
        }
        rest = &after[word..];
    }
    rest.trim().is_empty().then_some(())?;
    Some((volts?, amps?))
}

/// In kW. None if the field is empty.
pub fn power(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let shown = shorten(cleaned(field, text)?);
    let lower = shown.to_lowercase();
    if lower.starts_with("level") {
        return Err(format!("{field}: \"{shown}\" chargers have different powers. Enter it in kW, such as 1.4 kW for a US household socket or 7.7 kW for a 240 V, 32 A wall box."));
    }
    let three_phases = "For three phases, multiply 3 x 230 V x the amps per phase and divide by 1000: 16 A is 11 kW and 32 A is 22 kW.";
    if let Some((volts, amps)) = volts_and_amps(cleaned(field, text)?) {
        if !(100.0..=280.0).contains(&volts) {
            return Err(format!("{field}: \"{shown}\" is not a usual single-phase voltage. Enter the power in kW instead. {three_phases}"));
        }
        let kw = volts * amps / 1000.0;
        notes.push(format!("{field}: {shown} was read as single phase, {} kW. {three_phases}", plain(kw)));
        return within(field, kw, crate::POWER_RANGE, "kW", "").map(Some);
    }
    let Some((typed, after)) = parts(field, text, "11 kW")? else { return Ok(None) };
    let unit = simplify(after);
    let size = match unit.strip_suffix("ac").or(unit.strip_suffix("dc")).unwrap_or(&unit) {
        "" | "kw" => 1.0,
        "w" => 1000.0,
        "kwh" => return Err(format!("{field}: \"{shown}\" is an amount of energy. Power is measured in kW. Write {typed} kW if you mean the charging speed.")),
        u if u.starts_with(['a', 'v', 'x']) || u.contains("phase") => return Err(format!("{field}: \"{shown}\" could not be turned into kW. Enter kW, or volts and amps such as 240 V 32 A for a single phase. {three_phases}")),
        _ => return Err(format!("{field}: \"{}\" is not a unit this field knows. Use kW, such as 11 kW.", shorten(after))),
    };
    let (min, max) = crate::POWER_RANGE;
    let value = number(field, typed, Three::Within(min * size, max * size), notes)?;
    let hint = if unit.is_empty() && value > max { format!(" If you mean watts, write {typed} W.") } else { String::new() };
    within(field, value / size, crate::POWER_RANGE, "kW", &hint).map(Some)
}

/// None if the field is empty.
pub fn consumption(text: &str, chosen: Option<ConsumptionUnit>, notes: &mut Vec<String>) -> Result<Option<(f64, ConsumptionUnit)>, String> {
    use ConsumptionUnit::*;
    let field = "consumption";
    let Some((typed, after)) = parts(field, text, "18 kWh/100 km or 3.5 mi/kWh")? else { return Ok(None) };
    let shown = shorten(text.trim());
    let mut size = 1.0;
    let unit = match simplify(after).as_str() {
        "" => None,
        "kwh/100km" => Some(KwhPer100Km),
        "kwh/100mi" => Some(KwhPer100Mi),
        "kwh/km" => {
            size = 100.0;
            Some(KwhPer100Km)
        }
        "kwh/mi" => {
            size = 100.0;
            Some(KwhPer100Mi)
        }
        "wh/km" => Some(WhPerKm),
        "wh/mi" => Some(WhPerMi),
        "km/kwh" => Some(KmPerKwh),
        "mi/kwh" | "mpkwh" => Some(MiPerKwh),
        "m/kwh" => {
            notes.push(format!("{field}: {shown} was read as miles per kWh."));
            Some(MiPerKwh)
        }
        "mpge" | "mpg-e" => Some(Mpge),
        "km" => Some(FullRangeKm),
        "mi" => Some(FullRangeMi),
        "m" => return Err(format!("{field}: \"{shown}\" could be miles or metres. For the range on a full battery write mi or km.")),
        "kwh/100" => return Err(format!("{field}: \"{shown}\" could be per 100 km or per 100 miles. Write {typed} kWh/100 km or {typed} kWh/100 mi.")),
        "mpg" | "mpgus" | "mpguk" => return Err(format!("{field}: \"{shown}\" is for a car that burns fuel. The figure for electric cars is MPGe; write {typed} MPGe if you mean that.")),
        "kwh" => return Err(format!("{field}: \"{shown}\" has no distance. Write it as {typed} kWh/100 km or {typed} kWh/100 mi.")),
        _ => return Err(format!("{field}: \"{}\" is not a unit this field knows. Use kWh/100 km, kWh/100 mi, Wh/km, Wh/mi, km/kWh, mi/kWh or MPGe, or km or miles for the range on a full battery.", shorten(after))),
    };
    if let (Some(t), Some(c)) = (unit, chosen) {
        if t != c {
            notes.push(format!("{field}: used {}, as written with the number, instead of consumption_unit {}.", t.short(), c.short()));
        }
    }
    let unit = unit.or(chosen).ok_or_else(|| format!("{field}: {typed} has no unit. Write {typed} kWh/100 km, {typed} kWh/100 mi, {typed} mi/kWh or, for the range on a full battery, {typed} km or {typed} miles. Or set consumption_unit."))?;
    let (min, max) = unit.range();
    let value = number(field, typed, Three::Within(min / size, max / size), notes)? * size;
    Ok(Some((within(field, value, (min, max), unit.short(), "")?, unit)))
}

pub struct Money {
    pub value: f64,
    pub currency: Option<Currency>,
}

/// An amount, for `price` and `session_fee`. None if the field is empty.
pub fn money(field: &str, text: &str, per_kwh: bool, notes: &mut Vec<String>) -> Result<Option<Money>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let example = if per_kwh { "0.17, $0.17, €0.30/kWh or 28p" } else { "1.50, $1.50 or 50p" };
    let invalid = || format!("{field}: \"{shown}\" could not be read. Enter one amount such as {example}, or 0 if it is free.");
    let (before, typed, after) = split(text).ok_or_else(invalid)?;
    if before.contains(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter 0 or more."));
    }
    let before = before.strip_prefix('+').unwrap_or(before).trim();
    if after.starts_with(is_minus) || after.starts_with("to ") {
        return Err(format!("{field}: \"{shown}\" is a range. Enter one amount such as {example}."));
    }
    let per = after.char_indices().find_map(|(i, c)| {
        let starts_word = i == 0 || after[..i].ends_with(char::is_whitespace);
        if c == '/' {
            Some((i, i + 1))
        } else {
            (starts_word && after[i..].get(..4).is_some_and(|w| w.eq_ignore_ascii_case("per "))).then_some((i, i + 4))
        }
    });
    let (after, unit) = match per {
        Some((end, start)) => (after[..end].trim(), Some(simplify(&after[start..]))),
        None => (after, None),
    };
    match (unit.as_deref(), per_kwh) {
        (None, _) | (Some("kwh"), true) | (Some("session" | "charge"), false) => {}
        (Some("kw"), true) => return Err(format!("{field}: \"{shown}\" is per kW, which is power. Electricity is sold per kWh. Write it as {typed} per kWh if you mean that.")),
        (Some("min" | "minute" | "h" | "hr" | "hour"), true) => return Err(format!("{field}: \"{shown}\" is a price for time. This field needs the price per kWh. For billing by the minute, multiply the charging time by that price yourself.")),
        (Some(_), true) => return Err(format!("{field}: \"{shown}\" is not a price per kWh. Enter one such as {example}. Put a fixed amount in session_fee.")),
        (Some(_), false) => return Err(format!("{field}: \"{shown}\" is not one fixed amount per session. Put a price per kWh in price.")),
    }

    let is_cents = |s: &str| matches!(s.to_lowercase().as_str(), "¢" | "c" | "ct" | "cts" | "cent" | "cents" | "öre" | "øre");
    let pence = matches!(after, "p" | "pence" | "penny") && before.is_empty();
    let cents = is_cents(after) && before.is_empty() || before == "¢" && after.is_empty();
    let unknown = |s: &str| format!("{field}: \"{}\" is not a currency or unit this field knows. Enter only the number, or use a sign or code such as $ or EUR.", shorten(s));
    let mut currency = match (before, after) {
        _ if pence => currency("£"),
        _ if cents => None,
        ("", "") => None,
        ("$", code) if code.len() == 3 => Some(currency(code).ok_or_else(|| unknown(code))?),
        ("", s) | (s, "") => Some(currency(s).ok_or_else(|| unknown(s))?),
        _ => return Err(invalid()),
    };
    let decimal = pence || cents || currency.as_ref().is_some_and(|c| HIGH_VALUE.split(' ').chain(THREE_DECIMALS.split(' ')).any(|code| code == c.code));
    let mut value = number(field, typed, if decimal && per_kwh { Three::Decimals } else { Three::Refuse }, notes)?;
    let high = per_kwh && value >= crate::HIGH_PRICE;
    if pence || cents {
        value /= 100.0;
        notes.push(if pence { format!("{field}: {shown} was read as £{}.", plain(value)) } else { format!("{field}: {shown} was read as {} of the main unit (100 cents).", plain(value)) });
    } else if high && currency.is_none() {
        return Err(format!("{field}: {typed} per kWh could be pence or cents, or a price in a currency such as yen or rupees. Write {typed}p or {typed} ct, or add the currency, such as JPY {typed}."));
    } else if high && currency.as_ref().is_some_and(|c| matches!(c.code.as_str(), "" | "USD" | "EUR" | "GBP" | "CAD" | "AUD" | "NZD" | "CHF") && !matches!(c.unit.as_str(), "¥" | "kr" | "Rs" | "Rs.")) {
        notes.push(format!("{field}: {shown} per kWh is unusually high. If you mean cents or pence, write {typed} ct or {typed}p."));
    }
    // A kWh costs up to about 7 kroner at a fast charger.
    if per_kwh && value >= 10.0 && currency.as_ref().is_some_and(|c| c.unit == "kr" || matches!(c.code.as_str(), "SEK" | "NOK" | "DKK")) {
        notes.push(format!("{field}: {shown} per kWh is unusually high. If you mean öre, write {typed} öre."));
    }
    if let Some(c) = currency.as_mut().filter(|c| c.unit == "¥") {
        // Yen have no decimals, yuan do. A kWh is about 30 yen or 1 yuan.
        c.decimals = if high { 0 } else { 2 };
    }
    if value > crate::MAX_MONEY {
        return Err(format!("{field} must be from 0 to {}.", crate::MAX_MONEY));
    }
    Ok(Some(Money { value, currency }))
}

/// One currency for the price and the fee.
pub fn same_currency(price: Option<Currency>, fee: Option<Currency>) -> Result<Option<Currency>, String> {
    match (price, fee) {
        (Some(p), Some(f)) if !p.fits(&f) => Err(format!("The price is in {} and session_fee in {}. Enter both in one currency.", p.unit, f.unit)),
        (Some(p), _) => Ok(Some(p)),
        (None, f) => Ok(f),
    }
}

/// Up to 6 decimals, without zeros at the end.
pub fn plain(v: f64) -> String {
    let s = format!("{v:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// kWh per km for `v` of this unit; a full range needs the battery.
pub fn per_km(unit: ConsumptionUnit, v: f64, battery: f64) -> f64 {
    use ConsumptionUnit::*;
    match unit {
        KwhPer100Km => v / 100.0,
        KwhPer100Mi => v / (100.0 * KM_PER_MI),
        WhPerKm => v / 1000.0,
        WhPerMi => v / (1000.0 * KM_PER_MI),
        KmPerKwh => 1.0 / v,
        MiPerKwh => 1.0 / (v * KM_PER_MI),
        Mpge => crate::KWH_PER_US_GAL / (v * KM_PER_MI),
        FullRangeKm => battery / v,
        FullRangeMi => battery / (v * KM_PER_MI),
    }
}
