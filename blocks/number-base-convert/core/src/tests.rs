use crate::*;

fn input<'a>(number: &'a str, from: &'a str, to: &'a str) -> Input<'a> {
    Input { number, from_base: from, to_base: to, fraction_digits: None, twos_complement: "off", bits: None, group_digits: false, steps: false }
}

fn conv(number: &str, from: &str, to: &str) -> Conversion {
    convert(&input(number, from, to)).unwrap_or_else(|e| panic!("{number}: {e}"))
}

fn one(number: &str, from: &str, to: &str) -> String {
    conv(number, from, to).results[0].digits.clone()
}

fn error(number: &str, from: &str) -> String {
    convert(&input(number, from, "common")).expect_err(number)
}

fn bits(number: &str, from: &str, to: &str, mode: &str, n: u32) -> Result<Conversion, String> {
    convert(&Input { twos_complement: mode, bits: Some(f64::from(n)), ..input(number, from, to) })
}

// ---- Known answers from outside this code ----

/// Python 3.13: int(s, base).
#[test]
fn python_int() {
    for (s, base, n) in [
        ("zz", "36", "1295"),
        ("-dead", "16", "-57005"),
        ("20012", "3", "167"),
        ("HELLOWORLD", "36", "1767707668033969"),
        ("C9F2C9CD04674EDEA40000000", "16", "1000000000000000000000000000000"),
        ("1447626234640431647336510000000000", "8", "1000000000000000000000000000000"),
    ] {
        assert_eq!(one(s, base, "10"), n, "{s}");
        assert_eq!(one(n, "10", base), s.to_uppercase(), "{n}");
    }
}

/// Worked examples on Wikipedia, "Positional notation": 5305 = 14B9 (hex), 123 = 1111011 = 173 = 7B,
/// A10B (hex) = 41227.
#[test]
fn wikipedia_positional_notation() {
    assert_eq!(one("5305", "10", "16"), "14B9");
    assert_eq!(one("A10B", "16", "10"), "41227");
    let all: Vec<String> = conv("123", "auto", "common").results.into_iter().map(|r| r.digits).collect();
    assert_eq!(all, ["1111011", "173", "123", "7B"]);
}

/// Values printed on rapidtables.com's base converter: 255 in seven bases, 0.625 = 0.101, 64 = 2101 (base 3).
#[test]
fn rapidtables_examples() {
    for (base, digits) in [("2", "11111111"), ("3", "100110"), ("8", "377"), ("12", "193"), ("16", "FF"), ("36", "73")] {
        assert_eq!(one("255", "10", base), digits);
    }
    assert_eq!(one("0.625", "10", "2"), "0.101");
    assert_eq!(one("2101", "3", "10"), "64");
}

/// The IPv6 address space, 2^128 addresses (RFC 4291 has 128-bit addresses; the count is published widely as
/// 340282366920938463463374607431768211456). The highest address is all F.
#[test]
fn ipv6_highest_address() {
    assert_eq!(one(&"F".repeat(32), "16", "10"), "340282366920938463463374607431768211455");
}

/// Python tutorial, "Floating-Point Arithmetic: Issues and Limitations": 1/10 in base 2 is
/// 0.0001100110011001100110011001100110011001100110011...
#[test]
fn python_tutorial_one_tenth() {
    let c = convert(&Input { fraction_digits: Some(49.0), ..input("0.1", "10", "2") }).unwrap();
    assert_eq!(c.results[0].digits, "0.0001100110011001100110011001100110011001100110011");
    assert_eq!((c.results[0].exact, c.results[0].repeating.as_deref()), (false, Some("0.0(0011)")));
    assert!(c.notes[0].contains("repeat forever. They are cut off after 49 digits, not rounded"));
}

/// Pi in hexadecimal: the first words of the Blowfish P-array are its fraction (243F6A88 85A308D3 13198A2E 03707344).
#[test]
fn pi_in_blowfish() {
    let pi = "3.14159265358979323846264338327950288419716939937510";
    assert_eq!(one(pi, "10", "16"), "3.243F6A8885A308D313198A2E03707344");
}

/// Two's complement, eight-bit table on Wikipedia: 127, 126, 2, 1, 0, -1, -2, -126, -127, -128.
#[test]
fn twos_complement_table() {
    for (n, pattern) in [
        ("127", "01111111"), ("126", "01111110"), ("2", "00000010"), ("1", "00000001"), ("0", "00000000"),
        ("-1", "11111111"), ("-2", "11111110"), ("-126", "10000010"), ("-127", "10000001"), ("-128", "10000000"),
    ] {
        assert_eq!(bits(n, "10", "2", "encode", 8).unwrap().results[0].digits, pattern);
        assert_eq!(bits(pattern, "2", "10", "decode", 8).unwrap().results[0].digits, n);
    }
    // C's INT32_MIN and INT64_MIN.
    assert_eq!(bits("-2147483648", "10", "16", "encode", 32).unwrap().results[0].digits, "80000000");
    assert_eq!(bits("0x8000000000000000", "auto", "10", "decode", 64).unwrap().results[0].digits, "-9223372036854775808");
}

// ---- Input that a person could mean in two ways ----

fn noted(number: &str, from: &str, to: &str, digits: &str, note: &str) {
    let c = conv(number, from, to);
    assert_eq!(c.results[0].digits, digits, "{number}");
    assert!(c.notes.iter().any(|n| n.contains(note)), "{number}: {:?}", c.notes);
}

#[test]
fn input_with_two_readings() {
    // Thousands or a decimal comma.
    assert!(error("1,500", "auto").contains("Write 1500 if the comma separates thousands, or 1.500 if"));
    assert!(error("1,5", "10").contains("1.5"));
    assert!(error("0,500", "10").contains("0.500"));
    assert!(error("1.234,5", "10").contains("1234.5"));
    noted("1,234,567", "10", "10", "1234567", "thousands separators: 1234567");
    noted("1,234.5", "10", "10", "1234.5", "thousands separators: 1234.5");
    noted("1.500", "10", "10", "1.5", "1.500 is not 1500");
    assert!(error("1.234.567", "10").contains("more than one point"));
    // Decimal or binary, decimal or octal.
    noted("1010", "auto", "16", "3F2", "If it is binary");
    assert_eq!(one("1010", "2", "10"), "10");
    assert!(conv("1010", "10", "2").notes.is_empty());
    noted("0755", "auto", "10", "755", "If it is octal");
    // A prefix or digits.
    // Python: int("0b101", 16) and int("0x1F", 36).
    noted("0b101", "16", "10", "45313", "two digits of base 16");
    noted("0x1F", "36", "10", "42819", "two digits of base 36");
    assert!(conv("0BAD", "16", "10").notes.is_empty());
    assert_eq!(one("0b101", "auto", "10"), "5");
    assert!(error("0x1F", "10").contains("means hexadecimal (base 16), but"));
    // Scientific notation or hexadecimal.
    assert!(error("1e5", "auto").contains("scientific notation or a hexadecimal number"));
    assert!(error("1e-5", "auto").contains("is not supported"));
    assert!(!error("0b12", "auto").contains("hexadecimal"));
    assert!(error("1.5e3", "auto").contains("is not supported"));
    assert_eq!(one("1e5", "16", "10"), "485");
    assert!(error("1.5E-3", "10").contains("Write out all digits"));
    // One number or several.
    noted("1111 0000", "2", "10", "240", "one number");
    noted("1 234 567", "auto", "16", "12D687", "one number");
    for s in ["10 20", "1 10", "1.25 30", "255\n16", "255; 16", "1,2,3", "10-20"] {
        assert!(error(s, "10").contains("one number"), "{s}: {}", error(s, "10"));
    }
    assert!(error("101 10", "2").contains("several numbers"));
    // A letter or a digit.
    assert!(error("1O", "16").contains("letter O"));
    assert!(error("l0", "2").contains("not the digit 1"));
    // An unsigned number or a bit pattern.
    assert!(bits("0xFF", "auto", "10", "encode", 8).unwrap_err().contains("-128 to 127. Use more bits. If it already is a bit pattern"));
    let c = bits("1011", "2", "10", "decode", 8).unwrap();
    assert!(c.results[0].digits == "11" && c.notes[0].contains("set bits to 4"));
    let c = bits("0xFF", "auto", "10", "decode", 16).unwrap();
    assert!(c.results[0].digits == "255" && c.notes[0].contains("set bits to 8"));
    assert!(bits("00001011", "2", "10", "decode", 16).unwrap().notes.is_empty());
    assert!(bits("11111011", "auto", "10", "decode", 8).unwrap_err().contains("set the base of the number (from_base) to 2"));
    // Bits without saying what they are for.
    assert!(convert(&Input { bits: Some(8.0), ..input("-5", "10", "2") }).unwrap_err().contains("encode"));
    assert!(convert(&Input { twos_complement: "encode", ..input("-5", "10", "2") }).unwrap_err().contains("needs the number of bits"));
    // Digits that repeat, or a number that ends in three dots.
    assert!(error("0.333...", "10").contains("0.(3)"));
    assert!(error("1/3", "10").contains("1/3 is 0.(3)"));
}

// ---- Fractions ----

#[test]
fn fractions() {
    // 1/3 = 0.1 (base 3) = 0.0(2); 0.(9) = 1.
    assert_eq!(one("0.(3)", "10", "3"), "0.1");
    assert_eq!(one("0.(9)", "10", "10"), "1");
    assert_eq!(one("0.0(0011)", "2", "10"), "0.1");
    let c = conv("0.1", "3", "10");
    assert_eq!(c.results[0].repeating.as_deref(), Some("0.(3)"));
    assert_eq!(c.results[0].digits, format!("0.{}", "3".repeat(32)));
    // The exact value ends, but later than the limit.
    let c = convert(&Input { fraction_digits: Some(3.0), ..input("0.0001", "2", "10") }).unwrap();
    assert_eq!((c.results[0].digits.as_str(), c.results[0].exact), ("0.062", false));
    assert!(c.notes[0].contains("has 4 digits after the point") && c.notes[0].contains("to 4 to see all"));
    let long = format!("0.{}1", "0".repeat(1500));
    assert!(conv(&long, "2", "10").notes[0].contains("has 1501 digits after the point"));
    assert!(conv(&long, "2", "10").notes[0].contains("more than the limit of 1000"));
    let c = convert(&Input { fraction_digits: Some(0.0), ..input("-0.1", "10", "2") }).unwrap();
    assert_eq!(c.results[0].digits, "-0");
    assert!(c.notes.last().unwrap().contains("the number is not zero"));
    // 1/7 in decimal repeats 142857.
    assert_eq!(conv("0.1", "7", "10").results[0].repeating.as_deref(), Some("0.(142857)"));
    assert_eq!(conv("0.(1)", "19", "10").results[0].repeating.as_deref(), Some("0.0(5)"));
    let c = conv("0.02", "29", "10"); // 2/841, period 812
    assert_eq!((c.results[0].exact, &c.results[0].repeating), (false, &None));
    let c = conv("0.1", "10", "common");
    assert_eq!(c.notes, ["In bases 2, 8 and 16 the digits after the point repeat forever. They are cut off after 32 digits, not rounded."]);
    assert_eq!(conv(".5", "10", "2").results[0].digits, "0.1");
    assert_eq!(one("5.", "10", "2"), "101");
}

// ---- Input forms, limits, output ----

#[test]
fn forms_and_zero() {
    for (s, from, n) in [
        ("0XfF", "auto", "255"), ("0xff", "16", "255"), ("0b_1111_0000", "auto", "240"), ("0o17", "8", "15"), ("  +42 ", "auto", "42"),
        ("\u{2212}0xFF", "auto", "-255"), ("- 5", "auto", "-5"), ("-0", "auto", "0"), ("-0.0", "10", "0"), ("000", "2", "0"),
        ("1\u{202f}234", "10", "1234"), ("0x1F.8", "auto", "31.5"), ("1_000", "10", "1000"),
    ] {
        assert_eq!(one(s, from, "10"), n, "{s}");
    }
    for from in ["hex", "Hexadecimal", "base 16", "BASE-16", "base16"] {
        assert_eq!(one("FF", from, "dec"), "255");
    }
}

#[test]
fn errors_say_what_to_do() {
    for (s, from, text) in [
        ("", "auto", "Enter a number"), ("  ", "10", "Enter a number"), ("-", "auto", "no digits"), ("0x", "auto", "no digits"), (".", "10", "no digits"),
        ("FF", "auto", "set the base of the number (from_base) to 16"), ("XYZ", "auto", "up to 36"), ("102", "2", "\"2\" is not a digit in binary (base 2), which uses 0 and 1"),
        ("FFh", "auto", "remove the h"), ("#FF", "16", "write 0x"), ("$FF", "16", "write 0x"), ("0xG", "auto", "0-9 and A-F"),
        ("٣", "10", "Use the digits 0 to 9"), ("5€", "10", "is not a digit"), ("é😀\u{301}\u{202e}", "16", "is not a digit"), ("\u{202e}1", "10", "U+202E"),
        ("--5", "10", "one number"), ("1__0", "10", "single space or _"), ("1. 5", "10", "single space or _"), ("(5)", "10", "Parentheses"), ("0.(3", "10", "Parentheses"),
        ("0.()", "10", "Parentheses"), ("0.(3)3", "10", "Parentheses"), ("F,F", "16", "Remove the comma"),
        ("1", "37", "2 to 36"), ("1", "1", "2 to 36"), ("1", "hexx", "2 to 36"),
    ] {
        assert!(error(s, from).contains(text), "{s:?}: {}", error(s, from));
    }
    assert!(convert(&input("1", "10", "2,16")).unwrap_err().contains("common for 2, 8, 10 and 16"));
    assert!(convert(&input("1", "10", "é😀")).is_err());
}

#[test]
fn limits() {
    assert_eq!(one(&"1".repeat(MAX_CHARS), "2", "16").len(), MAX_CHARS / 4);
    assert!(error(&"1".repeat(MAX_CHARS + 1), "2").contains("10001 characters; the limit is 10000"));
    for (v, ok) in [(0.0, true), (1000.0, true), (1001.0, false), (-1.0, false), (2.5, false), (f64::NAN, false), (f64::INFINITY, false)] {
        assert_eq!(convert(&Input { fraction_digits: Some(v), ..input("1", "10", "2") }).is_ok(), ok, "{v}");
    }
    for (n, ok) in [(1, false), (2, true), (1024, true), (1025, false)] {
        assert_eq!(bits("-1", "10", "2", "encode", n).is_ok(), ok, "{n}");
    }
    for (s, ok) in [("127", true), ("128", false), ("-128", true), ("-129", false), ("1.5", false)] {
        assert_eq!(bits(s, "10", "2", "encode", 8).is_ok(), ok, "{s}");
    }
    assert!(bits("-1", "2", "10", "decode", 8).unwrap_err().contains("no minus sign"));
    assert!(bits("100000000", "2", "10", "decode", 8).unwrap_err().contains("needs 9 bits"));
    assert!(convert(&Input { twos_complement: "yes", ..input("1", "10", "2") }).is_err());
}

#[test]
fn padding_and_groups() {
    let grouped = |n, to| convert(&Input { group_digits: true, ..input(n, "10", to) }).unwrap().results[0].digits.clone();
    assert_eq!(grouped("-1234567.5", "10"), "-1 234 567.5");
    assert_eq!(grouped("300", "2"), "1 0010 1100");
    // Grouped output can be read again.
    assert_eq!(one("1 0010 1100", "2", "10"), "300");
    let c = bits("-5", "10", "common", "encode", 16).unwrap();
    let all: Vec<&str> = c.results.iter().map(|r| r.digits.as_str()).collect();
    assert_eq!(all, ["1111111111111011", "177773", "65531", "FFFB"]);
    assert!(c.notes[0].contains("unsigned"));
}

#[test]
fn report_and_steps() {
    let c = convert(&Input { steps: true, ..input("FF.8", "16", "10") }).unwrap();
    assert_eq!(c.report(), "Decimal (base 10): 255.5\n\nNumber read as hexadecimal (base 16): FF.8\n\nSteps\nTo decimal: 15×16^1 + 15×16^0 + 8×16^-1 = 255.5");
    let c = convert(&Input { steps: true, ..input("6.25", "10", "2") }).unwrap();
    assert_eq!(c.steps.unwrap(), [
        "To base 2:", "  6 ÷ 2 = 3 remainder 0", "  3 ÷ 2 = 1 remainder 1", "  1 ÷ 2 = 0 remainder 1", "  Remainders from last to first: 110",
        "  0.25 × 2 = 0.5, whole part 0", "  0.5 × 2 = 1, whole part 1", "  Whole parts from first to last: 0.01",
    ]);
    let c = convert(&Input { steps: true, ..input(&"9".repeat(41), "10", "2") }).unwrap();
    assert!(c.steps.unwrap().is_empty() && c.notes[0].contains("at most 40 digits"));
    let long = conv(&"9".repeat(100), "10", "16").report();
    assert!(long.contains("... (100 characters)"));
}
