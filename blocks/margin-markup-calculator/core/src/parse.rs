//! Reads one amount of money or one percentage, and notes unclear ones.
use gizza_ai_number_text::{read, shorten};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};

/// Longest text of one field, in characters.
pub const MAX_CHARS: usize = 60;
/// Largest amount of money.
pub const MAX_AMOUNT: i64 = 1_000_000_000_000;
/// Largest margin or markup, in percent, on both sides of zero.
pub const MAX_PERCENT: i64 = 1_000_000;
/// Largest tax rate, in percent.
pub const MAX_TAX: i64 = 1000;
pub const MAX_DECIMALS: usize = 15;

/// One field as it came in.
#[derive(Clone, Copy, Default, Debug)]
pub struct Field<'a> {
    pub text: &'a str,
    /// It was a number and not text, so 1.459 cannot be 1459 with a thousands point.
    pub is_number: bool,
}

impl<'a> From<&'a str> for Field<'a> {
    fn from(text: &'a str) -> Self {
        Field { text, is_number: false }
    }
}

#[derive(Clone, Debug)]
pub struct Value {
    /// The amount, or the share: 2/5 for 40%.
    pub v: BigRational,
    /// Decimals in the input, without zeros at the end.
    pub decimals: usize,
    pub currency: Option<Currency>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Percent {
    Margin,
    Markup,
    Tax,
    Discount,
}

fn hidden(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' | '\u{fe63}' | '\u{ff0d}')
}

pub fn blank(text: &str) -> bool {
    text.chars().all(hidden)
}

fn int(n: i64) -> BigRational {
    BigRational::from(BigInt::from(n))
}

/// `-1234.5` as a fraction.
fn exact(plain: &str) -> Option<BigRational> {
    let (whole, fraction) = plain.split_once('.').unwrap_or((plain, ""));
    let numerator: BigInt = format!("{whole}{fraction}").parse().ok()?;
    Some(BigRational::new(numerator, num_traits::pow(BigInt::from(10), fraction.len())))
}

fn decimals(plain: &str) -> usize {
    plain.split_once('.').map_or(0, |(_, f)| f.trim_end_matches('0').len())
}

/// The currencies that a sign can stand for. Two amounts fit if they have one in common.
pub type Currency = (&'static str, &'static [&'static str]);

const DOLLARS: &[&str] = &["USD", "CAD", "AUD", "NZD", "SGD", "HKD", "MXN", "TWD"];
const CURRENCIES: &[Currency] = &[
    ("US$", &["USD"]), ("CA$", &["CAD"]), ("AU$", &["AUD"]), ("NZ$", &["NZD"]), ("HK$", &["HKD"]), ("NT$", &["TWD"]), ("MX$", &["MXN"]),
    ("A$", &["AUD"]), ("C$", &["CAD"]), ("S$", &["SGD"]), ("R$", &["BRL"]), ("$", DOLLARS),
    ("€", &["EUR"]), ("£", &["GBP"]), ("¥", &["JPY", "CNY"]), ("₹", &["INR"]), ("₩", &["KRW"]), ("₽", &["RUB"]), ("₺", &["TRY"]),
    ("₪", &["ILS"]), ("₫", &["VND"]), ("₴", &["UAH"]), ("₦", &["NGN"]), ("₱", &["PHP"]), ("฿", &["THB"]),
    ("USD", &["USD"]), ("CAD", &["CAD"]), ("AUD", &["AUD"]), ("NZD", &["NZD"]), ("SGD", &["SGD"]), ("HKD", &["HKD"]), ("MXN", &["MXN"]),
    ("TWD", &["TWD"]), ("BRL", &["BRL"]), ("EUR", &["EUR"]), ("GBP", &["GBP"]), ("JPY", &["JPY"]), ("CNY", &["CNY"]), ("RMB", &["CNY"]),
    ("INR", &["INR"]), ("KRW", &["KRW"]), ("RUB", &["RUB"]), ("TRY", &["TRY"]), ("ILS", &["ILS"]), ("VND", &["VND"]), ("UAH", &["UAH"]),
    ("NGN", &["NGN"]), ("PHP", &["PHP"]), ("THB", &["THB"]), ("CHF", &["CHF"]), ("SEK", &["SEK"]), ("NOK", &["NOK"]), ("DKK", &["DKK"]),
    ("PLN", &["PLN"]), ("CZK", &["CZK"]), ("HUF", &["HUF"]), ("RON", &["RON"]), ("ZAR", &["ZAR"]), ("AED", &["AED"]), ("SAR", &["SAR"]),
    ("IDR", &["IDR"]), ("MYR", &["MYR"]), ("PKR", &["PKR"]), ("BDT", &["BDT"]), ("KES", &["KES"]), ("EGP", &["EGP"]),
    ("zł", &["PLN"]), ("Kč", &["CZK"]), ("kr.", &["SEK", "NOK", "DKK"]), ("kr", &["SEK", "NOK", "DKK"]), ("Fr.", &["CHF"]),
    ("Rs.", &["INR", "PKR"]), ("Rs", &["INR", "PKR"]), ("dollars", DOLLARS), ("dollar", DOLLARS), ("euros", &["EUR"]), ("euro", &["EUR"]),
    ("pounds", &["GBP"]), ("pound", &["GBP"]),
];

/// Two amounts can be in the same currency: `$` and `CAD` can, `$` and `€` cannot.
pub fn compatible(a: Currency, b: Currency) -> bool {
    a.1.iter().any(|code| b.1.contains(code))
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Takes a currency off the front or the end.
fn take_currency(text: &str, front: bool) -> (&str, Option<Currency>) {
    for c in CURRENCIES {
        let n = c.0.len();
        let cut = if front { Some(n) } else { text.len().checked_sub(n) };
        let Some((a, b)) = cut.and_then(|i| text.split_at_checked(i)) else { continue };
        let (sign, rest) = if front { (a, b) } else { (b, a) };
        let next = if front { rest.chars().next() } else { rest.chars().next_back() };
        if same(sign, c.0) && !next.is_some_and(char::is_alphabetic) {
            return (rest.trim_matches(hidden), Some(*c));
        }
    }
    (text, None)
}

/// The sign and the rest. (20) is how accountants write -20.
fn take_sign(text: &str) -> (bool, &str) {
    if let Some(inner) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        if !inner.contains(['(', ')', '+']) && !inner.contains(minus) {
            return (true, inner.trim_matches(hidden));
        }
    }
    match text.strip_prefix(minus) {
        // Two signs are left for the number reader to refuse.
        Some(rest) if !rest.trim_start_matches(hidden).starts_with(minus) => (true, rest.trim_matches(hidden)),
        _ => (false, text),
    }
}

fn tidy<'a>(name: &str, field: Field<'a>) -> Result<&'a str, String> {
    let text = field.text.trim_matches(hidden);
    if text.chars().count() > MAX_CHARS {
        return Err(format!("The {name} is longer than {MAX_CHARS} characters. Write one value, such as 1200.50."));
    }
    Ok(text)
}

/// Reads an amount of money such as `$1,200.50`, `1.200,50 €` or `-20`.
pub fn amount(name: &str, field: Field, notes: &mut Vec<String>) -> Result<Value, String> {
    let text = tidy(name, field)?;
    let shown = shorten(text, 40);
    if text.contains(['%', '\u{ff05}']) {
        return Err(format!("The {name} \"{shown}\" is a percentage, but {name} is an amount of money. Write a percentage in margin or markup."));
    }
    let (negative, rest) = take_sign(text);
    let (rest, front) = take_currency(rest, true);
    let (after, rest) = if front.is_some() && !negative { take_sign(rest) } else { (false, rest) };
    let (rest, back) = take_currency(rest, false);
    if let (Some(a), Some(b)) = (front, back) {
        if !compatible(a, b) {
            return Err(format!("The {name} \"{shown}\" has two currencies. Write it with one, such as {}1200.50.", a.0));
        }
    }
    let currency = back.filter(|b| front.is_none_or(|f| b.1.len() < f.1.len())).or(front);
    let negative = negative || after;
    let lower = rest.to_lowercase();
    if ["vat", "tax", "gst", "incl", "excl", "net", "gross"].iter().any(|w| lower.contains(w)) {
        return Err(format!("The {name} \"{shown}\" has words in it. Write only the amount, such as 1200.50. If the price includes tax, fill in tax_rate and set price_includes_tax."));
    }
    let digit_before = |ends: &[&str]| ends.iter().any(|e| lower.strip_suffix(e).is_some_and(|l| l.trim_end().ends_with(|c: char| c.is_ascii_digit())));
    if digit_before(&["k", "m", "mn", "mio", "bn", "b"]) {
        return Err(format!("The {name} \"{shown}\" is shortened. Write the whole amount, such as 1200 for 1.2k."));
    }
    if digit_before(&["¢", "c", "ct", "cts", "cent", "cents", "p", "pence"]) {
        return Err(format!("The {name} \"{shown}\" is in cents or pence. Write it in the main unit, such as 0.60 for 60 cents."));
    }
    let unread = || {
        format!("The {name} \"{shown}\" could not be read. Write one amount, such as 1200.50, without other words or a calculation.")
    };
    if rest.starts_with(minus) && negative {
        return Err(unread());
    }
    let number = read(rest).map_err(|_| unread())?;
    let mut number_notes = Vec::new();
    if !field.is_number {
        if let Some(other) = &number.alternative {
            if rest.contains('.') {
                return Err(format!(
                    "The {name} \"{shown}\" can mean {other} or {}. Write {other} without the point, or write {}0 for the smaller amount.",
                    number.plain.trim_end_matches('0').trim_end_matches('.'),
                    number.plain
                ));
            }
            number_notes.push(format!("The {name} \"{shown}\" was read as {}, with the comma between thousands. If you mean {other}, write it with a point.", number.plain));
        } else if rest.matches(',').count() == 1 && !rest.contains('.') {
            let (whole, fraction) = rest.split_once(',').unwrap_or((rest, ""));
            if fraction.len() > 2 && whole != "0" && whole.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("The comma in the {name} \"{shown}\" is unclear. Write the amount without thousands separators and with a point for decimals, such as 1200.50."));
            }
            number_notes.push(format!("The {name} \"{shown}\" was read as {}, with the comma as the decimal mark.", number.plain));
        } else if rest.contains(char::is_whitespace) {
            number_notes.push(format!("The {name} \"{shown}\" was read as one amount, {}.", number.plain));
        }
    }
    let v = exact(&number.plain).ok_or_else(unread)?;
    let v = if negative { -v } else { v };
    if v.abs() > int(MAX_AMOUNT) {
        return Err(format!("The {name} \"{shown}\" is too large. The limit is 1,000,000,000,000."));
    }
    let decimals = decimals(&number.plain);
    if decimals > MAX_DECIMALS {
        return Err(format!("The {name} \"{shown}\" has more than {MAX_DECIMALS} decimals. Round it."));
    }
    notes.extend(number_notes);
    Ok(Value { v, decimals, currency })
}

/// `33 1/3` or `33⅓`: the whole number and the fraction.
fn mixed(text: &str) -> Option<BigRational> {
    let (whole, n, d) = if let Some((i, c)) = text.char_indices().next_back().filter(|(_, c)| "½⅓⅔¼¾".contains(*c)) {
        let (n, d) = match c {
            '½' => (1, 2),
            '⅓' => (1, 3),
            '⅔' => (2, 3),
            '¼' => (1, 4),
            _ => (3, 4),
        };
        (text[..i].trim_end(), n, d)
    } else {
        let (whole, fraction) = text.split_once(' ')?;
        let (n, d) = fraction.trim_start().split_once('/')?;
        let small = |s: &str| s.parse::<i64>().ok().filter(|v| (1..1000).contains(v) && s.bytes().all(|b| b.is_ascii_digit()));
        (whole, small(n)?, small(d)?)
    };
    let good = (1..=7).contains(&whole.len()) && whole.bytes().all(|b| b.is_ascii_digit()) && n < d;
    good.then(|| exact(whole).map(|w| w + BigRational::new(n.into(), d.into())))?
}

/// The text without a percent sign, and whether there was one.
fn take_percent_sign(text: &str) -> (&str, bool) {
    for sign in ["%", "\u{ff05}", "percent", "per cent", "pct"] {
        let cut = text.len().checked_sub(sign.len()).and_then(|i| text.split_at_checked(i));
        if let Some((rest, _)) = cut.filter(|(_, end)| same(end, sign)) {
            return (rest.trim_end_matches(hidden), true);
        }
    }
    match text.strip_prefix('%') {
        Some(rest) => (rest.trim_start_matches(hidden), true),
        None => (text, false),
    }
}

fn plain_percent(share: &BigRational) -> String {
    crate::show::percent(share, MAX_DECIMALS).text
}

/// Reads a percentage such as `40`, `40%`, `12,5 %` or `33 1/3%`. The value is the share.
pub fn percent(name: &str, kind: Percent, field: Field, notes: &mut Vec<String>) -> Result<Value, String> {
    let text = tidy(name, field)?;
    let shown = shorten(text, 40);
    let mut body = text;
    if kind == Percent::Discount {
        let cut = body.len().checked_sub(3).and_then(|i| body.split_at_checked(i));
        if let Some((rest, _)) = cut.filter(|(_, end)| same(end, "off")) {
            body = rest.trim_end_matches(hidden);
        }
    }
    let (body, outer) = take_percent_sign(body);
    let (negative, body) = take_sign(body);
    let (body, inner) = if outer { (body, false) } else { take_percent_sign(body) };
    let signed = outer || inner;
    if take_currency(body, true).1.is_some() || take_currency(body, false).1.is_some() {
        return Err(match kind {
            Percent::Discount => format!("The discount \"{shown}\" is an amount of money, but it must be a percentage of the price, such as 20%. For a discount in money, enter the lower price as price."),
            Percent::Tax => format!("The {name} \"{shown}\" is an amount of money, but it must be a percentage, such as 20%."),
            _ => format!("The {name} \"{shown}\" is an amount of money, but {name} is a percentage, such as 40%. Write an amount of money in profit."),
        });
    }
    let factor = body.strip_suffix(['x', 'X', '×']).or_else(|| body.strip_prefix(['x', 'X', '×']));
    if factor.is_some_and(|f| read(f).is_ok()) {
        return Err(format!("The {name} \"{shown}\" is a factor, but it must be a percentage. For example, a price of 2.5 times the cost is a markup of 150%."));
    }
    let unread = || format!("The {name} \"{shown}\" could not be read. Write one percentage, such as 40%, without other words or a calculation.");
    if let Some(v) = mixed(body) {
        let v = if negative { -v } else { v } / int(100);
        return in_range(name, kind, &shown, v, 0);
    }
    if body.contains(hidden) || (negative && body.starts_with(minus)) {
        return Err(unread());
    }
    let number = read(body).map_err(|_| unread())?;
    let mut plain = number.plain.clone();
    if !field.is_number && body.matches(',').count() == 1 && !body.contains('.') {
        let fraction = body.split_once(',').map_or("", |(_, f)| f);
        if let Some(other) = &number.alternative {
            if kind == Percent::Markup {
                return Err(format!("The markup \"{shown}\" can mean {}% or {other}%. Write the one you mean, without a comma.", number.plain));
            }
            plain = other.clone();
        } else if fraction.is_empty() {
            return Err(unread());
        }
        notes.push(format!("The {name} \"{shown}\" was read as {plain}%, with the comma as the decimal mark."));
    } else if let (false, Percent::Markup, Some(_)) = (field.is_number, kind, &number.alternative) {
        // For the others, a thousand times as much would be impossible.
        notes.push(format!("The {name} \"{shown}\" was read as {plain}%, with the point as the decimal mark."));
    }
    let count = decimals(&plain);
    if count > MAX_DECIMALS {
        return Err(format!("The {name} \"{shown}\" has more than {MAX_DECIMALS} decimals. Round it."));
    }
    let v = exact(&plain).ok_or_else(unread)?;
    let size = v.abs();
    let v = if negative { -v } else { v };
    if !signed && !v.is_zero() && size < BigRational::one() {
        return Err(format!("The {name} \"{shown}\" can mean {}% or {}%. Write it with the percent sign.", plain_percent(&v), plain_percent(&(&v / int(100)))));
    }
    if !signed && v.is_positive() {
        let as_factor = plain_percent(&(&v - int(1)));
        match kind {
            Percent::Markup if v < int(10) => notes.push(format!("The markup {shown} was read as {shown}%, not as a factor. A price of {shown} times the cost is a markup of {as_factor}%.")),
            Percent::Margin | Percent::Discount if v.is_one() => notes.push(format!("The {name} {shown} was read as 1%, not as 100%.")),
            Percent::Tax if v > int(1) && v < int(2) => notes.push(format!("The {name} {shown} was read as {shown}%. If you mean a factor of {shown}, the rate is {as_factor}%.")),
            _ => {}
        }
    }
    in_range(name, kind, &shown, v / int(100), count)
}

fn in_range(name: &str, kind: Percent, shown: &str, v: BigRational, decimals: usize) -> Result<Value, String> {
    match kind {
        Percent::Discount if v.is_negative() => return Err(format!("The discount \"{shown}\" is negative. Write 20% for 20% off the price.")),
        Percent::Discount if v > int(1) => return Err(format!("The discount \"{shown}\" is more than 100%. Write a percentage from 0% to 100%.")),
        Percent::Tax if v.is_negative() => return Err(format!("The {name} \"{shown}\" is negative. Write for example 20%.")),
        Percent::Tax if v > int(MAX_TAX / 100) => return Err(format!("The {name} \"{shown}\" is more than {MAX_TAX}%. Write for example 20%.")),
        Percent::Margin | Percent::Markup if v.abs() > int(MAX_PERCENT / 100) => {
            return Err(format!("The {name} \"{shown}\" is beyond 1,000,000%. Write a smaller percentage, such as 40%."));
        }
        _ => {}
    }
    Ok(Value { v, decimals, currency: None })
}
