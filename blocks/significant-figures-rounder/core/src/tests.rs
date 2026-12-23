use super::*;

fn options(figures: f64, rounding: &str, comma: &str) -> Options {
    Options::new(figures, rounding, "", comma).unwrap()
}

fn all(input: &str, comma: &str) -> Vec<String> {
    let results = round_all(input, options(12.0, "", comma)).unwrap_or_else(|e| panic!("{input}: {e}"));
    // Back to the value that was read, without the added zeros.
    let trim = |s: &str| match s.contains('.') {
        true => s.trim_end_matches('0').trim_end_matches('.').to_string(),
        false => s.to_string(),
    };
    results.iter().map(|r| trim(&r.decimal)).collect()
}

fn one(input: &str, figures: usize, rounding: &str) -> Rounded {
    let mut results = round_all(input, options(figures as f64, rounding, "")).unwrap_or_else(|e| panic!("{input}: {e}"));
    assert_eq!(results.len(), 1, "{input}");
    results.remove(0)
}

fn error(input: &str) -> String {
    round_all(input, options(3.0, "", "")).expect_err(input)
}

fn check(table: &[(&str, usize, &str)], rounding: &str) {
    for (input, figures, expected) in table {
        assert_eq!(one(input, *figures, rounding).rounded, *expected, "{input} to {figures}, {rounding}");
    }
}

// --- Expected values published by others ---

/// NIST Special Publication 811, B.7.1 "Rounding numbers" (ties go to the even digit).
#[test]
fn nist_sp_811() {
    check(
        &[
            ("6.9749515", 3, "6.97"),
            ("6.9749515", 2, "7.0"),
            ("6.9749515", 5, "6.9750"),
            ("6.9749515", 7, "6.974952"),
            ("6.9749505", 7, "6.974950"),
        ],
        "half-even",
    );
}

/// Wikipedia, "Significant figures": the two tables and the examples in the text.
/// Where the article gives both ties, the first is half-even and the second half-up.
#[test]
fn wikipedia_significant_figures() {
    let both = [
        ("12.345", 6, "12.3450"),
        ("12.345", 5, "12.345"),
        ("12.345", 3, "12.3"),
        ("12.345", 2, "12"),
        ("12.345", 1, "10"),
        ("0.012345", 7, "0.01234500"),
        ("0.012345", 6, "0.0123450"),
        ("0.012345", 5, "0.012345"),
        ("0.012345", 3, "0.0123"),
        ("0.012345", 2, "0.012"),
        ("0.012345", 1, "0.01"),
        ("1.2459", 3, "1.25"),
        ("1254", 2, "1300"),
        ("14.895", 3, "14.9"),
        ("1.35", 2, "1.4"),
    ];
    check(&both, "half-up");
    check(&both, "half-even");
    check(&[("12.345", 4, "12.34"), ("0.012345", 4, "0.01234"), ("1.25", 2, "1.2")], "half-even");
    check(&[("12.345", 4, "12.35"), ("0.012345", 4, "0.01235"), ("1.25", 2, "1.3")], "half-up");
}

/// Wikipedia, "Rounding": 23217 to 3 is 23200, 300999999 to 3 is 3.01 × 10^8.
#[test]
fn wikipedia_rounding() {
    assert_eq!(one("23217", 3, "").rounded, "23200");
    assert_eq!(one("300999999", 3, "").scientific, "3.01 × 10^8");
}

/// Worked examples on calculatorsoup.com, omnicalculator.com, inchcalculator.com and
/// albert.io (half up). CalculatorSoup writes 305.459 to 3 figures as "305.".
#[test]
fn published_calculator_examples() {
    check(
        &[
            ("356", 2, "360"),
            ("305.459", 1, "300"),
            ("305.459", 2, "310"),
            ("305.459", 3, "305"),
            ("305.459", 4, "305.5"),
            ("305.459", 5, "305.46"),
            ("24.0725", 3, "24.1"),
            ("0.004562", 2, "0.0046"),
            ("3,453,528", 4, "3454000"),
            ("432500", 3, "433000"),
            ("2648", 2, "2600"),
            ("375.09", 1, "400"),
            ("375.09", 6, "375.090"),
            ("375.09", 10, "375.0900000"),
            ("03570", 2, "3600"),
            ("0.27853", 3, "0.279"),
            ("9.996", 3, "10.0"),
        ],
        "half-up",
    );
}

/// Python 3.13.5: decimal.Context(prec=figures, rounding=...).create_decimal(input),
/// quantized to the last significant place. Columns: half-up, half-even.
#[test]
fn python_decimal() {
    for (input, figures, up, even) in [
        ("2.675", 3, "2.68", "2.68"),
        ("1.005", 3, "1.01", "1.00"),
        ("-2.5", 1, "-3", "-2"),
        ("0.00099996", 4, "0.001000", "0.001000"),
        ("999.95", 4, "1000", "1000"),
        ("123456789012345678901234567890", 20, "123456789012345678900000000000", "123456789012345678900000000000"),
        ("6.02214076e23", 4, "602200000000000000000000", "602200000000000000000000"),
        ("9.5", 1, "10", "10"),
        ("104.50", 3, "105", "104"),
        ("0.3000000000000000444", 16, "0.3000000000000000", "0.3000000000000000"),
    ] {
        check(&[(input, figures, up)], "half-up");
        check(&[(input, figures, even)], "half-even");
    }
}

// --- Notes and notation ---

#[test]
fn zeros_that_look_insignificant_get_a_note() {
    let note = |input, figures| one(input, figures, "").note;
    assert_eq!(note("1000.4", 2).unwrap(), "Written as 1000, this looks like 1 significant figure. Write 1.0 × 10^3 to show 2.");
    assert_eq!(note("119.96", 3).unwrap(), "Written as 120, this looks like 2 significant figures. Write 1.20 × 10^2 or 120. with a decimal point to show 3.");
    assert_eq!(note("1234", 2), None); // 1200 already reads as two figures
    assert_eq!(note("1004", 4), None);
    let scientific = Options::new(2.0, "", "scientific", "").unwrap();
    assert_eq!(round_all("1000.4", scientific).unwrap()[0].note, None);
}

#[test]
fn added_zeros_get_a_note() {
    let r = one("5", 3, "");
    assert_eq!(r.rounded, "5.00");
    assert!(r.note.unwrap().contains("only 1 significant figure. "));
    assert_eq!(one("5.00", 3, "").note, None);
}

#[test]
fn ties_name_the_other_result() {
    assert!(one("-2.5", 1, "").note.unwrap().contains("half-even rounding gives -2 instead"));
    assert!(one("2.50", 1, "half-even").note.unwrap().contains("half-up rounding gives 3 instead"));
    assert_eq!(one("3.5", 1, "").note, None); // 4 either way
    assert_eq!(one("2.51", 1, "half-even").rounded, "3");
    let e = Options::new(1.0, "", "e-notation", "").unwrap();
    assert!(round_all("250", e).unwrap()[0].note.as_ref().unwrap().contains("gives 2e2 instead"));
}

#[test]
fn zero_keeps_its_digits() {
    for (input, expected) in [("0", "0"), ("-0", "0"), ("0.00", "0.00"), ("-.0", "0.0"), ("000", "0"), ("0e999999999999999999999", "0")] {
        let r = one(input, 3, "");
        assert_eq!((r.rounded.as_str(), r.e_notation.as_str()), (expected, "0"), "{input}");
        assert!(r.note.unwrap().contains("no significant figures"));
    }
}

#[test]
fn notations() {
    let show = |input: &str, notation| {
        let r = round_all(input, Options::new(3.0, "", notation, "").unwrap()).unwrap().remove(0);
        (r.rounded, r.e_notation)
    };
    assert_eq!(show("-0.000012345", "decimal"), ("-0.0000123".into(), "-1.23e-5".into()));
    assert_eq!(show("-0.000012345", "scientific"), ("-1.23 × 10^-5".into(), "-1.23e-5".into()));
    assert_eq!(show("99999", "e-notation"), ("1.00e5".into(), "1.00e5".into()));
    assert_eq!(one("0.95", 1, "").e_notation, "1e0");
}

// --- Input ---

#[test]
fn accepted_forms() {
    for (input, expected) in [
        ("+.5", "0.5"),
        ("1500.", "1500"),
        ("\u{feff} −12.5 ", "-12.5"),
        ("1.2E+03", "1200"),
        ("1.2 x 10^3", "1200"),
        ("1.2×10⁻³", "0.0012"),
        ("1.2 * 10^(-3)", "0.0012"),
        ("1.2·10^{3}", "1200"),
        ("1.2*10**3", "1200"),
        ("1'234'567", "1234567"),
        ("1\u{202f}234\u{a0}567.5", "1234567.5"),
    ] {
        assert_eq!(all(input, ""), [expected], "{input}");
    }
}

#[test]
fn lists() {
    for input in ["1.5\n2.25\r\n\n30", "1.5; 2.25;30;", "1.5\t2.25\t30", "1.5, 2.25, 30", "1.5,2.25,30", "[1.5, 2.25, 30]", "1.5 2.25 30", "1.5,\n2.25 , 30"] {
        assert_eq!(all(input, ""), ["1.5", "2.25", "30"], "{input:?}");
    }
    assert_eq!(all("1.2 x 10^3 3.4 × 10⁵", ""), ["1200", "340000"]);
}

/// Input that a person could mean in two ways: rejected with the readings, and each
/// reading can be had by following the message.
#[test]
fn ambiguous_input_is_rejected() {
    for (input, message) in [
        ("1,500", "1500 (comma = thousands) or 1.500 (comma = decimal) or 2 numbers (comma = separator)"),
        ("1,5", "1.5 (comma = decimal) or 2 numbers"),
        ("0,500", "0.500 (comma = decimal) or 2 numbers"),
        ("12,34,567", "1234567 (comma = thousands) or 3 numbers"),
        ("1.234,56", "1234.56 (comma = decimal) or 2 numbers"),
        ("1,234,56", "comma in the wrong place, or a list of 3 numbers"),
        ("0,123,456", "comma in the wrong place"),
        ("12,3,456.7", "comma in the wrong place"),
        ("1 500", "could be one number with a space"),
        ("6.974 951 5", "could be one number with a space"),
        ("12.5 1 234.5", "\"1 234.5\" could be one number"),
        ("1.23 x 10-4", "with the ^"),
        ("1.23 x 104", "with the ^"),
        ("- 5", "space after the sign"),
        ("5-10", "range or a calculation"),
        ("1.234.567", "write 1234567 or set comma to decimal"),
        ("1.23(4)", "uncertainty"),
        ("(1234)", "minus sign"),
        ("1/4", "fraction or a date"),
    ] {
        let e = error(input);
        assert!(e.contains(message), "{input}: {e}");
    }
    assert_eq!(all("1,500", "thousands"), ["1500"]);
    assert_eq!(all("1,500", "decimal"), ["1.5"]);
    assert_eq!(all("1,500", "separator"), ["1", "500"]);
    assert_eq!(all("12,34,567", "thousands"), ["1234567"]);
    assert_eq!(all("1.234,56", "decimal"), ["1234.56"]);
    assert_eq!(all("1500", ""), ["1500"]);
    assert_eq!(all("1; 500", ""), ["1", "500"]);
    assert_eq!(all("1,234,56", "separator"), ["1", "234", "56"]);
    assert_eq!(all("1, 234, 56", ""), ["1", "234", "56"]);
    assert_eq!(all("1.5,250,300", ""), ["1.5", "250", "300"]);
    assert_eq!(all("1,2,30", ""), ["1", "2", "30"]);
    assert_eq!(all("-1,-250", ""), ["-1", "-250"]);
}

/// Accepted with a note that names the reading.
#[test]
fn likely_thousands_separators_are_noted() {
    for (input, expected) in [("1,234,567", "1234567"), ("-1,234.5", "-1234.5"), ("100,200,300", "100200300")] {
        assert_eq!(all(input, ""), [expected]);
        assert!(one(input, 3, "").note.unwrap().contains("read as thousands separators"));
    }
    assert!(one("1.234.567,8", 3, "").note.unwrap().contains("decimal mark"));
}

#[test]
fn comma_setting() {
    assert_eq!(all("1,5\n2,25; 1.234.567; 0.125; 3.5, 6.022e3", "decimal"), ["1.5", "2.25", "1234567", "0.125", "3.5", "6022"]);
    let fails = |input, comma| round_all(input, options(3.0, "", comma)).unwrap_err();
    assert!(fails("1.234", "decimal").contains("Write 1234 or 1,234"));
    assert!(fails("1,5", "thousands").contains("groups of three digits"));
    assert!(fails("1,2,3", "decimal").contains("decimal comma"));
    assert!(fails("1,x", "separator").contains("one part is not a number"));
}

#[test]
fn errors_say_what_to_do() {
    for (input, message) in [
        ("", "no number to round"),
        ("[]", "no number to round"),
        ("12\nhello 😀", "Value 2: \"hello\" is not a number"),
        ("5 kg", "Leave out units"),
        ("$5", "currency"),
        ("45%", "without %"),
        ("1.2.3", "more than one decimal point"),
        ("1,,2", "extra comma"),
        ("２５", "is not a number"),
        ("NaN", "is not a number"),
        ("1e301", "1e-300"),
        ("1e-99999999999999999999", "1e-300"),
        ("1e1.5", "not a plain number"),
        ("12 34'5", "groups of three"),
        ("é5,ü", "not a plain number"),
        (".", "is not a number"),
    ] {
        let e = error(input);
        assert!(e.contains(message), "{input}: {e}");
    }
    for figures in [0.0, -1.0, 2.5, 101.0, f64::NAN, f64::INFINITY] {
        assert!(Options::new(figures, "", "", "").unwrap_err().contains("whole number from 1 to 100"));
    }
    assert!(Options::new(3.0, "up", "", "").unwrap_err().contains("half-even"));
}

#[test]
fn limits() {
    let o = options(100.0, "", "");
    assert_eq!(round_all(&"9e-300\n".repeat(MAX_VALUES), o).unwrap().len(), MAX_VALUES);
    assert!(round_all(&"9\n".repeat(MAX_VALUES + 1), o).unwrap_err().contains("more than 2000"));
    assert_eq!(one(&format!("0.{}", "3".repeat(MAX_CHARS - 2)), 3, "").rounded, "0.333");
    assert!(error(&"3".repeat(MAX_CHARS + 1)).contains("longer than 100000"));
    assert!(error(&"é".repeat(MAX_CHARS)).contains("not a number"));
    assert_eq!(one("9.99e300", 1, "").e_notation, "1e301");
}

#[test]
fn page_text() {
    let text = |input, notation| {
        let o = Options::new(3.0, "", notation, "").unwrap();
        report(&round_all(input, o).unwrap(), o)
    };
    assert_eq!(text("1234.5", ""), "1230\n\nScientific: 1.23 × 10^3");
    assert_eq!(text("1234.5", "scientific"), "1.23 × 10^3\n\nDecimal: 1230");
    assert_eq!(text("1234.5\n0.0045678", ""), "1234.5\t1230\n0.0045678\t0.00457");
    assert!(text("1234.5\n0", "").ends_with("0\t0\n\nNote for 0: Zero has no significant figures, so it is left as it is."));
    assert!(text(&"5\n".repeat(12), "").ends_with("2 more values have notes. Enter them separately to see them."));
}
