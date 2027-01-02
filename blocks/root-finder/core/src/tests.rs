//! Expected values come from the sources named at each test, not from this code.
use super::*;

fn ask(equation: &str, from: &str, to: &str) -> Result<Outcome, String> {
    solve(&Input { equation, from, to, ..Input::default() })
}

fn scan_of(equation: &str, from: &str, to: &str) -> Outcome {
    ask(equation, from, to).unwrap_or_else(|e| panic!("{equation}: {e}"))
}

fn xs(o: &Outcome) -> Vec<f64> {
    o.roots.iter().map(|r| r.x).collect()
}

fn error(equation: &str) -> String {
    ask(equation, "", "").map(|o| o.report()).unwrap_err()
}

fn noted(o: &Outcome, text: &str) -> bool {
    o.notes.iter().any(|n| n.contains(text))
}

fn near(o: &Outcome, expected: &[f64]) {
    let x = xs(o);
    assert_eq!(x.len(), expected.len(), "{}: {x:?}", o.equation);
    for (a, b) in x.iter().zip(expected) {
        assert!((a - b).abs() <= 5.01e-14 * b.abs(), "{}: {a} instead of {b}", o.equation);
    }
}

/// SciPy 1.18.1, scipy.optimize.brentq(f, from, to, xtol=1e-15, rtol=1e-15).
#[test]
fn scipy_brentq() {
    for (equation, from, to, x) in [
        ("x^3 - 2x - 5 = 0", "2", "3", 2.094551481542327),
        ("cos(x) = x", "0", "1", 0.7390851332151607),
        ("e^(-x) = x^2", "0", "1", 0.7034674224983917),
        ("ln(x) + x = 3", "1", "3", 2.207940031569323),
        ("x*sin(x) = 1", "1", "2", 1.11415714087193),
        ("sqrt(x) = 3 - x^2", "1", "2", 1.354977807829424),
        ("tanh(x) = x/2", "1", "3", 1.9150080481545375),
        ("atan(x) + x^3 = 7", "1", "2", 1.8104185709888236),
        ("10000/(1+x)^5 + 300/x = 8000", "0.05", "1", 0.12385055931535309),
        ("1e-12*(e^(x/0.025)-1) = (5-x)/1000", "0", "1", 0.5553740388592949),
        // Kepler's equation for the Earth's orbit
        ("x - 0.0167*sin(x) = 1.5", "0", "3", 1.5166755483294136),
        // The first mode of a cantilever beam
        ("cosh(x)*cos(x) = -1", "1", "3", 1.8751040687119611),
    ] {
        near(&scan_of(equation, from, to), &[x]);
    }
}

/// Constants of the OEIS, without an interval: A003957, A030178, A060006, A007493, A073084 (with
/// 2 and 4), A030798, A033259. All checked with mpmath 1.4.1 to 25 digits.
#[test]
fn constants() {
    near(&scan_of("cos(x) = x", "", ""), &[0.739085133215160641]);
    near(&scan_of("x*e^x = 1", "", ""), &[0.567143290409783873]);
    near(&scan_of("x^3 = x + 1", "", ""), &[1.324717957244746026]);
    near(&scan_of("x^3 - 2x - 5", "", ""), &[2.094551481542326591]);
    near(&scan_of("2^x = x^2", "", ""), &[-0.766664695962123093, 2.0, 4.0]);
    near(&scan_of("x^x = 2", "", ""), &[1.559610469462369350]);
    near(&scan_of("x*exp(sqrt(1+x^2)) = 1 + sqrt(1+x^2)", "", ""), &[0.662743419349181581]);
}

/// Zeros of tan(x) - x: OEIS A115365 (4.4934...) and mpmath 1.4.1. The poles are at pi/2 + k*pi.
#[test]
fn poles_are_not_roots() {
    let o = scan_of("tan(x) = x", "0", "8");
    near(&o, &[0.0, 4.493409457909064175, 7.725251836937707164]);
    let poles: Vec<f64> = o.rejected.iter().map(|r| r.x).collect();
    assert_eq!(poles, [1.57079632679, 4.71238898038, 7.85398163397]);
    assert!(o.rejected.iter().all(|r| r.reason == "pole"));
    for (equation, reason) in [("1/x = 0", "pole"), ("1/(x-0.3)", "pole"), ("x/abs(x) = 0", "jump"), ("atan(1/(x-0.3))", "jump"), ("(x-0.3)^2/(x-0.3)", "hole"), ("x^2/x", "hole")] {
        let o = scan_of(equation, "-2", "2");
        assert!(o.roots.is_empty(), "{equation}: {:?}", o.roots);
        assert_eq!(o.rejected.iter().map(|r| r.reason).collect::<Vec<_>>(), [reason], "{equation}");
    }
    // A root right next to a pole, both between two points of the scan.
    let o = scan_of("(x-1.23)/(x-1.2301)", "0", "20");
    assert_eq!((xs(&o), o.rejected[0].x), (vec![1.23], 1.2301));
    let o = solve(&Input { equation: "tan(x)", from: "1", to: "2", method: "bisection", ..Input::default() }).unwrap();
    assert!(o.roots.is_empty() && o.rejected[0].reason == "pole" && noted(&o, "not a root"), "{o:?}");
}

/// By hand: the factors are zero there.
#[test]
fn double_roots_and_edges() {
    for (equation, x, kind) in [
        ("x^2 = 0", 0.0, "touches"),
        ("(x-1)^2 = 0", 1.0, "touches"),
        ("x^2 - 2x + 1 = 0", 1.0, "touches"),
        ("(x - 0.37)^2", 0.37, "touches"),
        ("abs(x - 1.2345)", 1.2345, "touches"),
        ("e^x = x + 1", 0.0, "touches"),
        ("ln(x)^2", 1.0, "touches"),
        ("sqrt(x - 2)", 2.0, "edge"),
        ("sqrt(5 - x)", 5.0, "edge"),
        ("acos(x)", 1.0, "edge"),
        ("sqrt(-(x-1)^2)", 1.0, "edge"),
        ("(x-1)^9", 1.0, "crosses"),
        ("cbrt(x - 0.7)", 0.7, "crosses"),
        ("x^(1/3) = -2", -8.0, "crosses"),
        ("ln(x) = -8", 0.00033546262790251, "crosses"),
        ("x = 5e8", 5e8, "crosses"),
    ] {
        let o = scan_of(equation, "", "");
        assert_eq!((xs(&o), o.roots.first().map(|r| r.kind)), (vec![x], Some(kind)), "{equation}: {:?}", o.notes);
    }
    near(&scan_of("1 - cos(x)", "-1", "8"), &[0.0, 6.28318530717958648]);
    // Two roots much closer together than the steps.
    assert_eq!(xs(&scan_of("(x-1)*(x-1.00001)", "0", "20")), [1.0, 1.00001]);
    assert_eq!(xs(&scan_of("x^2 = 4", "-2", "2")), [-2.0, 2.0]);
    let o = scan_of("sin(x)", "0", "2*pi");
    near(&o, &[0.0, 3.14159265358979324, 6.28318530717958648]);
    assert_eq!(o.roots[2].kind, "end");
}

/// None of these has a real solution (a square, a power of e, a sine above 1).
#[test]
fn no_root_is_a_result() {
    for equation in ["x^2 + 1 = 0", "e^x = 0", "sin(x) = 2", "1/x^2 = 0", "sqrt(x) = -1", "x^2 + 0.0000001", "e^x + e^(-x)", "x^2 - x + 1 = 0", "ln(-x^2) = 1"] {
        let o = scan_of(equation, "", "");
        assert!(o.roots.is_empty() && o.zero_stretches.is_empty(), "{equation}: {o:?}");
        assert!(o.report().starts_with("No real root found"));
    }
    let o = scan_of("x^2 + 0.0000001", "", "");
    assert!(noted(&o, "f = 1e-7 at x = 0"), "{:?}", o.notes);
    assert!(noted(&o, "not a proof") && noted(&o, "can be missed"));
    assert!(noted(&scan_of("ln(-x^2) = 1", "-5", "5"), "no real value at any x"));
}

#[test]
fn stretches() {
    let o = scan_of("|x| = x", "-5", "5");
    assert_eq!((o.zero_stretches[0].from, o.zero_stretches[0].to), (0.0, 5.0));
    assert!(o.roots.is_empty() && o.zero_stretches[0].meaning.contains("every x"), "{o:?}");
    assert!(scan_of("sin(x)^2 + cos(x)^2 = 1", "", "").zero_stretches[0].meaning.contains("identity"));
    // tanh(x) is 1 in floating-point numbers from about 19 on, but never really.
    assert!(scan_of("tanh(x) = 1", "", "").zero_stretches[0].meaning.contains("cannot be told from zero"));
    // (x - 1.3)^3: rounding hides the place of this triple root; the uncertainty says so.
    let r = scan_of("x^3 - 3.9x^2 + 5.07x - 2.197", "", "").roots.remove(0);
    assert!(r.x == 1.3 && r.uncertainty.is_some_and(|u| (1e-6..1e-3).contains(&u)), "{r:?}");
    let o = scan_of("x^3 - 3.9x^2 + 5.07x - 2.197", "1.2999", "1.3001");
    assert!(xs(&o) == [1.3] && o.roots[0].uncertainty.is_some(), "{o:?}");
    // (x - 1)^3: with whole numbers there is no rounding at x = 1.
    let r = scan_of("x^3 - 3x^2 + 3x - 1", "", "").roots.remove(0);
    assert!(r.x == 1.0 && r.uncertainty.is_none(), "{r:?}");
    // No rounding at 0 itself.
    assert_eq!(xs(&scan_of("sin(x) - x + x^3/6 = 0", "-1", "1")), [0.0]);
    // The values next to a pole are uncertain, but not close to 0.
    assert!(scan_of("cot(pi - x)", "-1", "0").zero_stretches.is_empty());
}

/// Burden and Faires, Numerical Analysis, table 2.1: p_1 to p_13 for x^3 + 4x^2 - 10 on [1, 2],
/// and the root 1.365230013 (1.36523001341409685 with mpmath 1.4.1).
#[test]
fn bisection_table() {
    let ask = |tolerance: f64| solve(&Input { equation: "x^3 + 4x^2 - 10 = 0", from: "1", to: "2", method: "bisection", tolerance: Some(tolerance), ..Input::default() }).unwrap();
    let o = ask(1e-4);
    let p = [1.5, 1.25, 1.375, 1.3125, 1.34375, 1.359375, 1.3671875, 1.36328125, 1.365234375, 1.364257813, 1.364746094, 1.364990235, 1.365112305];
    for (s, p) in o.steps.iter().zip(p) {
        assert!((s.x - p).abs() < 1.1e-9, "{s:?}");
    }
    // Half of 2^-13 is below 0.0001.
    assert_eq!((o.steps.len(), o.steps[0].f, o.steps[1].f), (14, Some(2.375), Some(-1.79688)));
    assert_eq!(o.roots[0].full_precision, Some(1.3652300134141));
    let r = &ask(1e-10).roots[0];
    assert!((r.x - 1.36523001341409685).abs() < 1e-10 && r.iterations == 34, "{r:?}");
}

#[test]
fn bisection_messages() {
    let ask = |equation: &'static str, from: &'static str, to: &'static str| solve(&Input { equation, from, to, method: "bisection", tolerance: Some(1e-15), ..Input::default() });
    for (equation, from, to, root) in [("cos(x) - 1", "0", "1", 0.0), ("sin(x)", "0", "1", 0.0), ("e^x - 1", "-1", "0", 0.0), ("1 - cos(x)", "-1e-3", "0", 0.0)] {
        assert_eq!(xs(&ask(equation, from, to).unwrap()), [root], "{equation}");
    }
    let e = ask("x^2 - 2", "0", "1").unwrap_err();
    assert!(e.contains("f(0) = -2 and f(1) = -1") && e.contains("scan"), "{e}");
    assert!(ask("x^2 - 2", "", "").unwrap_err().contains("Bisection needs an interval"));
    assert!(ask("ln(x)", "-1", "2").unwrap_err().contains("From: f(-1) has no real value"));
    assert!(ask("sin(e^x)", "1", "40").unwrap_err().contains("To: the sign of f(40) is not certain"));
    assert_eq!(xs(&ask("x^2 - 4", "2", "5").unwrap()), [2.0]);
    assert!(noted(&ask("x^3 = x", "-3", "3").unwrap(), "this interval has more, such as x = -1, 1"));
    assert_eq!(ask("1/x", "-1", "1").unwrap().rejected[0].reason, "pole");
    assert_eq!(ask("x*1e15 = 1", "-1", "1e15").unwrap().roots[0].full_precision, Some(1e-15));
}

/// Newton's own example of 1669, x^3 - 2x - 5 from 2: 2.1, 2.0946 and 2.09455148.
#[test]
fn newton_steps() {
    let ask = |equation: &'static str, start: &'static str| solve(&Input { equation, method: "newton", start, ..Input::default() });
    let o = ask("x^3 - 2x - 5 = 0", "2").unwrap();
    let x: Vec<f64> = o.steps.iter().map(|s| s.x).collect();
    assert_eq!((x[0], x[1], format!("{:.4}", x[2]), format!("{:.8}", x[3])), (2.0, 2.1, "2.0946".into(), "2.09455148".into()));
    near(&o, &[2.094551481542326591]);
    // mpmath 1.4.1
    near(&ask("x^3 - 2x + 2", "-2").unwrap(), &[-1.769292354238631415]);
    near(&ask("cos(x) = x", "pi/4").unwrap(), &[0.739085133215160641]);
    for (equation, start) in [("1 - cos(x)", "0"), ("1 - cos(x^2)", "0"), ("1 + cos(x)", "3"), ("x^2", "0"), ("x^2", "1")] {
        let o = ask(equation, start).unwrap();
        assert!(o.roots.len() == 1 && o.roots[0].kind == "touches", "{equation}: {:?}", o.notes);
    }
    // A double root: each step halves the error.
    let o = ask("(x-1)^2", "3").unwrap();
    assert_eq!((o.steps[1].x, o.steps[2].x, o.roots[0].kind, o.roots[0].full_precision), (2.0, 1.5, "touches", Some(1.0)));
    for (equation, start, message) in [
        ("x^3 - 2x + 2", "0", "repeat forever"),
        ("x^2 + 1", "1", "slope at x = 0 is zero"),
        ("x^2 - 4", "0", "slope at x = 0 is zero"),
        ("e^x", "0", "after 100 steps"),
        ("x^(1/3)", "1", "run away"),
        ("sqrt(x)", "1", "has no value"),
        ("ln(x)", "-1", "has no value"),
        ("1/x", "1", "No root"),
        ("acos(tanh(x*x))", "1", "No root"),
        ("acos(tanh(x))", "1", "cannot be told from zero"),
    ] {
        let o = ask(equation, start).unwrap();
        assert!(o.roots.is_empty() && noted(&o, message), "{equation}: {:?}", o.notes);
    }
    assert!(ask("x^2 - 4", "").unwrap_err().contains("Start: missing"));
}

/// sin(30°) = 1/2, cos(60°) = 1/2, tan(45°) = 1, by definition of the angles.
#[test]
fn angles() {
    let ask = |equation: &'static str, angle: &'static str| solve(&Input { equation, from: "0", to: "360", angle, ..Input::default() }).unwrap();
    assert_eq!(xs(&ask("sin(x) = 0.5", "degrees")), [30.0, 150.0]);
    assert_eq!(xs(&ask("cos(x) = 1/2", "degrees")), [60.0, 300.0]);
    assert_eq!(xs(&ask("tan(x) = 1", "degrees")), [45.0, 225.0]);
    assert_eq!(xs(&ask("x = asin(0.5)", "degrees")), [30.0]);
    assert_eq!(xs(&ask("sin(x)", "degrees")), [0.0, 180.0, 360.0]);
    near(&scan_of("sin(x) = 0.5", "0", "3"), &[std::f64::consts::FRAC_PI_6, 5.0 * std::f64::consts::FRAC_PI_6]);
    assert!(noted(&ask("sin(x)", "degrees"), "in degrees") && noted(&ask("sin(x)", ""), "in radians") && noted(&ask("x - 1", "degrees"), "no effect"));
    assert!(solve(&Input { equation: "x", angle: "gon", ..Input::default() }).unwrap_err().contains("radians or degrees"));
}

/// What a person could mean in two ways: refused, with both ways to write it.
#[test]
fn two_readings_are_refused() {
    for (equation, message) in [
        ("log(x) = 2", "ln(x) for the natural logarithm, log10(x) for base 10"),
        ("log(x, 2) = 3", "log_2(x)"),
        ("xy = 1", "For a product, write x*y"),
        ("xe^x = 1", "For a product, write x*e"),
        ("x2 = 4", "Write x^2 for a power, 2*x for a product"),
        ("xsin(x) = 1", "x*sin(...)"),
        ("1/2x = 3", "(a/2)*b or a/(2*b)"),
        ("x^1/2 = 3", "Write ^(1/2) for the root"),
        ("e^2x = 3", "Write e^(2*x) or e^2*x"),
        ("sin^-1(x) = 1", "Write asin(x) for the inverse function or 1/sin(x)"),
        ("x = 1,500", "could be 1500 or 1.500"),
        ("x = 0,5", "such as 0.5"),
        ("2e-3x = 1", "2*10^(-3)*x"),
        ("a*x^2 + b = 0", "only one unknown, but this has a, x, b"),
        ("X = x^2", "Capital and small letters are different"),
        ("E^x = 5", "For 2.71828..., write e"),
        ("x^2 = 4 = y", "more than one equals sign"),
        ("x > 0", "set the interval"),
        ("sin(30°) = x", "set the angle unit to degrees"),
        ("x^2 =", "one side of the equation is empty"),
        ("= 4", "one side of the equation is empty"),
        ("2 + 2 = 4", "no unknown"),
        ("g(t) = x^2", "the function is given with t"),
        ("1/0 = x", "divides by zero"),
        ("x! = 6", "factorials"),
        ("", "missing"),
    ] {
        let e = error(equation);
        assert!(e.contains(message), "{equation}: {e}");
    }
    for (from, to, message) in [
        ("1,5", "2", "Write decimals with a point"),
        ("1,500", "2", "could be 1500 or 1.500"),
        ("0", "", "To: missing"),
        ("", "1", "From: missing"),
        ("1", "1", "must be different"),
        ("-inf", "1", "infinity is not possible"),
        ("0", "∞", "infinity is not possible"),
        ("0", "b", "To: “b” is not a number. It must be a number, such as 0, -2.5 or 2*pi."),
        ("0", "1e16", "from -1e15 to 1e15"),
        ("0", "1/0", "divides by zero"),
    ] {
        let e = ask("x", from, to).unwrap_err();
        assert!(e.contains(message), "{from} {to}: {e}");
    }
}

/// One usual reading: accepted, and a note says which.
#[test]
fn readings_with_a_note() {
    for (equation, roots, note) in [
        ("-x^2 = -4", vec![-2.0, 2.0], "-x^2 is read as -(x^2)"),
        ("x^2^3 = 256", vec![-2.0, 2.0], "a^b^c is read as a^(b^c)"),
        ("x^2/4 = 1", vec![-2.0, 2.0], "For the power 2/4"),
        ("y = x^2 - 4", vec![-2.0, 2.0], "y is read as the name of the function"),
        ("x = 1e5", vec![1e5], "1e5 is read as a power of ten"),
        ("x = 1.500", vec![1.5], "not as 1500"),
        ("sin^2(x) = 1 - x + x", vec![], "is read as sin(x)^2"),
        ("(x-1)(x+3)", vec![-3.0, 1.0], "Multiplication signs were added"),
        ("i^2 = 4", vec![-2.0, 2.0], "square root of -1"),
        ("x^(1/3) = -2", vec![-8.0], "the real root"),
        ("x^0.2 = 2", vec![32.0], "write x^(1/5)"),
        ("x^2 = 4", vec![-2.0, 2.0], "polynomial-roots"),
    ] {
        let o = scan_of(equation, "", "");
        assert!(noted(&o, note), "{equation}: {:?}", o.notes);
        assert!(roots.is_empty() || xs(&o) == roots, "{equation}: {:?}", xs(&o));
    }
    for equation in ["f(x) = x^2 - 4", "f(x) = x^2 - 4 = 0", "x² = 4", "x^2 == 4", "4 = x^2", "0 = x^2 - 4", "theta^2 = 4", "x**2 = 4", "x·x = 4"] {
        assert_eq!(xs(&scan_of(equation, "", "")), [-2.0, 2.0], "{equation}");
    }
    assert_eq!(scan_of("0 = x^2 - 4", "", "").equation, "x^2 - 4 = 0");
    let o = scan_of("x^2 = 4", "5", "-5");
    assert!(noted(&o, "swapped") && o.roots.len() == 2);
    let o = solve(&Input { equation: "x = 1", start: "3", tolerance: Some(0.1), ..Input::default() }).unwrap();
    assert!(noted(&o, "start was not used") && noted(&o, "tolerance was not used") && o.roots[0].x == 1.0);
}

/// Without an interval the search covers everything if there are few roots, and stays near 0 if not.
#[test]
fn intervals() {
    let to = |o: &Outcome| o.searched.as_ref().unwrap().to;
    let o = scan_of("x^2 - 101x + 100 = 0", "", "");
    assert_eq!((xs(&o), to(&o)), (vec![1.0, 100.0], WIDE));
    let o = scan_of("sin(x) = 0", "", "");
    assert_eq!((o.roots.len(), to(&o)), (7, 10.0));
    assert!(noted(&o, "Only -10 to 10"));
    // sin(k*pi) = 0: 2001 roots from -10 to 10, one every 0.01
    let o = scan_of("sin(100*pi*x) = 0", "-10", "10");
    assert_eq!((o.roots.len(), o.roots[0].x, o.roots[99].x, to(&o)), (100, -10.0, -9.01, -9.01));
    assert!(noted(&o, "Only the first 100 roots"));
    for dense in ["sin(1000*pi*x) = 0", "sin(1e6*x) = 0"] {
        assert!(noted(&scan_of(dense, "-10", "10"), "roots are probably missing"), "{dense}");
    }
    assert_eq!(xs(&scan_of("x^2 = 9", "-1e15", "1e15")), [-3.0, 3.0]);
    near(&scan_of("x*1e15 = 1", "", ""), &[1e-15]);
}

#[test]
fn limits() {
    assert_eq!(xs(&scan_of(&("x".to_string() + &"+x".repeat(249) + "=250").replacen("+x+x", "+2x", 3), "", "")).len(), 1);
    for long in ["é".repeat(501), "x".repeat(200_000)] {
        assert!(error(&long).contains("At most 500 characters"));
    }
    assert!(ask("x", &"1".repeat(501), "2").unwrap_err().contains("At most 500 characters"));
    let nested = |n: usize| "sin(".repeat(n) + "x" + &")".repeat(n);
    assert_eq!(xs(&scan_of(&nested(MAX_NESTING), "-1", "1")), [0.0]);
    assert!(error(&nested(MAX_NESTING + 1)).contains("more than 40 levels"));
    assert!(error(&("1".repeat(31) + "x")).contains("at most 30 digits"));
    assert!(error("1e101*x").contains("at most 100"));
    for t in [0.0, -1.0, 1.5, f64::NAN, f64::INFINITY] {
        assert!(solve(&Input { equation: "x", tolerance: Some(t), ..Input::default() }).unwrap_err().contains("from 1e-15 to 1"));
    }
    assert!(solve(&Input { equation: "x", method: "secant", ..Input::default() }).unwrap_err().contains("scan, bisection or newton"));
    // Poles without a root: ends at the work limit and says where.
    let o = scan_of(&("sec(999x)+".repeat(49) + "0"), "-1000", "1000");
    assert!(noted(&o, "work limit") && o.searched.unwrap().to < 1000.0);
}

/// The slope from the formula against a difference quotient.
#[test]
fn slopes() {
    for g in ["x^3/(x+2)", "x^x", "2^(x^2)", "x^(-1.5)", "(x-3)^(1/3)", "sin(x)*cos(2x)", "tan(x)", "sec(x)", "csc(x)", "cot(x)", "asin(x/3)", "acos(x/3)", "atan(x)", "asec(x+1)", "acsc(x+1)", "acot(x)", "sinh(x)", "cosh(x)", "tanh(x)", "sech(x)", "csch(x)", "coth(x)", "asinh(x)", "acosh(x+1)", "atanh(x/3)", "asech(x/3)", "acsch(x)", "acoth(x+1)", "ln(x)", "log10(x)", "log2(x)", "log_3(x)", "|x - 2|", "sqrt(x)", "cbrt(x)", "exp(-x)"] {
        for degrees in [false, true] {
            let set = Setting { degrees, ..Setting::default() };
            let node = compile(&read(g).unwrap().f, &set).unwrap();
            let at = |x: f64| node.at(x, 0.0, &set).unwrap();
            let (x, h) = (0.7, 1e-5);
            let slope = (at(x + h).v - at(x - h).v) / (2.0 * h);
            assert!((slope - at(x).d).abs() < 1e-6 * (1.0 + slope.abs()), "{g}: {slope} {}", at(x).d);
        }
    }
}

/// Nothing a visitor types may panic, also not cut in the middle.
#[test]
fn odd_text() {
    for t in ["f(x) = é^2·√x ÷ |x−1|³", "x²³⁻¹", "log_é(x)", "log_(x)", "_x", "x_", "𝑥^2=1", "İ+ß", "sin²⁻(x)", "|||", "1.2.3", "1e+", "e^", "π(π)π", "a=b=c", "=x", "f(=x", "0^0", "x\u{301}", "\u{0}", "5e5e5", "..", ".5x", "5.x", "1e-9(x)"] {
        let ends: Vec<usize> = t.char_indices().map(|(i, _)| i).chain([t.len()]).collect();
        for (i, a) in ends.iter().enumerate() {
            for b in &ends[i..] {
                let part = &t[*a..*b];
                for input in [Input { equation: part, from: "0", to: "1", ..Input::default() }, Input { equation: "x", from: part, to: "7", ..Input::default() }, Input { equation: part, start: part, method: "newton", ..Input::default() }] {
                    if let Ok(o) = solve(&input) {
                        assert!(!o.report().is_empty());
                    }
                }
            }
        }
    }
}

fn bisect(equation: &str, from: &str, to: &str, tolerance: Option<f64>) -> Outcome {
    solve(&Input { equation, from, to, tolerance, method: "bisection", ..Input::default() }).unwrap_or_else(|e| panic!("{equation}: {e}"))
}

/// The interval ends up only a few floating-point numbers wide, where every value of f is within
/// its rounding error. Expected values: Python 3 decimal with 50 digits (sqrt, exp, ln, and
/// halving for the cubic ones); the Dottie number is OEIS A003957.
#[test]
fn bisection_to_the_last_digit() {
    let least = Some(1e-15);
    for (equation, from, to, tolerance, x) in [
        ("x - 12345678.9", "0", "1e8", None, 12345678.9),
        ("x^2 = 2e12", "1e6", "2e6", None, 1414213.5623730950488),
        ("x^3 = 5e20", "0", "1e8", None, 7937005.2598409973737),
        ("ln(x) = 20", "1", "1e9", None, 485165195.40979027796),
        ("sqrt(x) = 3000", "0", "1e8", None, 9e6),
        ("x = -123456789012345", "-1e15", "1e15", None, -123456789012345.0),
        ("x^2 = 2e6", "0", "1e4", Some(1e-12), 1414.2135623730950488),
        ("x^2 - 2", "1", "2", least, 1.4142135623730950488),
        ("cos(x) = x", "0", "1", least, 0.739085133215160641),
        ("x^3 - 2x - 5", "2", "3", least, 2.0945514815423265915),
        ("e^x = 3", "0", "2", least, 1.0986122886681096914),
    ] {
        let o = bisect(equation, from, to, tolerance);
        near(&o, &[x]);
        assert!(o.rejected.is_empty() && !noted(&o, "not a root") && o.roots[0].uncertainty.is_none(), "{equation}: {o:?}");
        let full = o.roots[0].full_precision.unwrap();
        assert!((full - x).abs() <= 5.01e-14 * x.abs(), "{equation}: {full}");
    }
    // Numbers near 1414213 are 2^-32 = 2.3e-10 apart, so half an interval is never below 1e-10.
    assert!(noted(&bisect("x^2 = 2e12", "1e6", "2e6", None), "The tolerance 1e-10 was not reached: next to x = 1414213.56237,"));
    // The first middle is the root 0, not one of the others, -1 and 1.
    assert_eq!(bisect("x^3 = x", "-3", "3", None).roots[0].full_precision, Some(0.0));
}

/// By hand: 1/(x-c) grows without limit at c, |x-c|/(x-c) is -1 and 1 next to it, and
/// (x-c)^2/(x-c) is 0/0 there.
#[test]
fn bisection_says_what_is_not_a_root() {
    for c in ["0.3", "1234.5", "12345678.9"] {
        for (equation, reason) in [(format!("1/(x-{c})"), "pole"), (format!("abs(x-{c})/(x-{c})"), "jump"), (format!("(x-{c})^2/(x-{c})"), "hole")] {
            for tolerance in [1e-15, 1e-10, 1e-3] {
                let o = bisect(&equation, "0", "1e8", Some(tolerance));
                assert!(o.roots.is_empty(), "{equation}: {o:?}");
                assert_eq!(o.rejected, [Rejected { x: c.parse().unwrap(), reason }], "{equation} {tolerance}");
                // The note names the same place and the same reason, and no other.
                let note = o.notes.iter().find(|n| n.contains("not a root")).unwrap();
                assert!(note.contains(&format!("x = {c}")) && note.contains(&format!("is a {reason}, not a root")), "{note}");
            }
            let o = scan_of(&equation, "0", "1e8");
            assert_eq!(o.rejected, [Rejected { x: c.parse().unwrap(), reason }], "{equation}");
        }
    }
    // tan(x) at pi/2 = 1.5707963267949
    let o = bisect("tan(x)", "1", "2", None);
    assert!(noted(&o, "The sign changes at x = 1.57079632679, but that is a pole, not a root"), "{:?}", o.notes);
    // The roots are close to the pole, but the interval is wide.
    let o = bisect("(x+1655.2)*(x+1655.3)/(x+1655.4)", "-416365.7", "336323.5", None);
    assert!(o.rejected.iter().all(|r| (r.x, r.reason) == (-1655.4, "pole")), "{o:?}");
    // No value from -1 to 1: neither a hole nor a sign change.
    let o = bisect("x*sqrt(x^2-1)", "-2", "2", None);
    assert!(o.roots.is_empty() && o.rejected.is_empty() && noted(&o, "f has no value at x = 0,"), "{o:?}");
    // x^2/x is x, so this is -0.1 on both sides of 0, also where x^2 is too small to be stored.
    let o = scan_of("x^2/x - 0.1", "-1", "1");
    assert!(xs(&o) == [0.1] && o.rejected.is_empty(), "{o:?}");
}

/// By hand: every one of these roots is a whole number, or pi (OEIS A000796).
#[test]
fn uncertainty_covers_the_error() {
    let newton = |equation: &'static str, start: &'static str, tolerance: f64| solve(&Input { equation, method: "newton", start, tolerance: Some(tolerance), ..Input::default() }).unwrap();
    let pi = 3.14159265358979324;
    // Not much larger than the error, except that half the last interval of a bisection can be.
    for (o, x) in [
        (newton("x^3", "1", 1e-10), 0.0),
        (newton("x^3", "1", 1e-3), 0.0),
        (newton("(x-1)^2", "3", 1e-10), 1.0),
        (newton("(x-1)^5", "3", 1e-6), 1.0),
        (newton("x^2 = 4", "3", 0.5), 2.0),
        (newton("x^3 - 3x^2 + 3x - 1", "3", 1e-10), 1.0),
        (newton("1 + cos(x)", "3", 1e-10), pi),
        (newton("1 - cos(x)", "1", 1e-10), 0.0),
        (bisect("x^3 - 3x^2 + 3x - 1", "0", "3", None), 1.0),
        (bisect("sin(x)", "3", "4", Some(1e-3)), pi),
    ] {
        let r = &o.roots[0];
        let off = (r.x - x).abs();
        assert!(off > 0.0 && r.uncertainty.is_some_and(|u| u >= off && u < (30.0 * off).max(if o.method == "bisection" { 2e-3 } else { 0.0 })), "{}: {r:?}", o.equation);
        assert!((r.full_precision.unwrap() - x).abs() <= 5.01e-14 * x, "{}: {r:?}", o.equation);
    }
    // Simple roots at full precision have none.
    assert_eq!(newton("x^2 = 4", "3", 1e-10).roots[0].uncertainty, None);
    // 1/2 is half of the interval from 1 to 2.
    assert_eq!(bisect("x^2 = 2", "1", "2", Some(1.0)).roots[0].uncertainty, Some(0.5));
    assert_eq!([round_up(5.82e-11, 2), round_up(9.94, 2), round_up(0.5, 2), round_up(9.99, 1), round_up(0.0, 2)], [5.9e-11, 10.0, 0.5, 10.0, 0.0]);
}

/// cos(pi/2) = 0 and sin(pi) = 0: the slope is zero, but not in floating-point numbers.
#[test]
fn newton_from_a_flat_place() {
    let ask = |equation: &'static str, start: &'static str| solve(&Input { equation, method: "newton", start, ..Input::default() }).unwrap();
    for (equation, start, place) in [("sin(x)", "1.5707963267948966", "1.57079632679"), ("sin(x)", "pi/2", "1.57079632679"), ("sin(x) = 0.99", "pi/2", "1.57079632679"), ("cos(x)", "pi", "3.14159265359"), ("sin(x)", "-1001*pi/2", "-1572.36712312")] {
        let o = ask(equation, start);
        assert!(o.roots.is_empty() && noted(&o, &format!("the slope at x = {place} is zero")), "{equation}: {:?}", o.notes);
        assert!(!noted(&o, "run away"));
    }
    assert!(noted(&ask("sin(x + pi/2)", "0"), "the slope at x = 0 is 6.12e-17, so close to zero"));
    // A small slope that is right: x^2 = 1e-18 has the root 1e-9.
    assert_eq!(ask("x^2 = 1e-18", "1e-10").roots[0].full_precision, Some(1e-9));
    // Close to a double root the slope is small as well.
    assert_eq!(solve(&Input { equation: "(x-1)^2", method: "newton", start: "3", tolerance: Some(1e-15), ..Input::default() }).unwrap().roots[0].x, 1.0);
}

/// The digits of x and what the answer promises: within the uncertainty, or 14 digits.
fn exact(o: &Outcome, expected: &[f64]) {
    assert_eq!(o.roots.len(), expected.len(), "{}: {:?}", o.equation, o.roots);
    for (r, x) in o.roots.iter().zip(expected) {
        let x_found = r.full_precision.unwrap_or(r.x);
        // Not 14 digits: the rounding of ln(x) near -700 costs one.
        assert!((x_found - x).abs() <= 1e-12 * x.abs(), "{}: {x_found:e} instead of {x:e}", o.equation);
        assert!((r.x - x).abs() <= r.uncertainty.unwrap_or(1e-12 * x.abs()), "{}: {r:?}", o.equation);
    }
}

/// Expected values: powers of ten by hand; e^-74, e^-100 and e^-700 from Python's math.exp and
/// mpmath with 50 digits.
#[test]
fn roots_very_close_to_zero() {
    for (equation, roots) in [
        ("x = 1e-40", vec![1e-40]),
        ("x*1e40 = 1", vec![1e-40]),
        ("1/x = 1e40", vec![1e-40]),
        ("log10(x) = -40", vec![1e-40]),
        ("sqrt(x) = 1e-20", vec![1e-40]),
        ("cbrt(x) = -1e-20", vec![-1e-60]),
        ("x^2 = 1e-80", vec![-1e-40, 1e-40]),
        ("1/x^2 = 1e80", vec![-1e-40, 1e-40]),
        ("x = 1e-100", vec![1e-100]),
        ("x*1e100*1e100*1e50 = 1", vec![1e-250]),
        ("x = 1.23456789e-30", vec![1.23456789e-30]),
        ("ln(x) = -74", vec![7.2812901783216438e-33]),
        ("ln(x) = -100", vec![3.720075976020836e-44]),
        ("ln(x) = -700", vec![9.8596765437597709e-305]),
    ] {
        exact(&scan_of(equation, "", ""), &roots);
        let o = scan_of(equation, "0", "1");
        exact(&o, &roots.iter().copied().filter(|x| *x > 0.0).collect::<Vec<_>>());
        assert!(o.roots.iter().all(|r| r.uncertainty.is_none()), "{o:?}");
    }
    assert_eq!(scan_of("1/x = 1e40", "", "").rejected, [Rejected { x: 0.0, reason: "pole" }]);
    exact(&bisect("x = 1e-40", "-1", "1", Some(1e-15)), &[1e-40]);
    exact(&bisect("ln(x) = -100", "1e-50", "1", Some(1e-15)), &[3.720075976020836e-44]);
    let newton = |equation: &'static str, start: &'static str| solve(&Input { equation, method: "newton", start, ..Input::default() }).unwrap();
    exact(&newton("x = 1e-40", "1"), &[1e-40]);
    exact(&newton("ln(x) = -100", "3e-44"), &[3.720075976020836e-44]);
    // The numbers below 1e-308 have fewer digits: 1e-320 is 2024 times the smallest one.
    let r = scan_of("x*1e100*1e100*1e100*1e20 = 1", "", "").roots.remove(0);
    assert!((r.x - 1e-320).abs() <= 5e-324 && r.uncertainty.is_some(), "{r:?}");
    // The sum hides a root of 1e-20 behind a rounding error of 1e-16.
    let r = scan_of("ln(1 + x) = 1e-20", "", "").roots.remove(0);
    assert!(r.uncertainty.is_some_and(|u| u < 1e-15 && (r.x - 1e-20).abs() <= u), "{r:?}");
}

/// By hand: (x - c)^n is zero only at c, and changes its sign if n is odd. sin(1/x) is zero at
/// 1/(k*pi); 1/pi is OEIS A049541.
#[test]
fn roots_of_high_order() {
    for c in ["1.3", "0.3", "2", "7.25", "0.001"] {
        for n in [17, 20, 21, 30, 54, 55, 100, 1000, 1001] {
            let kind = if n % 2 == 1 { "crosses" } else { "touches" };
            for (from, to) in [("", ""), ("0", "8")] {
                let o = scan_of(&format!("(x-{c})^{n}"), from, to);
                assert_eq!((xs(&o), o.roots.first().map(|r| r.kind)), (vec![c.parse().unwrap()], Some(kind)), "{c} {n}: {o:?}");
                assert!(o.rejected.is_empty() && o.zero_stretches.is_empty() && !noted(&o, "without reaching"), "{c} {n}: {o:?}");
            }
        }
    }
    let pi = 3.14159265358979324;
    near(&scan_of("sin(x)^55", "1", "5"), &[pi]);
    near(&scan_of("sin(x)^20", "1", "5"), &[pi]);
    let product = |f: &str, n: usize| vec![f; n].join("*");
    near(&scan_of(&product("(x-1.3)", 54), "", ""), &[1.3]);
    near(&scan_of(&product("(x-1.3)", 55), "", ""), &[1.3]);
    let o = scan_of(&product("sin(1/x)", 55), "0.05", "1");
    near(&o, &[6.0, 5.0, 4.0, 3.0, 2.0, 1.0].map(|k| 1.0 / (k * pi)));
    assert!(o.rejected.is_empty(), "{:?}", o.rejected);
    near(&scan_of("(x-5.33)^66*(x+5.33)", "", ""), &[-5.33, 5.33]);
    assert_eq!(bisect("(x-1.3)^21", "0", "3", None).roots[0].full_precision, Some(1.3));
    // Always above 0, however small.
    for equation in ["e^(-x^2)", "e^(-1/x^2)", "e^(-x^2)*e^(-x^2)", "2^(-e^x)", "sech(x)^9"] {
        let o = scan_of(equation, "", "");
        assert!(o.roots.is_empty() && o.zero_stretches.is_empty(), "{equation}: {o:?}");
    }
}

/// By the definition of the logarithm: x = base^3.
#[test]
fn bases_of_logarithms() {
    for (equation, x) in [
        ("log_0.5(x) = 3", 0.125),
        ("log_(0.5)(x) = 3", 0.125),
        ("log_(1/2)(x) = 3", 0.125),
        ("log_{1/2}(x) = 3", 0.125),
        ("log_2.5(x) = 3", 15.625),
        ("log_2.5 x = 3", 15.625),
        ("log_(5/2)(x) = 3", 15.625),
        ("log_3(x) = 3", 27.0),
        ("log_10.0(x) = 3", 1000.0),
        ("log_x(8) = 3", 2.0),
        ("log_(x+1)(8) = 3", 1.0),
    ] {
        near(&scan_of(equation, "", ""), &[x]);
    }
    for (equation, message) in [
        ("log_1(x) = 3", "must be above 0 and not 1"),
        ("log_0(x) = 3", "must be above 0 and not 1"),
        ("log_1.0(x) = 3", "must be above 0 and not 1"),
        ("log_(-2)(x) = 3", "must be above 0 and not 1"),
        ("log_1/2(x) = 3", "write log_(1/2)(x)"),
        ("log_3/2(x) = 3", "For a fraction as the base"),
        ("log_0,5(x) = 3", "has a comma. Write decimals with a point, such as log_0.5(x)"),
        ("log_()(x) = 3", "are empty"),
        ("log_(2) = 3", "needs brackets around its argument"),
    ] {
        let e = error(equation);
        assert!(e.contains(message), "{equation}: {e}");
    }
}

/// By hand: (x^2 - c^2)/(x - c) is x + c, except that it has no value at c. So it goes to 2c
/// there, and it never is 2c.
#[test]
fn holes_are_not_double_roots() {
    for (equation, roots, rejected) in [
        ("(x^2-1)/(x-1)", vec![-1.0], vec![]),
        ("(x^2-1.69)/(x-1.3)", vec![-1.3], vec![]),
        // It goes to 1/2 at 0, so this is never closer to zero than 0.1.
        ("(1-cos(x))/x^2 = 0.6", vec![], vec![]),
        ("(x^2-1)/(x-1) = 2", vec![], vec![1.0]),
        ("(x^2-1.69)/(x-1.3) = 2.6", vec![], vec![1.3]),
        // sin(x)/x goes to 1 at 0, and x^x as well.
        ("sin(x)/x = 1", vec![], vec![0.0]),
        ("x^x = 1", vec![1.0], vec![0.0]),
        ("(1-cos(x))/x", vec![], vec![0.0]),
    ] {
        for (from, to) in [("", ""), ("-3.3", "4")] {
            let o = scan_of(equation, from, to);
            let zeros: Vec<f64> = xs(&o).into_iter().filter(|x| x.abs() < 5.0).collect();
            assert_eq!(zeros, roots, "{equation}: {o:?}");
            assert!(o.zero_stretches.is_empty(), "{equation}: {o:?}");
            let near: Vec<&Rejected> = o.rejected.iter().filter(|r| r.x.abs() < 5.0).collect();
            assert!(near.iter().map(|r| r.x).eq(rejected.iter().copied()) && near.iter().all(|r| r.reason == "hole"), "{equation}: {o:?}");
        }
    }
    // A root close to the hole: x + 1 = 2.0001.
    near(&scan_of("(x^2-1)/(x-1) = 2.0001", "", ""), &[1.0001]);
    near(&scan_of("(x^2-1)/(x-1) = 1.9999", "", ""), &[0.9999]);
    let one = [Rejected { x: 1.0, reason: "hole" }];
    let o = scan_of("(x^2-1)/(x-1) = 2", "0.999999", "1.000001");
    assert!(o.rejected == one && o.zero_stretches.is_empty() && o.roots.is_empty(), "{o:?}");
    let o = bisect("(x^2-1)/(x-1) = 2", "-3", "3", None);
    assert!(o.rejected == one && noted(&o, "at x = 1, but that is a hole"), "{o:?}");
    // sqrt(tanh(x)) has a value at 0, and it is the edge.
    assert_eq!(scan_of("sqrt(tanh(x))", "", "").roots[0].x, 0.0);
}

/// Multiples of pi from mpmath with 50 digits: 318309886183788 * pi and the next two. By hand:
/// the roots of (x - 1)*(x - 1.00000000000001). atan(1e14) from mpmath.
#[test]
fn enough_digits_to_tell_roots_apart() {
    let o = scan_of("sin(x)", "999999999999990", "1e15");
    assert_eq!(o.roots.len(), 3);
    for (r, x) in o.roots.iter().zip([999999999999991.60712, 999999999999994.74871, 999999999999997.8903]) {
        assert!(r.uncertainty.is_some_and(|u| u < 0.2 && (r.x - x).abs() <= u), "{r:?} {x}");
    }
    assert!(noted(&o, "With 14 digits") && !noted(&o, "The root itself is right") && !noted(&o, "so steep"), "{:?}", o.notes);
    assert!(o.report().contains("x = 999999999999994."), "{}", o.report());
    let o = scan_of("sin(x)", "999999999999996", "1e15");
    assert!(o.roots.len() == 1 && o.roots[0].uncertainty.is_some(), "{o:?}");
    let o = bisect("sin(x)", "999999999999996", "999999999999999", None);
    assert!(o.roots[0].uncertainty.is_some_and(|u| (o.roots[0].x - 999999999999997.8903).abs() <= u), "{o:?}");
    assert_eq!(xs(&scan_of("(x-1)*(x-1.00000000000001)", "", "")), [1.0, 1.00000000000001]);
    let r = scan_of("tan(x) = 1e14", "1", "2").roots.remove(0);
    assert!(r.uncertainty.is_some_and(|u| u < 1e-15 && (r.x - 1.5707963267948866).abs() <= u), "{r:?}");
    // One root, far from everything else: 14 digits are enough, however steep f is.
    let o = scan_of("e^x = 1e20", "", "");
    near(&o, &[20.0 * std::f64::consts::LN_10]);
    assert!(o.roots[0].uncertainty.is_none() && noted(&o, "so steep"), "{o:?}");
}

/// mpmath with 50 digits: atan(1e9), pi - atan(1e9), acos(1e-12). The others by hand.
#[test]
fn roots_next_to_a_pole() {
    let half = 1.57079632679;
    for (equation, from, to, roots, poles) in [
        ("tan(x) = 1e9", "1", "2", vec![1.5707963257948966], vec![half]),
        ("tan(x) = -1e9", "1", "2", vec![1.5707963277948966], vec![half]),
        ("sec(x) = 1e12", "1", "2", vec![1.5707963267938966], vec![half]),
        ("1/(x-1.3) = 1e9", "", "", vec![1.300000001], vec![1.3]),
        ("1/(x-5000.3) = 1e6", "", "", vec![5000.300001], vec![5000.3]),
        ("1/(x-1.3)^3 = 1e24", "", "", vec![1.30000001], vec![1.3]),
        // The sign is the same on both sides of these poles, so they are not listed.
        ("1/(x-1.3)^2 = 1e20", "", "", vec![1.2999999999, 1.3000000001], vec![]),
    ] {
        let o = scan_of(equation, from, to);
        near(&o, &roots);
        assert!(o.rejected.iter().map(|r| r.x).eq(poles) && o.rejected.iter().all(|r| r.reason == "pole"), "{equation}: {:?}", o.rejected);
    }
    // From -10 to 10 there are six poles, at odd multiples of pi/2, each with a root 1e-9 before it.
    let o = scan_of("tan(x) = 1e9", "", "");
    near(&o, &[-5.0, -3.0, -1.0, 1.0, 3.0, 5.0].map(|k| k * std::f64::consts::FRAC_PI_2 - 1e-9));
    // A turn is not a pole.
    assert_eq!(xs(&scan_of("x = 1000 + 5sin(x)", "", "")).len(), 3);
}

#[test]
fn from_and_to_are_numbers() {
    for text in ["abc", "x", "2x", "foo", "a b", "xsin(2)", "E", "ten"] {
        for (field, input) in [
            ("From", Input { equation: "x^2-2", from: text, to: "2", ..Input::default() }),
            ("To", Input { equation: "x^2-2", from: "0", to: text, ..Input::default() }),
            ("Start", Input { equation: "x^2-2", method: "newton", start: text, ..Input::default() }),
        ] {
            let e = solve(&input).unwrap_err();
            assert!(e.starts_with(&format!("{field}: “{text}” ")) && e.contains("It must be a number, such as 0, -2.5 or 2*pi.") && !e.contains("product") && !e.contains("variable"), "{e}");
        }
    }
    for text in ["1 2", "1=2", "2+", "5%"] {
        let e = ask("x^2-2", text, "2").unwrap_err();
        assert!(e.starts_with("From: ") && e.contains("a number, such as 0, -2.5 or 2*pi"), "{e}");
    }
    for text in ["-2.5", "-2*pi", "1e-3", "-5E2", "-sqrt(2)", "log_2(1/8)", "-e^2", "-PI"] {
        assert!(ask("x", text, "2").is_ok(), "{text}");
    }
}

/// By hand: x/x is 1 except at 0; tan(atan(x)) is x everywhere.
#[test]
fn identities_have_no_odd_values() {
    for (equation, hole) in [("x/x = 1", Some("x = 0")), ("x^2/x^2 = 1", Some("x = 0")), ("(x-1)/(x-1) = 1", Some("x = 1")), ("(x-x)/x^2", Some("x = 0")), ("tan(atan(x)) = x", None), ("(x*x-x*x)^5", None)] {
        for angle in ["degrees", "radians"] {
            let o = solve(&Input { equation, angle, ..Input::default() }).unwrap();
            assert!(o.roots.is_empty() && o.zero_stretches.len() == 1, "{equation}: {o:?}");
            let s = &o.zero_stretches[0];
            assert_eq!((s.from, s.to, s.meaning.contains("identity")), (-1e9, 1e9, true), "{equation}: {s:?}");
            assert_eq!(s.meaning.split("except at ").nth(1), hole.map(|h| format!("{h}, where f has no value")).as_deref(), "{equation}");
            assert_eq!(o.rejected.len(), usize::from(hole.is_some()), "{equation}: {o:?}");
        }
    }
    let o = solve(&Input { equation: "x/x = 1", method: "newton", start: "2", ..Input::default() }).unwrap();
    assert!(o.roots.is_empty() && noted(&o, "No single root"), "{o:?}");
    for equation in ["sin(x)/x = 1", "x/x = 1", "x^x = 1", "ln(x) - ln(x)", "x^2/x", "sqrt(x)^2 = x", "x/abs(x)", "1/x", "(x-1.3)^55", "e^x", "acosh(x*x + x/x) = 0.001"] {
        for o in [scan_of(equation, "", ""), scan_of(equation, "-1", "2")] {
            let all = everything(&o);
            assert!(!all.contains("e-32") && !all.contains("e-31"), "{equation}: {all}");
        }
    }
}

/// The answer as the chat and as the page get it.
fn everything(o: &Outcome) -> String {
    format!("{o:?} {}", o.report())
}

/// (x - r)^6 written out is hidden by rounding errors around r, and so is x^4/24 behind 1.
#[test]
fn flat_touching_roots_without_an_interval() {
    for (equation, root) in [
        ("x^6 - 6x^5 + 15x^4 - 20x^3 + 15x^2 - 6x + 1", 1.0),
        ("x^6 + 15x^4 + 15x^2 + 1 = 6x^5 + 20x^3 + 6x", 1.0),
        ("x^6 - 12x^5 + 60x^4 - 160x^3 + 240x^2 - 192x + 64", 2.0),
        ("x^6 + 18x^5 + 135x^4 + 540x^3 + 1215x^2 + 1458x + 729", -3.0),
        ("64x^6 - 192x^5 + 240x^4 - 160x^3 + 60x^2 - 12x + 1", 0.5),
        ("cos(x) = 1 - x^2/2", 0.0),
        ("cosh(x) = 1 + x^2/2", 0.0),
        ("e^x = 1 + x + x^2/2 + x^3/6", 0.0),
        ("81*x^4-9504*x^3+418176*x^2-8177664*x = -59969536", 88.0 / 3.0),
    ] {
        for (from, to) in [("", ""), ("-40", "40")] {
            let o = scan_of(equation, from, to);
            let found = o.roots.iter().any(|r| (r.x - root).abs() <= r.uncertainty.unwrap_or(1e-12 * root.abs()));
            let stretch = o.zero_stretches.iter().any(|z| (z.from..=z.to).contains(&root));
            assert!(found || stretch, "{equation} {from}: {:?} {:?}", o.roots, o.zero_stretches);
        }
    }
    // Just above the rounding errors nobody can tell, so x needs an uncertainty.
    for equation in [
        "x^6 - 6x^5 + 15x^4 - 20x^3 + 15x^2 - 6x + 1 = -1e-13",
        "x^4 - 4x^3 + 6x^2 - 4x + 1 = -1e-14",
        "x^6 - 12x^5 + 60x^4 - 160x^3 + 240x^2 - 192x + 64 = -1e-11",
        "x^6 - 6x^5 + 15x^4 - 20x^3 + 15x^2 - 6x + 1.0000000000001",
    ] {
        let o = scan_of(equation, "", "");
        assert!(o.roots.len() <= 1 && o.roots.iter().all(|r| r.uncertainty.is_some()), "{equation}: {:?}", o.roots);
    }
    // Close to zero, but clearly not zero, and noise without a valley.
    for equation in ["x^6 + 1e-9", "x^2 - 2x + 1.000001", "sin(x^x) + 2"] {
        assert!(scan_of(equation, "", "").roots.is_empty(), "{equation}");
    }
}

#[test]
fn whole_roots_with_15_digits() {
    assert_eq!(xs(&scan_of("x = 123456789012345", "0", "1e15")), [123456789012345.0]);
    assert_eq!(xs(&scan_of("x - 999999999999999", "0", "1e15")), [999999999999999.0]);
}
