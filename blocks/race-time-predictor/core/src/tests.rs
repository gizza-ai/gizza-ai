use super::*;

fn ok(distance: &str, time: &str, target: &str) -> Answer {
    predict(distance, time, target, EXPONENT).unwrap_or_else(|e| panic!("{distance} | {time} | {target}: {e}"))
}

fn err(distance: &str, time: &str, target: &str) -> String {
    match predict(distance, time, target, EXPONENT) {
        Ok(a) => panic!("{distance} | {time} | {target} was accepted: {}", a.summary),
        Err(e) => e,
    }
}

fn get<'a>(a: &'a Answer, distance: &str) -> &'a Prediction {
    a.predictions.iter().find(|p| p.distance == distance).unwrap_or_else(|| panic!("no {distance}"))
}

fn has_note(a: &Answer, part: &str) {
    assert!(a.notes.iter().any(|n| n.contains(part)), "{part}: {:?}", a.notes);
}

fn seconds(clock: &str) -> i64 {
    clock.split(':').fold(0, |sum, part| sum * 60 + part.parse::<i64>().unwrap())
}

/// Riegel's formula by hand: 50:00 × 2.10975^1.06 = 6619.5 s, 50:00 × 4.2195^1.06 = 13800.9 s.
/// The 45:00 row is the example printed by miniwebtool.com/race-time-predictor/ (read 2027-01-02).
#[test]
fn riegel_known_values() {
    let a = ok("10K", "50:00", "");
    assert_eq!((get(&a, "Half marathon").riegel.time.as_str(), get(&a, "Marathon").riegel.time.as_str()), ("1:50:19", "3:50:01"));
    let a = ok("10 km", "45:00", "");
    assert_eq!((get(&a, "Half marathon").riegel.time.as_str(), get(&a, "Marathon").riegel.time.as_str()), ("1:39:17", "3:27:01"));
    assert_eq!(get(&ok("5K", "20:00", ""), "10K").riegel.time, "41:42");
}

/// Printed VDOT tables. 55: gist.github.com/ayn/2916d0dcd5d8a1d79a10094f5a6cc78e.
/// 50: Daniels' Running Formula, 2nd edition, table 3.1, as quoted on runningahead.com.
/// The printed rows differ by some seconds from the equations, at most 10 here.
#[test]
fn published_vdot_tables() {
    for (score, metres, printed) in [
        (55.0, 1500.0, "4:57"),
        (55.0, MILE, "5:21"),
        (55.0, 3000.0, "10:37"),
        (55.0, 2.0 * MILE, "11:28"),
        (55.0, 5000.0, "18:22"),
        (55.0, 10_000.0, "38:06"),
        (55.0, 15_000.0, "58:33"),
        (55.0, HALF, "1:24:18"),
        (55.0, MARATHON, "2:56:01"),
        (50.0, MILE, "5:50"),
        (50.0, 5000.0, "19:57"),
        (50.0, 10_000.0, "41:21"),
        (50.0, MARATHON, "3:10:49"),
    ] {
        let time = daniels(score, metres);
        let allowed = if metres == MARATHON { 10.0 } else { 2.0 };
        assert!((time - seconds(printed) as f64).abs() <= allowed, "{score} {metres}: {time} {printed}");
        assert!((vdot(metres, seconds(printed) as f64) - score).abs() < 0.1);
    }
}

/// The same equations solved with scipy.optimize.brentq (scipy in /var/tmp/loop-refs).
#[test]
fn daniels_against_scipy() {
    let names = ["1500 m", "1 mile", "3K", "5K", "10K", "15K", "10 miles", "Half marathon", "Marathon", "100 km"];
    for (distance, time, score, expected) in [
        ("10K", "50:00", 40.01, ["6:35", "7:07", "14:02", "24:06", "", "1:17:01", "1:23:02", "1:50:52", "3:49:34", "9:09:27"]),
        ("5K", "20:00", 49.81, ["5:25", "5:51", "11:35", "", "41:28", "1:03:46", "1:08:45", "1:31:50", "3:11:17", "7:40:36"]),
        ("half", "1:45:00", 42.64, ["6:13", "6:43", "13:16", "22:50", "47:22", "1:12:55", "1:18:37", "", "3:37:50", "8:42:10"]),
        ("marathon", "4:00:00", 37.9, ["6:54", "7:28", "14:42", "25:14", "52:22", "1:20:40", "1:26:58", "1:56:06", "", "9:33:42"]),
    ] {
        let a = ok(distance, time, "100 km");
        assert!((a.vdot - score).abs() < 0.006, "{}", a.vdot);
        for (name, time) in names.iter().zip(expected).filter(|(_, t)| !t.is_empty()) {
            assert_eq!(get(&a, name).daniels.time, time, "{distance} {name}");
        }
        assert_eq!(a.predictions.len(), 9);
    }
}

/// The range rule in numpy, with its share of 80.2% of the 6,764 race pairs of Vickers
/// and Vertosick (2016); factory/state/scratch/cal2.py printed these ends.
#[test]
fn range_against_numpy() {
    for (distance, time, expected) in [
        ("10K", "50:00", [("5K", "21:58", "25:22"), ("Half marathon", "1:44:48", "2:01:23"), ("Marathon", "3:47:16", "4:28:17")]),
        ("5K", "20:00", [("10K", "39:23", "45:31"), ("Half marathon", "1:27:14", "1:44:33"), ("Marathon", "3:09:22", "3:51:43")]),
        ("marathon", "4:00:00", [("5K", "20:43", "25:29"), ("10K", "44:44", "52:53"), ("Half marathon", "1:42:38", "1:57:17")]),
    ] {
        let a = ok(distance, time, "");
        for (name, fast, slow) in expected {
            let p = get(&a, name);
            assert_eq!((p.fastest.time.as_str(), p.slowest.time.as_str()), (fast, slow), "{distance} {name}");
        }
    }
}

/// The quartiles in that data: the typical marathon is 5.1% slower than Riegel says from
/// a half marathon and 7.8% from a 5K. Both must be well inside the range.
#[test]
fn range_contains_both_methods_and_grows() {
    for (metres, secs) in [(800.0, 150.0), (5000.0, 1200.0), (HALF, 6300.0), (MARATHON, 14_400.0), (100_000.0, 40_000.0)] {
        let mut before = 0.0;
        for step in 1..200 {
            let to = metres * (1.0 + step as f64 * 0.05);
            let (low, high) = spread(metres, to);
            assert!(low < 1.0 && high > 1.0 && high - low > before - 0.012, "{metres} {to}");
            before = high - low;
            let (down_low, down_high) = spread(to, metres);
            assert!(down_low < 1.0 && down_high > 1.0);
        }
        assert_eq!(spread(metres, metres), (1.0, 1.0));
        assert!(vdot(metres, secs) > 10.0);
    }
    assert!(spread(HALF, MARATHON).1 > 1.051 && spread(5000.0, MARATHON).1 > 1.078);
}

/// World records (World Athletics): all accepted, VDOT 83 to 88.
#[test]
fn records_are_accepted() {
    for (d, t) in [("800 m", "1:40.91"), ("1500 m", "3:26.00"), ("mile", "3:43.13"), ("5K", "12:35.36"), ("10K", "26:11.00"), ("half", "57:31"), ("marathon", "2:00:35")] {
        let a = ok(d, t, "");
        assert!((83.0..88.0).contains(&a.vdot), "{d} {}", a.vdot);
    }
}

#[test]
fn pace() {
    // 50:00 for 10 km is 5:00/km; × 1.609344 is 8:02.8 a mile. 3:30:00 marathon: 4:59/km, 8:01/mi.
    let a = ok("10 km", "50:00", "");
    assert_eq!((a.per_km.as_str(), a.per_mile.as_str()), ("5:00", "8:03"));
    let a = ok("marathon", "3:30:00", "");
    assert_eq!((a.per_km.as_str(), a.per_mile.as_str()), ("4:59", "8:01"));
    let p = get(&a, "10K");
    assert_eq!(seconds(&p.riegel.per_km), (p.riegel.seconds as f64 / 10.0).round() as i64);
}

#[test]
fn distances() {
    for (text, label, metres) in [
        ("5k", "5K", 5000.0), ("5 KM", "5K", 5000.0), ("5000m", "5K", 5000.0), ("5,000 m", "5K", 5000.0), ("5.000 m", "5K", 5000.0),
        ("10 000 m", "10K", 10_000.0), ("13.1mi", "Half marathon", HALF), ("1,500m", "1500 m", 1500.0), ("9.3 mi", "15K", 15_000.0), ("1.61 km", "1 mile", MILE), ("1.6 km", "1.6 km", 1600.0), ("10-mile", "10 miles", 10.0 * MILE), ("10 mi.", "10 miles", 10.0 * MILE), ("10 miler", "10 miles", 10.0 * MILE),
        ("1760 yards", "1 mile", MILE), ("Mile", "1 mile", MILE), ("1 mile", "1 mile", MILE), ("1.5 km", "1500 m", 1500.0), ("1,500 m", "1500 m", 1500.0),
        ("HM", "Half marathon", HALF), ("half", "Half marathon", HALF), ("Half-Marathon", "Half marathon", HALF), ("half marathon race", "Half marathon", HALF),
        ("13.1", "Half marathon", HALF), ("13,1 mi", "Half marathon", HALF), ("13.1 miles", "Half marathon", HALF), ("21.1 km", "Half marathon", HALF), ("21k", "Half marathon", HALF), ("21,0975 km", "Half marathon", HALF), ("21.0975", "Half marathon", HALF),
        ("26.2", "Marathon", MARATHON), ("26.2 mi", "Marathon", MARATHON), ("42.2", "Marathon", MARATHON), ("42 km", "Marathon", MARATHON), ("42,195 km", "Marathon", MARATHON), ("42,195 m", "Marathon", MARATHON), ("42.195", "Marathon", MARATHON),
        ("3.1 mi", "5K", 5000.0), ("6.2 miles", "10K", 10_000.0), ("10K (6.2 mi)", "10K", 10_000.0), ("Half marathon (21.0975 km)", "Half marathon", HALF),
        ("21000 m", "21000 m", 21_000.0), ("21082 m", "21082 m", 21_082.0), ("1609 m", "1609 m", 1609.0), ("12.5 km", "12.5 km", 12_500.0), ("7,5 km", "7.5 km", 7500.0),
        ("800 m", "800 m", 800.0), ("100K", "100 km", 100_000.0), ("50 miles", "50 mi", 50.0 * MILE), ("１０ km", "10K", 10_000.0), ("3000", "3K", 3000.0),
    ] {
        let d = parse::distance("distance", text, &mut Vec::new()).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(d.label, label, "{text}");
        assert!((d.metres - metres).abs() < 0.05, "{text}: {}", d.metres);
    }
}

/// Notes appear where the text has another reading, and not for ordinary input.
#[test]
fn distance_notes() {
    for (text, part) in [
        ("13.1", "was read as half marathon, 21.0975 km"), ("13.1 mi", "For exactly 13.1 mi write 21082 m"), ("26.2", "was read as marathon, 42.195 km"), ("42 km", "For exactly 42 km write 42000 m"),
        ("3.1 mi", "was read as 5K, 5 km"), ("1,500 m", "was read as 1500 m"), ("42,195 km", "was read as 42.195 km"), ("5.000 m", "was read as 5000 m"), ("5000", "has no unit and was read as 5000 m"), ("2000,000 m", "was read as 2000 m"),
    ] {
        let mut notes = Vec::new();
        parse::distance("distance", text, &mut notes).unwrap();
        assert!(notes.len() == 1 && notes[0].contains(part), "{text}: {notes:?}");
    }
    for text in ["10K", "10 mi", "1500 m", "42.195 km", "21.0975 km", "half", "1 mile", "12.5 km", "1609 m", "21098 m", "1.609344 km"] {
        let mut notes = Vec::new();
        parse::distance("distance", text, &mut notes).unwrap();
        assert!(notes.is_empty(), "{text}: {notes:?}");
    }
}

#[test]
fn distance_errors() {
    for (text, part) in [
        ("", "is missing"), ("10", "Write 10 km or 10 mi"), ("10M", "could be miles or metres"), ("M", "could be marathon, mile or metres"), ("80", "Write 80 km."),
        ("5k, 10k", "one distance"), ("5 km 10 km", "one distance"), ("5-10 km", "one distance"), ("1-500 m", "one distance"), ("about 5 km", "one distance"), ("5 km hilly", "one distance"), ("5 mm", "one distance"), ("5 Mm", "one distance"),
        ("10K in 50:00", "contains a time"), ("50:00", "contains a time"), ("10K (5 mi)", "two different distances"), ("10K (easy)", "could not be read"), ("10K (", "could not be read"), ("(10K)", "could not be read"), ("((10K)", "could not be read"),
        ("-5 km", "above 0"), ("0 km", "above 0"), ("400 m", "from 800 m to 100 km"), ("10 m", "write mi for miles"), ("100 miles", "from 800 m to 100 km"), ("500", "such as 1500 m"), ("1e400 km", "could not be read"),
        ("ééééé", "could not be read"), ("半程", "could not be read"), ("10 км", "could not be read"), ("½", "could not be read"), ("10 km\n50:00", "contains a time"), ("distance\n10 km", "one distance"), ("10.000", "Write 10.000 km"),
    ] {
        let e = err(text, "50:00", "");
        assert!(e.starts_with("distance: ") && e.contains(part), "{text}: {e}");
    }
    assert!(err(&"9".repeat(61), "50:00", "").contains("at most 60 characters"));
    assert!(err("10K", "50:00", "10").starts_with("target: "));
    assert!(err("10K", "50:00", "10 km").contains("same as the distance"));
    assert!(err("10K", "50:00", "50:00").contains("contains a time"));
}

/// Two readings of a time are always 60 times apart, so at most one is possible.
#[test]
fn times() {
    for (distance, text, shown) in [
        ("10K", "50:00", "50:00"), ("marathon", "3:45", "3:45:00"), ("mile", "3:45", "3:45"), ("half", "1:50", "1:50:00"), ("half", "1:50:19", "1:50:19"), ("10K", "0:50:00", "50:00"), ("10K", "00:50:00", "50:00"), ("half", "110:19", "1:50:19"),
        ("10K", "45.30", "45:30"), ("10K", "45,30", "45:30"), ("half", "1.50.19", "1:50:19"), ("marathon", "3.45", "3:45:00"), ("half", "1:50.19", "1:50:19"), ("mile", "4:45.20", "4:45.2"), ("mile", "4.45.20", "4:45.2"), ("mile", "4:45,2", "4:45.2"),
        ("10K", "50", "50:00"), ("marathon", "4", "4:00:00"), ("half", "90", "1:30:00"), ("10K", "50 min", "50:00"), ("10K", "50min", "50:00"), ("10K", "50:00 min", "50:00"), ("half", "1:50 h", "1:50:00"), ("half", "1:50:19 h", "1:50:19"),
        ("half", "1h50", "1:50:00"), ("half", "1 h 50 min 19 s", "1:50:19"), ("half", "1h50m19s", "1:50:19"), ("half", "1 hour and 50 minutes", "1:50:00"), ("half", "1 hour, 50 minutes, 19 seconds", "1:50:19"), ("10K", "50'30\"", "50:30"), ("10K", "50′30″", "50:30"), ("10K", "50'30''", "50:30"), ("10K", "50'30", "50:30"), ("10K", "50m30", "50:30"),
        ("half", "1.5 h", "1:30:00"), ("half", "1,5 hours", "1:30:00"), ("10K", "45.5 min", "45:30"), ("10K", "3000 s", "50:00"), ("10K", "3,000 s", "50:00"), ("10K", "3.000 s", "50:00"), ("800 m", "150.25 s", "2:30.25"), ("half", "110 min", "1:50:00"), ("10K", " 50：00 ", "50:00"), ("half", "1 : 50 : 19", "1:50:19"), ("half", "1h 50", "1:50:00"), ("10K", "50 MIN", "50:00"), ("half", "1H50M", "1:50:00"),
    ] {
        assert_eq!(ok(distance, text, "").time, shown, "{distance} {text}");
    }
}

#[test]
fn time_notes() {
    for (distance, text, part) in [
        ("marathon", "3:45", "was read as 3 h 45 min, because 3 min 45 s is not possible for marathon"),
        ("10K", "45.30", "was read as 45 min 30 s. For 45.30 minutes as a decimal number write 0:45:18"),
        ("marathon", "3.45", "was read as 3 h 45 min. For 3.45 hours as a decimal number write 3:27:00"),
        ("half", "1:50.19", "was read as 1 h 50 min 19 s, because 1 min 50.19 s is not possible"),
        ("half", "1.50.19", "was read as 1 h 50 min 19 s"),
        ("10K", "50", "has no unit and was read as 50 min"),
        ("marathon", "4", "was read as 4 h"),
        ("10K", "3,000 s", "was read as 3000 s"),
    ] {
        has_note(&ok(distance, text, ""), part);
    }
    for (distance, text) in [("10K", "50:00"), ("mile", "3:45"), ("half", "1:50:19"), ("10K", "50 min"), ("half", "1.5 h"), ("mile", "4:45.20")] {
        let a = ok(distance, text, "");
        assert!(!a.notes.iter().any(|n| n.starts_with("time: ")), "{text}: {:?}", a.notes);
    }
    assert_eq!(ok("10K", "50:00", "").time_read_as, "50 min");
    assert_eq!(ok("mile", "4:45.20", "").time_read_as, "4 min 45.2 s");
}

#[test]
fn time_errors() {
    for (distance, text, part) in [
        ("10K", "", "is missing"), ("10K", "10:00", "10 min would be 60 km/h, faster than any runner; 10 h would be 1 km/h"), ("10K", "50:00:00", "50 h would be 0.2 km/h"), ("10K", "0:00", "above 0"), ("10K", "0", "above 0"), ("10K", "-50:00", "negative"),
        ("10K", "5:00/km", "looks like a pace"), ("10K", "45.5", "Write it with colons"), ("10K", "45.75", "Write it with colons"), ("10K", "45.30 min", "could be 0:45:30 or 0:45:18"), ("half", "1.30 h", "could be 1:30:00 or 1:18:00"),
        ("half", "105", "Write 105 min or 1:05:00"), ("10K", "3000", "Write 3000 s or 0:30:00"), ("10K", "4530", "4530 s or 0:45:30"), ("half", "15019", "1:50:19"), ("10K", "123456", "too long"),
        ("10K", "50:0", "two digits"), ("10K", "50:60", "two digits"), ("10K", "1:2:3", "two digits"), ("10K", "1:00:00:00", "two digits"), ("10K", ":50", "two digits"), ("10K", "50:", "two digits"), ("10K", "50:00.", "two digits"),
        ("10K", "50:00 s", "could not be read"), ("10K", "50:00 (PB)", "could not be read"), ("10K", "about 50:00", "could not be read"), ("10K", "50:00 51:00", "could not be read"), ("10K", "1h 75min", "could not be read"), ("10K", "30 min 1 h", "could not be read"), ("half", "1.5 h 20 min", "could not be read"), ("10K", "50 min 49 min", "could not be read"), ("10K", "fifty", "could not be read"), ("10K", "50 mni", "could not be read"), ("10K", "time\n50:00", "could not be read"), ("10K", "Time: 50:00", "could not be read"), ("10K", "10 50:00", "could not be read"), ("10K", "50é", "could not be read"), ("10K", "5️⃣0", "could not be read"),
        ("marathon", "20:00", "below the limit of 3 km/h"), ("half", "10 min", "faster than any runner"),
    ] {
        let e = err(distance, text, "");
        assert!(e.starts_with("time: ") && e.contains(part), "{distance} {text}: {e}");
    }
    assert!(err("10K", &"5".repeat(5000), "").contains("at most 60 characters"));
}

/// The advice in an error works when it is followed.
#[test]
fn advice_works() {
    for (distance, time) in [("half", "105 min"), ("half", "1:05:00"), ("10K", "3000 s"), ("10K", "0:30:00"), ("10K", "0:45:18"), ("10K", "0:45:30"), ("half", "1:18:00"), ("10K", "0:50:00"), ("10 km", "50:00"), ("10 mi", "1:20:00"), ("21082 m", "1:50:00"), ("80 km", "8:00:00"), ("42000 m", "3:45")] {
        assert!(!ok(distance, time, "").notes.iter().any(|n| n.contains("was read as") && !n.contains("because")), "{distance} {time}");
    }
}

#[test]
fn exponents() {
    assert_eq!(exponent(""), Ok(1.06));
    assert_eq!(exponent("1,08"), Ok(1.08));
    for bad in ["0", "0.99", "1.26", "-1.06", "1,060", "106", "NaN", "inf", "x", "1e400"] {
        assert!(exponent(bad).unwrap_err().contains("1.06"), "{bad}");
    }
    assert!(predict("10K", "50:00", "", f64::NAN).is_err());
    // An exponent of 1 is the same pace: 50:00 × 4.2195 = 3:30:58.5.
    let a = predict("10K", "50:00", "", 1.0).unwrap();
    assert_eq!((get(&a, "Marathon").riegel.seconds, get(&a, "Marathon").riegel.per_km.as_str()), (12_659, "5:00"));
    has_note(&a, "You changed the exponent from 1.06 to 1");
    has_note(&predict("5K", "12:40", "", 1.0).unwrap(), "faster than any runner for:");
}

#[test]
fn method_limits() {
    let has = |a: &Answer, part: &str| a.notes.iter().any(|n| n.contains(part));
    let a = ok("5K", "20:00", "");
    assert!(has(&a, "too optimistic") && !has(&a, "Riegel fitted") && !has(&a, "Longer than") && !has(&a, "VDOT 30"));
    let a = ok("marathon", "3:30:00", "");
    assert!(a.notes.is_empty(), "{:?}", a.notes);
    let a = ok("marathon", "4:30:00", "50 km");
    assert!(!has(&a, "too optimistic") && has(&a, "Longer than a marathon: 50 km.") && has(&a, "less certain: your race, 50 km."));
    assert!(has(&ok("5K", "40:00", ""), "covers VDOT 30 to 85"));
    assert!(has(&ok("100 km", "10:00:00", ""), "Longer than a marathon: your race."));
    assert!(has(&ok("800 m", "2:10", ""), "less certain: your race."));
}

#[test]
fn report_and_target() {
    let a = ok("10K", "50:00", "");
    let text = a.report();
    assert!(text.starts_with("From 10K in 50:00: half marathon 1:50:19 (Riegel) or 1:50:52 (Daniels-Gilbert), marathon 3:50:01 (Riegel) or 3:49:34 (Daniels-Gilbert)\n"), "{text}");
    assert!(text.contains("\nMarathon      3:50:01 3:49:34 3:47:16-4:28:17\n"), "{text}");
    assert!(text.contains("Your race: 10K in 50:00 (50 min)\nPace: 5:00/km, 8:03/mi\nVDOT: 40.01\n"), "{text}");
    let a = ok("marathon", "4:00:00", "");
    assert!(a.summary.contains(" 10K ") && a.summary.contains("half marathon"), "{}", a.summary);
    let a = ok("10K", "50:00", "12.5 km");
    assert_eq!((a.predictions.len(), a.target.as_ref().unwrap().distance.as_str()), (9, "12.5 km"));
    assert!(a.summary.contains(": 12.5 km ") && a.summary.contains("likely between"), "{}", a.summary);
    assert!(a.predictions.windows(2).all(|w| w[0].metres < w[1].metres));
    // A target that is in the list anyway is not listed twice.
    assert_eq!(ok("10K", "50:00", "marathon").predictions.len(), 8);
}

/// Every accepted race gives sensible numbers in every row.
#[test]
fn whole_domain() {
    for metres in [800.0, 1500.0, 5000.0, HALF, MARATHON, 100_000.0] {
        for target in ["800 m", "100 km"] {
            for exponent in [1.0, 1.06, 1.25] {
                for kmh in [3.01, 5.0, 10.0, 15.0] {
                    let Ok(a) = predict(&format!("{metres} m"), &format!("{} s", (metres / kmh * 3.6).round()), target, exponent) else {
                        assert!(target == "800 m" && metres == 800.0 || target == "100 km" && metres == 100_000.0);
                        continue;
                    };
                    for p in &a.predictions {
                        assert!(p.fastest.seconds > 0 && p.fastest.seconds <= p.riegel.seconds.min(p.daniels.seconds) && p.slowest.seconds >= p.riegel.seconds.max(p.daniels.seconds), "{a:?}");
                        // The solution has the same VDOT; the whole seconds cost up to 0.3.
                        assert!((vdot(p.metres, p.daniels.seconds as f64) - a.vdot).abs() < 0.3, "{a:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn limit_in_metres_and_note_for_a_comma() {
    assert!(ok("100000", "10:00:00", "").notes.iter().any(|n| n.contains("has no unit")));
    for distance in ["100001", "100001 m", "100.1 km"] {
        assert!(predict(distance, "10:00:00", "", EXPONENT).is_err(), "{distance}");
    }
    assert!(ok("10 km", "45,5 min", "").notes.iter().any(|n| n.contains("\"45,5 min\" was read as 45 min 30 s")), "{:?}", ok("10 km", "45,5 min", "").notes);
}
