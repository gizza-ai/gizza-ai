//! How text is read. Expected values are what the text says, or numpy-financial where noted.
use super::tests::with;
use super::*;

/// A loan with these fields changed.
fn loan(f: impl Fn(&mut Input<'static>)) -> Result<Solution, String> {
    calculate(&with(|i| {
        (i.solve_for, i.periods, i.rate, i.present_value) = ("payment", "360", "6", "200000");
        f(i);
    }))
}

fn has(s: &Solution, note: &str) -> bool {
    s.notes.iter().any(|n| n.contains(note))
}

/// Every one of these could be meant in two ways: an error that says how to write it, or a note.
#[test]
fn ambiguous_input() {
    let fails = |f: &dyn Fn(&mut Input<'static>), message: &str| {
        let error = loan(f).unwrap_err();
        assert!(error.contains(message), "{message}: {error}");
    };
    // 1. 0.05 is 0.05% or 5%
    fails(&|i| i.rate = "0.05", "could mean 0.05% or 5%. Write it in percent with a % sign, such as 5%");
    fails(&|i| i.rate = "-.5", "could mean -0.5% or -50%");
    assert_eq!(loan(|i| i.rate = "0.05%").unwrap().rate_percent_per_year, 0.05);
    // 2. 6% a month, or a year
    fails(&|i| i.rate = "6% monthly", "6% per year, compounded 12 times a year, or 6% each time");
    fails(&|i| i.rate = "6% quarterly", "write 24%");
    // 3. 30 payments or years
    let s = loan(|i| i.periods = "30").unwrap();
    assert!(s.periods == 30.0 && has(&s, "read as 30 payments, not years. If you mean 30 years, write \"30 years\""));
    assert!(!has(&loan(|i| i.periods = "360").unwrap(), "not years"));
    assert!(!has(&loan(|i| (i.periods, i.payments_per_year) = ("30", "1")).unwrap(), "not years"));
    // 4. 1.500 is 1.5 or 1500; 1,500 is clear for money
    fails(&|i| i.present_value = "200.000", "could mean 200.000 or 200000");
    assert_eq!(loan(|i| i.present_value = "1,500").unwrap().present_value, 1500.0);
    // 5. 5m is five thousand or million, and 1,500k
    fails(&|i| i.present_value = "5m", "thousand or million");
    fails(&|i| i.present_value = "1,500k", "could mean 1500 or 1.5 k");
    // 6. 5 years 60 months: the same twice, or 10 years
    fails(&|i| i.periods = "5 years 60 months", "not both");
    fails(&|i| i.periods = "30 years (360 months)", "is not a number of periods");
    // 7. 6,125 is a decimal comma
    let s = loan(|i| i.rate = "6,125").unwrap();
    assert!(s.rate_percent_per_year == 6.125 && has(&s, "read as 6.125%"));
    // 8. PV and FV both positive: signs forgotten, or meant
    assert!(has(&loan(|i| i.future_value = "5000").unwrap(), "PV and FV are both positive"));
    // 9. APR is nominal in the US and effective in the EU
    assert!(has(&loan(|i| i.rate = "6% APR").unwrap(), "as in the US"));
    fails(&|i| i.rate = "6% APY", "Set compounds_per_year to 1");
    assert!(loan(|i| (i.rate, i.compounds_per_year) = ("6% APY", "1")).is_ok());
    // 10. 650 is percent or basis points
    fails(&|i| i.rate = "650", "percent or basis points");
    // 11. A value for what is calculated
    assert!(has(&loan(|i| i.payment = "500").unwrap(), "\"500\" was not used"));
    // 12. One number with a space, or two numbers
    assert!(has(&loan(|i| i.present_value = "500 600").unwrap(), "read as one number, 500600"));
    // 13. A rate per month
    let s = loan(|i| i.rate = "0.5% per month").unwrap();
    assert!(s.rate_percent_per_year == 6.0 && has(&s, "0.5% per payment period is 6% a year"));
    fails(&|i| i.rate = "1.5% per quarter", "Write 6%");
}

/// A comma for thousands that was left out or misplaced. The two values are the text with the
/// comma as a decimal mark (ISO 80000-1, 7.3.2) and without it. Grouping is by three digits, or
/// in India by two after the first three (Unicode CLDR, patterns #,##0.### and #,##,##0.###).
#[test]
fn misplaced_comma() {
    for (text, one, other) in [
        ("2000,000", "2000", "2000000"), ("20,0000", "20", "200000"), ("1,0000", "1", "10000"), ("200000,000", "200000", "200000000"),
        ("$2000,000", "2000", "2000000"), ("2000,000k", "2000", "2000000"), ("1234,5678", "1234.5678", "12345678"), ("01,500", "1.5", "1500"),
        (",500", "0.5", "500"), ("200 000,000", "200000", "200000000"), ("20,0000e1", "200", "2000000"),
    ] {
        let message = format!("could mean {one} or {other}, because the comma");
        for error in [loan(|i| i.present_value = text), loan(|i| i.future_value = text)] {
            let error = error.unwrap_err();
            assert!(error.contains(&message), "{text}: {error}");
        }
    }
    let payment = calculate(&with(|i| (i.solve_for, i.periods, i.rate, i.payment) = ("future_value", "60", "5", "2000,000")));
    assert!(payment.unwrap_err().starts_with("PMT (payment): \"2000,000\" could mean"));
    assert!(loan(|i| i.periods = "1,0000").unwrap_err().contains("could mean 1 or 10000"));
    // The advice works
    assert_eq!(loan(|i| i.present_value = "2000000").map(|s| (s.present_value, s.notes.len())), Ok((2e6, 1)));

    // A decimal mark that could be a typing error: a note
    for (text, value, note) in [
        ("200,00", 200.0, "\"200,00\" was read as 200, with the comma as the decimal mark. If the comma was meant for thousands"),
        ("1199,10", 1199.1, "was read as 1199.1, with the comma"), ("1,5 million", 1.5e6, "\"1,5\" was read as 1.5, with the comma"), ("0,500", 0.5, "was read as 0.5, with the comma"),
        ("2000.000", 2000.0, "was read as 2000, with the point as the decimal mark. If the point was meant for thousands"), ("20.0000", 20.0, "was read as 20, with the point"),
    ] {
        let s = loan(|i| i.present_value = text).unwrap();
        assert!(s.present_value == value && has(&s, note), "{text}: {:?}", s.notes);
    }
    let s = loan(|i| i.periods = "3,60").unwrap();
    assert!(s.periods == 3.6 && has(&s, "was read as 3.6, with the comma"));
    for (text, note) in [("6,25", "read as 6.25%, with the comma"), ("-6,25", "read as -6.25%, with the comma")] {
        assert!(has(&loan(|i| i.rate = text).unwrap(), note), "{text}");
    }
    // Clear: no note about a mark
    for text in ["200,000", "2,000,000", "20,00,000", "1,199.10", "1.199,10", "1199.10", "1234.5678", "2000.1250", "0.500", ".500", "1 199,10"] {
        let s = loan(|i| i.present_value = text).unwrap();
        assert!(!has(&s, "decimal mark"), "{text}: {:?}", s.notes);
    }
}

#[test]
fn amounts() {
    for (text, value) in [
        ("200,000", 2e5), ("200 000", 2e5), ("200\u{a0}000", 2e5), ("200'000", 2e5), ("200k", 2e5), ("200 K", 2e5), ("0.2 million", 2e5), ("0.2M", 2e5),
        ("$200,000.00", 2e5), ("200000 USD", 2e5), ("€ 200.000,00", 2e5), ("200000 euros", 2e5), ("2e5", 2e5), ("2 lakh", 2e5), ("2,00,000", 2e5), ("Rs.500", 500.0), ("Rs. 500", 500.0),
        ("1,199.10", 1199.1), ("1.199,10", 1199.1), ("-$500", -500.0), ("$-500", -500.0), ("\u{2212}500", -500.0), ("(1,199.10)", -1199.1), ("$(500)", -500.0), ("($500)", -500.0), ("+500", 500.0), (" 500\n", 500.0),
    ] {
        assert_eq!(loan(|i| i.present_value = text).map(|s| s.present_value), Ok(value), "{text}");
    }
    for text in ["about 500", "500 (net)", "500 60", "500; 600", "200k to 250k", "500-600", "500-", "--500", "5%", "PV = 500", "PV\n500", "$500 EUR", "abc", "五百", "é", "€", "-", "()", "500 a month", "1,50,0", "1e999", "2e12"] {
        assert!(loan(|i| i.present_value = text).is_err(), "{text}");
    }
    let payment = |text, p| calculate(&with(|i| (i.solve_for, i.periods, i.rate, i.payment, i.payments_per_year) = ("future_value", "60", "5", text, p))).map(|s| s.payment);
    for text in ["500 a month", "500/month", "$500 per month", "500 monthly", "500 USD / month", "500 each month"] {
        assert_eq!(payment(text, "12"), Ok(500.0), "{text}");
        assert!(payment(text, "52").unwrap_err().contains("Make them the same"), "{text}");
    }
    let error = loan(|i| (i.present_value, i.future_value) = ("€200000", "$5")).unwrap_err();
    assert!(error.contains("nothing is converted"));
    assert!(loan(|i| (i.present_value, i.future_value) = ("200000 USD", "$5")).is_ok());
}

#[test]
fn rates_and_periods() {
    for text in ["6", "6%", "6 %", "6.0", "6 percent", "6% a year", "6%/year", "6% p.a.", "6% per annum", "6% nominal", "6% compounded monthly", "6% a year, compounded monthly", "+6"] {
        assert_eq!(loan(|i| i.rate = text).map(|s| s.rate_percent_per_year), Ok(6.0), "{text}");
    }
    for text in ["6%/12", "5 5/8%", "5¼%", "6% 7%", "6-7%", "about 6%", "600 bp", "$6", "6% compounded daily", "abc", "ß", "20000%", "-100%", "6% (fixed)"] {
        assert!(loan(|i| i.rate = text).is_err(), "{text}");
    }
    assert_eq!(loan(|i| i.rate = "-1").unwrap().rate_percent_per_year, -1.0);
    for (text, p, n) in [
        ("30 years", "12", 360.0), ("30years", "12", 360.0), ("30-year", "12", 360.0), ("30 Y", "12", 360.0), ("2 years 6 months", "12", 30.0), ("2 years, 6 months", "12", 30.0), ("2y6m", "12", 30.0),
        ("2 years and 6 months", "4", 10.0), ("360 months", "12", 360.0), ("360 months", "1", 30.0), ("18 months", "26", 39.0), ("1,200", "12", 1200.0), ("360 payments", "12", 360.0), ("360 monthly payments", "12", 360.0),
        ("1.5 years", "12", 18.0), ("10 quarters", "4", 10.0), ("104 weeks", "52", 104.0), ("104 weeks", "26", 52.0), ("90 days", "365", 90.0), ("24.5", "12", 24.5),
    ] {
        assert_eq!(loan(|i| (i.periods, i.payments_per_year) = (text, p)).map(|s| s.periods), Ok(n), "{text}");
    }
    for text in ["0", "-12", "0 years", "abc", "360 480", "90 days", "1.200", "100001", "30 years mortgage", "6 months 2 years", "2 years 6", "1 year 12 months", "N=360", "年"] {
        assert!(loan(|i| i.periods = text).is_err(), "{text}");
    }
}

#[test]
fn missing_and_unknown() {
    for (f, message) in [
        (Box::new(|i: &mut Input<'static>| i.rate = "") as Box<dyn Fn(&mut Input<'static>)>, "I/Y (rate): this is missing"),
        (Box::new(|i| i.periods = " "), "N (periods): this is missing"),
        (Box::new(|i| i.present_value = ""), "There is no amount of money"),
        (Box::new(|i| i.solve_for = ""), "solve_for: this is missing. Use one of: payment,"),
        (Box::new(|i| i.solve_for = "pmt"), "solve_for: \"pmt\" is not possible"),
        (Box::new(|i| i.payments_per_year = "3"), "Use one of: 1, 2, 4"),
    ] {
        let error = loan(f).unwrap_err();
        assert!(error.contains(message), "{error}");
    }
    let long: &'static str = Box::leak("9".repeat(5000).into_boxed_str());
    for error in [loan(|i| i.periods = long), loan(|i| i.rate = long), loan(|i| i.present_value = long), loan(|i| i.payment = long), loan(|i| i.mode = long)] {
        assert!(error.unwrap_err().len() < 200);
    }
}

/// The modes set the signs. Values: numpy-financial 1.0.0, pmt, fv and nper.
#[test]
fn modes() {
    let solve = |mode, solve_for, n, rate, pv, pmt, fv| {
        calculate(&with(|i| (i.mode, i.solve_for, i.periods, i.rate, i.present_value, i.payment, i.future_value) = (mode, solve_for, n, rate, pv, pmt, fv)))
    };
    let near = |s: &Solution, v: f64| assert!((s.answer - v).abs() < 5e-7, "{} {v}", s.answer);
    near(&solve("savings", "future_value", "120", "5", "10000", "200", "").unwrap(), 47526.55086603624);
    near(&solve("savings", "future_value", "120", "5", "-10000", "-200", "").unwrap(), 47526.55086603624);
    near(&solve("loan", "payment", "120", "5", "100000", "", "20000").unwrap(), -931.8574552459376);
    near(&solve("payout", "periods", "", "4", "100000", "1000", "").unwrap(), 121.84215254462387);
    assert!(solve("loan", "payment", "120", "5", "-100000", "", "").unwrap_err().contains("without a minus sign"));
    assert!(solve("savings", "periods", "", "5", "100", "50", "").unwrap_err().contains("Mode savings needs an FV above 0"));
    assert!(solve("loan", "rate", "60", "", "", "50", "500").unwrap_err().contains("Mode loan needs a PV above 0"));
    for (s, note) in [
        (solve("savings", "payment", "120", "5", "10000", "", "11000"), "already grows to more than FV"),
        (solve("savings", "present_value", "120", "5", "", "200", "11000"), "the payments alone"),
        (solve("loan", "future_value", "60", "5", "1000", "200", ""), "more than the loan needs"),
        (solve("loan", "payment", "12", "5", "1000", "", "5000"), "more than the loan grows to"),
        (solve("payout", "future_value", "120", "5", "1000", "200", ""), "does not last"),
        (solve("payout", "payment", "12", "5", "1000", "", "5000"), "does not grow to FV by itself"),
        (solve("loan", "rate", "10", "", "24000", "400", ""), "The rate is negative"),
    ] {
        let s = s.unwrap();
        assert!(has(&s, note), "{note}: {:?}", s.notes);
    }
}

/// A sign that the mode replaces is not dropped in silence. Values: the same calls without the
/// sign (the modes "take amounts without a sign"), numpy-financial 1.0.0 pmt and fv as in `modes`.
#[test]
fn sign_in_a_named_mode() {
    let solve = |mode, solve_for, pv, pmt, fv| {
        calculate(&with(|i| (i.mode, i.solve_for, i.periods, i.rate, i.present_value, i.payment, i.future_value) = (mode, solve_for, "120", "5", pv, pmt, fv))).unwrap()
    };
    let unused = |s: &Solution| s.notes.iter().filter(|n| n.contains("was not used, because mode")).count();
    for fv in ["-20000", "(20000)", "+20000"] {
        let s = solve("loan", "payment", "100000", "", fv);
        assert!((s.answer + 931.8574552459376).abs() < 5e-7);
        assert!(unused(&s) == 1 && has(&s, &format!("FV (future_value): the sign of \"{fv}\" was not used, because mode loan sets it: this is money that you pay.")), "{:?}", s.notes);
    }
    let s = solve("savings", "future_value", "-10000", "-200", "");
    assert!((s.answer - 47526.55086603624).abs() < 5e-7 && unused(&s) == 2, "{:?}", s.notes);
    assert_eq!(unused(&solve("savings", "future_value", "10000", "200", "")), 0);
    assert_eq!(unused(&solve("payout", "future_value", "-10000", "+50", "")), 1);
    assert_eq!(unused(&solve("signed", "future_value", "-10000", "-200", "")), 0);
}

#[test]
fn text_and_fields_agree() {
    let s = loan(|i| i.periods = "30 years").unwrap();
    assert!(s.report().starts_with("PMT is -1,199.10: you pay 1,199.10 every month, at the end of the period, for 30 years.\n\n  N    payments"), "{}", s.report());
    assert!(s.equation_with_numbers.starts_with("200,000 × (1 + 0.005)^360 + (-1,199.10105031) × (1 + 0.005 × 0)"));
    // Below a cent
    let s = loan(|i| i.present_value = "0.5").unwrap();
    assert!(s.summary.contains("-0.002998") && (s.answer + 0.002997752626).abs() < 1e-11);
    assert_eq!(missing(&with(|i| i.solve_for = "payment")).as_deref(), Some(""));
    assert_eq!(missing(&with(|i| (i.solve_for, i.periods) = ("payment", "5"))).as_deref(), Some("Still to enter: I/Y and an amount of money."));
    assert_eq!(missing(&with(|i| (i.solve_for, i.periods, i.payment) = ("rate", "5", "5"))), None);
}
