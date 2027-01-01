use super::*;

fn cooper_run(distance: &str) -> Input<'_> {
    Input { test: "cooper", distance, ..Default::default() }
}

fn timed_run(time: &str) -> Input<'_> {
    Input { test: "run_1_5_mile", time, ..Default::default() }
}

/// The man of the LibreTexts example.
fn walk<'a>(time: &'a str, heart_rate: &'a str, weight: &'a str) -> Input<'a> {
    Input { test: "rockport", time, heart_rate, weight, age: "30", sex: "male", ..Default::default() }
}

fn ok(input: Input) -> Estimate {
    calculate(&input).unwrap_or_else(|e| panic!("{input:?}: {e}"))
}

fn error(input: Input) -> String {
    match calculate(&input) {
        Ok(r) => panic!("{input:?} gave {}", r.summary),
        Err(e) => e,
    }
}

/// Sources: topendsports.com, "Cooper 12-Minute Run Test": 2.6 km is 46.82. bodynumeral.com,
/// "How to calculate VO2 max": 2,400 m is 42.4.
#[test]
fn cooper_published_examples() {
    assert_eq!(ok(cooper_run("2.6 km")).vo2max, 46.8);
    assert_eq!(ok(cooper_run("2400 m")).vo2max, 42.4);
}

/// Source: the published form for miles, 35.97 × miles − 11.29 (Outside Online on Cooper 1968;
/// Wikipedia, "Cooper test"), worked out with Python 3 `decimal`.
#[test]
fn cooper_formula_for_miles() {
    for (miles, expected) in [("1 mile", 24.68), ("1.25 miles", 33.6725), ("1.5 miles", 42.665), ("1.75 miles", 51.6575), ("2 miles", 60.65), ("2.5 miles", 78.635)] {
        let r = ok(cooper_run(miles));
        assert!((r.vo2max - expected).abs() <= 0.1, "{miles}: {} {expected}", r.vo2max);
    }
}

/// Sources: LibreTexts, Irvine Valley College, "1.5 mile Run Test": 11:40 is 44.92.
/// bodynumeral.com: 13:00 is 40.7. getfitcraft.com: 10:30 is 49.5.
#[test]
fn run_published_examples() {
    assert_eq!(ok(timed_run("11:40")).vo2max, 44.9);
    assert_eq!(ok(timed_run("13:00")).vo2max, 40.7);
    assert_eq!(ok(timed_run("10:30")).vo2max, 49.5);
}

/// Sources: University of Michigan, "Predicting Aerobic Power Using the 1-Mile Walk Test": woman,
/// 30, 155.5 lb, 13.56 min, 145 is 42.3. LibreTexts, "Rockport Walk Test Calculation": man, 30,
/// 160 lb, 15 min, 110 is 49 (whole number). omnicalculator.com: man, 32, 78 kg, 16:10, 20 beats
/// in 10 s is 42 (whole number).
#[test]
fn rockport_published_examples() {
    assert_eq!(ok(Input { sex: "female", ..walk("13:33.6", "145", "155.5 lb") }).vo2max, 42.3);
    assert_eq!(ok(walk("15:00", "110", "160 lb")).vo2max.round(), 49.0);
    assert_eq!(ok(Input { age: "32", ..walk("16:10", "120", "78 kg") }).vo2max.round(), 42.0);
}

/// Source: the equation in l/min in the abstract of Kline et al. 1987 (PubMed 3600239), a
/// separate regression on the same people, SEE 0.325 l/min. It catches a wrong unit of the
/// weight, a wrong sex term, or the constant 139.168 that some pages print for women.
#[test]
fn rockport_agrees_with_the_equation_in_liters() {
    for (sex, term) in [("male", 1.0), ("female", 0.0)] {
        for (age, kg, minutes, rate) in [(35.0, 75.0, 14.0, 140.0), (45.0, 70.0, 15.0, 130.0), (60.0, 80.0, 16.0, 125.0), (50.0, 65.0, 14.5, 135.0)] {
            let pounds = kg / 0.45359237;
            let liters = 6.9652 + 0.0091 * pounds - 0.0257 * age + 0.5955 * term - 0.2240 * minutes - 0.0115 * rate;
            let (a, w, t, h) = (age.to_string(), format!("{kg} kg"), format!("{minutes} min"), rate.to_string());
            let r = ok(Input { test: "rockport", time: &t, heart_rate: &h, weight: &w, age: &a, sex, ..Default::default() });
            assert!((r.vo2max - liters * 1000.0 / kg).abs() < 3.0, "{sex} {age}: {} {}", r.vo2max, liters * 1000.0 / kg);
        }
    }
}

/// Source: Kaminsky et al. 2022, table 3, as printed on Wikipedia, "VO2 max" (medians) and
/// on richardriviere.com (90th percentiles of men).
#[test]
fn percentile_table() {
    let medians = [("male", [46.5, 39.7, 35.3, 29.2, 24.6, 20.6, 17.6]), ("female", [36.6, 28.3, 25.7, 22.9, 19.6, 17.2, 15.4])];
    for (sex, row) in medians {
        for (i, v) in row.iter().enumerate() {
            let sex = parse::sex(sex).unwrap().unwrap();
            for age in [20 + 10 * i as u32, 29 + 10 * i as u32] {
                let at = table::percentile(sex, age, *v, [v - 5.0, v + 5.0]).unwrap();
                assert_eq!((at.from, at.to, at.text.as_str()), (Some(50), Some(60), "at the 50th percentile"), "{age}");
                assert_eq!(table::percentile(sex, age, round(v - 0.1, 1), [0.0, 99.0]).unwrap().text, "between the 40th and 50th percentile");
            }
        }
    }
    for (i, v) in [58.6, 55.5, 50.8, 43.4, 37.1, 29.4].iter().enumerate() {
        let p = table::percentile(Sex::Male, 25 + 10 * i as u32, v + 0.1, [v + 0.0, v + 9.0]).unwrap();
        assert_eq!((p.text.as_str(), p.with_error.as_str(), p.to), ("above the 90th percentile", "above the 90th", None));
    }
    for table in [table::MEN, table::WOMEN] {
        for (row, next) in table.iter().zip(&table[1..]) {
            assert!(row.iter().zip(next).all(|(a, b)| a > b), "falls with the percentile");
        }
        assert!(table.iter().all(|row| row.windows(2).all(|w| w[0] > w[1])), "falls with age");
    }
}

/// Same table: men aged 40 to 49 have 40.9 at the 70th and 45.2 at the 80th percentile, 37.9
/// at the 60th (32.4 at the 40th, 35.3 at the 50th) and 50.8 at the 90th.
#[test]
fn percentile_with_error() {
    let man = |age| Input { age, sex: "male", ..cooper_run("2400 m") };
    let p = ok(man("45")).percentile.unwrap();
    assert_eq!((p.text.as_str(), p.group.as_str(), p.with_error.as_str()), ("between the 70th and 80th percentile", "men aged 40 to 49", "50th to 90th"));
    for (age, note) in [("19", "covers ages 20 to 89, and 19"), ("90", "covers ages 20 to 89, and 90"), ("", "needs your age")] {
        let r = ok(man(age));
        assert!(r.percentile.is_none() && r.no_percentile.unwrap().contains(note), "{age}");
    }
    assert!(ok(man("20")).percentile.is_some() && ok(man("89")).percentile.is_some());
    assert!(ok(Input { sex: "", ..man("45") }).no_percentile.unwrap().contains("needs your sex"));
    let slow = ok(Input { age: "25", sex: "female", ..cooper_run("1000 m") });
    let p = slow.percentile.unwrap();
    assert_eq!((slow.vo2max, p.text.as_str(), p.from, p.with_error.as_str()), (11.1, "below the 10th percentile", None, "below the 10th up to the 10th"));
}

#[test]
fn ambiguous_input_is_rejected() {
    for (input, parts) in [
        (timed_run("12.30"), &["12:18 or 12:30"][..]),
        (timed_run("12,30"), &["12:18 or 12:30"]),
        (timed_run("12.30 min"), &["12:18 or 12:30"]),
        (timed_run("1230"), &["12:30 or 20:30"]),
        (timed_run("900"), &["9:00 or 15:00"]),
        (timed_run("750"), &["7:50 or 12:30"]),
        (timed_run("12.50 min"), &["12:30 or 12:50"]),
        (timed_run("12:5"), &["12:05 or 12:50"]),
        (cooper_run("1.5"), &["1.5 km or 1.5 miles"]),
        (cooper_run("2.4"), &["2.4 km or 2.4 miles"]),
        (cooper_run("1.500"), &["1.500 km or 1.500 miles"]),
        (cooper_run("1.5 m"), &["Did you mean", "1.5 miles"]),
        (cooper_run("6 laps"), &["length of a lap", "2400 m"]),
        (cooper_run("1 1/2 miles"), &["not clear"]),
        (cooper_run("2400-2500 m"), &["not clear"]),
        (walk("15:00", "130", "160"), &["160 kg or 160 lb"]),
        (walk("15:00", "130", "11 st 4 lb"), &["158 lb"]),
        (walk("15:00", "20", "70 kg"), &["120 if you counted for 10 seconds or 80 if"]),
        (walk("15:00", "35", "70 kg"), &["210 if you counted for 10 seconds or 140 if"]),
        (walk("15:00", "140-150", "70 kg"), &["not one number"]),
        (Input { age: "1980", ..cooper_run("2400 m") }, &["year of birth"]),
        (Input { age: "45.5", ..cooper_run("2400 m") }, &["whole"]),
        (Input { distance: "1 km", ..walk("15:00", "130", "70 kg") }, &["1 mile (1609 m)", "not one kilometer"]),
        (Input { distance: "5 km", ..timed_run("25:00") }, &["1.5 miles (2414 m)", "5000 m"]),
        (Input { time: "15:00", ..cooper_run("2400 m") }, &["always 12 minutes"]),
    ] {
        let message = error(input);
        for part in parts {
            assert!(message.contains(part), "{input:?}: {message}");
        }
    }
}

#[test]
fn chosen_reading_is_noted() {
    let same = |a: Input, b: Input, note: &str| {
        let (a, b) = (ok(a), ok(b));
        assert_eq!(a.calculation, b.calculation);
        assert!(a.notes.iter().any(|n| n.contains(note)), "{:?}", a.notes);
        assert!(b.notes.is_empty(), "{:?}", b.notes);
    };
    let plain = || cooper_run("2400 m");
    same(cooper_run("2400"), plain(), "no unit and was read as 2400 m");
    same(cooper_run("2,400"), plain(), "read as 2400 m");
    same(cooper_run("2,400 m"), plain(), "read as 2400 m");
    same(cooper_run("2.400 m"), plain(), "read as 2400 m");
    same(cooper_run("2 400 m"), plain(), "read as 2400 m");
    same(cooper_run("2,4 km"), plain(), "read as 2.4 km");
    same(cooper_run("1,5 miles"), cooper_run("1.5 mi"), "read as 1.5 miles");
    for text in ["12.5", "12.5 min", "12,5"] {
        same(timed_run(text), timed_run("12:30"), "read as 12:30");
    }
    same(timed_run("12"), timed_run("12:00"), "read as 12:00");
    same(timed_run("12.75"), timed_run("12:45"), "read as 12:45");
    same(timed_run("690"), timed_run("11:30"), "read as 11:30");
    same(Input { age: "40", ..walk("15:00", "130", "70,5 kg") }, Input { age: "40", ..walk("15:00", "130", "70.5 kg") }, "read as 70.5 kg");
    same(Input { distance: "2.4 km", ..timed_run("12:30") }, timed_run("12:30"), "counted as 1.5 miles (2414 m)");
    same(Input { weight: "70 kg", heart_rate: "180", ..plain() }, plain(), "Not used: weight and heart rate");
}

#[test]
fn ways_to_write_a_time() {
    for text in ["12:30", " 12:30 ", "0:12:30", "00:12:30", "12:30.0", "12:30 min", "12 min 30 s", "12m30s", "12 min 30", "12'30\"", "12’30”", "12′30″", "750 s", "750 seconds", "12 Min. 30 Sec."] {
        let r = ok(timed_run(text));
        // 3.5 + 483 / 12.5 = 42.14 by hand.
        assert_eq!((r.vo2max, r.notes.len()), (42.1, 0), "{text}");
    }
    for text in ["", "abc", "12:60", "12:75", "12:30 pm", "12:30:00", "5:59", "30:01", "0", "0:00", "-12:30", "12:30-13:00", ":30", "12:", "12::30", "1:2:3:4", "12 s 30 min", "12 min 75 s", "é", "12:3é", "٣:٣٠", "99999999999999999999", "1e3", "NaN", "inf"] {
        assert!(calculate(&timed_run(text)).is_err(), "{text}");
    }
}

#[test]
fn limits() {
    assert_eq!(ok(cooper_run("4800 m")).vo2max, 96.0);
    for text in ["999 m", "4801 m", "0 m", "-2400 m", "5000", "5,000", "3 miles", "0.5 miles", "2400 kg", "m", "2400 €", "𝟐𝟒𝟎𝟎 m", "2400m5", ".", ",", "1,2,3 km"] {
        assert!(calculate(&cooper_run(text)).is_err(), "{text}");
    }
    assert!(ok(timed_run("6:00")).vo2max == 84.0 && ok(timed_run("30:00")).vo2max == 19.6);
    for (rate, weight) in [("59", "70 kg"), ("221", "70 kg"), ("0", "70 kg"), ("-130", "70 kg"), ("130", "29 kg"), ("130", "251 kg"), ("130", "0 kg"), ("130", "-70 kg"), ("130", "552 lb"), ("130", "70 m")] {
        assert!(calculate(&walk("15:00", rate, weight)).is_err(), "{rate} {weight}");
    }
    for age in ["9", "101", "0", "-30", "x"] {
        assert!(calculate(&Input { age, ..cooper_run("2400 m") }).is_err(), "{age}");
    }
    assert!(error(cooper_run(&"9".repeat(101))).contains("at most 100 characters"));
    assert!(calculate(&cooper_run(&"é".repeat(100))).is_err());
    assert!(error(Input { age: "80", sex: "female", ..walk("25:00", "150", "110 kg") }).contains("does not work outside 10 to 75"));
    assert!(error(Input { test: "beep", ..Default::default() }).contains("Use cooper"));
    assert!(error(Input { sex: "x", ..cooper_run("2400 m") }).contains("male or female"));
}

#[test]
fn missing_values_are_named() {
    assert!(error(cooper_run("")).contains("distance"));
    assert!(error(timed_run(" ")).contains("time"));
    let message = error(Input { test: "rockport", time: "15:00", ..Default::default() });
    for part in ["heart_rate", "weight", "age", "sex"] {
        assert!(message.contains(part), "{message}");
    }
    assert!(!message.contains("15:20"));
}

/// Where the studies say that a formula is less certain.
#[test]
fn cautions() {
    let noted = |input: Input, part: &str| {
        let r = ok(input);
        assert!(r.notes.iter().any(|n| n.contains(part)), "{part}: {:?}", r.notes);
    };
    noted(Input { age: "22", ..walk("15:00", "130", "70 kg") }, "16 to 23% too much");
    noted(Input { age: "72", ..walk("15:00", "130", "70 kg") }, "less certain at 72");
    noted(walk("9:30", "150", "70 kg"), "If you jogged");
    noted(walk("15:00", "90", "70 kg"), "resting heart rate");
    noted(timed_run("18:01"), "for running");
    noted(Input { sex: "female", ..cooper_run("2400 m") }, "only men");
    noted(Input { age: "53", ..cooper_run("2400 m") }, "aged 17 to 52");
    assert!(ok(timed_run("18:00")).notes.is_empty() && ok(walk("10:00", "110", "80 kg")).notes.is_empty());
    assert!(ok(Input { time: "12:00", age: "52", sex: "male", ..cooper_run("2400 m") }).notes.is_empty());
}

#[test]
fn report() {
    let r = ok(Input { age: "45", sex: "male", ..cooper_run("1.5 miles") });
    assert_eq!(
        r.report(),
        "Estimated VO2 max: 42.7 ml/kg/min (Cooper 12-minute run).\n\
         Typical error about ±5: for roughly two of three people a lab test would give 37.7 to 47.7.\n\
         Fitness: between the 70th and 80th percentile for men aged 40 to 49. With the typical error: 50th to 90th.\n\
         That is 12.2 METs (1 MET = 3.5 ml/kg/min).\n\n\
         Read as: 2414 m in 12 minutes, age 45, male.\n\
         Formula: (distance in m − 504.9) ÷ 44.73\n\
         (2414 − 504.9) ÷ 44.73 = 42.7\n\
         Source: Cooper 1968, JAMA 203:201-204.\n\
         Percentiles: treadmill tests of US adults aged 20 to 89 in the FRIEND registry, Kaminsky et al. 2022, Mayo Clin Proc 97:285-293."
    );
}
