use super::*;

fn at(expression: &str, variable: &str, order: u32, at: &str) -> Result<Outcome, String> {
    calculate(&Input { expression, variable, order, at })
}

fn d(expression: &str) -> String {
    at(expression, "", 1, "").unwrap_or_else(|e| panic!("{expression}: {e}")).derivative
}

fn error(expression: &str) -> String {
    match at(expression, "", 1, "") {
        Err(e) => e,
        Ok(o) => panic!("{expression} gives {}", o.derivative),
    }
}

/// The value of a text at x, without the simplifier.
fn value(text: &str, variable: &str, x: f64) -> f64 {
    let names = Names(vec![variable.into()]);
    parse::parse(text, &names, "Expression", false).unwrap().ast.value(&|_| Some((x, 0.0))).unwrap().0
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-10 * (1.0 + b.abs())
}

/// OpenStax, Calculus Volume 1, chapter 3: the examples and the answers to the checkpoints, as
/// printed there. Simplified forms differ, so both are compared at three points.
#[test]
fn openstax_chapter_3() {
    for (f, book) in [
        ("1/(3x^2+1)^2", "-12*x/(3*x^2+1)^3"),                                                     // example 3.48
        ("sin(x)^3", "3*sin(x)^2*cos(x)"),                                                          // example 3.49
        ("cos(5x^2)", "-10*x*sin(5*x^2)"),                                                          // example 3.52
        ("(2x+1)^5*(3x-2)^7", "10*(2*x+1)^4*(3*x-2)^7+21*(3*x-2)^6*(2*x+1)^5"),                     // example 3.54
        ("(x/(3x+2))^5", "10*x^4/(3*x+2)^6"),                                                       // example 3.58
        ("asin(2x^3)", "6*x^2/sqrt(1-4*x^6)"),                                                      // example 3.64
        ("atan(x^2)", "2*x/(1+x^4)"),                                                               // example 3.65
        ("x^2*asin(x)", "2*x*asin(x)+x^2/sqrt(1-x^2)"),                                             // example 3.66
        ("e^(tan(2x))", "2*e^(tan(2*x))*sec(2*x)^2"),                                               // example 3.74
        ("e^(x^2)/x", "e^(x^2)*(2*x^2-1)/x^2"),                                                     // example 3.75
        ("(2x^4+1)^tan(x)", "(2*x^4+1)^tan(x)*(sec(x)^2*ln(2*x^4+1)+8*x^3/(2*x^4+1)*tan(x))"),      // example 3.81
        ("x*sqrt(2x+1)/(e^x*sin(x)^3)", "x*sqrt(2*x+1)/(e^x*sin(x)^3)*(1/x+1/(2*x+1)-1-3*cot(x))"), // example 3.82
        ("(2x^3+2x-1)^4", "8*(3*x^2+1)*(2*x^3+2*x-1)^3"),                                           // checkpoint 3.34
        ("sin(7x+2)", "7*cos(7*x+2)"),                                                              // checkpoint 3.36
        ("x/(2x+3)^3", "(3-4*x)/(2*x+3)^4"),                                                        // checkpoint 3.37
        ("sin(x^3)^6", "18*x^2*sin(x^3)^5*cos(x^3)"),                                               // checkpoint 3.38
        ("sqrt(2x+1)", "(2*x+1)^(-1/2)"),                                                           // checkpoint 3.44
        ("acos(3x-1)", "-3/sqrt(6*x-9*x^2)"),                                                       // checkpoint 3.46
        ("x*e^(2x)", "e^(2*x)+2*x*e^(2*x)"),                                                        // checkpoint 3.50
        ("ln((3x+2)^5)", "15/(3*x+2)"),                                                             // checkpoint 3.52
        ("x^x", "x^x*(1+ln(x))"),                                                                   // checkpoint 3.54
        ("tan(x)^pi", "pi*tan(x)^(pi-1)*sec(x)^2"),                                                 // checkpoint 3.55
    ] {
        let ours = d(f);
        for x in [0.21, 0.4, 0.55] {
            assert!(close(value(&ours, "x", x), value(book, "x", x)), "{f}: {ours} at {x}");
        }
    }
}

/// Values printed in the same chapter.
#[test]
fn openstax_values() {
    for (f, order, point, exact, decimal) in [
        ("1/(3x-5)^2", 1, "2", "-6", -6.0),              // example 3.50
        ("sin(2t)+cos(3t)", 1, "pi/6", "-2", -2.0),      // example 3.56
        ("x^(2/3)", 1, "8", "1/3", 1.0 / 3.0),           // example 3.62
        ("atan(1/t)", 1, "1", "-1/2", -0.5),             // example 3.67
        ("log_2(3x+1)", 1, "1", "3/(4*ln(2))", 3.0 / 16f64.ln()), // example 3.80
        ("3^x", 1, "2", "9*ln(3)", 9.0 * 3f64.ln()),     // checkpoint 3.53
        ("(x^2-2)^3", 1, "-2", "-48", -48.0),            // checkpoint 3.35, y = -48x - 88
    ] {
        let p = at(f, "", order, point).unwrap().at.unwrap();
        assert_eq!(p.exact.as_deref(), Some(exact), "{f}");
        assert!(close(p.decimal.unwrap(), decimal), "{f}");
    }
    // Checkpoint 3.51: the population grows by 996 per day.
    assert_eq!(at("1000e^(0.3t)", "", 1, "4").unwrap().at.unwrap().decimal.unwrap().round(), 996.0);
    // Checkpoint 3.39: the acceleration for sin(4t).
    assert_eq!(at("sin(4t)", "t", 2, "").unwrap().derivative, "-16*sin(4*t)");
}

/// SymPy 1.14.0, `diff` and then `subs` and `N`.
#[test]
fn sympy_every_function() {
    for (f, order, point, expected) in [
        ("sin(x)", 1, "x = 1/2", 0.8775825618904),
        ("cos(x)", 1, "x = 1/2", -0.4794255386042),
        ("tan(x)", 1, "x = 1/2", 1.298446410410),
        ("sec(x)", 1, "x = 1/2", 0.6225083696593),
        ("csc(x)", 1, "x = 1/2", -3.818085550974),
        ("cot(x)", 1, "x = 1/2", -4.350685299340),
        ("asin(x)", 1, "x = 1/2", 1.154700538379),
        ("acos(x)", 1, "x = 1/2", -1.154700538379),
        ("atan(x)", 1, "x = 1/2", 0.8),
        ("acot(x)", 1, "x = 1/2", -0.8),
        ("sinh(x)", 1, "x = 1/2", 1.127625965206),
        ("cosh(x)", 1, "x = 1/2", 0.5210953054937),
        ("tanh(x)", 1, "x = 1/2", 0.7864477329659),
        ("sech(x)", 1, "x = 1/2", -0.4098142216647),
        ("csch(x)", 1, "x = 1/2", -4.152701801234),
        ("coth(x)", 1, "x = 1/2", -3.682694376831),
        ("asinh(x)", 1, "x = 1/2", 0.8944271909999),
        ("atanh(x)", 1, "x = 1/2", 1.333333333333),
        ("asech(x)", 1, "x = 1/2", -2.309401076758),
        ("acsch(x)", 1, "x = 1/2", -1.788854382000),
        ("asec(x)", 1, "x = 3", 0.1178511301978),
        ("acsc(x)", 1, "x = 3", -0.1178511301978),
        ("acosh(x)", 1, "x = 3", 0.3535533905933),
        ("acoth(x)", 1, "x = 3", -0.125),
        ("ln(x)", 1, "x = 3", 0.3333333333333),
        ("log10(x)", 1, "x = 3", 0.1447648273011),
        ("log2(x)", 1, "x = 3", 0.4808983469630),
        ("log_3(x)", 1, "x = 5", 0.1820478453254),
        ("cbrt(x)", 1, "x = 5", 0.1139983964451),
        ("exp(x)", 1, "x = 3", 20.08553692319),
        ("x^x", 3, "x = 2", 28.57418402505),
        ("2^x*x^5", 4, "x = 3", 32075.66832226),
        ("e^(sin(x))/(1+x^2)", 5, "x = 7/5", 0.08929210981936),
        ("tan(x)", 10, "x = 1/2", 1708757.762175),
        ("ln(1+x^2)*atan(x)", 6, "x = 1/2", 40.61010816335),
        ("sqrt(x+sqrt(x+1))", 3, "x = 3", 0.01834274512793),
        ("x^y*sin(x*y)", 2, "x = 3/2, y = 2/3", -0.1794109837167),
        ("(x^2+1)^(x*y)", 2, "x = 3/2, y = 2/3", 12.72128207483),
        ("sinh(x)^3/cosh(2*x)", 4, "x = 1/2", -3.310199297048),
        ("asin(x^2)*acos(x)", 3, "x = 1/2", -8.157827755652),
    ] {
        let v = at(f, "x", order, point).unwrap().at.unwrap().decimal.unwrap();
        assert!((v - expected).abs() <= 5e-12 * expected.abs(), "{f}: {v}, not {expected}");
    }
}

/// Short cases with one usual form; the derivatives are those of the tables in OpenStax,
/// Calculus Volume 1, 3.3, 3.5, 3.7 and 3.9, and SymPy 1.14.0 `simplify`.
#[test]
fn shown_forms() {
    for (f, expected) in [
        ("x^3*sin(x)", "x^3*cos(x) + 3*x^2*sin(x)"),
        ("5", "0"),
        ("x", "1"),
        ("-x^2", "-2*x"),
        ("1/x", "-1/x^2"),
        ("sqrt(x)", "1/(2*sqrt(x))"),
        ("2^x", "2^x*ln(2)"),
        ("tan(x)", "sec(x)^2"),
        ("sec(x)", "sec(x)*tan(x)"),
        ("ln(cos(x))", "-tan(x)"),
        ("ln(sec(x)+tan(x))", "sec(x)"),
        ("(x^2-1)/(x-1)", "1"),
        ("(x-1)/(x^2-1)", "-1/(x + 1)^2"),
        ("sin(x)/(1+cos(x))", "1/(cos(x) + 1)"),
        ("sin(x)^2+cos(x)^2", "0"),
        ("1/(1+1/x)", "1/(x + 1)^2"),
        ("atan((x+1)/(x-1))", "-1/(x^2 + 1)"),
        ("ln(x+sqrt(x^2+1))", "1/sqrt(x^2 + 1)"),
        ("x/sqrt(x^2+1)", "1/(x^2 + 1)^(3/2)"),
        ("ln(x^2*sin(x)/(2x+1))", "cot(x) - 2/(2*x + 1) + 2/x"),
        ("(x^2+1)*(x^3+2)", "5*x^4 + 3*x^2 + 4*x"),
        ("abs(x)", "abs(x)/x"),
        ("sqrt(x^2)", "abs(x)/x"),
        ("cosh(x)^2-sinh(x)^2", "0"),
        ("0.1x^2+0.2x", "0.2*x + 0.2"),
        ("x^0.5", "0.5/sqrt(x)"),
        ("a*x^2+b*x+c", "2*a*x + b"),
        ("sqrt(8)*x*sqrt(3)", "2*sqrt(6)"),
    ] {
        assert_eq!(d(f), expected, "{f}");
    }
}

#[test]
fn variables() {
    let r = at("x^2*y + sin(x*y)", "y", 1, "x=2, y=0").unwrap();
    assert_eq!((r.derivative.as_str(), r.notation.as_str()), ("x^2 + x*cos(x*y)", "∂f/∂y"));
    assert_eq!(r.at.unwrap().exact.as_deref(), Some("6"));
    let r = at("a*x^2", "", 2, "3").unwrap();
    assert_eq!((r.derivative.as_str(), r.notation.as_str()), ("2*a", "∂^2f/∂x^2"));
    assert!(r.notes[0].contains("derivative with respect to x. a is treated as constant."), "{:?}", r.notes);
    let p = at("a*x^2", "x", 1, "3").unwrap().at.unwrap();
    assert_eq!((p.exact.as_deref(), p.decimal), (Some("6*a"), None));
    assert_eq!(at("x2^2+3x2", "x2", 1, "").unwrap().derivative, "2*x2 + 3");
    assert_eq!(at("x_1*x_2", "x_1", 1, "").unwrap().derivative, "x_2");
    assert_eq!(at("é^2*θ", "é", 1, "").unwrap().derivative, "2*é*θ");
    assert_eq!(at("theta^2", "", 1, "").unwrap().variable, "theta");
    assert_eq!(at("x^4", "", 5, "").unwrap().derivative, "0");
    assert_eq!(at("x^4", "", 4, "").unwrap().all_orders, ["4*x^3", "12*x^2", "24*x", "24"]);
    assert_eq!(at("x^4", "", 4, "").unwrap().notation, "f^(4)(x)");
    for (f, v, order, point, message) in [
        ("a*t", "", 1, "", "Variable: missing. The expression has a and t."),
        ("x*y", "x, y", 1, "", "more than one"),
        ("X^2", "x", 1, "", "Capital and small letters are different"),
        ("x^2", "e", 1, "", "e is a constant"),
        ("x^2", "sin", 1, "", "is a function"),
        ("x^2", "2", 1, "", "not a name"),
        ("x^2", "x", 0, "", "Order: must be a whole number from 1 to 10."),
        ("x^2", "x", 11, "", "Order: must be a whole number from 1 to 10."),
        ("x^2", "x", 1, "X=2", "Capital and small letters are different"),
        ("x^2", "x", 1, "a", "contains the letter a"),
        ("x^2", "x", 1, "x=1, x=2", "has two values"),
        ("x^2", "x", 1, "1/0", "divides by zero"),
        ("x^2", "x", 1, "x=", "a value is missing"),
        ("f(t) = x^2", "", 1, "", "the function is given with t, but the expression has x"),
    ] {
        let e = at(f, v, order, point).unwrap_err();
        assert!(e.contains(message), "{f}: {e}");
    }
}

/// What a person could mean in two ways: refused, with both ways to write it.
#[test]
fn two_readings_are_refused() {
    for (f, message) in [
        ("log(x)", "ln(x) for the natural logarithm, log10(x) for base 10"),
        ("log(x, 2)", "log_2(x)"),
        ("xy", "For a product, write x*y"),
        ("aB*x", "For a product, write a*B"),
        ("x2", "Write x^2 for a power, 2*x for a product, or x_2 for a name"),
        ("ex", "Write e^x for a power or e*x for a product"),
        ("xsin(x)", "x*sin(...)"),
        ("sinx", "sin(x)"),
        ("e^2x", "Write e^(2*x) or e^2*x"),
        ("e^-2x", "Write e^(-2*x) or e^(-2)*x"),
        ("x^2y", "Write x^(2*y) or x^2*y"),
        ("1/2x", "(a/2)*b or a/(2*b)"),
        ("x/2(x+1)", "(a/2)*b or a/(2*b)"),
        ("x^1/2", "Write ^(1/2) for the root"),
        ("-x^-1/2", "Write ^(-1/2) for the root"),
        ("sin^-1(x)", "Write asin(x) for the inverse function or 1/sin(x)"),
        ("sin⁻¹(x)", "Write asin(x) for the inverse function or 1/sin(x)"),
        ("sin x^2", "needs brackets"),
        ("sin x/2", "needs brackets"),
        ("√2x", "needs brackets"),
        ("1,500x", "could be 1500 or 1.500"),
        ("0,5x", "such as 0.5"),
        ("2e-3x", "2*10^(-3) or 2*e - 3"),
        ("e(x)", "e^(x) for a power or e*(x) for a product"),
        ("y(x)", "unknown function or a product"),
        ("f(x+1)", "unknown function or a product"),
        ("2 1/2 x", "not clear"),
        ("x^2+y^2=1", "implicit differentiation is not supported"),
        ("y = x*y", "on both sides"),
        ("d/dx x^2", "without d/dx"),
        ("x^2'", "set the order to 2"),
        ("|x|x|", "abs(x)"),
    ] {
        let e = error(f);
        assert!(e.contains(message), "{f}: {e}");
    }
    for (point, message) in [("1,5", "Write decimals with a point"), ("x=1,500", "thousands separators"), ("1, 2", "write x = 1, y = 2"), ("30°", "pi/6")] {
        let e = at("x^2*y", "x", 1, point).unwrap_err();
        assert!(e.contains(message), "{point}: {e}");
    }
}

/// One usual reading: accepted, and a note says which.
#[test]
fn readings_with_a_note() {
    for (f, expected, note) in [
        ("-x^2", "-2*x", "-x^2 is read as -(x^2)"),
        ("x^2^3", "8*x^7", "a^b^c is read as a^(b^c)"),
        ("x^2/3", "2*x/3", "For the power 2/3, write ^(2/3)"),
        ("sin^2(x)", "2*cos(x)*sin(x)", "is read as sin(x)^2"),
        ("sin 2x", "2*cos(2*x)", "sin 2x is read as sin(2*x)"),
        ("x(x+1)", "2*x + 1", "Multiplication signs were added"),
        ("2e3x", "2000", "2e3 is read as 2*10^3"),
        ("1.500x", "1.5", "not as 1500"),
        ("E*x", "E", "For 2.71828..., write e"),
        ("i*x", "i", "square root of -1"),
        ("asin(x)", "1/sqrt(1 - x^2)", "not a times sin"),
        ("X*x", "X", "two different variables"),
        ("x = t^2", "2*t", "name of the function"),
    ] {
        let r = at(f, "", 1, "").unwrap();
        assert_eq!(r.derivative, expected, "{f}");
        assert!(r.notes.iter().any(|n| n.contains(note)), "{f}: {:?}", r.notes);
    }
    // No note where there is nothing to say.
    for f in ["2x^2 + 3x", "f(x) = x^2", "y = x^2", "arcsin(x)", "g*0 + x^2/2 - g*0", "√x"] {
        let r = at(f, "x", 1, "").unwrap();
        assert!(r.notes.iter().all(|n| n.contains("constant")), "{f}: {:?}", r.notes);
    }
}

#[test]
fn points() {
    let point = |f: &str, order: u32, p: &str| at(f, "x", order, p).unwrap();
    let problem = |f: &str, p: &str| {
        let a = point(f, 1, p).at.unwrap();
        assert!(a.exact.is_none() && a.decimal.is_none(), "{f}: {a:?}");
        a.problem.unwrap()
    };
    // The simplified derivative has a value there, but the function has none.
    assert!(problem("ln(x)", "-1").contains("ln(-1) is not a real number"));
    assert!(problem("x^2/x", "0").contains("divides by zero"));
    assert!(problem("tan(x)", "pi/2").contains("no value"));
    assert!(problem("asin(x)", "2").contains("from -1 to 1"));
    assert!(problem("x^x", "-2").contains("not next to it"));
    // A corner and a vertical tangent.
    for f in ["abs(x)", "x^(1/3)", "sqrt(x)", "abs(x^2 - x)"] {
        assert!(problem(f, "0").contains("The derivative has no value"), "{f}");
    }
    let a = point("x*abs(x)", 1, "0").at.unwrap();
    assert_eq!((a.exact.as_deref(), a.decimal, a.function), (Some("0"), Some(0.0), Some(0.0)));
    // A higher derivative needs all lower ones at that point, even if its formula is 0.
    for (f, order, p) in [("abs(x)", 2, "0"), ("abs(x)", 3, "0"), ("abs(x-1)", 2, "1"), ("sqrt(x^2)", 2, "0"), ("x*abs(x)", 3, "0")] {
        let a = point(f, order, p).at.unwrap();
        assert!(a.exact.is_none() && a.decimal.is_none() && a.problem.is_some_and(|p| p.contains("so the higher ones have none")), "{f}");
    }
    assert_eq!(point("abs(x)", 2, "3").at.unwrap().exact.as_deref(), Some("0"));
    assert_eq!(point("x^5", 4, "0").at.unwrap().exact.as_deref(), Some("0"));
    assert!(point("x^(3/2)", 1, "0").notes.iter().any(|n| n.contains("derivative from above")));
    // Real roots of negative numbers: (-8)^(1/3) = -2, so the slope is 1/(3*4).
    let r = point("x^(1/3)", 1, "-8");
    assert_eq!(r.at.unwrap().exact.as_deref(), Some("1/12"));
    assert!(r.notes.iter().any(|n| n.contains("real root")));
    // No noise: sin(pi) is 1.2e-16 in floating-point numbers.
    let a = point("sin(x)", 1, "pi").at.unwrap();
    assert_eq!((a.decimal, a.function), (Some(-1.0), Some(0.0)));
    assert_eq!(point("0.1x^3", 1, "0.1").at.unwrap().decimal, Some(0.003));
    // (1 - cos(x))/x^2 is flat at 0; floating-point numbers give nothing useful near it.
    let r = point("(1-cos(x))/x^2", 1, "1e-8");
    assert_eq!(r.at.unwrap().decimal, None);
    assert!(r.notes.iter().any(|n| n.contains("digits cancel")));
    // Too large for a decimal.
    assert_eq!(point("e^x", 1, "1000").at.unwrap().exact.as_deref(), Some("e^1000"));
}

#[test]
fn steps() {
    let r = at("x^3*sin(2x)", "", 1, "").unwrap();
    assert_eq!(
        r.steps,
        [
            "Power rule: d/dx [x^3] = 3*x^2",
            "Constant multiple rule with x' = 1: d/dx [2*x] = 2",
            "Chain rule and derivative of sin, sin(u)' = cos(u)*u', u = 2*x: d/dx [sin(2*x)] = 2*cos(2*x)",
            "Product rule, (u*v)' = u'*v + u*v': d/dx [x^3*sin(2*x)] = 2*x^3*cos(2*x) + 3*x^2*sin(2*x)",
        ]
    );
    for (f, rule) in [("x/(x+1)", "Quotient rule"), ("1/sin(x)", "Reciprocal rule"), ("x^x", "General power rule"), ("3^x", "Exponential rule"), ("x+x^2", "Sum rule"), ("(x+1)^5", "Power rule with the chain rule, u = x + 1"), ("7", "Constant rule")] {
        assert!(at(f, "", 1, "").unwrap().steps.iter().any(|s| s.starts_with(rule)), "{f}");
    }
    // Every step is a derivative by itself: compared with a difference quotient.
    for f in ["x*sqrt(2x+1)/(e^x*sin(x)^3)", "(2x^4+1)^tan(x)", "ln(x^2*sin(x)/(2x+1))", "atan(x)/x^2 - |x - 3|^3", "log2(x)*cbrt(x)*5^(1-x)"] {
        for s in at(f, "", 1, "").unwrap().steps {
            let Some((a, b)) = s.split_once("d/dx [").and_then(|(_, s)| s.split_once("] = ")) else { continue };
            let (x, h) = (0.7, 1e-5);
            let slope = (value(a, "x", x + h) - value(a, "x", x - h)) / (2.0 * h);
            assert!((slope - value(b, "x", x)).abs() < 1e-6 * (1.0 + slope.abs()), "{f}: {s}");
        }
    }
}

/// A result can be typed in again.
#[test]
fn results_can_be_entered() {
    for f in ["x*sqrt(2x+1)/(e^x*sin(x)^3)", "-2/x^3 - x^(-n)", "6.626e34*x^2.5", "acsch(x^2)", "(1-x)^(1/3)/pi^x", "-3*x*e^(-x^2/2)", "log_b(x)*theta"] {
        let text = at(f, "x", 1, "").unwrap().derivative;
        let again = parse::parse(&text, &Names::default(), "Expression", false).unwrap();
        assert_eq!(again.ast.text(), text);
    }
}

#[test]
fn limits() {
    assert!(at("", "", 1, "").unwrap_err().contains("missing"));
    assert!(at(" \n", "", 1, "").unwrap_err().contains("missing"));
    let sum = |n: usize| "x".to_string() + &"+x".repeat(n);
    assert_eq!(d(&sum(249)), "250");
    assert!(error(&"é".repeat(501)).contains("At most 500 characters"));
    assert!(error(&"x".repeat(100_000)).contains("At most 500 characters"));
    assert!(at("x", "x", 1, &"1".repeat(501)).unwrap_err().contains("At most 500 characters"));
    let nested = |n: usize| "sin(".repeat(n) + "x" + &")".repeat(n);
    assert!(d(&nested(MAX_NESTING)).starts_with("cos("));
    assert!(error(&nested(MAX_NESTING + 1)).contains("more than 40 levels"));
    assert!(error(&("-".repeat(100) + "x")).contains("more than 40 levels"));
    assert_eq!(d(&("1".repeat(30) + "x")), "1".repeat(30));
    assert!(error(&("1".repeat(31) + "x")).contains("at most 30 digits"));
    assert!(error("1e101*x").contains("at most 100"));
    let e = at("sin(x)^sin(x)", "", 10, "").unwrap_err();
    assert!(e.starts_with("Order: derivative ") && e.contains("at most 5000 characters"), "{e}");
    let fits: u32 = e.split("Set the order to ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    assert!(at("sin(x)^sin(x)", "", fits, "").unwrap().derivative.len() <= MAX_RESULT);
    assert!(at("2^(10^30)*x", "", 1, "").unwrap_err().contains("too large"));
    for f in ["1/0", "0^x", "sqrt(-1)*x", "ln(0)+x", "x/(1-1)"] {
        assert!(error(f).contains("no derivative with real numbers"), "{f}");
    }
    let r = at(&"sin(x)*".repeat(60).trim_end_matches('*').replace("sin(x)*sin(x)", "sin(x)*cos(x)"), "", 1, "").unwrap();
    assert_eq!(r.steps.len(), MAX_STEPS);
    assert!(r.notes.iter().any(|n| n.contains("more steps are not shown")));
}

/// Nothing a visitor types may panic, also not cut in the middle.
#[test]
fn odd_text() {
    let texts = ["f(x) = é^2·√x ÷ |x−1|³", "x²³⁻¹", "log_é(x)", "log_(x)", "_x", "x__", "x_", "𝑥^2", "İ+ß", "sin²⁻(x)", "(((", "|||", "^^", "1.2.3", "1e", "1e+", "e^", "√", "π(π)π", "a=b=c", "=x", "x=", "f(=x", "x/0", "0^0", "(-8)^(1/3)*x", "()", "x\u{301}", "\u{0}", "5e5e5", "..", ".5x", "5.x"];
    for t in texts {
        let ends: Vec<usize> = t.char_indices().map(|(i, _)| i).chain([t.len()]).collect();
        for (i, a) in ends.iter().enumerate() {
            for b in &ends[i..] {
                let part = &t[*a..*b];
                for input in [Input { expression: part, variable: "", order: 2, at: "x=1" }, Input { expression: "x^2", variable: part, order: 1, at: "" }, Input { expression: "x^2", variable: "x", order: 1, at: part }] {
                    if let Ok(o) = calculate(&input) {
                        assert!(!o.report().is_empty());
                    }
                }
            }
        }
    }
}
