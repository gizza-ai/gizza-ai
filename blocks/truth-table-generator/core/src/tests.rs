//! Expected tables come from published tables or from Python, as named at each
//! test. They were read or run on 2026-12-22.
use super::*;

fn with(expression: &str, options: Options) -> Truth {
    truth_table(expression, &options).unwrap_or_else(|e| panic!("{expression}: {e}"))
}

fn error(expression: &str) -> String {
    truth_table(expression, &Options::default()).expect_err(expression)
}

/// The result column from 0...0 to 1...1.
fn bits(expression: &str) -> String {
    with(expression, Options::default()).result.iter().map(|&b| if b { '1' } else { '0' }).collect()
}

/// The result column from TT...T to FF...F, taken from the printed table.
fn letters(expression: &str) -> String {
    let options = Options { values: "T/F", order: "true-first", format: "csv", ..Default::default() };
    with(expression, options).table.lines().skip(1).filter_map(|l| l.chars().last()).collect()
}

/// Wikipedia, "Truth table", condensed truth tables for binary operators (TT, TF, FT, FF).
#[test]
fn wikipedia_binary_operators() {
    for (column, spellings) in [
        ("TFFF", &["p AND q", "p & q", "p && q", "p*q", "p.q", "p·q", "p ∧ q", "p /\\ q"][..]),
        ("TTTF", &["p OR q", "p | q", "p || q", "p + q", "p ∨ q", "p \\/ q"]),
        ("FTTT", &["p NAND q", "p ↑ q", "p ⊼ q"]),
        ("FFFT", &["p nor q", "p ↓ q", "p ⊽ q"]),
        ("FTTF", &["p xor q", "p ^ q", "p ⊕ q", "p ⊻ q", "p ↮ q"]),
        ("TFFT", &["p XNOR q", "p ⊙ q", "p IFF q", "p <-> q", "p <=> q", "p ↔ q", "p ≡ q", "p ⇔ q"]),
        ("TFTT", &["p IMPLIES q", "p -> q", "p => q", "p → q", "p ⇒ q", "p –> q", "p ==> q"]),
    ] {
        for s in spellings {
            assert_eq!(letters(s), column, "{s}");
        }
    }
}

/// Wikipedia, "Truth table", sections "Alternating method" and "Combinatorial
/// method" (P Q R and A B C from TTT to FFF), and "Applications".
#[test]
fn wikipedia_compound_tables() {
    assert_eq!(letters("P→(Q∨R→(R→¬P))"), "FTFTTTTT");
    assert_eq!(letters("(A→C)∧(B→C)"), "TFTFTFTT");
    assert_eq!(letters("(A∨B)→C"), "TFTFTFTT");
    assert_eq!(letters("(p→q)≡(¬p∨q)"), "TTTT");
}

/// Rosetta Code, "Truth table", outputs of the 11l, ALGOL 68 and 8080 programs.
#[test]
fn rosetta_code_tables() {
    assert_eq!(bits("A ^ (B ^ (C ^ D))"), "0110100110010110");
    assert_eq!(bits("S | ( T ^ U )"), "01101111");
    assert_eq!(bits("!A | B"), "1101");
    // printed from TTT to FFF
    assert_eq!(letters("( NOT a ) OR ( b AND c )"), "TFFFTTTT");
    let t = with("(S=>H) & (H=>M) => (S=>M)", Options::default());
    assert_eq!(t.variables, ["H", "M", "S"]);
    assert_eq!(t.kind(), "tautology");
}

/// Wikipedia, "Canonical normal form": sum u and carry co of a full adder with
/// inputs ci, x, y; u = m1+m2+m4+m7 = M0 M3 M5 M6 and co = M0 M1 M2 M4.
#[test]
fn wikipedia_full_adder() {
    let options = Options { variables: "ci, x, y", ..Default::default() };
    let u = with("ci XOR (x XOR y)", options);
    assert_eq!(u.rows_with(true), [1, 2, 4, 7]);
    assert_eq!(u.rows_with(false), [0, 3, 5, 6]);
    let co = with("xy + ci(x + y)", options);
    assert_eq!(co.rows_with(false), [0, 1, 2, 4]);
}

/// Python 3.13: eval of the same expression with &, ^ and | (which have the
/// order AND, XOR, OR) or not/and/or; a <= b on bools is implication.
#[test]
fn python_values() {
    // a & b | c & d
    assert_eq!(bits("a & b | c & d"), "0001000100011111");
    // a ^ b & c
    assert_eq!(bits("a ^ b & c"), "00011110");
    // not a and b or c and not d
    assert_eq!(bits("not a and b or c and not d"), "0010111100100010");
    // a <= (b <= c), and not (a <= b) <= c, which is 01011101
    assert_eq!(bits("a -> b -> c"), "11111101");
    assert_eq!(bits("(a -> b) -> c"), "01011101");
    // ((not a or b) <= (c and d)) == (a ^ d)
    assert_eq!(bits("!a | b -> c & d <-> a ^ d"), "1011101110100100");
    // a ^ b ^ c ^ d ^ e
    assert_eq!(bits("a ^ b ^ c ^ d ^ e"), "01101001100101101001011001101001");
}

/// The usual order in logic courses: not, and, or, implies, iff, with -> read
/// from the right.
#[test]
fn order_of_operators() {
    for (short, read) in [
        ("~p -> q | r -> p | q & r", "¬p → ((q ∨ r) → (p ∨ (q ∧ r)))"),
        ("A -> B <-> C", "(A → B) ↔ C"),
        ("!A & B", "¬A ∧ B"),
        ("not (A and B) or C", "NOT (A AND B) OR C"),
        ("A'B + (A+B)'", "(¬A ∧ B) ∨ ¬(A ∨ B)"),
    ] {
        assert_eq!(with(short, Options::default()).expression, read);
    }
}

#[test]
fn unclear_order_needs_brackets() {
    assert_eq!(
        error("A XOR B OR C"),
        "There is no agreed order for XOR next to OR, so it needs brackets: (A XOR B) OR C, or A XOR (B OR C)."
    );
    assert!(error("A | B & D ^ C").contains("(A ∨ (B ∧ D)) ⊕ C, or A ∨ ((B ∧ D) ⊕ C)"));
    assert!(error("A NAND B NAND C").contains("(A NAND B) NAND C, or A NAND (B NAND C)"));
    assert!(error("A AND B OR C NAND D").contains("(B OR C) NAND D"));
    assert!(error("A NOR B AND C").contains("needs brackets"));
    assert_eq!(bits("A NAND B -> !C"), bits("(A NAND B) -> (!C)"));
}

#[test]
fn joined_letters() {
    assert_eq!(
        error("AB + A'C"),
        "\"AB\" could be one variable or A AND B. For AND, write A*B. Or list the variables in \"variables\": A, B, C to read each letter as a variable, or A, AB, C to keep whole names."
    );
    let abc = Options { variables: "A, B, C", ..Default::default() };
    assert_eq!(with("AB + A'C", abc).result, with("A*B + !A*C", Options::default()).result);
    assert_eq!(with("A B' C", abc).expression, "A ∧ ¬B ∧ C");
    let whole = with("AB + A'C", Options { variables: "AB A C", ..Default::default() });
    assert_eq!(whole.variables, ["AB", "A", "C"]);
    for unclear in ["CLK & EN", "ab + c", "x1x2 + x3", "cat & t"] {
        assert!(error(unclear).contains("could be one variable"), "{unclear}");
    }
    let clk = with("CLK & EN", Options { variables: "CLK, EN", ..Default::default() });
    assert_eq!(clk.rows_with(true), [3]);
    assert_eq!(with("x1x2 + x3", Options { variables: "x1,x2,x3", ..Default::default() }).expression, "(x1 ∧ x2) ∨ x3");
    let e = |expression, variables| truth_table(expression, &Options { variables, ..Default::default() }).unwrap_err();
    assert!(e("aaa", "a, aa").contains("more than one way"));
    assert!(e("A & D", "A, B").contains("\"D\" is not in the list"));
    assert!(e("A & b", "A, B").contains("but \"B\" is"));
    assert!(e("A", "A, and").contains("word of the expression language"));
    assert!(e("A", "A, A").contains("twice"));
    assert!(e("A", "A, 1").contains("not a name"));
    assert_eq!(with("rain | door_open", Options::default()).variables, ["door_open", "rain"]);
    assert_eq!(with("abc | d", Options::default()).notes, ["abc is read as one variable. For a AND b AND c write a*b*c."]);
}

#[test]
fn variables_and_rows() {
    assert_eq!(with("x10 | x2 | b | A", Options::default()).variables, ["A", "b", "x2", "x10"]);
    let extra = with("A", Options { variables: "B, A", ..Default::default() });
    assert_eq!((extra.rows_with(true), extra.notes), (vec![1, 3], vec!["Not used in the expression: B.".to_string()]));
    let constant = with("1 AND NOT 0", Options::default());
    assert_eq!((constant.variables.len(), constant.table.as_str()), (0, "1 AND NOT 0\n-----------\n1"));
    assert_eq!(with("A & false", Options::default()).kind(), "contradiction");
    assert!(error("A & a").contains("differ only in capital letters"));
    let ten: Vec<String> = (1..=10).map(|i| format!("x{i}")).collect();
    let t = with(&ten.join("&"), Options::default());
    assert_eq!((t.result.len(), t.rows_with(true)), (1024, vec![1023]));
    assert!(error(&format!("{} & x11", ten.join("&"))).starts_with("There are 11 variables"));
}

#[test]
fn formats() {
    let options = Options { steps: true, ..Default::default() };
    assert_eq!(
        with("!(a_1 | B)", options).table,
        "a_1 B | a_1 ∨ B | ¬(a_1 ∨ B)\n------+---------+-----------\n\
         0   0 | 0       | 1\n0   1 | 1       | 0\n1   0 | 1       | 0\n1   1 | 1       | 0"
    );
    assert_eq!(
        with("!(a_1 | B)", Options { format: "markdown", ..options }).table,
        "| a\\_1 | B | a\\_1 ∨ B | ¬(a\\_1 ∨ B) |\n| :-: | :-: | :-: | :-: |\n\
         | 0 | 0 | 0 | 1 |\n| 0 | 1 | 1 | 0 |\n| 1 | 0 | 1 | 0 |\n| 1 | 1 | 1 | 0 |"
    );
    assert_eq!(
        with("A nand x2", Options { format: "csv", values: "T/F", order: "true-first", ..Default::default() }).table,
        "A,x2,A NAND x2\nT,T,F\nT,F,T\nF,T,T\nF,F,T"
    );
    assert_eq!(
        with("rain -> x12", Options { format: "latex", ..Default::default() }).table,
        "\\[\n\\begin{array}{cc|c}\n\\mathit{rain} & x_{12} & \\mathit{rain} \\to x_{12} \\\\ \\hline\n\
         0 & 0 & 1 \\\\\n0 & 1 & 1 \\\\\n1 & 0 & 0 \\\\\n1 & 1 & 1\n\\end{array}\n\\]"
    );
    assert!(with("(A and B) or not C", options).table.starts_with("A B C | A AND B | NOT C | (A AND B) OR NOT C\n------+---------+-------+-----"));
    // Steps that do not fit are numbered.
    let long = with("(rain | snow | hail) & wind", options).table;
    assert!(long.starts_with("hail rain snow wind | [1] | (rain ∨ snow ∨ hail) ∧ wind\n"), "{long}");
    assert!(long.ends_with("\n\n[1] = rain ∨ snow ∨ hail"), "{long}");
    let bad = |o: Options| truth_table("A", &o).unwrap_err();
    assert!(bad(Options { values: "yes/no", ..Default::default() }).contains("1/0 or T/F"));
    assert!(bad(Options { order: "up", ..Default::default() }).contains("false-first or true-first"));
    assert!(bad(Options { format: "pdf", ..Default::default() }).contains("text, markdown, csv or latex"));
}

#[test]
fn page_report() {
    assert_eq!(
        report(&with("p ^ q", Options::default())),
        "Read as: p ⊕ q\n\np q | p ⊕ q\n----+------\n0 0 | 0\n0 1 | 1\n1 0 | 1\n1 1 | 0\n\n\
         True in 2 of 4 rows.\nMinterms: Σm(1, 2)\nMaxterms: ΠM(0, 3)\n\n^ is read as XOR. For AND write & or AND."
    );
    assert!(report(&with("p | !p", Options::default())).contains("Always true (a tautology).\nMinterms: Σm(0, 1)"));
}

#[test]
fn errors_say_what_to_do() {
    for (expression, message) in [
        ("", "Enter an expression"),
        (" \u{feff}\n", "Enter an expression"),
        ("p v q", "For OR write OR"),
        ("(p) v (q)", "For OR write OR"),
        ("A B", "no operator between \"A\" and \"B\""),
        ("A NOT B", "no operator between"),
        ("(A) x (B)", "no operator between"),
        ("A AND", "ends after \"AND\""),
        ("AND A", "missing before \"AND\""),
        ("A AND OR B", "missing between \"AND\" and \"OR\""),
        ("(A | B", "not closed"),
        ("(A | B]", "Use \")\""),
        ("A | B)", "no opening bracket"),
        ("A & ()", "nothing between the brackets"),
        ("F = A & B", "enter only the part after it"),
        ("A == B", "write XNOR"),
        ("A != B", "write XOR"),
        ("A <= B", "write ->"),
        ("A <- B", "B -> A"),
        ("-A", "For NOT write !"),
        ("AND(A, B)", "A AND B instead of AND(A, B)"),
        ("NOT(A, B)", "one expression at a time"),
        ("'A' & 'B'", "Write names without quotes"),
        ("\"A\" & B", "without quotes"),
        ("A\u{305} + B", "line above"),
        ("if p then q", "A -> B"),
        ("2A + B", "only numbers are 0 and 1"),
        ("A & 😀", "\"😀\" is not expected"),
        ("A \u{0} B", "U+0000"),
    ] {
        let e = truth_table(expression, &Options::default()).expect_err(expression);
        assert!(e.contains(message), "{expression}: {e}");
    }
    assert_eq!(with("T & A", Options::default()).notes.len(), 1);
    // Names in other scripts are fine.
    assert_eq!(with("é ∧ λ₁ ∧ 雨", Options::default()).variables, ["é", "λ1", "雨"]);
    assert_eq!(with("雨 | é", Options::default()).table.lines().next(), Some("é 雨 | 雨 ∨ é"));
}

#[test]
fn size_limits() {
    let long = |n: usize| format!("A{}", " ".repeat(n - 1));
    assert!(truth_table(&long(MAX_CHARS), &Options::default()).is_ok());
    assert!(error(&long(MAX_CHARS + 1)).contains("longer than 1000 characters"));
    let nested = |n: usize| format!("{}A{}", "(".repeat(n), ")".repeat(n));
    assert_eq!(bits(&nested(MAX_BRACKETS)), "01");
    assert!(error(&nested(MAX_BRACKETS + 1)).contains("more than 100 deep"));
    assert_eq!(bits(&format!("{}A", "!".repeat(999))), "10");
    assert_eq!(bits(&["a"; 333].join("->")), "11");
    assert!(error(&"n".repeat(31)).contains("longer than 30 characters"));
    let options = Options { steps: true, ..Default::default() };
    // k NOTs are k - 1 steps and the result
    assert!(truth_table(&format!("{}A", "!".repeat(MAX_STEPS + 1)), &options).is_ok());
    assert!(truth_table(&format!("{}A", "!".repeat(MAX_STEPS + 2)), &options).unwrap_err().contains("21 intermediate steps"));
    let run = "a".repeat(MAX_CHARS);
    assert!(truth_table(&run, &Options { variables: "a, aa", ..Default::default() }).is_err());
    assert!(truth_table(&run, &Options { variables: "a", ..Default::default() }).is_ok());
    assert!(truth_table("A", &Options { variables: &run, ..Default::default() }).is_err());
}
