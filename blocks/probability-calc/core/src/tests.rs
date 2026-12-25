use crate::reference::R;
use crate::{calculate, Input, Report};

/// distribution, then "name=value" fields separated by spaces.
fn input<'a>(distribution: &'a str, fields: &'a str) -> Input<'a> {
    let mut i = Input { distribution, ..Input::default() };
    for part in fields.split(' ').filter(|p| !p.is_empty()) {
        let (name, value) = part.split_once('=').unwrap();
        *match name {
            "find" => &mut i.find,
            "x" => &mut i.x,
            "x2" => &mut i.x2,
            "probability" => &mut i.probability,
            "mean" => &mut i.mean,
            "sd" => &mut i.sd,
            "n" => &mut i.n,
            "p" => &mut i.p,
            "df" => &mut i.df,
            "df2" => &mut i.df2,
            _ => panic!("{name}"),
        } = value;
    }
    i
}

fn ok(distribution: &str, fields: &str) -> Report {
    calculate(&input(distribution, fields)).unwrap_or_else(|e| panic!("{distribution} {fields}: {e}"))
}

fn value(distribution: &str, fields: &str) -> f64 {
    ok(distribution, fields).value.unwrap()
}

fn prob(distribution: &str, fields: &str, key: &str) -> f64 {
    ok(distribution, fields).lines.iter().find(|l| l.key == key).unwrap().prob
}

fn error(distribution: &str, fields: &str) -> String {
    calculate(&input(distribution, fields)).map(|r| r.answer).unwrap_err()
}

/// Relative comparison; results are rounded to 12 digits.
#[track_caller]
fn close(got: f64, want: f64, tolerance: f64) {
    assert!((got - want).abs() <= tolerance * want.abs(), "{got:e}, expected {want:e}");
}

// ---- Known answers ----

/// R 4.6.0, see reference.rs.
#[test]
fn matches_r() {
    for (want, distribution, find, [x, mean, sd, n, p, df, df2]) in R {
        let i = Input { distribution, find, x, mean, sd, n, p, df, df2, ..Input::default() };
        let got = calculate(&i).unwrap().value.unwrap();
        assert!((got - want).abs() <= 1e-10 * want.abs(), "{i:?}: {got:e}, R has {want:e}");
    }
}

/// NIST/SEMATECH e-Handbook 1.3.6.7.2, critical values of Student's t.
#[test]
fn nist_t_table() {
    for (df, row) in [("5", [1.476, 2.015, 2.571, 3.365, 4.032, 5.893]), ("10", [1.372, 1.812, 2.228, 2.764, 3.169, 4.144]), ("30", [1.310, 1.697, 2.042, 2.457, 2.750, 3.385])] {
        for (p, want) in ["0.90", "0.95", "0.975", "0.99", "0.995", "0.999"].iter().zip(row) {
            let got = value("t", &format!("find=quantile probability={p} df={df}"));
            assert!((got - want).abs() < 0.0005001, "df {df}, {p}: {got}");
        }
    }
}

/// NIST/SEMATECH e-Handbook 1.3.6.7.4, upper-tail critical values of chi-square.
#[test]
fn nist_chi_square_table() {
    for (df, row) in [
        ("1", [2.706, 3.841, 5.024, 6.635, 10.828]),
        ("3", [6.251, 7.815, 9.348, 11.345, 16.266]),
        ("10", [15.987, 18.307, 20.483, 23.209, 29.588]),
        ("100", [118.498, 124.342, 129.561, 135.807, 149.449]),
    ] {
        for (p, want) in ["10%", "5%", "2.5%", "1%", "0.1%"].iter().zip(row) {
            let got = value("chi-square", &format!("find=upper-quantile probability={p} df={df}"));
            assert!((got - want).abs() < 0.0005001, "df {df}, {p}: {got}");
        }
    }
}

/// NIST/SEMATECH e-Handbook 1.3.6.7.3, F at the 5% level.
#[test]
fn nist_f_table() {
    for (df, df2, want) in [("3", "16", 3.239), ("10", "15", 2.544), ("1", "1", 161.448)] {
        let got = value("f", &format!("find=upper-quantile probability=0.05 df={df} df2={df2}"));
        assert!((got - want).abs() < 0.0005001, "{df}, {df2}: {got}");
    }
}

/// Exact sums with Python 3.13 fractions.Fraction (binomial) and 80-digit
/// decimal (Poisson).
#[test]
fn exact_sums() {
    close(value("binomial", "x=14 x2=17 n=72 p=0.22"), 0.43106705875383206, 1e-11);
    close(value("binomial", "x=300 n=1000 p=1/3"), 0.01327817014617033, 1e-11);
    close(value("binomial", "find=at-least x=5 n=500 p=0.001"), 0.00016936368077571278, 1e-11);
    close(value("binomial", "x=2 n=10 p=1/6"), 0.7752267978712595, 1e-11);
    // A normal approximation gives 3.17e-5 here, and 0.5 below.
    close(value("binomial", "find=at-least x=5200 n=10000 p=0.5"), 3.296757799336221e-05, 1e-11);
    close(value("binomial", "find=more-than x=5000 n=10000 p=0.5"), 0.4960106769303089, 1e-11);
    close(value("poisson", "x=2 mean=4"), 0.23810330555354434, 1e-11);
    close(value("poisson", "find=at-least x=30 mean=4"), 9.134135636972061e-17, 1e-11);
    close(value("poisson", "x=150 mean=200"), 0.00013135703016944037, 1e-11);
}

/// Stat Trek's published examples: F(24, 12) at 2.51 is 0.95032, and the F with
/// 75% below it for (10, 15) is 1.44907.
#[test]
fn published_f_examples() {
    assert!((value("f", "x=2.51 df=24 df2=12") - 0.95032).abs() < 5.1e-6);
    assert!((value("f", "find=quantile probability=0.75 df=10 df2=15") - 1.44907).abs() < 5.1e-6);
}

/// R 4.6.0: qnorm(0.975), qnorm(0.95), qf(0.95, 3, 16), qchisq(0.95, 3),
/// qbinom(0.95, 20, 0.5), qpois(0.95, 4).
#[test]
fn quantiles_match_r() {
    close(value("normal", "find=quantile probability=0.975"), 1.9599639845400536, 1e-11);
    close(value("normal", "find=quantile probability=0.95 mean=100 sd=15"), 100.0 + 15.0 * 1.6448536269514715, 1e-11);
    close(value("f", "find=upper-quantile probability=0.05 df=3 df2=16"), 3.238871517453584, 1e-10);
    close(value("chi-square", "find=quantile probability=0.95 df=3"), 7.8147279032511792, 1e-11);
    assert_eq!(value("binomial", "find=quantile probability=0.95 n=20 p=0.5"), 14.0);
    assert_eq!(value("poisson", "find=quantile probability=0.95 mean=4"), 8.0);
}

/// Closed forms: chi-square with df 2 is exponential, P(X > x) = e^(-x/2); t with
/// df 1 is Cauchy, P(X > 1) = 1/4; F(2, 2) has P(X <= x) = x / (1 + x).
#[test]
fn closed_forms() {
    close(value("chi-square", "find=more-than x=1000 df=2"), (-500f64).exp(), 1e-11);
    close(value("chi-square", "find=quantile probability=0.5 df=2"), 2.0 * 2f64.ln(), 1e-11);
    close(value("t", "find=at-least x=1 df=1"), 0.25, 1e-11);
    close(value("f", "x=3 df=2 df2=2"), 0.75, 1e-11);
    close(value("f", "find=density x=0 df=2 df2=7"), 1.0, 0.0);
    // 1 - p is taken from the digits: (1e-12)^3, where 1.0 - 0.999999999999 is off by 9e-5.
    close(value("binomial", "find=exactly x=0 n=3 p=0.999999999999"), 1e-36, 1e-11);
    close(value("binomial", "find=exactly x=0 n=3 p=99.9999999999%"), 1e-36, 1e-11);
    close(value("binomial", "find=exactly x=2 n=2 p=1e-9"), 1e-18, 1e-11);
}

/// R gives 1 for the first and 5 for the second, from rounding; exactly,
/// P(X = 0) = 0.1^10 = 1e-10 and P(X > 4) = 0.01^5 = 1e-10.
#[test]
fn quantile_at_an_exact_step() {
    assert_eq!(value("binomial", "find=quantile probability=1e-10 n=10 p=0.9"), 0.0);
    assert_eq!(value("binomial", "find=upper-quantile probability=1e-10 n=5 p=0.01"), 4.0);
    // P(X <= 5) = 638/1024 for ten tosses.
    assert_eq!(value("binomial", "find=quantile probability=0.623046875 n=10 p=0.5"), 5.0);
    assert_eq!(value("binomial", "find=quantile probability=0.6231 n=10 p=0.5"), 6.0);
}

/// Narrow ranges, where the difference of two tails would have no digits left.
/// e^-1 - e^-(1 + 1e-9) = e^-1 (1e-9 - 5e-19), with x = 2 and df = 2.
#[test]
fn narrow_ranges() {
    close(value("chi-square", "x=2 x2=2.000000002 df=2"), (-1f64).exp() * 1e-9, 1e-6);
    // R 4.6.0: dbinom(500000000, 1e9, 0.5) = 2.5231325213893771e-05
    close(value("binomial", "find=between x=500000000 x2=500000000 n=1000000000 p=0.5"), 2.5231325213893771e-05, 1e-11);
}

// ---- P(X < x) and P(X <= x) ----

/// Ten tosses: the coefficients 1, 10, 45, 120 over 1024.
#[test]
fn strict_and_inclusive_differ_for_counts() {
    let at = "x=3 n=10 p=0.5";
    for (key, want) in [("exactly", 120.0), ("less_than", 56.0), ("at_most", 176.0), ("more_than", 848.0), ("at_least", 968.0)] {
        assert_eq!(prob("binomial", at, key), crate::round(want / 1024.0), "{key}");
        assert_eq!(value("binomial", &format!("find={} {at}", key.replace('_', "-"))), crate::round(want / 1024.0), "{key}");
    }
    let range = "x=2 x2=4 n=10 p=0.5";
    for (key, want) in [("between", 375.0), ("between_exclusive", 120.0), ("above_x_up_to_x2", 330.0), ("from_x_below_x2", 165.0), ("outside", 649.0)] {
        assert_eq!(prob("binomial", range, key), crate::round(want / 1024.0), "{key}");
    }
    assert!(ok("binomial", range).notes[0].contains("Both ends are included"));
}

#[test]
fn continuous_distributions_have_no_single_value() {
    assert_eq!(value("normal", "find=less-than x=1"), value("normal", "find=at-most x=1"));
    let r = ok("normal", "find=exactly x=1.96");
    assert_eq!(r.value, Some(0.0));
    // R 4.6.0: dnorm(1.96) = 0.058440944333451469
    close(r.density.unwrap(), 0.058440944333451469, 1e-11);
    assert!(r.answer.contains("density"), "{}", r.answer);
}

/// Two-sided critical counts: at most 2.5% on either side. P(X <= 5) = 21700/2^20
/// and P(X <= 6) = 60460/2^20 for 20 tosses.
#[test]
fn critical_counts() {
    let r = ok("binomial", "find=two-tailed-quantile probability=0.05 n=20 p=0.5");
    assert_eq!(r.quantiles.unwrap().two_tailed, Some((6.0, 14.0)));
    close(r.lines.iter().find(|l| l.key == "outside").unwrap().prob, 2.0 * 21700.0 / 1048576.0, 1e-11);
    let r = ok("binomial", "find=upper-quantile probability=0.05 n=20 p=0.5");
    assert_eq!(r.value, Some(14.0));
    assert!(r.notes.iter().any(|n| n.contains("the critical count is 15")), "{:?}", r.notes);
}

// ---- Input that can be read in two ways ----

#[test]
fn ambiguous_numbers_are_refused() {
    let e = error("poisson", "x=1,500 mean=1500");
    assert!(e.contains("could be 1500 or 1.500"), "{e}");
    assert!(error("normal", "x=0,5").contains("as 0.5"));
    assert!(error("normal", "x=1 mean=1,000,000 sd=1").contains("as 1000000"));
    // 30 as a percentage or a mistake; 95 as a confidence level.
    assert!(error("binomial", "x=1 n=3 p=30").contains("write 30% or 0.3"));
    assert!(error("t", "find=quantile probability=95 df=3").contains("write 95% or 0.95"));
    assert!(error("t", "find=quantile probability=1 df=3").contains("write 1% or 0.01"));
    assert!(error("binomial", "x=1 n=3 p=0,3").contains("0.3"));
    // A count of 2.5 could be cut off or rounded.
    assert!(error("poisson", "x=2.5 mean=4").contains("Use 2 or 3"));
    assert!(error("poisson", "x=-2.5 mean=4").contains("Use -3 or -2"));
    // Two questions at once.
    assert!(error("normal", "x=1.96 probability=0.05").contains("not both"));
    assert!(error("normal", "x=5 x2=3").contains("Swap them"));
    // The direction belongs in find.
    assert!(error("binomial", "x=≤3 n=10 p=0.5").contains("set with find"));
    // Half a normal distribution: is it the standard one or not?
    assert!(error("normal", "x=130 mean=100").contains("sd is missing"));
    assert!(error("normal", "x=130 sd=15").contains("mean is missing"));
}

#[test]
fn the_reading_is_named() {
    let has = |r: &Report, text: &str| assert!(r.notes.iter().any(|n| n.contains(text)), "{:?}", r.notes);
    has(&ok("normal", "x=1"), "standard normal");
    has(&ok("normal", "x=1"), "Read as P(X ≤ x)");
    has(&ok("t", "probability=0.05 df=4"), "Read as a quantile");
    has(&ok("binomial", "x=1 n=3 p=1"), "read as 100%");
    // 0.95 as a confidence level, where the tail area is asked for.
    has(&ok("t", "find=two-tailed-quantile probability=0.95 df=4"), "enter 0.05 instead");
    has(&ok("chi-square", "find=upper-quantile probability=95% df=4"), "enter 0.05 instead");
    assert!(ok("f", "x=2 df=3 df2=16").distribution.contains("numerator df = 3, denominator df = 16"));
}

#[test]
fn parameters_of_other_distributions_are_refused() {
    assert!(error("t", "x=5 df=9 mean=3").contains("t = (sample mean"));
    assert!(error("poisson", "x=2 n=10 p=0.4").contains("n times p"));
    assert!(error("binomial", "x=2 mean=4").contains("takes n and p"));
    assert!(error("chi-square", "x=2 df=4 df2=3").contains("f distribution"));
    assert!(error("normal", "find=quantile x=1").contains("Remove x"));
    assert!(error("normal", "find=at-most x=1 x2=2").contains("between"));
    assert!(error("normal", "find=at-most x=1 probability=0.5").contains("quantile"));
}

// ---- Other input ----

#[test]
fn number_formats() {
    for p in ["0.25", "25%", "25 %", "1/4", ".25", "2.5e-1"] {
        let i = Input { distribution: "binomial", x: " 1 ", n: "2e1", p, ..Input::default() };
        // R 4.6.0: pbinom(1, 20, 0.25) = 0.024312624
        assert!((calculate(&i).unwrap().value.unwrap() - 0.024312624).abs() < 1e-9, "{p}");
    }
    assert_eq!(value("normal", "x=−1.96"), value("normal", "x=-1.96"));
    assert_eq!(value("normal", "x=-0"), 0.5);
}

#[test]
fn bad_input_is_explained() {
    for x in ["é😀", "１", "1/6", "5%", "NaN", "inf", "3 to 5", "1 500", "0x10", "1e999", "--1"] {
        let i = Input { distribution: "normal", x, ..Input::default() };
        assert!(calculate(&i).unwrap_err().starts_with("x"), "{x}");
        let i = Input { distribution: "binomial", x: "1", n: "3", p: x, ..Input::default() };
        assert!(calculate(&i).is_err() || x == "1/6" || x == "5%", "{x}");
    }
    let long = "é".repeat(100_000);
    for i in [Input { distribution: "normal", x: &long, ..Input::default() }, Input { distribution: "binomial", x: "1", n: "2", p: &long, ..Input::default() }] {
        assert!(calculate(&i).unwrap_err().contains("longer than 100 characters"));
    }
    assert!(calculate(&Input { distribution: &long, ..Input::default() }).unwrap_err().len() < 200);
    for (d, f, want) in [
        ("", "x=1", "distribution is missing"),
        ("cauchy", "x=1", "Unknown distribution"),
        ("normal", "find=pdf x=1", "Choose one of"),
        ("normal", "", "Enter x"),
        ("normal", "x2=1", "x is missing"),
        ("normal", "find=between x=1", "x2 is missing"),
        ("normal", "x=1 x2=1", "two different ends"),
        ("normal", "x=1 mean=0 sd=0", "above 0"),
        ("normal", "x=1 mean=0 sd=-1", "above 0"),
        ("normal", "x=1e101", "between -1e100"),
        ("binomial", "x=1 n=2.5 p=0.5", "whole number from 1"),
        ("binomial", "x=1 n=0 p=0.5", "whole number from 1"),
        ("binomial", "x=1 n=1000000001 p=0.5", "to 1000000000"),
        ("binomial", "x=1 n=3 p=-0.5", "from 0 to 1"),
        ("binomial", "x=1 n=3 p=1/0", "not between"),
        ("binomial", "x=1 n=3 p=101%", "outside 0%"),
        ("binomial", "x=1 n=3 p=1e-301", "too small"),
        ("binomial", "x=1e16 n=3 p=0.1", "1e15"),
        ("poisson", "x=1 mean=0", "above 0"),
        ("poisson", "find=two-tailed x=1 mean=2", "at-least"),
        ("t", "x=1", "df is missing"),
        ("t", "x=1 df=0.05", "from 0.1"),
        ("f", "x=1 df=2", "df2 is missing"),
        ("chi-square", "find=quantile probability=0 df=2", "above 0 and below 1"),
        ("chi-square", "find=quantile probability=1e-20 df=0.1", "too close to 0"),
    ] {
        let e = error(d, f);
        assert!(e.contains(want), "{d} {f}: {e}");
    }
}

#[test]
fn impossible_and_tiny_are_told_apart() {
    assert_eq!(ok("chi-square", "x=-2 df=4").answer, "P(X ≤ -2) = 0");
    assert_eq!(ok("binomial", "x=12 n=10 p=0.5").answer, "P(X ≤ 12) = 1 (100%)");
    assert_eq!(ok("normal", "x=-50").answer, "P(X ≤ -50) < 1e-300");
    // 1 - Φ(9) = 1.1285884e-19 (R 4.6.0: pnorm(9, lower.tail = FALSE))
    assert_eq!(ok("normal", "x=9").answer, "P(X ≤ 9) = 1 - 1.129e-19");
    assert_eq!(ok("normal", "x=50").answer, "P(X ≤ 50) = 1");
    // Means and variances that do not exist.
    let r = ok("t", "x=1 df=1");
    assert_eq!((r.mean, r.variance), (None, None));
    assert!(r.text().contains("Mean undefined"));
    assert_eq!(ok("chi-square", "find=density x=0 df=1").value, None);
}

#[test]
fn no_noise_in_the_text() {
    let r = ok("normal", "find=two-tailed x=0.3 mean=0.1 sd=0.1");
    assert!(r.answer.starts_with("P(|X - 0.1| ≥ 0.2) = 0.045500264 (4.55003%)"), "{}", r.answer);
    assert!(ok("binomial", "x=1 n=3 p=1/6").distribution.ends_with("p = 0.166666666667"));
    assert!(ok("normal", "find=two-tailed x=-9 mean=-5 sd=2").answer.starts_with("P(|X + 5| ≥ 4)"));
}

/// Every distribution and question draws, or says nothing, without NaN.
#[test]
fn pictures() {
    let mut drawn = 0;
    for (d, params, x) in [
        ("normal", "", "1"),
        ("normal", "mean=1e100 sd=1e-100", "1"),
        ("binomial", "n=10 p=0.5", "3"),
        ("binomial", "n=1 p=1", "1"),
        ("binomial", "n=1000000000 p=0.5", "500000000"),
        ("binomial", "n=1000000000 p=1e-300", "0"),
        ("poisson", "mean=4", "3"),
        ("poisson", "mean=1e-100", "0"),
        ("poisson", "mean=1000000000", "1"),
        ("t", "df=0.1", "2"),
        ("t", "df=1", "2"),
        ("chi-square", "df=0.1", "2"),
        ("chi-square", "df=1", "2"),
        ("chi-square", "df=1000000000", "1e100"),
        ("f", "df=0.1 df2=0.1", "1"),
        ("f", "df=1 df2=1", "1"),
        ("f", "df=1000000000 df2=1000000000", "1"),
    ] {
        for find in crate::FINDS {
            let given = if find.contains("quantile") { "probability=0.1".into() } else if find == "between" { format!("x={x} x2=1e15") } else { format!("x={x}") };
            let Ok(r) = calculate(&input(d, &format!("find={find} {given} {params}"))) else { continue };
            let svg = r.svg();
            assert!(!svg.contains("NaN") && !svg.contains("inf") && svg.len() < 40_000, "{d} {params} {find}: {svg}");
            drawn += usize::from(svg.ends_with("</svg>"));
        }
    }
    assert!(drawn > 120, "{drawn}");
}
