use super::*;

fn value(input: &str) -> Value {
    match calculate(input, None) {
        Ok(Solution { outcome: Outcome::Value(v), .. }) => v,
        other => panic!("{input}: {other:?}"),
    }
}

fn is(input: &str, fraction: &str) {
    assert_eq!(value(input).fraction, fraction, "{input}");
}

fn error(input: &str, message: &str) {
    match calculate(input, None) {
        Err(e) => assert!(e.contains(message), "{input}: {e}"),
        Ok(s) => panic!("{input} was read as {}", s.read_as),
    }
}

fn noted(input: &str, fraction: &str, note: &str) {
    let s = calculate(input, None).unwrap();
    assert!(s.notes.iter().any(|n| n.contains(note)), "{input}: {:?}", s.notes);
    is(input, fraction);
}

// ---- known answers ----

/// Worked examples on calculatorsoup.com/calculators/math/fractions.php
#[test]
fn published_calculatorsoup() {
    is("1/3 of 3/8", "1/8");
    is("5/6 - 1/10", "11/15");
    is("3/4 × 2/5", "3/10");
    for (input, fraction, mixed) in [
        ("2/3 + 3/4", "17/12", "1 5/12"),
        ("2/3 ÷ 4/9", "3/2", "1 1/2"),
        ("-3/4 + -5/8", "-11/8", "-1 3/8"),
        ("2/6 ÷ 1/4", "4/3", "1 1/3"),
    ] {
        is(input, fraction);
        assert_eq!(value(input).mixed.as_deref(), Some(mixed));
    }
}

/// Worked examples on omnicalculator.com/math/fraction
#[test]
fn published_omnicalculator() {
    is("2 1/2 × 3 1/4", "65/8");
    is("2 3/5 + 1 1/2", "41/10");
    is("2 3/5 − 1 1/2", "11/10");
    is("(1/2) / (3/5)", "5/6");
    is("3 × 5/7", "15/7");
    is("42/126", "1/3");
    is("0.32", "8/25");
    assert_eq!(value("1/8").decimal, "0.125");
}

/// Rhind papyrus, 2/n table (Wikipedia: Rhind Mathematical Papyrus 2/n table)
#[test]
fn published_rhind_papyrus() {
    is("1/40 + 1/244 + 1/488 + 1/610", "2/61");
    is("1/56 + 1/679 + 1/776", "2/97");
    is("1/101 + 1/202 + 1/303 + 1/606", "2/101");
}

/// Harmonic numbers: H(10) from OEIS A001008/A002805, H(20) as well.
#[test]
fn published_harmonic_numbers() {
    let sum = |n: u32| (1..=n).map(|k| format!("1/{k}")).collect::<Vec<_>>().join(" + ");
    is(&sum(10), "7381/2520");
    is(&sum(20), "55835135/15519504");
}

/// 355/113 and its place in the continued fraction of pi (OEIS A002485/A002486), and
/// 1/7, 1/17 and 1/97 (period 96) from the list of cyclic numbers (OEIS A180340, primes in A001913).
#[test]
fn published_continued_fraction_and_periods() {
    is("3 + 1/(7 + 1/(15 + 1/1))", "355/113");
    assert_eq!(value("1/7").repeating.as_deref(), Some("0.(142857)"));
    assert_eq!(value("1/17").repeating.as_deref(), Some("0.(0588235294117647)"));
    let r = value("1/97").repeating.unwrap();
    assert_eq!(r.len(), "0.()".len() + 96);
    // 112 digits repeat in 1/113.
    assert_eq!(value("1/113").repeating, None);
}

/// Computed with Python 3.13 fractions.Fraction, decimal places with decimal ROUND_HALF_UP.
/// 20,000 random expressions were compared in the same way.
#[test]
fn reference_python_fractions() {
    is("1 1/2 - 2/3 * (3/4 - 1/8)^2", "119/96");
    is("(7/3)^40 - 1", "6366805760909015828075976082295200/12157665459056928801");
    is("(-3/4)^-3", "-64/27");
    is("0.1(6) + 1.25", "17/12");
    is("99999999999999999999/3 + 1/7", "233333333333333333332/7");
}

// ---- input with two readings ----

/// Each of these has two common readings, so each gives an error that shows a clear form.
#[test]
fn ambiguous_input_is_rejected() {
    for (input, message) in [
        ("1/2/3", "(1/2) ÷ 3 or 1 ÷ (2/3)"),
        ("1/2 / 3/4", "(1/2) ÷ (3/4) or ((1/2) ÷ 3) ÷ 4"),
        ("5 / 1/2", "Use ÷ between fractions"),
        ("1 / 2 / 3", "Use ÷ between fractions"),
        ("1 1/2/3", "parentheses around the mixed number"),
        ("5/-1 1/2", "parentheses around the mixed number"),
        ("2/3^2", "(2/3)^2 or 2/(3^2)"),
        ("2/3 ^ 2", "(2/3)^2 or 2/(3^2)"),
        ("16^1/2", "16^(1/2) or (16^1)/2"),
        ("-16^1/2", "16^(1/2) or (16^1)/2"),
        ("5²/3", "can be read in two ways"),
        ("½²", "(1/2)^2"),
        ("1 1/2^2", "(1 1/2)^2"),
        ("2^3^2", "(2^3)^2 or 2^(3^2)"),
        ("2(3/4)", "2 * (3/4), or a space for a mixed number"),
        ("6 ÷ 2(1+2)", "Write * to multiply"),
        ("6 ÷ 4 / 2", "after a division can be read in two ways"),
        ("6 ÷ (1+2)/3", "after a division can be read in two ways"),
        ("6 ÷ 1/2 of 3", "“of” next to a division"),
        ("1,500 + 1/2", "Write 1500 or 1.500"),
        ("1.234,5", "Write decimals with a point"),
        ("1.234.567", "no thousands points"),
        ("1 000/3", "Write 1000/3 without a space"),
        ("1 500/3", "Write 1500/3 if it is one number, or 1 + 500/3"),
        ("1 3/2", "Write 13/2 if it is one number, or 1 + 3/2"),
        ("2 1 / 3", "without spaces around the fraction bar"),
        ("12 34", "no operator between “12” and “34”"),
        ("1/2 1/3", "Put an operator between the fractions"),
        ("200 + 10%", "Write 10% as 10/100"),
        ("0x10", "hexadecimal"),
        ("3x - 1", "not a variable"),
        ("3x + 1", "not a variable"),
        ("0.333...", "0.(3) for 0.333…"),
        ("0^0", "no agreed value"),
        ("1/2\n1/3", "one line"),
        ("1/2, 1/3", "Enter one calculation"),
    ] {
        error(input, message);
    }
}

/// These have a usual reading. It is used, and a note names it.
#[test]
fn ambiguous_input_with_a_note() {
    noted("1-1/2", "1/2", "write 1 1/2 with a space");
    noted("-2^2", "-4", "read as -(2^2)");
    noted("1.500", "3/2", "not as 1500");
    noted("1 125/1000", "9/8", "not as 1125/1000");
    noted("0.1(6)", "1/6", "not as a product");
    noted("1/2 : 3/4", "2/3", "read as division");
    assert!(calculate("1 - 1/2", None).unwrap().notes.is_empty());
    is("(-2)^2", "4");
}

#[test]
fn grouping_is_shown() {
    for (input, read_as, fraction) in [
        ("1/2 ÷ 3/4", "(1/2) ÷ (3/4)", "2/3"),
        ("6 ÷ 2/3 × 2", "6 ÷ (2/3) × 2", "18"),
        ("1/3 / 5", "(1/3)/5", "1/15"),
        ("1 1/2 / 2 1/4", "(1 1/2)/(2 1/4)", "2/3"),
        ("-2 1/2", "-(2 1/2)", "-5/2"),
        ("2 / 3^2", "2/(3^2)", "2/9"),
        ("(1+2)*3*4", "(1 + 2) × 3 × 4", "36"),
        ("10 - 4 - 3", "10 - 4 - 3", "3"),
        ("10 - (4 - 3)", "10 - (4 - 3)", "9"),
    ] {
        assert_eq!(calculate(input, None).unwrap().read_as, read_as);
        is(input, fraction);
        is(read_as, fraction);
    }
}

// ---- forms of input ----

#[test]
fn accepted_forms() {
    is("1½ + ⅓", "11/6");
    is("5²⁄₃", "17/3");
    is("⁵⁄₈", "5/8");
    is("1⁄2", "1/2");
    is("2⁻³", "1/8");
    is("2 ** 3", "8");
    is("[1/2 + {1/3}]", "5/6");
    is("1,234,567", "1234567");
    is("1,234.5", "2469/2");
    is(".5 + 5.", "11/2");
    is("2E-3", "1/500");
    is("1.(9)", "2");
    is("5/-2", "-5/2");
    is("-3/-4", "3/4");
    is("1 - -1/2", "3/2");
    is("1\u{a0}1/2", "3/2");
    is("=1/2+1/3", "5/6");
    is("1/2 + 1/3 = ?", "5/6");
    is("007/2", "7/2");
    is("0 1/2", "1/2");
}

#[test]
fn powers_and_roots() {
    is("(4/9)^(1/2)", "2/3");
    is("(4/9)^(-3/2)", "27/8");
    is("8^(2/3)", "4");
    is("(-1)^1000001", "-1");
    is("1^(1/999999999999)", "1");
    is("0^5", "0");
    error("2^(1/2)", "2^(1/2) is not a fraction");
    error("(-8)^(1/3)", "negative number");
    error("0^-1", "division by zero");
    error("2^1/3", "two ways");
}

#[test]
fn comparisons() {
    let compare = |input: &str| match calculate(input, None).unwrap().outcome {
        Outcome::Comparison(c) => (c.relation, c.is_true),
        other => panic!("{other:?}"),
    };
    assert_eq!(compare("3/4 vs 5/7"), (">", None));
    assert_eq!(compare("6/8 = 3/4"), ("=", Some(true)));
    assert_eq!(compare("1/3 = 0.333"), (">", Some(false)));
    assert_eq!(compare("-1/2 < -1/3"), ("<", Some(true)));
    assert_eq!(compare("1/2 ≥ 1/2"), ("=", Some(true)));
    assert_eq!(compare("1/2 <= 1/3"), (">", Some(false)));
    error("1/3 < 1/2 < 1", "two values at a time");
    error("(1/2 < 1)", "inside parentheses");
}

#[test]
fn values() {
    let v = value("0/5");
    assert_eq!((v.fraction.as_str(), v.mixed, v.decimal.as_str(), v.repeating), ("0", None, "0", None));
    let v = value("-13/6");
    assert_eq!((v.numerator.as_str(), v.denominator.as_str()), ("-13", "6"));
    assert_eq!((v.mixed.as_deref(), v.repeating.as_deref()), (Some("-2 1/6"), Some("-2.1(6)")));
    assert_eq!(value("8/4").mixed, None);
    assert_eq!(value("3/4").mixed, None);
}

#[test]
fn decimals() {
    let decimal = |input: &str, digits: f64| match calculate(input, Some(digits)).unwrap().outcome {
        Outcome::Value(v) => (v.decimal, v.decimal_exact),
        other => panic!("{other:?}"),
    };
    let rounded = |s: &str| (s.to_string(), false);
    let exact = |s: &str| (s.to_string(), true);
    assert_eq!(decimal("2/3", 3.0), rounded("0.667"));
    assert_eq!(decimal("-2/3", 3.0), rounded("-0.667"));
    assert_eq!(decimal("1/8", 2.0), rounded("0.13"));
    assert_eq!(decimal("1/8", 3.0), exact("0.125"));
    assert_eq!(decimal("999/1000", 2.0), rounded("1.0"));
    assert_eq!(decimal("123456 2/3", 2.0), rounded("123457"));
    assert_eq!(decimal("1/3 * 1e-20", 3.0), rounded("3.33e-21"));
    assert_eq!(decimal("9.999e-20", 2.0), rounded("1e-19"));
    assert_eq!(decimal("0.1 + 0.2", 12.0), exact("0.3"));
    assert_eq!(decimal("1/3", 200.0).0.len(), 202);
    for bad in [0.0, 201.0, 2.5, -1.0, f64::NAN] {
        assert!(calculate("1/2", Some(bad)).unwrap_err().contains("from 1 to 200"));
    }
}

#[test]
fn steps() {
    let s = calculate("1 1/2 ÷ (6/8 - 1/2)", None).unwrap();
    assert_eq!(
        s.steps,
        ["1 1/2 = 3/2", "6/8 = 3/4", "3/4 - 1/2 = 3/4 - 2/4 = 1/4", "3/2 ÷ 1/4 = 3/2 × 4 = 12/2 = 6"]
    );
}

// ---- limits and errors ----

#[test]
fn errors() {
    for (input, message) in [
        ("", "Enter a calculation"),
        (" = ", "Enter a calculation"),
        ("1/0", "denominator is 0"),
        ("1 1/0", "denominator is 0"),
        ("1 ÷ 0", "divisor is 0"),
        ("1/(1/2-1/2)", "“(1/2-1/2)” is 0"),
        ("(1/2", "closing parenthesis is missing"),
        ("1/2)", "without an opening one"),
        ("()", "nothing between"),
        ("1/2 +", "ends where a number is expected"),
        ("* 2", "number is expected before “* 2”"),
        ("pi", "“pi” is not supported"),
        ("1 and 1/2", "with a space, such as 1 1/2"),
        ("é😀", "not supported"),
        ("1/2 😀", "“😀” (U+1F600)"),
        ("1\u{202e}2", "U+202E"),
        ("٣/٤", "not supported"),
        ("5⁻", "raised number"),
        (".", "is not a number"),
    ] {
        error(input, message);
    }
}

#[test]
fn limits() {
    let nines = "9".repeat(1000);
    is(&nines, &nines);
    error(&format!("{nines} + 1"), "at most 1000 digits");
    error(&format!("{nines}9"), "at most 1000 digits");
    error("1e1000", "at most 1000 digits");
    is("1e999 / 1e999", "1");
    error("1e99999999999999999999", "at most 1000 digits");
    error("2^99999999999999999999", "at most 1000 digits");
    error("1.0000001^999999", "at most 1000 digits");
    error("2^-3322", "at most 1000 digits");
    is("2^3000 / 2^2999", "2");
    let nested = |n: usize| format!("{}1/2{}", "(".repeat(n), ")".repeat(n));
    is(&nested(50), "1/2");
    error(&nested(51), "50 deep at most");
    is(&format!("1{}", "+1".repeat(999)), "1000");
    is(&format!("{}1", "-".repeat(1999)), "-1");
    error(&"1".repeat(2001), "longer than 2000 characters");
    error(&"é".repeat(2000), "not supported");
    let s = calculate(&format!("1{}", "+1".repeat(150)), None).unwrap();
    assert_eq!(s.steps.len(), 100);
    assert_eq!(s.notes, ["Only the first 100 steps are shown."]);
    assert!(calculate("1/3 + 1e50", None).unwrap().notes[0].contains("more than 40 digits"));
}
