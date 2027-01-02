use super::*;

mod hard;

fn f(function: &str, from: &str, to: &str) -> Result<String, String> {
    solve(&Input { function, from, to, ..Default::default() }).map(|s| s.report)
}

fn d(data: &str) -> Result<String, String> {
    solve(&Input { data, ..Default::default() }).map(|s| s.report)
}

/// The number behind a label, with its error.
fn get(report: &str, label: &str) -> (f64, f64) {
    let line = report.lines().find_map(|l| l.trim().strip_prefix(label)).unwrap_or_else(|| panic!("no {label} in {report}"));
    let mut w = line.trim_start_matches(':').split_whitespace();
    let v = w.next().unwrap().parse().unwrap_or_else(|_| panic!("{line}"));
    (v, if w.next() == Some("±") { w.next().unwrap().parse().unwrap() } else { 0.0 })
}

fn near(a: (f64, f64), b: f64) -> bool {
    (a.0 - b).abs() <= a.1 + 6e-12 * b.abs()
}

fn refused(r: Result<String, String>, words: &[&str]) {
    let e = r.expect_err(&format!("{words:?}"));
    for w in words {
        assert!(e.contains(w), "{w} is not in: {e}");
    }
}

/// Reference: scipy.integrate.quad 1.18.1 with epsabs = epsrel = 1e-13.
#[test]
fn smooth_functions_scipy() {
    for (g, a, b, v) in [
        ("e^(-x^2)", "0", "1", 0.746824132812427),
        ("exp(x)*sin(x)", "0", "2", 5.3968910090338),
        ("sqrt(1+x^3)", "0", "2", 3.2413092631953),
        ("cos(x)/(x^2+1)", "0", "3", 0.62440394607203),
        ("atan(x)/x", "0", "1", 0.91596559417722),
        ("ln(x)/(1+x)", "0", "1", -0.82246703342411),
        ("x/(e^x-1)", "0", "inf", 1.6449340668482),
        ("1/(1+x^4)", "-inf", "inf", 2.2214414690792),
    ] {
        assert!(near(get(&f(g, a, b).unwrap(), "Integral (signed)"), v), "{g}: {}", f(g, a, b).unwrap());
    }
}

/// Exact values from calculus: see the remark behind each.
#[test]
fn exact_values() {
    use std::f64::consts::PI;
    for (g, a, b, v) in [
        ("sin(x)", "0", "pi", 2.0),                          // 1 - cos(pi)
        ("1/sqrt(x)", "0", "1", 2.0),                        // 2 sqrt(x)
        ("1/sqrt(1-x^2)", "-1", "1", PI),                    // asin
        ("e^(-x^2)", "-inf", "inf", PI.sqrt()),              // Gauss
        ("x^(-0.99)", "0", "1", 100.0),                      // x^0.01/0.01
        ("1/x^1.1", "1", "inf", 10.0),                       // -10 x^-0.1
        ("ln|x|", "-1", "1", -2.0),                          // x ln x - x
        ("x^3/(e^x-1)", "0", "inf", PI.powi(4) / 15.0),      // Planck's law
        ("sin(x)/x", "0", "inf", PI / 2.0),                  // Dirichlet
        ("sin(x)^2/x^2", "0", "inf", PI / 2.0),              // Plancherel
        ("cos(x^2)", "0", "inf", (PI / 8.0).sqrt()),         // Fresnel
        ("x^(1/3)", "-1", "8", 11.25),                       // 3/4 (16 - 1)
        ("1/abs(x-1/3)^0.5", "0", "1", 2.0 * ((1f64 / 3.0).sqrt() + (2f64 / 3.0).sqrt())),
        ("1/(x^(1/3)*(1-x)^(2/3))", "0", "1", 2.0 * PI / 3f64.sqrt()), // Beta(2/3, 1/3)
        // Narrow peaks: width times sqrt(pi), and pi over the square root
        ("exp(-((x-3)/0.00001)^2)", "0", "10", 1e-5 * PI.sqrt()),
        ("e^(-(x-5000)^2)", "-inf", "inf", PI.sqrt()),
        ("1/(1+((x-777)/0.001)^2)", "-inf", "inf", 0.001 * PI),
    ] {
        assert!(near(get(&f(g, a, b).unwrap(), "Integral (signed)"), v), "{g}: {}", f(g, a, b).unwrap());
    }
}

/// Reference: mpmath 1.4.1 with 25 digits. cos(a/x) has x cos(a/x) + a Si(a/x).
#[test]
fn swinging_functions_mpmath() {
    for (g, a, b, v) in [
        ("sin(1/x)", "0", "1", 0.504067061906928),
        ("cos(1.98/x)", "-4.7", "0.2", 2.01032380381936),
        ("cos((2.4x+2.65)/(1.95x-1.19))", "-1.3", "2.4", -0.0985126898021689),
        ("sin(x)*sin(1.4142x)/x^2", "1", "inf", 0.366740561506572),
        ("sin(11x)/x+sin(12x)/x+sin(13x)/x+sin(14x)/x", "1", "inf", 0.144334485766996),
    ] {
        assert!(near(get(&f(g, a, b).unwrap(), "Integral (signed)"), v), "{g}: {}", f(g, a, b).unwrap());
    }
    let r = f("|sin(x)|/x^2", "1", "inf").unwrap();
    assert!(near(get(&r, "Integral (signed)"), 0.774429907368407), "{r}");
    let r = f("cos(cbrt((2.14x-2.29)*x))", "-4", "2.5").unwrap();
    assert!(near(get(&r, "Integral (signed)"), -0.796999248950774) && near(get(&r, "Total area (unsigned)"), 3.97708416864484), "{r}");
}

/// x^3 - x from -1 to 2: 1/4 above from -1 to 0, 1/4 below from 0 to 1, 9/4 above from 1 to 2.
#[test]
fn signed_and_total() {
    let r = f("x^3 - x", "-1", "2").unwrap();
    assert!(r.starts_with("Integral (signed): 2.25\nTotal area (unsigned): 2.75\n  above the x-axis: 2.5\n  below the x-axis: 0.25\n"), "{r}");
    let r = f("x^3 - x", "2", "-1").unwrap();
    assert!(r.starts_with("Integral (signed): -2.25\nTotal area (unsigned): 2.75\n") && r.contains("sign of the integral is reversed"), "{r}");
    let r = f("sin(x)", "0", "2*pi").unwrap();
    assert!(r.starts_with("Integral (signed): 0\nTotal area (unsigned): 4\n") && r.contains("Angles are in radians"), "{r}");
    assert!(f("-x^2", "0", "3").unwrap().contains("All of it is below the x-axis"));
    assert!(f("x^2", "0", "3").unwrap().contains("Total area: the same"));
    // sin(1000x): zeros every pi/1000; (1 - cos(1e5))/1000 and 2/pi per unit, scipy on |sin|
    let r = f("sin(1000x)", "0", "100").unwrap();
    assert!(near(get(&r, "Integral (signed)"), (1.0 - 1e5f64.cos()) / 1000.0), "{r}");
    let r = f("sin(x)/x", "0", "inf").unwrap();
    assert!(r.contains("Total area (unsigned): infinite") && r.contains("cancel more and more"), "{r}");
    assert!(f("x^2", "1", "1").unwrap().starts_with("Integral: 0"));
}

/// Textbook: the power p of 1/x^p decides, and logarithms at p = 1.
#[test]
fn divergence() {
    for (g, a, b, words) in [
        ("1/x", "-1", "1", "has no value"),
        ("1/x", "1", "inf", "is +infinity"),
        ("1/x^2", "-1", "1", "is +infinity"),
        ("1/x^2", "1", "-1", "is -infinity"),
        ("1/(x^2-2x+1)", "0", "3", "at x = 1:"),
        ("tan(x)", "0", "3", "at x = 1.57079632679:"),
        ("1/(x*ln(x))", "0", "0.5", "is -infinity"),
        ("1/(x*ln(x))", "2", "inf", "is +infinity"),
        ("1/(1-x)^1.01", "0", "1", "is +infinity"),
        ("x/x^3", "-0.5", "3", "is +infinity"),
        ("sin(x)", "0", "inf", "has no value"),
        ("x*sin(x)", "0", "inf", "has no value"),
        ("(2+sin(x))/x", "1", "inf", "is +infinity"),
        ("sqrt(x^2+1)-x", "0", "inf", "is +infinity"),
        ("5", "0", "inf", "is +infinity"),
        ("e^x", "0", "inf", "is +infinity"),
        ("e^(1/x)", "0", "1", "is +infinity"),
    ] {
        let r = f(g, a, b).unwrap();
        assert!(r.starts_with("The integral diverges") && r.contains(words) && r.contains("Total area (unsigned): infinite"), "{g}: {r}");
    }
    assert!(f("1/x", "-1", "1").unwrap().contains("do not cancel"));
    // and these do converge: 1/ln(2), 1/1000 -> 1000
    assert!(near(get(&f("1/(x*ln(x)^2)", "0", "0.5").unwrap(), "Integral (signed)"), 1.0 / 2f64.ln()));
    assert!(near(get(&f("1/x^1.001", "1", "inf").unwrap(), "Integral (signed)"), 1000.0));
}

#[test]
fn no_value() {
    refused(f("sqrt(x)", "-1", "1"), &["no real value from x = -1 to x = 0"]);
    refused(f("x^0.2", "-1", "1"), &["x^(1/5)"]);
    refused(f("sqrt(x-1)", "0", "3"), &["from x = 0 to x = 1."]);
    refused(f("e^(x^2)", "0", "100"), &["1e308"]);
    refused(f("sin(1000000/x)", "0", "1"), &["times or more between the limits", "closer together"]);
    refused(f("x", "inf", "inf"), &["Change one"]);
    refused(f("x", "", "1"), &["From is missing"]);
    refused(f("x", "0", "a"), &["To:", "must be a number"]);
    refused(f("x", "0", "1e16"), &["out of range"]);
    refused(f("", "", ""), &["Enter a function"]);
    refused(solve(&Input { function: "x", data: "1,2", ..Default::default() }).map(|s| s.report), &["Clear one"]);
    refused(solve(&Input { from: "0", data: "1,2\n2,3", ..Default::default() }).map(|s| s.report), &["Clear them"]);
    assert!(f("0*x", "0", "1").unwrap().contains("f was 0 at every point"));
}

/// Inputs that a person could mean in two ways.
#[test]
fn two_readings_are_refused() {
    for (g, words) in [
        ("log(x)", "ln(x), log10(x)"),
        ("x^1/2", "x^(1/2)"),
        ("e^-x^2/2", "e^(-x^2/2)"),
        ("e^2x", "e^(2x)"),
        ("1/2x", "1/(2x)"),
        ("1/2 x", "1/(2x)"),
        ("x/2(x+1)", "1/(2x)"),
        ("x2", "x*2 or x^2"),
        ("x 2", "x*2 or x^2"),
        ("xy", "x*y"),
        ("xe^x", "x*e"),
        ("xsin(x)", "x*sin"),
        ("sinx", "sin(x)"),
        ("sin x^2", "in brackets"),
        ("sin^-1(x)", "asin(x) or 1/sin(x)"),
        ("2e-3x", "power of ten or a product"),
        ("e(x)", "exp(...)"),
        ("1,500*x", "“1.500” or “1500”"),
        ("0,5*x", "write “0.5”"),
        ("√2x", "√(2x)"),
        ("a*x^2", "a and x"),
        ("X + x", "capitals"),
        ("sin(30°)", "radians"),
        ("x^2 = 4", "without an equals sign"),
        ("x!", "24 for 4!"),
        ("2 3", "no sign"),
        ("1.000,5*x", "write “1000.5” instead of “1.000,5”"),
        ("1,234,567*x", "write “1234567” instead"),
        ("log_1(x)", "must be positive and not 1, but here it is 1"),
        ("log_(-2)(x)", "but here it is -2"),
        ("x/(2-2)", "division by zero"),
        ("sqrt(-2)*x", "“sqrt(-2)” has no real value"),
        ("(x", "closing bracket is missing"),
        ("x)", "without an opening"),
        ("x^2 dt", "same letter"),
        ("löwe", "has no meaning"),
    ] {
        refused(f(g, "1", "2"), &["Function", words]);
    }
    refused(f("x", "0", "1,500"), &["To:", "“1.500” or “1500”"]);
    refused(f("x", "0", "0,5"), &["To:", "“0.5”"]);
    refused(f("x", "0 to 3", "3"), &["From:", "more than one value"]);
    for (b, words) in [("0,5", "a decimal comma or several points"), ("1 2", "Write a comma between"), ("inf", "not possible here"), ("x", "must be a number")] {
        refused(solve(&Input { function: "x", from: "0", to: "3", breaks: b, ..Default::default() }).map(|s| s.report), &["Break points", words]);
    }
}

#[test]
fn readings_with_a_note() {
    for (g, read, note) in [
        ("-x^2", "-x^2", "-x^2 was read as -(x^2)"),
        ("x^3/2", "x^3/2", "x^3/... was read as (x^3)/..."),
        ("2^x^2", "2^(x^2)", "from the right"),
        ("sin^2(x)", "sin(x)^2", "was read as (sin(...))^2"),
        ("sin 2x", "sin(2*x)", "sin without brackets"),
        ("1.500x", "1.500*x", "The point in 1.500 was read as the decimal mark, not as a separator for thousands (1500)"),
        ("x/1.001", "x/1.001", "The point in 1.001 was read as the decimal mark, not as a separator for thousands (1001)"),
        ("0^0*x", "0^0*x", "0^0 was taken as 1"),
        ("2e3*x", "2e3*x", "power of ten"),
        ("x^2 dx", "x^2", "only names the variable"),
        ("2e^x", "2*e^x", ""),
        ("f(t) = 3t²", "3*t^2", ""),
        ("2|x|(x+1)", "2*abs(x)*(x + 1)", ""),
        ("x sin(x)", "x*sin(x)", ""),
        ("√(x)·π", "sqrt(x)*pi", ""),
        ("ARCSIN(x/9)", "asin(x/9)", ""),
    ] {
        let r = f(g, "1", "2").unwrap();
        assert!(r.contains(&format!(" = {read}, from")) && r.contains(note), "{g}: {r}");
    }
    let r = solve(&Input { function: "x", from: "0", to: "1", breaks: "0.5, 7", ..Default::default() }).unwrap().report;
    assert!(r.contains("not used: 7."), "{r}");
}

/// Whatever is shown as read can be entered again and means the same.
#[test]
fn shown_formula_can_be_entered() {
    for g in ["-x^2+(-x)^2", "1-(2-x)", "x/(2*x)/3", "2^(-x)", "-(x+1)*3", "(x^2)^3", "-(-x)", "log_(1/2)(x)*log_3(x)", "x*-2", "(-2)^2*x", "1/(x/2)", "2^-x^2"] {
        let r = f(g, "1", "2").unwrap();
        let shown = r.split(" = ").nth(1).unwrap().split(", from").next().unwrap().to_string();
        assert_eq!(get(&r, "Integral (signed)"), get(&f(&shown, "1", "2").unwrap(), "Integral (signed)"), "{g} {shown}");
    }
}

/// Reference: scipy.integrate.trapezoid and simpson 1.18.1.
#[test]
fn data_scipy() {
    for (x, y, trapezoid, simpson) in [
        (&[0.0, 1.0, 2.0, 3.0, 4.0][..], &[0.0, 1.0, 4.0, 9.0, 16.0][..], 22.0, 64.0 / 3.0),
        (&[0.0, 1.0, 2.5, 3.0, 4.5], &[1.0, -2.0, 3.0, 0.5, 2.0], 3.0, -0.59722222222222),
        (&[0.0, 1.0, 2.0, 3.0], &[2.0, 3.0, -1.0, 4.0], 5.0, 5.0833333333333),
        (&[0.0, 0.5, 1.0, 1.5, 2.0, 2.5], &[0.0, 0.4, 0.9, 1.2, 0.7, 0.1], 1.625, 1.6875),
        (&[0.0, 1.0, 3.0, 4.0, 8.0, 9.0], &[0.0, 2.0, 1.0, 5.0, 3.0, 1.0], 25.0, 36.05),
    ] {
        for (sep, comma) in [(", ", false), (";", true), ("\t", true), (" ", false)] {
            let text: Vec<String> = x.iter().zip(y).map(|(x, y)| format!("{x}{sep}{y}")).collect();
            let text = if comma { text.join("\n").replace('.', ",") } else { text.join("\r\n") };
            let r = d(&text).unwrap();
            assert!(near(get(&r, "Integral (signed), trapezoid rule"), trapezoid), "{r}");
            assert!((get(&r, "Integral (signed), Simpson's rule").0 - simpson).abs() < 1e-10, "{r}");
        }
    }
}

/// By hand: 1, -1, 1 makes triangles of 1/4 above, 1/2 below and 1/4 above.
#[test]
fn data_total_area() {
    let r = d("0,1\n1,-1\n2,1").unwrap();
    assert!(r.starts_with("Integral (signed), trapezoid rule: 0\nTotal area (unsigned): 1\n  above the x-axis: 0.5\n  below the x-axis: 0.5\n"), "{r}");
}

#[test]
fn data_as_people_paste_it() {
    for (text, trapezoid, note) in [
        ("(0,0), (1,1), (2,4)", 3.0, ""),
        ("[[0, 0], [1, 1], [2, 4]]", 3.0, ""),
        ("(0,5; 1,25) (1,5; 2)", 1.625, "“0,5” is 0.5"),
        ("Time (s),Speed (m/s)\n0,0\n1,1\n2,4", 3.0, "Line 1 was taken as a heading"),
        ("| x | y |\n|---|---|\n| 0 | 1 |\n| 1 | 2 |", 1.5, "heading"),
        ("x: 0 1 2\ny: 0 1 4", 3.0, "first row was read as x"),
        ("2,4\n0,0\n1,1", 3.0, "They were sorted"),
        ("0,0\n0,0\n1,1", 0.5, "1 repeated point was left out"),
        ("0,0\n1,1\n1,5\n2,2", 4.0, "vertical step"),
        ("0 s, 0 m/s\n1 s, 3 m/s", 1.5, "unit “m/s” of the y values"),
        ("0;1,500\n1;2,25", 1.875, "“1,500” was read as 1.5, because “2,25”"),
        ("0;1,500\n1;2.25", 751.125, "“1,500” was read as 1500, because “2.25”"),
        ("0;1.500\n1;2.250", 1.875, "“1.500” was read as 1.5, with the point"),
        ("0 1,5\n1 2,5\n2 4", 5.25, "“1,5” is 1.5"),
        ("1e3,2\n2e3,4", 3000.0, ""),
        ("0;1 500\n1;2 000", 1750.0, "“1 500” was read as the one number 1500"),
        ("0;1,234,567\n1;1", 617284.0, "“1,234,567” was read as the one number 1234567"),
        // By hand: (5 + 6)/2 * 1/2 + (6 + 7)/2 * 1
        ("1/2,5\n1,6\n2,7", 9.25, "“1/2” was read as a fraction: 0.5"),
        // By hand: 150/2 + (150 + 4)/2
        ("0,0\n1,1.5e2\n2,4", 152.0, ""),
        ("0;0\n1;1,5e2\n2;4", 152.0, "“1,5e2” is 150"),
        // By hand, in order (0.5, 2), (1, 1), (3, -0.5): 0.75 + 0.5
        ("1.,1\n.5,2\n+3,-.5", 1.25, "They were sorted"),
        // The 0 behind the name is a value: (5 + 1)/2 + (1 + 4)/2 + (4 + 9)/2
        ("x: 0,1,2,3\ny: 5,1,4,9", 12.0, "first row was read as x"),
        ("0 min,5 mg/L\n1 min,6 mg/L", 5.5, "unit “mg/L” of the y values"),
        ("\u{feff}0,1,\n1,2,", 1.5, ""),
    ] {
        let r = d(text).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert!(near(get(&r, "Integral (signed), trapezoid rule"), trapezoid) && r.contains(note), "{text}: {r}");
    }
}

/// Comma lines that could also be single numbers with thousands separators: read as x and y, and shown.
#[test]
fn comma_pair_is_shown() {
    assert!(d("1,500\n2,700").unwrap().contains("from (1, 500) to (2, 700)"));
}

#[test]
fn unclear_data_is_refused() {
    for (text, words) in [
        ("0,5 1,25\n1,5 2,25", "decimal commas or several values"),
        ("0,1 500\n1,2 000", "decimal commas or several values"),
        ("0;1,500\n1;2,000", "1.5 or 1500"),
        ("0;2000,000\n1;3000,000", "2000 or 2000000"),
        ("0;1,5\n1;2.5", "different decimal marks"),
        ("0 1 500\n1 2 000", "3 values"),
        ("0,1,2\n1,2,3\n2,3,4", "delete the other columns"),
        ("0,0 1,1 2,4", "one point per line"),
        ("1\n2\n3", "only one value"),
        ("0,1\n1,\n2,1", "Line 2: a value is missing"),
        ("0,1\n1,NaN\n2,1", "“NaN” is not a number"),
        ("0,1\nO,2\n2,1", "“O” is not a number"),
        ("x,5\n1,2\n2,1", "Line 1: “x”"),
        ("about 5, 3\n6, 7", "“about 5”"),
        ("5 kg (net), 3\n6, 7", "not clear"),
        ("0 s, 0 m\n1 s, 3 km", "different units"),
        ("0 s, 0 mm\n1 s, 3 Mm", "different units"),
        ("0,0\n1,5\n2,2\n1,1", "several y values"),
        ("1,1\n1,2", "two points with different x"),
        ("(0,1) and (2,3)", "stands between"),
        ("(0,5, 1,25)", "semicolon"),
        ("x,y", "no numbers"),
        // What stands behind the digits belongs to the number
        ("0,0\n1,1\n2,4\n3,1_000", "“1_000”"),
        ("0,0\n1,1\n3,0x10", "“0x10” is not clear"),
        ("0,0\n1,2d3\n2,3", "Write powers of ten as 2e3"),
        ("0,1d3\n1,2d3", "Write powers of ten as 2e3"),
        ("0,0\n1,1O\n2,3", "has the letter O"),
        ("0,0\n1,2k\n2,3", "Write all digits"),
        ("0,1k\n1,2k", "Write all digits"),
        ("1/2/2024,5\n1/3/2024,6", "not a clear fraction"),
        ("1/0,5\n1,6", "not a clear fraction"),
        ("0,0 m\n1,2 m\n2,3", "“0 m” in line 1 has something behind the number, but “3” in line 3 has not"),
        ("0,1,000\n1,2,000", "write the number without it: 0,1000"),
        ("0,100,200\n1,200,300", "Write thousands without a comma (0,100200)"),
    ] {
        refused(d(text), &["Data", words]);
    }
    refused(d(&"1,2\n".repeat(MAX_POINTS + 1)), &["at most 10000"]);
    refused(d(&"1".repeat(MAX_DATA_CHARS + 1)), &["300000 characters"]);
}

#[test]
fn limits_and_odd_input() {
    refused(f(&"x+".repeat(300), "0", "1"), &["500 characters"]);
    for g in ["(".repeat(200), "-".repeat(200) + "x", "2^".repeat(200) + "x", "|".repeat(99), "√".repeat(300), "sin ".repeat(100)] {
        assert!(f(&g, "0", "1").is_err());
    }
    for c in ["é", "²", "π", "∞", "√", "😀", "−", "x^", "1e", ".", "_", "log_", "sin", "|", "e", "1e999", "x^²", "x_", "(0,", ",", ";", "\t", "-", "1;", "((", "1e5e5"] {
        for g in [c.to_string(), format!("{c}{c}"), format!("x{c}"), format!("{c}x"), format!("1{c}2")] {
            let _ = f(&g, "0", "1");
            let _ = f("x", &g, "1");
            let _ = solve(&Input { function: "x", from: "0", to: "1", breaks: &g, data: "" });
            let _ = d(&g);
            let _ = d(&format!("0,1\n{g}\n2,3"));
        }
    }
}

#[test]
fn picture() {
    let s = solve(&Input { function: "x^3 - x", from: "-1", to: "2", ..Default::default() }).unwrap().svg;
    assert!(s.starts_with("<svg") && s.ends_with("</svg>") && s.contains("above the axis") && s.contains("below the axis"));
    for (g, a, b) in [("1/x", "-1", "1"), ("tan(x)", "0", "9"), ("e^(-x)", "0", "inf"), ("1e-50*x", "0", "1"), ("0", "0", "1"), ("1/x^20", "0", "1"), ("sin(x)", "0", "inf"), ("x", "1e15", "-1e15")] {
        let s = solve(&Input { function: g, from: a, to: b, ..Default::default() }).unwrap().svg;
        assert!(!s.contains("NaN") && !s.contains("inf") && s.len() < 100_000, "{g}");
    }
    // Few enough waves to see them, although most of the area needs a much longer range
    let s = solve(&Input { function: "sin(x)/x", from: "0", to: "inf", ..Default::default() }).unwrap().svg;
    assert!(s.contains(">10</text>") && !s.contains(">1000</text>"));
    // Names from the visitor stay text
    let s = solve(&Input { data: "<b>,</b>\n0,1\n1,2", ..Default::default() }).unwrap();
    assert!(!s.svg.contains("<b>"));
    let many: String = (0..MAX_POINTS).map(|i| format!("{i},{}\n", (i as f64 * 0.1).sin())).collect();
    assert!(solve(&Input { data: &many, ..Default::default() }).unwrap().svg.len() < 200_000);
}

#[test]
fn numbers_as_text() {
    for (v, e, t) in [(2.0, 1e-15, "2"), (0.1 + 0.2, 1e-16, "0.3"), (1e-17, 1e-16, "0"), (1.77245, 3e-4, "1.7725 ± 0.0003"), (5.49442958507387e-61, 1e-74, "5.49442958507e-61"), (1234567.0, 2.0, "1234567 ± 2"), (-2e20, 0.0, "-2e20")] {
        assert_eq!(value(v, e), t);
    }
    assert_eq!((show::error(0.00012).as_str(), show::error(3e-15).as_str(), show::error(0.96).as_str()), ("0.0002", "3e-15", "1"));
}

/// Growing waves. The sign follows from the antiderivative: e^x (c + (sin(5x) - 5cos(5x))/26) for
/// e^x (c + sin(5x)) stays on one side of 0 only if c is above 1/sqrt(26) = 0.196.
#[test]
fn growing_waves() {
    for g in [
        "e^(0.5x) cos(3x)", "e^(0.5x) cos(2x)", "1.5^x cos(3x)", "e^x sin(5x)", "e^(2x) sin(5x)", "e^x sin(10x)", "e^(0.5x) sin(5x)", "cosh(x) cos(4x)",
        "e^x sin(x)", "2^x sin(5x)", "e^(0.01x) sin(x)", "e^(20x) sin(x)", "x^5 sin(x)", "sqrt(x) sin(x)", "e^x (0.15+sin(5x))", "e^(0.1x) (sin(x)+sin(1.3x))",
    ] {
        match f(g, "0", "inf") {
            Ok(r) => assert!(r.contains("has no value") && r.contains("f keeps swinging"), "{g}: {r}"),
            Err(e) => assert!(g == "e^(20x) sin(x)" && e.contains("not clear"), "{g}: {e}"),
        }
    }
    for (g, a, b, sign) in [("sqrt(x) sin(x)+0.1", "0", "inf", "+"), ("sqrt(x) sin(x)-0.1", "0", "inf", "-"), ("e^x (0.3+sin(5x))", "0", "inf", "+"), ("e^x (sin(5x)-0.3)", "0", "inf", "-"), ("e^(-x) (0.3+sin(5x))", "-inf", "0", "+")] {
        let r = f(g, a, b).unwrap();
        assert!(r.contains(&format!("is {sign}infinity")), "{g}: {r}");
    }
    assert!(f("e^(-x) sin(5x)", "-inf", "0").unwrap().contains("has no value"));
}
