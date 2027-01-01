//! Expected values come from published examples, sympy 1.14.0 or the HiGHS
//! solver in scipy 1.18.1, as named at each test. Read or run on 2027-01-01.
use super::*;
use gizza_ai_truth_table_generator_core as table;
use std::collections::BTreeSet;

fn with(expression: &str, options: Options) -> Simplified {
    let s = simplify(expression, &options).unwrap_or_else(|e| panic!("{expression}: {e}"));
    check(expression, &s);
    s
}

fn vars<'a>(expression: &str, variables: &'a str) -> Simplified {
    with(expression, Options { variables, ..Default::default() })
}

fn error(expression: &str, options: Options) -> String {
    simplify(expression, &options).expect_err(expression)
}

fn plain_error(expression: &str) -> String {
    error(expression, Options::default())
}

/// Every form has the input's value on every row that is not a don't-care.
/// The forms are read back by the parser of truth-table-generator.
fn check(expression: &str, s: &Simplified) {
    let names = s.variables.join(",");
    let forms = [&s.sop, &s.pos];
    for text in forms.iter().flat_map(|f| [&f.expression].into_iter().chain(&f.other_minimal_forms)) {
        if text.chars().count() > MAX_CHARS {
            continue;
        }
        let options = table::Options { variables: &names, ..Default::default() };
        let t = table::truth_table(text, &options).unwrap_or_else(|e| panic!("{expression}: {text}: {e}"));
        for (row, &value) in t.result.iter().enumerate() {
            if !s.dont_cares.contains(&row) {
                assert_eq!(value, s.minterms.contains(&row), "{expression}: {text}, row {row}");
            }
        }
    }
}

fn set(text: &str, separator: &str) -> BTreeSet<String> {
    text.split(separator).map(|t| t.trim_matches(['(', ')', ' ']).to_string()).collect()
}

fn forms(f: &Form, separator: &str) -> BTreeSet<BTreeSet<String>> {
    assert!(f.proven_minimal && f.all_listed);
    [&f.expression].into_iter().chain(&f.other_minimal_forms).map(|e| set(e, separator)).collect()
}

fn cost(f: &Form) -> (usize, usize) {
    assert!(f.proven_minimal);
    (f.terms, f.literals)
}

/// Wikipedia, "Quine-McCluskey algorithm": the example with its four prime
/// implicants, two of them essential, and two minimal forms.
#[test]
fn wikipedia_quine_mccluskey() {
    for text in ["m(4,8,10,11,12,15) + d(9,14)", "m(4,8,10,11,12,15) d(9,14)", "f(A,B,C,D) = ∑m(4,8,10,11,12,15)+d(9,14)"] {
        let s = vars(text, "A,B,C,D");
        let primes: BTreeSet<(&str, &str, bool)> =
            s.primes.iter().map(|p| (p.term.as_str(), p.pattern.as_str(), p.essential)).collect();
        let want = [("BC'D'", "-100", true), ("AB'", "10--", false), ("AD'", "1--0", false), ("AC", "1-1-", true)];
        assert_eq!(primes, want.into_iter().collect());
        assert_eq!(s.primes.iter().find(|p| p.term == "AD'").map(|p| p.rows.clone()), Some(vec![8, 10, 12, 14]));
        assert_eq!(forms(&s.sop, "+"), [set("BC'D' + AB' + AC", "+"), set("BC'D' + AD' + AC", "+")].into());
        assert_eq!(cost(&s.sop), (3, 7));
    }
}

/// Wikipedia, "Petrick's method": no essential prime implicants, two minimal forms.
#[test]
fn wikipedia_petrick() {
    let s = vars("Σm(0,1,2,5,6,7)", "A,B,C");
    assert_eq!((s.prime_count, s.essential_count), (6, 0));
    assert_eq!(forms(&s.sop, "+"), [set("A'B' + BC' + AC", "+"), set("A'C' + B'C + AB", "+")].into());
}

/// Wikipedia, "Karnaugh map": both forms, without and with a don't-care.
#[test]
fn wikipedia_karnaugh_map() {
    let s = vars("m(6,8,9,10,11,12,13,14)", "A,B,C,D");
    assert_eq!(forms(&s.sop, "+"), [set("AC' + AB' + BCD'", "+")].into());
    assert_eq!(forms(&s.pos, ")("), [set("(A + B)(A + C)(B' + C' + D')", ")(")].into());
    assert_eq!(vars("ΠM(0,1,2,3,4,5,7,15)", "A,B,C,D").sop, s.sop);
    let s = vars("m(6,8-14) + d(15)", "A,B,C,D");
    assert_eq!(forms(&s.sop, "+"), [set("A + BCD'", "+")].into());
    assert_eq!(forms(&s.pos, ")("), [set("(A + B)(A + C)(A + D')", ")(")].into());
}

/// sympy: simplify_logic(form='dnf' and 'cnf', force=True).
#[test]
fn sympy_simplify_logic() {
    for (text, dnf, cnf) in [
        ("(A&B)|(!A&C)|(B&C)", "AB + A'C", "(A + C)(B + A')"),
        ("A XOR B XOR C", "ABC + AB'C' + BA'C' + CA'B'", "(A + B + C)(A + B' + C')(B + A' + C')(C + A' + B')"),
        ("(A->B)&(B->C)&(C->A)", "ABC + A'B'C'", "(A + C')(B + A')(C + B')"),
        ("!(A&B)|(C&!D)", "A' + B' + CD'", "(C + A' + B')(A' + B' + D')"),
        ("(A|B)&(A|C)&(B|!D)", "AB + BC + AD'", "(A + B)(A + C)(B + D')"),
        ("A*B'*C + A*B*C + A'*B*C + A*B*C'", "AB + AC + BC", "(A + B)(A + C)(B + C)"),
    ] {
        let s = vars(text, "A,B,C,D".get(..if text.contains('D') { 7 } else { 5 }).unwrap());
        let letters = |f: &str| -> usize { f.chars().filter(|c| c.is_alphabetic()).count() };
        assert_eq!(cost(&s.sop), (dnf.split('+').count(), letters(dnf)), "{text}");
        assert_eq!(cost(&s.pos), (cnf.split(")(").count(), letters(cnf)), "{text}");
    }
    // AB + A'C loses the redundant term BC, and there is no other minimum.
    assert_eq!(vars("AB + A'C + BC", "A,B,C").sop.expression, "AB + A'C");
}

/// sympy: SOPform and POSform with dontcares. Terms and literals of each.
#[test]
fn sympy_dont_cares() {
    for (names, text, sop, pos) in [
        ("A,B,C,D", "m(1,3,7,11,15) + d(0,2,5)", (2, 4), (2, 3)),
        ("A,B,C,D", "m(0,1,2,5,6,7,8,9,10,14)", (3, 7), (3, 9)),
        ("A,B,C,D,E", "m(0,2,4,6,9,11,13,15,17,21,25,27,29,31)", (3, 8), (4, 10)),
        ("A,B,C,D", "m(0,2,5,7,8,10,13,15) + d(1,11)", (2, 4), (2, 4)),
    ] {
        let s = vars(text, names);
        assert_eq!((cost(&s.sop), cost(&s.pos)), (sop, pos), "{text}");
    }
}

fn rows_where(n: u32, mut f: impl FnMut(usize) -> bool) -> String {
    format!("m({})", list(&(0..1 << n).filter(|&i| f(i)).collect::<Vec<_>>()))
}

/// HiGHS (scipy.optimize.milp): terms and literals of the cheapest cover of
/// both forms, for functions with a cyclic core.
#[test]
fn highs_larger_functions() {
    let ones = |i: usize| i.count_ones();
    let prime = |i: usize| i > 1 && (2..i).take_while(|k| k * k <= i).all(|k| i % k != 0);
    for (n, text, sop, pos) in [
        (6, rows_where(6, |i| (2..=4).contains(&ones(i))), (15, 60), (12, 60)),
        (6, rows_where(6, |i| i * i % 7 < 3), (15, 66), (14, 76)),
        (7, rows_where(7, |i| i * i % 11 < 5), (26, 131), (25, 149)),
        (8, rows_where(8, |i| i * i % 13 < 6), (46, 286), (45, 280)),
        (8, rows_where(8, prime), (36, 257), (41, 204)),
        (9, rows_where(9, prime), (62, 508), (68, 396)),
        (10, rows_where(10, prime), (111, 1018), (110, 715)),
    ] {
        let names = "A,B,C,D,E,F,G,H,I,J".get(..2 * n - 1).unwrap();
        let s = vars(&text, names);
        assert_eq!((cost(&s.sop), cost(&s.pos)), (sop, pos), "{text}");
    }
}

/// HiGHS: functions of 6 to 8 variables with no or few essential prime
/// implicants, whose search used to stop early. The first one had 28 terms.
#[test]
fn highs_few_essential_primes() {
    let ones = |i: usize| i.count_ones();
    for (n, text, sop, pos) in [
        (7, rows_where(7, |i| i % 5 < 4), (27, 133), (25, 175)),
        (6, rows_where(6, |i| i % 5 < 4), (16, 68), (12, 72)),
        (7, rows_where(7, |i| (2..=4).contains(&ones(i))), (35, 175), (28, 147)),
        (7, rows_where(7, |i| (3..=5).contains(&ones(i))), (35, 175), (28, 147)),
        (7, rows_where(7, |i| i % 11 < 7), (23, 116), (20, 114)),
        (7, rows_where(7, |i| i % 5 < 1), (26, 182), (29, 134)),
        (7, rows_where(7, |i| i % 13 < 1), (10, 70), (15, 50)),
        (8, rows_where(8, |i| (2..=5).contains(&ones(i))), (56, 280), (36, 224)),
        (8, rows_where(8, |i| i % 11 < 1), (24, 192), (23, 96)),
    ] {
        let s = vars(&text, "A,B,C,D,E,F,G,H".get(..2 * n - 1).unwrap());
        assert_eq!((cost(&s.sop), cost(&s.pos)), (sop, pos), "{text}");
        assert!(!s.notes.iter().any(|n| n.contains("was stopped")), "{text}");
    }
}

/// Parity of n variables has 2^(n-1) minterms that no two can be merged
/// (Wikipedia, "Karnaugh map" and "Parity function").
#[test]
fn parity_cannot_be_shortened() {
    let s = with("A^B^C^D^E^G^H^I^J^K", Options::default());
    assert_eq!((cost(&s.sop), cost(&s.pos)), ((512, 5120), (512, 5120)));
    assert!(s.notes.iter().any(|n| n.contains("XOR has no short form")));
}

/// A stopped search says so, and its result is still correct.
#[test]
fn unproven_is_marked() {
    // xorshift, so about 85% of the rows are 1
    let mut x = 2463534242u32;
    let text = rows_where(10, |_| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x % 100 < 85
    });
    let s = vars(&text, "A,B,C,D,E,F,G,H,I,J");
    assert!(!s.sop.proven_minimal && s.sop.at_least_terms <= s.sop.terms && !s.sop.all_listed);
    assert!(s.notes.iter().any(|n| n.contains("the search for the minimum was stopped")));
    assert!(report(&s).starts_with("Shortest sum of products found"));
    let value = |row: usize| {
        s.sop.expression.split(" + ").any(|term| {
            let mut letters = term.chars().peekable();
            let mut all = true;
            while let Some(c) = letters.next() {
                let bit = row >> (9 - (c as usize - 'A' as usize)) & 1 == 1;
                all &= bit != letters.next_if_eq(&'\'').is_some();
            }
            all
        })
    };
    assert!((0..1024).all(|row| value(row) == s.minterms.contains(&row)));
}

#[test]
fn constants() {
    for (text, kind, value) in
        [("A | !A", "tautology", "1"), ("A & !A", "contradiction", "0"), ("1", "tautology", "1"), ("0 * 1", "contradiction", "0")]
    {
        let s = with(text, Options::default());
        assert_eq!((s.kind, s.sop.expression.as_str(), s.pos.expression.as_str()), (kind, value, value), "{text}");
        assert_eq!((cost(&s.sop), cost(&s.pos)), ((0, 0), (0, 0)));
    }
    assert!(report(&with("A | !A", Options::default())).starts_with("Always 1 (a tautology)."));
    let s = vars("m(0,1) + d(2,3)", "A,B");
    assert_eq!((s.kind, s.sop.expression.as_str()), ("tautology", "1"));
    assert!(s.notes.iter().any(|n| n == "Always 1 on every row that is not a don't-care."));
    assert!(error("A", Options { dont_cares: "0,1", ..Default::default() }).contains("Every row is a don't-care"));
}

#[test]
fn report_text() {
    // The function and both forms are those of wikipedia_quine_mccluskey.
    let s = vars("m(4,8,10,11,12,15) + d(9,14)", "A,B,C,D");
    assert_eq!(
        report(&s),
        "Simplest sum of products (3 terms, 7 literals):\n  AB' + AC + BC'D'\nJust as short:\n  AC + AD' + BC'D'\n\n\
         Simplest product of sums (3 factors, 6 literals):\n  (A + B)(A + C')(C + D')\n\n\
         Read as: Σm(4, 8, 10, 11, 12, 15) with don't-cares d(9, 14); all other rows\n  are 0\n\
         Variables: A, B, C, D (A is the highest bit of the row numbers)\n\
         Rows that are 1: 4, 8, 10, 11, 12, 15\nDon't-care rows: 9, 14\n\n\
         The two forms differ on some don't-care rows. They agree on all other rows.\n\n\
         Karnaugh map (X is a don't-care)\nRows: A B. Columns: C D.\n   | 00 01 11 10\n---+------------\n\
         00 |  0  0  0  0\n01 |  1  0  0  0\n11 |  1  0  1  X\n10 |  1  X  1  1\n\n\
         Prime implicants: 4, 2 essential\n  AC     1-1-  rows 10, 11, 14, 15  essential\n  BC'D'  -100  rows 4, 12  essential\n  \
         AB'    10--  rows 8, 9, 10, 11\n  AD'    1--0  rows 8, 10, 12, 14"
    );
}

#[test]
fn notations() {
    let form = |notation| {
        let s = with("x1 AND NOT x2 OR x3", Options { notation, ..Default::default() });
        (s.sop.expression, s.pos.expression)
    };
    assert_eq!(form("algebra"), ("x1x2' + x3".into(), "(x1 + x3)(x2' + x3)".into()));
    assert_eq!(form("words"), ("(x1 AND NOT x2) OR x3".into(), "(x1 OR x3) AND (NOT x2 OR x3)".into()));
    assert_eq!(form("code"), ("(x1 && !x2) || x3".into(), "(x1 || x3) && (!x2 || x3)".into()));
    assert_eq!(with("door & !alarm & ready", Options::default()).sop.expression, "alarm'·door·ready");
    assert!(error("A", Options { notation: "latex", ..Default::default() }).contains("algebra, words or code"));
}

/// Inputs that a person could mean in two ways. Listed in the builder's notes.
#[test]
fn two_readings() {
    let letters = |text| with(text, Options { single_letters: true, ..Default::default() });
    // 1. AB: one variable or A AND B.
    let e = plain_error("AB + A'C");
    assert!(e.contains("\"AB\" could be one variable or A AND B") && e.contains("turn on \"single_letters\""), "{e}");
    assert_eq!(letters("AB + A'C").sop.expression, "AB + A'C");
    assert_eq!(vars("AB + A'C", "AB, A, C").variables, ["AB", "A", "C"]);
    // 2. Without variables, m(0,1) fits any number of them: the fewest, with a note.
    let s = with("m(4,8)", Options::default());
    assert_eq!(s.variables, ["A", "B", "C", "D"]);
    assert!(s.notes[0].contains("the fewest that fit the highest row number, 8: A, B, C, D."));
    // 3. Row numbers alone: minterms or maxterms.
    assert!(plain_error("1, 3, 5").contains("rows that are 1 or the rows that are 0"));
    // 4. m against M, and signs that contradict the letter.
    assert_eq!(vars("M(1,2)", "A,B").minterms, [0, 3]);
    assert_eq!(vars("m(1,2)", "A,B").minterms, [1, 2]);
    assert!(plain_error("ΣM(1,2)").contains("mixes two notations"));
    assert!(plain_error("Πm(1,2)").contains("mixes two notations"));
    // 5. Binary or decimal row numbers, and 1,023 as one number.
    assert!(plain_error("m(101, 110)").contains("binary or decimal"));
    assert!(error("m(101, 110)", Options { variables: "A,B,C", ..Default::default() }).contains("write 5 for 101"));
    assert!(plain_error("m(010, 011)").contains("starts with 0"));
    assert!(plain_error("m(1,023)").contains("starts with 0"));
    // 6. A row that is both a minterm and a don't-care.
    assert!(plain_error("m(1,2) + d(2,3)").contains("In both lists: 2."));
    // ... but a don't-care may overrule the value of an expression.
    let s = with("A & B", Options { dont_cares: "1", ..Default::default() });
    assert_eq!((s.sop.expression.as_str(), s.minterms, s.dont_cares), ("B", vec![3], vec![1]));
    // 7. OR next to XOR has no agreed order.
    assert!(plain_error("A OR B XOR C").contains("(A OR B) XOR C, or A OR (B XOR C)"));
    // 8. The letter v for OR, and operators inside a run of letters.
    assert!(error("p v q", Options { single_letters: true, ..Default::default() }).contains("For OR write OR"));
    assert!(error("AORB", Options { single_letters: true, ..Default::default() }).contains("could contain the operator OR"));
    assert_eq!(letters("u + v + w").sop.expression, "u + v + w");
    // 9. F = A: a name for the result or a comparison.
    assert!(plain_error("F = A & B").contains("enter only the part after it"));
    assert_eq!(with("F(B,A) = AB'", Options::default()).variables, ["B", "A"]);
    // 10. The order of the variables decides the row numbers.
    assert!(error("F(B,A) = m(1)", Options { variables: "A,B", ..Default::default() }).contains("give them once"));
    assert_eq!(with("F(B,A) = m(1)", Options::default()).sop.expression, "B'A");
    // 11. A and a.
    assert!(plain_error("A & a").contains("differ only in capital letters"));
    // 12. m(...) with a variable inside is the variable m and a bracket.
    assert_eq!(with("m(n + 1)", Options::default()).sop.expression, "m");
}

/// A missing space makes one name of an operator and a variable.
#[test]
fn operators_inside_names() {
    for (text, name, spaced) in [
        ("A and notB", "notB", "NOT B"),
        ("A AND notready", "notready", "NOT ready"),
        ("A -> NotB", "NotB", "NOT B"),
        ("A & not1", "not1", "NOT 1"),
        ("AorB", "AorB", "A OR B"),
        ("aANDb | c", "aANDb", "a AND b"),
        ("A & xorB", "xorB", "XOR B"),
        ("inXnorOut", "inXnorOut", "in XNOR Out"),
    ] {
        let s = with(text, Options::default());
        let note = format!("{name} is read as one variable. If it contains the operator");
        assert!(s.notes.iter().any(|n| n.starts_with(&note) && n.ends_with(&format!(": {spaced}."))), "{text}: {:?}", s.notes);
    }
    for text in ["floor & band", "A and not B", "sensor | motor", "Word & door1", "A nand B"] {
        assert_eq!(with(text, Options::default()).notes, [""; 0], "{text}");
    }
    // A listed name is meant.
    assert_eq!(vars("A & notB", "A, notB").notes, [""; 0]);
}

/// A point between digits is a decimal number or an address such as the PLC
/// input I0.1 (IEC 61131-3), and a line above a letter is a NOT or a letter.
#[test]
fn points_and_lines() {
    for (text, message) in [
        ("1.0", "\"1.0\" could be one value or 1 AND 0. For AND write 1*0."),
        ("A & 0.1", "\"0.1\" could be one value or 0 AND 1."),
        ("I0.0 AND I0.1", "\"I0.0\" could be one value or I0 AND 0. For AND write I0*0. A name cannot have a point, so write I0_0"),
        ("x1.0", "\"x1.0\" could be"),
        ("a·b + ā", "\"ā\" could be NOT or a letter of its own. For NOT write '"),
        ("Ā + B", "\"Ā\" could be NOT"),
        ("ȳ1 * b", "\"ȳ\" could be NOT"),
        ("bā + c", "\"ā\" could be NOT"),
    ] {
        assert!(plain_error(text).contains(message), "{text}: {}", plain_error(text));
    }
    assert!(error("abā", Options { single_letters: true, ..Default::default() }).contains("could be NOT"));
    for (text, sop) in [("A.B", "AB"), ("x1.x2", "x1x2"), ("1 . 0", "0"), ("A.1", "A"), ("māja & b", "b·māja")] {
        assert_eq!(with(text, Options::default()).sop.expression, sop, "{text}");
    }
    assert_eq!(vars("a & ā", "a, ā").sop.expression, "aā");
}

#[test]
fn reading_rows() {
    let same = |text: &str| assert_eq!(vars(text, "A,B,C").minterms, [1, 2, 3, 7], "{text}");
    for text in [
        "m(1,2,3,7)", "Σ(1 2 3 7)", "Σm(1–3; 7)", "m(1−3, 7)", "m(1 — 3 7)", "sum m(1..3, 7)", "minterms(1,2,3,7)", "f = ∑ m (1 - 3, 7)",
        "ΠM(0,4,5,6)", "Π(0,4-6)", "Maxterms(0, 4, 5, 6)", "product of maxterms (0,4,5,6)", "m(7,1,2,3,)",
    ] {
        same(text);
    }
    let free = |text: &str, dont_cares| {
        with(text, Options { variables: "A,B,C", dont_cares, ..Default::default() }).dont_cares
    };
    for (text, d) in [
        ("m(1) + d(2,3)", ""), ("Σm(1) + Σd(2,3)", ""), ("ΠM(1)·D(2,3)", ""), ("m(1), don't care(2,3)", ""),
        ("m(1)", "2,3"), ("m(1)", "d(2-3)"), ("A & B", "3 2"),
    ] {
        assert_eq!(free(text, d), [2, 3], "{text}");
    }
    assert!(vars("m(1,1,2)", "A,B").notes.iter().any(|n| n.contains("counts once")));
}

#[test]
fn errors() {
    for (text, message) in [
        ("", "Enter an expression"),
        ("m()", "no row numbers"),
        ("m(1,2", "not closed"),
        ("m(5-3)", "runs backwards"),
        ("m(1.5)", "\"1.5\" is not a row number"),
        ("m(-1)", "\"-1\" is not a row number or a range. Row numbers start at 0, and a range needs a number on both sides"),
        ("m(−1)", "\"−1\" is not a row number or a range"),
        ("m(3, -1)", "\"-1\" is not a row number or a range"),
        ("m(4 -)", "\"4-\" is not a row number or a range"),
        ("m(1..)", "\"1..\" is not a row number or a range"),
        ("m(1-2-3)", "\"1-2-3\" is not a row number or a range"),
        ("m(1...3)", "\"1...3\" is not a row number or a range"),
        ("m(1024)", "rows 0 to 1023"),
        ("m(99999999999999999999999)", "does not exist"),
        ("m(1) + m(2)", "twice"),
        ("m(1) + M(2)", "not both"),
        ("d(1)", "Only don't-cares"),
        ("m(1) + d(2) + d(3)", "two lists"),
        ("m(1) + A", "not expected after the row numbers"),
        ("m(1) + A(2)", "not expected before row numbers"),
        ("Σm(1, x)", "not a list of row numbers"),
        ("A & 😀", "\"😀\" is not expected"),
        ("A &", "Something is missing"),
        ("A&B&C&D&E&G&H&I&J&K&L", "There are 11 variables"),
    ] {
        assert!(plain_error(text).contains(message), "{text}: {}", plain_error(text));
    }
    let list = |text, variables| error(text, Options { variables, ..Default::default() });
    assert!(list("m(5)", "A,B").contains("2 variables (A, B) have rows 0 to 3"));
    assert!(list("m(5)", "ABC").contains("Separate names with commas"));
    assert!(list("m(1)", "A,B,C,D,E,G,H,I,J,K,L").contains("There are 11 variables"));
    let free = |text, dont_cares| error(text, Options { dont_cares, ..Default::default() });
    assert!(free("m(1) + d(2)", "3").contains("given twice"));
    assert!(free("A & B", "m(1)").contains("can only have don't-care rows"));
    assert!(free("A & B", "4").contains("Row 4 does not exist"));
    assert!(free("A & B", "-1").contains("\"-1\" is not a row number or a range"));
    assert!(free("A & B", "é").contains("not a row number"));
    assert!(error("a_b", Options { single_letters: true, ..Default::default() }).contains("not made of single letters"));
}

#[test]
fn size_limits() {
    let all = rows_where(10, |i| i != 1000);
    assert_eq!(cost(&with(&all, Options::default()).pos), (1, 10));
    let spaces = |n: usize| format!("m(1{})", " ".repeat(n - 4));
    assert_eq!(with(&spaces(MAX_LIST_CHARS), Options::default()).sop.expression, "A");
    assert!(plain_error(&spaces(MAX_LIST_CHARS + 1)).contains("longer than 8000 characters"));
    assert!(plain_error(&"é".repeat(200_000)).contains("longer than 8000 characters"));
    assert!(plain_error(&format!("{}A", "!".repeat(MAX_CHARS))).contains("longer than 1000 characters"));
}

/// Widths come from the names, whose length is limited.
#[test]
fn long_names() {
    let name = |c: &str| c.repeat(MAX_NAME);
    let s = with(&format!("{} & !{} | {}", name("x"), name("é"), name("z")), Options::default());
    assert!(report(&s).contains("Karnaugh map"));
}

#[test]
fn numbered_m_could_be_minterms() {
    let s = with("m0 + m1 + m5", Options::default());
    assert!(s.notes.iter().any(|n| n.contains("For minterms, write m(0,1,5)")), "{:?}", s.notes);
    for (text, names) in [("m0 + m1", "m0, m1"), ("m0 + x", ""), ("m1", ""), ("a + b", "")] {
        let s = with(text, Options { variables: names, ..Default::default() });
        assert!(!s.notes.iter().any(|n| n.contains("minterms")), "{text}: {:?}", s.notes);
    }
}
