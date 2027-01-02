use super::*;
use crate::divide::Step;

fn ok(problem: &str) -> Solution {
    solve(problem, 20.0).unwrap_or_else(|e| panic!("{problem}: {e}"))
}

fn err(problem: &str) -> String {
    match solve(problem, 20.0) {
        Ok(s) => panic!("{problem} was read as {}", s.summary),
        Err(e) => e,
    }
}

/// The reading, such as `1234/5`.
fn reading(problem: &str) -> String {
    let s = ok(problem);
    format!("{}/{}", s.dividend, s.divisor)
}

fn noted(problem: &str, read_as: &str, note: &str) {
    assert_eq!(reading(problem), read_as, "{problem}");
    let notes = ok(problem).notes.join("\n");
    assert!(notes.contains(note), "{problem}: {notes}");
}

// Python 3: divmod of the absolute values with the signs put back, fractions.Fraction, the
// decimals with a dict of remainders, and sympy.n_order for long periods. 400 problems with
// random.seed(20270102); the fields are dividend;divisor;q r;decimal;fraction;mixed;before;period.
#[test]
fn python_cases() {
    let lines: Vec<&str> = include_str!("python_cases.txt").lines().collect();
    assert_eq!(lines.len(), 400);
    // Counting the long repeating parts takes time, so several threads share it.
    std::thread::scope(|scope| {
        for part in lines.chunks(50) {
            scope.spawn(move || part.iter().for_each(|line| python_case(line)));
        }
    });
}

fn python_case(line: &str) {
    let f: Vec<&str> = line.split(';').collect();
    let s = ok(&format!("{} / {}", f[0], f[1]));
    assert_eq!(s.whole.as_ref().map_or("-".into(), |(q, r)| format!("{q} {r}")), f[2], "{line}");
    assert_eq!(s.decimal, f[3], "{line}");
    assert_eq!(s.fraction, f[4], "{line}");
    assert_eq!(s.mixed.as_deref().unwrap_or("-"), f[5], "{line}");
    match &s.repeat {
        None => assert_eq!(f[7], "0", "{line}"),
        Some(r) => {
            assert_eq!(r.after.to_string(), f[6], "{line}");
            assert_eq!(r.length.map_or(">".into(), |l| l.to_string()), f[7], "{line}");
        }
    }
}

/// The sure values of the task, and examples in Wikipedia's article "Long division".
#[test]
fn published_values() {
    for (problem, summary) in [
        ("1234 / 5", "1234 ÷ 5 = 246 remainder 4, or 246.8 as a decimal"),
        ("945 ÷ 21", "945 ÷ 21 = 45"),
        ("7 ÷ 12", "7 ÷ 12 = 0 remainder 7, or 0.58(3) as a decimal"),
        ("22 / 7", "22 ÷ 7 = 3 remainder 1, or 3.(142857) as a decimal"),
        ("1000 / 8", "1000 ÷ 8 = 125"),
        ("12.5 / 0.25", "12.5 ÷ 0.25 = 50"),
        // Wikipedia
        ("127 / 4", "127 ÷ 4 = 31 remainder 3, or 31.75 as a decimal"),
        ("1260257 / 37", "1260257 ÷ 37 = 34061"),
    ] {
        assert_eq!(ok(problem).summary, summary);
    }
    assert_eq!(ok("1/97").repeat.unwrap().length, Some(96));
}

// Wikipedia, "Long division", any number of digits: 111, 150 − 148, 225 − 222, 37, and no row for
// the 0. The rows, the order and the columns are those of the article.
#[test]
fn published_layout() {
    let expected = "
       34061
    ________
37 ) 1260257
    −111
     ---
      150
     −148
      ---
        225
       −222
        ---
          37
         −37
          --
           0";
    assert_eq!(format!("\n{}", ok("1260257 / 37").layout), expected);
}

#[test]
fn layouts_with_a_point() {
    // Wikipedia's 127 ÷ 4: 12, 7 − 4, 30 − 28, 20 − 20.
    let expected = "
      3 1.7 5
   __________
4 ) 1 2 7.0 0
   −1 2
    ---
        7
       −4
        -
        3 0
       −2 8
        ---
          2 0
         −2 0
          ---
            0";
    assert_eq!(format!("\n{}", ok("127/4").layout), expected);
    let expected = "
    0.0 1 6
   ________
3 ) 0.0 5 0
       −3
        -
        2 0
       −1 8
        ---
          2";
    assert_eq!(format!("\n{}", ok("0.05/3").layout), expected);
    let expected = "\n    0\n   __\n5 ) 0";
    assert_eq!(format!("\n{}", ok("0/5").layout), expected);
}

/// Every step adds up, the digits make the quotient, and divisor × quotient + what is left is the
/// dividend; checked with big integers, also in the text of the layout.
#[test]
fn every_step_adds_up() {
    let number = |digits: &[u8]| BigUint::from_radix_be(digits, 10).unwrap();
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split(';').collect();
        let p = read::problem(&format!("{} / {}", f[0], f[1])).unwrap();
        let (digits, point, by) = divide::shift(&p.dividend, &p.divisor);
        for decimals in [0, 7, 100] {
            let w = work(&digits, point, by, decimals.max(digits.len() - point));
            assert_eq!(number(&w.quotient) * by + w.rest, number(&w.digits), "{line}");
            let mut before: Option<&Step> = None;
            for s in &w.steps {
                assert!(s.rest < by && s.product == by * u128::from(s.digit) && s.part == s.product + s.rest, "{line}");
                if let Some(b) = before {
                    assert_eq!((s.at, s.part), (b.at + 1, b.rest * 10 + u128::from(w.digits[s.at])), "{line}");
                }
                before = Some(s);
            }
            let text = report::layout(&w, by);
            let rows: Vec<&str> = text.lines().collect();
            let value = |row: &str| row.chars().filter(char::is_ascii_digit).collect::<String>().parse::<u128>().unwrap();
            let end = |row: &str| row.chars().count();
            let mut part = w.steps.first().map_or(0, |s| s.part);
            for group in rows[3..].chunks(3) {
                let [product, line_row, next] = group else { panic!("{line}: {text}") };
                assert!(product.trim_start().starts_with('−') && line_row.trim_start().chars().all(|c| c == '-'));
                assert_eq!(end(product), end(line_row), "{text}");
                let rest = part - value(product);
                // Some digits of the dividend are brought down after it.
                let brought = (end(next) - end(product)) / if w.decimals() > 0 { 2 } else { 1 };
                assert!(value(next).to_string().starts_with(&rest.to_string()) || rest == 0, "{text}");
                if group.as_ptr() == rows[rows.len() - 3..].as_ptr() {
                    assert_eq!(value(next), w.rest);
                } else {
                    assert_eq!(value(next) / 10u128.pow(brought.min(37) as u32), rest, "{text}");
                }
                part = value(next);
            }
        }
    }
}

#[test]
fn steps_in_words() {
    assert_eq!(ok("1234 / 5").steps, [
        "Use digits of 1234 from the left until 5 goes into the number: 12.",
        "Divide: 12 ÷ 5 gives 2. Multiply: 2 × 5 = 10. Subtract: 12 − 10 = 2. Bring down the 3: 23.",
        "Divide: 23 ÷ 5 gives 4. Multiply: 4 × 5 = 20. Subtract: 23 − 20 = 3. Bring down the 4: 34.",
        "Divide: 34 ÷ 5 gives 6. Multiply: 6 × 5 = 30. Subtract: 34 − 30 = 4. All digits are used: the whole part is 246 and the remainder is 4. Write the decimal point in the quotient. Bring down the 0: 40.",
        "Divide: 40 ÷ 5 gives 8. Multiply: 8 × 5 = 40. Subtract: 40 − 40 = 0.",
        "Nothing is left, so the division is complete: 1234 ÷ 5 = 246.8.",
    ]);
    let s = solve("1234 / 5", 0.0).unwrap();
    assert_eq!(s.steps.last().unwrap(), "All digits are used: 1234 ÷ 5 = 246 remainder 4.");
    assert!(s.notes.is_empty());
    assert_eq!(s.decimal, "246.8");
    assert_eq!(ok("12.5 ÷ 0.25").steps[0], "Move the decimal point of both numbers 2 places to the right, so that the divisor is a whole number: 12.5 ÷ 0.25 becomes 1250 ÷ 25.");
    assert_eq!(ok("7/12").steps.last().unwrap(), "4 is left again, as after 2 decimals. So 3 repeats without end: 7 ÷ 12 = 0.58(3).");
    assert_eq!(ok("1/3").steps.last().unwrap(), "1 is left again, as before the first decimal. So 3 repeats without end: 1 ÷ 3 = 0.(3).");
}

// Python: 1/97 → 20 decimals leave 73 (pow(10, 20, 97) = 73).
#[test]
fn work_that_stops() {
    let s = ok("1/97");
    assert_eq!(s.steps.last().unwrap(), "The written work stops here, after 20 decimals, with 0.00000000000000000073 left.");
    assert_eq!(s.notes, ["The written work stops after 20 decimals. To see all of it, set work_decimals to 96."]);
    let s = solve("1/97", 96.0).unwrap();
    assert!(s.notes.is_empty() && s.steps.last().unwrap().starts_with("1 is left again"));
    assert!(ok("1/193").notes[0].contains("All of it needs 192 decimals, more than the limit of 100."));
    // The digits of the dividend itself are used even with 0.
    let s = solve("7.25 / 3", 0.0).unwrap();
    assert!(s.layout.starts_with("    2.4 1\n"), "{}", s.layout);
    assert_eq!(s.check, "3 × 2.41 + 0.02 = 7.25 (the written work)");
    // What is left can be a whole number.
    let s = solve("4450 / 898042.1", 1.0).unwrap();
    assert_eq!(s.check, "8980421 × 0 + 44500 = 44500 (the written work)");
    assert_eq!(s.steps[1], "8980421 does not go into the number, also with the zeros up to 1 decimal, so the quotient is 0.0 so far.");
    assert_eq!(s.steps[2], "The written work stops here, after 1 decimal, with 44500 left.");
    assert_eq!(solve("1/97", 0.0).unwrap().steps[0], "97 does not go into 1, so the quotient is 0.");
    for bad in [-1.0, 101.0, 2.5, f64::NAN, f64::INFINITY] {
        assert!(solve("1/3", bad).unwrap_err().contains("whole number from 0 to 100"));
    }
}

#[test]
fn cut_decimals() {
    let s = ok("1/9973");
    assert_eq!(s.decimal.chars().count(), "0.".len() + 200 + 1);
    let period = s.repeat.clone().unwrap();
    assert_eq!((period.digits, period.length.is_some()), (None, true));
    assert!(s.notes[1].starts_with("The decimal result is cut off after 200 decimals, not rounded."), "{:?}", s.notes);
    // sympy: n_order(10, 999999937) = 333333312, n_order(10, 1000000007) = 1000000006.
    assert!(ok("1/999999937").report().contains("333333312 digits, from decimal 1"));
    assert!(ok("1/1000000007").report().contains("more than 1,000,000,000 digits, from decimal 1"));
    // A long whole part stays complete in the summary.
    let s = ok("999999999999999999999999999998 / 7");
    assert!(s.summary.contains("142857142857142857142857142856.(857142)") , "{}", s.summary);
    let s = ok("999999999999999999999999999998 / 17");
    assert!(s.summary.contains(" 58823529411764705882352941176."), "{}", s.summary);
}

// C and JavaScript: −17 % 5 = −2, 17 % −5 = 2. Python: divmod(−17, 5) = (−4, 3),
// divmod(17, −5) = (−4, −3), divmod(−17, −5) = (3, −2). Euclid: −17 = −5 × 4 + 3.
#[test]
fn negative_numbers() {
    for (problem, summary, check, note) in [
        ("-17/5", "−17 ÷ 5 = −3 remainder −2, or −3.4 as a decimal", "5 × (−3) + (−2) = −17", "gives −4 remainder 3."),
        ("17 / (-5)", "17 ÷ −5 = −3 remainder 2, or −3.4 as a decimal", "(−5) × (−3) + 2 = 17", "round the quotient down instead: −4 remainder −3."),
        ("−17 ÷ −5", "−17 ÷ −5 = 3 remainder −2, or 3.4 as a decimal", "(−5) × 3 + (−2) = −17", "gives 4 remainder 3."),
    ] {
        let s = ok(problem);
        assert_eq!((s.summary.as_str(), s.check.as_str()), (summary, check));
        assert!(s.notes[0].contains(note), "{:?}", s.notes);
    }
    let s = ok("-15/5");
    assert_eq!((s.summary.as_str(), s.notes.len()), ("−15 ÷ 5 = −3", 0));
    assert_eq!(ok("-1/5").whole.unwrap(), ("0".to_string(), "-1".to_string()));
    assert_eq!(ok("-0/5").summary, "0 ÷ 5 = 0");
    assert_eq!(ok("0/-5").decimal, "0");
    assert_eq!(ok("-0.5/3").check, "3 × 0.16 + 0.02 = 0.5 (the written work, without the minus signs)");
}

#[test]
fn zero() {
    assert!(err("5/0").starts_with("The divisor is 0, and 5 ÷ 0 has no answer"));
    assert!(err("0)5").starts_with("The divisor is 0"));
    assert!(err("5 / 0.00").starts_with("The divisor is 0"));
    assert!(err("0/0").starts_with("0 ÷ 0 has no answer"));
    assert_eq!(ok("0 / 7").whole.unwrap(), ("0".to_string(), "0".to_string()));
    assert_eq!(ok("0.0 / 0.7").summary, "0 ÷ 0.7 = 0");
}

#[test]
fn accepted_forms() {
    for p in [
        "1234 / 5", "1234/5", "1234 ÷ 5", "1234÷5", "1234 : 5", "1234:5", "1234 divided by 5", "1234 Divided By 5",
        "5)1234", "5 ) 1234", "5⟌1234", "5 | 1234", "5|1234", "5 into 1234", "(1234) / (5)", "+1234 / 5",
        "\"1234 / 5\"", "“1234 / 5”", "Problem: 1234 / 5", "problem:1234/5", "Problem: \"1234/5\"", "1234 / 5 =", "1234/5=?",
        "1234 / 5?", "1234 / 5.", " 1234\t/ 5\n", "1234.0 / 5.00", "01234 / 05", "1'234 / 5", "1.234e3 / 5",
    ] {
        assert_eq!(reading(p), "1234/5", "{p}");
    }
    assert_eq!(reading("- 17 / 5"), "-17/5");
    assert_eq!(reading("-5)−17"), "-17/-5");
    assert_eq!(reading(".5/1.234,5"), "0.5/1234.5");
}

/// Input with two meanings that is read, and says how.
#[test]
fn unclear_with_a_note() {
    noted("1,234 / 5", "1234/5", "If you mean 1.234, write it like that.");
    noted("1.234 / 5", "1.234/5", "If you mean 1234, write it like that.");
    noted("12,5 / 5", "12.5/5", "\"12,5\" was read as 12.5, with the comma as the decimal mark.");
    noted("12:30", "12/30", "\":\" was read as a division sign, 12 ÷ 30, not as a time or a ratio.");
    noted("16:9", "16/9", "not as a time or a ratio");
    noted("1234 | 5", "5/1234", "If you mean 1234 ÷ 5, write it with ÷ or /.");
    noted("1234 into 5", "5/1234", "If you mean 1234 ÷ 5, write it with ÷ or /.");
    // The same note only once.
    assert_eq!(ok("1,500 / 1,500").notes.len(), 1);
    assert!(ok("5)1234").notes.is_empty());
}

/// Input with two meanings that is refused.
#[test]
fn unclear_refused() {
    for (p, message) in [
        ("1 234/5", "thousands, a mixed number or two numbers"),
        ("3 1/2", "thousands, a mixed number or two numbers"),
        ("1234 5", "no division sign"),
        ("1234", "only one number"),
        ("1/2 ÷ 3", "more than one division sign"),
        ("1/2/2027", "more than one division sign"),
        ("1:30:15", "more than one division sign"),
        ("1234 // 5", "more than one division sign"),
        ("5)1234/2", "could not be read as one number"),
        ("2000,000 / 5", "comma in an unusual place"),
        ("1.234 / 1,5", "can be 1.234 or 1234"),
        ("1,5 / 1,234", "can be 1234 or 1.234"),
        ("1.234 / 1.234.567", "can be 1.234 or 1234"),
        ("1234 divided into 5", "could not be read"),
        ("1234 % 5", "no division sign"),
        ("1234 mod 5", "no division sign"),
        ("1234 \\ 5", "no division sign"),
    ] {
        assert!(err(p).contains(message), "{p}: {}", err(p));
    }
}

#[test]
fn refused() {
    for p in [
        "", "  ", "What is 1234 / 5?", "1234 / 5 apples", "$1234 / 5", "1234 / 5%", "1234 km / 5 h", "1234 / 5 = 246.8", "1234 /",
        "/ 5", "abc", "1234 / x", "½ / 3", "1234 / 5 and 7", "allow 10 / 5", "1234 / 5 r 4", "1) 1234 / 5", "(5)1234", "1/2 cup",
        "1234 - 5", "1234 * 5", "--5 / 3", "1_0_0 / 5", "0x10 / 2", "1O / 2", "²³ / 5", "漢字 / 5", "🎉🎉)5", "5;1234", "1234, 5",
        "dividend;divisor\n1234;5", "1234 / 5\n945 / 21", "1234/5,945/21", "(1234 / 5)",
    ] {
        let e = err(p);
        assert!(e.contains("1234 / 5") || e.contains("12.5 / 0.25"), "{p}: {e}");
    }
    // The advice in the messages works.
    for p in ["1234 / 5", "1234 ÷ 5", "1234 : 5", "5)1234", "5 into 1234", "12.5 / 0.25"] {
        ok(p);
    }
}

#[test]
fn limits() {
    let nines = "9".repeat(30);
    ok(&format!("{nines} / {nines}"));
    assert!(err(&format!("{nines}9 / 3")).contains("has 31 digits when written out. The limit is 30"));
    assert!(err("1e30 / 3").contains("31 digits"));
    assert!(err(&format!("1 / 0.{}1", "0".repeat(29))).contains("31 digits"));
    assert!(err(&"1".repeat(201)).contains("longer than 200 characters"));
    assert!(err(&"÷".repeat(100_000)).contains("longer than 200 characters"));
    // The longest work: 59 digits before the point and 100 decimals.
    let s = solve(&format!("{nines} / 0.{}7", "0".repeat(28)), 100.0).unwrap();
    assert!(s.report().len() < 40_000);
    let s = solve(&format!("{nines} / 1.{}7", "0".repeat(28)), 100.0).unwrap();
    assert!(s.report().len() < 150_000, "{}", s.report().len());
}
