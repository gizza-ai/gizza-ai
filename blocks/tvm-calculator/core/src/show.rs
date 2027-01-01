//! Numbers and words for people.
use gizza_ai_number_text as text;

/// 12 digits, without noise and with commas.
pub fn plain(v: f64) -> String {
    text::group(&text::plain(v, 12))
}

/// 1,199.10. Amounts below a cent keep four digits: 0.001234.
pub fn money(v: f64) -> String {
    if v != 0.0 && v.abs() < 0.01 { text::plain(v, 4) } else { text::group(&text::fixed(v, 2)) }
}

/// At most this many decimals, and at least four digits.
pub fn short(v: f64, decimals: usize) -> String {
    if v != 0.0 && v.abs() < 0.01 {
        return text::plain(v, 4);
    }
    let s = text::fixed(v, decimals);
    text::group(if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s })
}

pub fn percent(v: f64) -> String {
    format!("{}%", short(v, 6))
}

/// For the fields: 13 digits.
pub fn tidy(v: f64) -> f64 {
    text::plain(v, 13).parse().unwrap_or(v)
}

/// "every month", "per month"
pub fn names(payments: f64) -> (&'static str, &'static str) {
    match payments as u32 {
        1 => ("every year", "per year"),
        2 => ("every half year", "per half year"),
        4 => ("every quarter", "per quarter"),
        6 => ("every two months", "per two months"),
        12 => ("every month", "per month"),
        24 => ("twice a month", "per half month"),
        26 => ("every two weeks", "per two weeks"),
        52 => ("every week", "per week"),
        _ => ("every day", "per day"),
    }
}

/// "12 times a year"
pub fn times(n: f64) -> String {
    match n as u32 {
        1 => "once a year".into(),
        2 => "twice a year".into(),
        n => format!("{n} times a year"),
    }
}

pub fn years(n: f64, payments: f64) -> String {
    let s = short(n / payments, 2);
    format!("{s} {}", if s == "1" { "year" } else { "years" })
}

/// "1 payment", "2 payments"
pub fn many(n: f64, word: &str) -> String {
    let n = short(n, 4);
    format!("{n} {word}{}", if n == "1" { "" } else { "s" })
}
