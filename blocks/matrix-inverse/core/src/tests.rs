use super::*;
use crate::exact::Operation;
use num_bigint::BigInt;
use num_traits::One;

fn ok(m: &str) -> Inverse {
    invert(m, None, false).unwrap_or_else(|e| panic!("{m:?}: {e}"))
}
fn err(m: &str) -> String {
    match invert(m, None, false) {
        Err(e) => e,
        Ok(r) => panic!("no error for a {0} x {0} matrix starting {1:?}", r.size, &r.matrix[0][0]),
    }
}
fn rows(m: &Option<Vec<Vec<String>>>) -> String {
    m.as_ref().unwrap().iter().map(|r| r.join(" ")).collect::<Vec<_>>().join("; ")
}
fn read(m: &str) -> String {
    rows(&Some(ok(m).matrix))
}
/// Exact inverse as rows.
fn exact(m: &str) -> String {
    rows(&ok(m).exact)
}

// ---- Known answers from other sources ----

// NumPy manual, numpy.linalg.inv: [[1, 2], [3, 4]] and [[1, 3], [3, 5]]
#[test]
fn numpy_manual() {
    let r = ok("[[1., 2.], [3., 4.]]");
    assert_eq!(rows(&r.inverse), "-2 1; 1.5 -0.5");
    assert!(!r.rounded);
    assert_eq!(rows(&ok("[[1, 3], [3, 5]]").inverse), "-1.25 0.75; 0.75 -0.25");
}

// NumPy manual, numpy.linalg.inv: for [[2,4,6],[2,0,2],[6,8,14]] floating-point code
// returns entries near 1e15 without an error; the matrix is singular (condition 8.7e17).
#[test]
fn numpy_manual_singular_matrix_that_floats_miss() {
    let r = ok("[[2,4,6],[2,0,2],[6,8,14]]");
    assert!(r.inverse.is_none() && r.exact.is_none() && r.condition.is_none());
    assert_eq!((r.determinant.as_str(), r.rank), ("0", 2));
    // By hand: 2*(2,4,6) + (2,0,2) = (6,8,14)
    assert_eq!(r.dependency.as_deref(), Some("row 3 = 2 × row 1 + row 2"));
}

// MathWorks documentation of inv: X = [1 0 2; -1 5 0; 0 3 -9]
#[test]
fn matlab_documentation() {
    let r = invert("[1 0 2; -1 5 0; 0 3 -9]", Some(4.0), false).unwrap();
    // Printed there with 4 decimals: 0.8824 -0.1176 0.1961; 0.1765 0.1765 0.0392; 0.0588 0.0588 -0.0980
    let printed = [[0.8824, -0.1176, 0.1961], [0.1765, 0.1765, 0.0392], [0.0588, 0.0588, -0.0980]];
    for (row, want) in r.inverse.unwrap().iter().zip(printed) {
        for (got, want) in row.iter().zip(want) {
            assert!((got.parse::<f64>().unwrap() - want).abs() < 0.000051, "{got} {want}");
        }
    }
}

// Rosetta Code, Gauss-Jordan matrix inversion: exact output of the Factor program
#[test]
fn rosetta_code_fractions() {
    assert_eq!(
        exact("-1 -2 3 2\n-4 -1 6 2\n7 -8 9 1\n1 -2 1 3"),
        "-21/23 17/69 13/138 19/46; -38/23 15/23 1/23 15/23; -16/23 25/69 11/138 9/46; -13/23 16/69 -2/69 13/23"
    );
}

// Rosetta Code, Gauss-Jordan matrix inversion: ALGOL 60 example (needs row swaps)
#[test]
fn rosetta_code_decimals() {
    let r = ok("2 1 1 4; 0 -1 0 -1; 1 0 -2 4; 4 1 2 2");
    assert_eq!(rows(&r.inverse), "-0.4 0 0.2 0.4; -0.4 -1.2 0 0.2; 0.6 0.4 -0.4 -0.2; 0.4 0.2 0 -0.2");
}

// Rosetta Code, same page, Haskell output for [[1,2,3],[4,1,6],[7,8,9]]
#[test]
fn rosetta_code_three_by_three() {
    let r = invert("1 2 3\n4 1 6\n7 8 9", Some(15.0), false).unwrap();
    assert_eq!(rows(&r.inverse), "-0.8125 0.125 0.1875; 0.125 -0.25 0.125; 0.520833333333333 0.125 -0.145833333333333");
    assert!(r.rounded);
}

// Wikipedia, Hilbert matrix: inverse for n = 5. Closed form for the determinant there: 1/det = c_10 / c_5^4 = 266716800000.
#[test]
fn hilbert_matrix() {
    let h = |n: usize| (0..n).map(|i| (0..n).map(|j| format!("1/{}", i + j + 1)).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
    let r = ok(&h(5));
    assert_eq!(
        rows(&r.exact),
        "25 -300 1050 -1400 630; -300 4800 -18900 26880 -12600; 1050 -18900 79380 -117600 56700; -1400 26880 -117600 179200 -88200; 630 -12600 56700 -88200 44100"
    );
    assert_eq!(r.determinant, "1/266716800000");
    // By hand from the published inverse: largest column sums 137/60 and 413280, product 943656.
    assert_eq!(r.condition.as_deref(), Some("943656"));
    assert!(r.notes[0].contains("condition number is high"));
}

// Wikipedia, Invertible matrix: [[-1, 3/2], [1, -1]] and the singular [[2, 4], [2, 4]]
#[test]
fn wikipedia_examples() {
    let r = ok("-1 3/2\n1 -1");
    assert_eq!(rows(&r.exact), "2 3; 2 2");
    assert_eq!(r.determinant, "-1/2");
    let r = ok("2 4\n2 4");
    assert!(r.inverse.is_none());
    assert_eq!(r.dependency.as_deref(), Some("row 2 = row 1"));
}

// Math is Fun, minors, cofactors and adjugate: determinant of this matrix is 10
#[test]
fn math_is_fun_determinant() {
    assert_eq!(ok("3 0 2; 2 0 -2; 0 1 1").determinant, "10");
}

// ---- Inputs that can be meant in two ways ----

#[test]
fn ambiguous_commas() {
    // CSV or thousands separators: only the first reading is square.
    assert_eq!(read("1,500\n2,300"), "1 500; 2 300");
    assert_eq!(read("1,5; 2,3"), "1 5; 2 3");
    assert!(err("1,500 2\n3 4").contains("Row 1, column 2: \"500 2\" is not one number"));
    assert!(err("1,500 2\n3 4").contains("thousands separators"));
    assert!(err("1,000\n2,500").contains("thousands separator"));
    // Decimal commas
    assert!(err("1,5 2,3\n4,5 6,7").contains("write decimals with a point"));
    assert!(err("1,5, 2,3\n4,5, 6,7").contains("write decimals with a point"));
    assert!(err("1,5\t2\n3\t4").contains("\"1,5\" is not one number"));
    assert!(err("1,5;2,5\n3,5;4,5").contains("decimal commas"));
}

#[test]
fn ambiguous_spaces_and_signs() {
    assert_eq!(read("1 -2\n3 4"), "1 -2; 3 4");
    assert!(err("1 - 2\n3 4 5").contains("sign \"-\" stands alone"));
    assert!(err("1-2 3\n4 5").contains("one sum or two entries"));
    assert!(err("1 / 2 3\n4 5").contains("without spaces"));
    // Mixed number or two entries: only the second reading can be square.
    assert_eq!(read("1 1/2\n1/2 1/3"), "1 1/2; 1/2 1/3");
    assert!(err("1 1/2 2\n3 4").contains("mixed number such as 1 1/2 as 3/2"));
    assert!(err("1 000 2\n3 4 5").contains("thousands separator"));
    assert!(err("1\u{a0}500 2\n3 4").contains("fixed space"));
    assert_eq!(read("1\u{a0}2\n3\u{a0}4"), "1 2; 3 4");
}

#[test]
fn ambiguous_layout() {
    // Four numbers could be a 2 x 2 matrix.
    assert!(err("1 2 3 4").contains("only one row, with 4 entries"));
    assert!(err("[1, 2, 3, 4]").contains("only one row"));
    assert!(err("1 2, 3 4").contains("separate them with semicolons"));
    // One 4 x 4 matrix or two of 2 x 4
    assert!(err("1 2 3 4\n5 6 7 8\n\n1 0 0 0\n0 1 0 0").contains("looks like two matrices"));
    assert_eq!(read("1 2\n\n3 4\n\n"), "1 2; 3 4");
    assert_eq!(read("1;2\n3;4"), "1 2; 3 4");
    assert_eq!(read("1 2;\n3 4;"), "1 2; 3 4");
    assert!(err("1 2; 3 4\n5 6; 7 8").contains("Use only one"));
    assert!(err("1 2 | 1 0\n3 4 | 0 1").contains("augmented"));
}

// ---- Input forms ----

#[test]
fn input_forms() {
    let want = "4 7; 2 6";
    for text in [
        "4 7\n2 6", "4 7\r\n2 6", "4 7\r2 6", "4\t7\n2\t6", "4,7\n2,6", "4, 7; 2, 6", "[4 7; 2 6]", "[4, 7; 2, 6];", "A = [4 7; 2 6]",
        "[[4,7],[2,6]]", "[4, 7]\n[2, 6]", "[4,7],[2,6]", "((4, 7), (2, 6))", "{{4, 7}, {2, 6}}", "np.array([[4, 7],\n          [2, 6]])",
        "Matrix([[4, 7], [2, 6]])", "[[4 7]\n [2 6]]", "\\begin{bmatrix} 4 & 7 \\\\ 2 & 6 \\end{bmatrix}", "$$A = \\begin{pmatrix}4&7\\\\\n2&6\\\\\n\\end{pmatrix}$$",
        "4 & 7 \\\\ 2 & 6", "4 7\\n2 6", "  4   7  \n  2 6\n\n", "\u{feff}4 7\n2 6", "(4 7; 2 6)",
    ] {
        assert_eq!(read(text), want, "{text:?}");
    }
    assert_eq!(read("\\begin{bmatrix} \\frac{1}{2} & −1 \\\\ 0 & \\dfrac{ 3 }{4} \\end{bmatrix}"), "1/2 -1; 0 3/4");
    // A row that NumPy wrapped over two lines
    assert_eq!(read("[[1 2\n  3]\n [0 1\n  4]\n [5 6\n  0]]"), "1 2 3; 0 1 4; 5 6 0");
    assert_eq!(read("+1 .5\n2. 1e-3"), "+1 .5; 2. 1e-3");
    assert_eq!(exact("5"), "1/5");
    assert_eq!(exact("1/-2"), "-2");
}

#[test]
fn errors_say_what_to_do() {
    for (text, want) in [
        ("", "Enter a square matrix"),
        (" \n ", "Enter a square matrix"),
        ("[]", "The matrix is empty"),
        ("[[], []]", "The matrix is empty"),
        ("1 2 3\n4 5 6", "2 rows and 3 columns"),
        ("1\n2", "2 rows and 1 column."),
        ("1 2\n3", "row 1 has 2 and row 2 has 1"),
        ("1,,2\n3,4,5", "Row 1, column 2 is empty. Write 0"),
        ("1,2,\n3,4,", "Row 1, column 3 is empty"),
        ("a b\n1 2", "Row 1, column 1: \"a\" is not a number"),
        ("1 2i\n1 2", "complex number"),
        ("i 0\n0 1", "complex number"),
        ("1/0 2\n3 4", "divides by zero"),
        ("1/2/3 2\n3 4", "is not a number"),
        ("50% 2\n3 4", "\"50%\" is not a number"),
        ("½ 2\n3 4", "\"½\" is not a number"),
        ("é😀 2\n3 4", "\"é😀\" is not a number"),
        ("NaN 2\n3 4", "is not a number"),
        ("sqrt(2) 1; 1 0", "Functions such as sqrt(2)"),
        ("[[[1, 2], [3, 4]]]", "more than two levels"),
        ("[[1, 2], [3, 4]", "not closed"),
        ("[1 2; 3 4", "not closed"),
        ("1 2; 3 4]", "no opening bracket"),
        ("[[1, 2), [3, 4]]", "closed with \")\""),
        ("[[1, 2], 3]", "outside the rows"),
        ("[[1; 2], [3, 4]]", "contains a semicolon"),
        ("[1 2; 3 4]^-1", "outside the rows"),
        ("\\begin{vmatrix} 1 & 2 \\\\ 3 & 4 \\end{vmatrix}", "\"vmatrix\" is not supported"),
        ("\\begin{bmatrix} 1 & 2 \\\\ 3 & 4", "not one complete matrix"),
        ("\\begin{bmatrix} 1 & 2 \\\\ 3 & 4 \\end{bmatrix}^{-1}", "Leave out the power"),
        ("\\frac12 & 1 \\\\ 1 & 1", "must look like"),
        ("1e50 1\n1 2", "too large or too small"),
        ("1e-51 1\n1 2", "too large or too small"),
        ("1e99999999999999999999 1\n1 2", "too large or too small"),
        ("1234567890123456789012345678901 1\n1 2", "more than 30 significant digits"),
    ] {
        let e = err(text);
        assert!(e.contains(want), "{text:?}: {e}");
    }
    assert!(ok("9e49 1\n1 1e-50").inverse.is_some());
}

// ---- Results ----

#[test]
fn singular_matrices() {
    assert_eq!(ok("0").dependency.as_deref(), Some("row 1 contains only zeros"));
    let r = ok("1 2 3\n4 5 6\n7 8 9");
    assert_eq!((r.dependency.as_deref(), r.rank), (Some("row 3 = -row 1 + 2 × row 2"), 2));
    // In binary floating point this determinant is not zero.
    let r = ok("0.1 0.3\n0.2 0.6");
    assert_eq!(r.dependency.as_deref(), Some("row 2 = 2 × row 1"));
    let r = ok("0 0 1\n0 0 2\n1/3 1 0");
    assert_eq!((r.dependency.as_deref(), r.rank), (Some("row 2 = 2 × row 1"), 2));
    assert_eq!(ok("0 0\n0 0").rank, 0);
    assert_eq!(ok("0 1\n0 5").dependency.as_deref(), Some("row 2 = 5 × row 1"));
    // Not singular, although the determinant is tiny (exact text too long: rounded)
    assert_eq!(ok("1e-20 0\n0 1e-20").determinant, "1e-40");
}

#[test]
fn digits_and_large_values() {
    let r = invert("3 0\n0 7", Some(2.0), false).unwrap();
    assert_eq!(rows(&r.inverse), "0.33 0; 0 0.14");
    assert_eq!(rows(&invert("0.0081 0\n0 1", Some(2.0), false).unwrap().inverse), "120 0; 0 1");
    // Whole numbers are not rounded up to 15 digits
    assert_eq!(rows(&invert("1/123456789012345", Some(2.0), false).unwrap().inverse), "123456789012345");
    let r = ok("1/1234567890123456");
    assert_eq!((rows(&r.inverse), r.rounded, exact("1/1234567890123456")), ("1.23456789e15".into(), true, "1234567890123456".into()));
    for d in [1.0, 16.0, 2.5, f64::NAN, -3.0] {
        assert!(invert("1", Some(d), false).err().unwrap().contains("from 2 to 15"));
    }
    // Rounding 0.99999999999 up to the next power of ten
    assert_eq!(rows(&ok("1.00000000001").inverse), "1");
    assert!(ok("1.00000000001").rounded);
}

#[test]
fn inverse_out_of_range_is_an_error() {
    // 8 factors of 1e49 along the diagonal above give 1e392.
    let n = 9;
    let m: Vec<String> = (0..n).map(|i| (0..n).map(|j| if i == j { "1" } else if j == i + 1 { "1e49" } else { "0" }).collect::<Vec<_>>().join(" ")).collect();
    assert!(err(&m.join("\n")).contains("beyond 1e300"));
}

/// A repeatable matrix of n rows without small structure.
fn pseudo_random(n: usize, mut entry: impl FnMut(u64) -> String) -> String {
    let mut s = 12345u64;
    let mut next = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        s >> 20
    };
    (0..n).map(|_| (0..n).map(|_| entry(next())).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
}

#[test]
fn size_limits() {
    let identity = |n: usize| (0..n).map(|i| (0..n).map(|j| if i == j { "1" } else { "0" }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
    assert_eq!(ok(&identity(MAX_SIZE)).inverse.unwrap().len(), 30);
    assert!(err(&identity(MAX_SIZE + 1)).contains("largest supported size is 30 × 30"));
    assert!(invert(&format!("1{}", " ".repeat(MAX_CHARS - 1)), None, false).is_ok());
    assert!(err(&format!("1{}", " ".repeat(MAX_CHARS))).contains("longer than 20000 characters"));
    assert!(err(&"é".repeat(100_000)).contains("longer than"));
    assert!(err(&format!("0.{}1", "0".repeat(90))).contains("longer than 80 characters"));
    // Every entry with a different denominator
    let e = err(&pseudo_random(30, |v| format!("1/{}", v % 1_000_000_000 + 1)));
    assert!(e.contains("too many different digits"), "{e}");
    let r = ok(&pseudo_random(30, |v| format!("{}.{:012}", v % 1000, v % 1_000_000_000_000)));
    assert!(r.exact.is_none() && r.rounded);
    assert!(r.notes[0].contains("left out") && r.determinant.len() < 20);
}

/// Close to the most work that the limits allow: about 0.7 s in a release build.
#[test]
fn numbers_of_very_different_size() {
    let r = ok(&pseudo_random(30, |v| format!("{}.{}e{}", v % 9 + 1, v, v as i64 % 40 - 20)));
    assert_eq!(r.rank, 30);
}

fn multiply(a: &[Vec<Q>], b: &[Vec<Q>]) -> Vec<Vec<Q>> {
    let n = a.len();
    (0..n).map(|i| (0..n).map(|j| (0..n).map(|k| &a[i][k] * &b[k][j]).sum()).collect()).collect()
}

/// Both elimination methods and the product agree. The known answers above are independent.
#[test]
fn steps_end_at_the_inverse() {
    for n in 1..=5 {
        let text = pseudo_random(n, |v| format!("{}/{}", v as i64 % 7 - 3, v / 7 % 4 + 1));
        let a = parse::parse(&text).unwrap().values;
        let found = exact::eliminate(&a).unwrap();
        let steps = exact::steps(&a);
        let last = &steps.last().unwrap().matrix;
        let Some(inverse) = found.inverse else {
            assert!(matches!(steps.last().unwrap().operations[0], Operation::NoPivot(_)));
            continue;
        };
        for i in 0..n {
            assert_eq!(last[i][n..], inverse[i][..]);
            for (j, v) in multiply(&a, &inverse)[i].iter().enumerate() {
                assert_eq!(*v, if i == j { Q::one() } else { Q::from(BigInt::from(0)) });
            }
        }
    }
}

#[test]
fn step_texts() {
    let r = invert("0 2\n-3 6", None, true).unwrap();
    let ops: Vec<Vec<String>> = r.steps.unwrap().into_iter().map(|s| s.operations).collect();
    assert_eq!(ops, [vec!["Swap R1 and R2", "R1 = R1 / (-3)"], vec!["R2 = R2 / 2", "R1 = R1 + 2 × R2"]]);
    let r = invert("1 2\n2 4", None, true).unwrap();
    let steps = r.steps.unwrap();
    assert_eq!(steps[0].operations, ["R2 = R2 - 2 × R1"]);
    assert!(steps[1].operations[0].starts_with("Column 2 has only zeros from row 2 down"));
    let six = "1 0 0 0 0 0;0 1 0 0 0 0;0 0 1 0 0 0;0 0 0 1 0 0;0 0 0 0 1 0;0 0 0 0 0 1";
    let r = invert(six, None, true).unwrap();
    assert!(r.steps.is_none() && r.notes[0].contains("only up to 5 × 5"));
}

#[test]
fn page_report() {
    assert_eq!(
        report(&invert("4 7\n2 6", None, true).unwrap()),
        "The matrix is invertible.

Inverse (exact)
    3/5  -7/10
   -1/5    2/5

Inverse (decimal)
    0.6  -0.7
   -0.2   0.4

Determinant: 10
Rank: 2 of 2
Condition number (1-norm): 14.3

Steps (Gauss-Jordan elimination of [A | I])

1. R1 = R1 / 4
   R2 = R2 - 2 × R1
   1  7/4  |   1/4  0
   0  5/2  |  -1/2  1

2. R2 = R2 / (5/2)
   R1 = R1 - 7/4 × R2
   1  0  |   3/5  -7/10
   0  1  |  -1/5    2/5

Your matrix, as it was read (2 × 2)
   4  7
   2  6"
    );
    assert_eq!(
        report(&ok("1 2\n2 4")),
        "The matrix is singular: it has no inverse.

Reason: row 2 = 2 × row 1
Determinant: 0
Rank: 1 of 2

Your matrix, as it was read (2 × 2)
   1  2
   2  4"
    );
    assert!(report(&ok("1 2\n3 5")).starts_with("The matrix is invertible.\n\nInverse\n   -5   2\n    3  -1\n\nDeterminant: -1\n"));
    let long = report(&ok("1 0.3333\n3 1"));
    assert!(long.contains("Note: The condition number is high.") && long.contains("\n  "));
    assert!(long.lines().all(|l| l.chars().count() <= 72), "{long}");
    assert!(report(&ok("3")).contains("Inverse (rounded to 10 significant digits)\n   0.3333333333\n"));
}
