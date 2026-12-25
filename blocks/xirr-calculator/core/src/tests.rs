use super::*;

fn get(text: &str) -> Xirr {
    calculate(text, "").unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn rate(text: &str) -> f64 {
    get(text).xirr_percent.unwrap()
}

fn error(text: &str) -> String {
    match calculate(text, "") {
        Err(e) => e,
        Ok(r) => panic!("{text}: {}", r.summary),
    }
}

fn noted(text: &str, part: &str) -> Xirr {
    let r = get(text);
    assert!(r.notes.iter().any(|n| n.contains(part)), "{text}: {:?}", r.notes);
    r
}

#[track_caller]
fn near(value: f64, expected: f64, tolerance: f64) {
    assert!((value - expected).abs() <= tolerance, "{value} is not {expected}");
}

const EXCEL: &str = "1-Jan-08\t-10,000\n1-Mar-08\t2,750\n30-Oct-08\t4,250\n15-Feb-09\t3,250\n1-Apr-09\t2,750";

/// support.microsoft.com, "XIRR function": 0.373362535 or 37.34%, "accurate within 0.000001 percent".
#[test]
fn microsoft_example() {
    let r = get(EXCEL);
    near(r.xirr_percent.unwrap(), 37.3362535, 1e-6);
    // The same root with Python mpmath, 40 digits: 37.336253351883.
    assert_eq!(r.xirr_percent, Some(37.33625335));
    assert_eq!((r.days, r.cash_flows, r.sign_changes, r.net), (456, 5, 1, 3000.0));
    assert_eq!((r.first_date.as_str(), r.last_date.as_str()), ("2008-01-01", "2009-04-01"));
}

/// The example on dqydj.com/xirr-calculator: 18.21%. Three sign changes, one rate.
#[test]
fn dqydj_example() {
    let text = "7/8/2016 -100000\n7/8/2018 50000\n7/8/2019 30000\n7/8/2020 -20000\n7/8/2021 130000";
    let r = calculate(text, "month_first").unwrap();
    near(r.xirr_percent.unwrap(), 18.21, 0.005);
    assert_eq!((r.sign_changes, r.rates_percent.len()), (3, 1));
}

/// pyxirr tests/test_scheduled.rs, test_xirr_day_count, act/365F: 0.10064378342638. The other
/// conventions give 0.10067 (30/360), 0.09920 (act/360) and 0.10074 (act/act). In a leap year.
#[test]
fn pyxirr_day_count() {
    let r = noted("01/12/2007 -10000\n02/14/2008 2500\n03/03/2008 2000\n06/14/2008 3000\n12/01/2008 4000", "month first, because 02/14/2008");
    near(r.xirr_percent.unwrap(), 10.064378342638, 1e-8);
}

/// pyxirr tests/samples/*.csv with the values in tests/test_scheduled.rs; the second rate of
/// minus_0_993 with Python mpmath, 40 digits.
#[test]
fn pyxirr_samples() {
    near(rate("2021-12-31,0\n2022-12-31,0\n2023-12-31,-100\n2024-12-31,10\n2025-12-31,0\n2026-12-31,10\n2027-12-31,10\n2028-12-31,10\n2029-12-31,200\n2030-12-31,0"), 17.5680730580782, 1e-8);
    near(rate("2020-03-05,-18480.0\n2020-03-16,13120.0"), -99.99884228170087, 1e-10);
    near(rate("2021-06-09,-134.09\n2021-08-11,40.86"), -99.89769231734277, 1e-10);
    let r = get("2021-06-08,-1000000.0\n2022-06-29,5000.0\n2023-06-08,-3.0\n2023-06-30,0.0");
    near(r.xirr_percent.unwrap(), -99.3785049929284, 3e-9);
    near(r.rates_percent[0], -99.9596522538326, 1e-9);
}

/// pyxirr README: 30-22.csv has two rates, -0.31540826742734207 and -0.028668460065441048.
#[test]
fn pyxirr_two_rates() {
    let r = noted(
        "2023-05-29,-1060.54818333979\n2036-05-03,2959.26712504621\n2040-11-22,1222.57618506468\n2039-11-10,-1123.53425617784\n2042-12-04,-1780.97829452609\n2032-06-09,-3212.62875390706\n2042-08-17,1062.90497372753\n2035-09-03,109.102478922819\n2028-02-02,-20.535038765884\n2031-10-02,523.670290931378\n2037-01-17,1051.04044993527\n2033-05-04,-3301.70192621163\n2039-03-13,2686.59062261943\n2025-04-15,-1371.27807590072\n2040-09-14,-3284.80444243792\n2036-06-26,1906.03107988512\n2024-07-07,328.612266673726\n2032-12-09,-168.870311093353\n2033-09-15,-149.308893053607\n2040-04-17,1000.37419962204\n2039-06-28,410.696251895955\n2029-12-28,506.075743244442\n2041-04-25,2190.13207152111\n2042-12-25,-398.199495063005\n2031-09-30,-548.336078273255\n2032-05-19,-692.999884262619\n2038-07-18,3358.92237685657\n2031-07-03,-984.732660037331\n2025-12-04,-2049.69857843115\n2042-01-11,-1218.54793112691",
        "-31.54%, -2.87%",
    );
    near(r.rates_percent[0], -31.540826742734207, 1e-8);
    near(r.rates_percent[1], -2.8668460065441048, 1e-8);
    assert_eq!((r.rates_percent.len(), r.xirr_percent), (2, Some(r.rates_percent[1])));
}

/// github.com/tarioch/xirr, tests/xirr/test_math.py, rounded there to 4 decimals.
#[test]
fn tarioch() {
    for (text, expected) in [
        ("2019-12-31 -80005.8\n2020-03-12 65209.6", -0.6454),
        ("2020-03-12 65209.6\n2019-12-31 -80005.8", -0.6454),
        ("2019-12-31 -100082.76\n2020-03-05 82671.24", -0.6581),
        ("2019-12-31 -0.00001\n2020-03-05 0.00001", 0.0),
        ("2019-12-31 -100\n2020-03-05 1000", 412461.6383),
        ("2018-05-09 -200\n2018-06-09 30\n2018-11-09 50\n2018-12-09 20", -0.8037),
        ("2011-07-01 -10000\n2014-07-01 1", -0.9535),
        ("2011-07-01 10000\n2014-07-01 -1", -0.9535),
    ] {
        near(rate(text) / 100.0, expected, 5.1e-5);
    }
}

/// github.com/fsprojects/ExcelFinancialFunctions/issues/27: -0.990247691899517, where a search
/// that starts at 10% fails.
#[test]
fn excel_financial_functions() {
    near(rate("2020-07-03 -177900000\n2021-02-25 8799805.85"), -99.0247691899517, 1e-8);
}

/// From algebra: -1000·(y - 1.1)(y - 1.2)(y - 1.3) = -1000y³ + 3600y² - 4310y + 1716 with y = 1 + rate.
#[test]
fn several_rates() {
    let r = noted("2021-01-01 -1000\n2022-01-01 3600\n2023-01-01 -4310\n2024-01-01 1716", "Several rates bring these cash flows to zero: 10.00%, 20.00%, 30.00%.");
    assert_eq!((r.rates_percent, r.xirr_percent), (vec![10.0, 20.0, 30.0], Some(10.0)));
    assert!(r.summary.starts_with("XIRR: 10.00% per year, but 3 different rates fit."), "{}", r.summary);
    // -100·(y - 1.1)²: touches zero without crossing it.
    assert_eq!(get("2021-01-01 -100\n2022-01-01 220\n2023-01-01 -121").rates_percent, [10.0]);
    // y² - 1.5y + 1 has no real root.
    let r = noted("2021-01-01 -100\n2022-01-01 150\n2023-01-01 -100", "no yearly rate brings them to zero");
    assert_eq!((r.xirr_percent, r.period_return_percent, r.rates_percent.len()), (None, None, 0));
    assert!(r.summary.starts_with("XIRR: no rate exists"), "{}", r.summary);
}

/// 365 days always, by hand: 1.1 over 365 days is 10%; over 366 days 1.1^(365/366) - 1.
#[test]
fn leap_years_and_month_ends() {
    assert_eq!(rate("2024-02-29 -1000\n2025-02-28 1100"), 10.0);
    near(rate("2024-01-01 -1000\n2025-01-01 1100"), (1.1_f64.powf(365.0 / 366.0) - 1.0) * 100.0, 1e-8);
    assert_eq!(get("2023-12-31 -1000\n2024-02-29 1100").days, 60);
    assert_eq!(get("1900-02-28 -1000\n1900-03-01 1100").days, 1);
    assert_eq!(get("2000-02-28 -1000\n2000-03-01 1100").days, 2);
    for text in ["2023-02-29 -1", "2024-02-30 -1", "2024-04-31 -1", "2024-13-01 -1", "1900-02-29 -1", "2024-00-10 -1", "31 Apr 2024 -1"] {
        assert!(error(text).contains("does not exist"), "{text}");
    }
    assert!(error("0202-01-01 -1").contains("1800 to 2400"));
}

#[test]
fn ways_to_write_dates_and_amounts() {
    // 20% over 366 days, with Python: 19.94023733.
    for text in [
        "2024-01-31, -500\n2025-01-31, 600",
        "\u{feff}Date,Amount\r\n2024-01-31,-500\r\n\r\n2025-01-31,600\r\n",
        "\"2024-01-31\",\"-$500.00\"\n\"2025-01-31\",\"$600.00\"",
        "2024-01-31 -500; 2025-01-31 600",
        "2024-01-31, -500, 2025-01-31, 600",
        "2024-01-31, -500\\n2025-01-31, 600",
        "2024/1/31|\u{2212}500|\n31.01.2025|600",
        "31/01/2024: €-500,00\n31/01/2025: 600 €",
        "-500 Jan 31, 2024\n+600 31st January 2025",
        "31-Jan-2024;- 500\nJan. 31 2025;600",
        "2025-01-31\tRs.600\n2024-01-31\t-Rs.500",
        "2024-01-31 USD -500\n2025-01-31 $600",
        "2024-01-31T23:59:59.999Z,-500\n2025-01-31 11:30 PM,600",
        "2024-01-31T10:00-0500 -500\n2025-01-31 00:00:00 +05:30 600",
        "2024-01-31 -500\n2024-05-05 0\n2025-01-31 600\n2026-01-01 0",
        "2024-01-31 -200\n2024-01-31 -300\n2025-01-31 700\n2025-01-31 -100",
    ] {
        assert_eq!(rate(text), 19.94023733, "{text}");
    }
    for (amount, value) in [("1,234,567.89", 1234567.89), ("1.234.567,89", 1234567.89), ("12,34,567", 1234567.0), ("1'234.5", 1234.5), ("1\u{202f}234,5", 1234.5), (".5", 0.5), ("0.500", 0.5), ("1500.125", 1500.125), ("0.123456789", 0.12345679), ("999999999999.99", 999999999999.99)] {
        assert_eq!(get(&format!("2024-01-31; {amount}\n2025-01-31; -1")).received, value, "{amount}");
    }
}

#[test]
fn ambiguous_dates() {
    // 1. Day or month first.
    let text = "03/04/2024 -100\n05/06/2025 110";
    assert_eq!(error(text), "03/04/2024 could be 2024-04-03 or 2024-03-04. Set date_format to day_first or month_first, or write dates as year-month-day.");
    let read = |format: &str| { let r = calculate(text, format).unwrap(); (r.first_date, r.last_date) };
    assert_eq!(read("day_first"), ("2024-04-03".into(), "2025-06-05".into()));
    assert_eq!(read("month_first"), ("2024-03-04".into(), "2025-05-06".into()));
    // Another date decides, with a note.
    assert_eq!(noted("03/04/2024 -100\n25/06/2025 110", "So 03/04/2024 is 2024-04-03").first_date, "2024-04-03");
    assert_eq!(noted("03.04.2024 -100\n06.25.2025 110", "So 03.04.2024 is 2024-03-04").first_date, "2024-03-04");
    assert!(error("01/31/2024 -100\n25/06/2025 110").contains("01/31/2024 has the month first, but 25/06/2025"));
    assert!(calculate("31/01/2024 -100\n25/06/2025 110", "month_first").unwrap_err().contains("chosen date_format"));
    // The same either way.
    assert!(get("04/04/2024 -100\n05/05/2025 110").notes.is_empty());
    assert!(calculate(text, "dmy").unwrap_err().contains("Use auto, day_first or month_first"));
    // 2. Two digits.
    assert!(error("01/02/03 -100").contains("four digits"));
    assert_eq!(noted("5-Jan-29 -100\n6-Jan-29 110", "5-Jan-29 is 2029-01-05").first_date, "2029-01-05");
    assert_eq!(noted("5-Jan-30 -100\n6-Jan-31 110", "5-Jan-30 is 1930-01-05").first_date, "1930-01-05");
    // 3. A day and an amount, or a day and a year.
    assert!(error("5 Jan 10,000\n6 Jan 11,000").contains("no date found"));
    // 4. A spreadsheet's number of a date, or an amount.
    assert!(error("45322 -1000\n45688 1100").contains("format that column as a date"));
}

#[test]
fn ambiguous_amounts() {
    // 5. A minus or a dash.
    assert!(error("2024-01-31 - 500\n2025-01-31 600").contains("a dash between the date and the amount"));
    // 6. Thousands or decimals.
    assert_eq!(noted("2024-01-31,-1,500\n2025-01-31,1600", "1,500 was read as 1500").paid_in, 1500.0);
    assert_eq!(error("2024-01-31 -1.500\n2025-01-31 1600"), "Line 1 (2024-01-31): 1.500 could be 1500 or 1.500. Write 1500 for the first, or 1.5000 for the second.");
    assert_eq!(noted("2024-01-31;-1.500\n2025-01-31;1600,50", "1.500 was read as 1500, because 1600,50").paid_in, 1500.0);
    assert_eq!(noted("2024-01-31;-1,500\n2025-01-31;1600,50", "1,500 was read as 1.500").paid_in, 1.5);
    let r = get("2024-01-31;-1,500\n2025-01-31;1600.50");
    assert_eq!((r.paid_in, r.notes.len()), (1500.0, 0));
    assert!(get("2024-01-31;-10,000\n2025-01-31;11,000").notes.is_empty());
    assert!(error("2024-01-31;-1,500\n2025-01-31;1.600").contains("not clear which one is the decimal mark"));
    assert!(error("2024-01-31;-1,234.50\n2025-01-31;1.234,50").contains("the other way round"));
    // 7. A decimal comma or another column.
    assert!(error("2024-01-31,-12,5\n2025-01-31,20").contains("a decimal comma or two columns"));
    assert_eq!(noted("2024-01-31;-12,5\n2025-01-31;20", "decimal comma, as in 12,5").paid_in, 12.5);
    assert_eq!(get("\"2024-01-31\",\"-12,5\"\n\"2025-01-31\",\"20\"").paid_in, 12.5);
    // 8. One number or two.
    assert!(error("2024-01-31 -1 500\n2025-01-31 1600").contains("one number or several"));
    assert!(error("2024-01-31,-1500,200\n2025-01-31,1600").contains("not one number") || error("2024-01-31,-1500,200\n2025-01-31,1600").contains("two columns"));
    // 9. Brackets.
    assert_eq!(noted("2024-01-31 $(1,000.00)\n2025-01-31 $1,100.00", "brackets were read as negative").paid_in, 1000.0);
    // 10. Plus for money paid in.
    assert!(error("2024-01-31 1000\n2025-01-31 1100").contains("Put a minus in front of the money you paid in"));
    let r = noted("2024-01-31 1000\n2025-01-31 -1100", "read as a loan");
    near(r.xirr_percent.unwrap(), 9.97135859341, 1e-8);
}

#[test]
fn errors() {
    for (text, message) in [
        ("", "no cash flows yet"),
        ("Date, Amount", "no cash flows yet"),
        ("2024-01-31 -500", "only one cash flow"),
        ("2024-01-31 0\n2025-01-31 0", "All amounts are 0"),
        ("2024-01-31 -500\n2025-01-31 0", "the return is -100%"),
        ("2024-01-31 -500\n2024-01-31 600", "on the same date"),
        ("2024-01-31 -500\n2025-01-31 600\n2025-01-31 -700", "After adding up"),
        ("2024-01-31\n2025-01-31 600", "amount is missing"),
        ("2024-01-31 -500\nTotal 600", "Line 2: no date found in \"Total 600\""),
        ("2024-01-31 -500 Deposit", "\"Deposit\" next to the amount"),
        ("2024-01-31 -5k", "in full"),
        ("2024-01-31 5%", "percentage"),
        ("2024-01-31 -1e5", "exponent"),
        ("2024-01-31 500-", "in front"),
        ("2024-01-31 --500", "more than one sign"),
        ("2024-01-31 (500", "unmatched bracket"),
        ("2024-01-31 0500", "starts with a zero"),
        ("2024-01-31 2+3", "not one number"),
        ("2024-01-31 -500€\n2025-01-31 $600", "in $, but an earlier one is in €"),
        ("2024-01-31 1000000000000", "too large"),
        ("2024-01-31 1,2345.5", "groups of three"),
        ("x 2024-01-31 500 2025-01-31", "is not an amount"),
        ("500 2024-01-31 sold", "both sides"),
        ("日付 1\n", "no date found"),
        ("2024-01-31 五百", "is not an amount"),
        ("2024-01-31 ½", "is not an amount"),
        ("2024-01-31é -500", "no date found"),
    ] {
        let e = error(text);
        assert!(e.contains(message), "{text}: {e}");
    }
    let long = format!("2024-01-31 {}", "é".repeat(500));
    assert!(error(&long).chars().count() < 200);
}

#[test]
fn limits() {
    let line = |i: usize| format!("{}-{:02}-{:02} {}\n", 1800 + i / 336, i / 28 % 12 + 1, i % 28 + 1, if i % 2 == 0 { -100 } else { 101 });
    let list: String = (0..MAX_FLOWS).map(line).collect();
    assert_eq!(get(&list).cash_flows, MAX_FLOWS);
    assert!(error(&(list + &line(MAX_FLOWS))).contains("more than 2000 cash flows"));
    let text = "2024-01-31 -500\n2025-01-31 600";
    let padded = format!("{text}{}", " ".repeat(MAX_CHARS - text.len()));
    assert_eq!(rate(&padded), 19.94023733);
    assert!(error(&(padded + " ")).contains("too long"));
    // Outside the rates that are searched.
    let r = get("2024-01-31 -100\n2024-02-01 200");
    assert_eq!(r.xirr_percent, None);
    assert!(r.summary.starts_with("XIRR: above 1,000,000,000% per year, not shown."), "{}", r.summary);
    assert!(get("2024-01-31 -100\n2024-02-01 1").summary.starts_with("XIRR: below -99.9999999% per year"));
}

#[test]
fn texts() {
    let r = get(EXCEL);
    assert_eq!(r.report(), "XIRR: 37.34% per year\nAt that rate over the whole time: 48.64%\n\n- Paid in: 10,000\n- Received: 13,000\n- Net gain: 3,000\n- Time: 2008-01-01 to 2009-04-01 (456 days)\n- Cash flows: 5\n\nNotes\n- Years with two digits were read as in Excel, 00 to 29 as 2000 to 2029 and 30 to 99 as 1930 to 1999. So 1-Jan-08 is 2008-01-01.");
    let r = noted("2024-01-31 -$100\n2024-05-10 $90.50", "less than a year");
    assert_eq!(r.period_return_percent, Some(-9.5));
    assert!(r.summary.ends_with("Paid in $100, received $90.50: a net loss of $9.50, from 2024-01-31 to 2024-05-10 (100 days)."), "{}", r.summary);
    assert_eq!(get("2024-01-31 -0.1\n2025-01-31 -0.2\n2026-01-31 0.3").net, 0.0);
    for (v, text) in [(0.0, "0.00%"), (-99.99999, "-99.999990%"), (0.0012, "0.0012%"), (1234567.891, "1,234,567.89%"), (-0.004, "-0.0040%")] {
        assert_eq!(percent(v), text);
    }
}

/// "Closest to 10%" is meant in percentage points: -50 is nearer than 100.
#[test]
fn the_closest_rate_is_shown() {
    let r = get("2021-01-01, -100;2022-01-01, 250;2023-01-01, -100");
    assert_eq!((r.rates_percent.len(), r.xirr_percent), (2, Some(-50.0)));
}
