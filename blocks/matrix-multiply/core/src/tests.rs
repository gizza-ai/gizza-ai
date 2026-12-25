use super::*;
use num_bigint::BigInt;
use num_traits::Zero;

fn full(a: &str, b: &str, t: Transpose) -> Result<Product, String> {
    multiply(a, Some(b), t, None, None, false)
}
fn ok(a: &str, b: &str) -> Product {
    full(a, b, Transpose::None).unwrap_or_else(|e| panic!("{a:?} {b:?}: {e}"))
}
fn err(a: &str, b: &str) -> String {
    full(a, b, Transpose::None).err().unwrap_or_else(|| panic!("no error for {a:?} {b:?}"))
}
fn pow(a: &str, p: u32) -> Product {
    multiply(a, None, Transpose::None, Some(f64::from(p)), None, false).unwrap_or_else(|e| panic!("{a:?} ^ {p}: {e}"))
}
fn pow_err(a: &str, p: f64) -> String {
    multiply(a, None, Transpose::None, Some(p), None, false).err().unwrap()
}
fn rows(m: &[Vec<String>]) -> String {
    m.iter().map(|r| r.join(" ")).collect::<Vec<_>>().join("; ")
}
fn exact(r: &Product) -> String {
    rows(r.exact.as_ref().unwrap())
}
/// How a matrix is read, as the left factor with a fitting identity matrix.
fn read(m: &str) -> String {
    let p = multiply(m, None, Transpose::None, Some(1.0), None, false).unwrap_or_else(|e| panic!("{m:?}: {e}"));
    rows(&p.a)
}
fn bad(m: &str) -> String {
    multiply(m, None, Transpose::None, Some(1.0), None, false).err().unwrap_or_else(|| panic!("no error for {m:?}"))
}

// ---- Known answers from other sources ----

// Wikipedia, Matrix multiplication, "Resource allocation in economics": 4 x 3 times 3 x 3
#[test]
fn wikipedia_four_by_three() {
    let r = ok("1 0 1\n2 1 1\n0 1 1\n1 1 2", "1 2 1\n2 3 1\n4 2 2");
    assert_eq!(exact(&r), "5 4 3; 8 9 5; 6 5 3; 11 9 6");
    assert_eq!(r.calculation, "A (4 × 3) × B (3 × 3) = 4 × 3 matrix");
    assert_eq!((r.rows, r.columns, r.rounded), (4, 3, false));
}

// Wikipedia, Matrix multiplication, "Non-commutativity"
#[test]
fn wikipedia_order_matters() {
    assert_eq!(exact(&ok("0 1; 0 0", "0 0; 1 0")), "1 0; 0 0");
    assert_eq!(exact(&ok("0 0; 1 0", "0 1; 0 0")), "0 0; 0 1");
}

// Rosetta Code, Matrix multiplication, Clojure: matrices ma and mb, and the printed identity matrix
#[test]
fn rosetta_code_fractions_give_the_identity() {
    let r = ok("1 1 1 1\n2 4 8 16\n3 9 27 81\n4 16 64 256", "4 -3 4/3 -1/4\n-13/3 19/4 -7/3 11/24\n3/2 -2 7/6 -1/4\n-1/6 1/4 -1/6 1/24");
    assert_eq!(exact(&r), "1 0 0 0; 0 1 0 0; 0 0 1 0; 0 0 0 1");
    assert!(!r.rounded);
}

// Rosetta Code, Matrix multiplication: printed results of the Burlesque, Common Lisp and Action! examples
#[test]
fn rosetta_code_rectangular() {
    assert_eq!(exact(&ok("{{1,2},{3,4},{5,6},{7,8}}", "{{1,2,3},{4,5,6}}")), "9 12 15; 19 26 33; 29 40 51; 39 54 69");
    assert_eq!(exact(&ok("((1, 2), (3, 4))", "((-3, -8, 3), (-2, 1, 4))")), "-7 -6 11; -17 -20 25");
    assert_eq!(exact(&ok("2 1 4\n0 1 1", "6 3 -1 0\n1 1 0 4\n-2 5 0 2")), "5 27 -2 12; -1 6 0 6");
}

// MathWorks documentation of mtimes: row times column is 3, column times row is 4 x 4
#[test]
fn matlab_documentation_vectors() {
    assert_eq!(exact(&ok("[1 1 0 0]", "[1; 2; 3; 4]")), "3");
    assert_eq!(exact(&ok("[1; 2; 3; 4]", "[1 1 0 0]")), "1 1 0 0; 2 2 0 0; 3 3 0 0; 4 4 0 0");
}

// eMathHelp, matrix multiplication calculator: its worked example
#[test]
fn emathhelp_example() {
    assert_eq!(exact(&ok("4 5 7; 2 1 0", "2 3; 8 9; 1 1")), "55 64; 12 15");
}

// NumPy manual, numpy.matmul and numpy.linalg.matrix_power
#[test]
fn numpy_manual() {
    assert_eq!(exact(&ok("np.array([[1, 0],\n          [0, 1]])", "np.array([[4, 1],\n          [2, 2]])")), "4 1; 2 2");
    assert_eq!(exact(&pow("[[0, 1], [-1, 0]]", 3)), "0 -1; 1 0");
    assert_eq!(exact(&pow("[[0, 1], [-1, 0]]", 0)), "1 0; 0 1");
    let q = "0 -1 0 0; 1 0 0 0; 0 0 0 1; 0 0 -1 0";
    assert_eq!(exact(&pow(q, 2)), "-1 0 0 0; 0 -1 0 0; 0 0 -1 0; 0 0 0 -1");
}

// Rosetta Code, Matrix-exponentiation operator: [[3, 2], [2, 1]] to the powers 0, 1, 2, 3, 4 and 10
#[test]
fn rosetta_code_powers() {
    for (p, want) in [(0, "1 0; 0 1"), (1, "3 2; 2 1"), (2, "13 8; 8 5"), (3, "55 34; 34 21"), (4, "233 144; 144 89"), (10, "1346269 832040; 832040 514229")] {
        assert_eq!(exact(&pow("3 2; 2 1", p)), want);
    }
}

// OEIS A000045: F(99), F(100) and F(101) from the power of [[1, 1], [1, 0]]
#[test]
fn fibonacci_numbers() {
    let r = pow("1 1; 1 0", 100);
    assert_eq!(exact(&r), "573147844013817084101 354224848179261915075; 354224848179261915075 218922995834555169026");
    assert!(r.rounded);
    assert_eq!(r.product[0][1], "3.542248482e20");
}

// Wikipedia, Examples of Markov chains, weather model: x P = (0.9 0.1), x P^2 = (0.86 0.14),
// steady state (5/6 1/6) = (0.833 0.167)
#[test]
fn wikipedia_markov_chain() {
    let p = "0.9 0.1; 0.5 0.5";
    let r = ok("1 0", p);
    assert_eq!((rows(&r.product), r.rounded), ("0.9 0.1".into(), false));
    assert_eq!(rows(&ok("0.9 0.1", p).product), "0.86 0.14");
    let r = pow(p, 1000);
    assert_eq!(rows(&r.product), "0.8333333333 0.1666666667; 0.8333333333 0.1666666667");
    assert!(r.rounded && r.exact.is_none());
    assert!(r.notes[0].contains("more than 60 characters"));
}

// ---- Inputs that can be meant in two ways ----

const ID: &str = "1 0; 0 1";

#[test]
fn ambiguous_thousands_separators() {
    // As B, both readings fit A: a note says which one was used.
    let r = ok(ID, "1,500\n2,300");
    assert_eq!(rows(r.b.as_ref().unwrap()), "1 500; 2 300");
    assert_eq!(r.notes, ["In B, \"1,500\" was read as two entries, because commas separate entries. If it is one number, write 1500."]);
    // As A, only two columns fit the two rows of B.
    let r = ok("1,500\n2,300", ID);
    assert_eq!((exact(&r), r.notes.len()), ("1 500; 2 300".into(), 0));
    // A transposed: its columns become the rows of the result, so nothing fixes them.
    assert!(full("1,500\n2,300", ID, Transpose::A).unwrap().notes[0].starts_with("In A, \"1,500\""));
    // Row times column, 1 × 2 + 500 × 300 or 1500 × 2300 = 3450000: both matrices are in doubt.
    let r = full("1,500", "2,300", Transpose::B).unwrap();
    assert_eq!((exact(&r), r.notes.len()), ("150002".into(), 2));
    // Only one of them is in doubt, so the other one decides.
    assert!(full("1,500", "2 3", Transpose::B).unwrap().notes.is_empty());
    assert!(err("1,500", "2").contains("If it is one number, write 1500."));
    assert!(err(ID, "1,500, 2\n3,200, 4").contains("unclear which ones belong to numbers"));
    assert!(err(ID, "1,000\n2,500").contains("thousands separator"));
    assert!(err(ID, "1,500\t2\n3\t4").contains("\"1,500\" is not one number"));
    assert!(err(ID, "1\u{a0}500 2\n3 4").contains("fixed space"));
    // A nested list has only one reading.
    assert!(ok(ID, "[[1,500],[2,300]]").notes.is_empty());
    // A power needs a square matrix, which fixes the columns.
    assert!(pow("1,500\n2,300", 2).notes.is_empty());
}

#[test]
fn ambiguous_decimal_commas() {
    let r = ok(ID, "1,5\n2,25");
    assert_eq!(rows(r.b.as_ref().unwrap()), "1 5; 2 25");
    assert!(r.notes[0].contains("\"1,5\" was read as two entries") && r.notes[0].contains("write 1.5."));
    // Here only two columns fit in A, so its commas separate entries, and those in B too.
    assert!(ok("1,2\n3,4", "5,6\n7,8").notes.is_empty());
    assert_eq!(ok("1,2\n3,4", "1,500\n2,300").notes.len(), 1);
    assert_eq!(full("1,2\n3,4", "5,6\n7,8", Transpose::A).unwrap().notes.len(), 2);
    assert!(full("1,2\n3,4", "5,6\n7,8", Transpose::Both).unwrap().notes.is_empty());
    assert_eq!(full("1,2\n3,4", "5,6\n7,8", Transpose::B).unwrap().notes.len(), 2);
    assert!(ok(ID, "1.234,56; 2.345,67").notes[0].contains("write 1234.56."));
    assert!(ok(ID, "1, 5; 2, 25").notes.is_empty() && ok(ID, "1, 500; 2, 300").notes.is_empty());
    assert!(ok(ID, "1.5,2.5; 3,4").notes.is_empty());
    assert!(ok(ID, "1,2,3; 4,5,6").notes.is_empty());
    assert!(err(ID, "1,5, 2,5; 3,5, 4,5").contains("write decimals with a point"));
    assert!(err(ID, "1,5 2,5; 3,5 4,5").contains("\"5 2\" is not one number"));
    assert!(err(ID, "1,5;2,5\n3,5;4,5").contains("Both line breaks and semicolons"));
}

#[test]
fn ambiguous_spaces() {
    let r = ok(ID, "1 1/2\n2 1/4");
    assert_eq!(exact(&r), "1 1/2; 2 1/4");
    assert!(r.notes[0].contains("\"1 1/2\" was read as two entries") && r.notes[0].contains("mixed number"));
    assert!(ok(ID, "5 3/2\n2 1").notes.is_empty());
    assert!(ok(ID, "1 500\n2 300").notes[0].contains("write 1500."));
    assert!(ok(ID, "1 500\n2 30").notes.is_empty());
    assert!(err(ID, "1 000\n2 500").contains("thousands separator"));
    assert!(err(ID, "1 1/2 2\n3 4").contains("row 1 has 3 and row 2 has 2") && err(ID, "1 1/2 2\n3 4").contains("mixed number"));
    // Difference or a negative entry
    assert_eq!(read("1 -2\n3 4"), "1 -2; 3 4");
    assert!(bad("1 - 2\n3 4").contains("sign \"-\" stands alone"));
    assert!(bad("1-2 3\n4 5").contains("one sum or two entries"));
    // 1/2 of a row or an entry
    assert!(bad("1 / 2 3\n4 5").contains("without spaces"));
    assert!(bad("2\\frac{1}{3} & 1").contains("mixed number"));
}

#[test]
fn ambiguous_vectors() {
    // NumPy would turn 5 6 into a column here.
    let e = err("1 2; 3 4", "5 6");
    assert!(e.contains("A is 2 × 2 and B is 1 × 2 (rows × columns)"), "{e}");
    assert!(e.contains("What would fit: A × Bᵀ (set transpose to \"b\")"), "{e}");
    assert!(e.contains("B was read as one row. Start a new row with a line break or a semicolon."), "{e}");
    assert_eq!(exact(&full("1 2; 3 4", "5 6", Transpose::B).unwrap()), "17; 39");
    // Dot product or outer product
    let e = err("1 2 3", "4 5 6");
    assert!(e.contains("What would fit: Aᵀ × B (set transpose to \"a\") or A × Bᵀ (set transpose to \"b\")."), "{e}");
    assert_eq!(exact(&full("1 2 3", "4 5 6", Transpose::B).unwrap()), "32");
    assert_eq!(exact(&full("1 2 3", "4 5 6", Transpose::A).unwrap()), "4 5 6; 8 10 12; 12 15 18");
}

#[test]
fn ambiguous_layout() {
    assert!(bad("1 2\n3 4\n\n5 6\n7 8").contains("looks like two matrices"));
    assert!(bad("1 2\n\n3 4").contains("looks like two matrices"));
    assert_eq!(read("1 2\n\n3 4\n\n5 6\n"), "1 2; 3 4; 5 6");
    assert!(bad("1;2\n3;4").contains("Both line breaks and semicolons"));
    assert_eq!(read("1 2;\n3 4;"), "1 2; 3 4");
    assert!(bad("1 2, 3 4").contains("separate them with semicolons"));
    // Negative number in brackets, or a row
    for text in ["(5)", "(5) (6)"] {
        assert!(bad(text).contains("could be a negative number"), "{text}");
    }
    for text in [
        "[[1,2],[3,4]] * [[5,6],[7,8]]", "[[1,2],[3,4]], [[5,6],[7,8]]", "[1 2; 3 4] x [5 6; 7 8]", "[1 2; 3 4] [5 6; 7 8]",
        "np.array([[1,2]]) @ np.array([[3],[4]])", "1 2 * 3 4", "\\begin{bmatrix}1\\end{bmatrix}\\begin{bmatrix}2\\end{bmatrix}",
    ] {
        assert!(bad(text).contains("more than one matrix in A"), "{text}: {}", bad(text));
    }
}

// ---- Sizes ----

#[test]
fn size_errors_name_both_shapes() {
    let e = err("1 2 3; 4 5 6", "1 2 3; 4 5 6");
    assert_eq!(
        e,
        "These sizes do not fit: A is 2 × 3 and B is 2 × 3 (rows × columns). A has 3 columns, so B would need 3 rows, but it has 2. What would fit: Aᵀ × B (set transpose to \"a\") or A × Bᵀ (set transpose to \"b\")."
    );
    assert!(err("1 2; 3 4; 5 6", "1 2; 3 4; 5 6; 7 8").contains("A has 2 columns, so B would need 2 rows, but it has 4."));
    assert!(err("1 2; 3 4; 5 6", "1 2 3; 4 5 6; 7 8 9").contains("B × A (swap the two matrices)"));
    let e = full("1 2 3; 4 5 6", "1 2; 3 4; 5 6", Transpose::A).err().unwrap();
    assert!(e.contains("Aᵀ is 3 × 2 and B is 3 × 2") && e.contains("A × B (set transpose to \"none\")"), "{e}");
    // One number
    assert!(err("1 2; 3 4", "3").contains("3 0; 0 3"));
    assert!(pow_err("1 2 3; 4 5 6", 2.0).contains("Only a square matrix has powers, but A is 2 × 3"));
}

#[test]
fn transposing() {
    let a = "1 2 3; 4 5 6";
    // By hand: (1,4)·(1,4) = 17, (1,4)·(2,5) = 22, ...
    let r = full(a, a, Transpose::A).unwrap();
    assert_eq!(exact(&r), "17 22 27; 22 29 36; 27 36 45");
    assert_eq!(r.calculation, "Aᵀ (3 × 2) × B (2 × 3) = 3 × 3 matrix");
    assert_eq!(rows(&r.a), "1 2 3; 4 5 6");
    assert_eq!(exact(&full(a, a, Transpose::B).unwrap()), "14 32; 32 77");
    // Aᵀ × Bᵀ = (B × A)ᵀ
    assert_eq!(exact(&full("1 2; 3 4", "5 6; 7 8", Transpose::Both).unwrap()), "23 31; 34 46");
    let r = multiply(a, None, Transpose::A, Some(1.0), None, false).unwrap();
    assert_eq!((exact(&r), r.calculation.as_str()), ("1 4; 2 5; 3 6".into(), "Aᵀ = 3 × 2 matrix"));
    let r = multiply("1 1; 0 1", None, Transpose::A, Some(3.0), None, false).unwrap();
    assert_eq!((exact(&r), r.calculation.as_str()), ("1 0; 3 1".into(), "(Aᵀ)^3 = 2 × 2 matrix"));
    assert!(Transpose::parse("é😀").is_err() && Transpose::parse(" Both ") == Ok(Transpose::Both));
}

#[test]
fn option_errors() {
    assert!(multiply("", None, Transpose::None, None, None, false).err().unwrap().starts_with("Enter the matrices A and B"));
    assert!(multiply("1", Some(" \n"), Transpose::None, None, None, false).err().unwrap().contains("Matrix B is empty"));
    assert!(multiply("1", Some("1"), Transpose::None, Some(2.0), None, false).err().unwrap().contains("but B is given too"));
    assert!(multiply("1", Some("1"), Transpose::None, Some(1.0), None, false).is_ok());
    assert!(multiply("1", None, Transpose::B, Some(2.0), None, false).err().unwrap().contains("there is no matrix B"));
    assert!(pow_err("1", -1.0).contains("invert the matrix first"));
    for p in [0.5, 1001.0, f64::NAN, f64::INFINITY] {
        assert!(pow_err("1", p).contains("whole number from 0 to 1000"), "{p}");
    }
    for d in [1.0, 16.0, 2.5, f64::NAN, -3.0] {
        assert!(multiply("1", Some("1"), Transpose::None, None, Some(d), false).err().unwrap().contains("from 2 to 15"));
    }
}

// ---- Input forms ----

#[test]
fn input_forms() {
    let want = "4 7; 2 6";
    for text in [
        "4 7\n2 6", "4 7\r\n2 6", "4 7\r2 6", "4\t7\n2\t6", "4, 7\n2, 6", "4, 7; 2, 6", "[4 7; 2 6]", "[4, 7; 2, 6];", "A = [4 7; 2 6]",
        "[[4,7],[2,6]]", "[4, 7]\n[2, 6]", "[4,7],[2,6]", "((4, 7), (2, 6))", "{{4, 7}, {2, 6}}", "np.array([[4, 7],\n          [2, 6]])",
        "np.array([[4, 7], [2, 6]], dtype=float)", "[[\"4\", \"7\"], [\"2\", \"6\"]]", "Matrix([[4, 7], [2, 6]])", "[[4 7]\n [2 6]]",
        "\\begin{bmatrix} 4 & 7 \\\\ 2 & 6 \\end{bmatrix}", "$$A = \\begin{pmatrix}4&7\\\\\n2&6\\\\\n\\end{pmatrix}$$",
        "\\left[\\begin{array}{cc}4 & 7\\\\2 & 6\\end{array}\\right]", "4 & 7 \\\\ 2 & 6", "4 7\\n2 6", "  4   7  \n  2 6\n\n", "\u{feff}4 7\n2 6", "(4 7; 2 6)",
    ] {
        assert_eq!(read(text), want, "{text:?}");
    }
    assert_eq!(read("\\begin{bmatrix} \\frac{1}{2} & −1 \\\\ \\dfrac{ 3 }{4} & 0 \\end{bmatrix}"), "1/2 -1; 3/4 0");
    assert_eq!(read("[[1 2\n  3]\n [0 1\n  4]]"), "1 2 3; 0 1 4");
    assert_eq!(exact(&pow("+1 .5\n2. 1e-3", 1)), "1 1/2; 2 1/1000");
    assert_eq!(exact(&pow("1/-2", 1)), "-1/2");
}

#[test]
fn errors_say_what_to_do() {
    for (text, want) in [
        ("[]", "Matrix A is empty"),
        ("[[], []]", "Matrix A is empty"),
        (" \n ", "Matrix A is empty"),
        ("1 2\n3", "row 1 has 2 and row 2 has 1"),
        ("1,,2\n3,4,5", "A, row 1, column 2 is empty. Write 0"),
        ("1,2,\n3,4,", "A, row 1, column 3 is empty"),
        ("a b\n1 2", "A, row 1, column 1: \"a\" is not a number"),
        ("1 2i\n1 2", "complex number"),
        ("1/0 2\n3 4", "divides by zero"),
        ("1/2/3 2\n3 4", "is not a number"),
        ("50% 2\n3 4", "\"50%\" is not a number"),
        ("½ 2\n3 4", "\"½\" is not a number"),
        ("é😀 2\n3 4", "\"é😀\" is not a number"),
        ("NaN 2\n3 4", "is not a number"),
        ("1 2 | 3\n4 5 | 6", "Leave the bars out"),
        ("sqrt(2) 1; 1 0", "Functions such as sqrt(2)"),
        ("[[[1, 2], [3, 4]]]", "more than two levels"),
        ("[[1, 2], [3, 4]", "not closed"),
        ("[1 2; 3 4", "not closed"),
        ("1 2; 3 4]", "no opening bracket"),
        ("[[1, 2), [3, 4]]", "closed with \")\""),
        ("[[1, 2], 3]", "outside the rows"),
        ("[[1; 2], [3, 4]]", "contains a semicolon"),
        ("[1 2; 3 4]^2", "transpose or power option"),
        ("[1 2; 3 4]'", "use the transpose option"),
        ("np.array([[1, 2], [3, 4]]).T", "use the transpose option"),
        ("\\begin{vmatrix} 1 & 2 \\\\ 3 & 4 \\end{vmatrix}", "\"vmatrix\" is not supported"),
        ("\\begin{bmatrix} 1 & 2 \\\\ 3 & 4", "not one complete LaTeX matrix"),
        ("\\begin{bmatrix} 1 & 2 \\\\ 3 & 4 \\end{bmatrix}^T", "transpose or power option"),
        ("\\frac12 & 1 \\\\ 1 & 1", "must look like"),
        ("1e50 1\n1 2", "too large or too small"),
        ("1e-51 1\n1 2", "too large or too small"),
        ("1e99999999999999999999 1\n1 2", "too large or too small"),
        ("1234567890123456789012345678901 1\n1 2", "more than 30 significant digits"),
    ] {
        let e = bad(text);
        assert!(e.contains(want), "{text:?}: {e}");
    }
    assert!(err("1 2", "1 x\n2 3").starts_with("B, row 1, column 2: \"x\" is not a number"));
    assert!(err("1 2", "1\ny").starts_with("B, row 2, column 1: \"y\""));
}

// ---- Results ----

#[test]
fn digits_and_noise() {
    // Binary floating point gives 0.30000000000000004 and -2.7755575615628914e-17 here.
    assert_eq!(rows(&ok("0.1 0.2", "1; 1").product), "0.3");
    assert_eq!(rows(&ok("0.1 0.2 -0.3", "1; 1; 1").product), "0");
    let r = multiply("1/3", Some("2"), Transpose::None, None, Some(3.0), false).unwrap();
    assert_eq!((rows(&r.product), exact(&r), r.rounded), ("0.667".into(), "2/3".into(), true));
    assert_eq!(rows(&multiply("-1/3", Some("2"), Transpose::None, None, Some(3.0), false).unwrap().product), "-0.667");
    // Whole numbers are not rounded up to 15 digits
    assert_eq!(rows(&multiply("123456789", Some("1000001"), Transpose::None, None, Some(2.0), false).unwrap().product), "123456912456789");
    let r = ok("1234567890123456", "1");
    assert_eq!((rows(&r.product), r.rounded, exact(&r)), ("1.23456789e15".into(), true, "1234567890123456".into()));
    assert_eq!(rows(&ok("1/8", "1e-5").product), "1.25e-6");
    assert_eq!(rows(&ok("0.99999999999", "1").product), "1");
    // Exact, but too long to write as a fraction
    let r = ok("1e-40", "1e-40");
    assert_eq!((rows(&r.product), r.exact.is_none(), r.rounded), ("1e-80".into(), true, false));
    assert!(r.notes[0].contains("The decimals are exact."));
}

#[test]
fn results_out_of_range_are_errors() {
    assert_eq!(rows(&pow("10", 299).product), "1e299");
    assert_eq!(rows(&pow("0.1", 299).product), "1e-299");
    for a in ["10", "0.1"] {
        assert!(pow_err(a, 300.0).contains("beyond 1e300 or below 1e-300"));
    }
}

/// A repeatable matrix without small structure.
fn pseudo_random(rows: usize, columns: usize, mut entry: impl FnMut(u64) -> String) -> String {
    let mut s = 12345u64;
    let mut next = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        s >> 20
    };
    (0..rows).map(|_| (0..columns).map(|_| entry(next())).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
}

#[test]
fn size_limits() {
    let line = |n: usize| vec!["1"; n].join(" ");
    let square = |n: usize| vec![line(n); n].join("\n");
    assert_eq!(ok(&square(50), &square(50)).product[49][49], "50");
    assert!(err(&square(51), &square(51)).contains("A is 51 × 51 (rows × columns). The largest supported size is 50 × 50"));
    assert!(err("1", &line(51)).contains("B is 1 × 51 (rows × columns)"));
    assert!(full(&format!("1{}", " ".repeat(MAX_CHARS - 1)), "1", Transpose::None).is_ok());
    assert!(err("1", &format!("1{}", " ".repeat(MAX_CHARS))).contains("B is longer than 20000 characters"));
    assert!(err(&"é".repeat(100_000), "1").contains("A is longer than"));
    assert!(err(&format!("0.{}1", "0".repeat(90)), "1").contains("longer than 80 characters"));
    let e = pow_err(&pseudo_random(50, 50, |v| format!("0.{}", v % 10_000)), 1000.0);
    assert!(e.contains("takes too long"), "{e}");
}

/// The common-denominator arithmetic agrees with plain fractions. The known answers above are independent.
#[test]
fn same_as_plain_fractions() {
    let a = pseudo_random(4, 3, |v| format!("{}/{}", v as i64 % 19 - 9, v / 19 % 12 + 1));
    let b = pseudo_random(3, 5, |v| format!("{}/{}", v as i64 % 23 - 11, v / 23 % 9 + 1));
    let (x, y) = (parse::parse(&a, "A").unwrap().values, parse::parse(&b, "B").unwrap().values);
    let got = ok(&a, &b).exact.unwrap();
    for i in 0..4 {
        for j in 0..5 {
            let want = (0..3).fold(Q::from(BigInt::zero()), |s, k| s + &x[i][k] * &y[k][j]);
            assert_eq!(got[i][j], want.to_string());
        }
    }
    // A power equals the repeated product.
    let s = "1/2 -1/3; 2 0.1";
    let cube = ok(&exact(&ok(s, s)), s);
    assert_eq!(exact(&pow(s, 3)), exact(&cube));
}

#[test]
fn step_texts() {
    let r = multiply("1 -2; 0.5 +3", Some("5 1/3; -7 8"), Transpose::None, None, None, true).unwrap();
    assert_eq!(
        r.steps.unwrap(),
        ["Row 1, column 1: 1 × 5 + (-2) × (-7) = 19", "Row 1, column 2: 1 × (1/3) + (-2) × 8 = -47/3", "Row 2, column 1: 0.5 × 5 + 3 × (-7) = -37/2", "Row 2, column 2: 0.5 × (1/3) + 3 × 8 = 145/6"]
    );
    let r = multiply("0.5 2", Some("3 1"), Transpose::B, None, None, true).unwrap();
    assert_eq!(r.steps.unwrap(), ["Row 1, column 1: 0.5 × 3 + 2 × 1 = 3.5"]);
    let r = multiply("1 1; 1 0", None, Transpose::None, Some(2.0), None, true).unwrap();
    assert_eq!(r.steps.unwrap()[0], "Row 1, column 1: 1 × 1 + 1 × 1 = 2");
    let r = multiply("1 1; 1 0", None, Transpose::None, Some(3.0), None, true).unwrap();
    assert!(r.steps.is_none() && r.notes[0].contains("single multiplication"));
    let r = multiply("1 2 3 4 5 6", Some("1;2;3;4;5;6"), Transpose::None, None, None, true).unwrap();
    assert!(r.steps.is_none() && r.notes[0].contains("at most 5 rows and 5 columns"));
}

#[test]
fn page_report() {
    let r = multiply("1 2\n3 4", Some("5 6\n7 8"), Transpose::None, None, None, true).unwrap();
    assert_eq!(
        report(&r),
        "A (2 × 2) × B (2 × 2) = 2 × 2 matrix

Result
   19  22
   43  50

Steps (row of the first matrix times column of the second)
Row 1, column 1: 1 × 5 + 2 × 7 = 19
Row 1, column 2: 1 × 6 + 2 × 8 = 22
Row 2, column 1: 3 × 5 + 4 × 7 = 43
Row 2, column 2: 3 × 6 + 4 × 8 = 50

A, as it was read (2 × 2)
   1  2
   3  4

B, as it was read (2 × 2)
   5  6
   7  8"
    );
    assert!(report(&ok("0.5", "0.25")).contains("\nResult\n   0.125\n"));
    assert!(report(&ok("1/3", "2")).contains("Result (exact)\n   2/3\n\nResult (rounded to 10 significant digits)\n   0.6666666667\n"));
    assert!(report(&ok("1/2", "1")).contains("Result (decimal)\n   0.5\n"));
    assert!(report(&pow("0.9 0.1; 0.5 0.5", 100)).contains("Result (rounded to 10 significant digits)\n   0.8333"));
    assert!(report(&ok("1e-40", "1e-40")).contains("Result\n   1e-80\n\nNote: "));
    assert!(report(&pow("1 1; 1 0", 100)).contains("Result\n   573147844013817084101"));
    let long = report(&ok(ID, "1,500\n2,300"));
    assert!(long.contains("Note: In B, \"1,500\"") && long.lines().all(|l| l.chars().count() <= 72), "{long}");
}

#[test]
fn comments_are_named() {
    for a in ["1 2; 3 4 % comment", "1 2 # first\n3 4", "1 2 // first\n3 4"] {
        assert!(multiply(a, Some(ID), Transpose::None, None, None, false).err().unwrap().contains("comment"), "{a}");
    }
}

/// The power that the message names works, and the next one does not.
#[test]
fn the_highest_power_is_named() {
    let row = "0.17 0.17 0.17 0.17 0.16 0.16;".repeat(6);
    let go = |power: f64| multiply(&row, None, Transpose::None, Some(power), None, false).err();
    let e = go(1000.0).unwrap();
    let highest: f64 = e.split("at most ").nth(1).unwrap().split(',').next().unwrap().parse().unwrap();
    assert!(go(highest).is_none() && go(highest + 1.0).is_some(), "{e}");
}
