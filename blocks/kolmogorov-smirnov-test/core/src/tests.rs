//! Expected values come from SciPy 1.18.1, R 4.6.0 (ks.test; lillie.test of nortest) and
//! a published table, as noted at each test. They were not calculated with this code.

use super::*;

const A: &str = "12.1, 9.8, 14.3, 11.0, 10.4, 13.7, 8.9, 12.6";
const B: &str = "15.2, 13.1, 16.8, 14.9, 12.9, 17.4, 15.5, 11.7, 16.1, 14.0";
/// R's data set PlantGrowth (Dobson 1983): the groups ctrl, trt1 and trt2.
const CTRL: &str = "4.17 5.58 5.18 6.11 4.5 4.61 5.17 4.53 5.33 5.14";
const TRT1: &str = "4.81 4.17 4.41 3.59 5.87 3.83 6.03 4.89 4.32 4.69";
const TRT2: &str = "6.31 5.12 5.54 5.5 5.37 5.29 4.92 6.15 5.8 5.26";

fn close(got: f64, expected: f64, tolerance: f64) {
    assert!((got - expected).abs() <= tolerance * expected.abs(), "got {got}, expected {expected}");
}

fn two<'a>(data: &'a str, data2: &'a str) -> Input<'a> {
    Input { data, data2, compare_to: "sample", ..Default::default() }
}

fn normal<'a>(data: &'a str, mean: &'a str, sd: &'a str) -> Input<'a> {
    Input { data, compare_to: "normal", mean, sd, ..Default::default() }
}

#[track_caller]
fn check(input: Input, d: f64, p: f64, x: f64) -> Outcome {
    let r = test(&input).unwrap();
    close(r.d, d, 1e-11);
    close(r.p_value, p, 1e-10);
    assert_eq!(r.d_location.as_ref().unwrap().x, x);
    r
}

#[track_caller]
fn refuse(input: Input, part: &str) {
    let error = test(&input).unwrap_err();
    assert!(error.contains(part), "{error}");
}

#[track_caller]
fn note(r: &Outcome, part: &str) {
    assert!(r.notes.iter().any(|n| n.contains(part)), "{:?}", r.notes);
}

// scipy.stats.ks_2samp(A, B, alternative=..., method=...)
#[test]
fn two_samples_as_scipy() {
    let r = check(two(A, B), 0.65, 0.030257324374971434, 12.6);
    assert!(r.significant && r.method == "exact" && r.p_value_with_ties.is_none());
    let r = check(Input { alternative: "data_smaller", ..two(A, B) }, 0.65, 0.015128662187485717, 12.6);
    assert!(r.text.contains("sample 1 seems to have smaller values") && r.alternative.contains("\"greater\""));
    let r = test(&Input { alternative: "data_larger", ..two(A, B) }).unwrap();
    assert!(r.d == 0.0 && r.p_value == 1.0 && r.d_location.is_none() && r.alternative.contains("\"less\""));
    let r = check(Input { method: "asymptotic", ..two(A, B) }, 0.65, 0.035212499999999994, 12.6);
    // R: ks.test(A, B, exact = FALSE) gives 0.0467743095798368.
    assert!(r.method == "asymptotic" && r.method_detail.contains("p = 0.04677"));
    let r = check(Input { method: "asymptotic", alternative: "data_smaller", ..two(A, B) }, 0.65, 0.01250681627269259, 12.6);
    // R: 0.0233874539693846.
    assert!(r.method_detail.contains("p = 0.02339"));
    check(two(CTRL, TRT2), 0.5, 0.16782134274394334, 5.18);
    // The direction turns around with the samples.
    check(Input { alternative: "data_larger", ..two(TRT2, CTRL) }, 0.5, 0.08391608391608392, 5.18);
}

// scipy.stats.kstest(A, norm(10, 2).cdf) and so on; the last one is R, which has a real limit.
#[test]
fn one_sample_normal_as_scipy() {
    let r = check(normal(A, "10", "2"), 0.353140943624104, 0.21316565560767686, 12.1);
    let l = r.d_location.as_ref().unwrap();
    assert!(l.just_below && l.data_cdf == 0.5);
    check(Input { alternative: "data_larger", ..normal(A, "10", "2") }, 0.353140943624104, 0.1066308308102596, 12.1);
    check(Input { alternative: "data_smaller", ..normal(A, "10", "2") }, 0.015777607391090465, 0.9823951800581626, 14.3);
    check(Input { method: "asymptotic", ..normal(A, "10", "2") }, 0.353140943624104, 0.27125228249166006, 12.1);
    let r = test(&Input { method: "asymptotic", alternative: "data_larger", ..normal(A, "10", "2") }).unwrap();
    close(r.p_value, 0.1359679045546, 1e-10);
}

// scipy.stats.kstest(E, expon(0, scale).cdf) and kstest(U, 'uniform')
#[test]
fn exponential_and_uniform_as_scipy() {
    let data = "0.3, 1.9, 0.8, 4.2, 2.7, 0.1, 1.2, 6.5, 3.3, 0.6";
    let exponential = |rate, mean| Input { data, compare_to: "exponential", rate, mean, ..Default::default() };
    check(exponential("0.5", ""), 0.14075973935410857, 0.9730699555063862, 2.7);
    check(exponential("", "2"), 0.14075973935410857, 0.9730699555063862, 2.7);
    // rate 2 is scale 0.5, and D is above 0.5.
    check(exponential("2", ""), 0.5092820467105875, 0.0062640347803626295, 1.2);
    let data = ".05 .11 .2 .22 .31 .37 .58 .6 .64 .99";
    check(Input { data, compare_to: "uniform", min: "0", max: "1", ..Default::default() }, 0.26, 0.43512842285808273, 0.64);
}

// R: ks.test(T, U, exact = TRUE) has 0.0590520590520591; SciPy, which ignores ties, 0.087024...
#[test]
fn ties() {
    let (t, u) = ("1 2 2 3 3 3 4 5", "3 4 4 5 5 5 5");
    let r = check(two(t, u), 0.6071428571428572, 0.08702408702408701, 3.0);
    close(r.p_value_with_ties.unwrap(), 0.0590520590520591, 1e-10);
    note(&r, "4 values occur more than once");
    let r = test(&Input { alternative: "data_smaller", ..two(t, u) }).unwrap();
    close(r.p_value_with_ties.unwrap(), 0.034965034965035, 1e-10);
    note(&test(&normal("1 2 2 3", "0", "1")).unwrap(), "1 value occurs more than once in the data");
    // All the same: nothing is left to compare.
    let r = test(&two("5 5 5", "5 5")).unwrap();
    assert_eq!((r.d, r.p_value, r.p_value_with_ties), (0.0, 1.0, Some(1.0)));
}

// R: nortest::lillie.test(A) and nortest::lillie.test(PlantGrowth$weight); the last
// one uses the formula for more than 100 values.
#[test]
fn lilliefors_as_r() {
    let estimate = |data| Input { data, compare_to: "estimated_normal", ..Default::default() };
    let r = test(&estimate(A)).unwrap();
    close(r.d, 0.123895137898491, 1e-11);
    close(r.p_value, 0.973676155656521, 1e-10);
    assert!(r.test == "lilliefors" && r.method == "approximate");
    // SciPy's kstest with these parameters: 0.9979163137683589.
    note(&r, "would give p = 0.9979, which is too large");
    let all = [CTRL, TRT1, TRT2].join("\n");
    let r = test(&estimate(&all)).unwrap();
    close(r.d, 0.0933872517135392, 1e-11);
    close(r.p_value, 0.724195511023311, 1e-10);
    // R: lillie.test(rep(E, 15) + (1:150) / 1000)
    let e = [0.3, 1.9, 0.8, 4.2, 2.7, 0.1, 1.2, 6.5, 3.3, 0.6];
    let many: Vec<String> = (0..150).map(|i| (e[i % 10] + (i + 1) as f64 / 1000.0).to_string()).collect();
    let r = test(&estimate(&many.join("\n"))).unwrap();
    close(r.d, 0.176022582866658, 1e-10);
    close(r.p_value, 2.50259289297272e-12, 1e-8);
}

/// Critical values of D for p = 0.05, two-sided, from a published table (Miller 1956, as
/// reprinted at luk.staff.ugm.ac.id/stat/ks/app3.pdf).
#[test]
fn published_critical_values() {
    for (n, d) in [(5, 0.56328), (10, 0.40925), (20, 0.29408), (35, 0.22425)] {
        let p = dist::two_sided(n, d);
        assert!((p - 0.05).abs() < 1e-5, "n = {n}: {p}");
    }
}

// scipy.stats.kstwo.sf(d, n) and ksone.sf(d, n). For large n SciPy uses an approximation that is
// good to about 6 digits.
#[test]
fn distribution_of_d_for_large_samples() {
    for (n, d, both, one) in [
        (1000, 0.03, 0.3226902143914636, 0.16203171395455085),
        (1000, 0.05, 0.013012074781090332, 0.006506037390545166),
        (10000, 0.0135, 0.05177037642783333, 0.025885636416786196),
        (10000, 0.005, 0.9628778025204304, 0.6045173047556346),
    ] {
        close(dist::two_sided(n, d), both, 2e-6);
        close(dist::one_sided(n, d), one, 1e-9);
    }
}

// By hand: 1 of the C(6, 3) = 20 orders has all of sample 1 first. SciPy: 0.05 and 0.1.
#[test]
fn smallest_p_value_at_alpha() {
    let r = test(&Input { alternative: "data_smaller", ..two("1 2 3", "4 5 6") }).unwrap();
    assert!(r.p_value == 0.05 && r.significant);
    let r = test(&two("1 2 3", "4 5 6")).unwrap();
    assert!(r.p_value == 0.1 && !r.significant);
    note(&r, "the smallest possible p-value without ties is 0.1, so the result can never be significant");
    assert!(test(&Input { alpha: "0.1", ..two("1 2 3", "4 5 6") }).unwrap().significant);
}

#[test]
fn input_with_two_readings() {
    let n = |data: &str, comma: &str| test(&Input { comma, ..two(data, "1 2 3") }).map(|r| (r.data.n, r.data.max));
    let error = |data: &str| n(data, "auto").unwrap_err();
    // 1. 1,500 is 1500, 1.5 or 1 and 500.
    let e = error("1,500\n2,300\n1,800");
    assert!(e.contains("1 and 500 (set comma to separator) or 1500 (set comma to thousands) or 1.500 (set comma to decimal)"), "{e}");
    assert!(error("1,500").contains("could mean") && error("900, 1,500, 2,100").contains("could mean"));
    assert_eq!(n("1,500\n2,300\n1,800", "thousands"), Ok((3, 2300.0)));
    // 2. Decimal commas.
    assert!(error("2,5 3,1 4,75").contains("2.5 (set comma to decimal)"));
    assert_eq!(n("2,5; 3,1; 4,75", "decimal"), Ok((3, 4.75)));
    assert!(error("1.234,5 2").contains("1.234 and 5 (set comma to separator) or 1234.5 (set comma to decimal)"));
    assert_eq!(n("1.234,5 2", "decimal"), Ok((2, 1234.5)));
    assert!(error("1,234.5 999").contains("1 and 234.5 (set comma to separator) or 1234.5 (set comma to thousands)"));
    // 3. A list with only commas is a list, with a note if it looks like thousands.
    assert_eq!(n("1,2,3", "auto"), Ok((3, 3.0)));
    note(&test(&two("100,200,300", "1 2")).unwrap(), "commas were read as separators between numbers, so 100,200,300 is 100 and 200 and 300");
    note(&test(&two("1,2,3\n4,500", "1 2")).unwrap(), "so 4,500 is 4 and 500");
    assert_eq!(n("1.5,2.5\n3.5,4.5", "auto"), Ok((4, 4.5)));
    // A typing mistake must not decide.
    assert!(error("1,5 2,75 3.14").contains("could mean"));
    // 4. Points that could separate the thousands.
    note(&test(&two("1.500 2.300", "1 2")).unwrap(), "1.500 is 1.5. If it separates the thousands, set comma to decimal");
    assert_eq!(n("1.500 2.300", "decimal"), Ok((2, 2300.0)));
    assert!(error("1.234.567 3").contains("set comma to decimal"));
    // 5. Spaces as thousands separators.
    note(&test(&two("12 500\n13 200", "1 2")).unwrap(), "\"12 500\" was read as 2 numbers");
    assert_eq!(n("12\u{202f}500 13'200", "auto"), Ok((2, 13200.0)));
    assert!(error("12\u{a0}500 13\u{a0}200").contains("non-breaking space"));
    // 6. Two columns in one field.
    note(&test(&two("1\t2\n3\t4", "1 2")).unwrap(), "every line has 2 numbers");
    refuse(two("1\t2\n3\t4", ""), "second column");
    // 7. greater can be about the values or about the curves.
    refuse(Input { alternative: "greater", ..two(A, B) }, "not clear");
    // 8. 12% is 12 or 0.12; 5-7 is a range.
    assert!(error("12% 15%").contains("12 or as 0.12") && error("5-7 8").contains("not a number"));
    // 9. Rate and mean of an exponential distribution.
    refuse(Input { data: "1 2 3", compare_to: "exponential", rate: "2", mean: "2", ..Default::default() }, "not both");
    // 10. A missing value.
    assert!(error("1, , 3").contains("empty value") && error("1 NA 3").contains("missing") && error("NA\n2\n3").contains("missing"));
    // 11. 1,5 as a parameter.
    refuse(normal(A, "1,5", "2"), "decimal point");
}

#[test]
fn parameters_from_the_same_data() {
    // Mean 11.6, sd 1.900375902664673 (NumPy).
    let r = test(&normal(A, "11.6", "1.9")).unwrap();
    note(&r, "Mean and sd are the same as in this data");
    note(&r, "set compare_to to estimated_normal (Lilliefors test): p = 0.9737");
    note(&test(&normal(A, "10", "2")).unwrap(), "only right if you knew mean and sd without this data");
    let uniform = Input { data: "1 2 5", compare_to: "uniform", min: "1", max: "9", ..Default::default() };
    note(&test(&uniform).unwrap(), "Min or max is the same");
    note(&test(&Input { data: "1 2 6", compare_to: "exponential", mean: "3", ..Default::default() }).unwrap(), "The rate or mean is the same");
    refuse(normal(A, "", ""), "set compare_to to estimated_normal");
    refuse(normal(A, "0", ""), "both mean and sd");
    refuse(Input { compare_to: "estimated_normal", ..normal(A, "1", "") }, "Leave both empty");
    refuse(Input { compare_to: "estimated_normal", ..normal("1 2 3 4", "", "") }, "at least 5");
    refuse(Input { compare_to: "estimated_normal", ..normal("2 2 2 2 2", "", "") }, "All numbers are the same");
    refuse(Input { compare_to: "estimated_normal", alternative: "data_smaller", ..normal(A, "", "") }, "only the two-sided");
    refuse(Input { compare_to: "", ..two(A, B) }, "compare_to is missing");
}

#[test]
fn mistakes() {
    refuse(two("", "1 2"), "data is empty");
    refuse(two(" ,", "1 2"), "empty value");
    refuse(two("1", "1 2"), "only one number");
    refuse(two("1 2", "3"), "Sample 2 has only one number");
    refuse(two("1 2 x 😀", "3 4"), "\"x\" is not a number");
    refuse(two("1 2 ４", "3 4"), "is not a number");
    refuse(two("1e400 2", "3 4"), "out of range");
    refuse(two("1e-200 2", "3 4"), "out of range");
    refuse(normal(A, "0", "0"), "sd must be greater than 0");
    refuse(normal(A, "0", "-1"), "sd must be greater than 0");
    refuse(Input { compare_to: "uniform", min: "2", max: "2", ..two(A, "") }, "min must be smaller");
    refuse(Input { compare_to: "uniform", min: "2", ..two(A, "") }, "both min and max");
    refuse(Input { compare_to: "exponential", rate: "-2", ..two(A, "") }, "greater than 0");
    refuse(Input { compare_to: "exponential", ..two(A, "") }, "mean = 1 / rate");
    for alpha in ["0", "5", "0.00001", "x"] {
        refuse(Input { alpha, ..two(A, B) }, "alpha");
    }
    note(&test(&Input { mean: "3", ..two(A, B) }).unwrap(), "Not used for this test: mean.");
    note(&test(&Input { compare_to: "exponential", rate: "1", ..two("-1 0 2", "4") }).unwrap(), "1 value is impossible");
}

#[test]
fn accepted_forms() {
    let values = |text: &str| parse::list("x", text, Comma::Auto).unwrap().values;
    assert_eq!(values("[1, 2.5, -3]"), [1.0, 2.5, -3.0]);
    assert_eq!(values("c(1, 2, 3)"), [1.0, 2.0, 3.0]);
    assert_eq!(values("−5; –6;+.5 ;\n7.,1e3,\r\n\"8\" '9'"), [-5.0, -6.0, 0.5, 7.0, 1000.0, 8.0, 9.0]);
    assert_eq!(values("Größe\n-0\n2"), [0.0, 2.0]);
    assert_eq!(values("1\r2\r3"), [1.0, 2.0, 3.0]);
}

#[test]
fn limits() {
    let list = |n: usize| (0..n).map(|i| i.to_string()).collect::<Vec<_>>().join(" ");
    let (most, more) = (list(MAX_VALUES), list(MAX_VALUES + 1));
    assert_eq!(test(&two(&most, "1 2")).unwrap().data.n, MAX_VALUES);
    refuse(two(&more, "1 2"), "more than 10000 numbers");
    refuse(two("1 2", &"1 ".repeat(MAX_CHARS)), "at most 200000 characters");
}

#[test]
fn numbers_for_people() {
    for (x, text) in [(0.1 + 0.2, "0.3"), (1234567.0, "1234570"), (0.00001234, "1.234e-5"), (-2.5, "-2.5"), (0.0, "0"), (9.9999999, "10"), (1e20, "1e20")] {
        assert_eq!(show(x, 6), text);
    }
    let report = test(&two(CTRL, TRT2)).unwrap().report();
    assert!(report.contains("First reached at x = 5.18: 70% of sample 1 and 20% of sample 2 are at or below it."), "{report}");
}
