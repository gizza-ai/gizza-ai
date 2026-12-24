use super::*;

fn calc(distance: &str, time: &str, pace: &str) -> Answer {
    calculate(distance, time, pace, "auto").unwrap_or_else(|e| panic!("{distance:?} {time:?} {pace:?}: {e}"))
}

fn error(distance: &str, time: &str, pace: &str) -> String {
    match calculate(distance, time, pace, "auto") {
        Ok(a) => panic!("{distance:?} {time:?} {pace:?} gave {}", report(&a)),
        Err(e) => e,
    }
}

fn time(a: &Answer) -> &str {
    &a.time.as_ref().unwrap().0
}

fn km(a: &Answer) -> f64 {
    a.distance.as_ref().unwrap().km
}

fn split(a: &Answer, label: &str) -> String {
    a.splits.as_ref().unwrap().rows.iter().find(|r| r.distance == label).unwrap_or_else(|| panic!("no {label}")).time.clone()
}

fn race(a: &Answer, name: &str) -> String {
    a.races.iter().find(|r| r.distance == name).unwrap().time.clone()
}

// ---- Known answers from published tables (all read 2026-12-23) ----

/// https://marathonhandbook.com/marathon-pace-chart-km/ : finish, per km, per mile, 5K, 10K,
/// 15K, 20K, half, 25K, 30K, 35K, 40K. https://the5krunner.com marathon pace chart prints the
/// same values for 3:00, 3:30 and 4:00.
#[test]
fn marathon_chart() {
    for (finish, per_km, per_mile, five_k, half, rest) in [
        ("3:00:00", "4:16", "6:52", "21:20", "1:30:00", ["42:40", "1:03:59", "1:25:19", "1:46:39", "2:07:59", "2:29:18", "2:50:38"]),
        ("3:30:00", "4:59", "8:01", "24:53", "1:45:00", ["49:46", "1:14:39", "1:39:32", "2:04:25", "2:29:18", "2:54:11", "3:19:05"]),
        ("3:31:00", "5:00", "8:03", "25:00", "1:45:30", ["50:00", "1:15:01", "1:40:01", "2:05:01", "2:30:01", "2:55:01", "3:20:01"]),
        ("4:00:00", "5:41", "9:09", "28:26", "2:00:00", ["56:53", "1:25:19", "1:53:45", "2:22:12", "2:50:38", "3:19:05", "3:47:31"]),
    ] {
        let a = calculate("marathon", finish, "", "5km").unwrap();
        assert_eq!((a.pace_per_km.as_str(), a.pace_per_mile.as_str()), (per_km, per_mile), "{finish}");
        assert_eq!((race(&a, "5K"), race(&a, "Half marathon")), (five_k.into(), half.into()), "{finish}");
        for (i, expected) in rest.iter().enumerate() {
            assert_eq!(split(&a, &format!("{} km", 10 + 5 * i)), *expected, "{finish}");
        }
        assert_eq!(split(&a, "42.195 km"), finish);
    }
}

/// https://runbundle.com/tools/pace-tables/marathon-pace-chart : 4:59:00 is 11:24 per mile.
#[test]
fn runbundle_chart() {
    let a = calc("marathon", "4:59:00", "");
    assert_eq!(a.pace_per_mile, "11:24");
    assert_eq!([race(&a, "5K"), race(&a, "10K"), race(&a, "Half marathon")], ["35:26", "1:10:52", "2:29:30"]);
}

/// https://www.strava.com/running-pace-calculator : finish times at 11:00 to 13:00 per mile.
#[test]
fn strava_table() {
    let paces = ["11:00/mi", "11:30/mi", "12:00/mi", "12:30/mi", "13:00/mi"];
    for (distance, times) in [
        ("5k", ["34:11", "35:44", "37:17", "38:50", "40:23"]),
        ("10k", ["1:08:21", "1:11:27", "1:14:34", "1:17:40", "1:20:47"]),
        ("half marathon", ["2:24:12", "2:30:45", "2:37:19", "2:43:52", "2:50:25"]),
        ("marathon", ["4:48:24", "5:01:31", "5:14:38", "5:27:44", "5:40:51"]),
        ("50k", ["5:41:45", "5:57:17", "6:12:49", "6:28:21", "6:43:53"]),
        ("13 mi", ["2:23:00", "2:29:30", "2:36:00", "2:42:30", "2:49:00"]),
        ("5 miles", ["55:00", "57:30", "1:00:00", "1:02:30", "1:05:00"]),
    ] {
        for (pace, expected) in paces.iter().zip(times) {
            assert_eq!(time(&calc(distance, "", pace)), expected, "{distance} at {pace}");
        }
    }
}

/// https://www.calculator.net/pace-calculator.html prints the paces of the men's world records.
/// The record times are from World Athletics: 1:40.91, 3:26.00 and 3:43.13.
#[test]
fn world_record_paces() {
    for (distance, t, per_km, per_mile) in
        [("800 m", "1:40.91", "2:06", "3:23"), ("1500 m", "3:26.00", "2:17", "3:41"), ("1 mile", "3:43.13", "2:19", "3:43")]
    {
        let a = calc(distance, t, "");
        assert_eq!((a.pace_per_km.as_str(), a.pace_per_mile.as_str()), (per_km, per_mile), "{distance}");
    }
}

/// https://www.omnicalculator.com/sports/running-pace : a marathon in 3 hours is 0.25595 s per metre.
#[test]
fn omni_seconds_per_metre() {
    assert_eq!(calc("marathon", "3 hours", "").seconds_per_km, 255.95);
}

/// NIST SP 811: 1 mi/h = 0.44704 m/s and 1 km/h = 1/3.6 m/s, exactly.
#[test]
fn speed_conversions() {
    let a = calc("", "", "10 mph");
    assert_eq!((a.solved_for, a.mps, a.kmh, a.mph), ("conversion", 4.47, 16.09, 10.0));
    assert_eq!((a.pace_per_mile.as_str(), a.pace_per_km.as_str()), ("6:00", "3:44"));
    let a = calc("", "", "12 km/h");
    assert_eq!((a.pace_per_km.as_str(), a.pace_per_mile.as_str(), a.mps, a.pace_per_400m.as_str()), ("5:00", "8:03", 3.33, "2:00"));
    assert!(a.time.is_none() && a.distance.is_none() && a.splits.is_none());
}

/// Expected values from Python 3 `fractions.Fraction` with mile = 1609.344 m, halves up.
#[test]
fn python_fractions() {
    for (d, t, per_km, per_mile, kmh, marathon) in [
        ("45.445 km", "3:07:17", "4:07", "6:38", 14.56, "2:53:53"),
        ("88.319 mi", "7:39:36", "3:14", "5:12", 18.56, "2:16:26"),
        ("73.239 km", "4:26:17", "3:38", "5:51", 16.5, "2:33:25"),
        ("79.387 mi", "7:04:13", "3:19", "5:21", 18.07, "2:20:06"),
        ("69.51 km", "5:23:14", "4:39", "7:29", 12.9, "3:16:13"),
        ("14.265 mi", "2:30:12", "6:33", "10:32", 9.17, "4:36:04"),
        ("12.156 km", "0:59:24", "4:53", "7:52", 12.28, "3:26:11"),
        ("75.226 mi", "13:00:53", "6:27", "10:23", 9.3, "4:32:10"),
        ("77.115 km", "4:59:35", "3:53", "6:15", 15.44, "2:43:55"),
        ("85.657 mi", "18:48:23", "8:11", "13:10", 7.33, "5:45:23"),
        ("11.108 km", "1:26:23", "7:47", "12:31", 7.72, "5:28:08"),
        ("54.993 mi", "4:47:45", "3:15", "5:14", 18.45, "2:17:11"),
    ] {
        let a = calc(d, t, "");
        assert_eq!((a.pace_per_km.as_str(), a.pace_per_mile.as_str(), a.kmh, race(&a, "Marathon").as_str()), (per_km, per_mile, kmh, marathon), "{d} {t}");
    }
    for (t, p, distance) in [
        ("3:07:17", "4:07/km", 45.4939),
        ("7:39:36", "3:14/mi", 228.7591),
        ("4:26:17", "3:38/km", 73.289),
        ("7:04:13", "3:19/mi", 205.8424),
        ("5:23:14", "4:39/km", 69.5125),
        ("2:30:12", "6:32/mi", 36.9985),
        ("0:59:24", "4:53/km", 12.1638),
        ("13:00:53", "6:27/mi", 194.8387),
        ("4:59:35", "3:53/km", 77.1459),
        ("18:48:23", "8:11/mi", 221.9092),
        ("1:26:23", "7:45/km", 11.1462),
        ("4:47:45", "3:15/mi", 142.4888),
    ] {
        assert_eq!(km(&calc("", t, p)), distance, "{t} {p}");
    }
}

// ---- Behaviour ----

#[test]
fn distance_from_time_and_pace() {
    // 45 min / 5 min per km = 9 km; 1 h at 7.5 mph = 7.5 mi.
    let a = calc("", "45:00", "5:00/km");
    assert_eq!((a.solved_for, km(&a), time(&a)), ("distance", 9.0, "45:00"));
    assert_eq!(a.splits.unwrap().rows.len(), 9);
    let a = calc("", "1:00:00", "7.5 mph");
    assert_eq!(a.distance.unwrap().text, "7.5 mi");
    let rows = a.splits.unwrap().rows;
    assert_eq!((rows[0].distance.as_str(), rows[0].time.as_str(), rows[7].distance.as_str(), rows[7].time.as_str()), ("1 mi", "8:00", "7.5 mi", "1:00:00"));
}

#[test]
fn accepted_forms() {
    for d in ["10 km", "10k", "10K", "10 KM", "10.0 kilometres", "10000 m", "10,000 m", "10 000 m", "10\u{a0}000 m", "10.000 m", "9 km 1000 m", " 10km "] {
        assert_eq!(km(&calc(d, "50:00", "")), 10.0, "{d}");
    }
    for (d, expected) in [("Half-Marathon", 21.0975), ("half", 21.0975), ("26 miles 385 yards", 42.195), ("5,5 km", 5.5), (".5 mi", 0.8047), ("mile", 1.6093), ("440 yd", 0.4023)] {
        assert_eq!(km(&calc(d, "", "5:00/km")), expected, "{d}");
    }
    for t in ["50:00", "0:50:00", "50 min", "50m", "50'", "3000 s", "50:00 min", "0:50 h"] {
        assert_eq!(time(&calc("10 km", t, "")), "50:00", "{t}");
    }
    for t in ["1:45:30", "1h45m30s", "1 h 45 min 30 s", "1 hour, 45 min, 30 sec", "105:30", "105'30\"", "105′30″", "105min30"] {
        assert_eq!(time(&calc("half", t, "")), "1:45:30", "{t}");
    }
    assert_eq!(time(&calc("half", "1h30", "")), "1:30:00");
    for p in ["5:00/km", "5:00 min/km", "5:00 /km", "5 min/km", "5'00\"/km", "5:00 per km", "5 min per kilometre", "0:05:00/km", "12 km/h", "12kph", "12 kmh", "12 km per hour", "200 m/min", "2:00/400m", "120 s / 400 m", "5:00 km", "5 minute km"] {
        assert_eq!(time(&calc("10 km", "", p)), "50:00", "{p}");
    }
    assert_eq!(calc("", "", "8 min mile").pace_per_mile, "8:00");
}

#[test]
fn short_runs_show_hundredths() {
    // 52.5 s per 400 m is 1:45 for 800 m.
    let a = calc("800 m", "1:45", "");
    assert_eq!((split(&a, "400 m").as_str(), split(&a, "800 m").as_str(), a.pace_per_400m.as_str()), ("0:52.5", "1:45", "0:52.5"));
    assert_eq!(time(&calc("100 m", "9.58 s", "")), "0:09.58");
    assert_eq!(time(&calc("5 km", "15:00.05", "")), "15:00.05");
    assert_eq!(clock(59_600, 1, 0), "1:00");
    assert_eq!(clock(3_599_500, 1, 0), "1:00:00");
}

#[test]
fn splits() {
    let every = |d: &str, s: &str| calculate(d, "", "5:00/km", s).map(|a| a.splits.map(|s| (s.every, s.rows.len())));
    for (d, s, expected) in [
        ("marathon", "", ("1 km", 43)),
        ("10 mi", "auto", ("1 mi", 10)),
        ("2.9 km", "auto", ("400 m", 8)),
        ("3 km", "auto", ("1 km", 3)),
        ("100 km", "auto", ("1 km", 100)),
        ("100.5 km", "auto", ("5 km", 21)),
        ("5000 km", "auto", ("50 km", 100)),
        ("10 km", "5 MI", ("5 mi", 2)),
        ("100 km", "200m", ("200 m", 500)),
    ] {
        assert_eq!(every(d, s).unwrap().unwrap(), (expected.0.to_string(), expected.1), "{d} {s}");
    }
    assert_eq!(every("10 km", "none").unwrap(), None);
    assert!(every("100.1 km", "200m").unwrap_err().contains("501 splits; the limit is 500"));
    assert!(every("10 km", "3km").unwrap_err().contains("splits must be one of auto, none, 200m"));
    for name in SPLITS {
        assert!(every("10 km", name).is_ok(), "{name}");
    }
}

#[test]
fn rounded_pace_is_explained() {
    // 341 s × 42.195 = 14388.5 s = 3:59:48 (half up 3:59:48.495).
    assert_eq!(calc("marathon", "4:00:00", "").notes, ["The pace is rounded to whole seconds. At exactly 5:41 per km the time would be 3:59:48."]);
    assert!(calc("10 km", "50:00", "").notes.is_empty());
}

#[test]
fn full_report() {
    assert_eq!(
        report(&calculate("10 km", "50:00", "", "5km").unwrap()),
        "Pace: 5:00 per km = 8:03 per mile\nTime: 50:00\nDistance: 10 km = 6.2137 mi\nSpeed: 12 km/h = 7.46 mph = 3.33 m/s\n400 m lap: 2:00\n\n\
         Even splits, 25:00 per 5 km:\n5 km   25:00\n10 km  50:00\n\n\
         The same pace over other distances (not a race prediction):\n1 km              5:00\n1 mile            8:03\n5K               25:00\n10K              50:00\nHalf marathon  1:45:29\nMarathon       3:30:59"
    );
}

#[test]
fn all_three_must_agree() {
    // The published 4:00:00 marathon paces are rounded: 5:41 per km and 9:09 per mile.
    for pace in ["5:41/km", "9:09/mi", "10.55 km/h"] {
        let a = calc("marathon", "4:00:00", pace);
        assert_eq!((a.solved_for, a.seconds_per_km), ("pace", 341.27), "{pace}");
        assert!(a.notes.iter().any(|n| n.contains("time and pace agree")), "{pace}");
    }
    for pace in ["5:40/km", "5:42/km", "5:41/mi"] {
        assert!(error("marathon", "4:00:00", pace).contains("do not agree"), "{pace}");
    }
}

// ---- Inputs a person can mean in two ways ----

#[test]
fn ambiguous_input_is_rejected() {
    for (d, t, p, message) in [
        ("10", "50:00", "", "Write 10 km or 10 mi"),
        ("3,100 miles", "", "5:00/km", "could be 3.1 mi or 3100 mi"),
        ("100.000 m", "", "5:00/km", "could be 100 m or 100000 m"),
        ("10M", "1:10:00", "", "could be miles or metres"),
        ("10 m", "1:10:00", "", "write mi for miles"),
        ("10 km", "45", "", "Write 45 min or 45 s"),
        ("1 km", "1:00", "", "could be 1 min or 1 h. Write 0:01:00 or 1:00:00"),
        ("", "3:45", "5:00/km", "could be 3 min 45 s or 3 h 45 min. Write 0:03:45 or 3:45:00"),
        ("10 km", "5:3", "", "two digits after each colon"),
        ("10 km", "1.30 h", "", "could be 1:30:00 or 1:18:00"),
        ("10 km", "1,500 s", "", "Write 1.500 or 1500"),
        ("10 km", "", "5:00", "could be per km or per mile. Write 5:00/km or 5:00/mi"),
        ("10 km", "", "5.30 min/km", "could be 5:30 or 5:18"),
        ("10 km", "", "8:00/m", "m could be mile or metre"),
        ("10 km", "", "10 m/h", "miles or metres per hour"),
        ("10 km", "", "5/km", "needs a unit"),
        ("10 km", "", "12", "needs a unit"),
        ("10 km", "50:00", "5:10/km", "at 5:10/km this distance takes 51:40, not 50:00. Leave out the one"),
    ] {
        let e = error(d, t, p);
        assert!(e.contains(message), "{d:?} {t:?} {p:?}: {e}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    let noted = |a: &Answer, text: &str| assert!(a.notes.iter().any(|n| n.contains(text)), "{text}: {:?}", a.notes);
    let a = calc("marathon", "3:45", "");
    assert_eq!((time(&a), a.pace_per_km.as_str()), ("3:45:00", "5:20"));
    noted(&a, "read as 3 h 45 min, because 3 min 45 s is too fast");
    // The same text is minutes for a short run.
    assert_eq!(time(&calc("1 km", "3:45", "")), "3:45");
    let a = calc("", "12:30", "5:00/km");
    assert_eq!(km(&a), 2.5);
    noted(&a, "read as 12 min 30 s. Write 12:30:00 for 12 h 30 min");
    for (d, expected, note) in [
        ("42,195 km", 42.195, "read as 42.195 km"),
        ("42,195 m", 42.195, "read as 42195 m"),
        ("1.500 m", 1.5, "read as 1500 m"),
        ("1 500 m", 1.5, "read as 1500 m"),
        ("100 m", 0.1, "Write 100 mi for miles"),
        ("26.2 miles", 42.1648, "Write marathon for the race distance of 42.195 km"),
        ("21k", 21.0, "Write half marathon"),
    ] {
        let a = calc(d, "", "5:00/km");
        assert_eq!(km(&a), expected, "{d}");
        noted(&a, note);
    }
    let a = calc("10 km", "", "5.5 min/km");
    assert_eq!(time(&a), "55:00");
    noted(&a, "decimal number, which is 5:30");
    noted(&calc("100 m", "7 s", ""), "faster than any runner");
}

#[test]
fn bad_input_is_rejected() {
    for (d, t, p, message) in [
        ("", "", "", "Enter two of"),
        ("10 km", " ", "", "Also enter the time"),
        ("", "50:00", "", "Also enter the distance"),
        ("-10 km", "50:00", "", "cannot be negative"),
        ("10 km", "−50:00", "", "cannot be negative"),
        ("0 km", "50:00", "", "above 0"),
        ("10 km", "0:00", "", "above 0"),
        ("10 km", "", "0:00/km", "above 0"),
        ("10 km", "", "0 km/h", "above 0"),
        ("49 m", "0:10", "", "below the limit of 50 m"),
        ("5001 km", "", "5:00/km", "above the limit of 5000 km"),
        ("10 km", "0:01:00", "", "above the limit of 100 km/h"),
        ("5 km", "25:30:45", "", "below the limit of 0.5 km/h"),
        ("10 km", "", "101 km/h", "above the limit"),
        ("5000 km", "", "1:00:00/km", "over the limit of 2000 hours"),
        ("", "2000:00:01", "5:00/km", "at most 2000 hours"),
        ("", "0:00:05", "5:00/km", "must be from 50 m to 5000 km"),
        ("10 km", "50:60", "", "below 60"),
        ("10 km", "", "km", "Could not read the pace"),
        ("10 km", "", "/km", "Could not read the pace"),
        ("10 km", "", "5:00-5:30/km", "Could not read the pace"),
        ("ultra", "", "5:00/km", "Could not read the distance"),
        ("5 laps", "", "5:00/km", "Could not read the distance"),
        ("1/2 mile", "", "5:00/km", "Could not read the distance"),
        ("5 m 3 km", "", "5:00/km", "Could not read the distance"),
        ("１０ km", "50:00", "", "Could not read the distance"),
        ("10 km", "五十分", "", "Could not read the time"),
        ("10 km", "1é", "", "Could not read the time"),
        ("10 km", "", "5:00/ßkm", "Could not read the pace"),
        ("10 km", "", "İ/😀", "Could not read the pace"),
        ("99999999999999999999 km", "", "5:00/km", "Could not read the distance"),
        ("1..5 km", "", "5:00/km", "Could not read the distance"),
        ("5. km", "", "5:00/km", "Could not read the distance"),
        ("10 km", "1:30 pm", "", "Could not read the time"),
        ("10 km", "1h 75m", "", "Could not read the time"),
    ] {
        let e = error(d, t, p);
        assert!(e.contains(message), "{d:?} {t:?} {p:?}: {e}");
    }
    let long = "é".repeat(MAX_CHARS + 1);
    for (d, t, p) in [(long.as_str(), "", "5:00/km"), ("10 km", long.as_str(), ""), ("10 km", "", long.as_str())] {
        assert!(error(d, t, p).contains("at most 100 characters"));
    }
    assert!(calculate("10 km", "50:00", "", &long).is_err());
}
