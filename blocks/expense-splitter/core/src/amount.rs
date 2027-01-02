//! One amount of money, with or without a currency sign.

use crate::{Currency, MAX_AMOUNT};
use gizza_ai_number_text::{group, read, shorten};

/// With their codes. Longer signs first, so that `US$` is not read as `$`.
const SIGNS: [(&str, &str); 24] = [
    ("US$", "USD"), ("CA$", "CAD"), ("AU$", "AUD"), ("NZ$", "NZD"), ("HK$", "HKD"), ("R$", "BRL"), ("C$", "CAD"), ("A$", "AUD"), ("S$", "SGD"), ("$", "USD"), ("€", "EUR"), ("£", "GBP"),
    ("¥", "JPY"), ("₹", "INR"), ("₩", "KRW"), ("₺", "TRY"), ("₪", "ILS"), ("₫", "VND"), ("₱", "PHP"), ("₦", "NGN"), ("₴", "UAH"), ("₽", "RUB"), ("฿", "THB"), ("zł", "PLN"),
];
const CODES: [&str; 35] = [
    "EUR", "USD", "GBP", "CHF", "CAD", "AUD", "NZD", "JPY", "CNY", "INR", "SEK", "NOK", "DKK", "ISK", "PLN", "CZK", "HUF", "RON", "BGN", "TRY", "ILS", "MXN", "BRL", "ZAR", "SGD", "HKD", "KRW", "THB", "IDR", "MYR",
    "PHP", "VND", "AED", "SAR", "kr",
];
/// Currencies that have no cents in use.
const WHOLE: [&str; 4] = ["JPY", "KRW", "VND", "ISK"];

pub struct Amount {
    /// In hundredths.
    pub hundredths: i64,
    pub sign: Option<&'static str>,
    /// What a comma in it means: the decimal mark (`true`) or a thousands separator.
    pub decimal_comma: Option<bool>,
    pub note: Option<String>,
}

/// `USD` for `$`, `US$` and `USD`. `kr` is used in four countries and stays itself.
pub fn code(sign: &'static str) -> &'static str {
    SIGNS.iter().find(|(s, _)| *s == sign).map_or(sign, |(_, code)| code)
}

/// `EUR` and `eur`, but not `Ron`, which can be a name.
fn is_sign(text: &str, sign: &str) -> bool {
    text == sign || text == sign.to_lowercase()
}

fn strip_start<'a>(text: &'a str, sign: &str) -> Option<&'a str> {
    is_sign(text.get(..sign.len())?, sign).then(|| text[sign.len()..].trim_start())
}

fn strip_end<'a>(text: &'a str, sign: &str) -> Option<&'a str> {
    let at = text.len().checked_sub(sign.len())?;
    is_sign(text.get(at..)?, sign).then(|| text[..at].trim_end())
}

/// Takes one sign off, in front or at the end.
fn take_sign(text: &str) -> (&str, Option<&'static str>) {
    for sign in SIGNS.into_iter().map(|(sign, _)| sign).chain(CODES) {
        if let Some(rest) = strip_start(text, sign).or_else(|| strip_end(text, sign)) {
            return (rest, Some(sign));
        }
    }
    (text, None)
}

pub fn amount(text: &str) -> Result<Amount, String> {
    let shown = shorten(text, 40);
    if text.is_empty() {
        return Err("the amount is missing. Write for example \"Ann paid 90\".".into());
    }
    let (body, sign) = take_sign(text);
    if sign.is_some() && take_sign(body).1.is_some() {
        return Err(format!("\"{shown}\" has two currency signs. Write one, or none."));
    }
    if body.starts_with(['-', '\u{2212}', '\u{2013}']) {
        return Err(format!("\"{shown}\" is negative. Write amounts without a minus sign; for money that somebody handed back, write \"Bob gave Ann 20\"."));
    }
    let digit = |c: char| c.is_ascii_digit();
    if body.split_whitespace().count() > 1 && body.chars().all(|c| digit(c) || c.is_whitespace() || ",.'’".contains(c)) {
        return Err(format!("\"{shown}\" can be one number or several. Write one amount without spaces, such as 1500."));
    }
    if !body.chars().all(|c| digit(c) || ",.'’".contains(c)) || !body.starts_with(|c| digit(c) || c == '.') || !body.ends_with(digit) {
        return Err(format!("\"{shown}\" is not an amount. Write a number such as 90 or 12.50, with or without a currency sign such as $, € or EUR. What was bought goes in brackets at the end: \"Ann paid 90 (dinner)\"."));
    }
    let number = read(body).map_err(|_| format!("\"{shown}\" is not an amount. Write a number such as 90 or 1234.50."))?;
    let (whole, fraction) = number.plain.split_once('.').unwrap_or((&number.plain, ""));
    // 1.500 and 2000,000 too: money has no thousandths, so these are likely thousands.
    if fraction.len() > 2 {
        return Err(format!("\"{shown}\" has more than two decimals, or a thousands separator in an unclear place. Write the amount with at most two decimals and without thousands separators, such as 1234.50."));
    }
    let whole = whole.parse::<i64>().ok().filter(|w| *w <= MAX_AMOUNT);
    let hundredths = whole.and_then(|w| format!("{fraction:0<2}").parse::<i64>().ok().map(|f| w * 100 + f)).filter(|h| *h <= MAX_AMOUNT * 100);
    let Some(hundredths) = hundredths else {
        return Err(format!("\"{shown}\" is too large. The limit for one amount is {}.", group(&MAX_AMOUNT.to_string())));
    };
    let decimal_comma = body.contains(',').then(|| !fraction.is_empty() && body.rfind(',') > body.rfind('.'));
    let note = (body != number.plain).then(|| format!("\"{body}\" was read as {}.", number.plain));
    Ok(Amount { hundredths, sign, decimal_comma, note })
}

impl Currency {
    pub fn of(sign: Option<&'static str>) -> Self {
        Currency { sign, decimals: if sign.is_some_and(|s| WHOLE.contains(&code(s))) { 0 } else { 2 } }
    }

    /// 1 for cents, 100 for a currency without cents: hundredths in the smallest unit.
    pub fn hundredths(&self) -> i64 {
        if self.decimals == 0 { 100 } else { 1 }
    }

    /// `1,234.50`, without the sign.
    pub fn plain(&self, units: i64) -> String {
        let minus = if units < 0 { "-" } else { "" };
        let units = units.unsigned_abs();
        let text = if self.decimals == 0 { units.to_string() } else { format!("{}.{:02}", units / 100, units % 100) };
        format!("{minus}{}", group(&text))
    }

    /// `$1,234.50` or `1,234.50 EUR`.
    pub fn money(&self, units: i64) -> String {
        let plain = self.plain(units);
        match self.sign {
            None => plain,
            Some(s) if s == "zł" || CODES.contains(&s) => format!("{plain} {s}"),
            Some(s) => format!("{s}{plain}"),
        }
    }

    /// For JSON. Exact to the cent: at most 300 amounts of 10^9 stay far below 2^53 cents.
    pub fn value(&self, units: i64) -> f64 {
        units as f64 / if self.decimals == 0 { 1.0 } else { 100.0 }
    }
}
