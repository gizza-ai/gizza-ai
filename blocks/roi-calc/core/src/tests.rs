use super::*;

fn total(cost: &str, returned: &str, period: &str) -> Roi {
    calculate(&Input { cost, returned, period, ..Input::default() }).unwrap_or_else(|e| panic!("{cost} {returned} {period}: {e}"))
}

fn with_profit(cost: &str, returned: &str, period: &str) -> Result<Roi, String> {
    calculate(&Input { cost, returned, returned_is: "profit", period, ..Input::default() })
}

fn between(cost: &str, returned: &str, start_date: &str, end_date: &str) -> Result<Roi, String> {
    calculate(&Input { cost, returned, start_date, end_date, ..Input::default() })
}

fn error(input: Input) -> String {
    calculate(&input).unwrap_err()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1e-9)
}

/// As published: rounded to the decimals of `text`.
fn shows(v: f64, text: &str) {
    let decimals = text.split_once('.').map_or(0, |(_, f)| f.len());
    assert_eq!(format!("{v:.decimals$}"), text);
}

/// omnicalculator.com/finance/roi, worked examples and FAQ (page of 2026-09-27).
#[test]
fn omni_examples() {
    shows(total("$600,000", "$900,000", "3 years").roi_percent, "50");
    shows(total("250000", "400000", "2 years").roi_percent, "60");
    shows(total("1900.50", "2284.50", "9 months").roi_percent, "20.21");
    shows(total("1900.50", "1371", "").roi_percent, "-27.86");
    shows(with_profit("2000", "1200", "").unwrap().roi_percent, "60");
    assert_eq!(with_profit("100", "30", "").unwrap().total_returned, 130.0);
}

/// inchcalculator.com/roi-calculator: total and annualized ROI.
#[test]
fn inch_calculator_examples() {
    for (cost, back, period, roi, annualized) in [
        ("15000", "45000", "10 years", "200", "11.61"),
        ("24.16", "177.08", "6 years", "632.9", "39.37"),
        ("1", "3", "6 years", "200", "20.09"),
        ("1", "2.50", "4 years", "150", "25.74"),
    ] {
        let r = total(cost, back, period);
        shows(r.roi_percent, roi);
        shows(r.annualized_roi_percent.unwrap(), annualized);
    }
    shows(total("2043.94", "4766.18", "6 years").annualized_roi_percent.unwrap(), "15.16");
}

/// gigacalculator.com ROI calculator: "number of years equals (ending date - starting date) / 365".
#[test]
fn gigacalculator_examples() {
    let r = between("$1000", "$3200", "2023-01-01", "2026-01-01").unwrap();
    shows(r.roi_percent, "220");
    shows(r.annualized_roi_percent.unwrap(), "47");
    shows(total("30000", "36000", "1 year").annualized_roi_percent.unwrap(), "20");
    shows(total("135000", "180000", "").roi_percent, "33");
}

/// calculator.net/roi-calculator.html: 1000 to 2000 in 4.019 years; $50,000 and $70,000 is 40%.
#[test]
fn calculator_net_examples() {
    let r = total("1000", "2000", "4.019 years");
    shows(r.annualized_roi_percent.unwrap(), "18.82");
    shows(total("50000", "70000", "").roi_percent, "40");
}

/// Python 3 `decimal` with 50 digits: (final / cost)^(1 / years) - 1, with days / 365.
#[test]
fn python_decimal_reference() {
    for (cost, back, period, roi, annualized) in [
        ("10000", "12500", "3 years", 25.0, 7.72173450159),
        ("10000", "12500", "18 months", 25.0, 16.0397208403),
        ("10000", "10500", "90 days", 5.0, 21.8805427602),
        ("8000", "6500.50", "26 weeks", -18.74375, -34.0494747383),
        ("1234.56", "9876.54", "7.5 years", 700.004860031, 31.9508979578),
        ("250000", "249999.99", "1 year 6 months 10 days", -4e-6, -2.6188340988e-6),
        ("0.00012345", "0.00054321", "5 quarters", 340.024301337, 227.175917994),
        ("999999999999.99", "1000.01", "200 years", -99.9999999, -9.84288173157),
        ("100", "100.01", "1 day", 0.01, 3.71724113026),
    ] {
        let r = total(cost, back, period);
        assert!(close(r.roi_percent, roi), "{cost}: {}", r.roi_percent);
        assert!(close(r.annualized_roi_percent.unwrap(), annualized), "{cost}: {:?}", r.annualized_roi_percent);
    }
}

/// Day counts from Python 3 `datetime`, rates from `decimal` as above.
#[test]
fn dates_match_python() {
    for (start, end, days, annualized) in [
        ("2024-02-29", "2025-02-28", 365, Some(220.0)),
        ("2024-02-29", "2028-02-29", 1461, Some(33.7214433216)),
        ("2023-01-01", "2026-01-01", 1096, Some(47.3091391868)),
        ("1899-12-31", "2000-03-01", 36585, Some(1.16720771898)),
        // 384,583,525% a year: not shown.
        ("2023-01-31", "2023-02-28", 28, None),
    ] {
        let r = between("1000", "3200", start, end).unwrap();
        assert_eq!(r.holding_days, Some(days));
        match annualized {
            Some(a) => assert!(close(r.annualized_roi_percent.unwrap(), a), "{start}"),
            None => assert_eq!(r.annualized_roi_percent, None),
        }
    }
}

// Inputs a person can mean in two ways.

#[test]
fn ambiguous_separators() {
    let r = total("1,500", "3000", "");
    assert_eq!(r.cost, 1500.0);
    assert!(r.notes[0].contains("1,500 was read as 1500, with a thousands comma"), "{:?}", r.notes);
    let r = total("12,5", "25", "");
    assert_eq!(r.cost, 12.5);
    assert!(r.notes[0].contains("decimal comma"));
    assert!(error(Input { cost: "1.500", returned: "3000", ..Input::default() }).contains("could be 1500 or 1.500"));
    assert!(error(Input { cost: "1500,125", returned: "3000", ..Input::default() }).contains("could be"));
    for several in ["10000, 500", "10 000", "10000 500"] {
        assert!(error(Input { cost: several, returned: "3000", ..Input::default() }).contains("one number or several"), "{several}");
    }
    // Clear enough without a note.
    for (text, value) in [("10,000", 10000.0), ("$1,500", 1500.0), ("$1,234.50", 1234.5), ("1.234,50 €", 1234.5), ("12,34,567", 1234567.0), ("1'234.5", 1234.5), ("10\u{a0}000", 10000.0)] {
        let r = total(text, "20000000", "");
        assert_eq!((r.cost, r.notes.len()), (value, 0), "{text}");
    }
}

#[test]
fn ambiguous_total_or_profit() {
    // 2500 could be the profit on 10000 or all that came back.
    let r = total("10000", "2500", "");
    assert_eq!(r.roi_percent, -75.0);
    assert!(r.notes[0].contains("set returned_is to profit"));
    let r = with_profit("50000", "70000", "").unwrap();
    assert_eq!(r.roi_percent, 140.0);
    assert!(r.notes[0].contains("set returned_is to total"));
    assert!(error(Input { cost: "10000", returned: "12500", returned_is: "gain", ..Input::default() }).contains("must be total"));
}

#[test]
fn ambiguous_period() {
    let bare = |period, period_unit| calculate(&Input { cost: "100", returned: "125", period, period_unit, ..Input::default() });
    assert!(bare("3", "").unwrap_err().contains("could be years, months or days"));
    assert_eq!(bare("3", "months").unwrap().holding_years, Some(0.25));
    assert!(bare("2021", "years").unwrap_err().contains("calendar year"));
    let r = bare("18 months", "years").unwrap();
    assert_eq!(r.holding_years, Some(1.5));
    assert!(r.notes[0].contains("used months"));
    assert!(bare("1.500 days", "").unwrap_err().contains("could be 1500 days or 1.500 days"));
    let r = bare("1,500 days", "").unwrap();
    assert!(r.notes[0].contains("read as 1500 days"));
    // 1.6 years is not 1 year and 6 months.
    assert!(bare("1.6", "years").unwrap().summary.contains("1.6 years (19.2 months)"));
    assert_eq!(bare("1.125 years", "").unwrap().holding_years, Some(1.125));
}

#[test]
fn ambiguous_dates() {
    assert!(between("1", "2", "03/04/2024", "2025-03-04").unwrap_err().contains("two ways"));
    // Three calendar years, but 1096 days.
    let r = between("1", "2", "2023-01-01", "2026-01-01").unwrap();
    assert!(r.notes[0].contains("For exactly 3 years"), "{:?}", r.notes);
    assert!(between("1", "2", "2023-01-01", "2024-01-01").unwrap().notes.is_empty());
}

#[test]
fn ambiguous_amounts() {
    let r = total("1.5M", "2m", "");
    assert_eq!((r.cost, r.total_returned), (1.5e6, 2e6));
    assert!(r.notes[0].contains("read as 1.5 million"));
    let r = with_profit("10000", "(2,000)", "").unwrap();
    assert_eq!(r.roi_percent, -20.0);
    assert!(r.notes[0].contains("read as a loss"));
    assert!(with_profit("10000", "20%", "").unwrap_err().contains("is a percentage"));
    assert!(with_profit("10000", "$500/month", "").unwrap_err().contains("whole time"));
    assert!(error(Input { cost: "CAD 100", returned: "$125", ..Input::default() }).contains("Convert them to one currency"));
}

/// "Annualized" can mean compounded or ROI divided by years: both are given, by name.
#[test]
fn ambiguous_annualized() {
    let r = total("$10,000", "$12,500", "3 years");
    assert_eq!(
        r.report(),
        "ROI: 25.00%\nAnnualized ROI: 7.72% per year\n\n- Profit: $2,500\n- Cost: $10,000\n- Total returned: $12,500 (1.25x the cost)\n- Held for: 3 years\n- Simple average: 8.33% per year (ROI ÷ years, without compounding)"
    );
    assert_eq!(r.summary, "ROI is 25.00%: a profit of $2,500 on a cost of $10,000. Annualized (compounded) that is 7.72% per year over 3 years.");
    assert_eq!(r.simple_annual_roi_percent, Some(8.33333333333));
}

#[test]
fn losses_and_zero() {
    let r = total("10000", "0", "2 years");
    assert_eq!((r.roi_percent, r.annualized_roi_percent), (-100.0, Some(-100.0)));
    let r = with_profit("10000", "-12,000.50", "2 years").unwrap();
    assert_eq!((r.annualized_roi_percent, r.total_returned), (None, -2000.5));
    assert!(r.report().contains("Annualized ROI: does not exist"));
    assert!(r.report().contains("- Loss: 12,000.50\n"), "{}", r.report());
    let r = total("10000", "10000", "2 years");
    assert_eq!((r.roi_percent, r.annualized_roi_percent), (0.0, Some(0.0)));
    assert!(r.report().starts_with("ROI: 0.00%\nAnnualized ROI: 0.00% per year\n\n- Profit: 0\n"), "{}", r.report());
    assert_eq!(with_profit("10000", "\u{2212}$500", "").unwrap().roi_percent, -5.0);
    assert_eq!(with_profit("10000", "$-500", "").unwrap().roi_percent, -5.0);
    assert!(total("1000000000", "1", "").report().starts_with("ROI: -99.9999999"), "{}", total("1000000000", "1", "").report());
}

#[test]
fn no_floating_point_noise() {
    let r = total("0.1", "0.3", "1 year");
    assert_eq!((r.profit, r.roi_percent, r.annualized_roi_percent), (0.2, 200.0, Some(200.0)));
    let r = total("€1234567890.12", "1234567890.13", "");
    assert_eq!(r.profit, 0.01);
    assert!(r.report().contains("Cost: €1,234,567,890.12\n"));
    // Exactly 1.005%, which shows as 1.01.
    assert!(total("100000", "101005", "").report().starts_with("ROI: 1.01%"));
    assert!(total("0.00000001", "1000000", "").report().starts_with("ROI: 10,000,000,000,000,000%\n"), "{}", total("0.00000001", "1000000", "").report());
    assert!(total("0.01", "1000000.01", "").report().starts_with("ROI: 10,000,000,000%\n"));
    assert!(total("BHD 1.2345", "2", "").report().contains("Cost: BHD 1.2345\n"));
    assert!(total("¥150", "300", "").report().contains("Cost: ¥150\n"));
}

#[test]
fn short_periods() {
    let r = total("100", "101", "30 days");
    assert!(r.notes[0].contains("less than a year"));
    let r = total("100", "200", "1 day");
    assert_eq!(r.annualized_roi_percent, None);
    assert!(r.report().contains("Annualized ROI: not shown, above 1,000,000% per year"));
    assert!(total("0.00000001", "999999999999", "1 day").roi_percent.is_finite());
}

#[test]
fn period_forms() {
    for (text, years) in [
        ("1 year, 6 months", 1.5), ("1 yr and 6 mo", 1.5), ("1y6m", 1.5), ("3-year", 3.0), ("2,5 years", 2.5),
        ("365 days", 1.0), ("2 QUARTERS", 0.5), ("36 mos.", 3.0), ("0.5y", 0.5), ("200 years", 200.0),
    ] {
        assert_eq!(total("1", "2", text).holding_years, Some(years), "{text}");
    }
    for (text, message) in [
        ("0 years", "is 0"), ("0.5 days", "from 1 day"), ("201 years", "to 200 years"), ("-3 years", "is negative"), ("3-5 years", "range"),
        ("3 to 5 years", "range"), ("6 months 1 year", "could not be read"), ("1 year 6", "without a unit"), ("1 500 days", "space inside"),
        ("5 hours", "not a unit"), ("drei Jahre", "could not be read"), ("3 ans", "not a unit"), ("1 year 2 years", "could not be read"), (".", "could not be read"), ("3 year\u{301}s", "could not be read"),
    ] {
        let e = error(Input { cost: "1", returned: "2", period: text, ..Input::default() });
        assert!(e.contains(message), "{text}: {e}");
    }
}

#[test]
fn refused() {
    let long = "9".repeat(100_000);
    for (cost, back, message) in [
        ("", "5", "cost is missing"), ("0", "5", "cost is 0"), ("-100", "5", "cost is negative"), ("(100)", "5", "brackets"),
        ("100", "", "returned is missing"), ("100", "-5", "set returned_is to profit"), ("100+20", "5", "add several amounts up"),
        ("100", "5 apples", "not a currency"), ("é😀", "5", "not an amount"), ("1000000000000", "5", "too large"), ("1e5", "5", "not an amount"),
        ("0.123456789", "5", "9 decimals"), (long.as_str(), "5", "too long"), ("1,23", "1,2,3", "not one number"), ("1000 million million", "1", "not"),
    ] {
        let e = error(Input { cost, returned: back, ..Input::default() });
        assert!(e.contains(message), "{cost} {back}: {e}");
    }
    for (start, end, message) in [
        ("2023-02-29", "2024-01-01", "does not exist"), ("2024-04-31", "2025-01-01", "does not exist"), ("2024-13-01", "2025-01-01", "does not exist"),
        ("2024-01-01", "2024-01-01", "same day"), ("2025-01-01", "2024-01-01", "Swap"), ("2024-01-01", "", "end_date is missing"), ("", "2024-01-01", "start_date is missing"),
        ("2024-01-01T00:00+02:00", "2025-01-01", "not a date"), ("２０24-01", "2025-01-01", "not a date"), ("1800-01-01", "2400-01-01", "more than 200"),
    ] {
        let e = between("1", "2", start, end).unwrap_err();
        assert!(e.contains(message), "{start} {end}: {e}");
    }
}

#[test]
fn period_with_dates() {
    let both = |period, start_date, end_date| calculate(&Input { cost: "1", returned: "2", period, start_date, end_date, ..Input::default() });
    // The same length: the period gives exact years.
    for (period, start, end, years) in [("3 years", "2021-03-31", "2024-03-31", 3.0), ("1 month", "2024-01-31", "2024-02-29", 1.0 / 12.0), ("18 months", "2023-01-31", "2024-07-31", 1.5), ("200 years", "1800-01-01", "2000-01-01", 200.0)] {
        let r = both(period, start, end).unwrap();
        assert!(close(r.holding_years.unwrap(), years), "{period}");
        assert!(r.notes[0].contains("agree"), "{:?}", r.notes);
    }
    assert!(both("3 years", "2020-01-01", "2022-01-01").unwrap_err().contains("period is 3 years, but the dates are 731 days apart"));
    // 1096 days apart, and 3 days of difference are allowed either way.
    for (period, accepted) in [("1092 days", false), ("1093 days", true), ("1099 days", true), ("1100 days", false)] {
        assert_eq!(both(period, "2021-03-31", "2024-03-31").is_ok(), accepted, "{period}");
    }
}
