use crate::*;

fn ask(operation: &str, numbers: &str, exponent: &str, modulus: &str) -> Result<Solution, String> {
    solve(&Request { operation, numbers, exponent, modulus })
}

fn result(operation: &str, a: &str, b: &str, m: &str) -> String {
    let s = ask(operation, a, b, m).unwrap_or_else(|e| panic!("{operation} {a} {b} {m}: {e}"));
    s.result.expect("a result field").unwrap_or_else(|| "none".into())
}

fn gcd_and_lcm(list: &str) -> (String, String) {
    let s = ask("gcd_lcm", list, "", "").unwrap_or_else(|e| panic!("{list}: {e}"));
    (s.gcd.unwrap(), s.lcm.unwrap())
}

fn bezout(list: &str) -> (String, String, String) {
    let s = ask("extended_gcd", list, "", "").unwrap_or_else(|e| panic!("{list}: {e}"));
    (s.gcd.unwrap(), s.x.unwrap(), s.y.unwrap())
}

fn three(g: &str, x: &str, y: &str) -> (String, String, String) {
    (g.into(), x.into(), y.into())
}

fn notes(operation: &str, a: &str, b: &str, m: &str) -> String {
    ask(operation, a, b, m).unwrap_or_else(|e| panic!("{operation} {a}: {e}")).notes.join("\n")
}

fn refused(operation: &str, a: &str, b: &str, m: &str, part: &str) {
    let e = ask(operation, a, b, m).map(|s| s.answer).expect_err(a);
    assert!(e.contains(part), "{operation} {a:.60}: {e}");
}

/// Python 3.13 on random numbers of 1 to 617 digits: a % m and a // m for a positive modulus,
/// pow(a, b, m), pow(a, -1, m), math.gcd and math.lcm.
#[test]
fn python_reference() {
    let mut cases = 0;
    for line in include_str!("python_reference.tsv").lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] == "gcd_lcm" {
            assert_eq!(gcd_and_lcm(f[1]), (f[4].into(), f[5].into()), "{}", f[1]);
        } else {
            assert_eq!(result(f[0], f[1], f[2], f[3]), f[4], "{line}");
        }
        if f[0] == "mod" {
            assert_eq!(ask("mod", f[1], "", f[3]).unwrap().quotient.unwrap(), f[5], "{line}");
        }
        cases += 1;
    }
    assert_eq!(cases, 185);
}

/// Worked examples of en.wikipedia.org/wiki/Modular_exponentiation, dcode.fr/modular-exponentiation
/// and omnicalculator.com/math/power-modulo.
#[test]
fn published_powers() {
    for (a, b, m, r) in [
        ("4", "13", "497", "445"),
        ("5", "3", "13", "8"),
        ("9", "10", "11", "1"),
        ("3", "9", "100", "83"),
        ("5", "444", "10", "5"),
        ("162", "60", "61", "1"),
    ] {
        assert_eq!(result("power", a, b, m), r);
    }
}

/// Wikipedia, Extended Euclidean algorithm (240, 46); dcode.fr/bezout-identity (12, 30).
#[test]
fn published_bezout_coefficients() {
    assert_eq!(bezout("240, 46"), three("2", "-9", "47"));
    assert_eq!(bezout("12, 30"), three("6", "-2", "1"));
    let s = ask("extended_gcd", "240, 46", "", "").unwrap();
    assert_eq!(s.check.unwrap(), "240 × (-9) + 46 × 47 = 2");
    assert_eq!(
        s.steps,
        [
            "240 = 5 × 46 + 10, so 10 = 240 × 1 + 46 × (-5)",
            "46 = 4 × 10 + 6, so 6 = 240 × (-4) + 46 × 21",
            "10 = 1 × 6 + 4, so 4 = 240 × 5 + 46 × (-26)",
            "6 = 1 × 4 + 2, so 2 = 240 × (-9) + 46 × 47",
            "4 = 2 × 2 + 0",
            "The last divisor, 2, leaves no remainder, so it is the gcd",
        ]
    );
}

/// calculatorsoup.com (GCF) and calculator.net (LCM) examples.
#[test]
fn published_gcd_and_lcm() {
    for (list, gcd) in [("8, 12, 20", "4"), ("18, 27", "9"), ("182664, 154875, 137688", "3")] {
        assert_eq!(gcd_and_lcm(list).0, gcd);
    }
    for (list, lcm) in [("21, 14, 38", "798"), ("14, 38", "266")] {
        assert_eq!(gcd_and_lcm(list).1, lcm);
    }
}

/// RSA example of Rivest, Shamir and Adleman (1978): p = 47, q = 59, d = 157, e = 17, and the
/// first block of "ITS ALL GREEK TO ME", 0920, is enciphered as 0948.
#[test]
fn published_rsa() {
    assert_eq!(result("inverse", "157", "", "2668"), "17");
    assert_eq!(result("power", "0920", "17", "2773"), "948");
    assert_eq!(result("power", "948", "157", "2773"), "920");
}

/// Python 3.13: pow(2, 10**9, 2**64), pow(3, 2**255 - 21, 2**255 - 19), pow(7, -3, 2**64).
#[test]
fn even_and_large_moduli() {
    assert_eq!(result("power", "2", "1e9", "2^64"), "0");
    assert_eq!(result("power", "3", "2^255-21", "2^255-19"), result("inverse", "3", "", "2^255-19"));
    assert_eq!(result("inverse", "3", "", "2^255-19"), "38597363079105398474523661669562635951089994888546854679819194669304376546633");
    assert_eq!(result("power", "7", "-3", "2^64"), "3925983432597076583");
    assert_eq!(result("inverse", "3", "", "1e9+7"), "333333336");
}

#[test]
fn never_negative() {
    // The Euclidean remainder: 0 <= r < |m|, and a = m * q + r.
    for (a, m, r, q) in [("-7", "3", "2", "-3"), ("7", "-3", "1", "-2"), ("-7", "-3", "2", "3"), ("-6", "3", "0", "-2"), ("0", "5", "0", "0"), ("5", "1", "0", "5")] {
        let s = ask("mod", a, "", m).unwrap();
        assert_eq!((s.result.unwrap().unwrap().as_str(), s.quotient.unwrap().as_str()), (r, q), "{a} mod {m}");
    }
    assert!(notes("mod", "-7", "", "3").contains("gives -1"));
    assert!(!notes("mod", "-6", "", "3").contains("JavaScript"));
    // Python 3.13: -7 % -3 is -1, 7 % -3 is -2, 6 % -3 is 0, pow(3, -1, -11) is -7.
    assert!(notes("mod", "-7", "", "-3").contains("Python gives -1,"));
    assert!(notes("mod", "7", "", "-3").contains("Python gives -2,"));
    assert!(notes("mod", "6", "", "-3").contains("Python gives 0,"));
    assert!(notes("inverse", "3", "", "-11").contains("Python gives -7,"));
    assert_eq!(result("inverse", "3", "", "-11"), "4");
}

#[test]
fn zero_and_one() {
    assert_eq!(gcd_and_lcm("0, 0"), ("0".into(), "0".into()));
    assert_eq!(gcd_and_lcm("0, 5"), ("5".into(), "0".into()));
    assert_eq!(gcd_and_lcm("5, 0, -15"), ("5".into(), "0".into()));
    assert_eq!(gcd_and_lcm("-12, 18"), ("6".into(), "36".into()));
    assert_eq!(bezout("0, 0"), three("0", "1", "0"));
    assert_eq!(bezout("0, -5"), three("5", "0", "-1"));
    assert_eq!(bezout("5, 0"), three("5", "1", "0"));
    for op in ["mod", "power", "inverse"] {
        refused(op, "5", if op == "mod" { "" } else { "2" }, "0", "division by 0");
    }
    // Python 3.13: pow(0, 0, 1), pow(5, 3, 1) and pow(5, -1, 1) are 0; pow(0, 0, 7) is 1.
    for (a, b, m, r) in [("0", "0", "1", "0"), ("5", "3", "1", "0"), ("0", "0", "7", "1"), ("0", "5", "7", "0"), ("0", "-1", "1", "0"), ("0", "-1", "7", "none")] {
        assert_eq!(result("power", a, b, m), r, "{a}^{b} mod {m}");
    }
    assert_eq!(result("inverse", "5", "", "1"), "0");
    assert!(notes("inverse", "5", "", "1").contains("Modulo 1"));
}

#[test]
fn no_inverse_is_an_answer() {
    let s = ask("inverse", "3", "", "6").unwrap();
    assert_eq!(s.answer, "3 has no inverse modulo 6, because gcd(3, 6) = 3, not 1");
    assert_eq!((s.result, s.gcd), (Some(None), Some("3".into())));
    let s = ask("power", "2", "-3", "4").unwrap();
    assert_eq!(s.answer, "2^(-3) mod 4 does not exist: 2 has no inverse modulo 4, because gcd(2, 4) = 2, not 1");
    assert!(report(&s).starts_with("No result: 2^(-3)"));
    // gcd(0, 7) = 7.
    assert_eq!(ask("inverse", "14", "", "7").unwrap().gcd.unwrap(), "7");
}

/// a × x + b × y = gcd for all small a and b, also after three steps to another pair.
#[test]
fn bezout_identity_holds() {
    for a in -30i64..=30 {
        for b in -30i64..=30 {
            let s = ask("extended_gcd", &format!("{a}, {b}"), "", "").unwrap();
            let n = |v: Option<String>| v.map_or(0, |v| v.parse::<i64>().unwrap());
            let (g, x, y, dx, dy) = (n(s.gcd), n(s.x), n(s.y), n(s.x_step), n(s.y_step));
            assert_eq!(a * x + b * y, g, "{a}, {b}");
            assert_eq!(a * (x + 3 * dx) + b * (y + 3 * dy), g, "{a}, {b}");
            assert!(g >= 0 && (g == 0 || a % g == 0 && b % g == 0));
        }
    }
}

/// Every step is a true statement: the products in the last line give the result.
#[test]
fn power_steps() {
    let s = ask("power", "7", "13", "11").unwrap();
    // By hand: 7, 49 = 5, 25 = 3, 9; 7 × 3 = 21 = 10, 10 × 9 = 90 = 2.
    assert_eq!(
        s.steps[1..],
        [
            "7^1 = 7; bit 1: product = 1 × 7 ≡ 7",
            "7^2 ≡ 7 × 7 ≡ 5; bit 0",
            "7^4 ≡ 5 × 5 ≡ 3; bit 1: product = 7 × 3 ≡ 10",
            "7^8 ≡ 3 × 3 ≡ 9; bit 1: product = 10 × 9 ≡ 2",
            "The product is the result: 2",
        ]
    );
    assert!(s.steps[0].contains("13 is 1101 in binary"));
    let s = ask("power", "14", "-2", "11").unwrap();
    assert_eq!(s.steps[..2], ["Reduce the base: 14 mod 11 = 3", "The inverse of 3 modulo 11 is 4, so calculate 4^2"]);
}

#[test]
fn page_text() {
    assert_eq!(
        report(&ask("gcd_lcm", "48, 36", "", "").unwrap()),
        "GCD: 12\nLCM: 144\n\nRead as: 48, 36\n\nSteps\n  1. 48 = 1 × 36 + 12\n  2. 36 = 3 × 12 + 0\n  3. The last divisor, 12, leaves no remainder, so it is the GCD\n  4. LCM = 48 × 36 ÷ 12 = 144"
    );
    assert!(report(&ask("extended_gcd", "240, 46", "", "").unwrap()).contains("All pairs: x = -9 + 23k, y = 47 - 120k, for every"));
    assert!(report(&ask("extended_gcd", "5, 0", "", "").unwrap()).contains("x = 1, y = 0 - k,"));
    let text = report(&ask("inverse", "3", "", "11").unwrap());
    assert!(text.starts_with("Result: 4\n\nRead as: inverse of 3 modulo 11\nCheck: 3 × 4 = 12 = 11 × 1 + 1\n"), "{text}");
}

/// Input that a person could mean in two ways: refused, or a note says which reading was used.
#[test]
fn two_readings() {
    // 1. A list of two numbers, or one number with a thousands separator.
    assert_eq!(gcd_and_lcm("48,180").0, "12");
    assert!(notes("gcd_lcm", "48,180", "", "").contains("“48,180” was read as 48 and 180."));
    assert!(notes("gcd_lcm", "12 345 678", "", "").contains("Spaces separate numbers"));
    assert_eq!(notes("gcd_lcm", "48, 180", "", ""), "");
    assert_eq!(notes("gcd_lcm", "48,36", "", ""), "");
    // 2. Both kinds of comma in one list.
    for text in ["1,500, 2,000", "1,500; 2,500", "1,500\n2,500", "1,500 2,500", "1,500 and 2,500", "1 500, 2 500", "1 500\n2 500", "1,500,2,000", "1 500 2 000", "2,5; 3,5"] {
        refused("gcd_lcm", text, "", "", "could separate two numbers or be part of one");
    }
    assert_eq!(gcd_and_lcm("48,36, 24"), ("12".into(), "144".into()));
    // 3. One number with a separator.
    assert_eq!(result("mod", "1,500", "", "7"), "2");
    assert!(notes("mod", "1,500", "", "7").contains("“1,500” was read as the single number 1500"));
    assert!(notes("mod", "5", "", "1 000").contains("1000"));
    // 4. A point: thousands or decimals.
    for (op, m) in [("gcd_lcm", ""), ("mod", "7")] {
        refused(op, "1.500", "", m, "could be 1500 or the decimal number 1.500");
        refused(op, "1.000", "", m, "could be 1000");
        refused(op, "2.5", "", m, "not a whole number");
    }
    assert!(notes("gcd_lcm", "360.0, 6", "", "").contains("“360.0” was read as the whole number 360"));
    // 5. A minus sign before a base: (-2)^4 or -(2^4).
    assert_eq!(result("power", "-2", "4", "7"), "2");
    assert!(notes("power", "-2", "4", "7").contains("this is (-2)^4, not -(2^4)"));
    refused("mod", "-2^4", "", "7", "read in two ways");
    // 6. A minus sign between numbers: a negative number, a subtraction or a range.
    assert!(notes("extended_gcd", "48 -36", "", "").contains("“-36” was read as a negative number"));
    refused("gcd_lcm", "48-36", "", "", "calculation or a range");
    refused("gcd_lcm", "48 - 36", "", "", "sign without a number");
    // 7. A zero at the start: octal in some languages.
    assert_eq!(gcd_and_lcm("010, 4").0, "2");
    assert!(notes("gcd_lcm", "010, 4", "", "").contains("the decimal number 10, not as octal"));
    // 8. ^ is a power here, and exclusive or in C and Python; 1e6 is a power of ten.
    assert!(notes("mod", "2^10", "", "1000").contains("“2^10” was read as 1024"));
    assert!(notes("mod", "1e6", "", "7").contains("“1e6” was read as 1000000"));
    refused("mod", "2^3^2", "", "7", "calculation");
    // 9. Hexadecimal without 0x.
    refused("mod", "ff", "", "7", "write 0x before it");
    assert_eq!(result("mod", "0xFF", "", "256"), "255");
    // 10. An exponent for an operation without one.
    refused("mod", "7", "128", "13", "choose power");
    assert!(notes("inverse", "7", "128", "13").contains("exponent was not used"));
    assert!(notes("gcd_lcm", "7, 5", "128", "13").contains("modulus was not used"));
}

#[test]
fn forms_of_numbers() {
    for text in ["48 36", "48,36", "48;36", "48\n36", "48 and 36", "48 & 36", "[48, 36]", "{48, 36}", " 48, 36, ", "+48, 36", "48,\n36", "−48, –36", "\u{a0}48, 36\u{feff}", "48,\u{a0}36", "0x30, 36"] {
        assert_eq!(gcd_and_lcm(text), ("12".into(), "144".into()), "{text:?}");
    }
    for text in ["1_500", "1'500", "1’500", "1\u{202f}500", "1\u{a0}500"] {
        assert_eq!(gcd_and_lcm(&format!("{text}, 1000")).0, "500", "{text:?}");
    }
    for (text, value) in [("10^9 + 7", "1000000007"), ("2**8 - 1", "255"), ("1E+3", "1000"), ("-1e3", "999999999999000"), ("0^0", "1"), ("1^99999999999", "1"), ("- 5", "999999999999995")] {
        assert_eq!(result("mod", text, "", "1000000000000000"), value, "{text}");
    }
}

#[test]
fn unclear_input_is_refused() {
    for (text, part) in [
        ("", "numbers is empty"),
        ("[]", "numbers is empty"),
        ("48", "only one"),
        ("48,,36", "empty place"),
        (", 48", "empty place"),
        ("48 and", "between two numbers"),
        ("and 48", "between two numbers"),
        ("48/36", "calculation"),
        ("gcd(48, 36)", "Enter only numbers"),
        ("1e-3, 5", "calculation"),
        ("12.5, 5", "not a whole number"),
        ("é😀, 5", "not a whole number"),
        ("٤٨, 36", "not a whole number"),
        ("1_50, 3", "not a whole number"),
        ("0x, 3", "not a whole number"),
        ("--5, 3", "calculation"),
        ("(5), 3", "calculation"),
    ] {
        refused("gcd_lcm", text, "", "", part);
    }
    refused("extended_gcd", "1, 2, 3", "", "", "exactly 2 numbers");
    refused("mod", "7, 13", "", "5", "For a list, choose gcd_lcm");
    refused("mod", "7 mod 13", "", "5", "Enter only numbers");
    refused("mod", "7", "", "", "modulus is empty");
    refused("mod", "", "", "7", "numbers is empty");
    refused("power", "7", "", "13", "exponent is empty");
    refused("power", "7", "1/2", "13", "exponent: ");
    refused("lcm", "7", "", "13", "operation must be one of: gcd_lcm");
}

#[test]
fn limits() {
    let nines = |n: usize| "9".repeat(n);
    assert_eq!(result("mod", &nines(MAX_DIGITS), "", "10"), "9");
    refused("mod", &nines(MAX_DIGITS + 1), "", "10", "more than 1250 digits");
    assert_eq!(result("mod", "10^1249", "", "7").len(), 1);
    refused("mod", "10^1250", "", "7", "use operation power");
    refused("mod", "1e1250", "", "7", "use operation power");
    refused("mod", "2^99999999999999999999", "", "7", "use operation power");
    refused("mod", &format!("0x{}", "f".repeat(1100)), "", "7", "more than 1250 digits");
    let many = |n: usize| vec!["6"; n].join(", ");
    assert_eq!(gcd_and_lcm(&many(MAX_NUMBERS)).1, "6");
    refused("gcd_lcm", &many(MAX_NUMBERS + 1), "", "", "limit is 1000");
    refused("gcd_lcm", &vec!["2^3000"; 100].join(", "), "", "", "more than 20000 digits");
    refused("gcd_lcm", &"1 ".repeat(MAX_CHARS / 2 + 1), "", "", "longer than 30000 characters");
    // Steps up to 50 digits; longer numbers are shortened in sentences only.
    let s = ask("extended_gcd", &format!("{}, 7", nines(51)), "", "").unwrap();
    assert!(s.steps.is_empty() && s.read_as.starts_with("9999999999…9999999999 (51 digits), 7"));
    assert!(!ask("extended_gcd", &format!("{}, 7", nines(50)), "", "").unwrap().steps.is_empty());
}
