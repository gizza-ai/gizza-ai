use super::*;

fn run(system: &str, b: Option<&str>) -> Solved {
    solve(system, b, None, false).unwrap_or_else(|e| panic!("{system:?}, {b:?}: {e}"))
}
fn err(system: &str, b: Option<&str>) -> String {
    match solve(system, b, None, false) {
        Err(e) => e,
        Ok(r) => panic!("no error for {system:?}, {b:?}:\n{}", report(&r)),
    }
}
/// The answer in short: "x = 1/2; y = 2", the general solution, or the contradiction.
fn answer(r: &Solved) -> String {
    match &r.answer {
        Answer::One { exact, .. } => r.unknowns.iter().zip(exact.as_ref().unwrap()).map(|(n, v)| format!("{n} = {v}")).collect::<Vec<_>>().join("; "),
        Answer::Infinite { general, free, .. } => format!("{}; free: {}", general.join("; "), free.join(", ")),
        Answer::None { reason } => format!("none: {}", reason.as_ref().unwrap()),
    }
}
fn eq(system: &str) -> String {
    answer(&run(system, None))
}
fn ab(a: &str, b: &str) -> String {
    answer(&run(a, Some(b)))
}
fn read(r: &Solved) -> String {
    r.system.iter().map(|r| r.join(" ")).collect::<Vec<_>>().join("; ")
}
fn values(r: &Solved) -> Vec<f64> {
    match &r.answer {
        Answer::One { values, .. } => values.iter().map(|v| v.parse().unwrap()).collect(),
        _ => panic!("not one solution"),
    }
}

// ---- Known answers from other sources ----

// NumPy manual, numpy.linalg.solve: x0 + 2 x1 = 1, 3 x0 + 5 x1 = 2 has the solution [-1, 1]
#[test]
fn numpy_manual() {
    assert_eq!(ab("[[1, 2], [3, 5]]", "[1, 2]"), "x1 = -1; x2 = 1");
    assert_eq!(eq("x0 + 2 * x1 = 1\n3 * x0 + 5 * x1 = 2"), "x0 = -1; x1 = 1");
}

// Wikipedia, Gaussian elimination: x = 2, y = 3, z = -1
#[test]
fn wikipedia_gaussian_elimination() {
    assert_eq!(eq("2x + y − z = 8\n−3x − y + 2z = −11\n−2x + y + 2z = −3"), "x = 2; y = 3; z = -1");
}

// Wikipedia, Gaussian elimination: [1 3 1 9; 1 1 -1 1; 3 11 5 35] has the reduced
// echelon form [1 0 -2 -3; 0 1 1 4; 0 0 0 0]
#[test]
fn wikipedia_reduced_echelon_form() {
    let r = run("1 3 1 | 9\n1 1 -1 | 1\n3 11 5 | 35", None);
    assert_eq!(answer(&r), "x1 = -3 + 2 × x3; x2 = 4 - x3; free: x3");
    assert_eq!((r.rank, r.rank_augmented, r.determinant.as_deref()), (2, 2, Some("0")));
    let last = solve("1 3 1 9; 1 1 -1 1; 3 11 5 35", None, None, true).unwrap().steps.unwrap().pop().unwrap();
    assert_eq!(last.matrix, [["1", "0", "-2", "-3"], ["0", "1", "1", "4"], ["0", "0", "0", "0"]]);
}

// Wikipedia, System of linear equations: x = 3/2, y = 1; (1, -2, -2); (-15, 8, 2);
// and x = -7z - 1, y = 3z + 2 for the first two of the last three equations
#[test]
fn wikipedia_system_of_linear_equations() {
    assert_eq!(eq("2x + 3y = 6; 4x + 9y = 15"), "x = 3/2; y = 1");
    assert_eq!(eq("3x + 2y - z = 1\n2x - 2y + 4z = -2\n-x + 1/2 y - z = 0"), "x = 1; y = -2; z = -2");
    assert_eq!(eq("x + 3y - 2z = 5\n3x + 5y + 6z = 7\n2x + 4y + 3z = 8"), "x = -15; y = 8; z = 2");
    assert_eq!(eq("x + 3y - 2z = 5\n3x + 5y + 6z = 7"), "x = -1 - 7 × z; y = 2 + 3 × z; free: z");
}

// Wikipedia, Cramer's rule: (2, -3); (1, -2, -1); one system with infinitely many
// solutions and two without any
#[test]
fn wikipedia_cramers_rule() {
    assert_eq!(eq("12x + 3y = 15\n2x - 3y = 13"), "x = 2; y = -3");
    assert_eq!(ab("3 -2 5; 4 -7 -1; 5 -6 4", "2 19 13"), "x1 = 1; x2 = -2; x3 = -1");
    assert_eq!(eq("2x - y = 8; 4x - 2y = 16"), "x = 4 + 1/2 × y; free: y");
    let r = run("3x - 4y = 1; 3x - 4y = 2", None);
    assert_eq!(answer(&r), "none: equation 1 - equation 2 gives 0 = -1");
    assert_eq!((r.rank, r.rank_augmented), (1, 2));
    assert!(eq("x + y + z = 1\nx + y + z = 2\nx + y + z = 3").starts_with("none"));
}

// Rosetta Code, Cramer's rule: w = 2, x = -12, y = -4, z = 1
#[test]
fn rosetta_code_cramers_rule() {
    assert_eq!(eq("2w - x + 5y + z = -3\n3w + 2x + 2y - 6z = -32\nw + 3x + 3y - z = -47\n5w - 2x - 3y + 3z = 49"), "w = 2; x = -12; y = -4; z = 1");
}

// Rosetta Code, Gaussian elimination: output of the Arturo program, which uses fractions
#[test]
fn rosetta_code_gaussian_elimination() {
    let a = "1.00 0.00 0.00 0.00 0.00 0.00
1.00 0.63 0.39 0.25 0.16 0.10
1.00 1.26 1.58 1.98 2.49 3.13
1.00 1.88 3.55 6.70 12.62 23.80
1.00 2.51 6.32 15.88 39.90 100.28
1.00 3.14 9.87 31.01 97.41 306.02";
    let r = solve(a, Some("-0.01 0.61 0.91 0.99 0.60 0.02"), Some(15.0), false).unwrap();
    let published = [-0.01, 1.6027903945021131, -1.6132030599055596, 1.245494121371436, -0.49098971958465754, 0.065760696175232];
    for (got, want) in values(&r).iter().zip(published) {
        assert!((got - want).abs() < 1e-13, "{got} {want}");
    }
}

// Wikipedia, Hilbert matrix: the inverse for n = 5 has the first column 25 -300 1050 -1400 630,
// which solves H x = (1, 0, 0, 0, 0), and 1/det = 266716800000. Largest column sums of H
// and of the published inverse: 137/60 and 413280, product 943656.
#[test]
fn hilbert_matrix() {
    let h: Vec<String> = (0..5).map(|i| (0..5).map(|j| format!("1/{}", i + j + 1)).collect::<Vec<_>>().join(" ")).collect();
    let r = run(&h.join("\n"), Some("1 0 0 0 0"));
    assert_eq!(answer(&r), "x1 = 25; x2 = -300; x3 = 1050; x4 = -1400; x5 = 630");
    assert_eq!(r.determinant.as_deref(), Some("1/266716800000"));
    assert_eq!(r.condition.as_deref(), Some("943656"));
    assert!(r.notes[0].contains("condition number is high"));
}

// ---- Inputs that can be meant in two ways ----

#[test]
fn ambiguous_commas() {
    for text in ["x + y = 1,500; x = 1", "1,5x + y = 2; x = 1", "x + y = 1,5\nx = 1", "x + y = 1,500, x = 2"] {
        assert!(err(text, None).contains("decimal comma, a thousands separator or the end of an equation"), "{text}");
    }
    assert_eq!(eq("x + y = 3, x - y = 1"), "x = 2; y = 1");
    assert_eq!(eq("x+y=3,2x-y=3,"), "x = 2; y = 1");
    // 1,500 and 3,200 as numbers would be a different system.
    assert!(err("1,500, 2\n3,200, 4", Some("1 2")).contains("some commas are followed by a space"));
    assert!(err("1,5, 2\n3,5, 4", None).contains("some commas are followed by a space"));
    let r = run("1,500\n2,300", Some("1; 2"));
    assert_eq!(read(&r), "1 500 1; 2 300 2");
    assert!(r.notes[0].contains("\"1,500\" was read as two entries"));
    assert!(err("1,000 2\n3 4", Some("1 2")).contains("is not one number"));
    assert!(err("1,000,2\n3,500,4", None).contains("thousands separator"));
    assert!(err("2 1; 1 3", Some("1,5; 2,5")).contains("Write decimals with a point"));
    assert!(err("2", Some("1,500")).contains("leave out thousands separators"));
    assert!(run("2 1; 1 3", Some("1,500")).notes[0].contains("read as two entries"));
}

#[test]
fn ambiguous_spaces() {
    assert!(err("1 1/2 x = 3", None).contains("mixed number such as 1 1/2 as 3/2"));
    assert!(err("1 500 x = 3", None).contains("thousands separators"));
    assert!(err("x = 1\u{a0}500", None).contains("fixed space"));
    let r = run("1 1/2 3\n2 1/4 5", None);
    assert!(r.notes[0].contains("\"1 1/2\" was read as two entries"));
    assert!(run("1 500 2\n3 200 4", None).notes[0].contains("\"1 500\" was read as two entries"));
    assert_eq!(run("1 500 2\n3 2 4", Some("1 2")).notes.len(), 0);
    // A bar or semicolon separates these entries, and 5 3/2 is not a mixed number.
    // 9 x1 = 23.08 and -8 x1 = -5 contradict each other: 23.08/9 is above 2, 5/8 below 1.
    let r = run("9 | 23.08; -8 | -5; -82/10 | 6; 9 | 2/11; 97/12 | 1", None);
    assert_eq!(read(&r), "9 23.08; -8 -5; -82/10 6; 9 2/11; 97/12 1");
    assert!(answer(&r).starts_with("none") && r.notes.is_empty());
    for text in ["1 | 500\n3 | 200", "[9 | 2/11]", "5 3/2 | 1; 1 1 | 2", "9; 1 | 1/2"] {
        assert!(solve(text, None, None, false).map_or(true, |r| r.notes.is_empty()), "{text}");
    }
    assert!(run("5;1/2\n3;1/4", Some("1 2")).notes.is_empty());
    assert!(!err("9 | 2/11\n3 1 | 1", None).contains("mixed number"));
    assert!(run("2 1 1/2 | 3", None).notes[0].contains("\"1 1/2\" was read as two entries"));
    assert!(err("1 -2\n3 - 2", Some("1 2")).contains("sign \"-\" stands alone"));
    assert!(err("1-2 3\n4 5", Some("1 2")).contains("one sum or two entries"));
}

#[test]
fn ambiguous_products_and_names() {
    assert!(err("xy = 3", None).contains("one name or a product"));
    assert!(err("2ab + c = 3", None).contains("\"ab\" could be"));
    assert!(err("x + X = 2; x = 1", None).contains("Both \"X\" and \"x\""));
    assert!(err("2 x 3 = y", None).contains("stands after the unknown"));
    assert!(err("x2y = 3", None).contains("\"x2y\" could be"));
    let r = run("x2 + x = 6; x = 2", None);
    assert_eq!(answer(&r), "x = 2; x2 = 4");
    assert!(r.notes[0].contains("two different unknowns"));
    assert_eq!(eq("2x1 = 6"), "x1 = 3");
}

#[test]
fn ambiguous_fractions() {
    // 1/(2x) = 3 is not linear.
    let r = run("1/2x = 3", None);
    assert_eq!(answer(&r), "x = 6");
    assert!(r.notes[0].contains("\"1/2x\" was read as a fraction times the unknown"));
    assert_eq!(run("1/2 x = 3", None).notes.len(), 0);
    assert_eq!(eq("x/2 = 3"), "x = 6");
    assert!(err("x/2(3) = 1", None).contains("or use *"));
    assert!(err("x = 6/2(3)", None).contains("without a sign"));
    assert!(err("x/2y = 1", None).contains("not linear"));
}

#[test]
fn ambiguous_letter_e() {
    let r = run("2e-5x = 1", None);
    assert_eq!(answer(&r), "x = 50000");
    assert!(r.notes[0].contains("scientific notation"));
    assert!(err("a = 2e-5; e = 1", None).contains("could be a number in scientific notation"));
    assert!(err("3e1 + 2e2 = 5; e1 = 1", None).contains("scientific notation"));
    assert!(err("2e+3f = 5; f = 1", None).contains("scientific notation"));
    assert!(err("2e+865x = 5", None).contains("If e is an unknown"));
    assert_eq!(eq("2e - 5 = 1; f = e"), "e = 3; f = 3");
    assert!(run("2e = 1", None).notes[0].contains("not as the number 2.718"));
    assert!(run("2i + x = 3", None).notes[0].contains("imaginary unit"));
}

#[test]
fn ambiguous_equation_numbers() {
    for text in ["1. x + y = 3\n2. x - y = 1", "1) x + y = 3\n2) x - y = 1", "1: x + y = 3; 2: x - y = 1", "1.) x + y = 3; 2.) x - y = 1", "3) x + y = 3; 4) x - y = 1"] {
        let r = run(text, None);
        assert_eq!(answer(&r), "x = 2; y = 1", "{text}");
        assert!(r.notes[0].contains("read as labels"));
    }
    // Labels or factors: with factors, the second one is 2x - 2y = 1 or 2x - y = 1.
    for text in ["(1) x + y = 3\n(2) x - y = 1", "(2) x + y = 5\n(3) x - y = 0", "( 1 ) x + y = 3; ( 2 ) x - y = 1", "(1) -x + y = 3; (2) x + y = 1", "(1)2x + y = 3; (2)x - y = 1", "1. x + 2. y = 5; 2. x + 3. y = 8", "2. x + y = 5; 3. x - y = 0"] {
        assert!(err(text, None).contains("could be an equation number or a factor"), "{text}");
    }
    assert!(err("x + y = 3 (1)\nx - y = 1 (2)", None).contains("equation numbers"));
    assert!(err("3 = x (1)", None).contains("no sign in between"));
}

// A number in brackets is a factor. Expected values: put into the equations by hand,
// 1 + 4 = 5 and 2 + 6 = 8; 7/4 + 5/4 = 3 and 2 (7/4 - 5/4) = 1; 1 - 1 = 0, 2 + 1 = 3
// and 3 + 1 = 4. Read as labels, the same texts give -1 and 3, 2 and 1, and no solution.
#[test]
fn factors_in_brackets_are_not_labels() {
    let r = run("(1)x + (2)y = 5; (2)x + (3)y = 8", None);
    assert_eq!((read(&r).as_str(), answer(&r).as_str()), ("1 2 5; 2 3 8", "x = 1; y = 2"));
    assert!(r.notes[0].contains("not as equation numbers"));
    assert_eq!(eq("(1)(x + y) = 3; (2)(x - y) = 1"), "x = 7/4; y = 5/4");
    assert_eq!(eq("(1)x - y = 0; (2)x + y = 3; (3)x + y = 4"), "x = 1; y = 1");
    assert_eq!(eq("(2)x + y = 5\n(3)x - y = 0"), "x = 1; y = 3");
    // 1 - x = 0 and 2 + y = 5
    assert_eq!(eq("(1)-x = 0; (2)+y = 5"), "x = 1; y = 3");
    // With an operator there is only one reading, with or without spaces.
    for text in ["(1)*x + (2)*y = 5; (2)*x + (3)*y = 8", "(1) * x + (2) * y = 5; (2) * x + (3) * y = 8", "1. * x + 2. * y = 5; 2. * x + 3. * y = 8", "(1)/1*x + 2y = 5; (2)*x + 3y = 8"] {
        let r = run(text, None);
        assert_eq!((answer(&r).as_str(), r.notes.len()), ("x = 1; y = 2", 0), "{text}");
    }
    assert_eq!(eq("(1) = x; (2) = y"), "x = 1; y = 2");
}

#[test]
fn ambiguous_right_hand_side() {
    // [A | b] or A with b forgotten
    let r = run("2 1 5\n1 3 10", None);
    assert_eq!(answer(&r), "x1 = 1; x2 = 3");
    assert!(r.notes[0].contains("last of the 3 columns was read as the right-hand side"));
    assert!(err("2 1; 1 3", None).contains("right-hand side b is missing"));
    assert!(err("1 2 3 4\n5 6 7 8", None).contains("right-hand side b is missing"));
    assert_eq!(ab("2 1 5\n1 3 10", "1 2"), "x1 = 1/5 - x3; x2 = 3/5 - 3 × x3; free: x3");
    assert!(err("2 1 | 5; 1 3 | 10", Some("5 10")).contains("leave b empty"));
    assert!(err("x = 5", Some("5")).contains("leave b empty"));
    assert!(err("2 1 | 5 1; 1 3 | 10 2", None).contains("Only one right-hand side"));
    assert!(err("2 1; 1 3", Some("1 2; 3 4")).contains("Only one right-hand side"));
    assert!(err("2 1 5; 1 3 10\n\n1 2 3; 4 5 6\n7 8 9", None).contains("looks like two matrices"));
}

// ---- Input forms ----

#[test]
fn matrix_forms() {
    for a in [
        "2 1\n1 3", "2 1\r\n1 3", "2\t1\n1\t3", "2, 1; 1, 3", "[2 1; 1 3]", "[2, 1; 1, 3];", "A = [2 1; 1 3]", "[[2,1],[1,3]]", "[2, 1]\n[1, 3]",
        "((2, 1), (1, 3))", "{{2, 1}, {1, 3}}", "np.array([[2, 1],\n          [1, 3]])", "A = np.array([[2, 1], [1, 3]])", "[[2 1]\n [1 3]]", "2;1\n1;3",
        "\\begin{bmatrix} 2 & 1 \\\\ 1 & 3 \\end{bmatrix}", "2 1\\n1 3", "\u{feff}2 1\n1 3\n",
    ] {
        for b in ["5 10", "5, 10", "5; 10", "5\n10", "[5, 10]", "[[5], [10]]", "(5, 10)", "b = [5; 10]", "b = 5; 10", "np.array([5, 10])", "\\begin{pmatrix} 5 \\\\ 10 \\end{pmatrix}", "5\\n10"] {
            let r = run(a, Some(b));
            assert_eq!((read(&r).as_str(), answer(&r).as_str()), ("2 1 5; 1 3 10", "x1 = 1; x2 = 3"), "{a:?} {b:?}");
        }
    }
    for text in [
        "2 1 | 5\n1 3 | 10", "[2 1 | 5; 1 3 | 10]", "2, 1 | 5; 1, 3 | 10", "[[2,1,5],[1,3,10]]", "A = [2 1; 1 3]; b = [5; 10]", "b = [5, 10]\nA = [[2, 1], [1, 3]]",
        "A = np.array([[2, 1], [1, 3]])\nb = np.array([5, 10])", "\\left[\\begin{array}{cc|c} 2 & 1 & 5 \\\\ 1 & 3 & 10 \\end{array}\\right]",
        "\\begin{bmatrix} 2 & 1 \\\\ 1 & 3 \\end{bmatrix} \\mathbf{x} = \\begin{bmatrix} 5 \\\\ 10 \\end{bmatrix}",
    ] {
        assert_eq!(read(&run(text, None)), "2 1 5; 1 3 10", "{text:?}");
    }
    assert_eq!(answer(&run("1/2 -.5; 0 1e1", Some("−1/2 5"))), "x1 = -1/2; x2 = 1/2");
    // An empty b field is no b.
    assert_eq!(eq("5 | 10"), "x1 = 2");
    for b in [" \n", "none", "None"] {
        assert!(solve("5 | 10", Some(b), None, false).is_ok());
    }
}

#[test]
fn equation_forms() {
    for text in [
        "x + 2y = 5\nx - y = -1", "x+2y=5;x-y=-1", "x + 2y = 5 and x - y = -1", "{x + 2y = 5, x - y = -1}", "5 = 2*y + x\ny = x + 1", "x + 2·y − 5 = 0\r\n0 = x − y + 1",
        "\\begin{cases} x + 2y = 5 \\\\ x - y = -1 \\end{cases}", "\\begin{aligned} x + 2y &= 5 \\\\ x - y &= -1 \\end{aligned}", "$$x + 2 \\cdot y = 5 \\\\ x - y = -1$$",
        "2(x + 2(y - 1)) = 6\n(x - y)/2 = -0.5", "x + 2y == 5\\nx - y == -1",
        "\\frac{x + 2y}{5} = 1 \\\\ \\frac{1}{2}x - \\dfrac{y}{2} = -\\frac{1}{2}",
    ] {
        assert_eq!(eq(text), "x = 1; y = 2", "{text:?}");
    }
    assert_eq!(eq("x₁ + 2x₂ = 5; x_1 - x_{2} = -1"), "x1 = 1; x2 = 2");
    assert_eq!(run("x10 + x9 + x2 = 1", None).unknowns, ["x2", "x9", "x10"]);
    assert_eq!(eq("λ + 2é = 5; λ - é = -1"), "é = 2; λ = 1");
    assert_eq!(eq("-x = --3 - +1"), "x = -2");
    // An unknown whose factor is zero can be anything.
    assert_eq!(eq("x + 0y = 3"), "x = 3; free: y");
    assert_eq!(eq("x - x = 3"), "none: equation 1 says 0 = 3");
    assert_eq!(eq("2 = 2; x = 1"), "x = 1");
}

#[test]
fn errors_say_what_to_do() {
    for (text, want) in [
        ("", "Enter a system"),
        (" \n ", "Enter a system"),
        ("[]", "A is empty"),
        ("x + y", "There is no equals sign"),
        ("x + y = 1\nx", "Equation 2: \"x\" has no equals sign"),
        ("x = y = 3", "Write x = y = 3 as two equations"),
        ("x + y <= 3", "not inequalities"),
        ("x^2 = 4", "powers are not supported"),
        ("x² = 4", "powers are not supported"),
        ("1/x = 4", "division by an unknown"),
        ("x*y = 4", "product of unknowns is not linear"),
        ("x/0 = 4", "division by zero"),
        ("sin(x) = 1", "functions such as sin"),
        ("x = π", "Write the number, such as 3.14159"),
        ("(x + 1 = 2", "a bracket is not closed"),
        ("x + 1) = 2", "no opening bracket"),
        ("x + = 2", "missing at the end of a side"),
        ("x + * 3 = 2", "missing before \"*\""),
        ("= 2", "left side is empty"),
        ("x = ", "right side is empty"),
        ("1 = 2", "no unknown"),
        ("x = 😀", "\"😀\" is not supported"),
        ("x = 50%", "\"%\" is not supported"),
        ("x = ½", "\"½\" is not supported"),
        ("2[x + 1] = 3", "round brackets"),
        ("x_n = 3", "only digits as an index"),
        ("1 a | 2\n3 4 | 5", "\"a\" is not a number"),
        ("2 1 | 5\n1 | 3 10", "same place in every row"),
        ("| 2 1 5 |\n| 1 3 10 |", "only one bar"),
        ("2 1 5\n1 10", "Write 0 for an unknown that is missing"),
        ("1,,2\n3,4,5", "A, row 1, column 2 is empty"),
        ("1 0/0 | 1\n1 1 | 2", "divides by zero"),
        ("\\begin{vmatrix} 1 & 2 \\\\ 3 & 4 \\end{vmatrix}", "\"vmatrix\" is not supported"),
        ("\\begin{cases} x = 1", "not complete"),
    ] {
        let e = err(text, None);
        assert!(e.contains(want), "{text:?}: {e}");
    }
    assert!(err("2 1\n1 3", Some("5 10 15")).contains("A has 2 rows but b has 3 numbers"));
    assert!(err("2 1\n1 3", Some("5 é")).contains("b, entry 2: \"é\" is not a number"));
    assert!(err("2 1\n1 3i", Some("5 1")).contains("complex number"));
    assert!(err("A = [1 2; 3 4]; b = [1 2]", Some("5 1")).contains("leave the b field empty"));
}

// ---- Results ----

#[test]
fn more_or_fewer_equations_than_unknowns() {
    // By hand
    let r = run("x + y = 3\nx - y = 1\n2x = 4", None);
    assert_eq!(answer(&r), "x = 2; y = 1");
    assert!(r.determinant.is_none() && r.condition.is_none());
    assert_eq!(eq("x + y = 3\nx - y = 1\n2x = 5"), "none: equation 1 + equation 2 - equation 3 gives 0 = -1");
    assert_eq!(eq("x + y + z = 1"), "x = 1 - y - z; free: y, z");
    assert_eq!(eq("x = x"), "; free: x");
    assert_eq!(ab("0 0; 0 0", "0 0"), "; free: x1, x2");
    // In binary floating point 0.1 + 0.2 is not 0.3, and this has "no solution".
    assert_eq!(eq("0.1x + 0.2x = 0.3\nx = 1"), "x = 1");
    assert_eq!(ab("0.1 0.2; 0.3 0.6", "0.3 0.9"), "x1 = 3 - 2 × x2; free: x2");
}

#[test]
fn digits_and_large_values() {
    let one = |a: &str, b: &str, d: f64| match solve(a, Some(b), Some(d), false).unwrap().answer {
        Answer::One { values, rounded, .. } => (values.join(" "), rounded),
        _ => panic!(),
    };
    assert_eq!(one("3", "2", 3.0), ("0.667".into(), true));
    assert_eq!(one("3", "-2", 2.0), ("-0.67".into(), true));
    assert_eq!(one("1", "123456789012345", 2.0), ("123456789012345".into(), false));
    assert_eq!(one("1", "1234567890123456", 3.0), ("1.23e15".into(), true));
    assert_eq!(one("1", "0", 3.0), ("0".into(), false));
    for d in [1.0, 16.0, 2.5, f64::NAN, -3.0] {
        assert!(solve("x = 1", None, Some(d), false).err().unwrap().contains("from 2 to 15"));
    }
    let chain: Vec<String> = (0..9).map(|i| (0..9).map(|j| if i == j { "1" } else if j == i + 1 { "1e49" } else { "0" }).collect::<Vec<_>>().join(" ")).collect();
    assert!(err(&chain.join("\n"), Some("0 0 0 0 0 0 0 0 1")).contains("beyond 1e300"));
    let r = run("123456789012345678901 1 1; 1 987654321098765432101 3", Some("1 2"));
    assert!(matches!(&r.answer, Answer::Infinite { rounded: true, general, .. } if general[0].starts_with("x1 = 8.1")));
    assert!(r.notes[0].contains("rounded to 10 significant digits"));
}

#[test]
fn size_limits() {
    let diagonal = |n: usize| (0..n).map(|i| (0..n).map(|j| if i == j { "2" } else { "0" }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
    let ones = |n: usize| vec!["1"; n].join(" ");
    assert_eq!(values(&run(&diagonal(MAX_SIZE), Some(&ones(MAX_SIZE)))), [0.5; 30]);
    assert!(err(&diagonal(31), Some(&ones(31))).contains("largest supported size is 30"));
    let lines = |n: usize| (1..=n).map(|i| format!("x{i} = 1")).collect::<Vec<_>>().join("\n");
    assert_eq!(values(&run(&lines(30), None)), [1.0; 30]);
    assert!(err(&lines(31), None).contains("At most 30"));
    let sum = (1..=31).map(|i| format!("x{i}")).collect::<Vec<_>>().join(" + ") + " = 1";
    assert!(err(&sum, None).contains("more than 30 different unknowns"));
    assert!(solve(&format!("x = 1{}", " ".repeat(MAX_CHARS - 5)), None, None, false).is_ok());
    assert!(err(&format!("x = 1{}", " ".repeat(MAX_CHARS - 4)), None).contains("system is longer than 20000 characters"));
    assert!(err("1", Some(&"é".repeat(100_000))).contains("b is longer than"));
    assert!(err(&format!("x = {}1{}", "(".repeat(5000), ")".repeat(5000)), None).contains("20 levels of brackets"));
    assert!(err(&format!("x = 1{}", "*123456789".repeat(1500)), None).contains("too long to work out"));
    assert!(err(&format!("x = {}", "1".repeat(15_000)), None).contains("longer than 80 characters"));
    assert!(err(&format!("{} = 1", "é".repeat(15_000)), None).len() < 300);
    assert!(err("1e50 | 1", None).contains("too large or too small"));
    assert!(err("1234567890123456789012345678901 | 1", None).contains("more than 30 significant digits"));
    let varied: Vec<String> = (0..30).map(|i| (0..30).map(|j| format!("1/{}", 1_000_003 + 7919 * (i * 30 + j))).collect::<Vec<_>>().join(" ")).collect();
    assert!(err(&varied.join("\n"), Some(&ones(30))).contains("too many different digits"));
    // Numbers with 17 digits, the most that a spreadsheet or program prints, are fine.
    let mut v = 1u64;
    let mut next = || {
        v = v.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        format!("{}.{:016}", v % 9 + 1, (v >> 8) % 10_000_000_000_000_000)
    };
    let long: Vec<String> = (0..30).map(|_| (0..30).map(|_| next()).collect::<Vec<_>>().join(" ")).collect();
    assert_eq!(run(&long.join("\n"), Some(&ones(30))).rank, 30);
}

/// The limits bound the time, which was above 8 s for the first system and more than
/// a minute for some of the long products, in the interpreter of the CLI.
#[test]
fn work_limits() {
    let primes: Vec<u64> = (13..).filter(|n| (2..*n).all(|d| n % d != 0)).take(20).collect();
    let mut v = 1u64;
    let mut next = |digits: u32| {
        v = v.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        10u64.pow(digits - 1) + (v >> 4) % (9 * 10u64.pow(digits - 1))
    };
    let mut system = |digits: u32| {
        let mut row = || (0..31).map(|j| format!("{}{}/{}", next(digits), next(5), primes[j % 20])).collect::<Vec<_>>().join(" ");
        (0..22).map(|_| row()).collect::<Vec<_>>().join("\n").replace(' ', ", ")
    };
    // 22 equations, 30 unknowns, 20 prime denominators, numerators with 23 and 8 digits.
    let b = |t: String| t.lines().map(|l| l.rsplit_once(", ").map(|(a, b)| format!("{a} | {b}")).unwrap()).collect::<Vec<_>>().join("\n");
    assert!(err(&b(system(18)), None).contains("too many different digits"));
    assert_eq!(run(&b(system(3)), None).rank, 22);

    let sum = (1..=30).map(|i| format!("{}/{}*x{i}", 1_000_003 + i, 999_983 - i)).collect::<Vec<_>>().join(" + ");
    for (factor, count) in [("*7/7", 4_700), ("/7*7", 4_700), ("*97/89*89/97", 1_500)] {
        assert!(err(&format!("({sum}){} = 1", factor.repeat(count)), None).contains("too long to work out"));
        assert_eq!(run(&format!("({sum}){} = 1", factor.repeat(20)), None).rank, 1);
    }
    // 30 equations with 30 terms, factors and brackets are far below the limit.
    let equation = |i: usize| (0..30).map(|j| format!("{}/7*(x{j}-1)", if i == j { 9 } else { 2 })).collect::<Vec<_>>().join("+") + "=0";
    assert_eq!(values(&run(&(0..30).map(equation).collect::<Vec<_>>().join("\n"), None)), [1.0; 30]);
}

#[test]
fn step_texts() {
    let ops = |s: &str| solve(s, None, None, true).unwrap().steps.unwrap().into_iter().map(|s| s.operations).collect::<Vec<_>>();
    assert_eq!(ops("2y = 4; -3x + 6y = 3"), [vec!["Swap R1 and R2", "R1 = R1 / (-3)"], vec!["R2 = R2 / 2", "R1 = R1 + 2 × R2"]]);
    assert!(ops("x = 1; y = 2").is_empty());
    let six = (1..=6).map(|i| format!("x{i} = 1")).collect::<Vec<_>>().join("\n");
    let r = solve(&six, None, None, true).unwrap();
    assert!(r.steps.is_none() && r.notes[0].contains("only up to 5 equations"));
}

#[test]
fn page_report() {
    assert_eq!(
        report(&solve("2x + 3y = 8\nx - y = 1/3", None, Some(4.0), true).unwrap()),
        "The system has exactly one solution.

x = 9/5 = 1.8
y = 22/15 ≈ 1.467

Values after ≈ are rounded to 4 significant digits.

Determinant of A: -5
Rank of A: 2 (2 unknowns)
Condition number (1-norm): 4

Steps (Gauss-Jordan elimination of [A | b])

1. R1 = R1 / 2
   R2 = R2 - R1
   1   3/2  |      4
   0  -5/2  |  -11/3

2. R2 = R2 / (-5/2)
   R1 = R1 - 3/2 × R2
   1  0  |    9/5
   0  1  |  22/15

Your system, as it was read (2 equations, 2 unknowns)
   x   y  |    b
   2   3  |    8
   1  -1  |  1/3"
    );
    assert_eq!(
        report(&run("x + y = 1; x + y = 2", None)),
        "The system has no solution.

Reason: equation 1 - equation 2 gives 0 = -1, which is impossible.

Determinant of A: 0
Rank of A: 1 (2 unknowns)
Rank of [A | b]: 2

Your system, as it was read (2 equations, 2 unknowns)
   x  y  |  b
   1  1  |  1
   1  1  |  2"
    );
    assert!(report(&run("x + 2y = 5", None)).starts_with("The system has infinitely many solutions.\n\nx = 5 - 2 × y\ny can be any number\n\nRank of A: 1 (2 unknowns)\n"));
}
