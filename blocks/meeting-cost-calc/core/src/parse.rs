//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.

/// Per field, and per line of other_attendees.
pub const MAX_CHARS: usize = 100;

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

impl Currency {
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

/// One currency for all amounts; the more exact name wins, CAD over $.
pub fn same_currency(known: Option<Currency>, next: Option<Currency>) -> Result<Option<Currency>, String> {
    match (known, next) {
        (Some(a), Some(b)) if !a.fits(&b) => Err(format!("The amounts are in different currencies, {} and {}. Nothing is converted here, so enter all of them in one currency.", a.unit, b.unit)),
        (Some(a), Some(b)) => Ok(Some(if a.code.is_empty() { b } else { a })),
        (a, b) => Ok(a.or(b)),
    }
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
    let (unit, code, after) = match SIGNS.iter().find(|(sign, _, _)| *sign == text) {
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

fn is_range(after: &str) -> bool {
    after.starts_with(is_minus) || after.starts_with("to ") || after.starts_with("or ") || after.starts_with('~')
}

/// A whole number in a range, with an optional word such as "people" after it.
pub fn count(field: &str, text: &str, (min, max): (f64, f64), words: &[&str], example: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let unreadable = || format!("{field}: \"{shown}\" could not be read. Enter one whole number, such as {example}.");
    let (before, typed, after) = split(text).ok_or_else(unreadable)?;
    if before.ends_with(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter a whole number, such as {example}."));
    }
    if is_range(after) {
        return Err(format!("{field}: \"{shown}\" is a range. Enter one whole number, such as {example}."));
    }
    if !matches!(before, "" | "+") || !after.is_empty() && !words.contains(&after.to_lowercase().as_str()) {
        let hint = if field == "attendees" { " People with other rates go in other_attendees, such as \"2 x $120/hour\"." } else { "" };
        return Err(unreadable() + hint);
    }
    let value = number(field, typed, Three::Thousands, notes)?;
    if value.fract() != 0.0 || !(min..=max).contains(&value) {
        return Err(format!("{field} must be a whole number from {} to {}, not {}.", plain(min), plain(max), shorten(&plain(value))));
    }
    Ok(Some(value))
}

/// Minutes. None if the field is empty.
pub fn duration(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let lower = text.to_lowercase();
    let shown = shorten(text);
    let unreadable = || format!("{field}: \"{shown}\" could not be read. Enter a length such as 45 min, 1.5 h, 1 h 30 min or 1:30.");
    match lower.as_str() {
        "an hour" | "one hour" | "1 full hour" => return Ok(Some(60.0)),
        "half an hour" | "half hour" => return Ok(Some(30.0)),
        _ => {}
    }
    if lower.starts_with(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter a length such as 45 min."));
    }
    let clock = |s: &str| s.split_once(':').is_some_and(|(h, m)| h.ends_with(|c: char| c.is_ascii_digit()) && m.starts_with(|c: char| c.is_ascii_digit()));
    if clock(&lower) {
        if lower.contains(is_minus) || lower.contains(" to ") || lower.contains("am") || lower.contains("pm") {
            return Err(format!("{field}: \"{shown}\" looks like a time of day. Enter how long it takes, such as 45 min or 1:30 for 1 h 30 min."));
        }
        let text = ["hours", "hour", "hrs", "hr", "h"].iter().find_map(|u| lower.strip_suffix(u)).unwrap_or(&lower).trim_end();
        let (h, m) = text.split_once(':').ok_or_else(unreadable)?;
        let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
        if !digits(h) || !digits(m) || m.len() != 2 || h.len() > 2 {
            return Err(unreadable());
        }
        let (h, m) = (h.parse::<f64>().map_err(|_| unreadable())?, m.parse::<f64>().map_err(|_| unreadable())?);
        if m >= 60.0 {
            return Err(unreadable());
        }
        if h >= 10.0 {
            return Err(format!("{field}: \"{shown}\" could be hours and minutes, minutes and seconds, or a time of day. Write {} h {} min or {} min.", plain(h), plain(m), plain(h)));
        }
        if h + m > 0.0 {
            notes.push(format!("{field}: {shown} was read as {} h {} min.", plain(h), plain(m)));
        }
        return within_time(field, h * 60.0 + m);
    }

    // Pairs of a number and a unit: hours, then minutes.
    let (mut hours, mut minutes) = (None, None);
    let mut rest = lower.as_str();
    while !rest.is_empty() {
        let (before, typed, after) = split(rest).ok_or_else(unreadable)?;
        let joined = hours.is_some() && matches!(before, "," | "and" | "&" | "+");
        if !before.is_empty() && !joined || minutes.is_some() || typed.starts_with([',', '.']) && hours.is_some() {
            return Err(unreadable());
        }
        if is_range(after) {
            return Err(format!("{field}: \"{shown}\" is a range. Enter one length, such as 45 min."));
        }
        let end = after.find(|c: char| !c.is_alphabetic()).unwrap_or(after.len());
        let (word, next) = (&after[..end], after[end..].trim_start_matches('.').trim_start());
        match word {
            "h" | "hr" | "hrs" | "hour" | "hours" if hours.is_none() => {
                let value = number(field, typed, Three::Decimals, notes)?;
                // 1.30 h is also how some people write 1 h 30 min.
                if let Some((whole, fraction)) = typed.split_once(['.', ',']) {
                    if fraction.len() == 2 && !matches!(fraction, "25" | "50" | "00") && fraction < "60" {
                        notes.push(format!("{field}: {typed} h was read as a decimal number, {} min. For {} h {fraction} min write {}:{fraction}.", plain(value * 60.0), if whole.is_empty() { "0" } else { whole }, if whole.is_empty() { "0" } else { whole }));
                    }
                }
                hours = Some(value);
            }
            "m" | "min" | "mins" | "minute" | "minutes" => minutes = Some(number(field, typed, Three::Refuse, notes)?),
            // 1h30
            "" if hours.is_some() && next.is_empty() && typed.len() <= 2 => minutes = Some(number(field, typed, Three::Refuse, notes)?),
            "" if next.is_empty() => {
                let value = number(field, typed, Three::Refuse, notes)?;
                if value > 0.0 && value < BARE_MINUTES {
                    return Err(format!("{field}: {typed} could be minutes or hours. Write {typed} min or {typed} h."));
                }
                if value > 0.0 {
                    notes.push(format!("{field}: {typed} was read as minutes. For hours write {typed} h."));
                }
                minutes = Some(value);
            }
            "d" | "day" | "days" => return Err(format!("{field}: \"{shown}\" is in days. Enter the working hours, such as 8 h for one day.")),
            _ => return Err(unreadable()),
        }
        rest = next;
    }
    if hours.is_some_and(|h: f64| h.fract() != 0.0) && minutes.is_some() {
        return Err(unreadable());
    }
    within_time(field, hours.unwrap_or(0.0) * 60.0 + minutes.unwrap_or(0.0))
}

/// From here a number without a unit is minutes. Below it could be hours.
pub const BARE_MINUTES: f64 = 15.0;

fn within_time(field: &str, minutes: f64) -> Result<Option<f64>, String> {
    let min = if field == "duration" { 1.0 } else { 0.0 };
    if !(min..=crate::MAX_HOURS * 60.0).contains(&minutes) {
        return Err(format!("{field} must be from {} min to {} h.", plain(min), plain(crate::MAX_HOURS)));
    }
    Ok(Some(minutes))
}

/// Percent on top of pay. None if the field is empty.
pub fn overhead(text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let field = "overhead";
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let unreadable = || format!("{field}: \"{shown}\" could not be read. Enter the percentage on top of pay, such as 30%.");
    let (before, typed, after) = split(text).ok_or_else(unreadable)?;
    if before.ends_with(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter 0% or more."));
    }
    if is_range(after) {
        return Err(format!("{field}: \"{shown}\" is a range. Enter one percentage, such as 30%."));
    }
    let times = |s: &str| matches!(s, "x" | "X" | "×");
    let mut value = number(field, typed, Three::Decimals, notes)?;
    let max = crate::MAX_OVERHEAD;
    match (before, after) {
        ("" | "+", "%" | "\u{ff05}" | "percent" | "per cent") => {}
        ("" | "+", "") => {
            if value > 0.0 && value <= 3.0 {
                let share = if value <= 1.0 { value * 100.0 } else { (value - 1.0) * 100.0 };
                return Err(format!("{field}: {typed} could be {typed}% or {}%. Write it with the percent sign.", plain(share)));
            }
        }
        (a, b) if times(a) && b.is_empty() || a.is_empty() && times(b) => {
            if value < 1.0 {
                return Err(format!("{field}: \"{shown}\" is less than the pay itself. A factor must be 1 or more, such as 1.3x for 30% on top."));
            }
            value = (value - 1.0) * 100.0;
            notes.push(format!("{field}: {shown} was read as {}% on top of pay.", plain(value)));
        }
        _ => return Err(unreadable()),
    }
    if value > max {
        return Err(format!("{field} must be from 0% to {}%.", plain(max)));
    }
    if value > 100.0 && !times(after) && !times(before) {
        notes.push(format!("{field}: {}% was added on top of pay, which makes {} times the pay. If you mean {}% of pay in total, enter {}%.", plain(value), plain(1.0 + value / 100.0), plain(value), plain(value - 100.0)));
    }
    Ok(Some(value))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Period {
    Hour,
    Day,
    Week,
    Month,
    Year,
}

impl Period {
    pub fn name(self) -> &'static str {
        match self {
            Self::Hour => "hour",
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rate {
    /// As entered, for this period.
    pub amount: f64,
    pub period: Period,
    pub currency: Option<Currency>,
    /// It had a currency or a period, so it can only be a rate.
    pub marked: bool,
}

/// An amount with everything after it: value, currency, and the words that follow.
struct Amount<'a> {
    before: &'a str,
    typed: &'a str,
    /// "120k"
    thousand: bool,
    /// Written after the number, before the words.
    unit: String,
    words: Vec<String>,
}

fn amount<'a>(field: &str, text: &'a str, example: &str) -> Result<Amount<'a>, String> {
    let shown = shorten(text);
    let invalid = || format!("{field}: \"{shown}\" could not be read. Enter one amount, such as {example}.");
    let (before, typed, after) = split(text).ok_or_else(invalid)?;
    if before.contains(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter 0 or more."));
    }
    let k = after.strip_prefix(['k', 'K']).filter(|r| !r.starts_with(char::is_alphabetic));
    let after = k.unwrap_or(after).trim();
    if is_range(after) {
        return Err(format!("{field}: \"{shown}\" is a range. Enter one amount, such as {example}."));
    }
    if after.contains(|c: char| c.is_ascii_digit()) {
        return Err(invalid() + " Write the number in full, without exponents or sums.");
    }
    let spaced = after.replace('/', " / ");
    let mut words: Vec<String> = spaced.split_whitespace().map(str::to_string).collect();
    let starts_words = |w: &str| matches!(w.to_lowercase().as_str(), "/" | "per" | "a" | "an" | "each" | "p.a." | "pa" | "hourly" | "daily" | "weekly" | "monthly" | "yearly" | "annually" | "annual" | "annum" | "h" | "hr" | "hrs" | "hour" | "hours" | "min" | "minutes" | "total");
    let unit = if words.first().is_some_and(|w| !starts_words(w)) { words.remove(0) } else { String::new() };
    Ok(Amount { before: before.strip_prefix('+').unwrap_or(before).trim(), typed, thousand: k.is_some(), unit, words })
}

fn amount_currency(field: &str, a: &Amount) -> Result<Option<Currency>, String> {
    let known = |s: &str| currency(s).map(Some).ok_or_else(|| format!("{field}: \"{}\" is not a currency or unit this field knows. Enter only the number, or use a sign or code such as $ or EUR.", shorten(s)));
    match (a.before, a.unit.as_str()) {
        ("", "") => Ok(None),
        ("$", code) if code.len() == 3 => known(code),
        ("", s) | (s, "") => known(s),
        (s, word) if currency(s).is_some() => {
            let period = if field == "extra_costs" { "" } else { " Write a period as /hour, /day, /week, /month or /year." };
            Err(format!("{field}: \"{}\" after the amount was not understood. Leave it out.{period}", shorten(word)))
        }
        (s, _) => Err(format!("{field}: \"{}\" was not understood before the amount. Write it as $60 or EUR 60.", shorten(s))),
    }
}

fn amount_value(field: &str, a: &Amount, currency: Option<&Currency>, period: Option<Period>, notes: &mut Vec<String>) -> Result<f64, String> {
    let three = match currency.map(|c| c.decimals) {
        _ if a.thousand => Three::Refuse,
        Some(3) => Three::Refuse,
        Some(0) => Three::Thousands,
        _ if matches!(period, Some(Period::Week | Period::Month | Period::Year)) => Three::Thousands,
        _ => Three::CommaOnly,
    };
    let value = number(field, a.typed, three, notes)? * if a.thousand { 1000.0 } else { 1.0 };
    if value > crate::MAX_MONEY {
        return Err(format!("{field}: the amount must be from 0 to {}.", crate::MAX_MONEY));
    }
    Ok(value)
}

const RATE_EXAMPLE: &str = "$60/hour or $120,000/year";

/// Pay per person. None if it is empty.
pub fn rate(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<Rate>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let a = amount(field, text, RATE_EXAMPLE)?;
    let words: Vec<String> = a.words.iter().map(|w| w.to_lowercase()).collect();
    let linked = words.iter().any(|w| matches!(w.as_str(), "/" | "per" | "a" | "an"));
    let mut period = None;
    for word in &words {
        let found = match word.as_str() {
            "/" | "per" | "a" | "an" | "each" | "person" | "attendee" | "head" => continue,
            "hourly" => Period::Hour,
            "daily" => Period::Day,
            "weekly" => Period::Week,
            "monthly" => Period::Month,
            "yearly" | "annually" | "annual" | "annum" | "p.a." | "pa" => Period::Year,
            "h" | "hr" | "hrs" | "hour" | "hours" if linked => Period::Hour,
            "d" | "day" if linked => Period::Day,
            "w" | "wk" | "week" if linked => Period::Week,
            "mo" | "mth" | "month" if linked => Period::Month,
            "y" | "yr" | "year" if linked => Period::Year,
            "m" => return Err(format!("{field}: \"{shown}\" could be per month or per minute. Write {}/month, or the amount per hour.", a.typed)),
            "min" | "minute" => return Err(format!("{field}: \"{shown}\" is per minute. Multiply it by 60 and enter the amount per hour.")),
            "h" | "hr" | "hrs" | "hour" | "hours" | "minutes" => return Err(format!("{field}: \"{shown}\" is a length of time. Enter what one person costs, such as {RATE_EXAMPLE}.")),
            _ => return Err(format!("{field}: \"{}\" is not a period this field knows. Use /hour, /day, /week, /month or /year, such as {RATE_EXAMPLE}.", shorten(word))),
        };
        if period.replace(found).is_some() {
            return Err(format!("{field}: \"{shown}\" has two periods. Enter one amount, such as {RATE_EXAMPLE}."));
        }
    }
    let currency = amount_currency(field, &a)?;
    let amount = amount_value(field, &a, currency.as_ref(), period, notes)?;
    let k = if a.thousand { "k" } else { "" };
    let (before, typed) = (a.before, a.typed);
    if period.is_none() && amount >= crate::NEEDS_PERIOD {
        return Err(format!("{field}: {shown} could be pay per hour, day, month or year. Write the period, such as {before}{typed}{k}/year or {before}{typed}{k}/hour."));
    }
    if period == Some(Period::Year) && amount > 0.0 && amount < 1000.0 {
        return Err(format!("{field}: {shown} is too little for a year. Write {before}{typed}k/year if you mean thousands, or {before}{typed}/hour."));
    }
    Ok(Some(Rate { amount, period: period.unwrap_or(Period::Hour), marked: currency.is_some() || period.is_some(), currency }))
}

/// A fixed amount per meeting. None if the field is empty.
pub fn extra_costs(text: &str, notes: &mut Vec<String>) -> Result<Option<(f64, Option<Currency>)>, String> {
    let field = "extra_costs";
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let a = amount(field, text, "$150")?;
    if !a.words.is_empty() && a.words != ["total"] && a.words != ["/", "meeting"] && a.words != ["per", "meeting"] {
        return Err(format!("{field}: \"{}\" is not one fixed amount. Enter the total for one meeting, such as $150.", shorten(text)));
    }
    let currency = amount_currency(field, &a)?;
    let value = amount_value(field, &a, currency.as_ref(), None, notes)?;
    Ok(Some((value, currency)))
}

pub struct Group {
    /// Empty if there is none.
    pub label: String,
    pub people: f64,
    pub rate: Rate,
}

const LINE_EXAMPLE: &str = "\"2 x $120/hour\", \"3 engineers at $80/hour\" or \"CEO: 1 x $250,000/year\"";

/// Where "x", "×", "*", "@" or "at" stands: the text before it and after it.
fn at_separator(text: &str) -> Option<(&str, &str)> {
    let mut previous: Option<char> = None;
    for (i, c) in text.char_indices() {
        let starts_word = previous.is_none_or(|p| p.is_whitespace() || p.is_ascii_digit());
        let rest = &text[i + c.len_utf8()..];
        // "x$120", "x 120" and "x120", but not the start of a word.
        let ends_word = |r: &str| !r.starts_with(|n: char| n.is_alphabetic());
        match c {
            '×' | '*' | '@' => return Some((&text[..i], rest)),
            'x' | 'X' if starts_word && ends_word(rest) => return Some((&text[..i], rest)),
            'a' | 'A' if starts_word => {
                if let Some(r) = rest.strip_prefix(['t', 'T']).filter(|r| r.starts_with(char::is_whitespace)) {
                    return Some((&text[..i], r));
                }
            }
            _ => {}
        }
        previous = Some(c);
    }
    None
}

/// One group per line, or separated by semicolons.
pub fn groups(text: &str, notes: &mut Vec<String>) -> Result<Vec<Group>, String> {
    if text.len() > crate::MAX_GROUPS_BYTES {
        return Err(format!("other_attendees is too long. At most {} bytes are possible.", crate::MAX_GROUPS_BYTES));
    }
    let mut groups = Vec::new();
    for (i, line) in text.split(['\n', ';']).map(str::trim).filter(|l| !l.is_empty()).enumerate() {
        if i == crate::MAX_GROUPS {
            return Err(format!("other_attendees has more than {} groups. Put people with the same rate in one group.", crate::MAX_GROUPS));
        }
        let field = format!("other_attendees, group {}", i + 1);
        let line = cleaned(&field, line)?;
        let shown = shorten(line);
        let unreadable = || format!("{field}: \"{shown}\" could not be read. Write the number of people first, then what each costs: {LINE_EXAMPLE}.");
        let (label, body) = match line.split_once(':') {
            Some((label, body)) => (label.trim(), body.trim()),
            None => ("", line),
        };
        let (people, rate_text) = at_separator(body).ok_or_else(unreadable)?;
        let rate_text = rate_text.trim();
        if at_separator(rate_text).is_some() {
            return Err(format!("{field}: \"{shown}\" has more than one group. Put each group on its own line, or a semicolon between them."));
        }
        let people = people.trim();
        let end = people.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '\''))).unwrap_or(people.len());
        let (typed, word) = (&people[..end], people[end..].trim());
        if typed.is_empty() || word.contains(|c: char| c.is_ascii_digit()) {
            return Err(unreadable());
        }
        let label = match (label, word) {
            (l, "" | "people" | "person" | "persons" | "attendees") => l.to_string(),
            ("", w) => w.to_string(),
            (l, w) => format!("{l}, {w}"),
        };
        let people = count(&field, typed, crate::PEOPLE_RANGE, &[], "2", notes)?.ok_or_else(unreadable)?;
        let rate = rate(&field, rate_text, notes)?.ok_or_else(unreadable)?;
        // The other way round has to be a whole number of people too.
        if !rate.marked && label.is_empty() && rate.amount < people && rate.amount >= 1.0 && rate.amount.fract() == 0.0 {
            return Err(format!("{field}: \"{shown}\" could be {} people at {} per hour, or the other way round. Write the people first and add the period, such as {} x {}/hour.", plain(people), plain(rate.amount), plain(rate.amount), plain(people)));
        }
        groups.push(Group { label: shorten(&label), people, rate });
    }
    Ok(groups)
}

/// A choice from a list; None if it is empty.
pub fn choice<T: Copy>(field: &str, text: &str, all: &[(&str, T)]) -> Result<Option<T>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    if let Some((_, value)) = all.iter().find(|(name, _)| *name == text) {
        return Ok(Some(*value));
    }
    let names: Vec<&str> = all.iter().map(|(name, _)| *name).collect();
    let hint = if text.to_lowercase().replace('-', "") == "biweekly" { " Biweekly can mean twice a week (meetings_per_year 104) or every 2 weeks." } else { "" };
    Err(format!("{field}: \"{}\" is not possible.{hint} Use one of: {}. For anything else set meetings_per_year.", shorten(text), names.join(", ")))
}
