use crate::*;

fn run(weight: &str, height: &str, body_fat: &str, sex: &str) -> Result<Outcome, String> {
    calculate(&Input { weight, height, body_fat, sex })
}

fn ffmi(weight: &str, height: &str, body_fat: &str) -> Ffmi {
    match run(weight, height, body_fat, "").unwrap().basis {
        Basis::BodyFat(f) => f,
        other => panic!("{other:?}"),
    }
}

fn estimates(weight: &str, height: &str, sex: &str) -> Vec<Option<f64>> {
    match run(weight, height, "", sex).unwrap().basis {
        Basis::Estimates(all) => all.into_iter().map(|e| e.lean_kg.ok()).collect(),
        other => panic!("{other:?}"),
    }
}

/// Source: the JavaScript of triagemethod.com/ffmi-calculator (read 2027-01-02), which uses
/// the factor 6.3, run with Node: lean mass, fat mass, FFMI and normalized FFMI.
#[test]
fn ffmi_as_triagemethod() {
    for (w, h, bf, expected) in [
        ("80 kg", "180 cm", "15%", [68.0, 12.0, 20.9877, 20.9877]),
        ("90 kg", "190 cm", "12%", [79.2, 10.8, 21.9391, 21.3091]),
        ("75 kg", "1.80 m", "22", [58.5, 16.5, 18.0556, 18.0556]),
        ("60 kg", "165 cm", "25 %", [45.0, 15.0, 16.5289, 17.4739]),
        ("55 kg", "157.5 cm", "31.5%", [37.675, 17.325, 15.1877, 16.6052]),
        ("176 lb", "5 ft 11 in", "15%", [67.8574, 11.9748, 20.8648, 20.8433]),
        ("200 lb", "6'2\"", "10%", [81.6466, 9.0718, 23.1104, 22.6089]),
        ("135 lb", "64.5 in", "24%", [46.5386, 14.6964, 17.3391, 18.3578]),
    ] {
        let f = ffmi(w, h, bf);
        for (got, want) in [f.lean_kg, f.fat_kg, f.ffmi, f.normalized].into_iter().zip(expected) {
            assert!((got - want).abs() < 6e-5, "{w} {h} {bf}: {got} and not {want}");
        }
    }
}

/// Source: worked example on omnicalculator.com/health/ffmi: 180 cm, 75 kg, 22% gives
/// 58.5 kg fat-free mass, 16.5 kg fat and FFMI 18.1.
#[test]
fn ffmi_as_omni() {
    let f = ffmi("75 kg", "180 cm", "22%");
    assert_eq!(format!("{:.1} {:.1} {:.1}", f.lean_kg, f.fat_kg, f.ffmi), "58.5 16.5 18.1");
}

/// Source: calculator.net/lean-body-mass-calculator.html, queried on 2027-01-02, one decimal.
#[test]
fn estimates_as_calculator_net() {
    for (w, h, sex, expected) in [
        ("60 kg", "180 cm", "male", "53.3 51.8 51.2"),
        ("80 kg", "180 cm", "male", "61.4 62.7 57.8"),
        ("90 kg", "190 cm", "male", "68.2 70.3 64.5"),
        ("130 kg", "180 cm", "male", "81.8 76.2 74.2"),
        ("68.5 kg", "172 cm", "male", "54.6 55.0 51.3"),
        ("60 kg", "165 cm", "female", "44.9 44.6 43.4"),
        ("90 kg", "160 cm", "female", "50.1 49.5 50.2"),
        ("45 kg", "150 cm", "female", "34.0 34.8 32.7"),
        ("72 kg", "178 cm", "female", "54.0 52.8 52.4"),
    ] {
        let all: Vec<String> = estimates(w, h, sex).into_iter().map(|v| format!("{:.1}", v.unwrap())).collect();
        assert_eq!(all.join(" "), expected, "{w} {h} {sex}");
    }
    // The same site in US units: 5 ft 4 in, 140 lb gives 98.3, 100.0 and 95.8 lb.
    let all: Vec<String> = estimates("140 lb", "5 ft 4 in", "female").into_iter().map(|v| format!("{:.1}", v.unwrap() / KG_PER_LB)).collect();
    assert_eq!(all.join(" "), "98.3 100.0 95.8");
}

/// Source: the npm package health-calculator 1.0.0, function lbm (Boer), run with Node.
#[test]
fn boer_as_health_calculator() {
    for (w, h, sex, expected) in [("80 kg", "180 cm", "male", 61.42), ("95 kg", "160 cm", "female", 51.32), ("150 kg", "180 cm", "male", 89.91), ("176 lb", "71 in", "male", 61.44), ("140 lb", "64 in", "female", 44.59)] {
        assert_eq!(round2(estimates(w, h, sex)[0].unwrap()), expected, "{w} {h} {sex}");
    }
}

/// Source: the two-decimal values in the task for this tool: 61.42, 62.72 and 57.79 kg.
#[test]
fn estimates_in_full() {
    let all: Vec<f64> = estimates("80 kg", "180 cm", "male").into_iter().map(|v| round2(v.unwrap())).collect();
    assert_eq!(all, [61.42, 62.72, 57.79]);
}

/// Source: inchcalculator.com says that James has its plateau "around a BMI of 37 in women
/// and 43 in men". The slope of the formula is zero at 42.97 and 36.15.
#[test]
fn james_stops_at_its_peak() {
    assert!((james_peak_bmi(Sex::Male) - 42.96875).abs() < 1e-9);
    assert!((james_peak_bmi(Sex::Female) - 36.1486).abs() < 1e-4);
    // At 200 cm the BMI is a quarter of the weight.
    for (w, sex, some) in [("171.8 kg", "male", true), ("172 kg", "male", false), ("144.5 kg", "female", true), ("144.7 kg", "female", false)] {
        assert_eq!(estimates(w, "200 cm", sex)[1].is_some(), some, "{w} {sex}");
    }
    assert!(run("172 kg", "200 cm", "", "male").unwrap().report().contains("James (1976): no value. Above a BMI of 42.97 for men"));
}

#[test]
fn estimates_never_leave_too_little_fat() {
    // Python: Boer for a woman of 45 kg and 175 cm is 45.815 kg.
    let all = estimates("45 kg", "175 cm", "female");
    assert_eq!((all[0], all[1].is_some()), (None, true));
    for w in (30..=350).step_by(5) {
        for h in (120..=230).step_by(5) {
            for sex in ["male", "female"] {
                let bmi = f64::from(w * 10_000) / f64::from(h * h);
                let r = match run(&format!("{w} kg"), &format!("{h} cm"), "", sex) {
                    Ok(r) => r,
                    Err(e) => {
                        assert!(!(10.0..=100.0).contains(&bmi) && e.contains("do not fit together"), "{w} {h} {e}");
                        continue;
                    }
                };
                assert!((10.0..=100.0).contains(&bmi) && r.summary().contains("formula"));
                let Basis::Estimates(all) = &r.basis else { panic!() };
                assert!(all.iter().any(|e| e.lean_kg.is_ok()), "{w} {h} {sex}");
                assert!(all.iter().filter_map(|e| e.lean_kg.as_ref().ok()).all(|v| *v > 0.0 && *v <= f64::from(w) * 0.98), "{w} {h} {sex}");
            }
        }
    }
    let error = run("30 kg", "230 cm", "", "male").unwrap_err();
    assert!(error.contains("30 kg at 230 cm is a BMI of 5.67"), "{error}");
}

#[test]
fn three_points_of_body_fat() {
    // triagemethod.com's JavaScript: 80 kg, 180 cm gives 21.7284 at 12% and 20.2469 at 18%.
    let f = ffmi("80 kg", "180 cm", "15%");
    assert_eq!(f.nearby.each_ref().map(|n| (n.body_fat, round2(n.ffmi))), [(12.0, 21.73), (18.0, 20.25)]);
    assert_eq!(ffmi("80 kg", "180 cm", "2%").nearby[0].body_fat, 0.0);
}

#[test]
fn report() {
    assert_eq!(
        run("90 kg", "1.90 m", "12%", "male").unwrap().report(),
        "FFMI: 21.94 kg/m²\n\
         Normalized FFMI: 21.31 kg/m² (for a height of 1.80 m, with the factor 6.3)\n\
         Lean body mass: 79.20 kg\n\
         Fat mass: 10.80 kg\n\n\
         If the body-fat figure is 3 points off:\n\
         9% body fat: FFMI 22.69, normalized 22.06\n\
         15% body fat: FFMI 21.19, normalized 20.56\n\n\
         Read as: weight 90 kg, height 1.9 m (190.00 cm), body fat 12%.\n\
         Lean mass = 90 × (1 − 12 ÷ 100) = 79.2 kg\n\
         FFMI = 79.2 ÷ 1.9² = 21.9391\n\
         Normalized = 21.9391 + 6.3 × (1.8 − 1.9) = 21.3091\n\n\
         Note: The often quoted limit of 25 comes from one sample of 157 male athletes (Kouri et al. 1995): the normalized FFMI of the 74 who had not used steroids went up to 25.0. It is not a proven limit, and a value above or below it does not show whether someone used steroids."
    );
    let women = run("135 lb", "5'4.5\"", "24", "female").unwrap().report();
    assert!(women.contains("no limit for women") && women.contains("Lean body mass: 102.60 lb (46.54 kg)"), "{women}");
    assert!(run("80 kg", "180 cm", "", "male").unwrap().report().starts_with("Estimated lean body mass: 57.79 kg to 62.72 kg for men (3 formulas).\n\nFormulas for men:\nBoer (1984): 61.42 kg\nJames (1976): 62.72 kg\nHume (1966): 57.79 kg\n"));
}

/// Source: calculator.net, as above: 60 kg and 165 cm is 44.9, 44.6 and 43.4 kg for women.
#[test]
fn without_a_sex_both_are_shown() {
    let both = estimates("60 kg", "165 cm", "");
    assert_eq!(both, [estimates("60 kg", "165 cm", "male"), estimates("60 kg", "165 cm", "female")].concat());
    let r = run("60 kg", "165 cm", "", "unspecified").unwrap();
    assert!(r.summary().ends_with("for men (3 formulas); 43.44 kg to 44.87 kg for women (3 formulas)."), "{}", r.summary());
    assert!(r.report().contains("\n\nFormulas for women:\nBoer (1984): 44.87 kg\n") && r.notes[0].contains("none was chosen"));
}

/// Inputs that a person could mean in two ways.
#[test]
fn ambiguous_input_is_rejected() {
    for (w, h, bf, sex, advice) in [
        ("80", "180 cm", "15", "", "Write 80 kg or 80 lb"),
        ("80 kg", "180", "15", "", "write 180 cm"),
        ("80 kg", "1.80", "15", "", "write 1.8 m"),
        ("80 kg", "71", "15", "", "write 71 in"),
        ("80 kg", "5.11 ft", "15", "", "Write 5 ft 11 in, or 5 ft 1.32 in if you mean 5.11 feet"),
        ("80 kg", "5.11", "15", "", "Write 5 ft 11 in, or 5 ft 1.32 in"),
        ("80 kg", "5,9", "15", "", "Write 5 ft 9 in, or 5 ft 10.80 in"),
        ("80 kg", "5.75 ft", "15", "", "5.75 feet is 5 ft 9.00 in"),
        ("80 kg", "5 11", "15", "", "more than one number"),
        ("80 kg", "180 cm", "0.15", "", "If you mean 15%, write 15%"),
        ("80 kg", "180 cm", "0.15%", "", "If you mean 15%, write 15%"),
        ("80 kg", "180 cm", "12-18%", "", "could be a range"),
        ("80 kg", "180 cm", "12 kg", "", "is in kg"),
        ("80,500 kg", "180 cm", "15", "", "write 80.5 kg"),
        ("80 kg", "1,800 m", "15", "", "write 1.8 m"),
        ("80 kg", "180 m", "15", "", "write 180 cm"),
        ("80 kg", "1.80 cm", "15", "", "write 1.8 m"),
        ("176 lb (80 kg)", "180 cm", "15", "", "\"(\""),
        ("176 lb 80 kg", "180 cm", "15", "", "more than one number"),
        ("1 100 kg", "180 cm", "15", "", "more than one number"),
        ("12 st 8 lb", "180 cm", "15", "", "One stone is 14 lb"),
        ("about 80 kg", "180 cm", "15", "", "\"about\""),
        ("80 kg net", "180 cm", "15", "", "\"net\""),
    ] {
        let error = run(w, h, bf, sex).unwrap_err();
        assert!(error.contains(advice), "{w} {h} {bf}: {error}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    for (w, h, bf, note) in [("80,5 kg", "180 cm", "15", "weight: \"80,5\" was read as 80.5."), ("80 kg", "1,80 m", "15", "height: \"1,80\" was read as 1.8."), ("80 kg", "180 cm", "15,5 %", "body_fat: \"15,5\" was read as 15.5.")] {
        assert_eq!(run(w, h, bf, "").unwrap().notes[0], note);
    }
    // Swapped units: 80 lb instead of 80 kg.
    assert!(run("80 lb", "180 cm", "15", "").unwrap().notes[1].contains("BMI of 11.20, which is rare"));
}

#[test]
fn accepted_forms_agree() {
    for h in ["5 ft 11 in", "5ft11in", "5'11\"", "5' 11", "5’11”", "5'11''", "5 FT. 11 IN.", "71 in", "71\"", "71 inches", "5 feet 11", "5\u{a0}ft\u{a0}11\u{a0}in", "180.34cm", "1.8034 m"] {
        assert!((run("80 kg", h, "15", "").unwrap().height_cm - 180.34).abs() < 1e-9, "{h}");
    }
    for w in ["176 lb", "176lbs", "176 LB.", " 176.0 Pounds "] {
        assert!((run(w, "180 cm", "15", "").unwrap().weight_kg - 79.83225712).abs() < 1e-8, "{w}");
    }
    assert_eq!(run("80 kg", "6.0 ft", "15 percent", "M").unwrap().height_cm, 182.88);
}

#[test]
fn bad_input_has_advice() {
    for (w, h, bf, sex, text) in [
        ("", "180 cm", "15", "", "Missing: weight"),
        ("80 kg", " ", "15", "", "Missing: height"),
        ("-80 kg", "180 cm", "15", "", "is negative"),
        ("0 kg", "180 cm", "15", "", "outside the possible 30 to 350 kg"),
        ("20 kg", "180 cm", "15", "", "outside"),
        ("400 kg", "180 cm", "15", "", "If it is in lb, write 400 lb"),
        ("80 cm", "180 cm", "15", "", "not a unit of weight"),
        ("80 kg", "80 kg", "15", "", "not a unit of height"),
        ("80 kg", "5 ft 12 in", "15", "", "less than 12 inches"),
        ("80 kg", "5 ft 10 1/2 in", "15", "", "such as 5 ft 10.5 in"),
        ("80 kg", "5 ft 10½ in", "15", "", "such as 5 ft 10.5 in"),
        ("80 kg/176 lb", "180 cm", "15", "", "Write one value, with a decimal point for a part, such as 80 kg or 176 lb"),
        ("80 kg", "9 ft 1 in", "15", "", "outside the possible 120 to 230 cm"),
        ("80 kg", "cm", "15", "", "a unit without its own number"),
        ("80 kg", "180 cm", "0", "", "outside the possible 2 to 70%"),
        ("80 kg", "180 cm", "1.5", "", "outside the possible 2 to 70%"),
        ("80 kg", "180 cm", "85%", "", "outside"),
        ("80 kg", "180 cm", "١٥", "", "is not understood"),
        ("80 kg", "180 cm", "15", "other", "Use male or female"),
        ("8é0 kg", "180 cm", "15", "", "\"é\""),
        ("1.2.3,4 kg", "180 cm", "15", "", "is not one number"),
        ("8e1 kg", "180 cm", "15", "", "\"e\""),
    ] {
        let error = run(w, h, bf, sex).unwrap_err();
        assert!(error.contains(text), "{w}|{h}|{bf}|{sex}: {error}");
    }
    for long in ["9".repeat(101), "é".repeat(5000), "1 ".repeat(40_000)] {
        assert!(run(&long, "180 cm", "15", "").unwrap_err().contains("at most 100 characters"));
    }
    for text in ["9".repeat(100), "1 ".repeat(50), "'".repeat(100), ".".repeat(100), "½".repeat(100)] {
        assert!(run(&text, "180 cm", "15", "").is_err());
        assert!(run("80 kg", &text, "15", "").is_err());
        assert!(run("80 kg", "180 cm", &text, "").is_err());
    }
}

#[test]
fn stated_limits_are_accepted() {
    for (w, h) in [("30 kg", "150 cm"), ("350 kg", "200 cm"), ("67 lb", "150 cm"), ("771 lb", "200 cm")] {
        assert!(run(w, h, "15", "").is_ok(), "{w}");
    }
    for h in ["120 cm", "230 cm", "4 ft 0 in", "7 ft 6 in"] {
        assert!(run("60 kg", h, "15", "").is_ok(), "{h}");
    }
    for bf in ["2%", "70%"] {
        assert!(run("80 kg", "180 cm", bf, "").is_ok(), "{bf}");
    }
}

#[test]
fn metres_and_centimetres() {
    for text in ["1m80", "1 m 80", "1 m 80 cm", "1M80"] {
        assert_eq!(parse::height(text, &mut Vec::new()).unwrap(), (180.0, "180 cm".to_string()), "{text}");
    }
    for text in ["1m8", "1m800", "1.8m80", "1m80kg", "3m10"] {
        assert!(parse::height(text, &mut Vec::new()).is_err(), "{text}");
    }
}
