use super::*;

fn man<'a>(height: &'a str, neck: &'a str, waist: &'a str) -> Input<'a> {
    Input { sex: "male", height, neck, waist, ..Default::default() }
}

fn woman<'a>(height: &'a str, neck: &'a str, waist: &'a str, hip: &'a str) -> Input<'a> {
    Input { sex: "female", height, neck, waist, hip, ..Default::default() }
}

fn ok(input: Input) -> BodyFat {
    calculate(&input).unwrap_or_else(|e| panic!("{input:?}: {e}"))
}

fn error(input: Input) -> String {
    match calculate(&input) {
        Ok(r) => panic!("{input:?} gave {}", r.summary),
        Err(e) => e,
    }
}

/// Source: the printed tables in table.rs, 257 cells of whole percentages.
#[test]
fn published_navy_tables() {
    let mut cells = 0;
    for (sex, columns) in [(Sex::Male, table::MEN), (Sex::Female, table::WOMEN)] {
        for (height, first, percents) in columns {
            for (i, percent) in percents.iter().enumerate() {
                let value = first + i as f64 / 2.0;
                assert_eq!(round(Equation::Inches.percent(sex, value, height), 0), f64::from(*percent), "{sex:?} {height} {value}");
                cells += 1;
            }
        }
    }
    assert_eq!(cells, 257);
}

/// The same tables through the whole tool: height 70 in, circumference value 19 (men, 18%)
/// and 60 (women, 32%); height 66 in, 20 (men, 21%).
#[test]
fn published_navy_tables_from_text() {
    assert_eq!(round(ok(man("5 ft 10 in", "15 in", "34 in")).percent, 0), 18.0);
    assert_eq!(round(ok(woman("5'10\"", "13 in", "32 in", "41 in")).percent, 0), 32.0);
    assert_eq!(round(ok(Input { units: "imperial", ..man("66", "16", "36") }).percent, 0), 21.0);
}

/// Source: Irvine Valley College, "Physiology Labs at Home", part B4 (LibreTexts): waist
/// 31 in, neck 17 in, height 70 in is 6.1%.
#[test]
fn libretexts_worked_example() {
    let r = ok(man("70 in", "17 in", "31 in"));
    assert_eq!((r.percent, r.equation), (6.1, Equation::Inches));
}

/// Source: the JavaScript of guyru.github.io/calculators/navy-body-fat-calculator.html,
/// run with Node. It has the centimeter equations.
#[test]
fn reference_implementation_centimeters() {
    for (height, neck, waist, percent) in [("180", "38", "90", 19.8), ("178", "38", "85", 16.4), ("175", "40", "100", 26.0), ("190", "42", "120", 33.6), ("165", "36", "70", 7.1), ("170", "37", "82.5", 16.6)] {
        let r = ok(man(height, neck, waist));
        assert_eq!((r.percent, r.equation), (percent, Equation::Centimeters), "{height} {neck} {waist}");
    }
    for (height, neck, waist, hip, percent) in [("165", "32", "70", "95", 24.9), ("160", "34", "80", "100", 32.8), ("172", "33", "75", "102", 28.6), ("155", "36", "95", "115", 47.2), ("180", "31", "68", "92", 19.0), ("168", "32.5", "71", "97.5", 25.6)] {
        assert_eq!(ok(woman(height, neck, waist, hip)).percent, percent, "{height} {neck} {waist} {hip}");
    }
}

/// Source: Python 3 `math.log10` with the equations as printed on calculator.net.
/// The same body in both units: 178 cm is 70.08 in.
#[test]
fn both_equations_are_shown() {
    let r = ok(man("178 cm", "38 cm", "85 cm"));
    assert_eq!((r.percent, r.other_percent), (16.4, 16.5));
    let r = ok(woman("165 cm", "32 cm", "70 cm", "95 cm"));
    assert_eq!((r.percent, r.other_percent), (24.9, 25.1));
}

/// Coefficients of one unit with lengths of the other would be far off; mixed input is
/// converted to centimeters. 34 in is 86.36 cm: Python 3, 495 / (1.0324 - 0.19077
/// log10(48.36) + 0.15456 log10(180)) - 450 = 17.1462.
#[test]
fn mixed_units() {
    let r = ok(man("180 cm", "38 cm", "34 in"));
    assert_eq!((r.percent, r.equation), (17.1, Equation::Centimeters));
    assert!(r.notes[0].contains("converted to centimeters"));
}

/// Source: "Percent Body Fat Norms" of the American Council on Exercise.
#[test]
fn ace_chart() {
    for (sex, percents, name) in [
        (Sex::Male, vec![2.0, 5.4], "essential fat"),
        (Sex::Male, vec![5.5, 6.0, 13.0], "athletes"),
        (Sex::Male, vec![14.0, 17.4], "fitness"),
        (Sex::Male, vec![17.5, 24.4], "average"),
        (Sex::Male, vec![24.5, 60.0], "obese"),
        (Sex::Female, vec![9.4], "below essential fat"),
        (Sex::Female, vec![10.0, 13.0], "essential fat"),
        (Sex::Female, vec![14.0, 20.0], "athletes"),
        (Sex::Female, vec![21.0, 24.0], "fitness"),
        (Sex::Female, vec![25.0, 31.0], "average"),
        (Sex::Female, vec![32.0], "obese"),
    ] {
        for p in percents {
            assert_eq!(category(sex, p).0, name, "{sex:?} {p}");
        }
    }
}

#[test]
fn masses_add_up() {
    // 19.811988% of 80 kg is 15.85 kg.
    let r = ok(Input { weight: "80", ..man("180", "38", "90") });
    assert_eq!((r.weight, r.masses), (Some(Weight { value: 80.0, unit: "kg" }), Some((15.8, 64.2))));
    let r = ok(Input { weight: "180", units: "imperial", ..man("70", "15", "34") });
    let (fat, lean) = r.masses.unwrap();
    assert_eq!((r.weight.unwrap().unit, round(fat + lean, 1)), ("lb", 180.0));
}

#[test]
fn ways_to_write_a_length() {
    let expected = ok(man("71 in", "15.5 in", "34.25 in")).percent;
    for (height, neck, waist) in [
        ("5 ft 11 in", "15 1/2 in", "34 1/4 in"),
        ("5'11\"", "15½\"", "34¼ inches"),
        ("5’11”", "15 1⁄2 in.", "34.25in"),
        ("5′11″", "15½ in", "34 ¼ in"),
        ("5'11''", "15.5''", "34.25 IN"),
        ("5 feet, 11 inches", "15.50 inch", "2 ft 10 1/4 in"),
        ("5ft11", "15.5 ins", " 34.25 in "),
    ] {
        let r = ok(man(height, neck, waist));
        assert_eq!((r.percent, r.equation, r.notes.len()), (expected, Equation::Inches, 0), "{height} {neck} {waist}");
    }
    for height in ["180", "180 cm", "180cm", "1.80 m", "1.8m", "180.0 centimetres"] {
        assert_eq!(ok(man(height, "38", "90")).percent, 19.8, "{height}");
    }
    assert_eq!(ok(man("6 ft", "15 in", "34 in")).percent, ok(man("72 in", "15 in", "34 in")).percent);
}

/// What a person could mean in two ways.
#[test]
fn ambiguous_input_is_rejected() {
    for (height, neck, waist, message) in [
        // Decimal feet, or feet and inches.
        ("5.11", "15 in", "34 in", "write 5 ft 11 in, or 5 ft 1.3 in for 5.11 feet"),
        ("5.10 ft", "15 in", "34 in", "write 5 ft 10 in, or 5 ft 1.2 in for 5.1 feet"),
        ("5,9", "38", "90", "write 5 ft 9 in, or 5 ft 10.8 in"),
        ("5.75 ft", "15 in", "34 in", "5.75 feet is 5 ft 9 in"),
        ("5 11", "15 in", "34 in", "has two numbers"),
        ("1 m 80", "38", "90", "has two numbers"),
        ("180 cm / 5 ft 11 in", "38", "90", "not clear"),
        // Inches, or centimeters.
        ("70", "15", "34", "height: 70 cm is outside the possible 120 to 230 cm (47.2 to 90.6 in). If it is in inches, write 70 in."),
        ("180 cm", "15", "90", "If it is in inches, write 15 in"),
        ("180 cm", "38", "34", "If it is in inches, write 34 in"),
        ("180 cm", "38 cm", "90 in", "If it is in centimeters, write 90 cm"),
        ("1.80", "38", "90", "write 1.80 m"),
        ("6", "38", "90", "write 6 ft"),
        ("5 ft 11 in", "38 cm", "60", "waist: 60 has no unit, and units is metric, but height is in feet or inches. Write 60 cm or 60 in."),
        // A range, two measurements or a fraction.
        ("180", "38-39", "90", "could be a range or a fraction"),
        ("70 in", "15-1/2 in", "34 in", "could be a range or a fraction"),
        ("70 in", "151/2 in", "34 in", "unclear fraction"),
        ("180", "38", "90 91", "more than one number"),
        ("180", "38", "90,5,1", "not clear"),
        ("180", "38", "1,000", "outside the possible 45 to 200 cm (17.7 to 78.7 in). Check the number and its unit."),
    ] {
        let e = error(man(height, neck, waist));
        assert!(e.contains(message), "{height} | {neck} | {waist}: {e}");
    }
    let imperial = Input { units: "imperial", ..man("70 in", "38 cm", "60") };
    assert!(error(imperial).contains("waist: 60 has no unit, and units is imperial, but neck is in metric units"));
    let weight = |weight| error(Input { weight, ..man("70 in", "15 in", "34 in") });
    assert!(weight("80").contains("weight: 80 has no unit"));
    assert!(weight("12 st").contains("1 stone is 14 lb"));
    assert!(weight("12 lb 4 lb").contains("more than one number"));
    assert!(weight("80 cm").contains("Use kg or lb"));
}

#[test]
fn chosen_reading_is_noted() {
    let r = ok(man("180", "38,5", "90"));
    assert_eq!(r.notes, ["neck: 38,5 was read as 38.5, with a decimal comma."]);
    assert_eq!(r.percent, ok(man("180", "38.5", "90")).percent);
    let r = ok(Input { hip: "nonsense", ..man("180", "38", "90") });
    assert!(r.notes[0].starts_with("The hip was not used"));
}

#[test]
fn wrong_measurements() {
    for (input, message) in [
        (Input::default(), "Missing: sex"),
        (Input { sex: "x", ..man("180", "38", "90") }, "Use male or female"),
        (Input { units: "cm", ..man("180", "38", "90") }, "Use metric (cm and kg)"),
        (man("", "38", " "), "Missing: height, waist."),
        (woman("165", "32", "70", ""), "Missing: hip"),
        (man("180", "60", "50"), "The waist (50 cm) must be larger than the neck (60 cm)"),
        (man("180", "50", "50"), "must be larger"),
        (woman("165", "65", "70", "60"), "The hip (60 cm) must be larger"),
        (man("180", "45", "60"), "These measurements give -"),
        (woman("120", "24", "200", "220"), "Check the numbers, their units and the sex"),
        (man("0", "38", "90"), "outside the possible"),
        (man("-180", "38", "90"), "negative"),
        (man("180", "38", "−90 cm"), "negative"),
        (man("119.9", "38", "90"), "outside"),
        (man("230.1", "38", "90"), "outside"),
        (man("1e2", "38", "90"), "\"e\" is not a unit"),
        (man("180 mm", "38", "90"), "\"mm\" is not a unit"),
        (man("180 см", "38", "90"), "\"см\" is not a unit"),
        (man("NaN", "38", "90"), "not a unit"),
        (man("é😀", "38", "90"), "\"é\" is not a unit"),
        (man("😀180", "38", "90"), "not clear"),
        (man("cm", "38", "90"), "not clear"),
        (man("5 ft 12 in", "15 in", "34 in"), "less than 12 inches"),
    ] {
        let e = error(input);
        assert!(e.contains(message), "{input:?}: {e}");
    }
    let long = "é".repeat(100_000);
    assert!(error(man(&long, "38", "90")).contains("at most 100 characters"));
    assert!(error(man("180", &"9".repeat(100), "90")).len() < 300);
}

/// A width in inches is never a possible height in cm, so wrong units always show.
#[test]
fn heights_in_cm_and_inches_do_not_overlap() {
    assert!(HEIGHT.max / 2.54 < HEIGHT.min);
}

#[test]
fn limits_are_accepted() {
    ok(man("120", "38", "65"));
    ok(man("230", "38", "90"));
    ok(man("180", "24", "90"));
    ok(man("180", "70", "200"));
    ok(woman("165", "24", "45", "80"));
    ok(woman("165", "45", "120", "60"));
    ok(Input { weight: "30", ..man("180", "38", "90") });
    ok(Input { weight: "771 lb", ..man("180", "38", "90") });
}

#[test]
fn unusual_results_have_a_note() {
    assert!(ok(man("180", "38", "90")).notes.is_empty());
    assert!(ok(man("180", "40", "130")).notes[0].contains("outside the Navy's printed table for men"));
    assert!(ok(man("150", "36", "80")).notes[0].contains("60 to 79.5 in (152 to 202 cm)"));
    let r = ok(woman("170", "33", "55", "80"));
    assert_eq!(r.category, "below essential fat");
    assert!(r.notes.iter().any(|n| n.contains("essential fat")));
}

#[test]
fn report() {
    // Percent as in reference_implementation_centimeters.
    assert_eq!(
        ok(Input { weight: "80 kg", ..man("180 cm", "38 cm", "90 cm") }).report(),
        "Estimated body fat: 19.8% (U.S. Navy circumference method, men).\n\
         Typical error ±3.5 points: for about two of three people the real value is between 16.3% and 23.3%.\n\
         ACE chart for men: average (18 to 24%).\n\
         Of 80 kg: 15.8 kg fat and 64.2 kg lean mass.\n\
         \n\
         Read as: male, height 180 cm, neck 38 cm, waist 90 cm.\n\
         495 ÷ (1.0324 − 0.19077 × log10(90 − 38) + 0.15456 × log10(180)) − 450 = 19.8%\n\
         The published equation for inches gives 19.9%."
    );
}

/// The range on the chart follows from the percentage that is shown: 17.5% is 18%.
#[test]
fn category_matches_the_shown_percentage() {
    for tenth in 780..1000 {
        let waist = format!("{}", f64::from(tenth) / 10.0);
        let r = ok(man("180", "38", &waist));
        assert_eq!(r.category, category(Sex::Male, r.percent).0, "{waist}");
    }
}

#[test]
fn rounding_into_the_next_range_is_explained() {
    let go = |waist| calculate(&Input { sex: "male", height: "5 ft 10 in", neck: "15 in", waist, ..Default::default() }).unwrap();
    assert!(go("34 in").notes.iter().any(|n| n.contains("17.5% counts as 18%")));
    assert!(!go("36 in").notes.iter().any(|n| n.contains("counts as")));
    let lean = Input { sex: "male", height: "185", neck: "40", waist: "72", ..Default::default() };
    assert!(calculate(&lean).err().unwrap().contains("very lean"));
}
