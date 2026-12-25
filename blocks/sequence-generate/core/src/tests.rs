use super::*;

fn input(kind: &str) -> Input<'_> {
    Input { kind, ..Input::default() }
}

fn first(kind: &str, count: usize, start: usize) -> String {
    let i = Input { count: Some(count as f64), start_index: Some(start as f64), ..input(kind) };
    generate(&i).unwrap().list()
}

fn arithmetic<'a>(first_term: &'a str, difference: &'a str, count: f64) -> Input<'a> {
    Input { first_term, difference, count: Some(count), ..input("arithmetic") }
}

fn geometric<'a>(first_term: &'a str, ratio: &'a str, count: f64) -> Input<'a> {
    Input { first_term, ratio, count: Some(count), ..input("geometric") }
}

fn fails(i: Input, part: &str) {
    let error = generate(&i).unwrap_err();
    assert!(error.contains(part), "{error}");
}

fn noted(s: &Sequence, part: &str) {
    assert!(s.notes.iter().any(|n| n.contains(part)), "{:?}", s.notes);
}

// Source: the b-files of the On-Line Encyclopedia of Integer Sequences (oeis.org), read 2026-12-24.
#[test]
fn oeis_first_terms() {
    for (kind, start, terms) in [
        ("fibonacci", 0, "0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144"),                       // A000045
        ("lucas", 0, "2, 1, 3, 4, 7, 11, 18, 29, 47, 76, 123, 199, 322"),                       // A000032
        ("tribonacci", 0, "0, 0, 1, 1, 2, 4, 7, 13, 24, 44, 81, 149, 274"),                     // A000073
        ("pell", 0, "0, 1, 2, 5, 12, 29, 70, 169, 408, 985, 2378, 5741, 13860"),                // A000129
        ("catalan", 0, "1, 1, 2, 5, 14, 42, 132, 429, 1430, 4862, 16796, 58786, 208012"),       // A000108
        ("primes", 1, "2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37"),                            // A000040
        ("triangular", 0, "0, 1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 66, 78"),                    // A000217
        ("squares", 0, "0, 1, 4, 9, 16, 25, 36, 49, 64, 81, 100, 121, 144"),                    // A000290
        ("cubes", 0, "0, 1, 8, 27, 64, 125, 216, 343, 512, 729, 1000, 1331, 1728"),             // A000578
        ("factorials", 0, "1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880, 3628800, 39916800, 479001600"), // A000142
        ("pentagonal", 0, "0, 1, 5, 12, 22, 35, 51, 70, 92, 117, 145, 176, 210"),               // A000326
        ("hexagonal", 0, "0, 1, 6, 15, 28, 45, 66, 91, 120, 153, 190, 231, 276"),               // A000384
    ] {
        assert_eq!(first(kind, terms.split(", ").count(), start), terms, "{kind}");
    }
}

// Source: the same OEIS b-files, term number 100, 1000 or 10000.
#[test]
fn oeis_late_terms() {
    for (kind, index, term) in [
        ("fibonacci", 100, "354224848179261915075"),
        ("lucas", 100, "792070839848372253127"),
        ("tribonacci", 100, "53324762928098149064722658"),
        ("pell", 100, "66992092050551637663438906713182313772"),
        ("catalan", 100, "896519947090131496687170070074100632420837521538745909320"),
        ("primes", 100, "541"),
        ("primes", 1000, "7919"),
        ("primes", 10000, "104729"),
        ("triangular", 10000, "50005000"),
        ("squares", 10000, "100000000"),
        ("cubes", 10000, "1000000000000"),
        ("pentagonal", 100, "14950"),
        ("hexagonal", 100, "19900"),
        ("factorials", 25, "15511210043330985984000000"),
    ] {
        assert_eq!(first(kind, 1, index), term, "{kind}");
    }
    let f1000 = first("fibonacci", 1, 1000);
    assert_eq!((f1000.len(), &f1000[..12], &f1000[197..]), (209, "434665576869", "166849228875"));
}

// Source: OEIS A007504(25) = 1060, and A000720(100) = 25 primes up to 100.
#[test]
fn primes_up_to_100() {
    let s = generate(&Input { up_to: "100", ..input("primes") }).unwrap();
    assert_eq!((s.terms.len(), s.terms[24].as_str(), s.sum.as_str()), (25, "97", "1060"));
    assert!(s.notes.is_empty(), "{:?}", s.notes);
    // The value itself is included: 97 is prime.
    assert_eq!(generate(&Input { up_to: "97", ..input("primes") }).unwrap().terms.len(), 25);
    assert_eq!(generate(&Input { up_to: "96.9", ..input("primes") }).unwrap().terms.len(), 24);
}

// Source: CPython 3 fractions.Fraction and decimal.Decimal, run for these inputs.
#[test]
fn python_fractions_and_decimals() {
    for (i, terms, sum, formula) in [
        (geometric("27", "1/3", 6.0), "27, 9, 3, 1, 1/3, 1/9", "364/9", "a(n) = 27 × (1/3)^(n - 1)"),
        (geometric("8", "3/2", 6.0), "8, 12, 18, 27, 81/2, 243/4", "665/4", "a(n) = 8 × (3/2)^(n - 1)"),
        (geometric("100", "1.05", 5.0), "100, 105, 110.25, 115.7625, 121.550625", "552.563125", "a(n) = 100 × 1.05^(n - 1)"),
        (geometric("3", "-2", 6.0), "3, -6, 12, -24, 48, -96", "-63", "a(n) = 3 × (-2)^(n - 1)"),
        (geometric("5", "1/1", 3.0), "5, 5, 5", "15", "a(n) = 5 × 1^(n - 1)"),
        (geometric("1/2", "2/2", 3.0), "1/2, 1/2, 1/2", "3/2", "a(n) = 1/2 × 1^(n - 1)"),
        (arithmetic("1/2", "1/3", 6.0), "1/2, 5/6, 7/6, 3/2, 11/6, 13/6", "8", "a(n) = 1/2 + (1/3) × (n - 1)"),
        // No 0.30000000000000004.
        (arithmetic("0.1", "0.1", 11.0), "0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1, 1.1", "6.6", "a(n) = 0.1 + 0.1 × (n - 1)"),
        (arithmetic("0.5", "-1/4", 4.0), "1/2, 1/4, 0, -1/4", "1/2", "a(n) = 1/2 - (1/4) × (n - 1)"),
        (arithmetic("5", "-2.5", 4.0), "5, 2.5, 0, -2.5", "5", "a(n) = 5 - 2.5 × (n - 1)"),
        (arithmetic("7", "0", 3.0), "7, 7, 7", "21", "a(n) = 7 + 0 × (n - 1)"),
        (arithmetic("-0.05", "0.05", 3.0), "-0.05, 0, 0.05", "0", "a(n) = -0.05 + 0.05 × (n - 1)"),
    ] {
        let s = generate(&i).unwrap();
        assert_eq!((s.list().as_str(), s.sum.as_str(), s.formula.as_str()), (terms, sum, formula));
    }
}

// Source: OEIS A005408 (odd numbers), A000244 (powers of 3), A000079 (2^100).
#[test]
fn oeis_as_arithmetic_or_geometric() {
    assert_eq!(generate(&arithmetic("1", "2", 8.0)).unwrap().list(), "1, 3, 5, 7, 9, 11, 13, 15");
    assert_eq!(generate(&geometric("1", "3", 8.0)).unwrap().list(), "1, 3, 9, 27, 81, 243, 729, 2187");
    let i = Input { start_index: Some(101.0), ..geometric("1", "2", 1.0) };
    assert_eq!(generate(&i).unwrap().list(), "1267650600228229401496703205376");
}

#[test]
fn up_to_in_both_directions() {
    let list = |i: Input| generate(&i).map(|s| s.list());
    let to = |i: Input<'static>, up_to: &'static str| list(Input { up_to, count: None, ..i });
    assert_eq!(to(arithmetic("10", "-3", 1.0), "0").unwrap(), "10, 7, 4, 1");
    assert_eq!(to(geometric("80", "0.5", 1.0), "10").unwrap(), "80, 40, 20, 10");
    assert_eq!(to(geometric("80", "1/2", 1.0), "5/2").unwrap(), "80, 40, 20, 10, 5, 5/2");
    assert_eq!(to(geometric("-1", "2", 1.0), "-8").unwrap(), "-1, -2, -4, -8");
    assert_eq!(to(geometric("-8", "0.5", 1.0), "-2").unwrap(), "-8, -4, -2");
    let s = generate(&Input { up_to: "0", ..Input { count: None, ..arithmetic("10", "-3", 1.0) } }).unwrap();
    noted(&s, "up_to is the smallest value that can be listed");
    let both = generate(&Input { up_to: "100", count: Some(3.0), ..input("primes") }).unwrap();
    assert_eq!(both.list(), "2, 3, 5");
    noted(&both, "the next one is 7");
    fails(Input { up_to: "0", count: None, ..geometric("8", "0.5", 1.0) }, "never reach it");
    fails(Input { up_to: "9", ..geometric("1", "-2", 1.0) }, "Use count instead");
    fails(Input { up_to: "9", ..arithmetic("1", "0", 1.0) }, "never passed");
    fails(Input { up_to: "1000000", ..input("primes") }, "more than 10000 terms");
    // OEIS A000040: there are 9592 primes below 100000.
    assert_eq!(generate(&Input { up_to: "1e5", ..input("primes") }).unwrap().terms.len(), 9592);
    // The limit applies before terms get long, and slow growth is not cut off silently.
    assert_eq!(generate(&Input { up_to: "1e100", ..input("factorials") }).unwrap().terms.len(), 70);
}

/// Inputs that can be read in two ways, each refused or with the reading in the result.
#[test]
fn ambiguous_starts_are_named() {
    // "The first 5 Fibonacci numbers" is 0, 1, 1, 2, 3 or 1, 1, 2, 3, 5.
    for (kind, start, other) in [
        ("fibonacci", "Starts at F(0) = 0. For 1, 1, 2, 3 set start_index to 1", "1, 1, 2, 3"),
        ("lucas", "Starts at L(0) = 2. For 1, 3, 4, 7 set start_index to 1", "1, 3, 4, 7"),
        ("pell", "Starts at P(0) = 0. For 1, 2, 5, 12 set start_index to 1", "1, 2, 5, 12"),
        ("catalan", "For 1, 2, 5, 14 set start_index to 1", "1, 2, 5, 14"),
        ("factorials", "Starts at 0! = 1 with 1, 1, 2. For 1, 2, 6, 24 set start_index to 1", "1, 2, 6, 24"),
        ("tribonacci", "For 0, 1, 1, 2 set start_index to 1", "0, 1, 1, 2"),
        ("squares", "Starts at n = 1. To include 0", "1, 4, 9, 16"),
        ("triangular", "Starts at n = 1. To include 0", "1, 3, 6, 10"),
    ] {
        noted(&generate(&input(kind)).unwrap(), start);
        assert_eq!(first(kind, 4, 1), other);
        let chosen = Input { start_index: Some(1.0), ..input(kind) };
        assert!(generate(&chosen).unwrap().notes.is_empty());
    }
    assert_eq!(first("tribonacci", 4, 2), "1, 1, 2, 4");
}

#[test]
fn ambiguous_numbers() {
    // 1,500 is 1500 or 1.5; 1.500 likewise.
    let s = generate(&arithmetic("1,500", "1.500", 2.0)).unwrap();
    assert_eq!(s.list(), "1500, 1501.5");
    noted(&s, "1,500 was read as 1500, with commas between thousands");
    noted(&s, "1.500 was read as 1.5, with a decimal point. If you mean 1500, leave out the point");
    assert_eq!(generate(&arithmetic("1 234 567", "-1,000.5", 2.0)).unwrap().list(), "1234567, 1233566.5");
    // 0.125 can only be a decimal.
    assert!(generate(&arithmetic("0.125", "2.25", 2.0)).unwrap().notes.is_empty());
    for (text, part) in [
        ("1,5", "Write one number, with a point for decimals: 1.5"),
        ("0,500", "0.500"),
        ("12,34,567", "not one number"),
        ("1.500.000", "not one number"),
        ("1, 2", "not one number"),
        ("1 1/2", "such as 3/2 (not 1 1/2)"),
        ("1,500/7", "without separators"),
        ("1/0", "divides by zero"),
        ("50%", "plain number"),
    ] {
        fails(arithmetic(text, "1", 2.0), part);
    }
    // Growing by 50% is 1.5, keeping 50% is 0.5.
    fails(geometric("100", "50%", 3.0), "ratio 1.5; keeping 50% of each term is 0.5");
}

#[test]
fn ambiguous_parameters() {
    // "first 5 Fibonacci numbers" sent as first_term = 5.
    fails(Input { first_term: "5", ..input("fibonacci") }, "To set how many terms you get use count");
    fails(Input { ratio: "2", ..arithmetic("1", "", 3.0) }, "uses difference, not ratio");
    fails(Input { difference: "2", ..geometric("1", "2", 3.0) }, "uses ratio, not difference");
    fails(arithmetic("1", "", 3.0), "An arithmetic sequence needs both first_term and difference");
    fails(geometric("", "2", 3.0), "A geometric sequence needs both first_term and ratio");
    // From 10 down by 5 never gets to 100; from 200 the first term is already past it.
    fails(Input { up_to: "100", ..arithmetic("10", "-5", 3.0) }, "a(1) = 10 is already below up_to = 100");
    fails(Input { up_to: "100", ..arithmetic("200", "5", 3.0) }, "already above up_to = 100");
    assert_eq!(generate(&Input { count: Some(3.0), ..input("Prime Numbers") }).unwrap().list(), "2, 3, 5");
    fails(input("even"), "For even numbers use arithmetic");
}

#[test]
fn limits() {
    for bad in [0.0, -1.0, 2.5, 10001.0, f64::NAN, f64::INFINITY] {
        fails(Input { count: Some(bad), ..input("primes") }, "count must be a whole number from 1 to 10000");
    }
    fails(Input { start_index: Some(10001.0), ..input("primes") }, "from 0 to 10000");
    fails(Input { start_index: Some(0.0), ..input("primes") }, "p(1) is the first term");
    assert_eq!(generate(&Input { count: Some(10000.0), ..input("squares") }).unwrap().terms[9999], "100000000");
    // Python sieve of Eratosthenes: p(19999) = 224729.
    assert_eq!(first("primes", 10000, 10000).rsplit(", ").next(), Some("224729"));
    let error = generate(&Input { count: Some(10000.0), ..input("fibonacci") }).unwrap_err();
    let fits: f64 = error.split("The first ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    assert!(generate(&Input { count: Some(fits), ..input("fibonacci") }).unwrap().list().len() <= MAX_OUTPUT);
    fails(Input { count: Some(fits + 1.0), ..input("fibonacci") }, "longer than 200000 characters");
    fails(Input { start_index: Some(9999.0), ..input("factorials") }, "Use a smaller start_index");
    fails(Input { start_index: Some(9999.0), up_to: "5", ..input("factorials") }, "Use a smaller start_index");
    // Python, len(str(math.factorial(n))): 3248! has 9998 digits, 3249! has 10001.
    assert_eq!(first("factorials", 1, 3248).len(), 9998);
    fails(Input { start_index: Some(3249.0), ..input("factorials") }, "more than 10000 digits");
}

#[test]
fn odd_text() {
    for text in ["é😀", "１２", "½", "٣", "--5", "-", ".", "e5", "5e", "5e1.5", "1e101", "2^3", "NaN", "inf", "1/2/3", "1\0", "+-5"] {
        assert!(generate(&arithmetic(text, "1", 2.0)).is_err(), "{text}");
        assert!(generate(&Input { up_to: text, ..input("primes") }).is_err(), "{text}");
        assert!(generate(&input(text)).is_err());
    }
    fails(arithmetic(&"9".repeat(101), "1", 2.0), "at most 100 characters");
    fails(geometric("0", "2", 2.0), "other than 0");
    fails(geometric("2", "0.0", 2.0), "other than 0");
    assert_eq!(generate(&arithmetic("\u{2212}5", " +2 ", 3.0)).unwrap().list(), "-5, -3, -1");
    assert_eq!(generate(&arithmetic("1e3", "2.5E-1", 3.0)).unwrap().list(), "1000, 1000.25, 1000.5");
    assert_eq!(generate(&arithmetic(".5", "5.", 2.0)).unwrap().list(), "0.5, 5.5");
}

#[test]
fn report_and_separators() {
    // OEIS A000045.
    let s = generate(&Input { count: Some(5.0), separator: "newline", ..input("fibonacci") }).unwrap();
    assert_eq!(
        s.report(),
        "0\n1\n1\n2\n3\n\n5 terms, F(0) to F(4) = 3\nSum: 7\n\
         Formula: F(n) = F(n-1) + F(n-2), with F(0) = 0 and F(1) = 1 (OEIS A000045)\n\
         Note: Starts at F(0) = 0. For 1, 1, 2, 3 set start_index to 1."
    );
    let one = generate(&Input { count: Some(1.0), separator: "space", start_index: Some(1000.0), ..input("fibonacci") }).unwrap();
    assert!(one.report().contains("1 term: F(1000), 209 characters long\n"));
    fails(Input { separator: ";", ..input("fibonacci") }, "comma, newline or space");
}

// Source: OEIS A000032, b-file read 2026-12-24: L(0) to L(5) = 2, 1, 3, 4, 7, 11. Not above 1: only L(1).
#[test]
fn lucas_up_to_below_the_first_term() {
    for (up_to, count, start) in [("1", None, None), ("1.5", None, None), ("1", Some(5.0), None), ("1", Some(1.0), Some(0.0)), ("3/2", None, Some(0.0))] {
        let s = generate(&Input { up_to, count, start_index: start, ..input("lucas") }).unwrap();
        assert_eq!((s.list().as_str(), s.first_index, s.last_index(), s.sum.as_str()), ("1", 1, 1, "1"), "{up_to}");
        assert_eq!(s.notes, [format!("L(0) = 2 is above up_to = {up_to}, so the list starts at L(1).")]);
    }
    let to = |up_to: &str, start: f64| generate(&Input { up_to, start_index: Some(start), ..input("lucas") }).map(|s| s.list());
    assert_eq!(to("1", 1.0).unwrap(), "1");
    assert_eq!(to("2", 0.0).unwrap(), "2, 1");
    assert_eq!(to("10", 0.0).unwrap(), "2, 1, 3, 4, 7");
    // Nothing to list, and what the message says about the other terms is true.
    let error = to("0.5", 0.0).unwrap_err();
    assert_eq!(error, "There are no terms to list: L(1) = 1 is already above up_to = 0.5. No later term is smaller.");
    assert!(to("2", 2.0).unwrap_err().contains("L(2) = 3 is already above"));
    // OEIS A000045: F(1) = F(2) = 1, so the terms do not get larger right away.
    fails(Input { up_to: "0.5", start_index: Some(1.0), ..input("fibonacci") }, "F(1) = 1 is already above up_to = 0.5. No later term is smaller.");
}

/// `rises_from` is right for every named sequence, from any start.
/// Source: the terms in `oeis_first_terms`, which come from the OEIS b-files.
#[test]
fn up_to_lists_every_term_that_is_not_above_it() {
    for (kind, terms) in [
        ("fibonacci", vec![0, 1, 1, 2, 3, 5, 8]),
        ("lucas", vec![2, 1, 3, 4, 7, 11, 18]),
        ("tribonacci", vec![0, 0, 1, 1, 2, 4, 7]),
        ("pell", vec![0, 1, 2, 5, 12, 29, 70]),
        ("catalan", vec![1, 1, 2, 5, 14, 42, 132]),
        ("factorials", vec![1, 1, 2, 6, 24, 120, 720]),
        ("triangular", vec![0, 1, 3, 6, 10, 15, 21]),
        ("squares", vec![0, 1, 4, 9, 16, 25, 36]),
        ("cubes", vec![0, 1, 8, 27, 64, 125, 216]),
        ("pentagonal", vec![0, 1, 5, 12, 22, 35, 51]),
        ("hexagonal", vec![0, 1, 6, 15, 28, 45, 66]),
    ] {
        for start in 0..4 {
            for up_to in 0..7 {
                let expected: Vec<String> = terms[start..].iter().filter(|t| **t <= up_to).map(i32::to_string).collect();
                let i = Input { up_to: &up_to.to_string(), start_index: Some(start as f64), ..input(kind) };
                assert_eq!(generate(&i).map_or(vec![], |s| s.terms), expected, "{kind} from {start} up to {up_to}");
            }
        }
    }
}

// Source: 10^n has n + 1 digits by definition; the others CPython 3, len(str(...)) of the exact value.
#[test]
fn digit_limit_is_exact() {
    let term = |first_term, ratio, start: f64| generate(&Input { start_index: Some(start), ..geometric(first_term, ratio, 1.0) }).map(|s| s.list());
    let digits = |s: String| s.bytes().filter(u8::is_ascii_digit).count();
    // a(10000) = 10^9999 and a(10001) = 10^10000.
    assert_eq!(digits(term("1", "10", 10000.0).unwrap()), 10000);
    let two = Input { start_index: Some(10000.0), ..geometric("1", "10", 2.0) };
    fails(two, "a(10001) has more than 10000 digits, which is more than this tool lists. Only 1 term, a(10000), fits: set count to 1.");
    fails(Input { start_index: Some(10000.0), ..geometric("-10", "10", 1.0) }, "a(10000) has more than 10000 digits");
    // 0.1^9999 is 0. and 9999 decimals; one more is 10001 digits.
    assert_eq!(digits(term("1", "0.1", 10000.0).unwrap()), 10000);
    assert!(term("0.1", "0.1", 10000.0).is_err());
    // A fraction is one term: (1000000007/1000000009)^555 has 9992 digits, ^556 has 10010.
    assert_eq!(digits(term("1", "1000000007/1000000009", 556.0).unwrap()), 9992);
    assert!(term("1", "1000000007/1000000009", 557.0).unwrap_err().contains("more than 10000 digits"));
}

// Source: arithmetic. 9091 terms of 20 digits and 9090 separators of 2 are 181820 + 18180 = 200000 characters.
#[test]
fn character_limit_is_exact() {
    let s = generate(&arithmetic("12345678901234567890", "0", 9091.0)).unwrap();
    assert_eq!(s.list().len(), 200_000);
    fails(arithmetic("12345678901234567890", "0", 9092.0), "The first 9091 terms, a(1) to a(9091), fit: set count to 9091 or less.");
}

// Source: the numbers as typed; a point is the decimal mark in every form this tool documents.
#[test]
fn ordinary_decimals_have_no_note() {
    for text in ["3.125", "12.375", "-1.005", "999.999", "0.500", "1.50", "1234.500", "1.5000"] {
        assert!(generate(&arithmetic(text, "1", 1.0)).unwrap().notes.is_empty(), "{text}");
    }
    for (text, read) in [("1.500", "1.5"), ("-12.340", "-12.34"), ("1.000", "1")] {
        let s = generate(&arithmetic(text, "1", 1.0)).unwrap();
        assert_eq!(s.list(), read);
        noted(&s, &format!("{text} was read as {read}, with a decimal point"));
    }
}

/// A suggested correction is the number that was typed, with only the comma changed.
/// Source: scientific notation, 1.5e3 = 1500 and 2.5e-1 = 0.25.
#[test]
fn suggested_corrections_keep_sign_and_exponent() {
    for (typed, suggestion, value) in [
        ("1,5e3", "1.5e3", "1500"),
        ("-1,5", "-1.5", "-1.5"),
        ("\u{2212}2,5E-1", "-2.5E-1", "-0.25"),
        ("1,25e+2", "1.25e+2", "125"),
    ] {
        let error = generate(&arithmetic(typed, "1", 1.0)).unwrap_err();
        assert!(error.ends_with(&format!("with a point for decimals: {suggestion}")), "{error}");
        assert_eq!(generate(&arithmetic(suggestion, "1", 1.0)).unwrap().list(), value);
    }
    // 1,500 alone is read as 1500, so both readings are offered.
    fails(arithmetic("-1,500e3", "1", 1.0), "Write -1.500e3 if the comma is a decimal mark, or -1500e3 if it is between thousands.");
    // With a point as well the comma is not a decimal mark.
    fails(arithmetic("1,5.2", "1", 1.0), "not one number");
}

// Source: CPython 3: 3248! has 9998 digits, 3249! has 10001. OEIS A000040: the primes start 2, 3.
#[test]
fn one_term_is_singular() {
    let error = generate(&Input { start_index: Some(3248.0), count: Some(10.0), ..input("factorials") }).unwrap_err();
    assert_eq!(error, "3249! has more than 10000 digits, which is more than this tool lists. Only 1 term, 3248!, fits: set count to 1.");
    let s = generate(&Input { up_to: "9", count: Some(1.0), ..input("primes") }).unwrap();
    assert_eq!(s.notes, ["Stopped after count = 1 term. More terms fit within up_to; the next one is 3."]);
}

// Source: the names in the OEIS titles: Lucas is a person's name, not a plural.
#[test]
fn only_plural_names_have_a_singular() {
    for wrong in ["luca", "luca numbers", "fibonaccis", "triangulars", "pells", "primess", "s", "", " numbers"] {
        fails(Input { count: Some(3.0), ..input(wrong) }, "type must be one of");
    }
    for (name, kind) in [
        ("prime", "primes"), ("Prime numbers", "primes"), ("square", "squares"), ("Square numbers", "squares"), ("cube", "cubes"),
        ("factorial", "factorials"), ("Fibonacci sequence", "fibonacci"), ("LUCAS", "lucas"), ("Lucas numbers", "lucas"),
    ] {
        assert_eq!(generate(&input(name)).unwrap().kind.name(), kind);
    }
}

// Source: trial division in CPython: the 18294th to 18297th prime, and the last term and sum of each list.
// The square of a prime above 65535 does not fit in 32 bits. wasm wrapped it around and lost 203897.
#[test]
fn primes_beyond_the_square_root_of_32_bits() {
    let s = first("primes", 10000, 10000);
    assert!(s.contains(", 203873, 203897, 203909, 203911, "));
    for (start, count, last, sum) in [
        (10000.0, 10000.0, "224729", "1641469906"),
        (10000.0, 8294.0, "203873", "1275939160"),
        (10000.0, 8295.0, "203897", "1276143057"),
        (9000.0, 10000.0, "212353", "1521802936"),
        (8295.0, 10000.0, "203897", "1437984938"),
    ] {
        let s = generate(&Input { start_index: Some(start), count: Some(count), ..input("primes") }).unwrap();
        assert_eq!((s.terms.last().unwrap().as_str(), s.sum.as_str()), (last, sum), "{start} {count}");
    }
}

// Source: OEIS A000045 for the terms.
#[test]
fn type_and_separator_ignore_case() {
    for (kind, separator, list) in [
        ("fibonacci", "Newline", "0\n1\n1"),
        ("Fibonacci", "NEWLINE", "0\n1\n1"),
        ("FIBONACCI", " Space ", "0 1 1"),
        ("fibonacci", "Comma", "0, 1, 1"),
    ] {
        let i = Input { count: Some(3.0), separator, ..input(kind) };
        assert_eq!(generate(&i).unwrap().list(), list, "{separator}");
    }
}

// Source: CPython decimal with 400 digits. 1.0001^9999 = 2.717874... and 1.0001^10000 = 2.718145...,
// 0.9999^9999 = 0.367897... and 0.9999^10000 = 0.367861..., so the limits below allow exactly 10000 terms or more.
// For the arithmetic ones (up_to - first) / difference + 1.
#[test]
fn up_to_too_far_away_is_named_before_the_length() {
    let far = |first_term, step, up_to, count: Option<f64>| {
        let i = if first_term == "a" { Input { first_term: "1", difference: step, ..input("arithmetic") } } else { Input { first_term, ratio: step, ..input("geometric") } };
        generate(&Input { up_to, count, ..i }).unwrap_err()
    };
    let tiny = format!("1.{}1", "0".repeat(90));
    for (first_term, step, up_to) in [
        ("a", "1e-100", "2"),
        ("a", "-1e-100", "0"),
        ("1", "1.0000000001", "2"),
        ("-1", "1.0000000001", "-2"),
        ("1", &tiny, "2"),
        ("1", "10001/10000", "2.7182"),
        ("1", "1.0001", "2.7182"),
        ("1", "0.9999", "0.36786"),
    ] {
        let error = far(first_term, step, up_to, None);
        assert!(error.starts_with("There are more than 10000 terms before up_to is passed. Use an up_to closer to the first term, or set count to "), "{step}: {error}");
        // The count it names is the largest one that works.
        let fits: f64 = error.rsplit("count to ").next().unwrap().split([' ', '.']).next().unwrap().parse().unwrap();
        let i = if first_term == "a" { arithmetic("1", step, fits) } else { geometric(first_term, step, fits) };
        assert_eq!(generate(&i).unwrap().terms.len(), fits as usize);
        assert!(generate(&Input { count: Some(fits + 1.0), ..i }).is_err());
    }
    let huge = format!("1{}e100", "0".repeat(90));
    // At most 10000 terms: here the length is the problem, and the advice says what it costs.
    for (first_term, step, up_to) in [("1", "1.0001", "2.7181"), ("1", "0.9999", "0.36787"), ("1", "1.5", &huge), ("1", "10001/10000", "2")] {
        let error = far(first_term, step, up_to, None);
        assert!(error.starts_with("This list is longer than 200000 characters"), "{step}: {error}");
        assert!(error.ends_with(" or less. The list then ends before up_to is reached."), "{step}: {error}");
    }
    // With a count the distance to up_to does not matter.
    let error = far("a", "1e-100", "2", Some(5000.0));
    assert!(error.starts_with("This list is longer than 200000 characters"), "{error}");
    // Without up_to nothing is said about it.
    assert!(!generate(&geometric("1", "1.0001", 5000.0)).unwrap_err().contains("up_to"));
    // Exactly 10000 terms are allowed, 10001 are not.
    let to = |up_to| generate(&Input { first_term: "1", difference: "1", up_to, ..input("arithmetic") }).map(|s| s.terms.len());
    assert_eq!(to("10000").unwrap(), 10000);
    assert!(to("10001").unwrap_err().ends_with("or set count to 10000 or less."));
}

// Source: subtraction. 5, 4, 3 with up_to 3; 10, 7, 4, 1 with up_to 0, which is itself not a term.
#[test]
fn falling_note_only_when_up_to_ended_the_list() {
    let run = |first_term, difference, up_to, count| {
        let s = generate(&Input { up_to, count, first_term, difference, ..input("arithmetic") }).unwrap();
        (s.list(), s.notes)
    };
    let smallest = "The terms get smaller, so up_to is the smallest value that can be listed.".to_string();
    let stopped = "Stopped after count = 2 terms. More terms fit within up_to; the next one is 3.".to_string();
    assert_eq!(run("5", "-1", "3", Some(2.0)), ("5, 4".into(), vec![stopped]));
    assert_eq!(run("5", "-1", "3", Some(3.0)), ("5, 4, 3".into(), vec![smallest.clone()]));
    assert_eq!(run("5", "-1", "3", None), ("5, 4, 3".into(), vec![smallest.clone()]));
    assert_eq!(run("10", "-3", "0", None), ("10, 7, 4, 1".into(), vec![smallest]));
    let s = generate(&Input { up_to: "10", ..geometric("80", "0.5", 2.0) }).unwrap();
    assert_eq!((s.list().as_str(), s.notes.len()), ("80, 40", 1));
    noted(&s, "the next one is 20");
}
