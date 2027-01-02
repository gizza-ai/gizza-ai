//! Reads the fields. Text with two plausible readings is an error that shows how to
//! write each of them; the result repeats every value as it was read.

/// Per field.
pub const MAX_CHARS: usize = 200;
/// Per amount, in whole currency units.
pub const MAX_AMOUNT: f64 = 1e12;
/// Amounts joined with + in one field.
pub const MAX_PARTS: usize = 20;
/// A plain down payment up to this could be a percentage.
const PERCENT_LIKE: f64 = 100.0;
/// A plain mortgage insurance rate below this could be a fraction, such as 0.005 for 0.5%.
const SMALL_PMI: f64 = 0.1;
/// A plain interest rate above this gets a note: 65 may be meant as 6.5.
const HIGH_RATE: f64 = 25.0;

/// Shown without decimals.
const NO_DECIMALS: &str = "BIF CLP COP DJF GNF HUF IDR IRR ISK JPY KHR KMF KRW LAK LBP MGA MMK PYG RWF TZS UGX UZS VND VUV XAF XOF XPF";
const OTHERS: &str = "AED AFN ALL AMD ANG AOA ARS AUD AWG AZN BAM BBD BDT BGN BHD BMD BND BOB BRL BSD BTN BWP BYN BZD CAD CDF CHF CNY CRC CUP CVE CZK DKK DOP DZD EGP ERN ETB EUR FJD FKP GBP GEL GHS GIP GMD GTQ GYD HKD HNL HTG ILS INR IQD JMD JOD KES KGS KWD KYD KZT LKR LRD LSL LYD MAD MDL MKD MNT MOP MRU MUR MVR MWK MXN MYR MZN NAD NGN NIO NOK NPR NZD OMR PAB PEN PGK PHP PKR PLN QAR RON RSD RUB SAR SBD SCR SDG SEK SGD SHP SLE SOS SRD SSP STN SVC SYP SZL THB TJS TMT TND TOP TRY TTD TWD UAH USD UYU VES WST XCD YER ZAR ZMW";
const SIGNS: [&str; 30] = [
    "US$", "CA$", "AU$", "NZ$", "HK$", "A$", "C$", "R$", "S$", "$", "€", "£", "¥", "₹", "₩", "₫", "₺", "₽", "₴", "₪", "₱", "฿", "₦", "₵", "₡", "Rs", "zł", "Kč", "kr", "Ft",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Currency {
    /// A sign, or a code in capitals.
    pub unit: String,
    pub decimals: usize,
    pub after: bool,
}

/// The first currency that was written; all others must be the same.
#[derive(Default)]
pub struct Context {
    pub currency: Option<Currency>,
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Period {
    Year,
    Month,
    Week,
    TwoWeeks,
}

impl Period {
    fn per_month(self, amount: f64) -> f64 {
        match self {
            Period::Year => amount / 12.0,
            Period::Month => amount,
            Period::Week => amount * 52.0 / 12.0,
            Period::TwoWeeks => amount * 26.0 / 12.0,
        }
    }
}

/// Money, or a part of the price in percent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cost {
    /// For property tax and insurance: per month.
    Amount(f64),
    /// For property tax and insurance: per year.
    Percent(f64),
}

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Up to 6 decimals, without zeros at the end.
pub fn plain(v: f64) -> String {
    let s = format!("{v:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn currency(text: &str) -> Option<Currency> {
    let text = match text.to_lowercase().as_str() {
        "dollar" | "dollars" => "$",
        "euro" | "euros" => "€",
        "pound" | "pounds" => "£",
        "rs." => "Rs",
        "kr." => "kr",
        _ => text,
    };
    if let Some(sign) = SIGNS.iter().find(|s| s.to_lowercase() == text.to_lowercase()) {
        let after = matches!(*sign, "₫" | "₽" | "₴" | "zł" | "Kč" | "kr" | "Ft");
        return Some(Currency { unit: sign.to_string(), decimals: if matches!(*sign, "₩" | "₫" | "Ft") { 0 } else { 2 }, after });
    }
    let code = text.to_ascii_uppercase();
    let listed = |list: &str| code.len() == 3 && list.split(' ').any(|c| c == code);
    let decimals = if listed(NO_DECIMALS) { 0 } else if listed(OTHERS) { 2 } else { return None };
    Some(Currency { unit: code, decimals, after: false })
}

/// The code for signs that stand for one currency. A plain $ next to USD is a US dollar.
fn iso(unit: &str) -> &str {
    match unit {
        "$" | "US$" => "USD",
        "C$" | "CA$" => "CAD",
        "A$" | "AU$" => "AUD",
        "NZ$" => "NZD",
        "HK$" => "HKD",
        "S$" => "SGD",
        "R$" => "BRL",
        "€" => "EUR",
        "£" => "GBP",
        "₹" => "INR",
        "₩" => "KRW",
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

/// What stands before the number, the number as typed, and what follows it.
struct Pieces<'a> {
    before: &'a str,
    typed: &'a str,
    after: String,
}

fn pieces<'a>(field: &str, text: &'a str, example: &str) -> Result<Pieces<'a>, String> {
    let shown = shorten(text);
    let digit = text.find(|c: char| c.is_ascii_digit()).ok_or_else(|| format!("{field}: \"{shown}\" has no number. Enter it like this: {example}."))?;
    // ".5" and ",5" start at the mark, "Rs.500" does not.
    let start = match text[..digit].chars().next_back() {
        Some(c @ ('.' | ',')) if !text[..digit].to_lowercase().ends_with("rs.") => digit - c.len_utf8(),
        _ => digit,
    };
    let (before, rest) = text.split_at(start);
    if before.contains('(') {
        return Err(format!("{field}: \"{shown}\" could be a negative amount or one in brackets. Enter it without brackets."));
    }
    if before.contains(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter 0 or more, such as {example}."));
    }
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '\'' | '\u{2019}') || is_group_space(c))).unwrap_or(rest.len());
    let typed = rest[..end].trim_end_matches(is_group_space);
    let after = rest[typed.len()..].trim().to_lowercase().replace("/ ", "/").replace(" /", "/");
    let next_digit = |s: &str| s.trim_start().starts_with(|c: char| c.is_ascii_digit());
    if next_digit(&after) {
        return Err(format!("{field}: \"{shown}\" could be one number or several. Write one number without spaces, such as {example}{}.", if can_add(field) { ", and put + between several" } else { "" }));
    }
    let followed = |mark: char| after.strip_prefix(mark).is_some_and(next_digit);
    let range = after.starts_with(is_minus) && next_digit(after.trim_start_matches(is_minus)) || after.starts_with("to ") || after.starts_with("or ") || after.contains("k-");
    if range || followed('/') || followed('x') || after.starts_with(['*', '×', '~', '+']) {
        return Err(format!("{field}: \"{shown}\" is a range or a calculation. Enter one value, such as {example}."));
    }
    Ok(Pieces { before: before.trim().trim_start_matches('+').trim(), typed, after })
}

fn can_add(field: &str) -> bool {
    matches!(field, "income" | "monthly_debts")
}

/// How to read one comma or point with three digits after it.
#[derive(Clone, Copy, PartialEq)]
enum Three {
    /// Percentages and years: 6.125.
    Decimals,
    /// Money: 1,500 is 1500, and 1.500 is refused.
    Money,
    /// Before a k both are refused.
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
            if three == Three::Money && last == ',' {
                return value(&format!("{whole}{last_group}"), "");
            }
            let k = if three == Three::Refuse { "k" } else { "" };
            return Err(format!("{field}: {typed}{k} could be {whole}{last_group}{k} or {shown}{k}. Write {whole}{last_group}{k} for the first, or {shown}0{k} for the second."));
        }
        if last == ',' {
            // 90,0000 is a slip, not a decimal comma.
            if three != Three::Decimals && last_group.len() > 2 && !whole.is_empty() && !whole.starts_with('0') {
                return Err(bad());
            }
            notes.push(format!("{field}: {typed} was read as {shown}, with a decimal comma."));
        }
        return value(whole, &last_group);
    }
    // With two kinds of separator, the last one is the decimal mark: 1.234,50.
    let has_fraction = is_point && marks[..marks.len() - 1].iter().all(|m| *m != last);
    let grouped = if has_fraction { &groups[..groups.len() - 1] } else { &groups[..] };
    let group_marks = if has_fraction { &marks[..marks.len() - 1] } else { &marks[..] };
    let first = &grouped[0];
    let one_kind = group_marks.iter().all(|m| *m == group_marks[0]);
    let threes = grouped[1..].iter().all(|g| g.len() == 3);
    // 12,00,000 is 12 lakh in India.
    let lakhs = group_marks[0] == ',' && first.len() < 3 && grouped[grouped.len() - 1].len() == 3 && grouped[1..grouped.len() - 1].iter().all(|g| g.len() == 2);
    if !one_kind || first.is_empty() || first.len() > 3 || first.starts_with('0') || !(threes || lakhs) || has_fraction && last_group.is_empty() {
        return Err(bad());
    }
    value(&grouped.concat(), if has_fraction { &last_group } else { "" })
}

/// "k/month" gives "k" and Month.
fn period(text: &str) -> (&str, Option<Period>) {
    let whole = [
        ("every two weeks", Period::TwoWeeks), ("every 2 weeks", Period::TwoWeeks), ("/2 weeks", Period::TwoWeeks), ("per fortnight", Period::TwoWeeks), ("fortnightly", Period::TwoWeeks),
        ("bi-weekly", Period::TwoWeeks), ("biweekly", Period::TwoWeeks),
        ("yearly", Period::Year), ("annually", Period::Year), ("annual", Period::Year), ("p.a.", Period::Year), ("pa", Period::Year),
        ("monthly", Period::Month), ("p.m.", Period::Month), ("weekly", Period::Week),
    ];
    for (word, p) in whole {
        if let Some(rest) = text.strip_suffix(word) {
            return (rest.trim_end(), Some(p));
        }
    }
    let words = [
        ("year", Period::Year), ("yr", Period::Year), ("annum", Period::Year), ("month", Period::Month), ("mo", Period::Month), ("mth", Period::Month), ("week", Period::Week), ("wk", Period::Week),
    ];
    for (word, p) in words {
        let Some(rest) = text.strip_suffix(word).or_else(|| text.strip_suffix('.').and_then(|t| t.strip_suffix(word))) else { continue };
        let rest = rest.trim_end();
        for link in ["/", "per", "each", "every", "a"] {
            if let Some(left) = rest.strip_suffix(link) {
                if link == "/" || left.is_empty() || left.ends_with([' ', '%']) {
                    return (left.trim_end(), Some(p));
                }
            }
        }
        if rest.is_empty() || rest.len() < text.len() - word.len() {
            return (rest, Some(p));
        }
    }
    for (letter, p) in [("/y", Period::Year), ("/m", Period::Month), ("/w", Period::Week)] {
        if let Some(rest) = text.strip_suffix(letter) {
            return (rest.trim_end(), Some(p));
        }
    }
    (text, None)
}

/// One value with everything that was written around it.
struct Item {
    value: f64,
    percent: bool,
    period: Option<Period>,
    /// Has a currency or a k, so it can only be money.
    money: bool,
    /// The number, with its currency and k, for messages.
    typed: String,
}

fn item(field: &str, text: &str, example: &str, rate: bool, context: &mut Context) -> Result<Item, String> {
    let shown = shorten(text);
    let Pieces { before, typed, after } = pieces(field, text, example)?;
    let mut after = after.as_str();
    if field == "income" {
        if ["net", "after tax", "after-tax", "take-home", "take home"].iter().any(|w| after.contains(w)) {
            return Err(format!("income: \"{shown}\" is income after tax. The debt-to-income limits count income before tax, so enter that, such as {example}."));
        }
        for word in ["before taxes", "before tax", "pre-tax", "pretax", "gross"] {
            after = after.strip_suffix(word).map_or(after, str::trim_end);
        }
    }
    if field == "interest_rate" {
        after = after.strip_suffix("fixed").map_or(after, str::trim_end);
        if let Some(r) = after.strip_suffix("apr") {
            after = r.trim_end();
            context.notes.push("interest_rate: an APR includes fees. The interest rate of the loan is usually a little lower, so use that if you know it.".into());
        }
    }
    if ["semi-monthly", "semimonthly", "bimonthly", "bi-monthly", "twice a month", "hour", "hr", "/h", "day", "daily", "quarter"].iter().any(|w| after.contains(w)) {
        return Err(format!("{field}: \"{shown}\" is for a period this field does not take. Work out the amount for a year or a month, such as {example}."));
    }
    let (rest, period) = period(after);
    let mut rest = rest.trim_end_matches([',', ';']).trim();
    if after.ends_with("biweekly") || after.ends_with("bi-weekly") {
        context.notes.push(format!("{field}: biweekly was read as every two weeks, 26 times a year."));
    }
    let percent = if let Some(r) = ["%", "percent", "pct"].iter().find_map(|p| rest.strip_prefix(p)) {
        rest = r.trim();
        // "20% down" and "1.2% of the price".
        if matches!((field, rest), ("down_payment", "down" | "of price" | "of the price" | "of the home price") | ("property_tax" | "home_insurance", "of price" | "of the price" | "of the home price" | "of home price")) {
            rest = "";
        }
        true
    } else {
        false
    };
    let mut thousand = false;
    if !percent && currency(rest).is_none() {
        if let Some(r) = rest.strip_prefix('k') {
            if r.trim().is_empty() || currency(r.trim()).is_some() {
                thousand = true;
                rest = r.trim();
            }
        }
        if matches!(rest, "m" | "mm" | "mil" | "mio" | "million" | "lakh" | "crore") {
            return Err(format!("{field}: \"{shown}\" is shortened in a way this field does not read. Write the number out, such as 1500000; only k for thousand is possible."));
        }
    }
    let found = match (before, rest) {
        ("", "") => None,
        ("", unit) | (unit, "") => Some(currency(unit).ok_or_else(|| format!("{field}: \"{shown}\" could not be read because of \"{}\". Enter it like this: {example}.", shorten(unit)))?),
        _ => return Err(format!("{field}: \"{shown}\" could not be read. Enter it like this: {example}.")),
    };
    if percent && found.is_some() {
        return Err(format!("{field}: \"{shown}\" has both a currency and a percent sign. Write one of them, such as {example}."));
    }
    let three = match () {
        _ if percent || rate => Three::Decimals,
        _ if thousand => Three::Refuse,
        _ => Three::Money,
    };
    let value = number(field, typed, three, &mut context.notes)? * if thousand { 1000.0 } else { 1.0 };
    if value > MAX_AMOUNT {
        return Err(format!("{field} is too large. At most {} is possible.", plain(MAX_AMOUNT)));
    }
    let money = found.is_some() || thousand;
    let k = if thousand { "k" } else { "" };
    let written = match &found {
        Some(c) if c.after => format!("{typed}{k} {}", c.unit),
        Some(c) if c.unit.len() == 3 && c.unit.is_ascii() && !c.unit.contains('$') => format!("{} {typed}{k}", c.unit),
        Some(c) => format!("{}{typed}{k}", c.unit),
        None => format!("{typed}{k}"),
    };
    if let Some(new) = found {
        match &context.currency {
            Some(old) if iso(&old.unit) != iso(&new.unit) => {
                return Err(format!("{field} is in {}, but another amount is in {}. Convert them to one currency and write it the same way everywhere, or leave it out.", new.unit, old.unit));
            }
            Some(_) => {}
            None => context.currency = Some(new),
        }
    }
    Ok(Item { value, percent, period, money, typed: written })
}

/// Trimmed, None if empty, and refused above the size limit.
fn cleaned<'a>(field: &str, text: &'a str) -> Result<Option<&'a str>, String> {
    let text = text.trim();
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible."));
    }
    Ok((!text.is_empty()).then_some(text))
}

fn is_none(text: &str) -> bool {
    matches!(text.to_lowercase().as_str(), "none" | "no")
}

/// The sum of the amounts per month. `default` is the period of an amount without one.
fn monthly(field: &str, text: &str, example: &str, default: Option<Period>, context: &mut Context) -> Result<f64, String> {
    // A plus at the start is a sign.
    let parts: Vec<&str> = text.strip_prefix('+').unwrap_or(text).split('+').map(str::trim).collect();
    if parts.len() > 1 && !can_add(field) {
        return Err(format!("{field}: \"{}\" is a sum. Enter one value, such as {example}.", shorten(text)));
    }
    if parts.len() > MAX_PARTS {
        return Err(format!("{field} has {} amounts. At most {MAX_PARTS} can be added here, so add some of them first.", parts.len()));
    }
    let mut total = 0.0;
    for part in parts {
        if part.is_empty() {
            return Err(format!("{field}: \"{}\" has nothing on one side of a +. Enter it like this: {example}.", shorten(text)));
        }
        let i = item(field, part, example, false, context)?;
        if i.percent {
            return Err(format!("{field}: \"{}\" is a percentage. Enter an amount of money, such as {example}.", shorten(part)));
        }
        let Some(period) = i.period.or(default) else {
            return Err(format!("{field}: {} could be per year or per month. Write {0}/year or {0}/month.", shorten(&i.typed)));
        };
        total += period.per_month(i.value);
    }
    if total > MAX_AMOUNT {
        return Err(format!("{field} is too large. At most {} a month is possible.", plain(MAX_AMOUNT)));
    }
    Ok(total)
}

/// Per month, before tax.
pub fn income(text: &str, context: &mut Context) -> Result<Option<f64>, String> {
    let Some(text) = cleaned("income", text)? else { return Ok(None) };
    let value = monthly("income", text, "90000/year or 7500/month", None, context)?;
    if value <= 0.0 {
        return Err("income must be more than 0. Enter it like this: 90000/year or 7500/month.".into());
    }
    Ok(Some(value))
}

/// Debts and HOA fees: a plain number is per month.
pub fn per_month(field: &str, text: &str, context: &mut Context) -> Result<Option<f64>, String> {
    let Some(text) = cleaned(field, text)? else { return Ok(None) };
    if is_none(text) {
        return Ok(Some(0.0));
    }
    monthly(field, text, if field == "hoa_fees" { "150" } else { "500, or 350 + 150" }, Some(Period::Month), context).map(Some)
}

fn percent_in_range(field: &str, value: f64, (min, max): (f64, f64)) -> Result<f64, String> {
    if (min..=max).contains(&value) {
        return Ok(value);
    }
    Err(format!("{field} must be from {}% to {}%, not {}%.", plain(min), plain(max), plain(value)))
}

pub fn down_payment(text: &str, context: &mut Context) -> Result<Option<Cost>, String> {
    const FIELD: &str = "down_payment";
    let Some(text) = cleaned(FIELD, text)? else { return Ok(None) };
    if is_none(text) {
        return Ok(Some(Cost::Amount(0.0)));
    }
    let i = item(FIELD, text, "60000 or 20%", false, context)?;
    if i.period.is_some() {
        return Err(format!("{FIELD}: \"{}\" is for a period. Enter the whole down payment, such as 60000 or 20%.", shorten(text)));
    }
    if i.percent {
        return percent_in_range(FIELD, i.value, crate::DOWN_PERCENT).map(|v| Some(Cost::Percent(v)));
    }
    if !i.money && i.value > 0.0 && i.value < 1.0 {
        return Err(format!("{FIELD}: {} could be a part of the price or an amount. Write {}% for that part of the price, or enter the whole amount.", i.typed, plain(i.value * 100.0)));
    }
    if !i.money && i.value > 0.0 && i.value <= PERCENT_LIKE {
        return Err(format!("{FIELD}: {} could be a percentage of the price or an amount. Write {0}% for the percentage, or {0}k for thousands.", i.typed));
    }
    Ok(Some(Cost::Amount(i.value)))
}

/// Property tax and insurance.
pub fn yearly_cost(field: &str, text: &str, context: &mut Context) -> Result<Option<Cost>, String> {
    let Some(text) = cleaned(field, text)? else { return Ok(None) };
    if is_none(text) {
        return Ok(Some(Cost::Amount(0.0)));
    }
    let example = if field == "property_tax" { "1.1% or 4800/year" } else { "0.5% or 1800/year" };
    let i = item(field, text, example, false, context)?;
    if i.percent {
        if i.period.is_some_and(|p| p != Period::Year) {
            return Err(format!("{field}: \"{}\" is not a yearly percentage. Enter the percentage of the home price per year, such as {example}.", shorten(text)));
        }
        return percent_in_range(field, i.value, (0.0, crate::MAX_COST_PERCENT)).map(|v| Some(Cost::Percent(v)));
    }
    if i.value == 0.0 {
        return Ok(Some(Cost::Amount(0.0)));
    }
    let Some(period) = i.period else {
        let percent = if !i.money && i.value <= crate::MAX_COST_PERCENT { format!("{0}% for a part of the home price, or ", i.typed) } else { String::new() };
        return Err(format!("{field}: {} could be read in several ways. Write {percent}{0}/year or {0}/month for an amount.", i.typed));
    };
    Ok(Some(Cost::Amount(period.per_month(i.value))))
}

/// A percentage. A plain number between 0 and `unclear` could be a fraction.
fn rate(field: &str, text: &str, example: &str, range: (f64, f64), unclear: f64, context: &mut Context) -> Result<f64, String> {
    let i = item(field, text, example, true, context)?;
    if i.money {
        return Err(format!("{field}: \"{}\" is an amount of money. Enter a percentage, such as {example}.", shorten(text)));
    }
    if i.period.is_some_and(|p| p != Period::Year) {
        return Err(format!("{field}: \"{}\" is not for a year. Enter the yearly percentage, such as {example}.", shorten(text)));
    }
    if !i.percent && i.value > 0.0 && i.value < unclear {
        let as_part = i.value * 100.0;
        let second = if as_part <= range.1 { format!(", or {}% for the second", plain(as_part)) } else { String::new() };
        return Err(format!("{field}: {} could be {0}% or {}%. Write {0}% for the first{second}.", i.typed, plain(as_part)));
    }
    if field == "interest_rate" && !i.percent && i.value > HIGH_RATE && i.value <= range.1 {
        context.notes.push(format!("interest_rate: {} was read as {0}% a year. Check the decimal point.", i.typed));
    }
    percent_in_range(field, i.value, range)
}

pub fn interest_rate(text: &str, context: &mut Context) -> Result<Option<f64>, String> {
    let Some(text) = cleaned("interest_rate", text)? else { return Ok(None) };
    rate("interest_rate", text, "6.5%", (0.0, crate::MAX_INTEREST), 1.0, context).map(Some)
}

/// Yearly, of the loan.
pub fn pmi_rate(text: &str, context: &mut Context) -> Result<Option<f64>, String> {
    let Some(text) = cleaned("pmi_rate", text)? else { return Ok(None) };
    if is_none(text) {
        return Ok(Some(0.0));
    }
    rate("pmi_rate", text, "0.5%", (0.0, crate::MAX_PMI), SMALL_PMI, context).map(Some)
}

/// None if there is no such limit; `default` if the field is empty.
pub fn limit(field: &str, text: &str, default: f64, context: &mut Context) -> Result<Option<f64>, String> {
    let Some(text) = cleaned(field, text)? else { return Ok(Some(default)) };
    if is_none(text) {
        return match field {
            "front_end_limit" => Ok(None),
            _ => Err(format!("{field} cannot be left out. Enter a percentage, such as {}%.", plain(default))),
        };
    }
    // 1 can be 1% or, as a fraction, 100%.
    rate(field, text, &format!("{}%", plain(default)), crate::LIMIT_RANGE, 1.000001, context).map(Some)
}

/// In months.
pub fn loan_term(text: &str, context: &mut Context) -> Result<u32, String> {
    const FIELD: &str = "loan_term";
    let Some(text) = cleaned(FIELD, text)? else { return Ok(crate::DEFAULT_YEARS * 12) };
    let shown = shorten(text);
    let example = "30 years or 180 months";
    if text.to_lowercase().contains("arm") {
        return Err(format!("{FIELD}: \"{shown}\" is a loan with a rate that changes. This tool counts a fixed rate, so enter the whole term, such as {example}."));
    }
    let Pieces { before, typed, after } = pieces(FIELD, text, example)?;
    let unit = after.trim_end_matches("fixed").trim().trim_start_matches(is_minus).trim();
    let per_year = match unit {
        _ if !before.is_empty() => 0.0,
        "" | "y" | "yr" | "yrs" | "year" | "years" => 12.0,
        "m" | "mo" | "mos" | "month" | "months" => 1.0,
        _ => 0.0,
    };
    if per_year == 0.0 {
        return Err(format!("{FIELD}: \"{shown}\" could not be read. Enter it like this: {example}."));
    }
    let months = number(FIELD, typed, Three::Decimals, &mut context.notes)? * per_year;
    let (min, max) = crate::YEARS_RANGE;
    if !((min * 12) as f64..=(max * 12) as f64).contains(&months) {
        let hint = if unit.is_empty() && (12.0..=(max * 12) as f64).contains(&(months / 12.0)) { format!(" For months write {typed} months.") } else { String::new() };
        return Err(format!("{FIELD} must be from {min} to {max} years, not {shown}.{hint}"));
    }
    if (months - months.round()).abs() > 1e-6 {
        return Err(format!("{FIELD}: {shown} is not a whole number of months. Enter it like this: {example}."));
    }
    Ok(months.round() as u32)
}
