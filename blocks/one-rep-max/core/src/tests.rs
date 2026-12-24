//! Expected values come from published examples and tables, or from a Python 3 `decimal`
//! script with the equations of Mayhew et al. 2008 (table 2), as named at each test.
use super::*;

fn calc(weight: &str, reps: &str, formula: &str) -> OneRepMax {
    calculate(&Input { weight, reps, formula, ..Input::default() }).unwrap_or_else(|e| panic!("{weight} × {reps}: {e}"))
}

fn error(weight: &str, reps: &str) -> String {
    calculate(&Input { weight, reps, ..Input::default() }).expect_err(&format!("{weight} × {reps}"))
}

fn with_percentages(percentages: &str) -> Result<OneRepMax, String> {
    calculate(&Input { weight: "100 kg", reps: "5", percentages, ..Input::default() })
}

fn with_round_to(weight: &str, round_to: &str) -> Result<OneRepMax, String> {
    calculate(&Input { weight, reps: "5", formula: "brzycki", round_to, ..Input::default() })
}

/// Wikipedia, "One-repetition maximum": 100 lb for 10 reps is 133 lb with both formulas,
/// for 6 reps it is about 120 (Epley) and 116 (Brzycki).
#[test]
fn wikipedia_example() {
    for (reps, formula, expected) in [("10", "epley", 133.0), ("10", "brzycki", 133.0), ("6", "epley", 120.0), ("6", "brzycki", 116.0)] {
        assert_eq!(calc("100 lb", reps, formula).one_rep_max.round(), expected, "{formula} {reps}");
    }
}

/// ajdesigner.com/one-rep-max, worked example: 100 kg × 5 and × 10.
#[test]
fn ajdesigner_worked_example() {
    for (reps, formula, expected) in [
        ("5", "brzycki", 112.5),
        ("5", "epley", 116.7),
        ("5", "lombardi", 117.5),
        ("5", "oconner", 112.5),
        ("10", "epley", 133.3),
        ("10", "lombardi", 125.9),
        ("10", "oconner", 125.0),
    ] {
        assert_eq!(calc("100 kg", reps, formula).one_rep_max, expected, "{formula} {reps}");
    }
}

/// ajdesigner.com/one-rep-max, "Training Percentages of 1RM" for 112.5 kg.
#[test]
fn ajdesigner_percentage_table() {
    let expected = [(100.0, 112.5), (95.0, 106.9), (90.0, 101.3), (85.0, 95.6), (80.0, 90.0), (75.0, 84.4), (70.0, 78.8), (65.0, 73.1), (60.0, 67.5), (55.0, 61.9), (50.0, 56.3)];
    let table: Vec<_> = calc("100 kg", "5", "brzycki").percentages.iter().map(|r| (r.percent, r.weight)).collect();
    assert_eq!(table, expected);
}

/// gigacalculator.com, "Reps versus percentage of 1RM" with the Epley method, 1 to 12
/// reps.
#[test]
fn gigacalculator_epley_rep_table() {
    let expected = [100.0, 94.0, 91.0, 88.0, 86.0, 84.0, 81.0, 79.0, 77.0, 75.0, 73.0, 72.0];
    let r = calc("100 kg", "1", "epley");
    for (row, percent) in r.rep_maxes.iter().zip(expected) {
        // It rounds 83.3 to 84 and 71.4 to 72, so allow for a value rounded up.
        assert!(row.percent <= percent + 0.5 && row.percent > percent - 1.0, "{row:?} {percent}");
    }
    assert_eq!(r.rep_maxes.len(), 12);
    // Its rows of 13, 15, 20, 25 and 30 reps, the other way round.
    for (percent, reps) in [(70.0, 13), (60.0, 20), (50.0, 30), (75.0, 10)] {
        assert_eq!(Formula::Epley.reps_at(percent), Some(reps), "{percent}");
    }
}

/// Python 3 `decimal`, equations of Mayhew et al. 2008, table 2, in the order of
/// Formula::ALL.
#[test]
fn reference_values() {
    for (weight, reps, expected) in [
        ("100", 2, [106.7, 102.9, 107.2, 111.4, 105.0, 105.1, 104.2]),
        ("100", 3, [110.0, 105.9, 111.6, 114.0, 107.5, 109.0, 107.2]),
        ("100", 5, [116.7, 112.5, 117.5, 119.0, 112.5, 116.6, 113.7]),
        ("100", 8, [126.7, 124.1, 123.1, 126.3, 120.0, 127.7, 125.1]),
        ("100", 10, [133.3, 133.3, 125.9, 130.9, 125.0, 134.7, 134.1]),
        ("225", 5, [262.5, 253.1, 264.3, 267.8, 253.1, 262.3, 255.8]),
        ("225", 8, [285.0, 279.3, 277.0, 284.1, 270.0, 287.3, 281.5]),
        ("315", 3, [346.5, 333.5, 351.6, 359.1, 338.6, 343.3, 337.7]),
        ("142.5", 6, [171.0, 165.5, 170.5, 173.1, 163.9, 171.5, 167.1]),
        ("60", 12, [84.0, 86.4, 76.9, 81.2, 78.0, 84.9, 86.6]),
        ("100", 20, [166.7, 211.8, 134.9, 151.2, 150.0, 164.5, 208.9]),
        ("100", 30, [200.0, 514.3, 140.5, 166.0, 175.0, 183.6, 472.5]),
    ] {
        let r = calc(weight, &reps.to_string(), "");
        assert_eq!(r.estimates.iter().map(|e| e.1).collect::<Vec<_>>(), expected, "{weight} × {reps}");
        for (key, value) in Formula::KEYS.iter().zip(expected) {
            assert_eq!(calc(weight, &reps.to_string(), key).one_rep_max, value, "{key}");
        }
    }
}

/// The same script: 100 ÷ factor for 2 to 12 reps.
#[test]
fn reference_rep_max_percentages() {
    for (key, expected) in [
        ("brzycki", [97.2, 94.4, 91.7, 88.9, 86.1, 83.3, 80.6, 77.8, 75.0, 72.2, 69.4]),
        ("lombardi", [93.3, 89.6, 87.1, 85.1, 83.6, 82.3, 81.2, 80.3, 79.4, 78.7, 78.0]),
        ("mayhew", [89.7, 87.7, 85.8, 84.0, 82.3, 80.7, 79.2, 77.7, 76.4, 75.1, 73.9]),
        ("oconner", [95.2, 93.0, 90.9, 88.9, 87.0, 85.1, 83.3, 81.6, 80.0, 78.4, 76.9]),
        ("wathen", [95.1, 91.8, 88.7, 85.8, 83.1, 80.6, 78.3, 76.2, 74.2, 72.4, 70.7]),
        ("lander", [96.0, 93.3, 90.6, 87.9, 85.3, 82.6, 79.9, 77.3, 74.6, 71.9, 69.2]),
    ] {
        let r = calc("100", "1", key);
        assert_eq!(r.rep_maxes.iter().skip(1).map(|r| r.percent).collect::<Vec<_>>(), expected, "{key}");
        // A load at these percentages is good for that many reps again.
        for (n, percent) in (2..).zip(expected) {
            assert_eq!(Formula::ALL.iter().find(|f| f.key() == key).unwrap().reps_at(percent), Some(n), "{key} {percent}");
        }
    }
}

/// International pound of 1959: 0.45359237 kg. 262.5 lb × 0.45359237 = 119.068 kg and
/// 116.6667 kg ÷ 0.45359237 = 257.206 lb (Python 3 `decimal`).
#[test]
fn other_unit() {
    assert_eq!(calc("225 lb", "5", "epley").converted, Some((119.1, Unit::Kg)));
    assert_eq!(calc("100 kg", "5", "epley").converted, Some((257.2, Unit::Lb)));
    assert_eq!(calc("100", "5", "epley").converted, None);
}

#[test]
fn single_is_the_max() {
    for key in Formula::KEYS {
        let r = calc("140 kg", "1", key);
        assert_eq!(r.one_rep_max, 140.0, "{key}");
        assert_eq!(r.summary, "One-rep max: 140 kg (308.6 lb), as lifted.");
        assert!(!r.report().contains("Formula "), "{key}");
    }
}

#[test]
fn rounding_to_plates() {
    // Of 112.5 kg, by hand: 95% is 106.875, 90% is 101.25 (halfway, up), 85% is 95.625.
    let r = with_round_to("100 kg", "2.5").unwrap();
    assert_eq!(r.percentages.iter().take(4).map(|r| r.rounded.unwrap()).collect::<Vec<_>>(), [112.5, 107.5, 102.5, 95.0]);
    assert!(r.report().contains("% of max      kg  to 2.5   ~reps\n    100%   112.5   112.5       1\n     95%   106.9   107.5       3\n"), "{}", r.report());
    // No noise from a step that is not a binary fraction.
    let r = with_round_to("100 kg", "0.1").unwrap();
    assert!(r.percentages.iter().all(|r| r.rounded == Some(r.weight)), "{r:?}");
    for none in ["", "0", " "] {
        assert!(with_round_to("100 kg", none).unwrap().percentages[0].rounded.is_none());
    }
    for (step, message) in [("0.05", "outside the range"), ("50.1", "outside the range"), ("-5", "not a number"), ("5 lb", "without the unit"), ("2,5", "not a number"), ("nan", "not a number"), ("1e1", "not a number")] {
        let e = with_round_to("100 kg", step).unwrap_err();
        assert!(e.contains(message), "{step}: {e}");
    }
    assert!(with_round_to("50 kg", "50").is_ok());
    assert!(with_round_to("49 kg", "50").unwrap_err().contains("more than the weight"));
}

#[test]
fn report() {
    let r = calc("100 kg", "5", "");
    let text = r.report();
    let start = "Estimated one-rep max: 116.7 kg (257.2 lb), from 100 kg for 5 reps with the Epley formula.\n\n100 kg × (1 + 5 ÷ 30) = 116.7 kg\n\n% of max      kg   ~reps\n    100%   116.7       1\n     95%   110.8       2\n";
    assert!(text.starts_with(start), "{text}");
    assert!(text.contains("\n\nMax for       kg   % max\n  1 rep    116.7  100.0%\n  2 reps   109.4   93.8%\n"), "{text}");
    assert!(text.ends_with("\n\nFormula       kg\nEpley      116.7\nBrzycki    112.5\nLombardi   117.5\nMayhew     119.0\nO'Conner   112.5\nWathen     116.6\nLander     113.7"), "{text}");
    assert!(r.notes.is_empty());
    // Light weights have two decimals.
    assert!(calc("2.5 kg", "10", "").report().contains("     95%    3.17 "));
}

#[test]
fn many_reps() {
    assert!(calc("100 kg", "10", "").notes.is_empty());
    let r = calc("100 kg", "11", "");
    assert!(r.notes[0].contains("unreliable"), "{r:?}");
    // The curves of Lombardi, Mayhew and Wathen flatten, so they allow no number of reps here.
    for key in ["lombardi", "mayhew", "wathen"] {
        assert_eq!(calc("100 kg", "5", key).percentages.last().unwrap().reps, None, "{key}");
    }
    assert!(calc("100 kg", "5", "mayhew").report().contains("     50%    59.5     >30\n"));
}

/// Input with two readings that is refused, with a message that says what to write.
#[test]
fn ambiguous_input_is_rejected() {
    for (weight, message) in [
        ("1,500 lb", "could be 1500 or 1.500. Write 1500"),
        ("1.500 kg", "could be 1500 or 1.500. Write 1500, or 1.5000"),
        ("102,058", "could be 102058 or 102.058"),
        ("1 500 lb", "more than one number"),
        ("100 kg x 5", "weight and its reps"),
        ("2 × 30 kg", "number of dumbbells"),
        ("225 lb for 5", "weight and its reps"),
        ("+20 kg", "body weight"),
        ("BW + 20 kg", "body weight"),
        ("60 kg + 20 kg", "sum"),
        ("100-105 kg", "range"),
        ("100k", "kilograms or thousands"),
        ("16 st", "stone"),
        ("2 plates", "total weight with the bar"),
        ("225 lb (102 kg)", "more than one number"),
    ] {
        let e = error(weight, "5");
        assert!(e.starts_with("weight: ") && e.contains(message), "{weight}: {e}");
    }
    for (reps, message) in [("3x5", "sets × reps or reps × sets"), ("8-10", "not a range"), ("5+", "target"), ("5.5", "whole number"), ("5,5", "whole number"), ("5, 5, 5", "more than one number")] {
        let e = error("100 kg", reps);
        assert!(e.starts_with("reps: ") && e.contains(message), "{reps}: {e}");
    }
    for (percentages, message) in [
        ("0.65, 0.75", "0.65 could be 65% or 0.65%"),
        ("1", "1 could be 100% or 1%"),
        ("62,5", "write 62.5 and not 62,5"),
        ("50-100", "range"),
    ] {
        let e = with_percentages(percentages).unwrap_err();
        assert!(e.contains(message), "{percentages}: {e}");
    }
}

/// Input with two readings that is read the usual way, with a note.
#[test]
fn chosen_reading_is_noted() {
    let r = calc("102,5 kg", "5", "brzycki");
    assert_eq!((r.one_rep_max, r.notes[0].as_str()), (115.3, "102,5 was read as 102.5, with a decimal comma."));
    let r = calc("100", "5", "");
    assert!(r.notes[0].contains("no unit") && !r.summary.contains("kg") && r.report().contains("% of max  weight"), "{r:?}");
    let r = with_percentages("82,50").unwrap();
    assert_eq!(r.notes, ["82,50 was read as two percentages, 82% and 50%. For a decimal write 82.50."]);
    // These have one reading.
    for (weight, value) in [("1,500.5 lb", 1500.5), ("0,500 kg", 0.5), ("0.500 kg", 0.5), ("1.5000 kg", 1.5), ("102.058 kg", 102.058)] {
        assert_eq!(parse::weight(weight, false, &mut Vec::new()).unwrap().0, value, "{weight}");
    }
    let number = Input { weight: "1.125", weight_is_number: true, reps: "1", ..Input::default() };
    assert_eq!(calculate(&number).unwrap().one_rep_max, 1.13);
}

#[test]
fn units_and_spellings() {
    for (text, unit) in [
        ("225lb", Unit::Lb), ("225 LBS", Unit::Lb), ("225 lbs.", Unit::Lb), ("225#", Unit::Lb), ("225 pounds", Unit::Lb), ("225\u{a0}lb", Unit::Lb),
        ("225 Kg", Unit::Kg), ("225kgs", Unit::Kg), ("225 kilos", Unit::Kg), ("225 kilograms", Unit::Kg),
    ] {
        let r = calc(text, "5 reps", "Epley");
        assert_eq!((r.one_rep_max, r.unit), (262.5, Some(unit)), "{text}");
    }
}

#[test]
fn percentage_lists() {
    for text in ["65, 75, 85", "65 75 85", "65%/75%/85%", "65;75;85", "65 %, 75 %, 85 %", "65,75,85"] {
        let r = with_percentages(text).unwrap();
        assert_eq!(r.percentages.iter().map(|r| r.percent).collect::<Vec<_>>(), [65.0, 75.0, 85.0], "{text}");
        assert!(r.notes.is_empty(), "{text}");
    }
    let r = with_percentages("105, 100, 62.5, 10").unwrap();
    assert_eq!(r.percentages.iter().map(|r| r.reps).collect::<Vec<_>>(), [None, Some(1), Some(18), None]);
    assert!(r.report().contains("    105%   122.5       -\n") && r.report().contains("     10%    11.7     >30\n"), "{}", r.report());
    assert!(with_percentages(&["50"; MAX_PERCENTAGES].join(",")).is_ok());
    for (text, message) in [("9.9", "outside the range"), ("150.1", "outside the range"), ("0", "outside the range"), ("-50", "not a percentage"), ("heavy", "not a percentage"), (",", "enter a list")] {
        let e = with_percentages(text).unwrap_err();
        assert!(e.contains(message), "{text}: {e}");
    }
    assert!(with_percentages(&["50"; MAX_PERCENTAGES + 1].join(",")).unwrap_err().contains("21 are too many"));
}

#[test]
fn limits() {
    for ok in ["0.5 kg", "5000 lb"] {
        calc(ok, "30", "brzycki");
    }
    for bad in ["0 kg", "0.4 kg", "5000.1 kg", "99999999999999999999 kg"] {
        assert!(error(bad, "5").contains("outside the range of 0.5 to 5000"), "{bad}");
    }
    assert!(error("-20 kg", "5").contains("minus the assistance"));
    for (reps, message) in [("0", "0 reps"), ("31", "too many"), ("-5", "negative"), ("", "reps is missing"), ("five", "not a whole number"), ("99999999999", "too many")] {
        assert!(error("100 kg", reps).contains(message), "{reps}: {}", error("100 kg", reps));
    }
    let bad = calculate(&Input { weight: "100", reps: "5", formula: "wendler", ..Input::default() }).unwrap_err();
    assert!(bad.contains("epley, brzycki"), "{bad}");
}

#[test]
fn hostile_text() {
    let long = "9".repeat(200_000);
    for text in ["", " ", "é😀", "é5 kg", "5é", "１００ kg", "kg", ".", ",", ".5", "5..5", "5,,5", ",500", "NaN", "inf", "1e2", "100 e\u{301}", "\u{202e}100", "−5", "5\u{0}", &long] {
        for field in 0..5 {
            let mut input = Input { weight: "100 kg", reps: "5", ..Input::default() };
            *[&mut input.weight, &mut input.reps, &mut input.formula, &mut input.round_to, &mut input.percentages][field] = text;
            if let Err(e) = calculate(&input) {
                assert!(e.chars().count() < 300, "{e}");
            }
        }
    }
    assert!(error(&long, "5").contains("at most 200"));
    assert!(error("é😀", "5").contains("not a weight"));
}
