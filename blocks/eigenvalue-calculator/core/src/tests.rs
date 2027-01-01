use super::*;

fn with(m: &str, vectors: &str, digits: f64) -> Eigen {
    eigen(m, vectors, Some(digits)).unwrap_or_else(|e| panic!("{m:?}: {e}"))
}
fn ok(m: &str) -> Eigen {
    with(m, "simple", 10.0)
}
fn err(m: &str) -> String {
    match eigen(m, "simple", None) {
        Err(e) => e,
        Ok(r) => panic!("no error for {:?}", r.matrix),
    }
}
/// "1; 2 x3" for the eigenvalues 1 and 2 (multiplicity 3).
fn values(r: &Eigen) -> String {
    let one = |e: &Eigenvalue| if e.multiplicity > 1 { format!("{} x{}", e.value, e.multiplicity) } else { e.value.clone() };
    r.eigenvalues.iter().map(one).collect::<Vec<_>>().join("; ")
}
/// Eigenvectors as "1, 0 / 0, 1", with | between eigenvalues.
fn vectors(r: &Eigen) -> String {
    let one = |e: &Eigenvalue| e.vectors.as_ref().unwrap().iter().map(|v| v.join(", ")).collect::<Vec<_>>().join(" / ");
    r.eigenvalues.iter().map(one).collect::<Vec<_>>().join(" | ")
}
fn read(m: &str) -> String {
    ok(m).matrix.iter().map(|r| r.join(" ")).collect::<Vec<_>>().join("; ")
}
/// The printed vector equals `want` up to its sign.
fn same_line(got: &[String], want: &[f64], error: f64) {
    let got: Vec<f64> = got.iter().map(|t| t.parse().unwrap()).collect();
    let near = |s: f64| got.iter().zip(want).all(|(a, b)| (a - s * b).abs() < error);
    assert!(got.len() == want.len() && (near(1.0) || near(-1.0)), "{got:?} {want:?}");
}

// ---- Known answers from other sources ----

// Wikipedia, Eigenvalues and eigenvectors: [2 1; 1 2], [2 0 0; 0 3 4; 0 4 9],
// the triangular matrix [1 0 0; 1 2 0; 2 3 3] and [4 1; 6 3]
#[test]
fn wikipedia_real() {
    let r = ok("2 1; 1 2");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("1; 3", "1, -1 | 1, 1"));
    assert_eq!(r.polynomial.as_deref(), Some("λ^2 - 4λ + 3"));
    assert_eq!(r.factored.as_deref(), Some("(λ - 1)(λ - 3)"));
    let r = ok("2 0 0; 0 3 4; 0 4 9");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("1; 2; 11", "0, 2, -1 | 1, 0, 0 | 0, 1, 2"));
    // There with the opposite sign, as det(A - λI)
    assert_eq!(r.polynomial.as_deref(), Some("λ^3 - 14λ^2 + 35λ - 22"));
    let r = ok("1 0 0; 1 2 0; 2 3 3");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("1; 2; 3", "2, -2, 1 | 0, 1, -3 | 0, 0, 1"));
    let r = ok("4 1; 6 3");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("1; 6", "1, -3 | 1, 2"));
}

// Wikipedia, same page: the cyclic permutation has the three cube roots of 1
#[test]
fn wikipedia_complex() {
    let r = ok("0 1 0; 0 0 1; 1 0 0");
    assert_eq!(values(&r), "1; -0.5 + 0.8660254038i; -0.5 - 0.8660254038i");
    assert_eq!(r.eigenvalues[1].exact.as_deref(), Some("(-1 + i√3)/2"));
    assert_eq!(r.eigenvalues[2].exact.as_deref(), Some("(-1 - i√3)/2"));
    assert_eq!((r.real_count, r.complex_count, r.diagonalizable), (1, 2, true));
    assert_eq!(vectors(&r).split(" | ").next(), Some("1, 1, 1"));
}

// Wikipedia, same page: two eigenvalues with multiplicity 2 and one eigenvector each.
// Defective matrix: [3 1; 0 3]. Generalized eigenvector: [1 1; 0 1], the 4 x 4 matrix
// with 5 (three times) and 4, and [0 4 2; -3 8 3; 4 -8 -2] with 2 (three times).
#[test]
fn wikipedia_defective() {
    let r = ok("2 0 0 0; 1 2 0 0; 0 1 3 0; 0 0 1 3");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("2 x2; 3 x2", "0, 1, -1, 1 | 0, 0, 0, 1"));
    assert!(!r.diagonalizable && r.diagonalizable_text().contains("only 2 independent eigenvectors instead of 4"));
    assert_eq!(r.factored.as_deref(), Some("(λ - 2)^2(λ - 3)^2"));
    let r = ok("3 1; 0 3");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str(), r.eigenvalues[0].geometric), ("3 x2", "1, 0", 1));
    assert_eq!(vectors(&ok("1 1; 0 1")), "1, 0");
    let r = ok("5 1 -2 4; 0 5 2 2; 0 0 5 3; 0 0 0 4");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("4; 5 x3", "14, -4, 3, -1 | 1, 0, 0, 0"));
    // SymPy 1.14 eigenvects: (2, 1, 0) and (1, 0, 1)
    let r = ok("0 4 2; -3 8 3; 4 -8 -2");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("2 x3", "2, 1, 0 / 1, 0, 1"));
    assert!(!r.diagonalizable);
}

// NumPy manual, numpy.linalg.eig: diag(1, 2, 3) and [[1, -1], [1, 1]]
#[test]
fn numpy_manual() {
    let r = with("[[1,0,0],[0,2,0],[0,0,3]]", "unit", 8.0);
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("1; 2; 3", "1, 0, 0 | 0, 1, 0 | 0, 0, 1"));
    let r = with("[[1, -1], [1, 1]]", "unit", 8.0);
    assert_eq!(values(&r), "1 + i; 1 - i");
    assert_eq!(vectors(&r), "0.70710678, -0.70710678i | 0.70710678, 0.70710678i");
    // Same page: with 1 + 1e-9 and 1 - 1e-9 on the diagonal, floats print 1 and 1.
    assert_eq!(values(&ok("1.000000001 0; 0 0.999999999")), "0.999999999; 1.000000001");
}

// MathWorks documentation of eig: Lehmer matrix
#[test]
fn matlab_lehmer() {
    let r = with("1 1/2 1/3 1/4; 1/2 1 2/3 1/2; 1/3 2/3 1 3/4; 1/4 1/2 3/4 1", "none", 5.0);
    let printed = [0.2078, 0.4078, 0.8482, 2.5362];
    assert!(r.eigenvalues.iter().zip(printed).all(|(e, want)| (e.re - want).abs() < 0.000051 && e.vectors.is_none()));
    assert!(r.symmetric && r.vector_scale.is_none() && r.complex_count == 0);
}

// MathWorks documentation of eig: circulant matrix, magic square of order 5 (values
// with 4 decimals), [1 7 3; 2 9 12; 5 22 7] and the defective [3 1 0; 0 3 1; 0 0 3]
#[test]
fn matlab_documentation() {
    let r = ok("1 2 3; 3 1 2; 2 3 1");
    assert_eq!(values(&r), "6; -1.5 + 0.8660254038i; -1.5 - 0.8660254038i");
    let r = with("17 24 1 8 15; 23 5 7 14 16; 4 6 13 20 22; 10 12 19 21 3; 11 18 25 2 9", "unit", 10.0);
    let printed = [-21.2768, -13.1263, 13.1263, 21.2768, 65.0];
    assert!(r.eigenvalues.iter().zip(printed).all(|(e, want)| (e.re - want).abs() < 0.000051 && e.im == 0.0));
    let first = |i: usize| &r.eigenvalues[i].vectors.as_ref().unwrap()[0];
    same_line(first(0), &[0.0976, 0.3525, 0.5501, -0.3223, -0.6780], 0.000051);
    same_line(first(4), &[0.4472; 5], 0.000051);
    let r = with("1 7 3; 2 9 12; 5 22 7", "unit", 10.0);
    let printed = [(-7.9759, [0.1891, -0.5816, 0.7912]), (-0.5789, [-0.9734, 0.2281, -0.0198]), (25.5548, [-0.2610, -0.5870, -0.7663])];
    for (e, (value, vector)) in r.eigenvalues.iter().zip(printed) {
        assert!((e.re - value).abs() < 0.000051);
        same_line(&e.vectors.as_ref().unwrap()[0], &vector, 0.000051);
    }
    // MATLAB prints three columns there; they are all multiples of (1, 0, 0).
    let r = ok("3 1 0; 0 3 1; 0 0 3");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("3 x3", "1, 0, 0"));
}

// NumPy 2.6.0, numpy.linalg.eig of the Lehmer matrix, run for this test
#[test]
fn numpy_run_lehmer_vectors() {
    let r = with("1 1/2 1/3 1/4; 1/2 1 2/3 1/2; 1/3 2/3 1 3/4; 1/4 1/2 3/4 1", "unit", 10.0);
    let want = [
        (0.2077754859, [-0.0693185261, 0.3617963298, -0.7693670371, 0.521893399]),
        (0.4078328841, [-0.4422228501, 0.7420398065, 0.048636017, -0.5014483167]),
        (0.8482291555, [-0.8104763801, -0.1877143926, 0.3009681046, 0.4661647178]),
        (2.5361624745, [-0.3778384973, -0.5322063962, -0.5613618264, -0.5087900565]),
    ];
    for (e, (value, vector)) in r.eigenvalues.iter().zip(want) {
        assert!((e.re - value).abs() < 1e-9);
        same_line(&e.vectors.as_ref().unwrap()[0], &vector, 1e-9);
    }
}

// SymPy 1.14, Matrix.eigenvects, run for this test: irrational eigenvalues with
// multiplicity 2 that have one eigenvector (√2) or two (√3) in the same matrix
#[test]
fn sympy_run_repeated_irrational() {
    let r = ok("0 2 1 0 0 0 0 0; 1 0 0 1 0 0 0 0; 0 0 0 2 0 0 0 0; 0 0 1 0 0 0 0 0; 0 0 0 0 0 3 0 0; 0 0 0 0 1 0 0 0; 0 0 0 0 0 0 0 3; 0 0 0 0 0 0 1 0");
    let exact: Vec<_> = r.eigenvalues.iter().map(|e| (e.exact.as_deref().unwrap(), e.multiplicity, e.geometric)).collect();
    assert_eq!(exact, [("-√3", 2, 2), ("-√2", 2, 1), ("√2", 2, 1), ("√3", 2, 2)]);
    let v = vectors(&r);
    let v: Vec<&str> = v.split(" | ").collect();
    assert_eq!(v[2], "1.414213562, 1, 0, 0, 0, 0, 0, 0");
    assert_eq!(v[3], "0, 0, 0, 0, 1.732050808, 1, 0, 0 / 0, 0, 0, 0, 0, 0, 1.732050808, 1");
    assert_eq!(r.factored.as_deref(), Some("(λ^2 - 2)^2(λ^2 - 3)^2"));
    // SymPy: eigenvalue 1 twice with (-1, 1, 0) and (-1, 0, 1), and 4 with (1, 1, 1)
    let r = ok("2 1 1; 1 2 1; 1 1 2");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("1 x2; 4", "1, -1, 0 / 1, 0, -1 | 1, 1, 1"));
}

// ---- Inputs that can be meant in two ways ----

#[test]
fn ambiguous_commas() {
    // CSV or thousands separators: only the first reading is square.
    assert_eq!(read("1,500\n2,300"), "1 500; 2 300");
    assert!(err("1,500 2\n3 4").contains("thousands separators"));
    assert!(err("1,000\n2,500").contains("thousands separator"));
    // Decimal commas
    assert_eq!(read("1,5; 2,3"), "1 5; 2 3");
    assert!(err("1,5 2,3\n4,5 6,7").contains("write decimals with a point"));
    assert!(err("1,5, 2,3\n4,5, 6,7").contains("write decimals with a point"));
    assert!(err("1,5;2,5\n3,5;4,5").contains("decimal commas"));
}

#[test]
fn ambiguous_spaces_signs_and_rows() {
    assert_eq!(read("1 -2\n3 4"), "1 -2; 3 4");
    assert!(err("1 - 2\n3 4 5").contains("sign \"-\" stands alone"));
    assert!(err("1-2 3\n4 5").contains("one sum or two entries"));
    // Mixed number or two entries: only the second reading can be square.
    assert_eq!(read("1 1/2\n1/2 1/3"), "1 1/2; 1/2 1/3");
    assert!(err("1 1/2 2\n3 4").contains("number"));
    assert!(err("1\u{a0}000 2\n3 4").contains("fixed space"));
    // One row, or a 2 x 2 matrix without line breaks
    assert!(err("4 1 6 3").contains("only one row"));
    // Semicolons between rows or between columns
    assert_eq!(read("1;2\n3;4"), "1 2; 3 4");
    // One 4 x 4 matrix or two matrices
    assert!(err("1 2 3 4\n5 6 7 8\n\n1 2 3 4\n5 6 7 8").contains("two matrices"));
    assert!(err("1 2 | 1 0\n3 4 | 0 1").contains("without bars"));
}

#[test]
fn ambiguous_matrix_or_expression() {
    // A - λI instead of A
    assert!(err("4-λ 1\n6 3-λ").contains("not A - λI"));
    assert!(err("λ-4 1\n6 λ-3").contains("not A - λI"));
    // The matrix or its power
    assert!(err("\\begin{pmatrix} 4 & 1 \\\\ 6 & 3 \\end{pmatrix}^2").contains("powers of its eigenvalues"));
    assert!(err("1+2i 1\n0 1").contains("not a number") || err("1+2i 1\n0 1").contains("complex"));
    assert!(err("2i 1\n0 1").contains("must be real numbers"));
    // 0.333 is not taken for 1/3: only the fraction gives a repeated eigenvalue.
    assert_eq!(values(&ok("1/3 0\n0 0.333")), "0.333; 0.3333333333");
    assert_eq!(values(&ok("1/3 0\n0 2/6")), "0.3333333333 x2");
}

#[test]
fn input_errors() {
    for (text, want) in [
        ("", "Enter a square matrix"),
        ("  \n ", "Enter a square matrix"),
        ("1 2 3; 4 5 6", "2 rows and 3 columns. Only a square matrix"),
        ("1 2; 3", "row 1 has 2 and row 2 has 1"),
        ("1 a; 2 3", "Row 1, column 2: \"a\" is not a number"),
        ("1 😀; 2 3", "\"😀\" is not a number"),
        ("1 1/0; 2 3", "divides by zero"),
        ("1e50 1; 1 1", "too large or too small"),
        ("1 sqrt(2); 1 1", "Functions such as sqrt(2)"),
    ] {
        let e = err(text);
        assert!(e.contains(want), "{text:?}: {e}");
    }
    for d in [1.0, 16.0, 2.5, f64::NAN, -3.0] {
        assert!(eigen("1", "", Some(d)).err().unwrap().contains("from 2 to 15"));
    }
    assert!(eigen("1", "é".repeat(99).as_str(), None).err().unwrap().contains("simple, unit or none"));
}

#[test]
fn input_formats() {
    for text in ["4 1\r\n6 3", "[[4, 1], [6, 3]]", "[4 1; 6 3]", "A = [4, 1; 6, 3]", "np.array([[4, 1], [6, 3]])", "4\t1\n6\t3", "\\begin{bmatrix} 4 & 1 \\\\ 6 & 3 \\end{bmatrix}", "+4 1.0e0; 6 3."] {
        assert_eq!(values(&ok(text)), "1; 6", "{text}");
    }
    assert_eq!(read("\u{2212}1 0; 0 1"), "-1 0; 0 1");
}

// ---- Results ----

#[test]
fn zeros_and_small_sizes() {
    let r = ok("0");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str(), r.polynomial.as_deref(), r.factored), ("0", "1", Some("λ"), None));
    let r = ok("0 0; 0 0");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("0 x2", "1, 0 / 0, 1"));
    assert!(r.diagonalizable && r.symmetric);
    // Singular: floats give values near 1e-16 instead of 0.
    let r = ok("1 2 3; 4 5 6; 7 8 9");
    assert_eq!(values(&r), "-1.11684397; 0; 16.11684397");
    assert_eq!(r.determinant, "0");
    assert_eq!(r.eigenvalues[1].vectors.as_ref().unwrap()[0], ["1", "-2", "1"]);
    // Purely imaginary: no real part such as 1e-17
    let r = ok("0 -0.1; 0.1 0");
    assert_eq!((values(&r).as_str(), vectors(&r).as_str()), ("0.1i; -0.1i", "i, 1 | -i, 1"));
    assert_eq!(r.eigenvalues[0].exact.as_deref(), Some("i/10"));
    let r = ok("0 1 0 0; -1 0 2 0; 0 -2 0 3; 0 0 -3 0");
    assert!(r.eigenvalues.iter().all(|e| e.re == 0.0 && !e.value.contains(' ')), "{}", values(&r));
}

#[test]
fn scales_of_eigenvectors() {
    assert_eq!(ok("2 1; 1 2").vector_scale.as_deref(), Some(WHOLE));
    assert_eq!(ok("1 1; 1 0").vector_scale.as_deref(), Some(LAST_ONE));
    assert!(ok("0 1 0; 0 0 1; 1 0 0").vector_scale.unwrap().contains("other entries"));
    assert_eq!(vectors(&ok("1 1; 1 0")), "-0.6180339887, 1 | 1.618033989, 1");
    // Orthonormal within the eigenspace of 1: (1, -1, 0)/√2 and (1, 1, -2)/√6
    let r = with("2 1 1; 1 2 1; 1 1 2", "unit", 6.0);
    assert_eq!(vectors(&r), "0.707107, -0.707107, 0 / 0.408248, 0.408248, -0.816497 | 0.57735, 0.57735, 0.57735");
    assert!(r.vector_scale.unwrap().contains("right angles"));
    // A 3-4-5 triangle gives short decimals without noise.
    assert_eq!(vectors(&with("9 12; 12 16", "unit", 10.0)), "0.8, -0.6 | 0.6, 0.8");
    // Whole numbers that are too long: -1 / 1234567890123456
    let r = ok("1234567890123457 1; 0 1");
    assert!(r.notes[0].contains("more than 15 digits"), "{:?}", r.notes);
    assert_eq!(vectors(&r).split(" | ").next(), Some("-8.100000073e-16, 1"));
}

#[test]
fn notes_and_long_results() {
    assert!(with("1 0; 0 1.0001", "none", 2.0).notes[0].contains("look equal"));
    let r = ok(&(0..20).map(|i| (0..20).map(|j| format!("{}", 10_000_000_019u64 + (i * 7919 + j * j * 104_729) % 99_991)).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n"));
    assert!(r.eigenvalues.iter().map(|e| e.multiplicity).sum::<usize>() == 20);
    assert!(r.trace.len() <= MAX_EXACT_CHARS && r.determinant.len() <= MAX_EXACT_CHARS);
    let report = report(&ok("3 1; 0 3"));
    assert!(report.contains("λ1 = 3  (multiplicity 2)") && report.contains("(only 1 independent, although λ1 has multiplicity 2)"), "{report}");
}

fn diagonal(n: usize, entry: &str) -> String {
    (0..n).map(|i| (0..n).map(|j| if i == j { entry } else { "0" }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
}

#[test]
fn size_limits() {
    assert_eq!(ok(&diagonal(MAX_SIZE, "1")).eigenvalues[0].geometric, 20);
    assert!(err(&diagonal(MAX_SIZE + 1, "1")).contains("largest supported size is 20 × 20"));
    assert!(eigen(&format!("1{}", " ".repeat(MAX_CHARS - 1)), "", None).is_ok());
    assert!(err(&format!("1{}", " ".repeat(MAX_CHARS))).contains("longer than 20000 characters"));
    assert!(err(&"é".repeat(100_000)).contains("longer than"));
    // The description promises 22 digits per entry at full size.
    let row = |i: usize| (0..20).map(|j| if i == j { "9999999999999999999999" } else { "1" }).collect::<Vec<_>>().join(" ");
    assert_eq!(values(&ok(&(0..20).map(row).collect::<Vec<_>>().join("\n"))), "9999999999999999999998 x19; 10000000000000000000018");
    let many = (0..20).map(|i| (0..20).map(|j| format!("1/{}", 1009 + 20 * i + j)).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
    assert!(err(&many).contains("too many different denominators"));
    // The extremes of the entries still work for small matrices.
    assert_eq!(values(&ok("9e49 0; 0 1e-50")), "1e-50; 9e49");
}

/// A perturbed Jordan block. Its eigenvalues are 0.1 away from 3, but floats give such
/// values for the unperturbed one too.
#[test]
fn nearly_defective() {
    let n = 12;
    let m = |corner: &str| (0..n).map(|i| (0..n).map(|j| if i == j { "3" } else if j == i + 1 { "1" } else if (i, j) == (n - 1, 0) { corner } else { "0" }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
    let r = ok(&m("0"));
    assert_eq!((values(&r).as_str(), r.eigenvalues[0].geometric), ("3 x12", 1));
    // (λ - 3)^12 = 1e-12, so λ = 3 ± 0.1 are the real ones.
    let r = ok(&m("1e-12"));
    assert_eq!((r.eigenvalues.len(), r.real_count, r.diagonalizable), (12, 2, true));
    assert_eq!((r.eigenvalues[0].value.as_str(), r.eigenvalues[1].value.as_str()), ("2.9", "3.1"));
}

/// Close together and far from zero: 1e14 on the diagonal of a cyclic shift, so the
/// eigenvalues are 1e14 plus the 20th roots of 1.
#[test]
fn far_from_zero() {
    let n = 20;
    let m = (0..n).map(|i| (0..n).map(|j| if i == j { "1e14" } else if j == (i + 1) % n { "1" } else { "0" }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
    let r = with(&m, "unit", 15.0);
    assert_eq!((r.real_count, r.complex_count, r.eigenvalues.len()), (2, 18, 20));
    assert!(values(&r).starts_with("99999999999999; 100000000000001; "), "{}", values(&r));
    assert!(values(&r).contains("; 100000000000000 + i; 100000000000000 - i"));
    // 5 and purely imaginary eigenvalues: the real parts stay exactly 0.
    // SymPy 1.14: (x - 5)(x^4 + 14x^2 + 9) for this matrix
    let r = ok("0 1 0 0 0; -1 0 2 0 0; 0 -2 0 3 0; 0 0 -3 0 0; 0 0 0 0 5");
    assert!(r.eigenvalues[1..].iter().all(|e| e.re == 0.0 && e.im != 0.0) && r.eigenvalues[0].value == "5");
}
