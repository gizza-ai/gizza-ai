use crate::{run, Report, Value};

fn ok(op: &str, a: &str, b: &str, c: &str, k: &str) -> Report {
    run(op, a, b, c, k).unwrap_or_else(|e| panic!("{op} {a:?} {b:?} {c:?} {k:?}: {e}"))
}

/// Text of the named result.
fn text(op: &str, a: &str, b: &str, name: &str) -> String {
    let r = ok(op, a, b, "", "");
    r.items.iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no {name}")).text.clone()
}

fn value(op: &str, a: &str, b: &str, name: &str) -> f64 {
    match ok(op, a, b, "", "").items.iter().find(|i| i.name == name).map(|i| i.value.clone()) {
        Some(Value::Number(n)) => n,
        v => panic!("{name}: {v:?}"),
    }
}

/// How vector a is read.
fn read(a: &str) -> String {
    ok("magnitude", a, "", "", "").inputs[0].1.clone()
}

fn error(op: &str, a: &str, b: &str) -> String {
    match run(op, a, b, "", "") {
        Err(e) => e,
        Ok(r) => panic!("{a:?} {b:?} was accepted: {}", r.text()),
    }
}

// Given with the order for this tool; numpy gives the same (cross, norm, dot, arccos).
#[test]
fn order_values() {
    let (a, b) = ("(1, 2, 3)", "(4, 5, 6)");
    assert_eq!(text("dot", a, b, "dot_product"), "a · b = 32");
    assert_eq!(text("cross", a, b, "cross_product"), "a × b = (-3, 6, -3)");
    assert_eq!(text("magnitude", a, "", "magnitude_a"), "|a| = √14 ≈ 3.741657387");
    assert!(text("cross", a, b, "cross_magnitude").ends_with("= √54 = 3√6 ≈ 7.348469228"));
    assert!((value("angle", a, b, "angle_degrees") - 12.9332).abs() < 5e-5);
    assert!((value("angle", a, b, "angle_radians") - 0.225726).abs() < 5e-7);
    assert_eq!(
        text("projection", a, b, "vector_projection"),
        "Projection of a on b = (128/77, 160/77, 192/77) ≈ (1.662337662, 2.077922078, 2.493506494)"
    );
    assert!((value("projection", a, b, "scalar_projection") - 3.646738).abs() < 5e-7);
    let r = ok("triple", "1 0 0", "0 1 0", "1 1 5", "");
    assert_eq!(r.items[0].text, "a · (b × c) = (a × b) · c = 5");
}

// numpy.cross, examples in the NumPy reference: [1,2,3]×[4,5,6], [1,2]×[4,5,6] (the third
// component is taken as 0), [1,2]×[4,5] (only the z-component).
#[test]
fn numpy_manual_cross() {
    let r = ok("cross", "1, 2", "4, 5, 6", "", "");
    assert_eq!(r.items[0].text, "a × b = (12, -6, -3)");
    assert!(r.notes[0].contains("a has 2 numbers. A 0 was added as the third"), "{:?}", r.notes);
    let r = ok("cross", "1, 2", "4, 5", "", "");
    assert_eq!(r.items[0].text, "a × b (2D: only the z-component) = -3");
    assert!(r.items[0].steps.iter().any(|s| s == "As a 3D vector: a × b = (0, 0, -3)"));
}

// numpy.linalg.norm, example in the NumPy reference: norm(arange(9) - 4) = 7.745966692414834
#[test]
fn numpy_manual_norm() {
    assert_eq!(value("magnitude", "-4 -3 -2 -1 0 1 2 3 4", "", "magnitude_a"), 7.745966692414834);
    assert!(text("magnitude", "-4 -3 -2 -1 0 1 2 3 4", "", "magnitude_a").contains("= √60 = 2√15 ≈"));
}

// Wikipedia, "Dot product": [1, 3, -5] · [4, -2, -1] = 3
#[test]
fn wikipedia_dot() {
    let r = ok("dot", "[1, 3, −5]", "[4, −2, −1]", "", "");
    assert_eq!(r.items[0].text, "a · b = 3");
    assert_eq!(r.items[0].steps, ["a · b = 1×4 + 3×(-2) + (-5)×(-1) = 4 - 6 + 5 = 3"]);
}

// Exact trigonometric values (any table): 30°, 45°, 60°, 90°, 120°, 135°, 150°, 180°, 0°
#[test]
fn exact_angles() {
    for (a, b, degrees, radians) in [
        ("1 1 0", "0 1 1", "60°", "π/3"),
        ("1 0", "1 1", "45°", "π/4"),
        ("1 0", "0 -7", "90°", "π/2"),
        ("1 1 0", "0 -1 -1", "120°", "2π/3"),
        ("-1 0", "1 1", "135°", "3π/4"),
        ("2 1 1", "1 1 0", "30°", "π/6"),
        ("2 1 1", "-1 -1 0", "150°", "5π/6"),
        ("0.1 0.2 0.3", "0.3 0.6 0.9", "0°", "0"),
        ("1/3 1/7", "-1 -3/7", "180°", "π"),
    ] {
        let r = ok("angle", a, b, "", "");
        assert_eq!((r.items[0].exact.as_deref(), r.items[1].exact.as_deref()), (Some(degrees), Some(radians)), "{a} {b}");
        let Value::Number(n) = r.items[0].value else { panic!() };
        assert_eq!(format!("{n}°"), degrees);
    }
}

// mpmath 1.3 with 60 digits: acos(a·b / (|a||b|)) for nearly parallel vectors, where acos on
// 64-bit numbers gives 0.
#[test]
fn nearly_parallel() {
    let v = value("angle", "1 1", "1 1.0000000001", "angle_radians");
    assert!((v / 4.99999999975e-11 - 1.0).abs() < 1e-13, "{v}");
    let r = ok("angle", "1 0", "1e-13 1", "", "");
    assert!(r.items[0].text.ends_with("≈ 90°") && r.notes[0].contains("not exactly 90°"), "{:?}", r.notes);
}

// 3-4-5 and 5-12-13 triangles, and sympy: sqrt(Rational(1,4)+Rational(1,9)) = sqrt(13)/6
#[test]
fn roots() {
    assert_eq!(text("magnitude", "3 4", "", "magnitude_a"), "|a| = 5");
    assert_eq!(text("magnitude", "0.5; 1.2", "", "magnitude_a"), "|a| = 1.3");
    assert_eq!(text("magnitude", "1/2, 1/3", "", "magnitude_a"), "|a| = √13/6 ≈ 0.6009252126");
    assert_eq!(text("magnitude", "0.1 0.2 0.3", "", "magnitude_a"), "|a| = √14/10 ≈ 0.3741657387");
    assert_eq!(text("unit", "3 -4", "", "unit_a"), "Unit vector of a = (3/5, -4/5) = (0.6, -0.8)");
    assert_eq!(text("magnitude", "0 0", "", "magnitude_a"), "|a| = 0");
}

#[test]
fn no_noise() {
    assert_eq!(text("add", "0.1 0.7", "0.2 0.1", "sum"), "a + b = (0.3, 0.8)");
    assert_eq!(text("dot", "1e50 1 -1e50", "1 1 1", "dot_product"), "a · b = 1");
    assert_eq!(text("dot", "1.6e-19 0", "2 1", "dot_product"), "a · b = 3.2e-19");
    assert_eq!(text("subtract", "1 2", "1 2", "difference"), "a - b = (0, 0)");
    assert_eq!(ok("scale", "1 -2 0", "", "", "-1/2").items[0].text, "(-1/2) × a = (-1/2, 1, 0) = (-0.5, 1, 0)");
    assert_eq!(text("dot", "12345678901 1", "12345678901 0", "dot_product"), "a · b = 152415787526596567801");
}

// A rounded value never looks exact
#[test]
fn rounded_steps() {
    let r = ok("projection", "1/3, 99999999999999999999999/7", "123456789.123456789, 2", "", "");
    assert_eq!(r.items[0].text, "Projection of a on b ≈ (2.314285733e14, 3749142.918)");
    assert!(r.items[0].steps[2].contains("= (≈1874571.459) × ("), "{:?}", r.items[0].steps);
}

#[test]
fn forms() {
    for t in ["(1,2,3)", "(1, 2, 3)", "<1,2,3>", "[1 2 3]", "1 2 3", "{1, 2, 3}", "⟨1, 2, 3⟩", "1;2;3", "[1; 2; 3]", "( 1 , 2 , 3 )", "1\n2\n3", "1,\n2,\n3", "1\t2\t3", "1i + 2j + 3k", "i+2j+3k", "3k + i + 2j", "î + 2ĵ + 3k̂", "(i + 2*j + 3 k)"] {
        assert_eq!(read(t), "(1, 2, 3)", "{t}");
    }
    for (t, v) in [
        ("1i + 2j − 3k", "(1, 2, -3)"),
        ("i − k", "(1, 0, -1)"),
        ("-i", "(-1, 0)"),
        ("2i + -3j", "(2, -3)"),
        ("1,5i - 1/2 k", "(1.5, 0, -1/2)"),
        ("1,5; 2,5", "(1.5, 2.5)"),
        ("1.50, -.5", "(1.5, -0.5)"),
        ("- 3, + 4", "(-3, 4)"),
        ("2/4 -3", "(1/2, -3)"),
        ("1 -3", "(1, -3)"),
        ("1e3, 1.6E-19", "(1000, 1.6e-19)"),
    ] {
        assert_eq!(read(t), v, "{t}");
    }
}

// Inputs that a person can mean in two ways
#[test]
fn two_meanings() {
    assert!(error("magnitude", "1,5, 2,5", "").contains("not clear which are decimal commas"));
    assert!(error("magnitude", "1,5 2,5", "").contains("not clear which are decimal commas"));
    assert!(error("magnitude", "1,000, 2", "").contains("not clear which are decimal commas"));
    assert!(error("magnitude", "1,000,2,000", "").contains("extra 0"));
    assert!(error("magnitude", "1,05,2,05", "").contains("(1,05; 2,05)"));
    assert!(error("magnitude", "1,500; 2", "").contains("can be 1500 or 1.500"));
    assert_eq!(read("1,125; 2,5"), "(1.125, 2.5)");
    assert!(error("magnitude", "1.5; 2,5", "").contains("Write all of them with a point"));
    assert!(error("magnitude", "1 1/2 3", "").contains("two numbers or one mixed number"));
    assert!(error("magnitude", "1 - 3", "").contains("is not one number"));
    assert!(error("magnitude", "1 2; 3 4", "").contains("more than one number"));
    assert!(error("magnitude", "3 + 2i", "").contains("\"3\" has no i, j or k"));
    assert!(error("magnitude", "2i + 3", "").contains("Complex numbers are not supported"));
    let r = ok("magnitude", "1,5,2,5", "", "", "");
    assert_eq!(r.inputs[0].1, "(1, 5, 2, 5)");
    assert!(r.notes[0].contains("read as 4 numbers. For (1.5, 2.5) write 1,5; 2,5"), "{:?}", r.notes);
    assert!(ok("magnitude", "1.500 2.300", "", "", "").notes[0].contains("If you mean 1500"));
    assert!(ok("magnitude", "1.500 2.5", "", "", "").notes.is_empty());
    assert!(run("scale", "1 2", "", "", "1,500").unwrap_err().contains("scalar: \"1,500\" can be 1500 or 1.500"));
    assert_eq!(ok("scale", "1 2", "", "", "1,5").items[0].text, "1.5 × a = (1.5, 3)");
    let r = ok("dot", "3i + 2j", "1 1 1", "", "");
    assert_eq!(r.notes, ["a has no k part, so it was read as (3, 2, 0)."]);
}

#[test]
fn refused() {
    for t in [
        "", "5", "(5)", "()", "1,2,", "1,,2", ",1,2", "1;2;", "(1,2", "1,2)", "(1,2]", "((1,2))", "(1,2),(3,4)", "2(1,2)", "(1,2)T", "a = (1,2)", "v: 1, 2", "1, x", "sqrt(3), 1",
        "√3, 1", "π, 1", "1/0, 1", "1/2/3, 1", "1.5/2, 1", "1-2, 3", "--1, 2", "+-1, 2", "1:2:3", "1|2|3", "1 2 3 4 5 6 7 8 9 10 11", "1e51, 1", "1e-51, 1", "1e999, 1", "1e, 2", "e, 1", "05, 1",
        "0x10, 1", "1_000, 2", "1'000, 2", "5%, 2", "1O, 2", "nan, 1", "inf, 1", "２, 1", "2I + 3J", "2i 3j", "ij", "2i + 3i", "2i, 3j", "2x + 3y", "2i - -3j", "1 2 i", "2^3, 1", "$1, 2", "about 1, 2",
        "1.2.3, 4", "1, 2 3", "[[1],[2]]", "é, 1", "日本", "1..3", "*i + j", "1 . 2", "5 - , 2",
    ] {
        error("magnitude", t, "");
    }
    error("magnitude", &"1".repeat(31), "");
    assert!(error("magnitude", &"1, ".repeat(5000), "").contains("longer than 1000"));
    assert!(error("magnitude", &"é".repeat(900), "").chars().count() < 250);
}

#[test]
fn zero_vector() {
    assert!(error("angle", "0 0 0", "1 2 3").starts_with("a: Angle between a and b: not defined"));
    assert!(error("angle", "1 2 3", "0 0 0").starts_with("b: "));
    assert!(error("unit", "0 0", "").contains("zero vector"));
    assert!(error("projection", "1 2", "0 0").starts_with("b: "));
    assert!(text("projection", "0 0", "1 2", "vector_projection").ends_with("= (0, 0)"));
    let r = ok("all", "1 2 3", "0/5 0.0 -0", "", "");
    assert_eq!(r.items.iter().filter(|i| i.value == Value::None).count(), 3);
    assert!(!r.text().contains("NaN"));
}

#[test]
fn lengths() {
    assert!(error("dot", "1 2", "1 2 3").contains("If a lies in the xy-plane, write (1, 2, 0)"));
    assert!(error("all", "1 2 3", "1 2").starts_with("b: This has 2 numbers and a has 3"));
    assert!(error("add", "1 2 3 4", "i + j").contains("They need the same length"));
    assert!(error("cross", "1 2 3 4", "1 2 3 4").contains("needs vectors of 3 numbers"));
    assert!(run("triple", "1 2", "3 4", "5 6", "").unwrap_err().contains("needs vectors of 3 numbers"));
    assert_eq!(ok("triple", "1 2", "3 4 0", "5 6 1", "").items[0].text, "a · (b × c) = (a × b) · c = -2");
    assert!(ok("all", "1 2 3 4", "1 2 3 4", "", "").notes[0].contains("cross product is left out"));
}

#[test]
fn unused_and_missing() {
    assert!(ok("dot", "1 2", "3 4", "x", "").notes[0].contains("c was not used"));
    assert!(ok("scale", "1 2", "3 4", "", "2").notes[0].contains("b was not used"));
    assert!(ok("dot", "1 2", "3 4", "", "2").notes[0].contains("scalar was not used"));
    assert!(error("dot", "1 2", "").starts_with("b: Enter"));
    assert!(run("triple", "1 2 3", "1 2 3", "", "").unwrap_err().starts_with("c: Enter"));
    assert!(run("scale", "1 2", "", "", "").unwrap_err().starts_with("scalar: Enter"));
    assert!(run("all", "1 2", "", "3 4", "").unwrap_err().starts_with("b: Enter"));
}

#[test]
fn page_text() {
    let expected = "a = (1, 2, 3)\nb = (4, 5, 6)\n\na × b = (-3, 6, -3)\n\
        |a × b|, the area of the parallelogram = √54 = 3√6 ≈ 7.348469228\n\
        Area of the triangle, half of that = 3√6/2 ≈ 3.674234614\n\nSteps\n\
        x: 2×6 - 3×5 = 12 - 15 = -3\ny: 3×4 - 1×6 = 12 - 6 = 6\nz: 1×5 - 2×4 = 5 - 8 = -3\n\
        The order matters: b × a = (3, -6, 3)\n|a × b| = √((-3)² + 6² + (-3)²) = √(9 + 36 + 9) = √54";
    assert_eq!(ok("cross", "1 2 3", "4 5 6", "", "").text(), expected);
}
