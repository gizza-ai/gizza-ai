use super::*;

fn calc(a: &str, operation: &str, b: &str, c: &str, round_to: &str) -> Result<Outcome, String> {
    calculate(&Input { a, operation, b, c, round_to })
}

fn ok(a: &str, operation: &str, b: &str) -> Outcome {
    calc(a, operation, b, "", "1/16").unwrap_or_else(|e| panic!("{a} {operation} {b}: {e}"))
}

fn err(a: &str, operation: &str, b: &str, part: &str) {
    let e = calc(a, operation, b, "", "1/16").map(|o| o.calculation).expect_err(a);
    assert!(e.contains(part), "{a} {operation} {b}: {e}");
}

fn length(o: &Outcome) -> &Length {
    match &o.answer {
        Answer::Length(l) => l,
        other => panic!("{other:?}"),
    }
}

/// The reading of one length, in words.
fn reads(text: &str) -> String {
    ok(text, "convert", "").inputs[0].read_as.clone()
}

fn noted(text: &str, read_as: &str, note: &str) {
    let o = ok(text, "convert", "");
    assert_eq!(o.inputs[0].read_as, read_as, "{text}");
    assert!(o.notes.iter().any(|n| n.contains(note)), "{text}: {:?}", o.notes);
}

// Values from the tool's backlog entry; each can be checked by hand with 1 in = 25.4 mm.
#[test]
fn sure_values() {
    // 63 1/2 + 33 3/4 = 97 1/4 in
    let o = ok("5' 3 1/2\"", "add", "2' 9 3/4\"");
    assert_eq!(o.calculation, "5' 3 1/2\" + 2' 9 3/4\" = 8' 1 1/4\"");
    assert_eq!((length(&o).inches.as_str(), length(&o).mm.text.as_str()), ("97 1/4\"", "2470.15"));
    // 150 in ÷ 5 = 30 in
    assert_eq!(ok("12' 6\"", "divide", "5").result, "2' 6\"");
    // 124.375 × 25.4
    let o = ok("10' 4 3/8\"", "convert", "");
    assert_eq!((length(&o).mm.text.as_str(), length(&o).mm.exact), ("3159.125", true));
    // 1000 ÷ 25.4 = 39.37007874…; 39.375 − 39.37007874 = 0.00492126
    let o = ok("1000 mm", "convert", "");
    let l = length(&o);
    assert_eq!(o.calculation, "1000 mm ≈ 3' 3 3/8\"");
    assert_eq!((l.decimal_inches.text.as_str(), l.decimal_feet.text.as_str(), l.exact_inches.as_deref()), ("39.3701", "3.28084", Some("39 47/127\"")));
    assert_eq!((l.error_inches.text.as_str(), l.error_mm.text.as_str()), ("0.00492126", "0.125"));
    // 12.5 × 10.25
    let o = ok("12' 6\"", "multiply", "10' 3\"");
    assert_eq!(o.calculation, "12' 6\" × 10' 3\" = 128.125 sq ft");
}

// NIST Handbook 44, appendix C (international yard, exact since 1959): 1 ft = 0.3048 m,
// 1 yd = 0.9144 m, 1 sq ft = 0.09290304 m², 1 cu yd = 0.764554857984 m³, 1 cu ft = 1728 cu in.
#[test]
fn nist_factors() {
    assert_eq!(length(&ok("1'", "convert", "")).m.text, "0.3048");
    assert_eq!(length(&ok("1 yd", "convert", "")).m.text, "0.9144");
    assert_eq!(length(&ok("1\"", "convert", "")).cm.text, "2.54");
    let Answer::Area(a) = ok("1 ft", "multiply", "1 ft").answer else { panic!() };
    assert_eq!((a.sq_ft.text.as_str(), a.sq_in.text.as_str(), a.m2.text.as_str()), ("1", "144", "0.092903"));
    let Answer::Volume(v) = calc("1 yd", "multiply", "1 yd", "1 yd", "1/16").unwrap().answer else { panic!() };
    assert_eq!((v.cu_yd.text.as_str(), v.cu_ft.text.as_str(), v.cu_in.text.as_str(), v.m3.text.as_str()), ("1", "27", "46656", "0.764555"));
}

/// 300 cases in different notations, calculated with fractions.Fraction of Python 3. The
/// script is described in the notes of this tool.
#[test]
fn python_fractions() {
    let mut count = 0;
    for row in include_str!("python_fractions.txt").lines() {
        let f: Vec<&str> = row.split('|').collect();
        let o = calc(f[1], f[0], f[2], f[3], &format!("1/{}", f[4])).unwrap_or_else(|e| panic!("{row}: {e}"));
        let got = match &o.answer {
            Answer::Length(l) => [l.feet_inches.clone(), l.decimal_feet.text.clone(), l.mm.text.clone()],
            Answer::Area(a) => [a.sq_ft.text.clone(), a.sq_in.text.clone(), a.m2.text.clone()],
            Answer::Volume(v) => [v.cu_ft.text.clone(), v.cu_yd.text.clone(), v.m3.text.clone()],
            Answer::Number(q) => {
                let (n, rest) = q.whole.clone().unwrap();
                [q.value.text.clone(), n.text, rest.trim_start_matches("about ").to_string()]
            }
        };
        assert_eq!(got.each_ref().map(String::as_str), f[5..8], "{row}");
        count += 1;
    }
    assert!(count > 290);
}

#[test]
fn notations() {
    for text in [
        "5'3-1/2\"", "5' 3 1/2\"", "5'3 1/2\"", "5'-3 1/2\"", "5'-3-1/2\"", "5ft 3.5in", "5 ft. 3.5 in.", "5FT3.5IN", "5 feet 3 1/2 inches", "5 foot, 3 and 1/2 inch", "5' 3½\"",
        "5'3 ½″", "5′ 3½″", "5’ 3 1/2”", "5‘ 3 1/2“", "5' 3 1/2''", "5´ 3 1⁄2´´", "5 ' 3 1 / 2 \"", "+5' 3 1/2\"", "\u{feff}5'\u{a0}3\u{202f}1/2\" ", "5-ft 3-1/2-in", "5' 3,5\"",
        "5' 3.500\"", "5 ft & 3 1/2 in", "5'3\u{2013}1/2\"",
        "63 1/2\"", "63-1/2 in", "63.5\"", "127/2\"", "1612.9 mm", "161.29cm", "1.6129 m", "1 m 61 cm 2.9 mm", "1,612.9 mm", "1 yd 2 ft 3 1/2 in",
        "5-3-1/2", "5 3 1/2", "5 3½", "5-3-1/2\"", "5 3 1/2\"", "5' 3 1/2", "5 3.5",
    ] {
        let o = ok(text, "convert", "");
        assert_eq!(length(&o).exact_inches.as_deref(), Some("63 1/2\""), "{text}");
        assert_eq!(o.result, "5' 3 1/2\"", "{text}");
    }
    for (text, read_as) in [
        ("5'3-1/2\"", "5 ft 3 1/2 in"), ("5.25'", "5.25 ft = 5' 3\""), ("14\"", "14 in = 1' 2\""), ("3/4\"", "3/4 in"), ("0' 6\"", "0 ft 6 in = 6\""),
        ("5' 1/2\"", "5 ft 1/2 in = 5' 0 1/2\""), ("-5' 3\"", "minus 5 ft 3 in"), ("1/2 m", "1/2 m"), ("5 1/2'", "5 1/2 ft = 5' 6\""), ("0\"", "0 in"), ("-0'", "0 ft = 0\""),
    ] {
        assert_eq!(reads(text), read_as, "{text}");
    }
}

/// The inputs that a person could mean in two ways; the list is also in the notes.
#[test]
fn two_meanings() {
    noted("5.5'", "5.5 ft = 5' 6\"", "For 5 feet 5 inches write 5' 5\"");
    noted("5.11 ft", "5.11 ft = 5' 1 8/25\"", "For 5 feet 11 inches write 5' 11\"");
    noted("5 3 1/2", "5 ft 3 1/2 in", "5 has no mark and was read as feet");
    noted("5-3", "5 ft 3 in", "5 has no mark and was read as feet");
    noted("5 3\"", "5 ft 3 in", "5 has no mark and was read as feet");
    noted("5' - 3\"", "5 ft 3 in", "not as a minus");
    noted("3 - 1/2\"", "3 1/2 in", "not as a minus");
    noted("5' 3", "5 ft 3 in", "3 after the feet has no mark and was read as inches");
    noted("5' 1/2", "5 ft 1/2 in = 5' 0 1/2\"", "write for example 5 1/2 ft");
    noted("31/2\"", "31/2 in = 1' 3 1/2\"", "If you mean 3 1/2, write a space");
    noted("111/16\"", "111/16 in = 6 15/16\"", "If you mean 11 1/16");
    noted("1,500 mm", "1500 mm", "If you mean 1.5");
    noted("1.500 m", "1.5 m", "If you mean 1500");
    noted("1 500 mm", "1500 mm", "read as one number, 1500");
    noted("5' 14\"", "5 ft 14 in = 6' 2\"", "a foot or more");
    noted("5' 3 1/15\"", "5 ft 3 1/15 in", "1/15 is not a mark on a tape measure");
    noted("10 Mm", "10 mm", "\"Mm\" was read as mm");
    noted("-5' 3\"", "minus 5 ft 3 in", "minus counts for the whole length");
    // A number without a unit in a product or a quotient
    let o = ok("12'", "multiply", "10");
    assert_eq!(o.calculation, "12' 0\" × 10 = 120' 0\"");
    assert!(o.notes[0].contains("used as a plain number"), "{:?}", o.notes);
    let o = ok("12'", "multiply", "5 3");
    assert_eq!(o.calculation, "12' 0\" × 5' 3\" = 63 sq ft");
    assert!(o.notes[0].contains("read as feet"));
    // Nothing to doubt: no note
    for text in ["5' 3 1/2\"", "5'3-1/2\"", "3.125\"", "5.25'", "17.5 mm", "5 1/2'", "3/4\"", "16/16\"", "20/16\"", "1000 mm", "1 1/3'", "1/3 yd"] {
        assert_eq!(ok(text, "convert", "").notes, Vec::<String>::new(), "{text}");
    }
}

#[test]
fn refused() {
    for (text, part) in [
        ("", "Field a is empty"), ("5", "Write 5\" for inches, 5' for feet"), ("63 1/2", "without a unit"), ("5-3/4", "is 5 3/4, without a unit"), ("-5", "Write 5\""),
        ("5' \u{2212} 3\"", "choose the operation"), ("5' 3\" + 2'", "Put the lengths in a, b and c"), ("5' x 3'", "choose the operation"), ("5' by 3'", "choose the operation"),
        ("5' 3\", 2' 9\"", "more than one length"), ("5' 3\"; 2'", "more than one length"), ("5' 3\"\n2' 9\"", "more than one length"), ("3\" 5'", "more than one length"), ("5' 5'", "more than one length"),
        ("length\n5' 3\"", "more than one length"), ("5' 3\" (1600 mm)", "\"(\" cannot be read"), ("5' 3\" 1600 mm", "mixes feet or inches with metric"), ("63 in 5 ft 3 in", "more than one length"),
        ("about 5'", "\"about\" is not a unit"), ("5' long", "\"long\" is not a unit"), ("5 km", "\"km\" is not a unit"), ("5 tf", "\"tf\" is not a unit"), ("5' 3 1/2 i", "\"i\" is not a unit"),
        ("5 sq ft", "is an area or a volume"), ("5 ft²", "is an area or a volume"), ("5 ft2", "is an area or a volume"), ("5 m^2", "is an area or a volume"), ("5 m2", "is an area or a volume"),
        ("5' 3 5/4\"", "not less than 1"), ("3.5 1/2\"", "decimals and a fraction"), ("1/0\"", "divides by zero"), ("1/2/4\"", "could not be read"), ("1/\"", "no number below the line"), ("/2\"", "could not be read"),
        ("1.5/2\"", "needs whole numbers"), ("5.5' 3\"", "a smaller unit follows"), ("5 1/2 ft 3 in", "a smaller unit follows"), ("5' 3\"1/2", "goes before the inch mark"), ("1 m 20", "20 after m has no unit"),
        ("5 14 1/2", "not less than 12"), ("1 500\"", "not less than 12"), ("5-3-8", "it is not clear what"), ("5-6'", "it is not clear what"), ("5' 3-4\"", "it is not clear what"), ("1 50 mm", "it is not clear what"),
        ("5'--3\"", "could not be read"), ("5' 3-", "ends with a separator"), ("5' 3,", "could not be read"), ("5' 3\",", "ends with a separator"), ("'", "no number before ft"), ("-", "no length"), ("--5'", "could not be read"), ("5' 3\"\"", "no number before in"),
        ("1,50,0 mm", "could not be read"), ("1.2.3\"", "could not be read"), ("1000000001 mm", "too large"), ("1/9999999999\"", "too large"), ("0.1234567890123 m", "more than 12 decimals"),
        ("５'", "cannot be read"), ("5' 3\" 🙂", "cannot be read"), ("五'", "is not a unit"), ("1e3 mm", "\"e\" is not a unit"), ("50%", "0.5"),
    ] {
        err(text, "convert", "", part);
    }
    assert!(calc(&"5' ".repeat(50_000), "convert", "", "", "1/16").unwrap_err().len() < 200);
    assert!(calc(&"é".repeat(101), "convert", "", "", "1/16").unwrap_err().contains("longer than 100"));
    assert!(ok(&format!("5'{}3\"", " ".repeat(96)), "convert", "").notes.is_empty());
}

#[test]
fn operations_need_the_right_fields() {
    err("5'", "add", "3", "Field b is 3, without a unit. Write 3\" for inches, 3' for feet");
    err("5", "add", "3'", "Field a is 5, without a unit");
    err("5'", "subtract", "", "Field b is empty");
    err("5'", "convert", "3'", "convert takes one length");
    err("5", "multiply", "3", "without a unit");
    err("5", "divide", "3'", "Field a is 5, without a unit");
    err("5'", "divide", "0", "dividing by zero");
    err("5'", "divide", "0'", "dividing by zero");
    err("-5'", "multiply", "3'", "Field a is negative");
    err("5'", "power", "3'", "must be add, subtract");
    assert!(calc("5'", "divide", "2", "3", "1/16").unwrap_err().contains("Empty c"));
    assert!(calc("5'", "add", "", "3'", "1/16").unwrap_err().contains("second value in b"));
    assert!(calc("5'", "add", "1'", "", "1/10").unwrap_err().contains("round_to must be"));
    let o = ok("5'", "add", "");
    assert_eq!(o.calculation, "5' 0\" = 1524 mm");
    assert!(o.notes[0].contains("only converted"));
}

#[test]
fn three_values() {
    assert_eq!(calc("1' 1/2\"", "add", "2' 1/4\"", "3\"", "1/16").unwrap().calculation, "1' 0 1/2\" + 2' 0 1/4\" + 3\" = 3' 3 3/4\"");
    assert_eq!(calc("10'", "subtract", "3' 6\"", "2 1/2\"", "1/16").unwrap().result, "6' 3 1/2\"");
    // A 10 ft by 12 ft slab of 4 in: 40 cu ft = 1.48148… cu yd
    let o = calc("10'", "multiply", "12'", "4\"", "1/16").unwrap();
    let Answer::Volume(v) = &o.answer else { panic!() };
    assert_eq!((v.cu_ft.text.as_str(), v.cu_yd.text.as_str(), v.cu_yd.exact), ("40", "1.48148", false));
    // Two walls of 12' 6" by 8'
    assert_eq!(calc("12' 6\"", "multiply", "8'", "2", "1/16").unwrap().result, "200 sq ft");
    assert_eq!(calc("2", "multiply", "1/2", "3'", "1/16").unwrap().result, "3' 0\"");
}

#[test]
fn negative_zero_and_rounding() {
    let o = ok("2' 9 3/4\"", "subtract", "5' 3 1/2\"");
    assert_eq!((o.result.as_str(), length(&o).decimal_inches.value, length(&o).inches.as_str()), ("-2' 5 3/4\"", -29.75, "-29 3/4\""));
    let o = ok("5'", "subtract", "5'");
    assert_eq!((o.result.as_str(), length(&o).mm.text.as_str()), ("0\"", "0"));
    // Halves go away from zero: 1/32 is between 0 and 1/16.
    assert_eq!(ok("1/32\"", "convert", "").result, "1/16\"");
    assert_eq!(ok("-1/32\"", "convert", "").result, "-1/16\"");
    // Carries into the next foot
    assert_eq!(ok("11 63/64\"", "convert", "").result, "1' 0\"");
    let o = ok("0.5 mm", "convert", "");
    assert_eq!((o.result.as_str(), length(&o).decimal_inches.text.as_str()), ("0\"", "0.019685"));
    assert!(o.notes[0].contains("less than half of 1/16 in"));
    let o = ok("-1000 mm", "convert", "");
    assert!(o.report().contains("about 0.00492126 in (0.125 mm) longer than the exact length"), "{}", o.report());
}

#[test]
fn pieces() {
    // 150 in ÷ 16 in = 9.375: 9 pieces and 6 in
    let o = ok("12' 6\"", "divide", "16\"");
    let Answer::Number(q) = &o.answer else { panic!() };
    assert_eq!((o.calculation.as_str(), q.whole.as_ref().unwrap().1.as_str()), ("12' 6\" ÷ 1' 4\" = 9.375", "6\""));
    assert!(o.report().contains("Whole pieces = 9\nLeft over = 6\""));
    let Answer::Number(q) = ok("-12'", "divide", "16\"").answer else { panic!() };
    assert!(q.whole.is_none() && q.value.text == "-9");
}

#[test]
fn report() {
    assert_eq!(
        ok("5'3-1/2\"", "add", "2' 9 3/4\"").report(),
        "5' 3 1/2\" + 2' 9 3/4\" = 8' 1 1/4\"\n\nFeet and inches = 8' 1 1/4\"\nInches only = 97 1/4\"\nDecimal inches = 97.25 in\nDecimal feet ≈ 8.104167 ft\n\
         Metric = 2470.15 mm, 247.015 cm, 2.47015 m\nRounding: none, the length is exact in steps of 1/16 in\n\nHow the input was read:\n\
         a: 5'3-1/2\"  →  5 ft 3 1/2 in\nb: 2' 9 3/4\"  →  2 ft 9 3/4 in"
    );
}

/// A reading that had to be rounded is not shown as equal.
#[test]
fn fine_fractions() {
    let o = ok("5' 3 999999998/999999999\"", "multiply", "2");
    assert_eq!(o.inputs[0].read_as, "5 ft 3 999999998/999999999 in ≈ 5' 4\"");
    assert_eq!(o.calculation, "5 ft 3 999999998/999999999 in × 2 ≈ 10' 8\"");
    assert_eq!(ok("63.123456 in", "convert", "").inputs[0].read_as, "63.123456 in ≈ 5' 3.12346\"");
}

/// The exact inches can be used as the next input.
#[test]
fn exact_inches_can_be_entered_again() {
    for (a, op, b) in [("1000 mm", "convert", ""), ("12' 6\"", "divide", "7"), ("1/3 m", "convert", ""), ("-7 mm", "divide", "3")] {
        let first = ok(a, op, b);
        let text = length(&first).exact_inches.clone().unwrap();
        assert_eq!(length(&ok(&text, "convert", "")).exact_inches.as_ref(), Some(&text));
    }
}

#[test]
fn limits() {
    let big = "1000000000 m";
    let o = calc(big, "multiply", big, big, "1/64").unwrap();
    let Answer::Volume(v) = o.answer else { panic!() };
    assert_eq!(v.m3.text, format!("1{}", "0".repeat(27)));
    let small = "0.000000000001 mm";
    let Answer::Volume(v) = calc(small, "multiply", small, small, "1/64").unwrap().answer else { panic!() };
    assert_eq!((v.m3.value, v.m3.exact), (1e-45, true));
    assert_eq!(ok("1000000000'", "divide", "0.000000000001").result, format!("1{}' 0\"", "0".repeat(21)));
}

/// No input may cause a panic.
#[test]
fn random_text() {
    let bits = ["5", "3", " ", "-", "/", "1/2", "'", "\"", "½", "ft", "in", "mm", ",", ".", "′", "″", "é", "m", "2", "0", "\u{a0}", "and", "²", "−", "+"];
    let run = |seed: u64| {
        let mut x = 88172645463325252u64 ^ seed;
        let mut read = 0;
        for _ in 0..12_500 {
            let mut text = String::new();
            for _ in 0..1 + x % 9 {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                text.push_str(bits[(x % bits.len() as u64) as usize]);
            }
            read += usize::from(calc(&text, "convert", "", "", "1/16").is_ok());
            let _ = calc("5'", "multiply", &text, "", "1/16").map(|o| o.report());
        }
        read
    };
    let read: usize = std::thread::scope(|s| {
        let threads: Vec<_> = (1..=8).map(|seed| s.spawn(move || run(seed))).collect();
        threads.into_iter().map(|t| t.join().unwrap()).sum()
    });
    assert!(read > 1000);
}
