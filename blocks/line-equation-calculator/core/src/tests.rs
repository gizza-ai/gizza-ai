use super::*;

fn solve_with(set: impl FnOnce(&mut Input<'static>)) -> Result<Answer, String> {
    let mut input = Input::default();
    set(&mut input);
    calculate(&input)
}

fn two(p: &'static str, q: &'static str) -> Answer {
    solve_with(|i| (i.point, i.point2) = (p, q)).unwrap()
}

fn sloped(p: &'static str, m: &'static str) -> Answer {
    solve_with(|i| (i.point, i.slope) = (p, m)).unwrap()
}

fn typed(equation: &str) -> Result<Answer, String> {
    calculate(&Input { equation, ..Input::default() })
}

fn has_note(a: &Answer, text: &str) {
    assert!(a.notes.iter().any(|n| n.contains(text)), "{text}: {:?}", a.notes);
}

fn some(s: &str) -> Option<String> {
    Some(s.into())
}

/// OpenStax College Algebra, section 2.2 "Linear Equations in One Variable", worked examples.
#[test]
fn openstax_2_2() {
    // Example 8: the slope through (2, -1) and (-5, 3) is -4/7.
    assert_eq!(two("(2, -1)", "(-5, 3)").slope, some("-4/7"));
    // Example 9: y = -3/4 x - 4 has slope -3/4 and y-intercept -4.
    let a = typed("y = -3/4 x - 4").unwrap();
    assert_eq!((a.slope, a.y_intercept), (some("-3/4"), some("-4")));
    // Example 10: slope -3 through (4, 8) is y = -3x + 20.
    assert_eq!(sloped("(4, 8)", "-3").equation, "y = -3x + 20");
    // Example 11: (3, 4) and (0, -3) give y = 7/3 x - 3.
    assert_eq!(two("(3, 4)", "(0, -3)").equation, "y = (7/3)x - 3");
    // Example 12: slope -6 through (1/4, -2) is 12x + 2y = -1 in standard form.
    assert_eq!(sloped("(1/4, -2)", "-6").standard, "12x + 2y = -1");
    // Example 13: (1, -3) and (1, 4) give the vertical line x = 1.
    let a = two("(1, -3)", "(1, 4)");
    assert_eq!((a.equation.as_str(), a.slope, a.slope_intercept, a.point_slope), ("x = 1", None, None, None));
    // Example 14: 3y = -4x + 3 and 3x - 4y = 8 have the slopes -4/3 and 3/4.
    assert_eq!(typed("3y = -4x + 3").unwrap().slope, some("-4/3"));
    assert_eq!(typed("3x - 4y = 8").unwrap().slope, some("3/4"));
    // Example 15: parallel to 5x + 3y = 1 through (3, 5): y = -5/3 x + 10.
    let a = solve_with(|i| (i.equation, i.through) = ("5x + 3y = 1", "(3, 5)")).unwrap();
    assert_eq!(a.parallel.unwrap().equation, "y = -(5/3)x + 10");
    // Example 16: perpendicular to 5x - 3y + 4 = 0 through (-4, 1): y = -3/5 x - 7/5.
    let a = solve_with(|i| (i.equation, i.through) = ("5x - 3y + 4 = 0", "(-4, 1)")).unwrap();
    assert_eq!(a.perpendicular.unwrap().equation, "y = -(3/5)x - 7/5");
    // The text on horizontal lines: (-2, -2) and (5, -2) give y = -2.
    let a = two("(-2, -2)", "(5, -2)");
    assert_eq!((a.equation.as_str(), a.slope, a.x_intercept), ("y = -2", some("0"), None));
}

/// OpenStax College Algebra, section 4.1 "Linear Functions", worked examples.
#[test]
fn openstax_4_1() {
    // Example 3: (3, -2) and (8, 1) have the slope 3/5, or 0.6. Example 7: y = 3/5 x - 19/5.
    let a = two("(3, -2)", "(8, 1)");
    assert_eq!((a.equation.as_str(), a.slope_decimal), ("y = (3/5)x - 19/5", some("0.6")));
    // Example 5: (0, 2) and (-2, -4) give y = 3x + 2.
    assert_eq!(two("(0, 2)", "(-2, -4)").equation, "y = 3x + 2");
    // Example 9: (3, 760) and (5, 920) give 80n + 520.
    assert_eq!(two("(3, 760)", "(5, 920)").equation, "y = 80x + 520");
}

/// Worked examples printed by other calculators, read on 2026-12-31.
#[test]
fn other_calculators() {
    // calculatorsoup.com, slope calculator: (2, 3) and (7, -9).
    let a = two("(2, 3)", "(7, -9)");
    assert_eq!((a.slope, a.slope_decimal), (some("-12/5"), some("-2.4")));
    assert_eq!((a.equation.as_str(), a.standard.as_str()), ("y = -(12/5)x + 39/5", "12x + 5y = 39"));
    assert_eq!(a.equation_decimal, some("y = -2.4x + 7.8"));
    assert_eq!((a.x_intercept, a.x_intercept_decimal), (some("13/4"), some("3.25")));
    // The same page: 6x - 2y = 12 has slope 3 and y-intercept -6.
    assert_eq!(typed("6x - 2y = 12").unwrap().equation, "y = 3x - 6");
    // inchcalculator.com: (1, 3) and (2, 5), 63.435 degrees, distance 2.236, x-intercept -0.5.
    let a = two("(1, 3)", "(2, 5)");
    assert_eq!((a.equation.as_str(), a.point_slope.as_deref(), a.standard.as_str()), ("y = 2x + 1", Some("y - 3 = 2(x - 1)"), "2x - y = -1"));
    assert!(a.angle_degrees.starts_with("63.4349"), "{}", a.angle_degrees);
    assert_eq!((a.distance, a.x_intercept_decimal), (some("√5"), some("-0.5")));
    assert!(a.distance_decimal.unwrap().starts_with("2.236"));
    // calculator.net: (3, 4) and (6, 8), slope 4/3, distance 5, 53.13 degrees.
    let a = two("(3, 4)", "(6, 8)");
    assert_eq!((a.slope, a.distance), (some("4/3"), some("5")));
    assert!(a.angle_degrees.starts_with("53.13"));
    // omnicalculator.com: (1, 5) and (7, 6), y = 0.16667x + 4.83333.
    let a = two("(1, 5)", "(7, 6)");
    assert_eq!(a.equation, "y = (1/6)x + 29/6");
    assert_eq!(a.equation_decimal, some("y ≈ 0.1666666667x + 4.833333333"));
}

/// Random points. Expected values from Python 3 (fractions.Fraction and decimal), which built the
/// standard form from (y1 - y2)x + (x2 - x1)y = x2*y1 - x1*y2 and the rest from that, so by
/// another way than this crate: points, slope, y-intercept, x-intercept, [A, B, C], distance.
#[test]
fn python_fractions() {
    #[allow(clippy::type_complexity)]
    let rows: [(&str, &str, &str, &str, &str, [i64; 3], f64); 12] = [
        ("(21/2, -26)", "(-3/4, 32)", "-232/45", "422/15", "633/116", [232, 45, 1266], 5.908098256e1),
        ("(7/2, -18)", "(-45, -27/5)", "-126/485", "-8289/485", "-921/14", [126, 485, -8289], 5.010997905e1),
        ("(1/2, 14/3)", "(58/5, 6)", "40/333", "1534/333", "-767/20", [40, -333, -1534], 1.117979328e1),
        ("(7/2, 41)", "(40/9, 26)", "-270/17", "1642/17", "821/135", [270, 17, 1642], 1.502970310e1),
        ("(-41/12, -59/7)", "(-37/3, -13/5)", "-2448/3745", "-39929/3745", "-39929/2448", [2448, 3745, -39929], 1.065266114e1),
        ("(-20, 3)", "(-11, -54)", "-19/3", "-371/3", "-371/19", [19, 3, -371], 5.770615219e1),
        ("(4, -25/4)", "(-36, -7/3)", "-47/480", "-703/120", "-2812/47", [47, 480, -2812], 4.019129605e1),
        ("(-58, 59/12)", "(47/2, -32/9)", "-305/2934", "-6529/5868", "-6529/610", [610, 5868, -6529], 8.193917591e1),
        ("(-31, -19/3)", "(-47/12, 37/2)", "298/325", "21539/975", "-21539/894", [894, -975, -21539], 3.674508660e1),
        ("(-1/5, -58/5)", "(10, 3)", "73/51", "-577/51", "577/73", [73, -51, 577], 1.781010949e1),
        ("(-23/4, -13/4)", "(-26, 3/2)", "-19/81", "-745/162", "-745/38", [38, 162, -745], 2.079963942e1),
        ("(46/9, 23)", "(-36, -52/5)", "1503/1850", "17434/925", "-34868/1503", [1503, -1850, -34868], 5.296870262e1),
    ];
    for (p, q, m, y, x, [a, b, c], d) in rows {
        let r = two(p, q);
        assert_eq!((r.slope.as_deref(), r.y_intercept.as_deref(), r.x_intercept.as_deref()), (Some(m), Some(y), Some(x)), "{p} {q}");
        assert_eq!(r.standard, format!("{a}x {} {}y = {c}", if b < 0 { '-' } else { '+' }, b.abs()));
        let distance: f64 = r.distance_decimal.unwrap().parse().unwrap();
        assert!((distance / d - 1.0).abs() < 1e-9, "{p} {q}: {distance}");
        // Every printed form is the same line when it is typed.
        for text in [r.equation, r.standard, r.point_slope.unwrap()] {
            let again = typed(&text).unwrap();
            assert_eq!((again.slope.as_deref(), again.y_intercept.as_deref()), (Some(m), Some(y)), "{text}");
        }
    }
}

#[test]
fn printed_forms_are_tidy() {
    // By hand: slope 1, -1, 0; intercept 0; points on the axes; negative coordinates.
    for (p, m, equation, point_slope, standard) in [
        ("(2, 3)", "1", "y = x + 1", "y - 3 = x - 2", "x - y = -1"),
        ("(-2, -3)", "-1", "y = -x - 5", "y + 3 = -(x + 2)", "x + y = -5"),
        ("(0, 0)", "-1", "y = -x", "y = -x", "x + y = 0"),
        ("(4, 5/3)", "0", "y = 5/3", "y - 5/3 = 0", "3y = 5"),
        ("(0, -2)", "-4/7", "y = -(4/7)x - 2", "y + 2 = -(4/7)x", "4x + 7y = -14"),
        ("(1/2, 0)", "2", "y = 2x - 1", "y = 2(x - 1/2)", "2x - y = 1"),
        ("(-0, 4)", "-0", "y = 4", "y - 4 = 0", "y = 4"),
    ] {
        let a = sloped(p, m);
        assert_eq!((a.equation.as_str(), a.point_slope.as_deref(), a.standard.as_str()), (equation, Some(point_slope), standard));
    }
    let a = sloped("(5/2, 1)", "undefined");
    assert_eq!((a.equation.as_str(), a.standard.as_str(), a.angle_degrees.as_str()), ("x = 5/2", "2x = 5", "90"));
}

#[test]
fn angle_and_inclination() {
    // tan 45 = 1, tan 135 = -1, tan 60 = 1.7320508...
    for (m, angle, inclination) in [("1", "45", "45"), ("-1", "-45", "135"), ("0", "0", "0"), ("vertical", "90", "90")] {
        let a = sloped("(1, 1)", m);
        assert_eq!((a.angle_degrees.as_str(), a.inclination_degrees.as_str()), (angle, inclination));
        assert!(a.notes.is_empty());
    }
    assert!(sloped("(1, 1)", "1.7320508075688773").angle_degrees.starts_with("60"));
    has_note(&sloped("(1, 1)", "1e19"), "not exactly vertical");
    has_note(&sloped("(1, 1)", "-1e-19"), "not exactly vertical or horizontal");
}

#[test]
fn distance_and_midpoint() {
    // By hand: 3² + 6² = 45 = 9 × 5; (1/2)² + 1² = 5/4; 1/2 + 1/2 on both axes; 2 × 10007² has a prime above the search limit.
    for (p, q, exact, middle) in [
        ("(0, 0)", "(3, 6)", "3√5", "(3/2, 3)"),
        ("(0, 0)", "(1/2, 1)", "(√5)/2", "(1/4, 1/2)"),
        ("(0, 0)", "(1/3, 1/3)", "(√2)/3", "(1/6, 1/6)"),
        ("(-1, 0)", "(1/2, 2)", "5/2", "(-1/4, 1)"),
        ("(0, 0)", "(10007, 10007)", "10007√2", "(10007/2, 10007/2)"),
    ] {
        let a = two(p, q);
        assert_eq!((a.distance.as_deref(), a.midpoint.as_deref()), (Some(exact), Some(middle)));
    }
    // 1e38 + 1 cannot be shown to be free of squares quickly; the decimal is always there.
    let a = two("(0, 0)", "(9999999999999999999, 1)");
    assert_eq!((a.distance, a.distance_decimal), (None, some("9999999999999999999")));
}

/// Distances have the same format as the other decimals. Expected values: Python 3, decimal, 60 digits.
#[test]
fn distance_decimal_keeps_the_whole_part() {
    for (p, q, expected) in [
        // 17459426538829296123.97...: 12345678901234567889 × √2.
        ("(12345678901234567890, 1)", "(1, 12345678901234567890)", "17459426538829296124"),
        // √10 = 3.16227766016...: the last zero is significant, as in 1.500000000 for a rounded value.
        ("(0, 0)", "(1, 3)", "3.162277660"),
        // √2 / 10^7 and √2 / 10^19: an exponent only below 1e-15, as for a slope.
        ("(0, 0)", "(1e-7, 1e-7)", "0.0000001414213562"),
        ("(0, 0)", "(1e-19, 1e-19)", "1.414213562e-19"),
    ] {
        assert_eq!(two(p, q).distance_decimal, some(expected), "{p} {q}");
    }
}

/// A y-intercept of 5 is often written as the point (0, 5) (OpenStax College Algebra 2.2 and 4.1),
/// so a comma in such a group is never a decimal comma.
#[test]
fn a_point_is_not_a_number() {
    for b in ["(0,5)", "(0,3)", "(0, 5)", "(0 ,5)", "(0,-2)", "(0;5)", "[0,5]", "((0,5))", "-(0,5)", "(-0,5)", "(1/2,5)", "(0,5-2)", "(0,5/3)", "(0,1.5)", "(0,500)", "(0,1234.5)", "(1,500)", "(1,234.5)", "(0,5"] {
        for with_slope in [true, false] {
            let (point, slope) = if with_slope { ("", "1") } else { ("(1, 2)", "") };
            let e = calculate(&Input { intercept: b, slope, point, ..Input::default() }).unwrap_err();
            assert!(e.contains("Enter only the y value: 5 for (0, 5)."), "{b}: {e}");
        }
    }
    for m in ["(1,2)", "-(1,2)", "(1,2)/3", "2*(1,2)", "(1/2,5)", "(1,5-2)"] {
        let e = calculate(&Input { slope: m, intercept: "0", ..Input::default() }).unwrap_err();
        assert!(e.contains("could be a point"), "{m}: {e}");
    }
    for e in ["y = x + (0,5)", "y = (1,2)x", "y = 2(0,5)", "(0,5) = y - x"] {
        assert!(typed(e).unwrap_err().contains("could be a point"), "{e}");
    }
    assert!(sloped_error("((1,5); 2)").contains("could be a point"));
    // What the user means, by hand: y = x + 5, and y = x + 1/2 for the decimal 0,5 without parentheses.
    assert_eq!(solve_with(|i| (i.slope, i.intercept) = ("1", "(5)")).unwrap().equation, "y = x + 5");
    let a = solve_with(|i| (i.slope, i.intercept) = ("1", "0,5")).unwrap();
    assert_eq!(a.equation, "y = x + 1/2");
    has_note(&a, "“0,5” was read as the decimal 0.5.");
    // Decimal commas in calculations: (3.5 - 2)/3 = 1/2, 1.5 × 2.5 = 15/4, y = 2.5 + 3(x - 1.5) = 3x - 2.
    for (m, expected) in [("(3,5-2)/(4-1)", "1/2"), ("(1,5*2,5)", "15/4"), ("(1,234,567)", "1234567")] {
        assert_eq!(sloped("(1, 2)", m).slope, some(expected), "{m}");
    }
    let a = typed("y - 2,5 = 3(x - 1,5)").unwrap();
    assert_eq!(a.equation, "y = 3x - 2");
    has_note(&a, "“1,5” was read as the decimal 1.5.");
}

fn sloped_error(p: &'static str) -> String {
    solve_with(|i| (i.point, i.slope) = (p, "1")).unwrap_err()
}

/// NIST SP 811, 10.5.3, warns that a comma between groups of three digits is unclear, and 1,234.5
/// is such a number. The points follow by hand.
#[test]
fn a_thousands_comma_in_a_point_has_a_note() {
    for (p, read) in [
        ("1,234.5", "(1, 469/2)"),
        ("(1,234.5)", "(1, 469/2)"),
        ("-1,500", "(-1, 500)"),
        ("−1,500", "(-1, 500)"),
        ("+12,500", "(12, 500)"),
        ("1,500/3", "(1, 500/3)"),
        ("1/2,500", "(1/2, 500)"),
    ] {
        let a = sloped(p, "1");
        assert!(a.read_as.contains(&format!("through {read} with")), "{p}: {}", a.read_as);
        has_note(&a, "not as one number with a thousands comma");
    }
    for p in ["1, 234.5", "0,500", "1.5,500", "1234,500", "1,50", "1,5000", "1,2.345e0"] {
        let a = sloped(p, "1");
        assert!(!a.notes.iter().any(|n| n.contains("thousands comma")), "{p}: {:?}", a.notes);
    }
}

/// OpenStax College Algebra 3.1: the parentheses "do not indicate multiplication". y times x would not
/// be a line. By hand: x + y = 3 is y = -x + 3.
#[test]
fn function_notation() {
    for (equation, shown) in [("x + y(x) = 3", "“y(x)”"), ("x + Y ( X ) = 3", "“Y ( X )”"), ("y(x) = 3 - x", "“y(x)”")] {
        let a = typed(equation).unwrap();
        assert_eq!(a.equation, "y = -x + 3");
        has_note(&a, &format!("{shown} was read as y, a function of x, not as y times x."));
    }
    // No other letter can be a factor.
    let a = typed("f(x) = 3 - x").unwrap();
    assert_eq!((a.equation.as_str(), a.notes.len()), ("y = -x + 3", 0));
    assert!(typed("yx = 3").unwrap_err().contains("not a straight line"));
    assert!(typed("y*(x) = 3").unwrap_err().contains("not a straight line"));
    assert!(typed("f(x) + g(x) = 3").unwrap_err().contains("two functions, f(x) and g(x)"));
}

#[test]
fn every_way_to_give_the_line() {
    let expected = "y = (1/3)x + 5/3";
    assert_eq!(two("(1, 2)", "(4, 3)").equation, expected);
    assert_eq!(two("(1, 2) (4, 3)", "").equation, expected);
    assert_eq!(sloped("(1, 2)", "1/3").equation, expected);
    assert_eq!(solve_with(|i| (i.slope, i.intercept) = ("1/3", "5/3")).unwrap().equation, expected);
    assert_eq!(solve_with(|i| (i.point, i.intercept) = ("(1, 2)", "5/3")).unwrap().equation, expected);
    assert_eq!(solve_with(|i| (i.point2, i.slope) = ("(1, 2)", "1/3")).unwrap().equation, expected);
    for equation in ["x - 3y = -5", "y - 2 = 1/3(x - 1)", "f(x) = x/3 + 5/3", "3Y = X + 5", "x − 3·y + 5 = 0", "-x/5 + y/(5/3) = 1", "y=⅓x+1⅔", "y = 1/3 * x + 1 2/3"] {
        assert_eq!(typed(equation).unwrap().equation, expected, "{equation}");
    }
    for text in ["1,2", "1 2", "1; 2", "[1, 2]", " ( 1 , 2 ) ", "(2/2, 2.0)", "(1e0, 20e-1)", "(3-2, (5-1)/2)", "(+1, --2)"] {
        let a = calculate(&Input { point: text, slope: "1/3", ..Input::default() }).unwrap();
        assert_eq!((a.equation.as_str(), a.notes.len()), (expected, 0), "{text}");
    }
}

/// Input that a person could mean in two ways: refused with both readings, or read with a note.
#[test]
fn ambiguous_input() {
    let refused = |set: &dyn Fn(&mut Input<'static>), message: &str| {
        let mut input = Input::default();
        set(&mut input);
        let e = calculate(&input).unwrap_err();
        assert!(e.contains(message), "{e}");
    };
    // 1: thousands comma or decimal comma.
    refused(&|i| (i.point, i.slope) = ("(1, 2)", "1,500"), "could be 1500 or the decimal 1.500");
    refused(&|i| i.equation = "y = 2x + 1,500", "could be 1500 or the decimal 1.500");
    assert_eq!(typed("y = 1,234,567x").unwrap().slope, some("1234567"));
    // 2: decimal commas in a point.
    refused(&|i| (i.point, i.slope) = ("1,5, 2,5", "1"), "3 commas");
    let a = sloped("(1,5; 2,5)", "1");
    assert_eq!(a.equation, "y = x + 1");
    has_note(&a, "“1,5” was read as the decimal 1.5.");
    // 3: 1,500 as a point.
    let a = sloped("1,500", "0");
    assert_eq!(a.equation, "y = 500");
    has_note(&a, "not as one number with a thousands comma");
    // 4: (1, 1/2) or one and a half.
    refused(&|i| (i.point, i.slope) = ("1 1/2", "1"), "could be a point or a mixed number");
    has_note(&typed("y = 1 1/2 x").unwrap(), "mixed number");
    // 5: (1/2)x or 1/(2x).
    let a = typed("y = 1/2x + 3").unwrap();
    assert_eq!(a.slope, some("1/2"));
    has_note(&a, "“1/2x” was read as “1/2” times “x”.");
    refused(&|i| i.equation = "y = 1/2(4)x", "is not clear");
    refused(&|i| i.equation = "x/2y = 1", "is not clear");
    refused(&|i| i.equation = "y = 1/2/3x", "is not clear");
    // 6: no slope is zero or undefined.
    refused(&|i| (i.point, i.slope) = ("(1, 2)", "none"), "Enter 0 for a horizontal line or undefined for a vertical line");
    // 7: x between numbers is a variable or a multiplication sign.
    refused(&|i| i.equation = "y = 2 x 3", "a sign is missing");
    // 8: 1.500 is 1.5 or 1500.
    has_note(&typed("y = 1.500x").unwrap(), "not as 1500");
    // 9: 0.333 is itself or 1/3.
    let a = sloped("(0, 0)", "0.333");
    assert_eq!(a.slope, some("333/1000"));
    has_note(&a, "enter the fraction");
    has_note(&sloped("(0, 0)", "-0.6667"), "enter the fraction");
    // 10: an equation without y or without =.
    let a = typed("3x + 2 = 8").unwrap();
    assert_eq!(a.equation, "x = 2");
    has_note(&a, "has no y");
    has_note(&typed("2x + 3").unwrap(), "no = sign");
    refused(&|i| i.equation = "2x + 3y", "needs an = sign");
    // 11: a point that is not on the line may be meant for the parallel line.
    refused(&|i| (i.equation, i.point) = ("5x + 3y = 1", "(3, 5)"), "enter it in \"through\"");
}

#[test]
fn errors() {
    for (set, message) in [
        (["", "", "", "", "", ""], "Enter two points"),
        (["(1, 2)", "(1, 2.0)", "", "", "", ""], "Both points are (1, 2)"),
        (["(1, 2)", "", "", "", "", ""], "Add \"point2\", \"slope\" or \"intercept\""),
        (["", "", "2", "", "", ""], "Only a slope"),
        (["", "", "", "2", "", ""], "Only an intercept"),
        (["", "", "", "", "", "(1, 1)"], "Enter the line itself too"),
        (["(0, 5)", "", "", "2", "", ""], "on the y-axis"),
        (["", "", "undefined", "2", "", ""], "no y-intercept"),
        (["", "", "2", "(0, 5)", "", ""], "Enter only the y value"),
        (["(1, 2)", "(4, 3)", "1/2", "", "", ""], "Its slope is 1/3"),
        (["(1, 2)", "(4, 3)", "", "5", "", ""], "y-intercept 5 does not fit"),
        (["(1, 2)", "(4, 3)", "", "", "y = x", ""], "equation x - y = 0 does not fit"),
        (["(1, 2)", "(4, 3)(5, 6)", "", "", "", ""], "More than two points"),
        (["(1,2)(3,4)(5,6)", "", "", "", "", ""], "3 points"),
        (["(1, 2, 3)", "", "1", "", "", ""], "2 commas"),
        (["(1, )", "", "1", "", "", ""], "x or y is missing"),
        (["5", "", "1", "", "", ""], "not a point"),
        (["y = 2x", "", "1", "", "", ""], "belongs in \"equation\""),
        (["(1, 2)", "", "3/0", "", "", ""], "For a vertical line, enter undefined"),
        (["(1, 2)", "", "50%", "", "", ""], "0.5 or 1/2"),
        (["(1, 2)", "", "45°", "", "", ""], "not as an angle"),
        (["(1, 2)", "", "0.33…", "", "", ""], "repeating decimal"),
        (["(1, 2)", "", "123456789012345678901", "", "", ""], "at most 20 digits"),
        (["(1, 2)", "", "1e999999999999", "", "", ""], "at most 20 digits"),
        (["", "", "", "", "x = x", ""], "true for every x and y"),
        (["", "", "", "", "y = y + 1", ""], "no point"),
        (["", "", "", "", "y = x^2", ""], "Powers"),
        (["", "", "", "", "xy = 1", ""], "not a straight line"),
        (["", "", "", "", "(y - 2)/(x - 1) = 3", ""], "Multiply it out"),
        (["", "", "", "", "y = mx + b", ""], "“mx” is not supported"),
        (["", "", "", "", "y = 2x = 3", ""], "one = sign"),
        (["", "", "", "", "y = ", ""], "missing after the = sign"),
        (["", "", "", "", "y < 2x", ""], "Inequalities"),
        (["", "", "", "", "y = (2x", ""], "closing parenthesis is missing"),
        (["", "", "", "", "y = 2x)", ""], "no opening one"),
        (["", "", "", "", "1 = 2", ""], "needs x or y"),
        (["", "", "", "", "y = 2x + é😀", ""], "“é”"),
        (["", "", "", "", "y = 2x\u{202e}", ""], "U+202E"),
        (["", "", "2", "1", "", "(1, 2) (3, 4)"], "Enter only one point"),
    ] {
        let [point, point2, slope, intercept, equation, through] = set;
        let e = calculate(&Input { point, point2, slope, intercept, equation, through }).unwrap_err();
        assert!(e.contains(message), "{set:?}: {e}");
    }
}

#[test]
fn limits() {
    let fits = format!("y = {}x", " ".repeat(MAX_CHARS - 5));
    assert_eq!(typed(&fits).unwrap().equation, "y = x");
    assert!(typed(&format!("{fits} ")).unwrap_err().contains("At most 500 characters"));
    let nested = |n: usize| format!("y = {}x{}", "(".repeat(n), ")".repeat(n));
    assert!(typed(&nested(MAX_NESTING)).is_ok());
    assert!(typed(&nested(MAX_NESTING + 1)).unwrap_err().contains("at most 20 deep"));
    assert!(sloped("(1, 2)", "99999999999999999999").slope.is_some());
    assert!(typed(&format!("y = {}x", "9*".repeat(200))).unwrap_err().contains("too long"));
    assert!(typed(&"é".repeat(100_000)).unwrap_err().contains("At most"));
}

/// Everything that is typed next to the line is checked, and the related lines handle the axes.
#[test]
fn related_lines() {
    let through = |equation: &'static str, p: &'static str| solve_with(|i| (i.equation, i.through) = (equation, p)).unwrap();
    let a = through("x = 4", "(1, 2)");
    assert_eq!((a.parallel.unwrap().equation, a.perpendicular.unwrap().equation), ("x = 1".into(), "y = 2".into()));
    let a = through("y = 4", "(1, 2)");
    assert_eq!((a.parallel.unwrap().equation, a.perpendicular.unwrap().equation), ("y = 2".into(), "x = 1".into()));
    has_note(&through("y = 2x", "(1, 2)"), "parallel through it is the line itself");
    let a = solve_with(|i| *i = Input { point: "(1, 2)", point2: "(4, 3)", slope: "1/3", intercept: "5/3", equation: "x - 3y = -5", through: "(0, 0)" }).unwrap();
    assert_eq!(a.perpendicular.unwrap().equation, "y = -3x");
}

#[test]
fn report_text() {
    let a = solve_with(|i| (i.point, i.point2, i.through) = ("(1, 2)", "(4, 3)", "(0, 0)")).unwrap();
    assert_eq!(
        a.report(),
        "y = (1/3)x + 5/3\n\nRead as: the line through (1, 2) and (4, 3)\n\nSlope-intercept form: y = (1/3)x + 5/3\nIn decimals: y ≈ 0.3333333333x + 1.666666667\nPoint-slope form: y - 2 = (1/3)(x - 1), from the point (1, 2)\nStandard form: x - 3y = -5\n\nSlope: 1/3 ≈ 0.3333333333\nAngle with the x-axis: ≈ 18.43494882°\ny-intercept: (0, 5/3) ≈ (0, 1.666666667)\nx-intercept: (-5, 0)\n\nDistance between the points: √10 ≈ 3.162277660\nMidpoint: (5/2, 5/2) = (2.5, 2.5)\n\nParallel through (0, 0): y = (1/3)x, standard form x - 3y = 0\nPerpendicular through (0, 0): y = -3x, standard form 3x + y = 0\n\nSteps\n1. Slope: m = (y2 - y1)/(x2 - x1) = (3 - 2)/(4 - 1) = 1/3\n2. Intercept: b = y1 - m × x1 = 2 - (1/3) × 1 = 5/3\n3. x-intercept: x = -b/m = (-5/3)/(1/3) = -5\n4. Standard form: multiply by 3 and put x and y on one side: x - 3y = -5\n5. Distance: √(3² + 1²) = √10 ≈ 3.162277660\n6. Perpendicular slope: -1/m = -1/(1/3) = -3"
    );
}
