use super::*;

fn with(data: &str, order: &str, comma: &str, decimals: Option<f64>) -> Result<Average, String> {
    weighted_average(data, Options::new(order, comma, decimals)?)
}

fn auto(data: &str) -> Average {
    with(data, "auto", "auto", None).unwrap_or_else(|e| panic!("{data:?}: {e}"))
}

fn error(data: &str) -> String {
    match with(data, "auto", "auto", None) {
        Ok(a) => panic!("{data:?} gave {}", report(&a)),
        Err(e) => e,
    }
}

fn check(data: &str, average: &str) -> Average {
    let a = auto(data);
    assert_eq!(a.text, average, "{data:?}");
    a
}

fn notes(a: &Average) -> String {
    a.notes.join("\n")
}

// ---- Known answers from published worked examples ----

/// https://www.rapidtables.com/calc/math/weighted-average-calculator.html (read 2026-12-23):
/// prints 81.5, 78.3333, $22 and "≈ 3.29".
#[test]
fn rapidtables_examples() {
    check("90 20%\n75 30%\n82 50%", "81.5");
    check("70 2\n80 3\n90 1", "78.3333");
    check("$20 100\n$26 50", "$22");
    assert_eq!(with("4.0 3\n3.0 4\n3.7 2\n2.7 3", "auto", "auto", Some(2.0)).unwrap().text, "3.29");
}

/// https://www.omnicalculator.com/math/weighted-average (read 2026-12-23):
/// prints 82.35 (simple average 81.8), 3.43, 191.92/10 = $19.19, and $11.
#[test]
fn omnicalculator_examples() {
    let a = check("75 0.25\n90 0.25\n88 0.25\n70 0.15\n86 0.10", "82.35");
    assert_eq!((a.simple_average.as_str(), a.total_weight.as_str(), a.rounded), ("81.8", "1", false));
    assert_eq!(with("4 4\n3 4\n4 3\n2.3 2", "auto", "auto", Some(2.0)).unwrap().text, "3.43");
    let a = with("$19.99 5; $13.99 3; $25.00 2", "auto", "auto", Some(2.0)).unwrap();
    assert_eq!(a.text, "$19.19");
    assert!(a.calculation.ends_with("= $191.92 ÷ 10 ≈ $19.19"), "{}", a.calculation);
    check("$5 3\n$10.00 2\n$15.00 5", "$11");
}

/// https://www.inchcalculator.com/weighted-average-calculator/ (read 2026-12-23): 48.7/14 = 3.48.
#[test]
fn inchcalculator_example() {
    let a = with("3.0 4\n4.0 3\n3.7 4\n3.3 3", "auto", "auto", Some(2.0)).unwrap();
    assert_eq!((a.text.as_str(), a.rounded), ("3.48", true));
    assert!(a.calculation.contains("= 48.7 ÷ 14 ≈ 3.48"), "{}", a.calculation);
}

/// https://en.wikipedia.org/wiki/Weighted_arithmetic_mean (read 2026-12-23): 86, with the
/// class sizes as weights and with the weights 0.4 and 0.6.
#[test]
fn wikipedia_example() {
    check("80 20\n90 30", "86");
    check("80 0.4\n90 0.6", "86");
}

/// Python 3 fractions.Fraction, run 2026-12-23: sum(Fraction(v)*Fraction(w)) / sum(Fraction(w)),
/// rounded half up in magnitude with integer arithmetic.
#[test]
fn python_fraction_reference() {
    for (data, decimals, expected) in PYTHON {
        assert_eq!(with(data, "value-first", "auto", Some(*decimals)).unwrap().text, *expected, "{data:?}");
    }
}

const PYTHON: &[(&str, f64, &str)] = &[
    ("107 7.718\n242 36.252\n460 33.643\n-44 46.401\n597 2.990\n513 33.295", 3.0, "261.376"),
    ("494 17.5\n52 36.5", 1.0, "195.2"),
    ("303.68 33.791\n-71.32 6.359\n745.17 48.876", 13.0, "519.2758960303731"),
    ("-95 2.045\n839 13.935\n635 42.338\n760 19.358\n422 6.843", 14.0, "662.35575432742934"),
    ("78 34.461\n144 37.503", 9.0, "112.394947474"),
    ("549.9 31.119\n814.6 15.436\n536.1 25.431\n562.5 11.235\n363.6 16.494\n903.0 31.646", 14.0, "641.08302083571227"),
    ("803.85118 12.9\n479.61737 44.2\n212.85675 2.6", 0.0, "538"),
    ("-45.5 47.341\n836.0 10.031\n712.4 11.096\n309.1 10.773\n735.9 43.958", 2.0, "404.35"),
    ("480.75 26.5\n462.46 48.1\n554.85 47.9\n620.41 8.1", 0.0, "510"),
    ("446.29313 33.228\n85.63317 34.016", 5.0, "263.84995"),
    ("939 48.843\n154 39.031\n437 45.408", 14.0, "538.08951696403115"),
    ("945.1 0.145\n-47.2 3.811\n641.7 21.236\n14.4 47.110", 5.0, "197.26544"),
];

// ---- Rounding and display ----

/// 1.005, 2.675 and 0.145 are below the half in binary, so f64 rounds them down.
#[test]
fn no_floating_point_noise() {
    for (value, expected) in [("1.005", "1.01"), ("2.675", "2.68"), ("0.145", "0.15"), ("-2.675", "-2.68")] {
        assert_eq!(with(&format!("{value} 1\n{value} 3"), "auto", "auto", Some(2.0)).unwrap().text, expected);
    }
    let a = auto("0.1 0.1\n0.2 0.2\n0.3 0.3");
    assert_eq!((a.total_weight.as_str(), a.simple_average.as_str()), ("0.6", "0.2"));
    assert_eq!(a.items[0].weight, "0.1");
    assert_eq!(with("0 1\n-0.001 1", "auto", "auto", Some(1.0)).unwrap().text, "0.0");
}

#[test]
fn automatic_decimals() {
    check("1 1\n2 2", "1.6667");
    check("0.01234567 1\n0.023 2", "0.01945");
    check("1e-20 1\n2e-20 2", "0.00000000000000000001667");
    check("100 1", "100");
    check("0 1\n0 2", "0");
    assert_eq!(with("85.5 1", "auto", "auto", Some(2.0)).unwrap().text, "85.50");
    assert_eq!(with("85.5 1", "auto", "auto", Some(0.0)).unwrap().text, "86");
}

#[test]
fn units() {
    let a = check("Stocks 8% 60%\nBonds 3% 40%", "6%");
    assert_eq!(a.calculation, "(8% × 60% + 3% × 40%) ÷ 100% = 6% ÷ 100% = 6%");
    let a = check("AAPL 12% $5,000\nBND -3% $3,000", "6.375%");
    assert!(a.calculation.ends_with("= $510 ÷ $8000 = 6.375%"), "{}", a.calculation);
    check("-$5 1\n$-7 1", "-$6");
    check("12€ 1\n€14 1", "€13");
}

// ---- Weights ----

#[test]
fn weights_that_do_not_add_up() {
    let a = check("Homework, 90, 30%\nExam, 80, 60%", "83.3333");
    assert!(notes(&a).contains("The weights add up to 90%, not 100%"));
    assert!(notes(&auto("90 0.3\n80 0.68")).contains("add up to 0.98, not 1."));
    assert!(notes(&auto("90 30\n80 72")).contains("add up to 102, not 100."));
    for data in ["90 3\n80 4", "90 30%\n80 70%", "90 0.3\n80 0.7", "90 30\n80 70", "80 20\n90 30"] {
        assert_eq!(auto(data).notes, Vec::<String>::new(), "{data:?}");
    }
}

#[test]
fn zero_and_negative_weights() {
    assert!(error("90 0\n80 0").contains("All weights are 0"));
    assert!(error("90 5\n80 -5").contains("add up to 0, but the total must be above 0"));
    assert!(error("90 -30").contains("add up to -30"));
    let a = check("90 0\n80 2", "80");
    assert!(notes(&a).contains("1 item has a weight of 0"));
    let a = check("Long, 8%, 130%\nShort, 2%, -30%", "9.8%");
    assert!(notes(&a).contains("1 item has a negative weight"));
    assert!(a.calculation.contains("2% × (-30%)"));
}

// ---- Formats ----

#[test]
fn one_result_from_every_format() {
    for data in [
        "Homework, 90, 30%\nExam 1, 80, 70%",
        "Homework,90,30%\nExam 1,80,70%",
        "Homework\t90\t30%\nExam 1\t80\t70%\n",
        "Homework;90;30%\nExam 1;80;70%",
        "Homework: 90 30%\r\n\r\nExam 1: 80 70 %",
        "Homework: 90, 30%; Exam 1: 80, 70%;",
        "Homework 90 30%; Exam 1 80 70%",
        "Homework - 90 30%\nExam 1 = 80 70%",
        "Name,Score,Weight\nHomework,90,30%\nExam 1,80,70%",
        "Weight (%)\tName\tNotes\tScore (out of 100)\n30%\tHomework\tlate\t90\n70%\tExam 1\t\t80",
        "Item,Score,Weight,Weighted score\nHomework,90,30%,27\nExam 1,80,70%,56",
        "\u{feff}\"Homework\",\"90\",\"30%\"\n\"Exam 1\",\"80\",\"70%\"",
        "Item Weight Grade\nHomework 30% 90\nExam 1 70% 80",
        "90, 30%, Homework\n80, 70%, Exam 1",
    ] {
        let a = check(data, "83");
        assert_eq!((a.total_weight.as_str(), a.count), ("100%", 2), "{data:?}");
        assert_eq!((a.items[0].label.as_str(), a.items[1].label.as_str()), ("Homework", "Exam 1"), "{data:?}");
        assert_eq!((a.items[0].contribution.as_str(), a.items[1].share.as_str()), ("27", "70"), "{data:?}");
    }
}

#[test]
fn labels_keep_their_text() {
    let a = auto("\"Smith, \"\"J\"\"\", 90, 30\nMüller 😀, 80, 70\n2024-01-05, 70, 10\nMath 101 60 3");
    let labels: Vec<&str> = a.items.iter().map(|i| i.label.as_str()).collect();
    assert_eq!(labels, ["Smith, \"J\"", "Müller 😀", "2024-01-05", "Math 101"]);
    assert_eq!(auto("Smith, J\t90\t30").items[0].label, "Smith, J");
    assert!(auto(&format!("{}, 90, 30", "é".repeat(500))).items[0].label.chars().count() <= 61);
}

#[test]
fn headers() {
    let a = check("Ticker,Shares,Price\nAAPL,10,\"$1,500.50\"\nMSFT,20,$300", "$700.1667");
    assert!(notes(&a).contains("\"Price\" is the value and \"Shares\" the weight"));
    assert!(notes(&a).contains("\"1,500.50\" is 1500.50"));
    check("Rate,Loan amount\n5%,1000\n7%,3000", "6.5%");
    check("Credit hours, Grade\n3, 90\n4, 80", "84.2857");
    // A portfolio "Value" is a weight, so two value words are not guessed at.
    assert!(error("Return,Value\n5%,3000").contains("does not show which column"));
    assert!(error("Name,Score,Weight\nQuiz,90").contains("the weight is empty"));
    assert!(error("Name,Score,Weight").contains("below the header row"));
    assert!(error("Homework\n90 30").contains("Line 1: \"Homework\" has no numbers"));
    assert!(with("Weight,Score\n30,90", "value-first", "auto", None).unwrap_err().contains("header row says the weight"));
}

// ---- Inputs a person could mean in two ways ----

#[test]
fn ambiguous_input_is_rejected() {
    for (data, message) in [
        // 1500 without a weight, or 1 and 500.
        ("1,500", "could be the number 1500 without a weight, or the two numbers 1 and 500"),
        ("5,100\n4,200", "could be the number 5100"),
        // Item "Exam 1" without a weight, or value 1 with weight 90.
        ("Exam 1 90\nExam 2 80", "could be the item \"Exam 1\" with 90 and no weight"),
        ("Exam 1 90 30%\nExam 2 80", "could be the item \"Exam 2\" with 80 and no weight"),
        ("Exam 1, 90", "could be a label that ends in 1"),
        // Weights first?
        ("30% 90\n70% 80", "add up to exactly 100%"),
        ("30 90\n70 80", "add up to exactly 100,"),
        ("0.3 90\n0.7 80", "add up to exactly 1,"),
        ("100 $12.50\n50 $10", "a quantity and a price"),
        // Values on the first line and weights on the second.
        ("90 80\n0.3 0.7", "the first line has the values and the second the weights"),
        ("90 80\n30% 70%", "the first line has the values and the second the weights"),
        // 4 items with separating commas, or 2 with decimal commas.
        ("90,30;80,70\n70,20;60,10", "can be read in two ways"),
        // 2.5 or 2500, next to a decimal comma.
        ("A 1,5 3\nB 2.500 4", "could be 2500"),
        // 0.9 or 90%?
        ("90% 1\n0.9 1", "do not all have the same unit"),
        ("90 30%\n80 0.7", "do not all have the same unit"),
        ("$5 1\n€5 1", "do not all have the same unit"),
        // -5 or 5, a range or a subtraction, a fraction or a date, a bullet or a minus.
        ("(5) 30", "can also mean a negative number"),
        ("80-90 30", "could be a range or a subtraction"),
        ("45/50 30", "looks like a fraction"),
        ("Exam 45 / 50 30%", "a calculation"),
        ("Exam: 45 / 50 30%", "a calculation"),
        ("90 x 3", "a calculation"),
        ("- 90 30", "starts with \"-\""),
        ("Stock –5% 30", "starts with a dash"),
        // An item called Total, or a sum that would count twice.
        ("A 90 30\nTotal 90 30", "would be counted twice"),
        ("1,00,000 30", "If \"1,00,000\" is one number, leave out the commas"),
        ("1 500 30", "has 3 numbers"),
        ("2024, 90, 30", "has 3 numbers"),
    ] {
        let e = error(data);
        assert!(e.contains(message), "{data:?}: {e}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    for (data, average, note) in [
        ("90,30\n80,70", "83", "\"90,30\" is the two numbers 90 and 30"),
        ("Fund A,5,100\nFund B,8,200", "7", "\"5,100\" is the two numbers 5 and 100"),
        ("1,500 30\n2,500 10", "1750", "\"1,500\" is 1500. If the comma is a decimal mark, set comma to decimal"),
        ("1,500\t30\n2,500\t10", "1750", "\"1,500\" is 1500"),
        ("90,5 30\n80 70", "83.15", "\"90,5\" is 90.5"),
        ("Quiz;90,5;30\nExam;80;70", "83.15", "\"90,5\" is 90.5"),
        ("1.500,50 1\n2.500 1", "2000.25", "\"2.500\" is 2500"),
        ("90,30;80,70", "83", "They were read as 2 items"),
        ("1.500 30\n2.500 10", "1.75", "The point in 1.500 was read as a decimal point"),
        ("1 500\n2 500", "1.5", "\"1 500\" was read as the two numbers 1 and 500"),
        ("1\u{a0}500 30\n2\u{202f}500 10", "1750", "was read as one number"),
        ("Exam 1 100 30\nExam 2 80 70", "86", "the number before them is part of the label"),
        ("90% 3\n80% 1", "87.5%", "If the percentages are the weights, set order to weight-first"),
    ] {
        let a = check(data, average);
        assert!(notes(&a).contains(note), "{data:?}: {}", notes(&a));
    }
    // Nothing to explain.
    for data in ["A, 3.667, 4\nB, 3.5, 4", "3.25 4\n4.0 3", "1500, 30\n2, 10", "1'500 30\n2 10"] {
        assert_eq!(auto(data).notes, Vec::<String>::new(), "{data:?}");
    }
    assert_eq!(notes(&auto("A, 3.667, 4\nB, 3.333, 4")), "The point in 3.667 was read as a decimal point. If it separates thousands, leave it out: 3667.");
}

#[test]
fn settings_decide_ambiguous_input() {
    for (data, order, comma, average) in [
        ("1,500\n2,500", "auto", "separator", "1.5"),
        ("1,500 30\n2,500 10", "auto", "decimal", "1.75"),
        ("1,500 30\n2.500 10", "auto", "decimal", "626.125"),
        ("1,500 30\n2,500 10", "auto", "thousands", "1750"),
        ("90,30;80,70\n70,20;60,10", "auto", "separator", "79.2308"),
        ("30% 90\n70% 80", "weight-first", "auto", "83"),
        ("100 $12.50\n50 $10", "weight-first", "auto", "$11.6667"),
        ("90 80\n0.3 0.7", "value-first", "auto", "89.2219"),
    ] {
        assert_eq!(with(data, order, comma, None).unwrap().text, average, "{data:?}");
    }
    // Unlike "90,5 30" in auto, this is an error if the comma may only separate.
    assert!(with("90,5 30", "auto", "separator", None).is_err());
    assert!(with("90,5 30", "auto", "thousands", None).unwrap_err().contains("does not separate groups of three"));
}

// ---- Reviewer findings and the cause behind each ----

/// Expected values: Python 3 fractions.Fraction, run 2026-12-23,
/// sum(Fraction(v)*Fraction(w)) / sum(Fraction(w)): 82, 83 and 83.
#[test]
fn several_items_on_one_line_are_never_dropped() {
    for (data, average) in [
        ("HW 90 30; Quiz 70 10\nExam 80 60", "82"),
        ("HW 90 30\nQuiz 70 10\nExam 80 60", "82"),
        ("Homework 90 30%; Midterm 75 20%; Final 82 50%", "83"),
        ("HW 90 30; Exam 80 70", "83"),
    ] {
        check(data, average);
    }
    for (data, numbers) in [
        ("HW 90 30 Quiz 70 10\nExam 80 60", 4),
        ("Homework 90 30% Midterm 75 20% Final 82 50%", 6),
        ("HW 90 30 Exam 80 70", 4),
        ("HW 90 30. Exam 80 70", 4),
        ("HW 90 30 / Exam 80 70", 4),
        ("HW 90 30 and Exam 80 70", 4),
        ("HW 90 30|Exam 80 70", 4),
        ("HW 90 30|Exam 80 70|Final 70 10", 6),
        ("HW 90 30\\nExam 80 70", 4),
        ("HW 90 30\rExam 80 70", 4),
        // The label of the last item ends in a number.
        ("HW 90 30 Exam 1 80 70", 5),
        ("HW 90/30 Exam 80 70", 4),
        ("HW 90x30 Exam 80 70", 4),
        ("HW 90pts 30% Exam 80 70", 4),
        ("HW 90,5 30 Exam 80 70", 4),
        // The first item has no weight.
        ("HW 90% Exam 80 70", 3),
        ("HW $4.50 Exam 80 70", 3),
        // The last item has no weight, or labels come last.
        ("HW 90 30 Exam 80", 3),
        ("90 30 HW 80 70 Exam", 4),
        // Other separators in the last item.
        ("HW: 90 30 Exam: 80 70", 4),
        ("HW: 90 Exam: 80 70", 3),
        ("HW: 90 30 Exam: 80, 70", 4),
        ("HW 90 30 Exam: 80 70", 4),
        ("HW 90 30 Exam, 80, 70", 4),
        ("HW 90, 30 Exam 80, 70", 4),
        ("90, 30, HW 80 70", 4),
        ("HW 90 30, Exam 80 70", 4),
    ] {
        let e = error(data);
        // In the comma readings "90,5" can count as two numbers.
        let same = e.contains(&format!("has {numbers} numbers, but an item is one value and one weight"));
        assert!(same || (data.contains("90,5") && e.contains("numbers, but an item is")), "{data:?}: {e}");
    }
}

/// A number that is clearly part of a label is allowed, and a note says so unless the
/// separators leave no doubt.
#[test]
fn numbers_in_labels() {
    for (data, label, note) in [
        ("Exam 1 90 30", "Exam 1", "the number before them is part of the label"),
        ("Chapter 3 quiz 90 30", "Chapter 3 quiz", "the number before them is part of the label"),
        ("Week 1 Quiz 2 90 30", "Week 1 Quiz 2", "the numbers before them are part of the label"),
        ("HW 90 30 Exam\t90\t30", "HW 90 30 Exam", "The numbers in it do not count"),
        ("Name,Score,Weight\nHW 90 30 Exam,90,30", "HW 90 30 Exam", "The numbers in it do not count"),
        ("2024-01-05 90 30", "2024-01-05", ""),
        ("Quiz of 1/5/2024 90 30", "Quiz of 1/5/2024", ""),
        ("The 2nd quiz 90 30", "The 2nd quiz", ""),
        ("Room 12 34: 90 30", "Room 12 34", ""),
        ("Week 2: Quiz 3: 90 30", "Week 2: Quiz 3", ""),
        ("Homework 1: 5 problems, 90, 30", "Homework 1: 5 problems", ""),
        ("Due 3/5 quiz, 90, 30", "Due 3/5 quiz", ""),
    ] {
        let a = check(data, "90");
        assert_eq!(a.items[0].label, label, "{data:?}");
        assert!(notes(&a).contains(note), "{data:?}: {}", notes(&a));
        assert!(!note.is_empty() || !notes(&a).contains("label"), "{data:?}: {}", notes(&a));
    }
}

/// 18 of 20 and 45 of 50 points are 63 of 70, which is 90% (Python fractions.Fraction:
/// (18+45)/(20+50) = 9/10). With the maximum as the weight the tool gave 37.2857.
#[test]
fn a_header_must_name_the_value_and_the_weight() {
    for data in [
        "Name, Score, Max\nQuiz, 18, 20\nExam, 45, 50",
        "Name, Score, Max score\nQuiz, 18, 20",
        "Name, Points earned, Points possible\nQuiz, 18, 20",
        "Score, Out of\n18, 20",
        "Name, Score, Max, Weight\nQuiz, 18, 20, 30%",
        "Name Score Max Weight\nQuiz 18 20 30",
        "| Name | Score | Max |\n|---|---|---|\n| Quiz | 18 | 20 |",
    ] {
        let e = error(data);
        assert!(e.contains("looks like the highest possible score"), "{data:?}: {e}");
    }
    // What that message says to do.
    check("Quiz, 90%, 20\nExam, 90%, 50", "90%");
    for (data, message) in [
        ("Name, Score, Total\nQuiz, 18, 20", "names the value (\"Score\") but not the weight"),
        ("Score, Date\n90, 3", "names the value (\"Score\") but not the weight"),
        ("Name, Weighted score, Weight\nQuiz, 27, 30%", "names the weight (\"Weight\") but not the value"),
        ("Room, Weight\n12, 30", "names the weight (\"Weight\") but not the value"),
    ] {
        let e = error(data);
        assert!(e.contains(message), "{data:?}: {e}");
    }
    check("Name, Points, Weight\nQuiz, 90, 30\nExam, 80, 70", "83");
    check("Fund, Return, Max drawdown, Weight\nA, 90, 20%, 30\nB, 80, 9%, 70", "83");
}

/// The number reader's own reason comes before a guess from the characters.
#[test]
fn a_specific_reason_is_not_replaced_by_a_guess() {
    for data in ["1e-400 1; 1 1", "1e400 1; 1 1", "1 1e-400", "-1e-31 1", "1e-400, 1", "1e400, 1", "HW, 1e-400, 3", "HW: 1e-400 3"] {
        let e = error(data);
        assert!(e.contains("has an exponent outside -30 to 30"), "{data:?}: {e}");
    }
    assert!(error("90pts, 3").contains("\"90pts\" is not a number"));
    assert!(error("$80-$90 3").contains("could be a range"));
}

#[test]
fn a_label_that_looks_like_a_grade() {
    let missing = "has only one number. Every item needs a value and a weight";
    for data in ["90", "A 90", "A, 90", "A: 90", "90, A", "Group A 90", "B+ 3", "HW, 90", "2nd exam, 90", "90 homework"] {
        let e = error(data);
        assert!(e.contains(missing), "{data:?}: {e}");
    }
    assert!(error("A 90").contains("If \"A\" is a letter grade, enter its grade points"));
    assert!(!error("Homework 90").contains("letter grade"));
    // (4 × 3 + 3 × 4) ÷ 7 = 24/7, Python fractions.Fraction.
    check("A 4.0 3; B 3.0 4", "3.4286");
}

/// Table syntax: GitHub Flavored Markdown spec, section 4.10 (outer pipes optional,
/// delimiter row of hyphens and colons). 83 and 1750 with Python fractions.Fraction.
#[test]
fn tables_with_pipes() {
    for (data, average) in [
        ("| HW | 90 | 30 |\n| Exam | 80 | 70 |", "83"),
        ("| Name | Score | Weight |\n|:---|---:|:-:|\n| HW | 90 | 30% |\n| Exam | 80 | 70% |", "83"),
        ("|Weight|Score|\n|-|-|\n|30|90|\n|70|80|", "83"),
        ("Name | Score | Weight\n--- | --- | ---\nHW | 90 | 30\nExam | 80 | 70", "83"),
        ("+----+----+\n| 90 | 30 |\n+----+----+\n| 80 | 70 |\n+----+----+", "83"),
        ("| | 90 | 30 |\n| | 80 | 70 |", "83"),
        ("| A | 1,500 | 30 |\n| B | 2,500 | 10 |", "1750"),
        ("HW | 90 | 30; Exam | 80 | 70", "83"),
    ] {
        assert_eq!(check(data, average).count, 2, "{data:?}");
    }
    for data in ["| HW | 90 | |", "A|B, 90, 30", "| - | - | - |\n| HW | 90 | 30 |", "||||", "| HW | 90 | 30 | 5 |"] {
        let e = error(data);
        assert!(e.contains("The | characters were read as borders between columns"), "{data:?}: {e}");
    }
}

/// Input at the size limit that gave each number of a hopeless line to the big integer
/// parser, once per reading. The bound is generous: a debug build needs well under 1 s.
#[test]
fn hopeless_input_is_refused_early() {
    for (data, message) in [
        ("1,".repeat(MAX_CHARS / 2), "more than 1000 columns or words"),
        ("1 ".repeat(MAX_CHARS / 2), "more than 1000 columns or words"),
        ("1|".repeat(MAX_CHARS / 2), "more than 1000 columns or words"),
        ("1,500 ".repeat(MAX_CHARS / 6), "more than 1000 columns or words"),
        ("9".repeat(MAX_CHARS), "more than 30 digits"),
    ] {
        let start = std::time::Instant::now();
        assert!(error(&data).contains(message));
        assert!(start.elapsed().as_secs() < 5, "{message}: {:?}", start.elapsed());
    }
    assert!(error(&"1,".repeat(1000)).contains("has 1000 numbers"));
}

// ---- Wrong input and limits ----

#[test]
fn errors_say_what_to_do() {
    for (data, message) in [
        ("", "There are no values and weights"),
        (" \n\t; ;\n", "no values and weights"),
        ("90", "\"90\" has only one number"),
        ("Homework, 90", "has only one number"),
        ("90, 30\n80,", "Line 2: \"80\" has only one number"),
        ("Quiz 90 30; Exam: 80", "Item 2: \"Exam: 80\" has only one number"),
        ("A 3", "\"A\" is a letter grade"),
        ("Math, B+, 3", "\"B+\" is a letter grade"),
        ("Quiz, N/A, 30", "\"N/A\" is not a number. Leave out items"),
        ("Final\t\t40%", "column 2 is empty"),
        ("90 3 credits", "leave out units"),
        ("90pts 3", "\"90pts\" is not a number"),
        ("90 80 70", "has 3 numbers"),
        ("90 30, 80 70", "has 4 numbers"),
        ("90,30,80,70", "has 4 numbers"),
        ("€ 5 3", "currency sign on its own"),
        ("[[90,30],[80,70]]", "looks like JSON"),
        ("90 (0.3)", "Write a weight without brackets"),
        ("1.234.567 3", "has more than one point"),
        ("90 1e400", "exponent outside"),
        ("90 1e99999999999999999999", "exponent outside"),
        ("$5% 3", "has more than one unit"),
        ("٩٠ ٣", "no numbers"),
        ("NaN inf", "no numbers"),
        ("héllo 😀 wörld", "no numbers"),
        ("a, b, c, d", "has 4 columns"),
    ] {
        let e = error(data);
        assert!(e.contains(message), "{data:?}: {e}");
    }
    assert!(error(&format!("{} 1", "9".repeat(31))).contains("more than 30 digits"));
    let widest = format!("{0} 1\n{0} 1", "9".repeat(30));
    check(&widest, &"9".repeat(30));
}

/// No input may panic: every string of up to 5 awkward pieces.
#[test]
fn no_panics() {
    let pieces = ["1", "-", "%", ",", ".", ";", " ", "\t", "\n", ":", "\"", "$", "é", "|", "\u{a0}", "500", "e", "(", "Weight"];
    for n in 0..pieces.len().pow(4) {
        let (mut n, mut s) = (n, String::from("1"));
        for _ in 0..4 {
            s += pieces[n % pieces.len()];
            n /= pieces.len();
        }
        for comma in ["auto", "decimal"] {
            if let Ok(a) = with(&s, "auto", comma, None) {
                report(&a);
            }
        }
    }
}

#[test]
fn size_limits() {
    let rows = |n: usize| "90 1\n80 1\n".repeat(n / 2) + if n % 2 == 1 { "85 1\n" } else { "" };
    let a = check(&rows(MAX_ITEMS), "85");
    assert_eq!((a.count, a.items.len()), (MAX_ITEMS, MAX_LISTED));
    assert!(notes(&a).contains("Only the first 100 of 10000 items are listed"));
    assert!(a.calculation.starts_with("sum of value × weight ÷ total weight = 850000 ÷ 10000 = 85"), "{}", a.calculation);
    assert!(error(&rows(MAX_ITEMS + 1)).contains("more than 10000 items"));
    assert!(error(&"é".repeat(MAX_CHARS + 1)).contains("longer than 500000 characters"));
    assert!(error(&"é".repeat(MAX_CHARS)).contains("no numbers"));
}

#[test]
fn report_text() {
    assert_eq!(
        report(&auto("Homework, 90, 30%\n80, 60%")),
        "Weighted average: 83.3333 (rounded)\nTotal weight: 90%\nSimple average, all weights equal: 85\n\n\
         Calculation: (90 × 30% + 80 × 60%) ÷ 90% = 75 ÷ 90% ≈ 83.3333\n\nItems:\n\
         Homework: value 90, weight 30% (33.33% of the total), adds 30\n\
         2: value 80, weight 60% (66.67% of the total), adds 53.3333\n\nNotes:\n\
         - The weights add up to 90%, not 100%. The average is over the weights entered: the sum was divided by 90%."
    );
}
