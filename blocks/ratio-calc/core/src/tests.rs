use super::*;

fn ask(ratio: &str) -> Solution {
    solve(&Request { ratio, ..Default::default() }).unwrap_or_else(|e| panic!("{ratio}: {e}"))
}

fn error(ratio: &str) -> String {
    match solve(&Request { ratio, ..Default::default() }) {
        Ok(s) => panic!("{ratio} was accepted: {s:?}"),
        Err(e) => e,
    }
}

fn split_of(ratio: &str, amount: &str, decimals: Option<f64>) -> Result<Solution, String> {
    solve(&Request { ratio, split: Some(amount), decimals, ..Default::default() })
}

fn shares(ratio: &str, amount: &str, decimals: Option<f64>) -> Vec<String> {
    let s = split_of(ratio, amount, decimals).unwrap_or_else(|e| panic!("{amount} in {ratio}: {e}"));
    s.split.unwrap().shares.into_iter().map(|n| n.decimal).collect()
}

fn scaled(ratio: &str, to: &str, term: f64) -> Scaled {
    solve(&Request { ratio, scale_to: Some(to), scale_term: Some(term), ..Default::default() }).unwrap().scaled.unwrap()
}

fn unknown(ratio: &str) -> String {
    let s = ask(ratio);
    assert_eq!(s.unknowns.len(), 1, "{ratio}");
    s.unknowns[0].value.exact.clone()
}

// ---- answers from published sources ----

/// OpenStax Prealgebra 2e, section 5.6 "Ratios and Rate", examples 5.58 to 5.62.
/// https://openstax.org/books/prealgebra-2e/pages/5-6-ratios-and-rate
#[test]
fn openstax_ratios() {
    for (typed, printed) in [
        ("15 to 27", "5:9"),            // 5.58 a
        ("45 to 18", "5:2"),            // 5.58 b
        ("4.8 to 11.2", "3:7"),         // 5.59 a
        ("2.7 to 0.54", "5:1"),         // 5.59 b
        ("1 1/4 to 2 3/8", "10:19"),    // 5.60
        ("249 to 39", "83:13"),         // 5.61
        ("1 to 12", "1:12"),            // 5.62, 1 inch to 1 foot
        ("525 to 9", "175:3"),          // 5.63, miles in hours
    ] {
        assert_eq!(ask(typed).simplified, printed, "{typed}");
    }
}

/// Same section, unit rates: examples 5.64 ($384 for 32 hours is $12 an hour) and 5.65 (455 miles
/// on 14 gallons is 32.5 miles per gallon).
#[test]
fn openstax_unit_rates() {
    assert_eq!(ask("384:32").n_to_one.unwrap().exact, "12:1");
    assert_eq!(ask("455:14").n_to_one.unwrap().exact, "32.5:1");
}

/// OpenStax Prealgebra 2e, section 6.5 "Solve Proportions and their Applications", examples 6.42
/// to 6.47 and 6.51 to 6.54.
/// https://openstax.org/books/prealgebra-2e/pages/6-5-solve-proportions-and-their-applications
#[test]
fn openstax_proportions() {
    for (typed, printed) in [
        ("x/63 = 4/7", "36"),           // 6.42
        ("144/a = 9/4", "64"),          // 6.43
        ("52/91 = -4/y", "-7"),         // 6.44
        ("5/25 = a/80", "16"),          // 6.45, ml per pound
        ("120/1 = c/3.5", "420"),       // 6.46, calories per serving
        ("1/12.54 = 325/p", "4075.5"),  // 6.47, pesos per dollar
        ("n/80 = 45/100", "36"),        // 6.51
        ("n/25 = 125/100", "31.25"),    // 6.52
        ("1.56/n = 6.5/100", "24"),     // 6.53
        ("9/72 = n/100", "12.5"),       // 6.54
    ] {
        assert_eq!(unknown(typed), printed, "{typed}");
        // The same proportion with the sides swapped has the unknown in another place.
        let (l, r) = typed.split_once(" = ").unwrap();
        assert_eq!(unknown(&format!("{r} = {l}")), printed, "{typed} swapped");
    }
}

/// Example 6.41: 4/9 = 12/28 is not a proportion (112 and 108), 17.5/37.5 = 7/15 is (262.5).
#[test]
fn openstax_is_it_a_proportion() {
    let no = ask("4/9 = 12/28");
    assert_eq!(no.equal, Some(false));
    assert!(no.steps[0].contains("= 112") && no.steps[0].contains("= 108"), "{:?}", no.steps);
    let yes = ask("17.5/37.5 = 7/15");
    assert_eq!(yes.equal, Some(true));
    assert_eq!(yes.steps[0].matches("= 262.5").count(), 2, "{:?}", yes.steps);
}

/// calculatorsoup.com: ratio-simplifier.php (5 : 3 1/8 = 8 : 5, 6:10, 8:36) and ratios.php
/// (1:2:3 with 7 as the second term is 3.5:7:10.5; 1:2.5:6.5 three times is 3:7.5:19.5).
#[test]
fn calculatorsoup_examples() {
    assert_eq!(ask("5 : 3 1/8").simplified, "8:5");
    assert_eq!(ask("6 : 10").simplified, "3:5");
    assert_eq!(ask("8 : 36").simplified, "2:9");
    assert_eq!(scaled("1:2:3", "7", 2.0).ratio, "3.5:7:10.5");
    assert_eq!(ask("1:2:3 = x:7:y").solved.unwrap(), "1:2:3 = 3.5:7:10.5");
    assert_eq!(scaled("1:2.5:6.5", "3", 1.0).ratio, "3:7.5:19.5");
}

/// omnicalculator.com/math/ratio: 3/8 = x/72 gives 27; 10 and 15 is 2:3.
#[test]
fn omni_examples() {
    assert_eq!(unknown("3/8 = x/72"), "27");
    assert_eq!(ask("10:15").simplified, "2:3");
}

/// thirdspacelearning.com/gcse-maths/ratio-and-proportion/dividing-ratios/
#[test]
fn third_space_learning_dividing_ratios() {
    assert_eq!(shares("1:4", "£120", None), ["24.00", "96.00"]);
    assert_eq!(shares("3:2:1", "30", None), ["15", "10", "5"]);
    assert_eq!(shares("3:2", "1600", None)[0], "960");
    assert_eq!(shares("1:2:3", "900", None)[1], "300");
    assert_eq!(shares("300:700:500", "6000", None), ["1200", "2800", "2000"]);
    assert_eq!(shares("3:2:5", "24", None), ["7.2", "4.8", "12"]);
    // Maxine and Niamh share in 3:5 and Niamh gets £45: £72 together.
    assert_eq!(scaled("3:5", "£45", 2.0).total.exact, "72");
}

/// The example of the backlog entry.
#[test]
fn split_120_in_2_to_3() {
    assert_eq!(shares("2:3", "120", None), ["48", "72"]);
}

// ---- exactness ----

#[test]
fn decimals_are_exact() {
    assert_eq!(ask("0.1:0.3").simplified, "1:3");
    assert_eq!(ask("1.5:2").simplified, "3:4");
    assert_eq!(ask("3/4:1/2").simplified, "3:2");
    assert_eq!(ask("4:6:8").simplified, "2:3:4");
    assert_eq!(ask("0.(3):1").simplified, "1:3");
    assert_eq!(ask("1e-3:1").simplified, "1:1000");
    assert_eq!(ask("0.1:0.2 = 0.3:x").unknowns[0].value.exact, "0.6");
    // 2^53 + 1 is lost in a 64-bit float.
    assert_eq!(ask("9007199254740993:1").simplified, "9007199254740993:1");
}

#[test]
fn percentages_and_unit_forms() {
    let s = ask("1920:1080");
    assert_eq!(s.simplified, "16:9");
    let percent: Vec<_> = s.terms.iter().map(|t| t.percent.clone().unwrap().decimal).collect();
    assert_eq!(percent, ["64", "36"]);
    assert_eq!(s.one_to_n.unwrap(), Number { exact: "1:0.5625".into(), decimal: "1:0.5625".into(), rounded: false });
    assert_eq!(s.n_to_one.unwrap(), Number { exact: "16/9:1".into(), decimal: "1.77777777778:1".into(), rounded: true });
    let s = ask("1:1:1");
    assert_eq!(s.terms[0].percent.clone().unwrap(), Number { exact: "100/3".into(), decimal: "33.3333".into(), rounded: true });
    assert_eq!(ask("4:6:8").one_to_n.unwrap().exact, "1:1.5:2");
}

// ---- money ----

/// Every split adds up to the amount, and no share is a whole unit away from its exact value.
#[test]
fn rounded_shares_add_up() {
    assert_eq!(shares("1:1:1", "100", Some(2.0)), ["33.34", "33.33", "33.33"]);
    assert_eq!(shares("1:1:1", "$100", None), ["33.34", "33.33", "33.33"]);
    assert_eq!(shares("1:1:1", "-100", Some(2.0)), ["-33.34", "-33.33", "-33.33"]);
    assert_eq!(shares("1:1:1", "¥100", None), ["34", "33", "33"]);
    // Rounding each share alone would give 0.02 for 0.01.
    assert_eq!(shares("1:1", "0.01", Some(2.0)), ["0.01", "0.00"]);
    // Largest remainder: 10 seats for 1:2:4 are 1.43, 2.86 and 5.71.
    assert_eq!(shares("1:2:4", "10", Some(0.0)), ["1", "3", "6"]);
    assert_eq!(shares("0:1:2", "0.10", Some(2.0)), ["0.00", "0.03", "0.07"]);
    for ratio in ["1:2:3", "1:1:1:1:1:1:1", "3:5:7:11", "0.1:0.25:1/3", "999:1:1", "0:1:6"] {
        for cents in [0i64, 1, 2, 5, 99, 100, 101, 9999, 10001, 12345] {
            for sign in ["", "-"] {
                let amount = format!("{sign}{}.{:02}", cents / 100, cents % 100);
                let s = split_of(ratio, &amount, Some(2.0)).unwrap().split.unwrap();
                let sum: i64 = s.shares.iter().map(|n| n.decimal.replace('.', "").parse::<i64>().unwrap()).sum();
                assert_eq!(sum, if sign.is_empty() { cents } else { -cents }, "{amount} in {ratio}");
                for share in &s.shares {
                    let exact: f64 = share.exact.split('/').map(|p| p.parse::<f64>().unwrap()).reduce(|a, b| a / b).unwrap();
                    assert!((exact - share.decimal.parse::<f64>().unwrap()).abs() < 0.01, "{share:?}");
                }
            }
        }
    }
}

#[test]
fn split_errors() {
    assert!(split_of("1:2", "10.005", Some(2.0)).unwrap_err().contains("not a whole number of units of 0.01"));
    assert!(split_of("1:2", "$10.005", None).unwrap_err().contains("not a whole number of units of 0.01"));
    for bad in [-1.0, 10.5, 11.0, f64::NAN, f64::INFINITY] {
        assert!(split_of("1:2", "10", Some(bad)).unwrap_err().contains("from 0 to 10"));
    }
    assert!(split_of("-1:2", "10", None).unwrap_err().contains("positive and negative"));
    assert!(split_of("1:2 = 3:x", "10", None).unwrap_err().contains("without “=”"));
    assert!(split_of("1:2", "120 kg", None).unwrap_err().contains("without a unit"));
    assert!(split_of("1:2", "100 + 20", None).unwrap_err().contains("not one number"));
    assert!(split_of("1:2", "12:30", None).unwrap_err().contains("not a number"));
    assert!(split_of("1:2", "10%", None).unwrap_err().contains("percent"));
    assert_eq!(shares("-1:-2", "9", None), ["3", "6"]);
    assert_eq!(shares("1:2", "-$9", None), ["-3.00", "-6.00"]);
    assert_eq!(shares("1:2", "9 €", None), ["3.00", "6.00"]);
    assert_eq!(shares("1:2", "$9", Some(0.0)), ["3", "6"]);
    assert_eq!(shares("1:2", "0", None), ["0", "0"]);
    // A blank field on the page is no amount.
    assert!(split_of("1:2", " ", None).unwrap().split.is_none());
}

#[test]
fn scale_errors() {
    let run = |ratio, to, term| solve(&Request { ratio, scale_to: Some(to), scale_term: term, ..Default::default() });
    assert!(run("1:2", "5", Some(3.0)).unwrap_err().contains("from 1 to 2"));
    assert!(run("1:2", "5", Some(1.5)).unwrap_err().contains("from 1 to 2"));
    assert!(run("0:2", "5", None).unwrap_err().contains("Term 1 is 0"));
    assert!(run("1:2", "0", None).unwrap_err().contains("every term 0"));
    assert_eq!(run("16:9", "1920", None).unwrap().scaled.unwrap().ratio, "1920:1080");
    assert_eq!(run("3:7", "1", None).unwrap().scaled.unwrap().ratio, "1:7/3");
}

// ---- zero and negative terms ----

#[test]
fn zero_terms() {
    let s = ask("0:5");
    assert_eq!(s.simplified, "0:1");
    assert!(s.one_to_n.is_none() && s.n_to_one.is_some());
    assert!(s.notes[0].contains("no form 1:n"));
    assert!(ask("5:0").n_to_one.is_none());
    for zeros in ["0:0", "0:0:0", "0.0 to 0", "0:0 = 3:x", "1:2 = 0:0"] {
        let e = error(zeros);
        assert!(e.contains("zeros") || e.contains("0 in only one") || e.contains("not enough"), "{zeros}: {e}");
    }
    assert_eq!(unknown("0:5 = x:3"), "0");
    assert_eq!(unknown("3:0 = 9:x"), "0");
    assert!(error("0:5 = 2:x").contains("No value of x"));
    assert!(error("5:3 = 0:x").contains("No value of x"));
    assert!(error("3:0 = x:0").contains("not enough information"));
    assert!(error("3/0").contains("write 3:0"));
    assert!(error("1/0:2").to_lowercase().contains("zero") || error("1/0:2").contains('0'));
}

#[test]
fn negative_terms() {
    let s = ask("-4:6");
    assert_eq!(s.simplified, "-2:3");
    assert!(s.terms[0].percent.is_none() && s.notes[0].contains("different signs"));
    assert_eq!(ask("-4:-6").simplified, "2:3");
    assert_eq!(ask("−4:6").simplified, "-2:3");
    assert_eq!(ask("-1:2 = 1:-2").equal, Some(true));
    assert_eq!(ask("-1:2 = 1:2").equal, Some(false));
    assert_eq!(ask("16x-9").simplified, "16:-9");
}

// ---- input that can be read in two ways ----

#[test]
fn ambiguous_input_is_refused() {
    for (typed, hint) in [
        ("1,500:2", "Write 1500 or 1.500"),        // thousands or decimal comma
        ("1:25 000", "Write “25000” for one number"), // 25000, or two terms without a sign
        ("1/2/3", "more than one “/”"),            // 1:2:3, (1/2):3 or 1:(2/3)
        ("1/2 / 3/4", "more than one “/”"),
        ("1 1/2", "1 1/2:1"),                      // one mixed number or 1 to 1/2
        ("1 in 4", "1:3 as parts"),                // part to whole or part to part
        ("3 out of 4", "1:3 as parts"),
        ("3-4", "no ratio sign"),                  // a range, 3 to 4, or 3 minus 4
        ("2x:3 = 4:5", "stands alone"),            // a coefficient
        ("x:4 = 9:x", "in two places"),            // a mean proportional has two solutions
        ("2:3x4", "mixes"),                        // 2:3:4 or 2:12
        ("1 3/2:4", "Write 13/2 if it is one number, or put “:”"),                      // 13/2 or 1 + 3/2
        ("300ml:0.5l", "same unit"),
        ("40%:60%", "Percent"),
        ("4, 6, 8", "Put “:” between terms"),
        ("16*9", "not a ratio sign"),              // a product or 16 to 9
    ] {
        let e = error(typed);
        assert!(e.contains(hint), "{typed}: {e}");
    }
}

#[test]
fn readings_are_named() {
    for (typed, read_as, note) in [
        ("3/4", "3 : 4", "“3/4” is 3 to 4. If you mean 3 out of 4 equal parts, the ratio of the parts is 3:1."),
        ("16x9", "16 : 9", "“x” between two numbers was read as the ratio sign: “16x9” is 16 to 9."),
        ("16 × 9", "16 : 9", "“16 × 9” is 16 to 9."),
        ("1.500:2", "1.500 : 2", "1.500 was read as a decimal, not as 1500."),
    ] {
        let s = ask(typed);
        assert_eq!(s.read_as, read_as);
        assert!(s.notes.iter().any(|n| n.contains(note)), "{typed}: {:?}", s.notes);
    }
    assert_eq!(ask("3 to 4").read_as, "3 : 4");
    assert_eq!(ask("3/4:1/2").read_as, "3/4 : 1/2");
    // x is a sign between numbers and an unknown alone.
    assert_eq!(unknown("16x9 = 1920 x x"), "1080");
    assert_eq!(unknown("16x9 = 1920 x h"), "1080");
}

#[test]
fn accepted_spellings() {
    for typed in ["3:4", "3 : 4", "3∶4", "3：4", "3 to 4", "3 TO 4", "3 is to 4", "3/4", "3⁄4", "3x4", "3 X 4", "3:4 = ?", "3:4 =", "\u{FEFF}3:4\u{200B}"] {
        assert_eq!(ask(typed).simplified, "3:4", "{typed}");
    }
    for typed in ["3:4 = 9:x", "3:4::9:x", "3 is to 4 as 9 is to x", "3:4∷9:?", "3/4 = 9:X", "3x4 = 9:n", "9:x = 3:4"] {
        assert_eq!(unknown(typed), "12", "{typed}");
    }
    assert_eq!(ask("½:¾").simplified, "2:3");
    assert_eq!(ask("1½ : ⁵⁄₈").simplified, "12:5");
    assert_eq!(ask("1,234,567:1").simplified, "1234567:1");
}

#[test]
fn proportion_errors() {
    for (typed, hint) in [
        ("", "Enter a ratio"),
        ("   ", "Enter a ratio"),
        ("5", "at least two"),
        ("x = 3:4", "Write x:1 = 3:4"),
        ("1½ 2:3", "is not one number"),
        ("3:", "missing"),
        (":3", "missing"),
        ("3:x", "no second ratio"),
        ("3:4 = 5", "at least two"),
        ("3:4 = 6:8 = 9:x", "more than one “=”"),
        ("1:2:3 = 4:x", "same number of terms"),
        ("3:x = y:12", "not enough information"),
        ("a:b = c:d", "not enough information"),
        ("1:2:3 = 2:5:x", "No value of x"),
        ("apples:pears", "not supported"),
        ("3:4 = 9:x 5", ""),
        ("= 3:4", "no ratio on one side"),
        ("(3:4)", "Parentheses"),
        ("$3:$4", "currency"),
        ("4:-", "minus sign"),
        ("1/-2:3", "minus sign in front"),
        ("é😀:\u{0301}", ""),
        ("0.333…:1", ""),
    ] {
        let e = error(typed);
        assert!(e.contains(hint), "{typed}: {e}");
    }
    let s = ask("1:2:3:4 = ?:4:?:8");
    let found: Vec<_> = s.unknowns.iter().map(|u| (u.term, u.value.exact.as_str())).collect();
    assert_eq!(found, [(1, "2"), (3, "6")]);
}

// ---- limits ----

#[test]
fn limits() {
    let nines = "9".repeat(MAX_NUMBER_DIGITS);
    assert!(solve(&Request { ratio: &format!("{nines}:1"), ..Default::default() }).is_ok());
    assert!(error(&format!("9{nines}:1")).contains("at most 40 digits"));
    assert!(error("1e40:1").contains("at most 40 digits"));
    assert!(error("1e9999999:1").contains("at most 40 digits"));
    assert!(error(&vec!["1"; 21].join(":")).contains("at most 20 terms"));
    assert_eq!(ask(&vec!["1"; 20].join(":")).terms.len(), 20);
    assert!(error(&"1".repeat(2001)).contains("2000 characters"));
    assert!(error(&"é".repeat(200_000)).contains("2000 characters"));
    assert!(split_of("1:2", &"1".repeat(2001), None).unwrap_err().contains("2000 characters"));
}

/// 20 fractions of 40 digits without common factors: the longest numbers the limits allow, also
/// for the fraction calculator, which writes the decimals and has limits of its own.
#[test]
fn longest_numbers_are_accepted() {
    let terms: Vec<String> = (0..20u128)
        .map(|i| format!("{}{:02}/{}{:02}", "9".repeat(38), 10 + 3 * i, "9".repeat(38), 11 + 4 * i))
        .collect();
    let amount = format!("{}/{}7", "9".repeat(40), "9".repeat(39));
    let ratio = terms.join(":");
    assert!(ratio.chars().count() <= MAX_CHARS);
    let s = solve(&Request { ratio: &ratio, split: Some(&amount), scale_to: Some(&amount), scale_term: Some(20.0), decimals: None }).unwrap();
    assert!(report(&s).len() < 300_000, "{}", report(&s).len());
}

#[test]
fn report_text() {
    let s = split_of("2:3", "$100.01", None).unwrap();
    assert_eq!(
        report(&s),
        "Split of 100.01\n  2: 40.00 (exact: 40.004)\n  3: 60.01 (exact: 60.006)\n\nLowest terms: 2:3\nAs 1:n: 1:1.5\nAs n:1: 2/3:1 ≈ 0.666666666667:1\nRead as: 2 : 3\n\nPart of the total\n  2: 40%\n  3: 60%\n\nSteps\n  1. The terms are whole numbers without a common factor, so the ratio is in lowest terms.\n  2. 2 + 3 = 5 parts, and one part is 100.01 ÷ 5 = 20.002\n  3. 2 × 20.002 = 40.004\n  4. 3 × 20.002 = 60.006\n\nNotes\n  “$” is money, so the shares are rounded to 0.01. Set decimals to change this.\n  Shares are rounded to 0.01 and still add up to 100.01. They are rounded down, then term 2 got 0.01 more: the largest remainders, first terms first if equal."
    );
    assert_eq!(
        report(&ask("3:4 = 9:x")),
        "x = 12\n\nRead as: 3 : 4 = 9 : x\nSolved: 3:4 = 9:12\nBoth ratios in lowest terms: 3:4\n\nSteps\n  1. Cross products: 3 × x = 4 × 9\n  2. x = 36 ÷ 3 = 12"
    );
}

