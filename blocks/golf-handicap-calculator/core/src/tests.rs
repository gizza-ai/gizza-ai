use super::*;

fn rounds(text: &str) -> Result<Outcome, String> {
    calculate(text, "", "")
}
fn diffs(text: &str) -> Result<Outcome, String> {
    calculate("", text, "")
}
/// The differentials in tenths.
fn values(o: &Outcome) -> Vec<i64> {
    o.rows.iter().map(|r| r.differential).collect()
}
fn index(text: &str) -> String {
    diffs(text).unwrap().shown.unwrap()
}
fn note(o: &Outcome, text: &str) -> bool {
    o.notes.iter().any(|n| n.contains(text))
}
fn refused(result: Result<Outcome, String>, text: &str) {
    match result {
        Ok(o) => panic!("accepted, expected {text:?}: {:?}", values(&o)),
        Err(e) => assert!(e.contains(text), "{e:?} does not contain {text:?}"),
    }
}

// Rules of Handicapping, Rule 5.1c: the three printed examples of rounding.
#[test]
fn rule_5_1c_rounding_of_minus_differentials() {
    assert_eq!([half_up(-154, 10), half_up(-155, 10), half_up(-156, 10)], [-15, -15, -16]);
    // The same through ready differentials
    assert_eq!(values(&diffs("-1.54, -1.55, -1.56").unwrap()), [-15, -15, -16]);
    // Ties from real ratings: 113 / 113 x (70 - 71.5) is exact; on slope 120, 113 x -1.5 / 120 = -1.4125
    assert_eq!(values(&rounds("70 71.5 113\n70 71.5 120").unwrap()), [-15, -14]);
}

// Rules of Handicapping, interpretations 5.2a/1 and 5.2a/2: three printed examples.
#[test]
fn rule_5_2a_printed_examples() {
    assert_eq!(index("15.3, 15.2, 16.6"), "13.2");
    assert_eq!(index("40.7, 42.4, 36.1"), "34.1");
    assert_eq!(index("40.7, 42.4, 36.1, 45.9, 43.6, 45.0"), "37.4");
}

// Rules of Handicapping, table of Rule 5.2a (R&A website, checked 2027-01-02) and Rule 5.2b.
#[test]
fn rule_5_2_table() {
    let expected = [(3, 1, -2), (4, 1, -1), (5, 1, 0), (6, 2, -1), (7, 2, 0), (8, 2, 0), (9, 3, 0), (10, 3, 0), (11, 3, 0), (12, 4, 0), (13, 4, 0), (14, 4, 0), (15, 5, 0), (16, 5, 0), (17, 6, 0), (18, 6, 0), (19, 7, 0), (20, 8, 0)];
    for (n, lowest, adjustment) in expected {
        assert_eq!(table(n), Some((lowest, adjustment)), "{n}");
    }
    assert_eq!([table(0), table(1), table(2)], [None; 3]);
}

// golfergeeks.com, free handicap calculator: the example with three rounds and the table of
// scores on a course with rating 71.0 and slope 125.
#[test]
fn published_examples() {
    let o = rounds("90 71.5 128\n86 70.8 124\n94 72.4 131").unwrap();
    assert_eq!((values(&o), o.shown.as_deref()), (vec![163, 139, 186], Some("11.9")));
    let o = rounds("80 71.0 125\n85 71.0 125\n90 71.0 125\n95 71.0 125\n100 71.0 125\n105 71.0 125").unwrap();
    assert_eq!(values(&o), [81, 127, 172, 217, 262, 307]);
}

// The values given in the order for this tool.
#[test]
fn ordered_values() {
    let o = rounds("85 71.2 131\n70 72.3 125\n95 69.8 120 1").unwrap();
    assert_eq!(values(&o), [119, -21, 228]);
    assert_eq!(index("11.9, 14.2, 9.8"), "7.8");
    let o = diffs("11.9, 14.2, 9.8, 16.5, 12.3, 18.0").unwrap();
    assert_eq!(o.shown.as_deref(), Some("9.9"));
    assert_eq!(o.steps, ["Average of the lowest 2: (9.8 + 11.9) ÷ 2 = 10.85", "Adjustment for few rounds: 10.85 − 1.0 = 9.85", "Nearest tenth: 9.9"]);
    let twenty = "9.5 9.8 10.4 10.9 11.2 11.9 12.0 12.3 12.4 13 14 15 16 17 18 19 20 21 22 23";
    let o = diffs(twenty).unwrap();
    assert_eq!((o.shown.as_deref(), o.lowest_used), (Some("11.0"), 8));
    assert_eq!(o.rows.iter().filter(|r| r.counts).count(), 8);
}

// 200 random records from a separate Python script with fractions and decimal's rounding modes.
#[test]
fn python_reference() {
    let mut n = 0;
    for line in include_str!("python_cases.txt").lines() {
        let p: Vec<&str> = line.split(" | ").collect();
        let o = rounds(p[0]).unwrap();
        let shown: Vec<String> = values(&o).iter().map(|v| report::tenths(*v).replace('−', "-")).collect();
        assert_eq!(shown.join(" "), p[1], "{line}");
        assert_eq!(report::tenths(o.index.unwrap()).replace('−', "-"), p[2], "{line}");
        n += 1;
    }
    assert_eq!(n, 200);
}

#[test]
fn plus_zero_and_maximum() {
    let o = diffs("0.8, 2.1, 1.5").unwrap();
    assert_eq!((o.index, o.summary.as_str()), (Some(-12), "Handicap Index: +1.2"));
    assert!(note(&o, "+1.2 is a plus handicap: the calculated value is −1.2") && note(&o, "Rule 5.2c"));
    assert_eq!(index("2, 3, 4"), "0.0");
    // (-1.2 - 1.3) / 2 = -1.25, upwards to -1.2
    let o = diffs("-1.2 -1.3 0 1 2 3 4").unwrap();
    assert_eq!(o.shown.as_deref(), Some("+1.2"));
    assert!(note(&o, "−1.25 is halfway") && o.steps[0].contains("(−1.3 − 1.2) ÷ 2 = −1.25"), "{:?}", o.steps);
    // Rule 5.3
    let o = diffs("60, 58.1, 57").unwrap();
    assert_eq!(o.shown.as_deref(), Some("54.0"));
    assert!(o.steps.last().unwrap().contains("highest Handicap Index is 54.0"));
    // 130 strokes on 70.0/113 is 60.0
    assert_eq!(rounds("130 70.0 113; 131 70.0 113; 132 70.0 113").unwrap().shown.as_deref(), Some("54.0"));
    // A very good round on a hard course: (113 / 113) x (62 - 77.4)
    assert_eq!(values(&rounds("62 77.4 113").unwrap()), [-154]);
}

#[test]
fn few_and_many_rounds() {
    let o = rounds("85 71.2 131\n90 70.1 125").unwrap();
    assert_eq!((o.index, o.summary.as_str()), (None, "No Handicap Index yet: 2 of at least 3 rounds"));
    assert!(o.rows.iter().all(|r| !r.counts) && o.report().contains("11.9"));
    // 22 values: the order decides which 20 count
    let text = "1 2 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 5 6";
    refused(diffs(text), "Set the order to oldest-first or newest-first");
    let old = calculate("", text, "oldest-first").unwrap();
    let new = calculate("", text, "newest-first").unwrap();
    assert_eq!((old.rows[0].number, old.rows.len(), new.rows[0].number, new.rows.len()), (3, 20, 1, 20));
    // (5+6+30+31+32+33+34+35)/8 = 25.75; (1+2+30+31+32+33+34+35)/8 = 24.75
    assert_eq!((old.shown.as_deref(), new.shown.as_deref()), (Some("25.8"), Some("24.8")));
    assert!(note(&old, "the last 20 in your list") && note(&new, "the first 20 in your list"));
    refused(calculate("", "1 2 3", "latest"), "is not a choice");
}

// 11.9, 14.2, 9.8 and 16.5, 12.3, 18.0 from the order, the first from a scorecard.
#[test]
fn rounds_and_ready_differentials_together() {
    let o = calculate("85 71.2 131", "14.2, 9.8, 16.5, 12.3, 18.0", "").unwrap();
    assert_eq!((o.shown.as_deref(), o.given), (Some("9.9"), 6));
    assert!(note(&o, "Rounds (1) and ready differentials (5) were added up: 6 together"));
    assert!(o.report().contains("  3.   9.8 *  ready"), "{}", o.report());
}

#[test]
fn accepted_forms_of_a_round() {
    for text in [
        "85 71.2 131", "85, 71.2, 131", "85,71.2,131", "85;71.2;131", "85\t71.2\t131", "85; 71,2; 131", "85 71,2 131", "85, 71,2, 131", "85;71,2;131",
        "85 71.2/131", "85 71.2 / 131", "85, 71.2/131", "85\t71.2/131", "85 71.2 131 0", "85,71.2,131,", "85.0 71.20 131.0", "85\u{a0}71.2\u{a0}131", "\u{feff}85 71.2 131\r\n",
        "Rounds: 85 71.2 131", "\"85 71.2 131\"", "85 71.2 131.", "Score Rating Slope\n85 71.2 131", "Score,Course Rating,Slope Rating,PCC\n85,71.2,131,", "Score,Course Rating,Slope Rating,PCC\n85,71.2,131",
        "Slope; Rating; Score\n131; 71,2; 85", "Score Course Rating Slope Rating PCC\n85 71.2 131 0", "Date,Course,Adjusted Gross Score,C.R./Slope\n2026-05-01,Old Links,85,71.2/131",
        "#\tScore\tSlope\tRating\n1\t85\t131\t71,2", "Score, Rating/Slope\n85, 71.2/131", "SCORE, RATING, SLOPE\n\n85 71.2 131",
    ] {
        let o = rounds(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
        assert_eq!(o.rows.iter().map(|r| r.round.unwrap()).collect::<Vec<_>>(), [Round { score: 85, rating: 712, slope: 131, pcc: 0 }], "{text:?}");
    }
    for text in ["85 71.2 131 1", "85, 71.2, 131, +1", "85,71.2,131,1", "85;71,2;131;1", "Score PCC Rating Slope\n85 1 71.2 131"] {
        assert_eq!(rounds(text).unwrap().rows[0].round.unwrap().pcc, 1, "{text:?}");
    }
    assert_eq!(rounds("85 71.2 131 −1").unwrap().rows[0].step, "(113 ÷ 131) × (85 − 71.2 − (−1)) ≈ 12.7664");
    for text in ["85 71.2 131; 90 70.1 125; 88 71 120", "85 71.2 131, 90 70.1 125, 88 71 120", "85,71.2,131; 90,70.1,125; 88,71,120", "85 71.2 131\n90 70.1 125\n88 71 120\n"] {
        assert_eq!(values(&rounds(text).unwrap()), [119, 180, 160], "{text:?}");
    }
    assert!(note(&rounds("Date,Score,Rating,Slope\n1 May,85,71.2,131").unwrap(), "Not used: the column Date."));
}

// Inputs that a person can mean in two ways: refused with advice.
#[test]
fn ambiguous_input_is_refused() {
    refused(rounds("85 131 71.2"), "the Course Rating \"131\" is not from 40 to 90");
    refused(rounds("71.2 85 131"), "the score \"71.2\" is not a whole number");
    refused(rounds("72 85 113"), "\"85\" in the place of the Course Rating looks like a score");
    refused(rounds("74 81 113"), "\"81\" in the place of the Course Rating looks like a score");
    for (text, cell) in [("85 72 70.0", "70.0"), ("72.0 75 113", "72.0"), ("72.0 70 113", "72.0")] {
        refused(rounds(text), &format!("\"{cell}\" has a decimal, as a Course Rating has, and it is not in the second place"));
    }
    refused(rounds("85, 90, 88"), "looks like a score. A Course Rating above 80 needs its decimal");
    refused(rounds("1 85 71.2 131"), "Leave out other values, such as a par, a row number or a date");
    refused(rounds("85 71.2 131 72"), "par is not needed");
    refused(rounds("42 35.6 131"), "18 holes");
    refused(rounds("42 71.2 131"), "9-hole scores are not supported");
    refused(rounds("85 71.2 131 90 70.1 125"), "there are 6 values");
    refused(rounds("11.9, 14.2, 9.8"), "ready differentials");
    refused(rounds("11.9\n14.2\n9.8"), "ready differentials");
    refused(diffs("11,14,9"), "a comma can separate two values or be a decimal mark");
    refused(diffs("11,9"), "a comma can separate");
    refused(diffs("11,9,14,2,9,8"), "a comma can separate");
    refused(diffs("+1.2, 3.4, 5"), "can mean better or worse");
    refused(diffs("1 11.9\n2 14.2\n3 9.8"), "row number");
    refused(diffs("85 11.9\n90 14.2"), "looks like a table");
    refused(diffs("85, 90, 88"), "look like scores");
    refused(diffs("85 71.2 131"), "is not from -20 to 100");
    refused(calculate("85 71.2 131\n90 70.1 125", "11.9, 18.0", ""), "every round would count twice");
    refused(calculate(&"85 71.2 131\n".repeat(11), &"1 ".repeat(10), "oldest-first"), "not clear which are the latest");
}

// The advice of these errors works.
#[test]
fn advice_works() {
    assert_eq!(values(&rounds("Score, Rating, Slope\n85 72 70").unwrap()), [210]);
    // Another round settles the order
    assert_eq!(values(&rounds("85 72 70\n85 71.2 131").unwrap()), [210, 119]);
    assert_eq!(values(&rounds("Score, Slope, Rating\n85 131 71.2").unwrap()), [119]);
    assert_eq!(values(&rounds("#, Score, Rating, Slope\n1, 85, 71.2, 131").unwrap()), [119]);
    assert_eq!(values(&rounds("Score, Rating, Slope\n72 85 113").unwrap()), [-130]);
}

#[test]
fn accepted_forms_of_differentials() {
    for text in ["11.9, 14.2, 9.8", "11.9 14.2 9.8", "11.9,14.2,9.8", "11.9; 14.2; 9.8", "11.9\n14.2\n9.8\n", "11.9\t14.2\t9.8", "11,9 14,2 9,8", "11,9, 14,2, 9,8", "11,9; 14,2; 9,8", "Differentials: 11.9, 14.2, 9.8.", "Differential\n11.9\n14.2\n9.8", "Diff\r\n11.9\r\n14.2\r\n9.8\r\n"] {
        assert_eq!(values(&diffs(text).unwrap_or_else(|e| panic!("{text:?}: {e}"))), [119, 142, 98], "{text:?}");
    }
    assert!(note(&diffs("11,9 14,2 9,8").unwrap(), "11,9 is 11.9"));
    assert_eq!(values(&diffs("11, 14, 9").unwrap()), [110, 140, 90]);
    let o = diffs("11.85, 14.24, −1.5").unwrap();
    assert_eq!(values(&o), [119, 142, -15]);
    assert!(note(&o, "first rounded to the nearest tenth"));
}

#[test]
fn wrong_input() {
    for (text, message) in [
        ("85 71.2", "there are 2 values, and a round has 3 or 4"),
        ("85 71.2 54", "55 to 155"),
        ("85 71.2 156", "55 to 155"),
        ("85 71.25 131", "at most one decimal"),
        ("85.5 71.2 131", "whole number from 40 to 200"),
        ("250 71.2 131", "40 to 200"),
        ("85 71.2 131 4", "from -1 to 3"),
        ("85 71.2 131 0.5", "from -1 to 3"),
        ("85 71.2 131\n9O 70.1 125", "Line 2"),
        ("score 85 71.2 131", "is not a number"),
        ("85 71.2 131 windy", "\"windy\" is not a number"),
        ("2026-05-01 85 71.2 131", "\"2026-05-01\" is not a number"),
        ("85 71.2 131\\n90 70.1 125", "semicolon between two rounds"),
        ("85 71.2 1e2", "is not a number"),
        ("85,,131", "Course Rating \"\""),
        ("Score, Holes, Slope\n85 18 131", "the heading \"Holes\" is not known"),
        ("Score, Gross, Rating, Slope\n85, 85, 71.2, 131", "need one column Score, and there are 2"),
        ("Score, Slope\n85 131", "one column Course Rating, and there are 0"),
        ("Date Score Rating Slope\n1 May 85 71.2 131", "put commas or tabs between all columns"),
        ("Date,Score,Rating,Slope\n2026-05-01,85,71.2", "3 cells under 4 headings"),
        ("Score, Rating, Slope\n85 131 71.2", "Course Rating \"131\""),
        ("Score, Rating, Slope", "There are no rounds"),
        ("８５ 71.2 131", "is not a number"),
        ("é", "is not known"),
        (",,,", "Line 1"),
        (";", "There are no rounds"),
        ("", "There are no rounds"),
    ] {
        refused(rounds(text), message);
    }
    for (text, message) in [("11.9,,9.8", "empty place"), ("11.9 - 1.2", "is not a differential"), ("11.9, abc", "\"abc\" is not a differential"), ("11.9**, 14.2", "is not a differential"), ("é", "is not a differential"), ("-20.1, 3, 4", "-20 to 100"), (",", "no values"), ("1e1 2 3", "is not a differential")] {
        refused(diffs(text), message);
    }
}

#[test]
fn limits() {
    refused(rounds(&"8".repeat(MAX_CHARS + 1)), "longer than 20000 characters");
    refused(rounds(&"8".repeat(MAX_CHARS)), "there is 1 value");
    refused(diffs(&"é".repeat(MAX_CHARS)), "is not a differential");
    refused(diffs(&"1 ".repeat(MAX_ROUNDS + 1)), "more than 200");
    refused(rounds(&"85 71.2 131\n".repeat(MAX_ROUNDS + 1)), "more than 200");
    assert_eq!(calculate(&"85 71.2 131\n".repeat(MAX_ROUNDS), "", "oldest-first").unwrap().shown.as_deref(), Some("11.9"));
}

#[test]
fn text_result() {
    let text = rounds("85 71.2 131\n70 72.3 125\n95 69.8 120 1").unwrap().report();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[..11], [
        "Handicap Index: +4.1",
        "The lowest of 3 differentials, minus 2.0",
        "",
        "Score differentials (* = counts)",
        "  1.  11.9    (113 ÷ 131) × (85 − 71.2) ≈ 11.9038",
        "  2.  −2.1 *  (113 ÷ 125) × (70 − 72.3) = −2.0792",
        "  3.  22.8    (113 ÷ 120) × (95 − 69.8 − 1) ≈ 22.7883",
        "",
        "Steps",
        "- Lowest differential: −2.1",
        "- Adjustment for few rounds: −2.1 − 2.0 = −4.1",
    ]);
}

// The expected values in the tests below: differentials by hand from the formula of Rule 5.1a, the
// index from the table of Rule 5.2a (3 values: the lowest - 2.0; 4 values: the lowest - 1.0).
fn read(text: &str) -> (Vec<i64>, Option<String>) {
    let o = diffs(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
    (values(&o), o.shown)
}

#[test]
fn list_numbers_are_not_differentials() {
    for text in [
        "1. 11.9\n2. 14.2\n3. 9.8", "1. 11.9, 2. 14.2, 3. 9.8", "1. 11.9 2. 14.2 3. 9.8", "1. 11.9; 2. 14.2; 3. 9.8.", "1) 11.9\n2) 14.2\n3) 9.8", "(1) 11.9 (2) 14.2 (3) 9.8",
        "1.\t11.9\r\n2.\t14.2\r\n3.\t9.8", "Differentials:\n1. 11.9\n2. 14.2\n3. 9.8", "1. 11,9\n2. 14,2\n3. 9,8", "1. 11,9, 2. 14,2, 3. 9,8", "1. 11.9*\n2. 14.2\n3. 9.8*",
    ] {
        assert_eq!(read(text), (vec![119, 142, 98], Some("7.8".into())), "{text:?}");
        assert!(note(&diffs(text).unwrap(), "Not used: the list numbers 1 to 3."), "{text:?}");
    }
    // A point without a digit after it is never a value.
    for text in ["11. 9 14.2 9.8", "14.2 11. 9 9.8", "1. 11.9", "2. 11.9\n3. 14.2", "1. 11.9\n3. 14.2", "1. 11.9 14.2\n2. 9.8", "1. 9 2. 3 3. 1", "11., 14.2, 9.8", "1. 2. 11.9 14.2"] {
        refused(diffs(text), "ends with a decimal mark");
    }
    refused(diffs("11, 9 14,2 9,8"), "a comma can separate");
    refused(diffs("11 .9 14.2 9.8"), "has a space before the decimal point. Write 11.9, or 0.9");
    assert_eq!(values(&diffs(".9, 14.2, 9.8").unwrap()), [9, 142, 98]);
    for text in ["1 11.9\n2 14.2\n3 9.8", "01 11.9 02 14.2 03 9.8", "3 11.9 2 14.2 1 9.8", "5 11.9\n6 14.2\n7 9.8", "11.9 1 14.2 2 9.8 3", "1, 11.9, 2, 14.2"] {
        refused(diffs(text), "row number");
    }
    for text in ["1. 85 71.2 131\n2. 90 70.1 125\n3. 88 71 120", "1) 85, 71.2, 131; 2) 90, 70.1, 125; 3) 88, 71, 120", "1. 85 71.2 131, 2. 90 70.1 125, 3. 88 71 120", "- 85 71.2 131\n- 90 70.1 125\n- 88 71 120", "• 85 71.2 131.\n• 90 70.1 125.\n• 88 71 120."] {
        let o = rounds(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
        // 113/131 x 13.8 = 11.90, 113/125 x 19.9 = 17.99, 113/120 x 17 = 16.01
        assert_eq!((values(&o), o.shown.as_deref()), (vec![119, 180, 160], Some("9.9")), "{text:?}");
        assert!(note(&o, "list numbers or bullets"));
    }
    refused(rounds("2. 85 71.2 131"), "\"2.\" is not a number");
    refused(rounds("85 71. 2 131"), "\"71.\" is not a number");
    refused(rounds("1. 11.9\n2. 14.2"), "ready differentials");
}

#[test]
fn comma_next_to_decimal_points() {
    for text in ["10,5 12.3 9.8", "10,5, 12.3, 9.8", "12.3 10,5 9.8", "10,5\n12.3\n9.8", "12.3; 10,5; 9.8", "-1,5 12.3 9.8", "12.3,10,5 9.8"] {
        refused(diffs(text), "a comma can separate two values or be a decimal mark");
    }
    refused(diffs("1,234.5 3 4"), "In \"1,234.5\" a comma");
    refused(diffs("1,234.5,3,4"), "a comma can separate");
    // One line with commas only and a point as the decimal mark, as in a CSV file
    let o = diffs("12.4,9.5,14,10,11.2").unwrap();
    assert_eq!((values(&o), o.shown.as_deref()), (vec![124, 95, 140, 100, 112], Some("9.5")));
    assert!(note(&o, "Every comma was read as a separator"));
    // Nothing unclear, no note
    for text in ["11.9,14.2,9.8", "11.9, 14, 9.8"] {
        assert!(!note(&diffs(text).unwrap(), "comma"), "{text}");
    }
    assert_eq!(read("10,5 , 12 , 9"), (vec![105, 120, 90], Some("7.0".into())));
    assert_eq!(read("10,5 12 9"), (vec![105, 120, 90], Some("7.0".into())));
}

// Rule 5.1a: 113/84 x 41 = 55.15; 113/90 x 25 = 31.39; 113/70 x 13 = 20.99; 113/113 x (60 - 72) = -12.
#[test]
fn whole_numbers_in_the_documented_order() {
    for (text, expected, noted) in [
        // 84 69 110 and 90 70 95 fit as well
        ("110 69.0 84", 552, true),
        ("110, 69,0, 84", 552, true),
        ("110 69 84", 552, true),
        ("95 70 90", 314, true),
        ("110 69.0/84", 552, false),
        ("85 72 70", 210, true),
        ("60 72 113", -120, true),
        ("60 72.0 113", -120, false),
        ("72 75 113", -30, true),
        ("85 72 113", 130, true),
        // Above 80 with its decimal, and without one under headings
        ("85 81.0 113", 40, false),
        ("Score, Rating, Slope\n85 81 113", 40, false),
        // Another round settles it
        ("85 72 70\n85 72 113\n90 72.0 113", 210, false),
        ("85 72 70\n85 72 113\n90 72 113", 210, true),
        ("60 72 113\n85 71.2 131", -120, false),
    ] {
        let o = rounds(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
        assert_eq!((values(&o)[0], note(&o, "also fit in another order")), (expected, noted), "{text:?}");
    }
    refused(rounds("40 90.0 155"), "more than 20 below the Course Rating");
    refused(rounds("Score, Rating, Slope\n40 90 155"), "more than 20 below the Course Rating");
    refused(rounds("40 90 155"), "more than 20 below the Course Rating");
}

#[test]
fn errors_name_the_round() {
    for (text, message) in [
        ("85 71.2 131; 9O 70.1 125; 88 71 120", "Round 2 (\"9O 70.1 125\"): the score \"9O\" is not a number"),
        ("85 71.2 131; 90 70.1; 88 71 120", "Round 2 (\"90 70.1\"): there are 2 values"),
        ("85 71.2 131, 90 70.1, 88 71 120", "Round 2 (\"90 70.1\"): there are 2 values"),
        ("85 71.2 131; 90 70.1 125; 88 120 71.0", "Round 3 (\"88 120 71.0\"): the Course Rating \"120\" is not from 40 to 90"),
        ("85 71.2 131\n90 70.1 125; 88 71 12", "Round 3 (\"88 71 12\"): the Slope Rating"),
        ("85 71.2 131\n\n90 70.1", "Line 3: there are 2 values"),
        (",,,", "Line 1: there are no values"),
    ] {
        refused(rounds(text), message);
    }
    for text in ["85 71.2 131;;90 70.1 125", "85 71.2 131; ; 90 70.1 125;", "; 85 71.2 131; 90 70.1 125"] {
        assert_eq!(values(&rounds(text).unwrap()), [119, 180], "{text:?}");
    }
    refused(diffs("10,5 , 12 ,9"), "In \"10,5 , 12 ,9\" a comma");
    refused(diffs("10,5 , , 12 , 9"), "empty place in \"10,5 , , 12 , 9\"");
}

#[test]
fn scorecard_and_scoring_record_forms() {
    for text in [
        "85 (71.2/131)", "85 (71.2 / 131)", "85, (71.2/131)", "85/71.2/131", "85 / 71.2 / 131", "[85, 71.2, 131]", "Score 85, CR 71.2, Slope 131", "Score: 85, Rating: 71.2, Slope: 131", "Slope 131 Score 85 CR 71,2",
        "score=85;cr=71.2;slope=131", "Score 85,CR/Slope 71.2/131", "Score 85, Par 72, CR 71.2, Slope 131, PCC 0", "Adjusted Gross Score 85, Course Rating 71.2, Slope Rating 131",
        "Date,Score,Par,Rating,Slope,Differential\n2026-05-01,85,72,71.2,131,11.9", "# Date Score Rating Slope Differential\n1 2026-05-01 85 71.2 131 11.9*", "# Score Rating / Slope PCC\n1 85 71.2 / 131 0",
    ] {
        let o = rounds(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
        assert_eq!(o.rows.iter().map(|r| r.round.unwrap()).collect::<Vec<_>>(), [Round { score: 85, rating: 712, slope: 131, pcc: 0 }], "{text:?}");
    }
    for text in ["85/71.2/131; 90/70.1/125", "85/71.2/131, 90/70.1/125", "85 (71.2/131); 90 (70.1/125)", "Score 85, CR 71.2, Slope 131; Score 90, CR 70.1, Slope 125", "Score 85 CR 71.2 Slope 131, Score 90 CR 70.1 Slope 125"] {
        assert_eq!(values(&rounds(text).unwrap_or_else(|e| panic!("{text:?}: {e}"))), [119, 180], "{text:?}");
    }
    assert!(note(&rounds("Score,Par,Rating,Slope,Differential\n85,72,71.2,131,11.9").unwrap(), "Not used: the columns Par, Differential. The differentials are calculated here."));
    assert!(note(&rounds("Score 85, Par 72, CR 71.2, Slope 131").unwrap(), "Not used: Par."));
    for (text, message) in [
        // Par or PCC: 4 cells under 5 headings
        ("Score,Rating,Slope,Par,PCC\n85,71.2,131,1", "4 cells under 5 headings"),
        ("Score 85, CR 71.2", "there is no Slope Rating"),
        ("Score 85, CR 71.2, Slope 131, 1", "is not a number"),
        ("Score 85, HCP 12, CR 71.2, Slope 131", "is not a number"),
        ("85 72 71.2 131", "Leave out other values, such as a par"),
        ("5/1/2026 85 71.2 131", "\"5/1/2026\" is not a number"),
    ] {
        refused(rounds(text), message);
    }
    for text in ["11.9* 14.2 9.8*", "[11.9, 14.2, 9.8]", "* 11.9\n* 14.2\n* 9.8", "• 11.9\n• 14.2\n• 9.8", "11.9 *, 14.2, 9.8 *", "Differentials: [11.9, 14.2, 9.8]"] {
        assert_eq!(read(text), (vec![119, 142, 98], Some("7.8".into())), "{text:?}");
    }
    assert!(note(&diffs("11.9* 14.2 9.8*").unwrap(), "Not used: the asterisks"));
    refused(diffs("- 11.9\n- 14.2\n- 9.8"), "can be a bullet or a minus sign. Write 11.9 or -11.9");
    refused(diffs("11.9*2 3"), "is not a differential");
    refused(diffs("11.9A, 14.2, 9.8"), "is not a differential");
}

// Third review. Expected values: 113 / slope x (score - rating - PCC) of Rule 5.1a by hand, and the
// values in the review. 113/131 x 13.8 = 11.90; 113/125 x 19.9 = 17.99; 113/120 x 17 = 16.01;
// 113/131 x 12.8 = 11.04; the index of three rounds is the lowest minus 2.0 (Rule 5.2a).
const ORDER_NOTE: &str = "also fit in another order";

/// Every error about the order has the standard example and the way out, and no other three values
/// of this input in a new order.
#[test]
fn errors_never_suggest_another_order() {
    for text in ["71.2/131 85", "71.2 131 85", "71.2/131, 85", "(71.2/131) 85", "71.2/131 85 1", "71.2/131/85", "131 85 71.2", "85 131 71.2", "84 125 70.1", "70.1/125 84", "125 84 70.1", "72/131 85", "75/72 113", "85/72 131", "72 84 113", "72 84 71.2 131"] {
        let error = rounds(text).expect_err(text);
        let parts = ["in this order: 85 71.2 131.", "put headings on a line above, such as Date, Score, Slope, Rating."];
        assert!(parts.iter().all(|p| error.contains(p)), "{text}: {error}");
        let error = error.replace(parts[0], "").replace("71.2/131", "");
        let v: Vec<&str> = text.split(|c: char| !(c.is_ascii_digit() || c == '.')).filter(|v| !v.is_empty()).collect();
        for (a, b) in v.iter().flat_map(|a| v.iter().map(move |b| (a, b))) {
            assert!(!error.contains(&format!("{a} {b}")) && !error.contains("fit as"), "{text}: {error}");
        }
    }
    refused(rounds("71.2/131 85"), "\"71.2/131\" with a slash is always Course Rating/Slope Rating. These two go behind the score");
    // Followed as told: behind the score, or under headings
    for text in ["85 71.2/131; 90 70.1/125; 88 71/120", "Rating/Slope, Score\n71.2/131, 85\n70.1/125, 90\n71/120, 88", "Rating Slope Score\n71.2 131 85\n70.1 125 90\n71 120 88"] {
        let o = rounds(text).unwrap();
        assert_eq!((values(&o), o.shown.as_deref()), (vec![119, 180, 160], Some("9.9")), "{text:?}");
        assert!(!note(&o, ORDER_NOTE));
    }
    // The slash keeps its meaning under headings too
    refused(rounds("Score, Slope, Rating\n85 72/70"), "always Course Rating/Slope Rating");
}

// 113/85 x 41 = 54.51; 113/90 x 48 = 60.27; 113/85 x 60 = 79.76; 113/85 x 59.8 = 79.50; 113/90 x 54.9 = 68.93; 113/88 x 49 = 62.92
#[test]
fn note_for_score_and_slope_in_each_others_place() {
    for (text, expected, index, noted) in [
        ("113 72 85", vec![545], None, true),
        ("113 72 85; 120 72 90; 131 71 85", vec![545, 603, 798], Some("52.5"), true),
        ("131 71.2 85; 125 70.1 90; 120 71.0 88", vec![795, 689, 629], Some("54.0"), true),
        ("131 71.2 85", vec![795], None, true),
        ("85/72/113", vec![130], None, true),
        ("85.0 72.0 113.0", vec![130], None, true),
        // One ordinary round, a slash or headings settle it
        ("131 71.2 85; 85 71.2 131", vec![795, 119], None, false),
        ("113 72 85; 85 71.2 131", vec![545, 119], None, false),
        ("113 72/85", vec![545], None, false),
        ("Score, Rating, Slope\n113 72 85", vec![545], None, false),
        ("85 71.2 131", vec![119], None, false),
    ] {
        let o = rounds(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
        assert_eq!((values(&o), o.shown.as_deref(), note(&o, ORDER_NOTE)), (expected, index, noted), "{text:?}");
    }
}

#[test]
fn errors_name_what_is_not_a_number() {
    for text in ["85 @ 71.2/131", "85 @ 71.2 131", "@ 85 71.2 131"] {
        refused(rounds(text), "Line 1: \"@\" is not a number");
    }
}

#[test]
fn tables_with_pipes() {
    for text in [
        "| Score | Rating | Slope |\n|---|:---:|--:|\n| 85 | 71.2 | 131 |\n| 90 | 70.1 | 125 |\n| 88 | 71 | 120 |",
        "Score | Rating/Slope\n--- | ---\n85 | 71.2/131\n90 | 70.1 / 125\n88 | 71/120",
        "| 85 | 71.2 | 131 |\n| 90 | 70,1 | 125 |\n| 88 | 71 | 120 |",
        "| Date | Course | Score | Slope | Rating | PCC |\n|--|--|--|--|--|--|\n| 1 May | Old (Blue) #2 | 85 | 131 | 71.2 | |\n| 8 May | Hill | 90 | 125 | 70.1 | 0 |\n| 9 May | Hill | 88 | 120 | 71 | |",
    ] {
        let o = rounds(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
        assert_eq!((values(&o), o.shown.as_deref()), (vec![119, 180, 160], Some("9.9")), "{text:?}");
    }
    // Line numbers count the dashes; a row of dashes lower down is not skipped
    refused(rounds("| Score | Rating | Slope |\n|---|---|---|\n| 85 | 71.2 |"), "Line 3: there are 2 values");
    refused(rounds("| 85 | 71.2 | 131 |\n| 90 | 70.1 | 125 |\n|---|---|---|"), "Line 3: \"---\" is not a number");
    refused(rounds("| 85 | 71.2 | 131 |\n90 70.1 125"), "Line 2 has no |");
    refused(rounds("| Score | Holes | Slope |\n|---|---|---|\n| 85 | 18 | 131 |"), "the heading \"Holes\" is not known");
}

#[test]
fn labels_remarks_and_named_pcc() {
    for (text, noted) in [
        ("My differentials: 11.9, 14.2, 9.8", "the words \"My differentials\""),
        ("My last golf differentials:\n11.9\n14.2\n9.8", "the words"),
        ("11.9 14.2 9.8 (last three rounds)", "\"last three rounds\""),
        ("11.9 (home), 14.2 (away), 9.8", "\"home\", \"away\""),
        ("11.9, 14.2, 9.8 # from my app", "\"from my app\""),
        ("Date Differential\n2026-05-01 11.9\n2026-05-08 14.2\n2026-05-15 9.8", "Not used: Date."),
        ("Date,Score,Score Differential\n2026-05-01,85,11.9*\n2026-05-08,90,14.2\n2026-05-15,82,9.8*", "Not used: Date, Score."),
        ("| Date | Differential |\n|---|---|\n| 1 May | 11,9 |\n| 8 May | 14,2 |\n| 9 May | 9,8 |", "Not used: Date."),
    ] {
        assert_eq!(read(text), (vec![119, 142, 98], Some("7.8".into())), "{text:?}");
        assert!(note(&diffs(text).unwrap(), noted), "{text:?}");
    }
    for (text, message) in [
        ("11.9, 14.2 (nine holes), 9.8", "the remark \"nine holes\" can change"),
        ("11.9 14.2 9.8 (not counted)", "can change"),
        ("11.9 (1.2) 9.8", "is not a differential"),
        ("11.9 (home) 14.2", "is not a differential"),
        ("Nine-hole differentials: 11.9, 14.2, 9.8", "is not a differential"),
        ("Date,Differential\n2026-05-01,11.9 14.2", "Line 2: \"11.9 14.2\" in the column Differential"),
        ("Date,Differential\n2026-05-01,\n2026-05-08,9.8", "in the column Differential is not a number"),
        ("Date Differential\n1 May 11.9", "3 cells under 2 headings"),
        ("Date,Score\n2026-05-01,85", "one column Differential, and there are 0"),
    ] {
        refused(diffs(text), message);
    }
    for text in ["85 71.2 131 # home course", "85 71.2 131 (home course)", "85, 71.2/131 (home course)", "Score 85, CR 71.2, Slope 131 (home course)", "85 (71.2/131) (home course)"] {
        let o = rounds(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
        assert_eq!(values(&o), [119], "{text:?}");
        assert!(note(&o, "Not used: the remarks behind the values: \"home course\"."), "{text:?}");
    }
    assert!(note(&rounds("My rounds: 85 71.2 131").unwrap(), "the words \"My rounds\" in front"));
    // The second round is not lost in the remark of the first
    refused(rounds("85 71.2 131 # home; 90 70.1 125"), "can change");
    refused(rounds("42 71.2 131 # 9 holes"), "can change");
    for text in ["85 71.2 131 pcc 1", "85, 71.2, 131, PCC: 1", "85 71.2 131 PCC=+1", "85 71.2/131, pcc 1", "85 71,2 131 pcc 1", "85 71,2 131 1", "1. 85 71.2 131 pcc1"] {
        assert_eq!(values(&rounds(text).unwrap_or_else(|e| panic!("{text:?}: {e}"))), [110], "{text:?}");
    }
    assert_eq!(values(&rounds("85 71.2 131, pcc 1, 90 70.1 125, 88 71 120").unwrap()), [110, 180, 160]);
    for (text, message) in [("85 71.2 131 pcc", "\"pcc\" is not a number"), ("85 pcc 1 71.2 131", "\"pcc\" is not a number"), ("85 71.2 131 pcc 4", "from -1 to 3"), ("85 71.2 131 1 pcc 1", "the PCC goes behind"), ("85 71.2 pcc 1", "the PCC goes behind")] {
        refused(rounds(text), message);
    }
}

// The lowest 8 of 1, 2, 30..35 are (1+2+195)/8 = 24.75
#[test]
fn order_in_other_capitals() {
    let text = "1 2 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 5 6";
    for order in ["Newest-First", "NEWEST-FIRST", "Newest first", "newest_first"] {
        assert_eq!(calculate("", text, order).unwrap().shown.as_deref(), Some("24.8"), "{order}");
    }
    refused(calculate("", text, "newest"), "is not a choice");
}

#[test]
fn dates_in_front_of_differentials() {
    for text in ["01.05 11.9\n08.05 14.2\n15.05 9.8", "1.05 11.9\n8.05 14.2\n15.05 9.8", "11.9 05.31\n14.2 06.12\n9.8 06.13"] {
        refused(diffs(text), "look like dates");
    }
    // Two decimals everywhere are differentials.
    assert_eq!(values(&diffs("11.05 12.08\n10.02 9.11").unwrap()).len(), 4);
    refused(diffs("85 90 88"), "These look like scores");
    assert_eq!(values(&diffs("75.95").unwrap()), [760]);
}

// 113 / 131 x (85 - 71.2) = 11.9
#[test]
fn slope_and_rating_as_headings_with_spaces() {
    for text in ["Score Slope Rating\n85 131 71.2", "Slope Rating Score\n131 71.2 85", "Date Score Slope Rating\n2026-05-01 85 131 71.2", "Score Course Rating Slope Rating\n85 71.2 131"] {
        assert_eq!(values(&rounds(text).unwrap()), [119], "{text}");
    }
    assert!(rounds("Score Slope Rating\n85 131").is_err());
}
