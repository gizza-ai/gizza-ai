use super::*;

fn split(calories: &str, carbs: &str, protein: &str, fat: &str) -> Result<Answer, String> {
    calculate(&Input { calories, carbs, protein, fat, ..Default::default() })
}

fn body(calories: &str, weight: &str, protein: &str, fat: &str) -> Result<Answer, String> {
    calculate(&Input { mode: "body-weight", calories, weight, protein, fat, ..Default::default() })
}

fn total(carbs: &str, protein: &str, fat: &str, alcohol: &str) -> Result<Answer, String> {
    calculate(&Input { mode: "grams", carbs, protein, fat, alcohol, ..Default::default() })
}

fn grams(a: &Answer) -> Vec<f64> {
    a.macros.iter().map(|m| m.grams).collect()
}

fn percents(a: &Answer) -> Vec<f64> {
    a.macros.iter().map(|m| m.percent).collect()
}

fn notes(a: Result<Answer, String>) -> String {
    a.unwrap().notes.join("\n")
}

// ------------------------------------------------ known answers

// The order for this tool, and Healthline, "How to count macros", section "Counting example":
// 2,000 calories at 40/30/30 are 200 g carbohydrate, 150 g protein and 67 g fat.
#[test]
fn healthline_example() {
    let a = split("2000", "40%", "30%", "30%").unwrap();
    assert_eq!(grams(&a), [200.0, 150.0, 66.67]);
    assert_eq!(a.macros.iter().map(|m| m.kcal).collect::<Vec<_>>(), [800.0, 600.0, 600.0]);
    assert_eq!(a.total_kcal, 2000.0);
    assert_eq!(a.total_kj, 8368.0);
    assert_eq!(a.macros.iter().map(|m| m.grams_per_meal).collect::<Vec<_>>(), [66.67, 50.0, 22.22]);
    assert_eq!(a.kcal_per_meal, 666.67);
}

// FDA, final rule on the Nutrition Facts label, 81 FR 33742 (27 May 2016), for 2,000 calories:
// carbohydrate was 60 percent (300 g) and is 55 percent (275 g); fat is 35 percent (78 g).
// Protein is 10 percent, 50 g (21 CFR 101.9(c)(7)(iii)).
#[test]
fn fda_daily_values() {
    let a = split("2000", "55", "10", "35").unwrap();
    assert_eq!((a.macros[0].grams, a.macros[1].grams, a.macros[2].grams.round()), (275.0, 50.0, 78.0));
    assert_eq!(a.notes, Vec::<String>::new());
    assert_eq!(split("2000", "60", "10", "30").unwrap().macros[0].grams, 300.0);
}

// The order for this tool
#[test]
fn per_body_weight() {
    let a = body("2500 kcal", "80 kg", "2 g/kg", "25%").unwrap();
    assert_eq!(grams(&a), [308.75, 160.0, 69.44]);
    assert_eq!(percents(&a), [49.4, 25.6, 25.0]);
    assert_eq!(a.calculation, [
        "Protein: 80 kg × 2 g/kg = 160 g",
        "Fat: 2,500 kcal × 25% ÷ 9 kcal/g = 69.44 g",
        "Carbohydrate: (2,500 − 640 − 625) kcal ÷ 4 kcal/g = 308.75 g",
    ]);
}

// The order for this tool: 2030 kcal, 29.6% / 39.4% / 31.0%
#[test]
fn from_amounts() {
    let a = total("200 g", "150 g", "70 g", "").unwrap();
    assert_eq!(a.total_kcal, 2030.0);
    assert_eq!(percents(&a), [39.41, 29.56, 31.03]);
    assert_eq!(a.summary, "200 g carbohydrate, 150 g protein and 70 g fat give 2,030 kcal: 39.41% carbohydrate, 29.56% protein and 31.03% fat");
}

// FAO Food and Nutrition Paper 77, chapter 3: 4, 4, 9 and 7 kcal per gram
#[test]
fn fao_factors() {
    for (c, p, f, a, kcal) in [("1", "0", "0", "0", 4.0), ("0", "1", "0", "", 4.0), ("0", "0", "1", "", 9.0), ("0", "0", "0", "1", 7.0)] {
        assert_eq!(total(c, p, f, a).unwrap().total_kcal, kcal);
    }
}

// Exact pound of 1959: 0.45359237 kg. 176 lb is 79.83225712 kg.
#[test]
fn pounds() {
    let a = body("2500", "176 lb", "2 g/kg", "25").unwrap();
    assert_eq!(a.macros[1].grams, 159.66);
    assert_eq!(a.calculation[0], "Protein: 176 lb (= 79.83 kg) × 2 g/kg = 159.66 g");
    assert_eq!(body("2500", "180 lb", "1 g/lb", "25").unwrap().macros[1].grams, 180.0);
    // 80 kg is 176.36981 lb
    assert_eq!(body("2500", "80 kg", "1 g/lb", "25").unwrap().macros[1].grams, 176.37);
}

// 180 cases from a separate Python script with exact fractions
#[test]
fn python_reference() {
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split('|').collect();
        let a = match f[0] {
            "percentages" => split(f[1], f[2], f[3], f[4]),
            "body-weight" => body(f[1], f[2], f[3], f[4]),
            _ => total(f[1], f[2], f[3], f[4]),
        }
        .unwrap();
        let expected: Vec<f64> = f[5..].iter().map(|v| v.parse().unwrap()).collect();
        let mut got = grams(&a)[..3].to_vec();
        got.push(a.total_kcal);
        got.extend(percents(&a));
        assert_eq!(got.len(), expected.len(), "{line}");
        for (g, e) in got.iter().zip(&expected) {
            // A cent for halves that binary fractions cannot hold
            assert!((g - e).abs() < 0.0101, "{line}: {got:?}");
        }
    }
}

// ------------------------------------------------ inputs with two meanings

#[test]
fn order_of_a_ratio() {
    for text in ["40/30/30", "40-30-30", "40 30 30", "40,30,30", "40%, 30%, 30%", "40C/30P/30F", "40:30:30"] {
        let e = split("2000", text, "", "").unwrap_err();
        assert!(e.contains("The order of a ratio such as 40/30/30 is not fixed"), "{text}: {e}");
    }
}

#[test]
fn fraction_or_percentage() {
    assert!(split("2000", "0.4", "0.3", "0.3").unwrap_err().contains("\"0.4\" can mean 0.4% or 40%. Write it with the percent sign"));
    assert!(split("2000", "1", "49", "50").unwrap_err().contains("can mean 1% or 100%"));
    assert!(split("2000", "1%", "49", "50").is_ok());
    assert!(body("2500", "80 kg", "2 g/kg", ".25").unwrap_err().contains("0.25% or 25%"));
    assert!(notes(body("2500", "80 kg", "2 g/kg", "0.25%")).contains("less than one percent. For a share of 0.25, write 25%"));
}

#[test]
fn points_and_commas() {
    for text in ["2,000", "2,000 kcal", "2'000", "2000.0", "2000,00"] {
        let a = split(text, "40", "30", "30").unwrap();
        assert_eq!(a.total_kcal, 2000.0, "{text}");
    }
    assert!(!notes(split("2,000", "40", "30", "30")).contains("calories:"));
    assert!(notes(split("2.000 kcal", "40", "30", "30")).contains("\"2.000\" was read as 2000, because 2 is outside the limits"));
    assert!(split("2000,000", "40", "30", "30").unwrap_err().contains("unusual place"));
    assert!(split("2 000", "40", "30", "30").unwrap_err().contains("more than one number"));
    assert!(split("20,00", "40", "30", "30").is_err());
    assert!(notes(total("1,500 g", "0", "0", "")).contains("was read as 1500, with the comma as a thousands separator. If you mean 1.5"));
    assert!(notes(total("1.500 g", "1", "0", "")).contains("was read as 1.500"));
    // A decimal comma
    assert_eq!(body("2500", "80 kg", "1,8 g/kg", "25").unwrap().macros[1].grams, 144.0);
    assert!(notes(split("2000", "40,30", "29.7", "30")).contains("\"40,30\" was read as 40.3, with the comma as the decimal mark"));
    assert_eq!(body("2500", "72,500 kg", "2 g/kg", "25").unwrap().macros[1].grams, 145.0);
}

#[test]
fn units_of_energy() {
    assert!(notes(split("2000 cal", "40", "30", "30")).contains("read as kilocalories"));
    for text in ["8368 kJ", "8,368kj", "8368 KJ", "8368 kilojoules", "8368 kJ/day"] {
        let a = split(text, "40", "30", "30").unwrap();
        assert_eq!((a.total_kcal, a.macros[0].grams), (2000.0, 200.0), "{text}");
        assert!(a.notes[0].contains("8,368 kJ is 2,000 kcal"));
    }
    // Could be kilojoules
    assert!(notes(split("8400", "40", "30", "30")).contains("If it is in kilojoules, write 8400 kJ"));
    assert!(!notes(split("8400 kcal", "40", "30", "30")).contains("kilojoules"));
    for text in ["8.4 MJ", "2k", "2000 J", "2000 kcal (net)", "about 2000", "2000-2200", "2e3", "1/2", "2_000"] {
        assert!(split(text, "40", "30", "30").is_err(), "{text}");
    }
}

#[test]
fn kilograms_or_pounds() {
    assert!(body("2500", "80", "2 g/kg", "25").unwrap_err().contains("weight: \"80\" has no unit"));
    assert!(body("2500", "80 kg", "2", "25").unwrap_err().contains("protein: \"2\" has no unit"));
    for text in ["2 g/kg", "2g/kg", "2 g / kg", "2 grams per kilogram", "2 G/KG", "2 g/kg/day", "2 g/kg bw", "2 g per kg of body weight"] {
        assert_eq!(body("2500", "80kg", text, "25").unwrap().macros[1].grams, 160.0, "{text}");
    }
    for text in ["2 g/kgg", "2 g", "30%", "2 mg/kg", "150 g/kg", "about 2 g/kg", "2 g/kg 0.9 g/lb", "0 g/kg"] {
        assert!(body("2500", "80 kg", text, "25").is_err(), "{text}");
    }
    for text in ["80 kg 176 lb", "12 st 8 lb", "80 kg (net)", "800 kg", "80 g", "20 kg", "80000"] {
        assert!(body("2500", text, "2 g/kg", "25").is_err(), "{text}");
    }
}

// ------------------------------------------------ sums, limits and advice

#[test]
fn sums() {
    let e = split("2000", "40", "40", "30").unwrap_err();
    assert!(e.contains("add up to 110%, not 100%"), "{e}");
    assert!(split("2000", "40", "28.9", "30").unwrap_err().contains("98.9%"));
    assert!(split("2000", "40", "31.01", "30").unwrap_err().contains("101.01%"));
    let a = split("2000", "33", "33", "33").unwrap();
    assert_eq!((a.macros[0].grams, a.total_kcal), (165.0, 1980.0));
    assert!(a.notes[0].contains("add up to 99%, not 100%. They were used as written, so the grams give 1,980 kcal and not 2,000 kcal"));
    assert!(notes(split("2000", "41", "30", "30")).contains("101%"));
    // 33.3 three times is 99.9, and 33.4 + 33.3 + 33.3 is 100, without noise
    assert!(notes(split("2000", "33.3", "33.3", "33.3")).contains("add up to 99.9%"));
    assert!(!notes(split("2000", "33.4", "33.3", "33.3")).contains("add up"));
}

#[test]
fn missing_values() {
    assert!(split("2000", "40", "30", "").unwrap_err().contains("fat: missing"));
    assert!(split("2000", "40", "30", "").unwrap_err().ends_with("The other two leave 30% for fat."));
    assert!(split("", "40", "30", "30").unwrap_err().starts_with("calories: missing"));
    assert!(body("2500", "", "2 g/kg", "").unwrap_err().starts_with("weight, fat: missing"));
    assert!(total("200", "", "70", "").unwrap_err().starts_with("protein: missing"));
    assert!(total("0", "0", "0", "0").unwrap_err().contains("All amounts are 0"));
}

#[test]
fn unused_values() {
    for (input, field) in [
        (Input { weight: "80 kg", ..Default::default() }, "weight"),
        (Input { alcohol: "14 g", ..Default::default() }, "alcohol"),
        (Input { mode: "body-weight", carbs: "40%", ..Default::default() }, "carbs"),
        (Input { mode: "grams", calories: "2000", ..Default::default() }, "calories"),
    ] {
        let e = calculate(&input).unwrap_err();
        assert!(e.starts_with(&format!("{field}: leave this empty")), "{e}");
    }
    let zero = Input { calories: "2000", carbs: "40", protein: "30", fat: "30", alcohol: "0", ..Default::default() };
    assert!(calculate(&zero).is_ok());
}

/// Every number after the given words in the advice.
fn advised(error: &str, before: &str) -> Option<String> {
    let rest = error.split_once(before)?.1;
    Some(rest.chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',')).collect::<String>().trim_end_matches(['.', ',']).to_string())
}

// Never negative carbohydrate, and the advice works when it is followed
#[test]
fn protein_above_the_target() {
    let mut seen = 0;
    for kcal in [100, 800, 1234, 2000, 20000] {
        for weight in ["50 kg", "133 lb", "400 kg"] {
            for dose in ["0.1 g/kg", "2.37 g/kg", "4 g/lb", "10 g/kg"] {
                for fat in ["0", "24.6", "60", "100"] {
                    let kcal = kcal.to_string();
                    match body(&kcal, weight, dose, fat) {
                        Ok(a) => assert!(a.macros[0].grams >= 0.0),
                        Err(e) => {
                            assert!(e.contains("so nothing is left for carbohydrate"), "{e}");
                            if let Some(v) = advised(&e, "calories to at least ") {
                                body(&v, weight, dose, fat).unwrap();
                                seen += 1;
                            }
                            if let Some(v) = advised(&e, "protein to at most ") {
                                let unit = dose.split_once(' ').unwrap().1;
                                body(&kcal, weight, &format!("{v} {unit}"), fat).unwrap();
                                seen += 1;
                            }
                            if let Some(v) = advised(&e, "fat to at most ") {
                                body(&kcal, weight, dose, &format!("{v}%")).unwrap();
                                seen += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(seen > 50, "{seen}");
    // Exactly everything: 125 g of protein is 500 kcal, and 75% fat is the rest.
    assert_eq!(body("2000", "50 kg", "2.5 g/kg", "75").unwrap().macros[0].grams, 0.0);
}

// Institute of Medicine, Dietary Reference Intakes (2005): 45 to 65, 10 to 35 and 20 to 35%
#[test]
fn adult_ranges() {
    for (c, p, f, inside) in [
        ("45", "35", "20", [true, true, true]),
        ("65", "15", "20", [true, true, true]),
        ("55", "10", "35", [true, true, true]),
        ("44.9", "35.1", "20", [false, false, true]),
        ("65.1", "15", "19.9", [false, true, false]),
        ("55", "9.9", "35.1", [true, false, false]),
    ] {
        let a = split("2000", c, p, f).unwrap();
        assert_eq!(a.macros.iter().map(|m| m.in_adult_range.unwrap()).collect::<Vec<_>>(), inside, "{c}/{p}/{f}");
        assert_eq!(a.notes.iter().any(|n| n.contains("Institute of Medicine")), inside.contains(&false));
    }
    assert!(notes(split("2000", "40", "30", "30")).contains("Carbohydrate is 40% of the calories, below the range for adults of 45 to 65%."));
    assert!(notes(split("2000", "5", "20", "75")).contains("Fat is 75% of the calories, above the range for adults of 20 to 35%."));
    let a = total("200", "100", "70", "14 g").unwrap();
    assert_eq!((a.macros[3].kcal, a.macros[3].in_adult_range), (98.0, None));
}

#[test]
fn limits_and_strange_text() {
    for text in ["", " ", "\u{a0}", "-", "%", "٤٠", "40％％", "é40", "🙂", "-40", "−40%", "101", "40 g", "40%%", "NaN", "40.12345", "40..", ".", "+", "1O%", "0x10"] {
        assert!(split("2000", text, "30", "30").is_err(), "{text}");
    }
    assert!(split("2000", "40％", "30 %", "30 percent").is_ok());
    for text in ["99", "20001", "0", "-2000", "83681 kJ", "418 kJ", "99999999999999999999999999"] {
        assert!(split(text, "40", "30", "30").is_err(), "{text}");
    }
    assert!(split(&"é".repeat(100_000), "40", "30", "30").unwrap_err().contains("longer than 60 characters"));
    for text in ["3001", "70%", "2 drinks", "5 oz", "1 kg", "-1"] {
        assert!(total("1", "1", "1", text).is_err(), "{text}");
    }
    for meals in ["0", "13", "2.5", "three", "+3", "-1"] {
        assert!(calculate(&Input { calories: "2000", carbs: "40", protein: "30", fat: "30", meals, ..Default::default() }).is_err(), "{meals}");
    }
    assert!(calculate(&Input { mode: "keto", ..Default::default() }).unwrap_err().contains("is not one of"));
}

#[test]
fn small_amounts_and_report() {
    let a = total("0.0001", "0", "0", "").unwrap();
    assert_eq!((a.macros[0].grams, a.total_kcal), (0.0001, 0.0004));
    let a = calculate(&Input { calories: "2000", carbs: "50", protein: "20", fat: "30", meals: "1", ..Default::default() }).unwrap();
    assert_eq!(
        a.report(),
        "2,000 kcal a day: 250 g carbohydrate, 100 g protein and 66.67 g fat\n\nPer day:\nCarbohydrate: 250 g = 1,000 kcal (50%)\nProtein: 100 g = 400 kcal (20%)\nFat: 66.67 g = 600 kcal (30%)\nTotal: 2,000 kcal (8,368 kJ)\n\nCalculation:\nCarbohydrate: 2,000 kcal × 50% ÷ 4 kcal/g = 250 g\nProtein: 2,000 kcal × 20% ÷ 4 kcal/g = 100 g\nFat: 2,000 kcal × 30% ÷ 9 kcal/g = 66.67 g"
    );
}
