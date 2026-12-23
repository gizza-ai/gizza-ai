use super::*;

fn values(input: &str, digits: u32) -> Vec<String> {
    let s = solve(input, "", Some(digits.into())).unwrap_or_else(|e| panic!("{input}: {e}"));
    assert_eq!(s.degree, s.roots.iter().map(|r| r.multiplicity).sum::<usize>());
    assert_eq!(s.degree, s.real_count + s.complex_count);
    s.roots.into_iter().map(|r| r.value).collect()
}

fn error(input: &str) -> String {
    solve(input, "", None).map(|s| s.polynomial).expect_err(input)
}

// ---- Values from outside this code ----

/// NumPy manual, numpy.roots, example: np.roots([3.2, 2, 1])
/// gives -0.3125+0.46351241j and -0.3125-0.46351241j.
#[test]
fn numpy_manual_example() {
    assert_eq!(values("[3.2, 2, 1]", 8), ["-0.3125 + 0.46351241i", "-0.3125 - 0.46351241i"]);
}

/// OEIS A007493, Wallis's number: 2.094551481542326591482386540579302963857...
#[test]
fn oeis_wallis() {
    let v = values("1 0 -2 -5", 30);
    assert_eq!((v[0].as_str(), v.len()), ("2.09455148154232659148238654058", 3));
}

/// OEIS A060006, real root of x^3 - x - 1: 1.32471795724474602596090885447809734...
#[test]
fn oeis_plastic_constant() {
    assert_eq!(values("x^3 = x + 1", 30)[0], "1.32471795724474602596090885448");
}

/// OEIS A160155, real root of x^5 - x - 1: 1.16730397826141868425604589985484218072...
#[test]
fn oeis_quintic_without_radicals() {
    let s = solve("1, 0, 0, 0, -1, -1", "", Some(30.0)).unwrap();
    assert_eq!((s.real_count, s.complex_count), (1, 4));
    assert_eq!(s.roots[0].value, "1.16730397826141868425604589985");
    assert!(s.factored.is_none());
}

/// OEIS A073011, largest real root of Lehmer's polynomial:
/// 1.17628081825991750654407033847403505069...
#[test]
fn oeis_lehmer() {
    let s = solve("1 1 0 -1 -1 -1 -1 -1 0 1 1", "", Some(30.0)).unwrap();
    assert_eq!((s.real_count, s.complex_count), (2, 8));
    assert_eq!(s.roots[1].value, "1.17628081825991750654407033847");
}

/// Wikipedia, "Wilkinson's polynomial": roots to 5 decimals after the coefficient
/// of x^19 is decreased by 2^-23. This case is a known trap for f64 solvers.
#[test]
fn wikipedia_wilkinson_perturbed() {
    let product: String = (1..=20).map(|k| format!("(x-{k})")).collect();
    let s = solve(&format!("{product} - (1/8388608)x^19"), "", Some(15.0)).unwrap();
    let five = |v: f64| format!("{v:.5}");
    let real: Vec<String> = s.roots.iter().filter(|r| r.is_real()).map(|r| five(r.re)).collect();
    assert_eq!(real, ["1.00000", "2.00000", "3.00000", "4.00000", "5.00000", "6.00001", "6.99970", "8.00727", "8.91725", "20.84691"]);
    let upper: Vec<(String, String)> = s.roots.iter().filter(|r| r.im > 0.0).map(|r| (five(r.re), five(r.im))).collect();
    let expected = [("10.09527", "0.64350"), ("11.79363", "1.65233"), ("13.99236", "2.51883"), ("16.73074", "2.81262"), ("19.50244", "1.94033")];
    assert_eq!(upper, expected.map(|(a, b)| (a.to_string(), b.to_string())));
}

// ---- Behaviour ----

#[test]
fn multiplicity_and_exact_forms() {
    let s = solve("(x-1)^3 (x^2+x+1)^2 (2x-1) x", "", None).unwrap();
    let r: Vec<_> = s.roots.iter().map(|r| (r.value.as_str(), r.exact.as_deref(), r.multiplicity)).collect();
    assert_eq!(
        r,
        [
            ("0", None, 1),
            ("0.5", Some("1/2"), 1),
            ("1", None, 3),
            ("-0.5 + 0.8660254038i", Some("(-1 + i√3)/2"), 2),
            ("-0.5 - 0.8660254038i", Some("(-1 - i√3)/2"), 2),
        ]
    );
    assert_eq!(s.factored.as_deref(), Some("x(2x - 1)(x - 1)^3(x^2 + x + 1)^2"));
}

#[test]
fn quadratic_forms_in_lowest_terms() {
    for (input, first) in [
        ("1, -2, -1", "1 - √2"),
        ("1, 0, -8", "-2√2"),
        ("4, 0, -3", "-√3/2"),
        ("1, -2, 5", "1 + 2i"),
        ("2, -2, 5", "(1 + 3i)/2"),
        ("1, 0, 12", "2i√3"),
        ("-1, 1, 1", "(1 - √5)/2"),
    ] {
        let r = &solve(input, "", None).unwrap().roots[0];
        assert_eq!(r.exact.as_deref().unwrap_or(&r.value), first, "{input}");
    }
    // Quadratic factors inside a higher degree are found too.
    let s = solve("x^4 - 5x^2 + 6", "", None).unwrap();
    assert_eq!(s.factored.as_deref(), Some("(x^2 - 2)(x^2 - 3)"));
    assert_eq!(s.roots[0].exact.as_deref(), Some("-√3"));
}

#[test]
fn factored_form_multiplies_back() {
    for input in ["-0.5, 1, 1.5, -2, 0", "(1/3)(x-1/2)^2(x^3-2)(x^2+4)", "6x^4 - 5x^3 - 38x^2 - 5x + 6", "-x^2+1", "1e-20x^3 - x"] {
        let s = solve(input, "", None).unwrap();
        let again = solve(s.factored.as_deref().unwrap_or(&s.polynomial), "", None).unwrap();
        assert_eq!(again.polynomial, s.polynomial, "{input}");
        assert_eq!(solve(&s.polynomial, "", None).unwrap().polynomial, s.polynomial);
    }
}

#[test]
fn no_floating_point_noise() {
    // 0.1 + 0.2 = 0.3 exactly, and the real part of these roots is exactly 0.
    assert_eq!(values("(x-0.1)(x-0.2)(x-0.3)", 10), ["0.1", "0.2", "0.3"]);
    assert_eq!(values("x^4 + 3x^2 + 1", 10), ["0.6180339887i", "-0.6180339887i", "1.618033989i", "-1.618033989i"]);
    assert_eq!(values("x^2 - 1e40", 3), ["-100000000000000000000", "100000000000000000000"]);
    assert_eq!(values("x^2 - 2e-40", 5), ["-1.4142e-20", "1.4142e-20"]);
}

#[test]
fn close_roots_are_separated() {
    let s = solve("(x-1)(x-1.000000000000001)", "", None).unwrap();
    assert_eq!((s.roots.len(), s.notes.len()), (2, 1));
    assert_eq!(values("(x-1)(x-1.000000000000001)", 20), ["1", "1.000000000000001"]);
    // Mignotte's polynomial has two roots near 0.001 that agree in about 30 digits.
    assert_eq!(solve("x^20 - 2(1000x-1)^2", "", Some(50.0)).unwrap().notes.len(), 0);
}

#[test]
fn list_forms() {
    for input in ["1,-6,11,-6", "1, -6, 11, -6", "1 -6 11 -6", "1;-6;11;-6", "[1, -6, 11, -6]", "1\n−6\n11\n−6\n", "+1.0, -6e0, 22/2, -.6e1"] {
        assert_eq!(solve(input, "", None).unwrap().polynomial, "x^3 - 6x^2 + 11x - 6", "{input}");
    }
    assert_eq!(solve("-6 11 -6 1", "lowest-first", None).unwrap().polynomial, "x^3 - 6x^2 + 11x - 6");
    let s = solve("0, 0, 1, -2", "highest-first", None).unwrap();
    assert_eq!((s.degree, s.notes.len()), (1, 1));
    assert_eq!(solve("120,135,128", "", None).unwrap().polynomial, "120x^2 + 135x + 128");
}

#[test]
fn expression_forms() {
    for input in ["x^3-6x^2+11x-6", "x³ − 6x² + 11·x − 6 = 0", "x^3 + 11x = 6x^2 + 6", "(x-1)(x-2)(x-3)", "f(x) = x**3 - 6*x**2 + 11*x - 6", "y = x^{3} - 6x^{2} + 11x - 6", "2(x-1)(x-2)(x-3)/2", "--x^3 - (6x^2 - 11x + 6)"] {
        assert_eq!(solve(input, "lowest-first", None).unwrap().polynomial, "x^3 - 6x^2 + 11x - 6", "{input}");
    }
    assert_eq!(solve("λ^2 - 1/2λ", "", None).unwrap().polynomial, "λ^2 - 0.5λ");
    assert_eq!(solve("-t^2 + 2e3t + 3e+2", "", None).unwrap().polynomial, "-t^2 + 2000t + 300");
}

#[test]
fn errors_say_how_to_fix_the_input() {
    for (input, message) in [
        ("", "Enter the coefficients"),
        ("5", "One number is not enough"),
        ("0, 0", "every number is a root"),
        ("0, 7", "constant 7, so it has no roots"),
        ("x - x + 2", "constant 2"),
        ("x = x", "every number is a root"),
        ("1,500, 3, 2", "\"1,5\" could separate"),
        ("1,000", "\"000\" looks like part of a number"),
        ("1,5; 2; 3", "\"1,5\" could separate"),
        ("1,5 2,3", "\"5 2\" is not one number"),
        ("1,,2", "Write 0 for a power that is missing"),
        ("1, 2,", "empty place"),
        ("1 - 6 11", "A sign stands alone"),
        ("1, 2/0", "divides by zero"),
        ("1, 1.2.3", "is not a number"),
        ("1, 5%", "\"5%\" is not a number"),
        ("x2 + 1", "Write x^2 for a power"),
        ("x^2 + y", "two variables, x and y"),
        ("x^2 + 2i", "Complex coefficients"),
        ("x^2 - e", "Euler's number"),
        ("sqrt(2)x + 1", "\"sqrt\" is not supported"),
        ("1/x + 2", "Multiply both sides"),
        ("x^-1 + 2", "whole number from 0"),
        ("x⁻¹ + 2", "whole number from 0"),
        ("x^(1/2) + 2", "whole number from 0"),
        ("x^2^3", "power of a power"),
        ("(x + 1", "no closing bracket"),
        ("x + 1)", "no opening bracket"),
        ("x = 1 = 2", "more than one equals"),
        ("x^2 + 1,5x", "Write decimals with a point"),
        ("x^101", "highest supported degree is 100"),
        ("(x^60)(x^60)", "highest supported degree is 100"),
        ("1, 1e151", "too large or too small"),
        ("1, 1e99999999999999999999", "too large or too small"),
        ("é😀, 1", "not"),
        ("1, 😀", "is not a number"),
        ("x + 😀", "\"😀\" is not expected"),
    ] {
        let e = error(input);
        assert!(e.contains(message), "{input:?} gave {e:?}");
    }
    assert!(solve("1, 2", "up", None).unwrap_err().contains("highest-first or lowest-first"));
    for digits in [2.0, 51.0, 10.5, f64::NAN] {
        assert!(solve("1, 2", "", Some(digits)).unwrap_err().contains("from 3 to 50"));
    }
}

#[test]
fn size_limits() {
    let ones = |n: usize| vec!["1"; n].join(",");
    assert_eq!(values(&ones(MAX_DEGREE + 1), 10).len(), 100);
    assert!(error(&ones(MAX_DEGREE + 2)).contains("102 coefficients"));
    assert_eq!(values(&format!("x+1{}", " ".repeat(MAX_CHARS - 3)), 10), ["-1"]);
    assert!(error(&" ".repeat(MAX_CHARS + 1)).contains("longer than 5000"));
    assert!(error(&"(".repeat(MAX_CHARS)).contains("brackets inside each other"));
    let digits = "7".repeat(MAX_DIGITS);
    assert_eq!(values(&format!("1, -{digits}"), 50), [digits.as_str()]);
    assert!(error(&format!("1, {digits}7")).contains("more than 50 significant digits"));
    assert!(error(&["(x+1)^50(x+1)^50"; 250].join("+")).contains("too many products"));
    let long = (0..=100).rev().map(|k| format!("{}x^{k}", k % 7 + 2)).collect::<Vec<_>>().join(" - ");
    assert_eq!(solve(&long, "", None).unwrap().degree, 100);
    assert_eq!(solve("(2x^3)^2 - (3x)^2(1/3)^2 + 0^0x", "", None).unwrap().polynomial, "4x^6 - x^2 + x");
    assert!(error("(x^3)^34").contains("highest supported degree is 100"));
    // Extreme input stops with an error or a note instead of running for minutes.
    assert!(error("x^100 - 2(1e20x-1)^2").contains("takes too long"));
    assert_eq!(values(&(1..=100).map(|k| format!("(x-{k})")).collect::<String>(), 10).len(), 100);
    assert_eq!(values(&(1..=50).map(|k| format!("(x^2+{k})")).collect::<String>(), 10).len(), 100);
    assert!(error("((9^100)^100)x + 1").contains("too large"));
}

#[test]
fn report_text() {
    let s = solve("1, -1, -1, 1, 0.5", "", Some(5.0)).unwrap();
    assert!(report(&s).starts_with("x^4 - x^3 - x^2 + x + 0.5 = 0\nDegree 4: "));
    assert_eq!(
        report(&solve("2, -8, 10, -4", "", None).unwrap()),
        "2x^3 - 8x^2 + 10x - 4 = 0\nDegree 3: 3 real roots and no complex roots, counted with multiplicity\n\nReal roots\n  x = 1  (multiplicity 2)\n  x = 2\n\nFactored\n  2(x - 1)^2(x - 2)"
    );
}
