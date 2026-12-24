//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.
use crate::MICRO;

/// Per field.
pub const MAX_CHARS: usize = 200;
/// Digits before the decimal point, for each amount and for a sum.
pub const MAX_INT_DIGITS: usize = 12;
pub const MAX_DECIMALS: usize = 6;
/// Parts of a sum.
pub const MAX_PARTS: usize = 20;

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

/// A sum of amounts and percentages.
#[derive(Default)]
pub struct Sum {
    /// In millionths.
    pub amount: i128,
    /// In millionths of a percent.
    pub percent: i128,
    /// The parts as text for the calculation, if there are several or a percentage.
    pub parts: Vec<Part>,
}

pub struct Part {
    pub value: i128,
    pub is_percent: bool,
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

struct Item {
    value: i128,
    is_percent: bool,
    currency: Option<Currency>,
}

fn example(field: &str) -> &'static str {
    match field {
        "expected_units" => "300",
        "variable_cost" => "20, or 40% for a part of the price",
        "fixed_costs" => "18000, or 1200 + 450 for several costs",
        "price" => "49.99",
        _ => "5000",
    }
}

/// One amount, percentage or number of units.
fn item(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Item, String> {
    let shown = shorten(text);
    let invalid = || format!("{field}: \"{shown}\" is not a number this field can use. Enter a number such as {}.", example(field));
    let is_units = field == "expected_units";
    if text.starts_with('(') {
        return Err(format!("{field}: \"{shown}\" could be a negative amount or just an amount in brackets. Enter it without brackets."));
    }
    let first = text.find(|c: char| c.is_ascii_digit() || c == '.' || c == ',').ok_or_else(invalid)?;
    let (before, rest) = text.split_at(first);
    // "Rs.500": this point belongs to the currency.
    let (before, rest) = match rest.strip_prefix('.') {
        Some(r) if before.ends_with("Rs") => (format!("{before}."), r.trim_start()),
        _ => (before.to_string(), rest),
    };
    if before.contains(is_minus) {
        return Err(format!("{field} is negative ({shown}). {}", match field {
            "target_profit" => "Enter the profit you want as 0 or more. Without a target, the break-even point is where profit is 0.",
            "expected_units" => "Enter a number of units of 0 or more.",
            _ => "Enter costs and prices as positive amounts; costs are subtracted for you.",
        }));
    }
    let before = before.trim();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '\'' | '\u{2019}') || is_group_space(c))).unwrap_or(rest.len());
    let (typed, after) = rest.split_at(end);
    let typed_len = typed.trim_end_matches(is_group_space).len();
    let (typed, spaced) = (&typed[..typed_len], typed_len < typed.len() || after.starts_with(char::is_whitespace));
    let after = after.trim();

    if after.starts_with(|c: char| c.is_ascii_digit()) || (after.starts_with([',', '.']) && spaced) {
        let hint = if matches!(field, "fixed_costs" | "variable_cost") { " For several costs, put + between them, such as 1200 + 450." } else { "" };
        return Err(format!("{field}: \"{shown}\" could be one number or several. Write one number without spaces, such as 1500.{hint}"));
    }
    if after.starts_with(|c| is_minus(c) || matches!(c, '*' | '×' | '~')) || after.starts_with("to ") {
        return Err(format!("{field}: \"{shown}\" is a range or a calculation. Enter one value, such as {}.", example(field)));
    }
    let lower = after.to_lowercase();
    if after.contains('/') || lower.split(|c: char| !c.is_alphabetic()).any(|w| matches!(w, "per" | "each" | "month" | "monthly" | "week" | "weekly" | "day" | "daily" | "year" | "yearly" | "hour" | "mo" | "yr")) {
        return Err(format!("{field}: \"{shown}\" says what the amount is for. Enter only the amount. Fixed costs, target profit and expected units must all be for the same period, such as one month; price and variable cost are for one unit."));
    }
    if matches!(lower.as_str(), "c" | "¢" | "p" | "ct" | "cent" | "cents" | "pence") {
        return Err(format!("{field}: \"{shown}\" looks like cents or pence. Write it in the main unit, such as 0.50 for 50 cents."));
    }

    let mut factor = 1;
    let mut is_percent = false;
    let mut unit = after;
    let is_label = is_units && matches!(lower.as_str(), "unit" | "units" | "pcs" | "pieces" | "items");
    if is_label {
        unit = "";
    } else if after == "%" {
        is_percent = true;
        unit = "";
    } else if currency(after, true).is_none() {
        if let Some(r) = after.strip_prefix(['k', 'K']) {
            // KR is more likely kroner than thousands of rand.
            if r.is_empty() || r != "R" && currency(r.trim(), false).is_some() {
                factor = 1000;
                unit = r.trim();
            }
        }
        if after.starts_with(['m', 'M']) && after.chars().all(|c| matches!(c, 'm' | 'M')) {
            return Err(format!("{field}: \"{shown}\" is not clear: M can be a thousand or a million. Write the number out, such as 1500000."));
        }
    }
    if is_percent {
        match field {
            "variable_cost" if before.is_empty() => {}
            "variable_cost" => return Err(format!("{field}: \"{shown}\" has a currency and a % sign. Write either an amount, such as 20, or a percentage of the price, such as 40%.")),
            "target_profit" => return Err(format!("target_profit: \"{shown}\" is a percentage, which could be of revenue or of costs. Enter an amount of money, such as 5000. For a margin of 10% of revenue, leave this empty and add 10% to variable_cost, such as 20 + 10%.")),
            _ => return Err(format!("{field}: \"{shown}\" is a percentage. Enter {}.", if is_units { "a number of units, such as 300" } else { "an amount of money, such as 5000" })),
        }
    }
    let currency = match (before, unit) {
        ("", "") => None,
        ("", u) | (u, "") if is_units => return Err(format!("expected_units: \"{}\" is not needed here. Enter only how many units you expect to sell, such as 300, not their revenue.", shorten(u))),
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
            let gap = is_code || if is_before { text[..first].ends_with(char::is_whitespace) } else { spaced };
            Some(Currency { unit: name, decimals, before: is_before, gap })
        }
        _ => return Err(invalid()),
    };

    let (whole, fraction) = digits(field, typed, factor == 1000, notes)?.ok_or_else(invalid)?;
    let whole = whole.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    if fraction.len() > MAX_DECIMALS {
        return Err(format!("{field}: \"{shown}\" has {} decimals. At most {MAX_DECIMALS} are possible, so round it first.", fraction.len()));
    }
    let too_large = || format!("{field} is too large. At most {MAX_INT_DIGITS} digits before the decimal point are possible.");
    if whole.len() > MAX_INT_DIGITS {
        return Err(too_large());
    }
    let value = format!("0{whole}{fraction:0<MAX_DECIMALS$}").parse::<i128>().map_err(|_| invalid())? * factor;
    if value >= limit() {
        return Err(too_large());
    }
    Ok(Item { value, is_percent, currency })
}

fn limit() -> i128 {
    MICRO * 10_i128.pow(MAX_INT_DIGITS as u32)
}

/// Digits before and after the decimal mark of "1,234.50", "1.234,50", "1'234.50" or
/// "1,23,456". Ok(None) stands for text that is not a number.
fn digits(field: &str, text: &str, thousands: bool, notes: &mut Vec<String>) -> Result<Option<(String, String)>, String> {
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
    let k = if thousands { "k" } else { "" };
    let is_mark = |c: char| c == '.' || c == ',';
    if seps.len() == 1 && is_mark(last) {
        let (whole, rest) = (&groups[0], &groups[1]);
        if rest.is_empty() {
            return Ok(None);
        }
        if rest.len() == 3 && !whole.is_empty() && !whole.starts_with('0') {
            if last == ',' && whole.len() <= 3 {
                notes.push(format!("{field}: {text}{k} was read as {whole}{rest}{k}, with a thousands comma. If you mean {whole}.{rest}{k}, write {whole}.{rest}0{k}."));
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

fn check_length(field: &str, text: &str) -> Result<(), String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible.")),
        None => Ok(()),
    }
}

/// None if the field is empty.
pub fn sum(field: &str, text: &str, context: &mut Context) -> Result<Option<Sum>, String> {
    check_length(field, text)?;
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    // A plus at the start is a sign.
    let pieces: Vec<&str> = text.strip_prefix('+').unwrap_or(text).split('+').map(str::trim).collect();
    if pieces.len() > 1 && !matches!(field, "fixed_costs" | "variable_cost") {
        return Err(format!("{field}: \"{}\" is a sum. Enter one number, such as {}.", shorten(text), example(field)));
    }
    if pieces.len() > MAX_PARTS {
        return Err(format!("{field} has {} parts. At most {MAX_PARTS} can be added up here, so add some of them first.", pieces.len()));
    }
    let mut total = Sum::default();
    for piece in &pieces {
        if piece.is_empty() {
            return Err(format!("{field}: \"{}\" has nothing on one side of a +. Write it like 1200 + 450.", shorten(text)));
        }
        let Item { value, is_percent, currency } = item(field, piece, &mut context.notes)?;
        if let Some(new) = currency {
            match &context.currency {
                Some(old) if iso(&old.unit) != iso(&new.unit) => {
                    return Err(format!("{field} is in {}, but another amount is in {}. Convert them to one currency and write it the same way everywhere, or leave it out.", new.unit, old.unit));
                }
                Some(_) => {}
                None => context.currency = Some(new),
            }
        }
        if is_percent {
            total.percent += value;
        } else {
            total.amount += value;
        }
        total.parts.push(Part { value, is_percent });
    }
    if total.amount >= limit() {
        return Err(format!("{field} is too large. At most {MAX_INT_DIGITS} digits before the decimal point are possible."));
    }
    if total.parts.len() == 1 && total.percent == 0 {
        total.parts.clear();
    }
    Ok(Some(total))
}
