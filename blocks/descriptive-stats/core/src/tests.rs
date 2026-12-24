use super::*;

#[test]
fn basic() {
    let s = describe("2, 4, 4, 4, 5, 5, 7, 9").unwrap();
    assert_eq!(s.count, 8);
    assert_eq!(s.sum, 40.0);
    assert_eq!(s.mean, 5.0);
    assert_eq!(s.mode, vec![4.0]);
    assert_eq!(s.min, 2.0);
    assert_eq!(s.max, 9.0);
    // population variance of this classic set is 4, std dev 2.
    assert_eq!(s.variance_population, 4.0);
    assert_eq!(s.std_dev_population, 2.0);
    // sample variance = 32/7 ≈ 4.571429
    assert_eq!(s.variance_sample, Some(4.571429));
}

#[test]
fn median_even_and_odd() {
    assert_eq!(describe("1 2 3 4").unwrap().median, 2.5);
    assert_eq!(describe("1 2 3").unwrap().median, 2.0);
}

#[test]
fn quartiles_linear() {
    // [1,2,3,4,5]: Q1=2, median=3, Q3=4 (numpy linear).
    let s = describe("1 2 3 4 5").unwrap();
    assert_eq!(s.q1, 2.0);
    assert_eq!(s.median, 3.0);
    assert_eq!(s.q3, 4.0);
    assert_eq!(s.iqr, 2.0);
}

#[test]
fn no_mode_when_unique() {
    assert!(describe("1 2 3 4").unwrap().mode.is_empty());
}

#[test]
fn multimodal() {
    let m = describe("1 1 2 2 3").unwrap().mode;
    assert_eq!(m, vec![1.0, 2.0]);
}

#[test]
fn single_value_no_sample_variance() {
    let s = describe("42").unwrap();
    assert_eq!(s.count, 1);
    assert_eq!(s.mean, 42.0);
    assert!(s.variance_sample.is_none());
}

#[test]
fn errors() {
    assert!(describe("").is_err());
    assert!(describe("1 2 abc").is_err());
}

// Expected values below come from Python's exact fractions.Fraction with
// statistics.pvariance / variance / quantiles(method="inclusive"), unless noted.

fn fails(text: &str, needle: &str) {
    let e = describe(text).unwrap_err();
    assert!(e.contains(needle), "{text:?} gave {e:?}, expected {needle:?}");
}

fn count(text: &str) -> usize {
    describe(text).unwrap_or_else(|e| panic!("{text:?}: {e}")).count
}

#[test]
fn commas_that_may_belong_to_a_number_are_rejected() {
    for text in [
        // thousands separators
        "45,000, 52,000, 61,500",
        "1,000 2,000",
        "1,234 5,678",
        "1,234.50\n2,345.75",
        "-1,250; 3,400",
        "950, 1,200, 875",
        "45,000",
        "45,000,52,000,61,500",
        "1,000,000",
        // Indian grouping
        "1,00,000 2,50,000",
        "1,25,500 2,10,750",
        "1,00,000",
        // decimal commas
        "1,5 2,5 3,5",
        "0,5; 0,7",
        "1.234,56 2.345,67",
        "1,5e3 2,5e3",
        // spaces as thousands separators
        "45 000 52 000",
        "1\u{a0}234 5\u{a0}678",
        "1\u{202f}234,5",
    ] {
        fails(text, "could be one number or several");
    }
    // The three salaries, written plainly.
    let s = describe("45000, 52000, 61500").unwrap();
    assert_eq!((s.count, s.mean, s.median), (3, 52833.333333, 52000.0));
}

#[test]
fn lists_with_commas_still_work() {
    assert_eq!(count("1,2,3,4,5"), 5);
    assert_eq!(count("3, 1, 2,"), 3);
    assert_eq!(count("120,135,128"), 3);
    assert_eq!(count("1.5,2.5,3.5"), 3);
    assert_eq!(count("1,2,3\n4,5,6"), 6);
    assert_eq!(count("100, 200\n300, 400"), 4);
    assert_eq!(count("1;2\t3\r\n4"), 4);
    assert_eq!(count("0,1"), 2);
    // zero-padded lists
    assert_eq!(count("001,002,003,000"), 4);
    assert_eq!(count("120 095 110 088"), 4);
    assert_eq!(count("08,09,10,05"), 4);
    assert_eq!(count("12\u{a0}15\u{a0}18"), 3);
}

#[test]
fn small_values_keep_significant_digits() {
    let s = describe("0.0012 0.0015 0.0011").unwrap();
    assert_eq!(s.variance_population, 2.88889e-8);
    assert_eq!(s.variance_sample, Some(4.33333e-8));
    assert_eq!(s.std_dev_sample, Some(0.000208167));

    let s = describe("0.012 0.015 0.011 0.013").unwrap();
    assert_eq!(s.variance_population, 2.1875e-6);
    assert_eq!(s.variance_sample, Some(2.91667e-6));

    let s = describe("0.000001 0.000002 0.000004").unwrap();
    assert_eq!((s.mean, s.q1), (2.33333e-6, 1.5e-6));
    assert_eq!(s.variance_population, 1.55556e-12);

    let s = describe("0.0000001 0.0000002 0.0000004").unwrap();
    assert_eq!((s.min, s.max, s.mean), (1e-7, 4e-7, 2.33333e-7));
}

#[test]
fn close_values_stay_distinct() {
    let s = describe("1.0000001 1.0000002 1.0000004").unwrap();
    assert_eq!((s.min, s.max, s.range), (1.0000001, 1.0000004, 3e-7));
    assert_eq!((s.median, s.q1, s.q3), (1.0000002, 1.00000015, 1.0000003));
}

#[test]
fn everyday_results_keep_six_decimals() {
    let s = describe("1 2 2").unwrap();
    assert_eq!((s.mean, s.variance_population), (1.666667, 0.222222));
    assert_eq!(s.std_dev_sample, Some(0.57735));
}

/// NIST StRD NumAcc4: certified mean 10000000.2, sample standard deviation 0.1.
#[test]
fn nist_numacc4() {
    let text = format!("10000000.2{}", " 10000000.1 10000000.3".repeat(500));
    let s = describe(&text).unwrap();
    assert_eq!((s.count, s.mean, s.std_dev_sample), (1001, 10000000.2, Some(0.1)));
}

#[test]
fn results_out_of_range_are_errors() {
    fails("1e308 1e308", "sum is too large");
    fails("1e155 2e155 3e155", "variance is too large");
    fails("1e-200 2e-200", "variance is too close to zero");
    fails("1e-400 1", "too close to zero");
    fails("1e400 1", "not a finite number");
    fails("inf 1", "not a finite number");
    // One value this large has finite results.
    let s = describe("1e308").unwrap();
    assert_eq!((s.min, s.max, s.sum, s.variance_population), (1e308, 1e308, 1e308, 0.0));
}

#[test]
fn no_floating_point_artefacts() {
    let s = describe("-0.0000001 -0.0000002").unwrap();
    assert_eq!((s.min, s.max, s.sum), (-2e-7, -1e-7, -3e-7));
    let s = describe("-0 -0").unwrap();
    for v in [s.sum, s.mean, s.median, s.mode[0], s.min, s.max, s.range, s.iqr] {
        assert!(v == 0.0 && v.is_sign_positive());
    }
    assert_eq!(describe("1000000000.1 1000000000.2 1000000000.3").unwrap().sum, 3000000000.6);
    assert_eq!(describe("0.1 0.2 -0.3").unwrap().sum, 0.0);
    let s = describe("1e100 2e100 3e100").unwrap();
    assert_eq!((s.sum, s.range, s.variance_population), (6e100, 2e100, 6.666666666666667e199));
    assert_eq!(describe("9007199254740992 2").unwrap().sum, 9007199254740994.0);
}

#[test]
fn errors_say_what_to_do() {
    for text in ["$5 $10", "50%", "[1, 2, 3]", "\u{2212}5", "1|2|3", "$45,000 $52,000"] {
        fails(text, "Use plain numbers like 5, -3.2 or 1234.5");
    }
    fails("$5 $10", "'$5' is not a number");
    fails(" ,; ", "semicolons");
    assert!(describe(&"A".repeat(200_000)).unwrap_err().len() < 400);
}

#[test]
fn page_text() {
    let one = summary("5").unwrap();
    assert!(one.contains("variance (sample): n/a\nstd dev (sample): n/a"));
    assert!(one.contains("mode: none (all unique)"));
    let small = summary("0.0012 0.0015 0.0011").unwrap();
    assert!(small.contains("variance (pop): 2.88889e-8\n"), "{small}");
    assert!(summary("100000000000000000000").unwrap().contains("max: 100000000000000000000\n"));
}
