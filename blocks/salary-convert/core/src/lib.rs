//! salary-convert core — pure compute, shared by the chat skill block and the web page.
//! No wafer/wasm-bindgen deps.
//!
//! Converts a single pay figure between hourly, daily, weekly, biweekly, monthly
//! and annual rates. The conversion pivots through an ANNUAL salary computed from
//! the input period, using an explicit work schedule (hours per week, days per
//! week, weeks per year). Every call reports ALL six period figures at once, so
//! the caller never has to convert twice. All arithmetic is deterministic and
//! money figures are rounded to 2 decimal places for display.

use serde::Serialize;

/// The largest pay figure accepted.
pub const MAX_AMOUNT: f64 = 1e15;
/// The most characters accepted in the currency symbol.
pub const MAX_CURRENCY_CHARS: usize = 20;
/// The largest figure reported; `money()` counts whole units in an `i64`.
const MAX_FIGURE: f64 = 9e18;

/// A fully-resolved salary breakdown, reported the same way from every surface.
#[derive(Serialize, Debug, PartialEq)]
pub struct Breakdown {
    /// The pay figure as entered, not rounded.
    pub input_amount: f64,
    /// The period the input figure was given in (hourly/daily/weekly/…).
    pub input_period: String,
    /// Hours worked per week used for the conversion.
    pub hours_per_week: f64,
    /// Days worked per week used for the daily figure.
    pub days_per_week: f64,
    /// Paid weeks per year used for the conversion.
    pub weeks_per_year: f64,
    /// Equivalent hourly pay.
    pub hourly: f64,
    /// Equivalent daily pay (one work day).
    pub daily: f64,
    /// Equivalent weekly pay.
    pub weekly: f64,
    /// Equivalent biweekly pay (every two weeks).
    pub biweekly: f64,
    /// Equivalent monthly pay (annual ÷ 12).
    pub monthly: f64,
    /// Equivalent annual pay.
    pub annual: f64,
    /// A human-readable one-line summary.
    pub summary: String,
}

/// Round a money figure to 2 decimal places. Half a cent goes up, also when
/// floating point holds it a hair too low (189.07 x 26.5 = 5010.355).
fn round2(x: f64) -> f64 {
    let cents = x * 100.0;
    // Above 1e12 cents the correction itself would be visible.
    let hair = if cents.abs() < 1e12 { cents * 1e-15 } else { 0.0 };
    (cents + hair).round() / 100.0
}

/// Format a money figure with a currency prefix and thousands separators, 2 dp.
fn money(prefix: &str, x: f64) -> String {
    let neg = x < 0.0;
    let v = round2(x.abs());
    let whole = v.trunc() as i64;
    let cents = ((v - whole as f64) * 100.0).round() as i64;
    // Group the integer part with commas.
    let digits = whole.to_string();
    let mut grouped = String::new();
    let bytes = digits.as_bytes();
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(*b as char);
    }
    format!(
        "{}{}{}.{:02}",
        if neg { "-" } else { "" },
        prefix,
        grouped,
        cents
    )
}

/// Read a typed pay amount. A `$`, `£` or `€` may stand before or after it.
pub fn parse_amount(text: &str) -> Result<f64, String> {
    let entered = text.trim();
    if entered.is_empty() {
        return Err("enter a pay amount to convert".into());
    }
    let number = entered.trim_matches(|c: char| c.is_whitespace() || "$£€".contains(c));
    parse_number("amount", number)
}

/// Read a typed number; `label` names it in errors.
///
/// Commas are thousands separators where they form groups (`52,000`,
/// `1,234.56`, `1,00,000`). One or two digits after a single comma can only be
/// cents, so `12,50` and `1.234,56` have a decimal comma. Any other comma is
/// refused, because dropping it would change the amount.
pub fn parse_number(label: &str, number: &str) -> Result<f64, String> {
    let plain = if number.contains(',') {
        remove_commas(number).ok_or_else(|| {
            format!(
                "{label} '{number}' is unclear — use commas only between groups of three digits \
                 and a point for decimals, e.g. 1,234.56"
            )
        })?
    } else {
        number.to_string()
    };
    plain
        .parse()
        .map_err(|_| format!("{label} must be a number (got '{number}')"))
}

/// Rewrite a number that contains commas as a plain one with a decimal point.
/// `None` when the commas are neither thousands separators nor a decimal comma.
fn remove_commas(s: &str) -> Option<String> {
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());

    // 12,50 and 1.234,56
    if let Some((whole, cents)) = s.split_once(',') {
        if digits(cents) && cents.len() <= 2 && (digits(whole) || is_grouped(whole, '.')) {
            return Some(format!("{}.{cents}", whole.replace('.', "")));
        }
    }
    // 52,000 and 1,234.56
    let (whole, fraction) = s.split_once('.').unwrap_or((s, "0"));
    (is_grouped(whole, ',') && (fraction.is_empty() || digits(fraction)))
        .then(|| format!("{}.{fraction}", whole.replace(',', "")))
}

/// Whether `s` is digits in thousands groups: 1,234,567 or, as in India, 12,34,567.
fn is_grouped(s: &str, separator: char) -> bool {
    let groups: Vec<&str> = s.split(separator).collect();
    let [first, middle @ .., last] = groups.as_slice() else {
        return false;
    };
    let digits = |g: &str| g.bytes().all(|b| b.is_ascii_digit());
    let sized = |first_max: usize, size: usize| {
        (1..=first_max).contains(&first.len()) && middle.iter().all(|g| g.len() == size)
    };
    groups.iter().all(|g| digits(g))
        && !first.starts_with('0')
        && last.len() == 3
        && (sized(3, 3) || sized(2, 2))
}

/// Convert `amount` (given in `period`) into every period figure.
///
/// - `amount`   — the pay figure to convert. Must be from 0 to `MAX_AMOUNT`.
/// - `period`   — one of `hourly`, `daily`, `weekly`, `biweekly`, `monthly`, `annual`.
/// - `hours_per_week` — hours worked each week (default 40 upstream). Must be > 0.
/// - `days_per_week`  — days worked each week (default 5 upstream). Must be > 0.
/// - `weeks_per_year` — paid weeks per year (default 52 upstream). Must be > 0.
/// - `currency` — a currency symbol/prefix used only in the summary text, at most
///   `MAX_CURRENCY_CHARS` characters.
pub fn convert(
    amount: f64,
    period: &str,
    hours_per_week: f64,
    days_per_week: f64,
    weeks_per_year: f64,
    currency: &str,
) -> Result<Breakdown, String> {
    if !amount.is_finite() {
        return Err("amount must be a finite number".into());
    }
    if amount < 0.0 {
        return Err("amount must be zero or positive".into());
    }
    if amount > MAX_AMOUNT {
        return Err("amount cannot exceed 1,000,000,000,000,000 (1e15)".into());
    }
    let prefix = currency.trim();
    if prefix.chars().count() > MAX_CURRENCY_CHARS {
        return Err(format!(
            "currency cannot be longer than {MAX_CURRENCY_CHARS} characters"
        ));
    }
    if !hours_per_week.is_finite() || hours_per_week <= 0.0 {
        return Err("hours_per_week must be greater than 0".into());
    }
    if hours_per_week > 168.0 {
        return Err("hours_per_week cannot exceed 168 (hours in a week)".into());
    }
    if !days_per_week.is_finite() || days_per_week <= 0.0 {
        return Err("days_per_week must be greater than 0".into());
    }
    if days_per_week > 7.0 {
        return Err("days_per_week cannot exceed 7".into());
    }
    if !weeks_per_year.is_finite() || weeks_per_year <= 0.0 {
        return Err("weeks_per_year must be greater than 0".into());
    }
    if weeks_per_year > 53.0 {
        return Err("weeks_per_year cannot exceed 53".into());
    }

    let hours_per_year = hours_per_week * weeks_per_year;
    let days_per_year = days_per_week * weeks_per_year;
    // Number of biweekly (fortnightly) pay periods in a year.
    let biweekly_periods = weeks_per_year / 2.0;

    // Pivot everything through an annual figure derived from the input period.
    let period_key = period.trim().to_lowercase();
    let annual = match period_key.as_str() {
        "hourly" | "hour" | "hr" | "h" => amount * hours_per_year,
        "daily" | "day" | "d" => amount * days_per_year,
        "weekly" | "week" | "wk" | "w" => amount * weeks_per_year,
        "biweekly" | "bi-weekly" | "fortnightly" | "fortnight" => amount * biweekly_periods,
        "monthly" | "month" | "mo" => amount * 12.0,
        "annual" | "annually" | "yearly" | "year" | "yr" | "y" => amount,
        other => {
            return Err(format!(
                "unknown period '{other}' — use hourly, daily, weekly, biweekly, monthly, or annual"
            ))
        }
    };

    let hourly = round2(annual / hours_per_year);
    let daily = round2(annual / days_per_year);
    let weekly = round2(annual / weeks_per_year);
    let biweekly = round2(annual / biweekly_periods);
    let monthly = round2(annual / 12.0);
    let annual = round2(annual);

    // A schedule close to zero makes the divisions above overflow, or give NaN.
    if ![hourly, daily, weekly, biweekly, monthly, annual]
        .iter()
        .all(|figure| *figure <= MAX_FIGURE)
    {
        return Err(
            "the work schedule is too small for this amount — check hours_per_week, \
             days_per_week and weeks_per_year"
                .into(),
        );
    }

    let summary = format!(
        "{} hourly · {} daily · {} weekly · {} biweekly · {} monthly · {} annual (at {} h/week, {} weeks/year)",
        money(prefix, hourly),
        money(prefix, daily),
        money(prefix, weekly),
        money(prefix, biweekly),
        money(prefix, monthly),
        money(prefix, annual),
        trim_num(hours_per_week),
        trim_num(weeks_per_year),
    );

    Ok(Breakdown {
        input_amount: amount,
        input_period: period_key,
        hours_per_week,
        days_per_week,
        weeks_per_year,
        hourly,
        daily,
        weekly,
        biweekly,
        monthly,
        annual,
        summary,
    })
}

/// Render a schedule number without a trailing `.0` (40.0 → "40", 37.5 → "37.5").
fn trim_num(x: f64) -> String {
    if x.fract() == 0.0 {
        format!("{}", x as i64)
    } else {
        let s = format!("{x}");
        s
    }
}

/// Convert and return a pretty-printed JSON object (used by the web page).
pub fn convert_json(
    amount: f64,
    period: &str,
    hours_per_week: f64,
    days_per_week: f64,
    weeks_per_year: f64,
    currency: &str,
) -> Result<String, String> {
    let b = convert(amount, period, hours_per_week, days_per_week, weeks_per_year, currency)?;
    serde_json::to_string_pretty(&b).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annual_to_all_defaults() {
        // $52,000/year at 40 h/week, 5 d/week, 52 weeks/year.
        let b = convert(52_000.0, "annual", 40.0, 5.0, 52.0, "$").unwrap();
        assert_eq!(b.annual, 52_000.0);
        assert_eq!(b.monthly, round2(52_000.0 / 12.0)); // 4333.33
        assert_eq!(b.weekly, 1_000.0);
        assert_eq!(b.biweekly, 2_000.0);
        assert_eq!(b.daily, 200.0);
        assert_eq!(b.hourly, 25.0);
        assert_eq!(b.input_period, "annual");
    }

    #[test]
    fn hourly_to_annual_defaults() {
        // $25/hour × 40 × 52 = $52,000/year.
        let b = convert(25.0, "hourly", 40.0, 5.0, 52.0, "$").unwrap();
        assert_eq!(b.annual, 52_000.0);
        assert_eq!(b.weekly, 1_000.0);
        assert_eq!(b.monthly, round2(52_000.0 / 12.0));
    }

    #[test]
    fn monthly_to_annual() {
        let b = convert(5_000.0, "monthly", 40.0, 5.0, 52.0, "$").unwrap();
        assert_eq!(b.annual, 60_000.0);
        assert_eq!(b.weekly, round2(60_000.0 / 52.0));
    }

    #[test]
    fn weekly_and_biweekly_relationship() {
        let b = convert(1_000.0, "weekly", 40.0, 5.0, 52.0, "$").unwrap();
        assert_eq!(b.biweekly, 2_000.0);
        assert_eq!(b.annual, 52_000.0);
    }

    #[test]
    fn biweekly_input() {
        // $2,000 every two weeks → $52,000/year (26 pay periods).
        let b = convert(2_000.0, "biweekly", 40.0, 5.0, 52.0, "$").unwrap();
        assert_eq!(b.annual, 52_000.0);
        assert_eq!(b.weekly, 1_000.0);
    }

    #[test]
    fn part_time_hours() {
        // $30/hour × 20 h/week × 52 = $31,200/year.
        let b = convert(30.0, "hourly", 20.0, 5.0, 52.0, "$").unwrap();
        assert_eq!(b.annual, 31_200.0);
    }

    #[test]
    fn custom_weeks_per_year() {
        // Two unpaid weeks: 50 paid weeks.
        let b = convert(20.0, "hourly", 40.0, 5.0, 50.0, "$").unwrap();
        assert_eq!(b.annual, round2(20.0 * 40.0 * 50.0)); // 40,000
        assert_eq!(b.weekly, 800.0);
    }

    #[test]
    fn daily_input() {
        // $200/day × 5 d/week × 52 = $52,000/year.
        let b = convert(200.0, "daily", 40.0, 5.0, 52.0, "$").unwrap();
        assert_eq!(b.annual, 52_000.0);
        assert_eq!(b.hourly, 25.0);
    }

    #[test]
    fn period_aliases_accepted() {
        assert!(convert(50.0, "hr", 40.0, 5.0, 52.0, "$").is_ok());
        assert!(convert(50.0, "YEARLY", 40.0, 5.0, 52.0, "$").is_ok());
        assert!(convert(50.0, "Fortnightly", 40.0, 5.0, 52.0, "$").is_ok());
    }

    #[test]
    fn zero_amount_is_ok() {
        let b = convert(0.0, "annual", 40.0, 5.0, 52.0, "$").unwrap();
        assert_eq!(b.hourly, 0.0);
        assert_eq!(b.monthly, 0.0);
    }

    #[test]
    fn rejects_negative_amount() {
        assert!(convert(-1.0, "annual", 40.0, 5.0, 52.0, "$").is_err());
    }

    #[test]
    fn rejects_bad_schedule() {
        assert!(convert(50.0, "hourly", 0.0, 5.0, 52.0, "$").is_err());
        assert!(convert(50.0, "hourly", 200.0, 5.0, 52.0, "$").is_err());
        assert!(convert(50.0, "hourly", 40.0, 0.0, 52.0, "$").is_err());
        assert!(convert(50.0, "hourly", 40.0, 8.0, 52.0, "$").is_err());
        assert!(convert(50.0, "hourly", 40.0, 5.0, 0.0, "$").is_err());
        assert!(convert(50.0, "hourly", 40.0, 5.0, 60.0, "$").is_err());
    }

    #[test]
    fn rejects_unknown_period() {
        assert!(convert(50.0, "quarterly", 40.0, 5.0, 52.0, "$").is_err());
    }

    #[test]
    fn money_formats_with_commas() {
        assert_eq!(money("$", 52000.0), "$52,000.00");
        assert_eq!(money("$", 4333.333), "$4,333.33");
        assert_eq!(money("£", 1000000.0), "£1,000,000.00");
        assert_eq!(money("$", 25.0), "$25.00");
    }

    #[test]
    fn typed_amount_with_decimal_comma_is_not_multiplied() {
        // 12.50 × 40 × 52 = 26,000
        let amount = parse_amount("12,50").unwrap();
        let b = convert(amount, "hourly", 40.0, 5.0, 52.0, "€").unwrap();
        assert_eq!(b.annual, 26_000.0);

        for (text, value) in [
            ("2500,50", 2500.5),
            ("1.234,56", 1234.56),
            ("1.234.567,8", 1_234_567.8),
            ("€ 12,50", 12.5),
            ("0,5", 0.5),
        ] {
            assert_eq!(parse_amount(text), Ok(value), "{text}");
        }
    }

    #[test]
    fn typed_schedule_with_decimal_comma_is_not_multiplied() {
        // 7,5 hours is 7.5 hours, not 75.
        assert_eq!(parse_number("hours_per_week", "7,5"), Ok(7.5));
        assert_eq!(parse_number("hours_per_week", "37.5"), Ok(37.5));
        let e = parse_number("hours_per_week", "37,").unwrap_err();
        assert!(e.contains("hours_per_week '37,' is unclear"), "{e}");
    }

    #[test]
    fn typed_amount_with_thousands_separators_still_works() {
        for (text, value) in [
            ("52000", 52_000.0),
            ("52,000", 52_000.0),
            ("$52,000", 52_000.0),
            ("52,000 €", 52_000.0),
            ("£1,234,567.89", 1_234_567.89),
            ("1,234.", 1234.0),
            ("1,00,000", 100_000.0),
            ("12,34,567.5", 1_234_567.5),
            ("12.345", 12.345),
            (".5", 0.5),
            ("1e5", 100_000.0),
        ] {
            assert_eq!(parse_amount(text), Ok(value), "{text}");
        }
    }

    #[test]
    fn typed_amount_with_unclear_separators_is_refused() {
        for text in [
            "", "$", "abc", "12,", ",50", "12,5000", "0,500", "1,23,45", "1234,567", "1,2345,678",
            "1.23,45", "1.234,567", "1,234,56", "1,234.56,7", "12€50", "12$50", "1,,000",
        ] {
            assert!(parse_amount(text).is_err(), "{text}");
        }
        assert!(parse_amount("12,5000").unwrap_err().contains("'12,5000' is unclear"));
    }

    #[test]
    fn refuses_amounts_too_large_to_show() {
        for amount in [1.1e15, 1e17, 1e308] {
            let e = convert(amount, "hourly", 40.0, 5.0, 52.0, "$").unwrap_err();
            assert!(e.contains("amount cannot exceed"), "{e}");
        }
        // The largest amount on the longest schedule: 10^15 × 168 × 53 = 8,904 × 10^15.
        let b = convert(1e15, "hourly", 168.0, 7.0, 53.0, "$").unwrap();
        assert_eq!(b.annual, 8.904e18);
        assert!(b.summary.contains("$8,904,000,000,000,000,000.00 annual"), "{}", b.summary);
    }

    #[test]
    fn refuses_schedules_too_small_to_show() {
        for (amount, hours, days, weeks) in [
            (52_000.0, 40.0, 5.0, 1e-300),
            (52_000.0, 1e-300, 5.0, 52.0),
            (52_000.0, 40.0, 1e-300, 52.0),
            (0.0, 1e-200, 5.0, 1e-200),
        ] {
            let e = convert(amount, "annual", hours, days, weeks, "$").unwrap_err();
            assert!(e.contains("work schedule is too small"), "{e}");
        }
    }

    #[test]
    fn short_period_names_match_the_full_ones() {
        // One year of 100 per period at 40 h, 5 days, 52 weeks.
        for (names, annual) in [
            (["hourly", "hr", "h"], 208_000.0),
            (["daily", "day", "d"], 26_000.0),
            (["weekly", "wk", "w"], 5_200.0),
            (["biweekly", "bi-weekly", "Bi-Weekly"], 2_600.0),
            (["monthly", "month", "mo"], 1_200.0),
            (["annual", "yr", "y"], 100.0),
        ] {
            for name in names {
                let b = convert(100.0, name, 40.0, 5.0, 52.0, "$").unwrap();
                assert_eq!(b.annual, annual, "{name}");
            }
        }
    }

    #[test]
    fn input_amount_is_the_one_the_figures_use() {
        // 12.345 × 168 × 53 = 109,919.88
        let b = convert(12.345, "hourly", 168.0, 7.0, 53.0, "$").unwrap();
        assert_eq!(b.input_amount, 12.345);
        assert_eq!(b.annual, 109_919.88);
    }

    #[test]
    fn currency_length_is_limited() {
        let longest = "€".repeat(MAX_CURRENCY_CHARS);
        assert!(convert(1.0, "annual", 40.0, 5.0, 52.0, &longest).is_ok());
        let e = convert(1.0, "annual", 40.0, 5.0, 52.0, &format!("{longest}€")).unwrap_err();
        assert!(e.contains("20 characters"), "{e}");
    }

    #[test]
    fn unpaid_weeks_keep_the_entered_figure() {
        // Backs the page FAQ. 52,000 ÷ 50 = 1,040 a week, ÷ 40 = 26 an hour.
        let b = convert(52_000.0, "annual", 40.0, 5.0, 50.0, "$").unwrap();
        assert_eq!((b.annual, b.biweekly, b.weekly, b.hourly), (52_000.0, 2_080.0, 1_040.0, 26.0));
        // 25 × 40 = 1,000 a week, × 50 = 50,000 a year.
        let b = convert(25.0, "hourly", 40.0, 5.0, 50.0, "$").unwrap();
        assert_eq!((b.annual, b.biweekly, b.weekly, b.hourly), (50_000.0, 2_000.0, 1_000.0, 25.0));
    }

    #[test]
    fn json_shape() {
        let j = convert_json(52_000.0, "annual", 40.0, 5.0, 52.0, "$").unwrap();
        assert!(j.contains("\"annual\": 52000.0"));
        assert!(j.contains("\"hourly\": 25.0"));
        assert!(j.contains("\"input_period\": \"annual\""));
    }

    #[test]
    fn half_a_cent_goes_up() {
        // 189.07 x 53 / 2 = 5010.355 exactly.
        assert_eq!(convert(189.07, "biweekly", 40.0, 5.0, 53.0, "$").unwrap().annual, 5010.36);
        assert_eq!(round2(1.005), 1.01);
        assert_eq!(round2(1.00499999), 1.0);
        assert_eq!(round2(1e13), 1e13);
    }
}
