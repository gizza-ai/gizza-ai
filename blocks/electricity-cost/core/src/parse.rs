//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.

use crate::{DAYS_PER_YEAR, MONTHS, WEEK};

/// Per field, and per part of a line of more_appliances.
pub const MAX_CHARS: usize = 100;
/// A plain power below this could be watts or kilowatts: 9 W is a lamp, 9 kW a shower.
pub const SMALL_POWER: f64 = 10.0;
/// Up to this a plain power gets a note: a shower or car charger has 10 to 22 kW.
const NOTED_POWER: f64 = 22.0;
/// Plain hours from here, below 24, get a note: they could be minutes.
const NOTED_HOURS: f64 = 10.0;
/// Per kWh. From here a plain number, or one in dollars, euros or pounds, is probably cents.
pub const HIGH_PRICE: f64 = 5.0;
/// A plain number of days above this can only be days per year.
const MONTH_DAYS: f64 = 31.0;
/// A kWh costs well below 1 in these.
const STRONG: &str = "USD EUR GBP CAD AUD NZD CHF SGD";
/// A kWh costs hundreds or thousands of these, such as VND 1,901.
const SMALL_UNITS: &str = "BIF CDF COP GNF IDR IRR KHR LAK LBP MGA MMK MNT PYG SYP TZS UGX UZS VND";
/// 1.500 and 1500 per kWh are equally strange in these, where a kWh costs about 20 to 300.
const MIDDLE_UNITS: &str = "AMD AOA ARS CLP CRC DJF GYD HUF IQD ISK JPY KMF KRW KZT LKR MWK NGN PKR RWF SDG SOS SSP VUV XAF XOF XPF YER";

/// Shown without decimals.
const NO_DECIMALS: &str = "BIF CLP COP DJF GNF HUF IDR IRR ISK JPY KHR KMF KRW LAK LBP MGA MMK PYG RWF TZS UGX UZS VND VUV XAF XOF XPF";
const THREE_DECIMALS: &str = "BHD JOD KWD LYD OMR TND";
const TWO_DECIMALS: &str = "AED AUD AWG AZN BAM BBD BGN BMD BND BRL BSD BYN BZD CAD CHF CNY EUR FJD GBP GEL HKD ILS KYD MYR NZD PAB PEN PLN QAR RON SAR SGD TOP USD XCD AFN ALL AMD ANG BDT BOB BTN BWP CRC CUP CVE CZK DKK DOP DZD EGP ERN ETB FKP GHS GIP GMD GTQ GYD HNL HTG INR JMD KES KGS KZT LKR LRD LSL MAD MDL MKD MOP MRU MUR MVR MXN MZN NAD NIO NOK NPR PGK PHP PKR RSD RUB SBD SCR SEK SHP SLE SRD STN SVC SZL THB TJS TMT TRY TTD TWD UAH UYU VES WST ZAR ZMW AOA ARS CDF IQD MNT MWK NGN SDG SOS SSP SYP YER";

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
    /// Empty if the sign stands for several currencies.
    pub code: String,
    pub decimals: usize,
    pub after: bool,
}

/// For messages: at most 40 characters, on one line.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

fn currency(text: &str) -> Option<Currency> {
    let text = match text.to_lowercase().as_str() {
        "dollar" | "dollars" => "$",
        "euro" | "euros" => "€",
        "pound" | "pounds" => "£",
        _ => text,
    };
    // KR and "kr." are kr too.
    let same = |sign: &str| [text, text.trim_end_matches('.')].iter().any(|t| sign.to_lowercase() == t.to_lowercase());
    let (unit, code, after) = match SIGNS.iter().find(|(sign, _, _)| same(sign)) {
        Some((sign, code, after)) => (sign.to_string(), code.to_string(), *after),
        None => (text.to_ascii_uppercase(), text.to_ascii_uppercase(), false),
    };
    let listed = |list: &str| code.len() == 3 && list.split(' ').any(|c| c == code);
    let decimals = match () {
        _ if code.is_empty() || listed(TWO_DECIMALS) => 2,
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

/// Trimmed, and refused above the size limit.
pub fn cleaned<'a>(field: &str, text: &'a str) -> Result<&'a str, String> {
    let text = text.trim();
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible.")),
        None => Ok(text),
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
    Decimals,
    /// 1500, with a note if the mark is a point.
    Thousands,
    /// A comma is a thousands separator, with a note; a point is refused.
    CommaOnly,
    Refuse,
}

fn number(field: &str, typed: &str, three: Three, notes: &mut Vec<String>) -> Result<f64, String> {
    let bad = || format!("{field}: \"{}\" is not one number. Write it without separators, such as 1234.5.", shorten(typed));
    let mut groups = vec![String::new()];
    let mut marks = Vec::new();
    for c in typed.chars() {
        if c.is_ascii_digit() {
            if let Some(group) = groups.last_mut() {
                group.push(c);
            }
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
        if last_group.len() == 3 && (1..=3).contains(&whole.len()) && !whole.starts_with('0') && three != Three::Decimals {
            if three == Three::Refuse || three == Three::CommaOnly && last == '.' {
                return Err(format!("{field}: {typed} could be {whole}{last_group} or {shown}. Write {whole}{last_group} for the first, or {shown}0 for the second."));
            }
            if three == Three::CommaOnly || last == '.' {
                notes.push(format!("{field}: {typed} was read as {whole}{last_group}, with a thousands separator."));
            }
            return value(&format!("{whole}{last_group}"), "");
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
    let ends_in_three = grouped[grouped.len() - 1].len() == 3;
    let threes = grouped[1..].iter().all(|g| g.len() == 3);
    // 12,00,000 is 12 lakh in India.
    let lakhs = group_marks[0] == ',' && first.len() < 3 && ends_in_three && grouped[1..grouped.len() - 1].iter().all(|g| g.len() == 2);
    if !one_kind || first.is_empty() || first.len() > 3 || first.starts_with('0') || !(threes || lakhs) || has_fraction && last_group.is_empty() {
        return Err(bad());
    }
    // A space can also stand between two numbers.
    if group_marks[0] == ' ' {
        notes.push(format!("{field}: {typed} was read as one number, {}{}.", grouped.concat(), if has_fraction { format!(".{last_group}") } else { String::new() }));
    }
    value(&grouped.concat(), if has_fraction { &last_group } else { "" })
}

/// Up to 6 decimals, without zeros at the end.
pub fn plain(v: f64) -> String {
    let s = format!("{v:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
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


fn is_range(after: &str) -> bool {
    after.starts_with(is_minus) || after.starts_with("to ") || after.starts_with("or ") || after.starts_with('~')
}

/// The number and the text after it, for a field that starts with a number.
fn parts<'a>(field: &str, text: &'a str, example: &str) -> Result<(&'a str, &'a str), String> {
    let shown = shorten(text);
    let (before, typed, after) = split(text).ok_or_else(|| format!("{field}: \"{shown}\" has no number. Enter one, such as {example}."))?;
    if before.ends_with(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter a value such as {example}."));
    }
    if !matches!(before, "" | "+") {
        return Err(format!("{field}: \"{shown}\" could not be read. Start with the number, such as {example}."));
    }
    let sum = after.starts_with(['+', '*', '\u{d7}']) || after.strip_prefix('/').is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit()));
    if is_range(after) || sum {
        return Err(format!("{field}: \"{shown}\" is a range or a calculation. Enter one value, such as {example}."));
    }
    Ok((typed, after))
}

/// Lower case, without spaces and points, and with short unit names.
fn simplify(unit: &str) -> String {
    let mut s: String = unit.to_lowercase().chars().filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')' | '.')).collect();
    for (long, short) in [
        ("kilowatt-hour", "kwh"), ("kilowatthour", "kwh"), ("watt-hour", "wh"), ("watthour", "wh"), ("whs", "wh"), ("kw-h", "kwh"),
        ("kilowatts", "kw"), ("kilowatt", "kw"), ("watts", "w"), ("watt", "w"), ("per", "/"), ("hours", "h"), ("hour", "h"),
    ] {
        s = s.replace(long, short);
    }
    s
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Power {
    /// Needs the time in use.
    Watts(f64),
    /// From an energy label, per year. Already counts the time.
    Label(f64),
}

impl Power {
    pub fn needs_time(&self) -> bool {
        matches!(self, Power::Watts(_))
    }
}

/// The readings that this field would accept, as "2 W or 2 kW"; None if there are none.
fn choices(all: &[(String, bool)]) -> Option<String> {
    let possible: Vec<&str> = all.iter().filter(|(_, possible)| *possible).map(|(text, _)| text.as_str()).collect();
    (!possible.is_empty()).then(|| possible.join(" or "))
}

/// The number as W and as kW.
fn as_power(typed: &str, value: f64) -> Option<String> {
    let possible = |watts: f64| (crate::POWER_RANGE.0..=crate::POWER_RANGE.1).contains(&watts);
    choices(&[(format!("{typed} W"), possible(value)), (format!("{typed} kW"), possible(value * 1000.0))])
}

/// The number as hours and as minutes.
fn as_time(typed: &str, value: f64) -> Option<String> {
    choices(&[(format!("{typed} h"), day_part("", value).is_ok()), (format!("{typed} min"), day_part("", value / 60.0).is_ok())])
}

const POWER_EXAMPLE: &str = "1500 W or 1.5 kW";

/// `in_list`: other values stand next to it, so the unit has to be there.
pub fn power(field: &str, text: &str, in_list: bool, notes: &mut Vec<String>) -> Result<Option<Power>, String> {
    let text = cleaned(field, text)?;
    let text = text.strip_suffix("each").map_or(text, str::trim_end);
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    if let Some((volts, amps)) = volts_and_amps(text) {
        if !(90.0..=280.0).contains(&volts) {
            return Err(format!("{field}: \"{shown}\" is not a single-phase mains voltage. Enter the power taken from the socket in W instead."));
        }
        let watts = volts * amps;
        notes.push(format!("{field}: {shown} was read as {} W. A label shows the highest current, so the real power is often lower.", plain(watts)));
        return watts_in_range(field, watts, "").map(Some);
    }
    let (typed, after) = parts(field, text, POWER_EXAMPLE)?;
    let unit = simplify(after);
    let mut read = |three: Three| number(field, typed, three, notes);
    match unit.as_str() {
        "w" => watts_in_range(field, read(Three::CommaOnly)?, "").map(Some),
        // Up to 100 kW, so 1,500 kW can only be 1.5.
        "kw" => {
            let kw = read(Three::Decimals)?;
            let hint = if kw * 1000.0 > crate::POWER_RANGE.1 { format!(" If you mean watts, write {typed} W.") } else { String::new() };
            watts_in_range(field, kw * 1000.0, &hint).map(Some)
        }
        "" => {
            let value = read(Three::CommaOnly)?;
            if value > 0.0 && value < SMALL_POWER {
                if let Some(readings) = as_power(typed, value) {
                    return Err(format!("{field}: {typed} could be {readings}. Write it with the unit."));
                }
            }
            if (SMALL_POWER..=NOTED_POWER).contains(&value) {
                notes.push(format!("{field}: {typed} was read as watts. For kilowatts write {typed} kW."));
            }
            watts_in_range(field, value, "").map(Some)
        }
        "w/h" | "kw/h" => Err(format!("{field}: \"{shown}\" mixes power and energy. Write {typed} {} for the power while it runs, or a yearly use such as 300 kWh/year.", if unit == "w/h" { "W" } else { "kW" })),
        "mw" => Err(format!("{field}: \"{shown}\" could be milliwatts or megawatts. Enter it in W or kW, such as 0.5 W.")),
        "va" | "kva" => Err(format!("{field}: \"{shown}\" is apparent power, which is higher than the power you pay for. Look for a value in W.")),
        "a" | "amp" | "amps" => Err(format!("{field}: \"{shown}\" needs the voltage too. Write it as 230 V {typed} A or 120 V {typed} A, or enter the power in W.")),
        "btu" | "btu/h" | "btuh" | "ton" | "tons" => Err(format!("{field}: \"{shown}\" is the heat an appliance moves, not the electricity it takes. Enter its electrical input in W.")),
        "hp" | "ps" => Err(format!("{field}: \"{shown}\" is usually what a motor delivers, not the electricity it takes. Enter its electrical input in W. One hp is 746 W, plus the motor's losses.")),
        u => {
            let Some((period, size)) = u.strip_prefix("kwh").map(|p| (p, 1.0)).or(u.strip_prefix("wh").map(|p| (p, 1000.0))) else {
                return Err(format!("{field}: \"{}\" is not a unit this field knows. Enter the power, such as {POWER_EXAMPLE}, or a yearly use such as 300 kWh/year.{}", shorten(after), if in_list { " Put commas between the values." } else if after.contains(['x', '\u{d7}']) { " Enter the number of appliances in quantity." } else { "" }));
            };
            let times = match period {
                "/year" | "/yr" | "/y" | "/a" | "/annum" | "/pa" | "pa" | "ayear" | "annually" | "yearly" | "annual" => 1.0,
                "/month" | "/mo" | "amonth" | "monthly" => MONTHS,
                "/week" | "/wk" | "aweek" | "weekly" => DAYS_PER_YEAR / WEEK,
                "/day" | "/d" | "/24h" | "aday" | "daily" => DAYS_PER_YEAR,
                // The EU label of lamps and screens: kWh in 1000 hours is the same number of watts.
                "/1000h" => return watts_in_range(field, read(Three::Refuse)? / size, "").map(Some),
                "" => {
                    let unit = if size == 1.0 { "kW" } else { "W" };
                    let value = read(Three::CommaOnly)?;
                    let power = if watts_in_range("", value * 1000.0 / size, "").is_ok() { format!(", or {typed} {unit} if you mean the power") } else { String::new() };
                    return Err(format!("{field}: \"{shown}\" is an amount of energy without a period. Write {typed} {unit}h/year for the value on an energy label{power}."));
                }
                _ => return Err(format!("{field}: \"{shown}\" is not a period this field knows. Work out the use of a whole year and write it as 300 kWh/year. For kWh per cycle, multiply by the cycles in a year.")),
            };
            // A fridge can take 1,234 kWh per day only as a decimal comma, a year as thousands.
            let kwh = read(if times > MONTHS { Three::Refuse } else { Three::CommaOnly })? * times / size;
            let (min, max) = crate::LABEL_RANGE;
            if !(min..=max).contains(&kwh) {
                return Err(format!("{field}: {shown} is {} kWh per year. From {} to {} are possible.", shorten(&plain(kwh)), plain(min), plain(max)));
            }
            Ok(Some(Power::Label(kwh)))
        }
    }
}

fn watts_in_range(field: &str, watts: f64, hint: &str) -> Result<Power, String> {
    let (min, max) = crate::POWER_RANGE;
    if (min..=max).contains(&watts) {
        return Ok(Power::Watts(watts));
    }
    Err(format!("{field} must be from {} W to {} kW, not {} W.{hint}", plain(min), plain(max / 1000.0), shorten(&plain(watts))))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Period {
    Day,
    Week,
    Month,
    Year,
}

/// "4 h per day", "5/week", "20 days a month": the text without the period, and the period.
fn period(text: &str) -> (&str, Option<Period>) {
    let words = [
        ("day", Period::Day), ("night", Period::Day), ("week", Period::Week), ("wk", Period::Week),
        ("month", Period::Month), ("mo", Period::Month), ("year", Period::Year), ("yr", Period::Year), ("annum", Period::Year),
    ];
    for (word, p) in [("daily", Period::Day), ("weekly", Period::Week), ("monthly", Period::Month), ("yearly", Period::Year), ("annually", Period::Year)] {
        if let Some(rest) = text.strip_suffix(word) {
            return (rest.trim_end(), Some(p));
        }
    }
    for (word, p) in words {
        let Some(rest) = text.strip_suffix(word).map(str::trim_end) else { continue };
        if let Some(rest) = ["/", " per", " a", " each", " every"].iter().find_map(|link| rest.strip_suffix(link)) {
            return (rest.trim_end(), Some(p));
        }
    }
    for (letter, p) in [("/d", Period::Day), ("/w", Period::Week), ("/m", Period::Month), ("/y", Period::Year)] {
        if let Some(rest) = text.strip_suffix(letter) {
            return (rest.trim_end(), Some(p));
        }
    }
    (text, None)
}

const HOURS_EXAMPLE: &str = "3 h, 45 min or 1:30";

/// Hours of use on a day. None if the field is empty.
pub fn hours(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let lower = text.to_lowercase();
    match lower.as_str() {
        "24/7" => return Ok(Some(24.0)),
        "an hour" | "one hour" => return Ok(Some(1.0)),
        "half an hour" | "half hour" => return Ok(Some(0.5)),
        _ => {}
    }
    let unreadable = || format!("{field}: \"{shown}\" could not be read. Enter the time in use on one day, such as {HOURS_EXAMPLE}.");
    if lower.starts_with(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter the time in use on one day, such as {HOURS_EXAMPLE}."));
    }
    let (lower, per) = period(&lower);
    if per.is_some_and(|p| p != Period::Day) {
        return Err(format!("{field}: \"{shown}\" is not per day. Enter the time on a day of use, such as {HOURS_EXAMPLE}, and how many days it is used as days_of_use, such as 2/week."));
    }
    let clock = lower.split_once(':').is_some_and(|(h, m)| h.ends_with(|c: char| c.is_ascii_digit()) && m.starts_with(|c: char| c.is_ascii_digit()));
    if clock {
        let text = ["hours", "hour", "hrs", "hr", "h"].iter().find_map(|u| lower.strip_suffix(u)).unwrap_or(lower).trim_end();
        let (h, m) = text.split_once(':').ok_or_else(unreadable)?;
        let digits = |s: &str| s.len() <= 2 && s.chars().all(|c| c.is_ascii_digit());
        if !digits(h) || !digits(m) || m.len() != 2 || m >= "60" {
            return Err(format!("{field}: \"{shown}\" is not one length of time. Enter how long it runs on a day, such as {HOURS_EXAMPLE}."));
        }
        let (hours, minutes) = (h.parse::<f64>().map_err(|_| unreadable())?, m.parse::<f64>().map_err(|_| unreadable())?);
        if hours >= 10.0 {
            return Err(format!("{field}: \"{shown}\" could be hours and minutes, minutes and seconds, or a time of day. Write {} h {} min or {} min.", plain(hours), plain(minutes), plain(hours)));
        }
        notes.push(format!("{field}: {shown} was read as {} h {} min.", plain(hours), plain(minutes)));
        return day_part(field, hours + minutes / 60.0).map(Some);
    }

    // Pairs of a number and a unit, from hours to seconds.
    let mut total = 0.0;
    let mut last = 0;
    let mut whole = true;
    let mut rest = lower;
    while !rest.is_empty() {
        let (before, typed, after) = split(rest).ok_or_else(unreadable)?;
        let joined = last > 0 && matches!(before, "," | "and" | "&" | "+");
        if !before.is_empty() && !joined || !whole || typed.starts_with([',', '.']) && last > 0 {
            return Err(unreadable());
        }
        if is_range(after) {
            return Err(format!("{field}: \"{shown}\" is a range. Enter one length of time, such as {HOURS_EXAMPLE}."));
        }
        let end = after.find(|c: char| !c.is_alphabetic()).unwrap_or(after.len());
        let (word, next) = (&after[..end], after[end..].trim_start_matches('.').trim_start());
        let (rank, size) = match word {
            "h" | "hr" | "hrs" | "hour" | "hours" => (1, 1.0),
            "m" | "min" | "mins" | "minute" | "minutes" => (2, 60.0),
            "s" | "sec" | "secs" | "second" | "seconds" => (3, 3600.0),
            // 1h30
            "" if last == 1 && next.is_empty() && typed.len() <= 2 => (2, 60.0),
            "" if last == 0 && next.is_empty() => (1, 1.0),
            _ => return Err(unreadable()),
        };
        if rank <= last {
            return Err(unreadable());
        }
        let value = number(field, typed, Three::Decimals, notes)?;
        // 1.30 h is also how some people write 1 h 30 min.
        if let (1, Some((h, m))) = (rank, typed.split_once(['.', ','])) {
            if m.len() == 2 && !matches!(m, "25" | "50" | "75" | "00") && m < "60" {
                let h = if h.is_empty() { "0" } else { h };
                notes.push(format!("{field}: {typed} was read as a decimal number of hours, {} min. For {h} h {m} min write {h}:{m}.", plain(value * 60.0)));
            }
        }
        if word.is_empty() && last == 0 && value > 24.0 {
            let hint = as_time(typed, value).map_or(String::new(), |t| format!(" If you mean minutes, write {t}."));
            return Err(format!("{field}: a day has 24 hours, not {typed}.{hint}"));
        }
        if word.is_empty() && last == 0 && (NOTED_HOURS..24.0).contains(&value) {
            notes.push(format!("{field}: {typed} was read as hours. For minutes write {typed} min."));
        }
        whole = value.fract() == 0.0;
        total += value / size;
        last = rank;
        rest = next;
    }
    day_part(field, total).map(Some)
}

/// From one second to 24 hours.
fn day_part(field: &str, hours: f64) -> Result<f64, String> {
    if (0.9999 / 3600.0..=24.0 + 1e-9).contains(&hours) {
        return Ok(hours.min(24.0));
    }
    Err(format!("{field} must be from 1 second to 24 hours on one day."))
}

/// Days of use in a year. None if the field is empty.
pub fn days(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let example = "5/week, 20/month or 120/year";
    let lower = text.to_lowercase();
    match lower.as_str() {
        "daily" | "every day" | "each day" | "everyday" | "all days" => return Ok(Some(DAYS_PER_YEAR)),
        "weekdays" | "workdays" => return Ok(Some(5.0 * DAYS_PER_YEAR / WEEK)),
        "weekends" => return Ok(Some(2.0 * DAYS_PER_YEAR / WEEK)),
        "every other day" | "every second day" => return Ok(Some(DAYS_PER_YEAR / 2.0)),
        _ => {}
    }
    let (rest, per) = period(&lower);
    let (value, typed) = match rest {
        "" | "once" if per.is_some() => (1.0, "1"),
        "twice" if per.is_some() => (2.0, "2"),
        _ => {
            let (typed, after) = parts(field, rest, example)?;
            if !matches!(after, "" | "d" | "day" | "days" | "x" | "\u{d7}" | "time" | "times") {
                return Err(format!("{field}: \"{shown}\" could not be read. Enter the days on which it is used, such as {example}."));
            }
            (number(field, typed, Three::Decimals, notes)?, typed)
        }
    };
    let (times, most) = match per {
        Some(Period::Day) if value == 1.0 => return Ok(Some(DAYS_PER_YEAR)),
        Some(Period::Day) => return Err(format!("{field}: \"{shown}\" is a number of times per day. Add up the time of one day in hours_per_day, and enter the days here, such as {example}.")),
        Some(Period::Week) => (DAYS_PER_YEAR / WEEK, WEEK),
        Some(Period::Month) => (MONTHS, MONTH_DAYS),
        Some(Period::Year) => (1.0, DAYS_PER_YEAR),
        None if value > 0.0 && value <= MONTH_DAYS => {
            return Err(format!("{field}: {typed} could be per {}month or year. Write {}{typed}/month or {typed}/year.", if value <= WEEK { "week, " } else { "" }, if value <= WEEK { format!("{typed}/week, ") } else { String::new() }));
        }
        None => {
            if value < DAYS_PER_YEAR {
                notes.push(format!("{field}: {shown} was read as {} days per year.", plain(value)));
            }
            (1.0, DAYS_PER_YEAR)
        }
    };
    if value <= 0.0 || value > most {
        return Err(format!("{field} must be more than 0 and at most 7 per week, 31 per month or 365 per year, not \"{shown}\"."));
    }
    if per == Some(Period::Month) && value >= 30.0 {
        notes.push(format!("{field}: {shown} was read as every day, 365 days per year."));
        return Ok(Some(DAYS_PER_YEAR));
    }
    Ok(Some((value * times).min(DAYS_PER_YEAR)))
}

/// "1/3": the two whole numbers.
fn fraction(text: &str) -> Option<(f64, f64)> {
    let whole = |s: &str| (s.len() <= 4 && s.chars().all(|c| c.is_ascii_digit())).then(|| s.parse::<f64>().ok()).flatten().filter(|v| *v > 0.0);
    let (a, b) = text.split_once('/')?;
    Some((whole(a.trim())?, whole(b.trim())?))
}

/// A fraction on a line, where no field name says what it is a part of: 3/7 can be 3 days
/// a week or 43% of the time in use. `days`: the line has its days of use elsewhere.
fn check_fraction(field: &str, text: &str, days: bool, notes: &mut Vec<String>) -> Result<(), String> {
    let Some((a, b)) = fraction(text).filter(|(a, b)| a <= b && !days) else { return Ok(()) };
    let percent = plain(a * 100.0 / b);
    let period = match b as u32 {
        7 => "week",
        28..=31 => "month",
        365 => "year",
        _ if a == b => return Ok(()),
        _ => {
            notes.push(format!("{field}: {text} was read as {percent}% of the time in use. For days of use write them like 3/week or 120/year."));
            return Ok(());
        }
    };
    let a = plain(a);
    Err(format!("{field}: {text} could be {a} days a {period} or {percent}% of the time in use. Write {a}/{period} for the first, or {percent}% for the second."))
}

/// Percent of the time in use that the power is really drawn. None if the field is empty.
pub fn duty_cycle(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let (_, max) = crate::DUTY_RANGE;
    if let Some((a, b)) = fraction(text) {
        // 50/50 usually means half.
        if a == b && a > 1.0 {
            return Err(format!("{field}: {shown} could be all of the time or half of it. Write 100% or 50%."));
        }
        if a > b {
            return Err(format!("{field}: {shown} is more than the whole time. Enter a part such as 33% or 1/3."));
        }
        return duty_in_range(field, a * 100.0 / b).map(Some);
    }
    let (typed, after) = parts(field, text, "33% or 1/3")?;
    let signed = match simplify(after).as_str() {
        "" => false,
        "%" | "\u{ff05}" | "/cent" | "pct" => true,
        "h" | "min" => return Err(format!("{field}: \"{shown}\" is a time. If the motor or heater runs that long per day, enter it in hours_per_day and leave {field} empty. Or enter a part of the time, such as 33%.")),
        _ => return Err(format!("{field}: \"{shown}\" is not a percentage. Enter one such as 33%, or a part such as 1/3.")),
    };
    let value = number(field, typed, Three::Decimals, notes)?;
    if !signed && value > 0.0 && value <= 1.0 {
        let possible = |v: f64| duty_in_range("", v).is_ok();
        if let Some(readings) = choices(&[(format!("{typed}%"), possible(value)), (format!("{}%", plain(value * 100.0)), possible(value * 100.0))]) {
            return Err(format!("{field}: {typed} could be {readings}. Write it with the percent sign."));
        }
    }
    let hint = if value > max { " For more appliances of the same kind use quantity." } else { "" };
    duty_in_range(field, value).map(Some).map_err(|e| e + hint)
}

fn duty_in_range(field: &str, value: f64) -> Result<f64, String> {
    let (min, max) = crate::DUTY_RANGE;
    // 1/1000 is the smallest percentage too, whatever its last bit.
    if (min - 1e-9..=max).contains(&value) {
        return Ok(value);
    }
    Err(format!("{field} must be from {}% to {}%, not {}%.", plain(min), plain(max), shorten(&plain(value))))
}

/// How many of the same appliance. None if the field is empty.
pub fn quantity(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let lower = text.to_lowercase();
    let count = ["qty", "x", "\u{d7}"].iter().find_map(|p| lower.strip_prefix(p)).unwrap_or(&lower).trim_start_matches([' ', ':']);
    let (typed, after) = parts(field, count, "2")?;
    if !matches!(after, "" | "x" | "\u{d7}" | "pc" | "pcs" | "pieces" | "units" | "of them") {
        return Err(format!("{field}: \"{shown}\" could not be read. Enter one whole number, such as 2."));
    }
    let value = number(field, typed, Three::Thousands, notes)?;
    let (min, max) = crate::QUANTITY_RANGE;
    if value.fract() != 0.0 || !(min..=max).contains(&value) {
        return Err(format!("{field} must be a whole number from {} to {}, not {}.", plain(min), plain(max), shorten(&plain(value))));
    }
    Ok(Some(value))
}

pub struct Price {
    pub value: f64,
    pub currency: Option<Currency>,
}

/// Per kWh. None if the field is empty.
pub fn price(text: &str, notes: &mut Vec<String>) -> Result<Option<Price>, String> {
    let field = "price";
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let example = "0.30, $0.17, \u{20ac}0.30/kWh, 17 ct or 28p";
    let invalid = || format!("{field}: \"{shown}\" could not be read. Enter the price of one kWh, such as {example}.");
    let (before, typed, after) = split(text).ok_or_else(invalid)?;
    if before.contains(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter 0 or more."));
    }
    let before = before.strip_prefix('+').unwrap_or(before).trim();
    if is_range(after) {
        return Err(format!("{field}: \"{shown}\" is a range. Enter one price, such as {example}. With a day and a night rate, calculate each part on its own."));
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
    match unit.as_deref() {
        // "Unit" is the usual word for a kWh on bills in Britain and India.
        None | Some("kwh" | "unit") => {}
        Some("mwh") => return Err(format!("{field}: \"{shown}\" is per MWh. Divide it by 1000 to get the price per kWh.")),
        Some("kw") => return Err(format!("{field}: \"{shown}\" is per kW, which is power. Electricity is sold per kWh. Write it as {typed} per kWh if you mean that.")),
        Some(_) => return Err(format!("{field}: \"{shown}\" is not a price per kWh. Enter one such as {example}. Leave out fixed charges per day or month.")),
    }

    let is_cents = |s: &str| matches!(s.to_lowercase().as_str(), "\u{a2}" | "c" | "ct" | "cts" | "cent" | "cents" | "\u{f6}re" | "\u{f8}re");
    let is_pence = |s: &str| matches!(s.to_lowercase().as_str(), "p" | "pence" | "penny");
    let pence = is_pence(after) && before.is_empty();
    let cents = is_cents(after) && before.is_empty() || before == "\u{a2}" && after.is_empty();
    let unknown = |s: &str| format!("{field}: \"{}\" is not a currency or unit this field knows. Enter only the number, or use a sign or code such as $ or EUR.", shorten(s));
    let mut currency = match (before, after) {
        _ if pence => currency("\u{a3}"),
        _ if cents => None,
        ("", "") => None,
        ("$", code) if code.len() == 3 => Some(currency(code).ok_or_else(|| unknown(code))?),
        ("", s) | (s, "") => Some(currency(s).ok_or_else(|| unknown(s))?),
        (_, s) if is_cents(s) || is_pence(s) => return Err(format!("{field}: \"{shown}\" has two units. Write {before}{typed} or {typed} {s}.")),
        _ => return Err(invalid()),
    };
    let listed = |list: &str| currency.as_ref().is_some_and(|c| list.split(' ').any(|code| code == c.code));
    let strong = listed(STRONG);
    // Also pesos: a kWh in Colombia costs about $900.
    let dollar = currency.as_ref().is_some_and(|c| c.unit == "$" && c.code.is_empty());
    // 1.875 kr is a usual price, 1875 kr is not. 1,901 dong is, 1.901 dong is not.
    let three = match () {
        _ if pence || cents => Three::Decimals,
        _ if listed(SMALL_UNITS) => Three::Thousands,
        _ if currency.is_none() || dollar || listed(MIDDLE_UNITS) => Three::Refuse,
        _ => Three::Decimals,
    };
    let mut value = number(field, typed, three, notes).map_err(|e| if currency.is_none() { format!("{e} From {} a price needs its currency too, such as JPY 31.", plain(HIGH_PRICE)) } else { e })?;
    let entered = value;
    // First, so that no other message suggests a price that is refused as well.
    let main_unit = if pence || cents { value / 100.0 } else { value };
    if main_unit > crate::MAX_PRICE {
        return Err(format!("{field} must be from 0 to {} per kWh, not {}.", plain(crate::MAX_PRICE), shorten(&plain(main_unit))));
    }
    let usual_below_one = currency.is_none() || strong || dollar;
    if pence || cents {
        value /= 100.0;
        notes.push(if pence { format!("{field}: {shown} was read as \u{a3}{}.", plain(value)) } else { format!("{field}: {shown} was read as {} of the main unit (100 cents).", plain(value)) });
    } else if value >= HIGH_PRICE && currency.is_none() {
        return Err(format!("{field}: {typed} per kWh could be cents or pence, or a price in a currency such as yen or rupees. Write {typed} ct or {typed}p, or add the currency, such as JPY {typed}."));
    } else if value >= HIGH_PRICE && usual_below_one {
        let other = if dollar { format!(" For another currency with this sign, write its code, such as MXN {typed}.") } else { String::new() };
        return Err(format!("{field}: {shown} per kWh is far above any usual price. If you mean cents or pence, write {typed} ct or {typed}p. If it is right, write {} ct.{other}", plain(value * 100.0)));
    } else if value >= 1.0 && usual_below_one {
        notes.push(format!("{field}: {shown} per kWh is high for dollars, euros or pounds. If you mean cents or pence, write {typed} ct or {typed}p."));
    }
    if value > 0.0 && value < 0.01 && usual_below_one {
        let hint = if pence || cents { format!("If you mean {}, write it without cents or pence.", plain(entered)) } else { "Check the price.".into() };
        notes.push(format!("{field}: {} per kWh is very low. {hint}", plain(value)));
    }
    // A kWh costs up to about 7 kroner.
    if value >= 10.0 && currency.as_ref().is_some_and(|c| c.unit == "kr" || matches!(c.code.as_str(), "SEK" | "NOK" | "DKK")) {
        notes.push(format!("{field}: {shown} per kWh is unusually high. If you mean \u{f6}re, write {typed} \u{f6}re."));
    }
    if let Some(c) = currency.as_mut().filter(|c| c.unit == "\u{a5}") {
        // Yen have no decimals, yuan do. A kWh is about 30 yen or 1 yuan.
        c.decimals = if value >= HIGH_PRICE { 0 } else { 2 };
    }
    Ok(Some(Price { value, currency }))
}

#[derive(Clone, Debug)]
pub struct Appliance {
    pub name: String,
    pub quantity: f64,
    pub power: Power,
    /// On a day of use; 24 for a label, which has no time of its own.
    pub hours: f64,
    pub days: f64,
    /// Percent; None if it was not given.
    pub duty: Option<f64>,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Power,
    Hours,
    Days,
    Duty,
    Quantity,
    /// A number without a unit.
    Bare,
}

/// What a part of a line is about, by its unit.
fn part(text: &str) -> Option<Part> {
    let lower = text.to_lowercase();
    if lower == "24/7" {
        return Some(Part::Hours);
    }
    if matches!(lower.as_str(), "daily" | "every day" | "each day" | "everyday" | "weekdays" | "workdays" | "weekends" | "every other day" | "every second day") {
        return Some(Part::Days);
    }
    if ["qty", "x", "\u{d7}"].iter().any(|p| lower.strip_prefix(p).is_some_and(|r| r.trim_start_matches([' ', ':']).starts_with(|c: char| c.is_ascii_digit()))) {
        return Some(Part::Quantity);
    }
    let (rest, per) = period(&lower);
    if matches!(rest, "once" | "twice") && per.is_some() {
        return Some(Part::Days);
    }
    if per.is_some() && split(rest).is_some_and(|(before, _, after)| before.is_empty() && after.is_empty()) {
        return Some(Part::Days);
    }
    let (before, _, after) = split(&lower)?;
    if !before.chars().all(|c| is_minus(c) || c == '+') {
        return None;
    }
    let end = after.find(|c: char| !c.is_alphabetic()).unwrap_or(after.len());
    match &after[..end] {
        "w" | "kw" | "watt" | "watts" | "kilowatt" | "kilowatts" | "kwh" | "wh" | "v" | "volt" | "volts" | "a" | "amp" | "amps" | "mw" | "va" | "kva" | "btu" | "hp" => Some(Part::Power),
        "h" | "hr" | "hrs" | "hour" | "hours" | "m" | "min" | "mins" | "minute" | "minutes" | "s" | "sec" | "secs" | "second" | "seconds" => Some(Part::Hours),
        "d" | "day" | "days" | "time" | "times" => Some(Part::Days),
        "x" | "\u{d7}" if per.is_some() => Some(Part::Days),
        "x" | "\u{d7}" | "pc" | "pcs" | "pieces" | "units" if after.len() == end => Some(Part::Quantity),
        "percent" | "pct" => Some(Part::Duty),
        "" if after.starts_with(['%', '\u{ff05}']) => Some(Part::Duty),
        "" if after.starts_with(':') => Some(Part::Hours),
        "" if after.starts_with('/') => Some(Part::Duty),
        "" => Some(Part::Bare),
        _ => None,
    }
}

/// Splits at commas, tabs and |, but not at the comma in 1,500 or 0,5.
fn pieces(line: &str) -> Vec<&str> {
    let digit_after = |i: usize| line.get(i + 1..).is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()));
    let digit_before = |i: usize| line.get(..i).is_some_and(|r| r.ends_with(|c: char| c.is_ascii_digit()));
    let mut all = Vec::new();
    let mut start = 0;
    for (i, c) in line.char_indices() {
        if matches!(c, '\t' | '|') || c == ',' && !(digit_before(i) && digit_after(i)) {
            all.push(line[start..i].trim());
            start = i + 1;
        }
    }
    all.push(line[start..].trim());
    all.retain(|p| !p.is_empty());
    all
}

/// The colon after the name, not the one in 1:30.
fn name_end(line: &str) -> Option<usize> {
    line.char_indices().find_map(|(i, c)| {
        let time = line[..i].ends_with(|c: char| c.is_ascii_digit()) && line[i + c.len_utf8()..].starts_with(|c: char| c.is_ascii_digit());
        (c == ':' && !time).then_some(i)
    })
}

/// "Heater: 1500 W": the name and the rest.
pub fn named<'a>(field: &str, text: &'a str) -> Result<(&'a str, &'a str), String> {
    let text = cleaned(field, text)?;
    let Some(end) = name_end(text) else { return Ok(("", text)) };
    let name = checked_name(field, text[..end].trim())?;
    if counted(name).1.is_some() {
        return Err(format!("{field}: \"{}\" has a number of appliances in the name. Enter it in quantity.", shorten(name)));
    }
    Ok((name, text[end + 1..].trim()))
}

fn checked_name<'a>(place: &str, name: &'a str) -> Result<&'a str, String> {
    if name.chars().count() > crate::MAX_NAME {
        return Err(format!("{place}: the name is too long. At most {} characters are possible.", crate::MAX_NAME));
    }
    Ok(name)
}

/// "2 x Lamp" and "Lamp x2": the name and the count as typed.
fn counted(name: &str) -> (&str, Option<&str>) {
    let cross = |c: char| matches!(c, 'x' | 'X' | '\u{d7}');
    let digits = name.find(|c: char| !c.is_ascii_digit()).unwrap_or(name.len());
    if digits > 0 {
        if let Some(rest) = name[digits..].trim_start().strip_prefix(cross).filter(|r| r.starts_with(char::is_whitespace)) {
            return (rest.trim(), Some(&name[..digits]));
        }
    }
    let head = name.trim_end_matches(|c: char| c.is_ascii_digit());
    if head.len() < name.len() {
        if let Some(rest) = head.trim_end().strip_suffix(cross).filter(|r| r.ends_with(char::is_whitespace)) {
            return (rest.trim(), Some(&name[head.len()..]));
        }
    }
    (name, None)
}

const LINE_EXAMPLE: &str = "\"TV: 100 W, 5 h\"";

/// One appliance per line.
pub fn appliances(text: &str, notes: &mut Vec<String>) -> Result<Vec<Appliance>, String> {
    if text.len() > crate::MAX_LIST_BYTES {
        return Err(format!("more_appliances is too long. At most {} bytes are possible.", crate::MAX_LIST_BYTES));
    }
    let mut all = Vec::new();
    for (i, line) in text.split(['\n', '\r', ';']).map(str::trim).filter(|l| !l.is_empty()).enumerate() {
        if i == crate::MAX_LINES {
            return Err(format!("more_appliances has too many lines. At most {} appliances are possible.", crate::MAX_LINES));
        }
        all.push(appliance(&format!("more_appliances, line {}", i + 1), line, notes)?);
    }
    Ok(all)
}

fn appliance(place: &str, line: &str, notes: &mut Vec<String>) -> Result<Appliance, String> {
    let shown = shorten(line);
    // A list with bullets.
    let line = ["- ", "* ", "\u{2022} ", "\u{2013} "].iter().find_map(|b| line.strip_prefix(b)).unwrap_or(line).trim_start();
    let (mut name, rest) = match name_end(line) {
        Some(i) => (line[..i].trim(), &line[i + 1..]),
        None => ("", line),
    };
    let mut found: [Option<&str>; 5] = [None; 5];
    for (i, text) in pieces(rest).into_iter().enumerate() {
        let slot = match part(text) {
            Some(Part::Power) => 0,
            Some(Part::Hours) => 1,
            Some(Part::Days) => 2,
            Some(Part::Duty) => 3,
            Some(Part::Quantity) => 4,
            Some(Part::Bare) => return Err(format!("{place}: {} has no unit. Write each value with its unit, such as {LINE_EXAMPLE}, and a number of appliances as x2.", shorten(text))),
            None if i == 0 && name.is_empty() => {
                name = text;
                continue;
            }
            None => return Err(format!("{place}: \"{}\" was not understood. Put commas between the values, such as \"Fridge: 150 W, 24 h, 33%\" or \"Lamps: 10 W, 5 h, x6, 5/week\".", shorten(text))),
        };
        if found[slot].replace(text).is_some() {
            return Err(format!("{place}: \"{shown}\" has the same kind of value twice, such as two powers. Put each appliance on its own line, with a colon after its name."));
        }
    }
    let (name, count) = counted(name);
    if count.is_some() && found[4].is_some() {
        return Err(format!("{place}: \"{shown}\" has two quantities. Leave one out."));
    }
    let at = |what: &str| format!("{place}, {what}");
    let quantity = quantity(&at("quantity"), count.or(found[4]).unwrap_or(""), notes)?;
    let power = power(&at("power"), found[0].unwrap_or(""), true, notes)?
        .ok_or_else(|| format!("{place}: \"{shown}\" has no power. Write it like {LINE_EXAMPLE}."))?;
    let hours = hours(&at("hours"), found[1].unwrap_or(""), notes)?;
    let no_time = || format!("{place}: \"{shown}\" has no time per day. Write it like {LINE_EXAMPLE}.");
    if hours.is_none() && power.needs_time() {
        return Err(no_time());
    }
    // "3 lamps: 10 W" can be three, or all of them together.
    let leading = name.find(|c: char| !c.is_ascii_digit()).unwrap_or(0);
    let is_size = name[leading..].trim_start().split(' ').next().is_some_and(|w| matches!(w.to_lowercase().as_str(), "inch" | "in" | "cm" | "l" | "litre" | "liter" | "gal" | "gallon" | "kg" | "cu" | "ft" | "ton" | "btu" | "door"));
    if quantity.is_none() && !is_size && name[leading..].starts_with(' ') && name[..leading].parse::<u32>().is_ok_and(|n| n > 1) && part(name).is_none() {
        let n = &name[..leading];
        notes.push(format!("{place}: \"{}\" was counted as one appliance. If the values are for each of {n}, write \"{n} x{}\".", shorten(name), shorten(&name[leading..])));
    }
    let name = checked_name(place, name)?;
    let days = days(&at("days_of_use"), found[2].unwrap_or(""), notes)?;
    check_fraction(place, found[3].unwrap_or(""), days.is_some(), notes)?;
    let duty = duty_cycle(&at("duty_cycle"), found[3].unwrap_or(""), notes)?;
    new_appliance(&at("power"), name.to_string(), quantity, power, hours, days, duty, notes).ok_or_else(no_time)
}

/// Fills in the defaults, and says what an energy label makes useless. None if a power in
/// watts has no time in use: there is no default for that.
#[allow(clippy::too_many_arguments)]
pub fn new_appliance(field: &str, name: String, quantity: Option<f64>, power: Power, hours: Option<f64>, days: Option<f64>, duty: Option<f64>, notes: &mut Vec<String>) -> Option<Appliance> {
    let quantity = quantity.unwrap_or(1.0);
    if let Power::Label(_) = power {
        let unused: Vec<&str> = [(hours.is_some_and(|h| h != 24.0), "hours of use"), (days.is_some_and(|d| d != DAYS_PER_YEAR), "days of use"), (duty.is_some_and(|d| d != 100.0), "duty cycle")]
            .into_iter()
            .filter_map(|(given, what)| given.then_some(what))
            .collect();
        if !unused.is_empty() {
            notes.push(format!("{field}: a value in kWh already includes the time in use, so these were not used: {}.", unused.join(", ")));
        }
        return Some(Appliance { name, quantity, power, hours: 24.0, days: DAYS_PER_YEAR, duty: None });
    }
    Some(Appliance { name, quantity, power, hours: hours?, days: days.unwrap_or(DAYS_PER_YEAR), duty })
}
