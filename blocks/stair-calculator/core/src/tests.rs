use super::*;

fn base() -> Input<'static> {
    Input::default()
}

fn stair(input: &Input) -> Result<Stair, String> {
    match calculate(input)? {
        Outcome::Stair(s) => Ok(s),
        Outcome::Options(o) => panic!("{input:?} gave a list: {}", o.report),
    }
}

fn ok(input: Input) -> Stair {
    stair(&input).unwrap_or_else(|e| panic!("{input:?}: {e}"))
}

fn err(input: Input) -> String {
    match stair(&input) {
        Ok(s) => panic!("{input:?} gave {}", s.report),
        Err(e) => e,
    }
}

/// The result with this text as the total rise, 15 risers of a 250 mm going.
fn rise(text: &str) -> Result<Stair, String> {
    stair(&Input { rise: text, risers: "15", going: "250 mm", units: "metric", ..base() })
}

// The values of the order for this tool: 15 risers, 14 treads, 3500 mm, 4420.4 mm, 35.75°, 610.
#[test]
fn metric_flight() {
    let s = ok(Input { rise: "2700 mm", max_riser: "180 mm", going: "250 mm", ..base() });
    assert_eq!((s.risers, s.treads, s.riser_height, s.going, s.total_run), (15, 14, 180.0, 250.0, 3500.0));
    assert_eq!((s.stringer_length, s.angle_degrees, s.comfort_mm, s.comfort), (4420.4, 35.75, 610.0, "within"));
    assert_eq!((s.steps[0].height, s.steps[13].height, s.steps[14].height, s.steps[14].distance), (180.0, 2520.0, 2700.0, 3500.0));
    assert!(s.checks[0].met && s.checks.len() == 1);
    assert_eq!(s.notes, [CODE]);
}

// The values of the order: 14 risers of 7.714 in, run 130 in, stringer 169.01 in. The
// angle is atan(7.7142857 / 10) = 37.65° and 2 × 7.7142857 + 10 = 25.4286 in = 645.9 mm.
#[test]
fn imperial_flight() {
    let s = ok(Input { rise: "108 in", max_riser: "7 3/4 in", going: "10 in", ..base() });
    assert_eq!((s.risers, s.treads, s.riser_height, s.total_run, s.stringer_length), (14, 13, 7.714, 130.0, 169.01));
    assert_eq!((s.angle_degrees, s.comfort_value, s.comfort_mm, s.comfort), (37.65, 25.429, 645.9, "above"));
    // 7 11/16 x 14 = 107 5/8: the trap of one rounded step. Step 7 is at half the rise.
    assert!(s.notes[0].contains("14 times 7 11/16 in is 107.625 in, 0.375 in short of the total rise"), "{:?}", s.notes);
    assert_eq!((s.steps[0].mark.as_str(), s.steps[1].mark.as_str(), s.steps[6].mark.as_str(), s.steps[13].mark.as_str()), ("7 11/16", "15 7/16", "54", "108"));
}

// JLC, "Better Stair Stringer Layout" (read 2027-01-02): total rise 8 ft 6 1/2 in, riser at
// most 7.75 in, 11 in run: 14 risers of 7.3214 in, 13 treads, run 143 in, 33.65°, and
// 13 x 13.2137 = 171.7781 in along the steps. 15 risers would be 6.8333 in.
#[test]
fn published_jlc() {
    let i = Input { rise: "8 feet 6 1/2 inches", max_riser: "7.75 in", going: "11 in", ..base() };
    let s = ok(i);
    assert_eq!((s.total_rise, s.risers, s.treads, s.riser_height), (102.5, 14, 13, 7.321));
    assert_eq!((s.total_run, s.angle_degrees, s.pitch_line_length), (143.0, 33.65, 171.78));
    assert_eq!(ok(Input { risers: "15", ..i }).riser_height, 6.833);
}

// ArchDaily 892647 (read 2027-01-02): 2.60 m, ideal riser 18 cm: 15 steps of 17.33 cm.
// Victor C6000 manual, page 29: 11 ft 10 in, 7 1/2 in, tread 10 in: 19 risers, 18 treads,
// run 15 ft.
#[test]
fn published_counts() {
    let s = ok(Input { rise: "2.60 m", max_riser: "18 cm", going: "29.34 cm", ..base() });
    assert_eq!((s.risers, s.riser_height), (15, 173.333));
    let s = ok(Input { rise: "11 ft 10 in", max_riser: "7 1/2 in", going: "10 in", ..base() });
    assert_eq!((s.risers, s.treads, s.total_run), (19, 18, 180.0));
}

/// Every line of `python_cases.txt` comes from a separate script that uses
/// fractions.Fraction, and mpmath with 40 digits for the root and the angle (seed 1672).
#[test]
fn python_reference() {
    let mut lines = 0;
    for line in include_str!("python_cases.txt").lines() {
        let c: Vec<&str> = line.split('|').collect();
        let s = ok(Input { rise: c[0], max_riser: c[1], going: c[2], top_step: c[3], ..base() });
        let n = |i: usize| c[i].parse::<f64>().unwrap();
        assert_eq!((s.risers as f64, s.treads as f64, s.riser_height, s.total_run), (n(4), n(5), n(6), n(7)), "{line}");
        assert_eq!((s.stringer_length, s.angle_degrees, s.comfort_mm), (n(8), n(9), n(10)), "{line}");
        let step = &s.steps[n(11) as usize - 1];
        assert_eq!((step.height, step.mark.as_str()), (n(12), c[13]), "{line}");
        lines += 1;
    }
    assert_eq!(lines, 120);
}

#[test]
fn top_step() {
    let s = ok(Input { rise: "2700 mm", max_riser: "180 mm", going: "250 mm", top_step: "level_tread", ..base() });
    assert_eq!((s.risers, s.treads, s.total_run), (15, 15, 3750.0));
    assert!(s.report.contains("Treads: 15 (the top tread is level with the upper floor)"));
    // Both lines now have the same slope: atan(2700 / 3750) = atan(180 / 250)
    assert_eq!((s.angle_degrees, s.stringer_length, s.pitch_line_length), (35.75, 4620.9, 4620.9));
}

#[test]
fn run_and_going() {
    // 3640 / 14 = 260
    let s = ok(Input { rise: "2700 mm", max_riser: "180 mm", run: "3640 mm", min_going: "250 mm", ..base() });
    assert_eq!((s.risers, s.going, s.total_run), (15, 260.0, 3640.0));
    assert!(s.checks.iter().all(|c| c.met) && s.checks.len() == 3);
    // The run gives the number: 3640 / 250 = 14.56, so 14 treads and 140 mm left.
    let s = ok(Input { rise: "2700 mm", run: "3640 mm", going: "250 mm", ..base() });
    assert_eq!((s.risers, s.treads, s.total_run), (15, 14, 3500.0));
    assert!(s.checks[0].detail.contains("140 mm left over"));
    let s = ok(Input { rise: "2700 mm", run: "3640 mm", min_going: "250 mm", ..base() });
    assert_eq!((s.risers, s.going), (15, 260.0));
    // Only a minimum going
    let s = ok(Input { rise: "2700 mm", risers: "15", min_going: "220 mm", ..base() });
    assert_eq!(s.going, 220.0);
    assert!(s.report.contains("220 mm (your minimum going)"));
}

#[test]
fn limits_that_are_not_met() {
    let s = ok(Input { rise: "2700 mm", max_riser: "180 mm", risers: "14", going: "250 mm", run: "3 m", min_going: "260 mm", ..base() });
    let text: Vec<&str> = s.checks.iter().map(|c| c.detail.as_str()).collect();
    assert!(s.checks.iter().all(|c| !c.met));
    assert_eq!(
        text,
        [
            "Maximum riser 180 mm: NOT met, the riser is 12.857 mm over it. It takes at least 15 risers.",
            "Minimum going 260 mm: NOT met, the going is 10 mm under it. With 13 treads that takes a run of 3380 mm.",
            "Available run 3000 mm: NOT met, the flight is 250 mm over it. With 13 treads a going of 230.769 mm uses the run exactly.",
        ]
    );
    // 180.00002 mm is not shown as "180 mm is over 180 mm".
    let s = ok(Input { rise: "2700.0003 mm", max_riser: "180 mm", risers: "15", going: "250 mm", ..base() });
    assert!(s.checks[0].detail.contains("the riser is just over it"), "{}", s.checks[0].detail);
}

/// A maximum that was rounded down gives one riser more; a note says so.
#[test]
fn rounded_maximum() {
    let s = ok(Input { rise: "108 in", max_riser: "7.714 in", going: "10 in", ..base() });
    assert_eq!(s.risers, 15);
    assert!(s.notes[0].starts_with("14 risers of 7.714 in would be just over your maximum riser."), "{:?}", s.notes);
    let s = ok(Input { rise: "107 5/8 in", max_riser: "7 11/16 in", going: "10 in", ..base() });
    assert_eq!((s.risers, s.riser_height), (14, 7.688));
}

#[test]
fn comfort_range() {
    for (going, value, word) in [("239.9 mm", 599.9, "below"), ("240 mm", 600.0, "within"), ("280 mm", 640.0, "within"), ("280.1 mm", 640.1, "above"), ("280.01 mm", 640.0, "within")] {
        let s = ok(Input { rise: "2700 mm", risers: "15", going, ..base() });
        assert_eq!((s.comfort_mm, s.comfort), (value, word), "{going}");
    }
}

/// Forms of the same length: 2743.2 mm is 9 ft is 108 in.
#[test]
fn accepted_forms() {
    for text in [
        "2743.2 mm", "2743.2mm", "274.32 cm", "2.7432 m", "2 m 74.32 cm", "2m 743.2mm", "2743,2 mm", "2 743.2 mm", "+2743.2 mm", "2743.2 millimetres", "9 ft", "9ft", "9'", "9′ 0″", "9 feet", "108 in", "108in.",
        "108\"", "108 inches", "108-inch", "\u{feff}9 ft\u{a0}", "9' - 0\"", "9 ft, 0 in", "9 ft and 0 in", "108''",
    ] {
        assert_eq!(rise(text).unwrap_or_else(|e| panic!("{text}: {e}")).total_rise, 2743.2, "{text}");
    }
    // 7 3/4 in = 196.85 mm
    for text in ["7 3/4 in", "7-3/4\"", "7–3/4 in", "7¾\"", "7 ¾ in", "7.75 in", "7.75\"", "7 3 / 4 in", "7 3⁄4''", "19.685 cm", "196,85 mm"] {
        let s = ok(Input { rise: "1968.5 mm", max_riser: text, going: "10 in", ..base() });
        assert_eq!(s.risers, 10, "{text}");
        assert!(s.checks[0].detail.contains("196.85 mm"), "{text}");
    }
    // 9 ft 2 1/2 in = 110.5 in
    for text in ["9' 2 1/2\"", "9'-2 1/2\"", "9'-2-1/2\"", "9'2½\"", "9 ft 2.5 in", "9ft2.5in", "9 ft. 2 1/2 in.", "9’ 2 1/2”", "9' 2 1/2"] {
        let s = ok(Input { rise: text, risers: "15", going: "10 in", ..base() });
        assert_eq!(s.total_rise, 110.5, "{text}");
        assert!(s.report.contains("Total rise: 110.5 in (9' 2 1/2\")"), "{text}");
    }
}

/// Texts that a person could mean in two ways: refused, with advice.
#[test]
fn two_meanings_refused() {
    for (text, message) in [
        ("2.7", "has no unit"),
        ("2700", "has no unit"),
        ("9 2", "could not be read"),
        ("2.700 mm", "Write 2.7 mm or 2700 mm"),
        ("2,700 m", "Write 2700 m or 2.7 m"),
        ("7,714 in", "Write 7714 in or 7.714 in"),
        ("2700,000 mm", "misplaced thousands separator"),
        ("73/4 in", "as in 7 3/4"),
        ("9' 11/2\"", "as in 7 3/4"),
        ("7-8 in", "can be a range, or feet and inches"),
        ("7 - 3/4 in", "can be a range"),
        ("9 2 1/2 in", "more than one number in front of in"),
        ("9 6 in", "more than one number in front of in"),
        ("2 m 70", "the last number, after m, has no unit"),
        ("9ft2", "the last number, after ft, has no unit"),
        ("2700 mm2", "has no unit"),
    ] {
        let e = rise(text).expect_err(text);
        assert!(e.starts_with("rise: ") && e.contains(message), "{text}: {e}");
    }
    for (text, n) in [("2.7 mm or", ""), ("2700 mm", "1,5"), ("2700 mm", "1,500"), ("2700 mm", "15 steps"), ("2700 mm", "14.5"), ("2700 mm", "1"), ("2700 mm", "201"), ("2700 mm", "-15"), ("2700 mm", "0")] {
        let e = err(Input { rise: text, risers: n, going: "250 mm", ..base() });
        assert!(n.is_empty() || e.contains("whole number from 2 to 200"), "{n}: {e}");
    }
}

/// Texts with two meanings where one is used: a note says which.
#[test]
fn two_meanings_noted() {
    for (text, mm, note) in [
        ("2,700 mm", 2700.0, "was read as 2700 mm, not as 2.7 mm"),
        ("2.700 m", 2700.0, "was read as 2.700 m, not as 2700 m"),
        ("2 700 mm", 2700.0, "was read as one number, 2700"),
        ("2700 Mm", 2700.0, "\"Mm\" was read as mm"),
        ("2.7 M", 2700.0, "\"M\" was read as m"),
        ("9.5 ft", 2895.6, "For 9 feet 5 inches write 9' 5\""),
        ("9.10 ft", 2773.68, "For 9 feet 10 inches"),
        ("9' 6", 2895.6, "was read as inches"),
        ("9 ft 6", 2895.6, "was read as inches"),
    ] {
        let s = rise(text).unwrap();
        assert_eq!(s.total_rise, mm, "{text}");
        assert!(s.notes[0].contains(note), "{text}: {:?}", s.notes);
    }
}

#[test]
fn refused() {
    let long = "9".repeat(70_000);
    for (text, message) in [
        ("", "rise is empty"),
        ("   ", "rise is empty"),
        ("-2700 mm", "negative"),
        ("−2700 mm", "negative"),
        ("0 mm", "more than 0"),
        ("2.7 mm", "not between 20 mm and 200 m"),
        ("2700 m", "not between 20 mm and 200 m"),
        ("2700 mm 180 mm", "more than one length"),
        ("2700 mm, 180 mm", "more than one length"),
        ("2.7 m (2700 mm)", "one length"),
        ("2700 mm\n180 mm", "more than one value"),
        ("2700 mm;180 mm", "more than one value"),
        ("rise 2700 mm", "not a unit"),
        ("about 2700 mm", "not a unit"),
        ("2700 mm high", "not a unit"),
        ("2700 µm", "not a unit"),
        ("2700 мм", "not a unit"),
        ("3 yd", "not a unit"),
        ("1e3 mm", "not a unit"),
        ("2 × 1350 mm", "one length"),
        ("9 ft 200 mm", "mixed"),
        ("2'700 mm", "mixed"),
        ("2.5 m 20 cm", "Use one of the two"),
        ("9 ft 14 in", "1 ft or more"),
        ("8' 11 2/2\"", "not less than 1"),
        ("9 in 2 ft", "smaller unit comes first"),
        ("1/0 in", "fraction"),
        ("2700.1234567 mm", "more than 6 decimals"),
        ("2..7 m", "could not be read"),
        ("mm", "no number"),
        ("9' -", "could not be read"),
        ("9'-'", "no number"),
        ("💥", "cannot be used"),
        (long.as_str(), "longer than 60"),
    ] {
        let e = rise(text).expect_err(text);
        assert!(e.contains(message) && e.len() < 400, "{text:.40}: {e}");
    }
}

#[test]
fn missing_or_impossible() {
    let i = Input { rise: "2700 mm", ..base() };
    assert!(err(Input { going: "250 mm", ..i }).contains("Add max_riser"));
    assert!(err(Input { run: "3500 mm", ..i }).contains("Add max_riser"));
    assert!(err(Input { risers: "15", ..i }).contains("Add going"));
    assert!(err(Input { max_riser: "180 cm", going: "250 mm", ..i }).contains("not between 10 mm and 1000 mm"));
    assert!(err(Input { max_riser: "10 mm", going: "250 mm", ..i }).contains("270 risers"));
    assert!(err(Input { run: "200 mm", going: "250 mm", ..i }).contains("less than one tread"));
    assert!(err(Input { rise: "150 mm", max_riser: "180 mm", going: "250 mm", ..base() }).contains("single step"));
    assert!(err(Input { risers: "2", going: "250 mm", ..i }).contains("a riser of 1350 mm"));
    assert!(err(Input { risers: "15", run: "100 mm", ..i }).contains("a going of 7.143 mm"));
    assert!(err(Input { risers: "15", going: "250 mm", top_step: "top", ..i }).contains("upper_floor or level_tread"));
    assert!(err(Input { risers: "15", going: "250 mm", units: "ft", ..i }).contains("auto or metric or imperial"));
}

// 2700 / 200 = 13.5 and 2700 / 150 = 18. ArchDaily's 2.60 m example has 15 risers of 17.33 cm.
#[test]
fn only_the_rise() {
    let list = |rise| match calculate(&Input { rise, ..base() }) {
        Ok(Outcome::Options(o)) => o,
        other => panic!("{other:?}"),
    };
    let o = list("2700 mm");
    assert_eq!(o.choices.iter().map(|c| c.risers).collect::<Vec<_>>(), [14, 15, 16, 17, 18]);
    assert_eq!(o.choices[1], Choice { risers: 15, riser_height: 180.0, going_from: 240.0, going_to: 280.0 });
    assert!(o.report.contains("\n    15           180         240      280\n"), "{}", o.report);
    assert!(list("2.60 m").choices.iter().any(|c| c.risers == 15 && c.riser_height == 173.333));
    assert_eq!(list("9'").unit, "in");
    assert!(list("2,700 mm").notes[0].contains("was read as 2700 mm"));
    for rise in ["100 mm", "230 mm", "200 m"] {
        assert!(err(Input { rise, ..base() }).contains("Add max_riser"), "{rise}");
    }
}

#[test]
fn units() {
    let i = Input { rise: "9 ft", max_riser: "180 mm", going: "250 mm", ..base() };
    assert_eq!(ok(i).unit, "in");
    let s = ok(Input { units: "metric", ..i });
    // 2743.2 / 180 = 15.24, so 16 risers of 171.45
    assert_eq!((s.unit, s.risers, s.riser_height), ("mm", 16, 171.45));
}

/// The numbers in the text are the numbers in the fields, and the last step ends at the floor.
#[test]
fn text_and_fields_agree() {
    for (rise, max, going) in [("2601 mm", "175 mm", "251.3 mm"), ("8 ft 11 13/16 in", "7.5 in", "10 1/4 in"), ("30 mm", "15 mm", "10 mm"), ("200 m", "1 m", "1 m")] {
        for top_step in TOP_STEPS {
            let s = ok(Input { rise, max_riser: max, going, top_step, ..base() });
            for part in [
                format!("{} risers of {} {} and {} tread", s.risers, s.riser_height, s.unit, s.treads),
                format!("Total run: {} {}", s.total_run, s.unit),
                format!("Stringer length: {} {}", s.stringer_length, s.unit),
                format!("Angle: {}°", s.angle_degrees),
            ] {
                assert!(s.report.contains(&part), "{part}\n{}", s.report);
            }
            let last = s.steps.last().unwrap();
            assert_eq!((last.step, last.height, s.steps[0].distance), (s.risers, s.total_rise, 0.0));
        }
    }
}

/// No input makes it panic, and every error says something.
#[test]
fn random_texts() {
    let pieces = ["9", "2.5", "1,500", "3/4", "½", "'", "\"", "ft", "in", "mm", "m", " ", "-", "−", ",", ".", "/", "and", "é", "💥", "0", "\u{200b}", "''", "⁄", "&"];
    let mut seed = 7u64;
    for _ in 0..50_000 {
        let mut text = String::new();
        for _ in 0..(seed % 7 + 1) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            text += pieces[(seed >> 33) as usize % pieces.len()];
        }
        if let Err(e) = rise(&text) {
            assert!(!e.is_empty());
        }
    }
}
