use super::*;

fn reads(text: &str, plain: &str) {
    assert_eq!(read(text), Ok(Number { plain: plain.into(), alternative: None, note: None }), "{text}");
}

fn noted(text: &str, plain: &str, part: &str) {
    let n = read(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert_eq!(n.plain, plain, "{text}");
    assert!(n.note.as_deref().is_some_and(|n| n.contains(part)), "{text}: {:?}", n.note);
}

#[test]
fn clear_numbers() {
    for (text, plain) in [
        ("1500", "1500"), (" 12.5 ", "12.5"), ("+7", "7"), (".5", "0.5"), ("5.", "5"), ("007", "7"), ("-0", "0"), ("-0.00", "0.00"),
        ("0.500", "0.500"), ("0.123", "0.123"), ("1234.567", "1234.567"), ("\u{2212}3", "-3"), ("\u{2013} 3", "-3"),
        ("1,234.56", "1234.56"), ("1.234,56", "1234.56"), ("1,234,567", "1234567"), ("1.234.567", "1234567"), ("1,234,567.891", "1234567.891"),
        ("1 500", "1500"), ("1\u{a0}500,25", "1500.25"), ("1\u{202f}234\u{202f}567", "1234567"), ("1'500.5", "1500.5"), ("1\u{2019}500", "1500"), ("1_000", "1000"),
        // ISO 80000-1 separates groups of three with a space; India writes lakh and crore.
        ("1,00,000", "100000"), ("12,34,56,789.5", "123456789.5"),
        // Only one reading as one number
        ("1,5", "1.5"), ("0,5", "0.5"), ("2,50", "2.50"), ("1234,567", "1234.567"), ("0,125", "0.125"), (",5", "0.5"), ("5,", "5"), ("1 500,25", "1500.25"),
        ("6.02e23", "602000000000000000000000"), ("1E-5", "0.00001"), ("1e+05", "100000"), ("-2.5e3", "-2500"), ("+.5e-2", "0.005"), ("12.34e1", "123.4"), ("0e5", "0"),
        ("\u{feff}1500", "1500"), ("\u{200e}15\u{200e}", "15"), ("+ 5", "5"), ("9007199254740993", "9007199254740993"),
    ] {
        reads(text, plain);
    }
}

#[test]
fn two_readings_get_a_note() {
    noted("1,500", "1500", "thousands separator. If you mean 1.5, write it like that");
    noted("-1,500", "-1500", "If you mean -1.5,");
    noted("1.500", "1.500", "decimal mark. If you mean 1500, write it like that");
    noted("12.345", "12.345", "If you mean 12345");
    noted("1,000", "1000", "If you mean 1.0,");
    assert_eq!(read("1,500").unwrap().alternative.as_deref(), Some("1.5"));
    assert_eq!(read("-1.500").unwrap().alternative.as_deref(), Some("-1500"));
    assert_eq!(read("1.500e3").unwrap().alternative.as_deref(), Some("1500000"));
}

/// What a note recommends must itself be clear.
#[test]
fn advice_works() {
    assert!(read("1500").unwrap().note.is_none());
    for (text, other) in [("1.500", "1500"), ("12.345", "12345")] {
        assert!(read(text).unwrap().note.unwrap().contains(other));
        reads(other, other);
    }
}

#[test]
fn refused() {
    for text in [
        "", "  ", "-", ".", ",", "-.", "abc", "12a", "1 2", "1,2,3", "1,,500", "1,50,00", "1.2.3", "1,234.567,8", "1,234.567.890", "0,500,000",
        "1,500,", "1 500 00", "1 234,567 890", "--5", "+-5", "5-", "1e", "1e5.5", "e5", "1e401", "1e-401", "1e99999999999", "1\t500", "1\n500", "1\u{200e}5", "٣", "１２", "1/2", "50%", "$5", "NaN", "inf", "0x10", "1'50",
    ] {
        assert!(read(text).is_err(), "{text}: {:?}", read(text));
    }
    assert!(read(&"1".repeat(MAX_CHARS)).is_ok());
    let long = read(&"é".repeat(5000)).unwrap_err();
    assert!(long.chars().count() < 100, "{long}");
}

#[test]
fn as_f64() {
    assert_eq!(read("1.234,5").unwrap().to_f64(), Ok(1234.5));
    assert!(read("1e400").unwrap().to_f64().unwrap_err().contains("too large"));
    assert!(read("1e-400").unwrap().to_f64().unwrap_err().contains("close to zero"));
    assert_eq!(read("0e-400").unwrap().to_f64(), Ok(0.0));
}

#[test]
fn as_i64() {
    assert_eq!(read("-9,223,372,036,854,775,808").unwrap().to_i64(), Ok(i64::MIN));
    assert_eq!(read("5.00").unwrap().to_i64(), Ok(5));
    assert_eq!(read("1.5e3").unwrap().to_i64(), Ok(1500));
    assert!(read("5.5").unwrap().to_i64().unwrap_err().contains("not a whole number"));
    assert!(read("1e19").unwrap().to_i64().unwrap_err().contains("too large"));
}

#[test]
fn shown() {
    for (v, digits, text) in [
        (0.1 + 0.2, 12, "0.3"), (1.0, 12, "1"), (-2.50, 12, "-2.5"), (0.0, 12, "0"), (-0.0, 12, "0"), (1234567.891, 12, "1234567.891"),
        (100.0, 2, "100"), (9.99, 2, "10"), (0.0999, 2, "0.1"), (123456.0, 3, "123000"), (1e21, 12, "1000000000000000000000"), (1.5e-7, 12, "0.00000015"),
        (2.0 / 3.0, 5, "0.66667"), (f64::INFINITY, 12, "inf"),
        // Halves away from zero
        (0.125, 2, "0.13"), (2.5, 1, "3"), (-2.5, 1, "-3"), (1.005, 3, "1.01"), (5e-324, 3, &format!("0.{}5", "0".repeat(323))), (999.5, 3, "1000"),
    ] {
        assert_eq!(plain(v, digits), text, "{v}");
    }
    for (v, decimals, text) in [
        (1234.5, 2, "1234.50"), (1.005, 2, "1.01"), (0.1 + 0.2, 2, "0.30"), (-0.001, 2, "0.00"), (-0.005, 2, "-0.01"), (0.0, 2, "0.00"), (0.5, 0, "1"), (0.4, 0, "0"),
        (0.05, 0, "0"), (0.05, 1, "0.1"), (99.995, 2, "100.00"), (1e21, 2, "1000000000000000000000.00"), (3.0, 0, "3"), (0.004, 2, "0.00"), (0.0004, 2, "0.00"),
    ] {
        assert_eq!(fixed(v, decimals), text, "{v}");
    }
    for (plain, text) in [("1234567.891", "1,234,567.891"), ("-1234", "-1,234"), ("999", "999"), ("-100", "-100"), ("0.12345", "0.12345"), ("1e21", "1e21"), ("inf", "inf"), ("", ""), ("1.", "1.")] {
        assert_eq!(group(plain), text);
    }
}

/// Every f64 written with 17 digits is read back as the same number.
#[test]
fn round_trip() {
    let mut x = 0x9e37_79b9_7f4a_7c15_u64;
    for _ in 0..20_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let v = f64::from_bits(x);
        if !v.is_finite() || v.abs() > 1e300 || v.abs() < 1e-300 {
            continue;
        }
        assert_eq!(read(&plain(v, 17)).unwrap().to_f64(), Ok(v));
    }
}
