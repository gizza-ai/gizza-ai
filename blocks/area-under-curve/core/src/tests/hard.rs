//! Integrals at the edge of what 16 digits and a limited amount of work can do.
use super::*;

/// Reference: 1/k by hand; the rest mpmath 1.3.0 with 30 digits from the antiderivatives.
#[test]
fn very_wide_integrals() {
    for (g, a, b, v) in [
        ("e^(-1e-9*x)", "0", "inf", 1e9),
        ("e^(-1e-8*x)", "0", "inf", 1e8),
        ("e^(-x/1e9)", "0", "inf", 1e9),
        ("e^(-x/3e7)", "0", "inf", 3e7),
        ("e^(-1e-60*x)", "0", "inf", 1e60),
        ("x*e^(-1e-20*x)", "0", "inf", 1e40),                 // 1/k^2
        ("1/(x+1e-40*x^2)", "1", "inf", 92.1034037197618),    // ln(1 + 1e40)
    ] {
        let r = f(g, a, b).unwrap();
        assert!(near(get(&r, "Integral (signed)"), v) && r.contains("nothing is below the x-axis") && !r.contains("WARNING"), "{g}: {r}");
    }
}

/// The value must lie within the error that is shown, and that error must be small: (value, most).
fn within(g: &str, a: &str, b: &str, v: f64, most: f64) {
    let r = f(g, a, b).unwrap_or_else(|e| panic!("{g}: {e}"));
    let got = get(&r, "Integral (signed)");
    assert!(near(got, v) && got.1 <= most, "{g} from {a} to {b}, not {v}: {r}");
}

/// Reference: mpmath 1.3.0 with 30 digits, closed forms: 2 - 2 sqrt(d), 1/d - 1, ln(w/d), -ln(cos(b)).
#[test]
fn limit_next_to_a_pole() {
    for (g, a, b, v, most) in [
        ("1/sqrt(1-x)", "0", "0.9999999999", 1.99998, 1e-10),
        ("1/sqrt(1-x)", "0", "0.99999999999999", 1.9999998, 1e-8),
        ("1/sqrt(x-2)", "2.000000001", "3", 1.99993675444680, 1e-10),
        ("1/(1-x)^2", "0", "0.9999999999", 9999999999.0, 1e5),
        ("1/(x-0.3)", "0.30000000001", "1", 24.9717610790, 1e-4),
        ("tan(x)", "0", "1.57079632679", 26.0424761017, 1e-3),
        ("tan(x)", "0", "1.570796326", 20.9528090484327, 1e-5),
        ("1/(x-1)", "0", "0.9999999999", -23.0258509299405, 1e-5),
        ("1/(x-1)", "1.0000000001", "2", 23.0258509299405, 1e-5),
        ("1/sqrt(x-1)", "1", "1.0000000001", 2e-5, 1e-8),
        // One number below 1: taken as the pole, and said so; 2 - 2 sqrt(1e-16)
        ("1/sqrt(1-x)", "0", "0.9999999999999999", 1.99999998, 1e-7),
    ] {
        within(g, a, b, v, most);
    }
    assert!(f("1/sqrt(1-x)", "0", "0.9999999999999999").unwrap().contains("taken as the limit"));
    // At the pole itself it still diverges
    for (b, words) in [("pi/2", "is +infinity"), ("1.57", "")] {
        assert_eq!(f("tan(x)", "0", b).unwrap().contains("diverges"), !words.is_empty());
    }
    // Both sides of a pole count, however narrow one is
    for (g, a, b) in [("1/(x-1)", "0", "1.0000000001"), ("1/(x-1)", "0.9999999999", "2"), ("1/(x-1/3)", "0", "0.33333333343")] {
        let r = f(g, a, b).unwrap();
        assert!(r.contains("it has no value") && r.contains("on the left") && r.contains("on the right"), "{g}: {r}");
    }
    // Many waves before the pole do not hide its second side
    let g = format!("1/(7.4-6x)*{}", (1..20).map(|k| format!("cos({k}.1x)")).collect::<Vec<_>>().join("*"));
    for b in ["3", "1000"] {
        let r = f(&g, "0", b).unwrap();
        assert!(r.contains("it has no value") && r.contains("-infinity on the left") && r.contains("+infinity on the right"), "{r}");
    }
    assert!(f("1/(x-1)", "1", "1.0000000001").unwrap().contains("is +infinity"));
}

/// Reference: antiderivative -u^(1-s)/(s-1) with u = ln(x), mpmath 1.3.0; n!/a^(n+1) for the last ones.
#[test]
fn logarithms_decide_about_convergence() {
    for (g, a, b, v) in [
        ("1/(x*ln(x)^1.1)", "2", "inf", 10.3733123212357),
        ("1/(x*abs(ln(x))^1.1)", "0", "0.5", 10.3733123212357),
        ("1/(x*ln(x)^1.2)", "2", "inf", 5.38028042569503),
        ("1/(x*ln(x)^1.5)", "2", "inf", 2.4022448175729),
        ("1/(x*ln(x)^2)", "2", "inf", 1.44269504088896),
        ("1/(x*ln(x)^2.351)", "10", "inf", 0.2398784619361),
        ("1/(x*ln(x)^1.01)", "2", "inf", 100.367185400511),
        ("1/(x*ln(x)^1.0001)", "2", "inf", 10000.3665191),
        ("1/(x*(ln(x)^2+1))", "2", "inf", 0.964684392062042), // pi/2 - atan(ln 2)
        ("ln(x)/x^1.001", "1", "inf", 1e6),
        ("ln(x)/x^1.00143", "1", "inf", 489021.468042447), // 1/0.00143^2; largest where the numbers end
        ("ln(x)^2/x^1.015", "1", "inf", 592592.592592593),
    ] {
        within(g, a, b, v, 1e-5 * v);
    }
    within("1/((x-1)*ln(x-1)^2)", "1", "1.5", 1.44269504088896, 1e-5);
    for (g, a, b) in [("1/(x*ln(x)^0.9999)", "2", "inf"), ("1/(x*(ln(x)+20))", "1", "inf"), ("1/((x-1)*(20-ln(x-1)))", "1", "1.5"), ("ln(x)/x^0.999", "1", "inf"), ("1/sech(x+1.53)", "1", "inf"), ("1/x^2+1e-20/x", "1", "inf")] {
        assert!(f(g, a, b).unwrap().contains("it is +infinity"), "{g}");
    }
    // ln(ln(x)) decides here: 1/(x ln(x) ln(ln(x))) diverges, with ^2 it converges. Nothing is claimed
    for g in ["1/(x*ln(x)*ln(ln(x)))", "1/(x*ln(x)*ln(ln(x))^2)"] {
        refused(f(g, "3", "inf"), &["not clear whether the integral converges", "only a little faster or slower than 1/x"]);
    }
}

/// Reference: mpmath 1.3.0 with 40 digits, from -cos(kx)/k and sums of Fresnel integrals.
#[test]
fn many_waves() {
    for (g, a, b, v) in [
        ("sin(x)", "0", "1e6", 0.0632478724668552),
        ("sin(x)", "0", "1e15", 1.51319373778697),
        ("sin(1e7*x)", "0", "1", 1.90727038618174e-7),
        ("sin(x)", "-1e9", "1e6", -0.0988649461692425),
        ("abs(sin(x))", "3", "1e7", 6366195.91727789),
        ("1/(2+sin(x))", "0", "1e6", 577350.278893619),
        ("sin(0.1x)+cos(0.3x)^2", "5", "12345", 6187.9120871369),
        ("1/sqrt(abs(sin(x)))", "0", "1000", 1669.6344353648),
        ("x*sin(x)", "0", "1e5", 99936.116492619),
    ] {
        within(g, a, b, v, 1e-6 * v.abs());
    }
    // By symmetry; sin(1/x) from 0 to 1 is 0.504067061906928 (mpmath); the second one with its fresnelc
    within("sin(1/(x-1))", "0", "2", 0.0, 1e-9);
    within("sin(1/(x-1)^2)", "0", "2", 0.571473292645705, 1e-8);
    let r = f("sin(x^2)", "0", "300").unwrap();
    assert!(near(get(&r, "Integral (signed)"), 0.62508936945005) && near(get(&r, "Total area (unsigned)"), 190.7479295034248), "{r}");
    assert!(f("sin(x)", "0", "1e6").unwrap().contains("repeats itself every 6.28318530718"));
    refused(f("sin(x^2)", "0", "1000"), &["goes up and down", "waves of this formula can be followed"]);
    // A period with poles, and waves without an end
    for (g, a, b, words) in [("tan(x)", "1000", "1e6", "at x = 1000.59726017"), ("cos(x)", "-inf", "0", "has no value"), ("abs(cos(x))", "-inf", "inf", "is +infinity"), ("1/(7.4-6x)-cos(x)", "0", "1e6", "has no value")] {
        assert!(f(g, a, b).unwrap().contains(words), "{g}");
    }
}

/// The command line is 10 to 13 times slower than native code, so the work is limited, and
/// periods are not calculated one by one.
#[test]
fn work_is_limited() {
    assert!(crate::quad::MAX_WORK <= 30_000_000);
    for (g, b) in [("sin(x)", "1e15"), ("sin(1e7*x)", "1"), ("sin(x)", "1e6"), ("abs(sin(x))", "1e9")] {
        let r = f(g, "0", b).unwrap();
        let points: u64 = r.split("f was calculated at ").nth(1).unwrap().split(' ').next().unwrap().replace(',', "").parse().unwrap();
        assert!(points < 20_000, "{g}: {r}");
    }
}

/// Too few digits: the error shown has to cover the exact value, sqrt(pi) and 1e-9.
#[test]
fn rounding_is_shown() {
    let root = std::f64::consts::PI.sqrt();
    within("e^(-(x-5e14)^2)", "0", "1e15", root, 0.3);
    within("e^(-(x-5e13)^2)", "0", "1e14", root, 0.05);
    within("e^(-(x-1e12)^2)", "0", "inf", root, 1e-3);
    assert!(f("e^(-(x-5e14)^2)", "0", "1e15").unwrap().contains("about 16 digits"));
    refused(f("(1-cos(x))/x^2", "-1e-9", "1e-9"), &["nearly equal", "2*sin(x/2)^2"]);
    within("2*sin(x/2)^2/x^2", "-1e-9", "1e-9", 1e-9, 1e-18);
    refused(f("sqrt(x^2+1)-x", "0", "1e10"), &["1/(sqrt(x^2+1)+x)"]);
    within("1/(sqrt(x^2+1)+x)", "0", "1e10", 12.1094990552502, 1e-9); // asinh(b)/2 + b/(2 (sqrt(b^2+1)+b)), mpmath
    assert!(f("sin(x)-sin(x)", "0", "1").unwrap().starts_with("Integral (signed): 0 ± "));
    // f = 0 everywhere, with a picture
    assert!(f("x-x", "-inf", "inf").unwrap().starts_with("Integral (signed): 0\n"));
}

/// Waves of different lengths: sums from zero to zero would mislead. Reference: mpmath 1.3.0,
/// the integral of e^(iax)/x^p from 1 on is expint(p, -ia).
#[test]
fn beating_waves() {
    for (g, v, most) in [
        ("sin(7.1x)/x+cos(11.3x)/x^0.7+sin(19.7x)/x^1.2", 0.2271934413050446, 1e-6),
        ("cos(28.4x)/x^1.2+cos(4.2x)/x^3+sin(22.5x)/x", 0.05780319208269615, 1e-9),
        ("sin(x)/x+sin(2x)/x", 0.590096606419915, 1e-9),
    ] {
        within(g, "1", "inf", v, most);
    }
    // 34 waves: whatever is said, no finite total area
    let g = (1..=34).map(|k| format!("sin({k}x)/x")).collect::<Vec<_>>().join("+");
    match f(&g, "1", "inf") {
        Ok(r) => assert!(r.contains("Total area (unsigned): infinite") || r.contains("Total area (unsigned): not clear"), "{r}"),
        Err(e) => assert!(e.contains("too much work"), "{e}"),
    }
    // Waves do not matter where f is almost 0: int cos(e^x) sech(6x), mpmath
    within("sech(6x)*cos(e^x)", "0", "100", 0.0854744342479368, 1e-9);
    for (a, b) in [("0", "3"), ("2", "3"), ("2", "2.1")] {
        assert!(f("e^(1/(x-2)^3)", a, b).unwrap().contains("is +infinity"));
    }
    // Too large to be stored is not infinite
    for (g, a, b) in [("e^x", "0", "1000"), ("e^(-x^3)", "-20", "0"), ("e^(1/(x-2)^3)", "2.05", "3"), ("e^(x^2)", "-30", "30")] {
        refused(f(g, a, b), &["larger than a computer can store"]);
    }
    assert!(f("sin(x)+sin(sqrt(2)*x)", "0", "inf").unwrap().contains("it has no value"));
}
