use super::*;

fn calc(distance: &str, time: &str, pace: &str) -> Answer {
    with(Input { distance, time, pace, ..Input::default() })
}

fn with(i: Input) -> Answer {
    calculate(&i).unwrap_or_else(|e| panic!("{i:?}: {e}"))
}

fn fails(i: Input) -> String {
    match calculate(&i) {
        Ok(a) => panic!("{i:?} gave {}", report(&a)),
        Err(e) => e,
    }
}

fn error(distance: &str, time: &str, pace: &str) -> String {
    fails(Input { distance, time, pace, ..Input::default() })
}

fn css<'a>(time_400: &'a str, time_200: &'a str, pool: &'a str) -> Input<'a> {
    Input { time_400, time_200, pool, ..Input::default() }
}

fn time(a: &Answer) -> &str {
    &a.time.as_ref().unwrap().0
}

fn metres(a: &Answer) -> f64 {
    a.distance.as_ref().unwrap().metres
}

fn noted(a: &Answer, text: &str) {
    assert!(a.notes.iter().any(|n| n.contains(text)), "{text}: {:?}", a.notes);
}

// ---- Known answers from published tables and calculators (all read 2026-12-31) ----

/// U.S. Masters Swimming pace chart, https://www.usms.org/fitness-and-training/fitness-pace-chart :
/// 100, 200, 300, 400, 500, 600, 800, 1000, 1500 and 1650. It drops the half second of the 1650.
#[test]
fn usms_pace_chart() {
    let distances = [100, 200, 300, 400, 500, 600, 800, 1000, 1500, 1650];
    for row in [
        ["1:00", "2:00", "3:00", "4:00", "5:00", "6:00", "8:00", "10:00", "15:00", "16:30"],
        ["1:05", "2:10", "3:15", "4:20", "5:25", "6:30", "8:40", "10:50", "16:15", "17:52"],
        ["1:15", "2:30", "3:45", "5:00", "6:15", "7:30", "10:00", "12:30", "18:45", "20:37"],
        ["1:25", "2:50", "4:15", "5:40", "7:05", "8:30", "11:20", "14:10", "21:15", "23:22"],
        ["1:50", "3:40", "5:30", "7:20", "9:10", "11:00", "14:40", "18:20", "27:30", "30:15"],
        ["2:05", "4:10", "6:15", "8:20", "10:25", "12:30", "16:40", "20:50", "31:15", "34:22"],
        ["2:50", "5:40", "8:30", "11:20", "14:10", "17:00", "22:40", "28:20", "42:30", "46:45"],
    ] {
        for (n, expected) in distances.iter().zip(row) {
            for unit in ["yd", "m"] {
                let (d, p) = (format!("{n} {unit}"), format!("{}/100{unit}", row[0]));
                let a = calc(&d, "", &p);
                assert_eq!(time(&a).trim_end_matches(".5"), expected, "{d} at {p}");
                let back = calc(&d, time(&a), "");
                assert_eq!(if unit == "m" { back.rates.per_100m } else { back.rates.per_100yd }, row[0], "{d}");
            }
        }
    }
}

/// https://getfitcraft.com/tools/swim-pace-calculator , "How long does it take to swim a mile?":
/// 1650 yd, 1760 yd, 1500 m and 1609 m, rounded to whole seconds.
#[test]
fn fitcraft_mile_table() {
    for (pace, yard_mile, full_yd, metric, full_m) in [
        ("1:15", "20:38", "22:00", "18:45", "20:07"),
        ("1:45", "28:53", "30:48", "26:15", "28:10"),
        ("2:15", "37:08", "39:36", "33:45", "36:13"),
        ("2:30", "41:15", "44:00", "37:30", "40:14"),
        ("3:00", "49:30", "52:48", "45:00", "48:17"),
    ] {
        for (d, unit, expected) in [("1650 yd", "yd", yard_mile), ("1 mi", "yd", full_yd), ("1500 m", "m", metric), ("1 mi", "m", full_m)] {
            let seconds = calc(d, "", &format!("{pace}/100{unit}")).time.unwrap().1;
            assert_eq!(clock((seconds * 1000.0).round() as u128, 1, 0), expected, "{d} at {pace}");
        }
    }
}

/// The same page: 1000 yd in 20:00 is 2:00 per 100 yd, 2:11 per 100 m and 30 s per 25 yd;
/// 2:00 per 100 m is 1:50 per 100 yd (whole seconds there, 131.2 and 109.7 s here).
/// https://miniwebtool.com/swimming-pace-calculator/ : 400 m in 6:40 is 1:40.0 per 100 m.
#[test]
fn published_conversions() {
    let a = with(Input { distance: "1000 yd", time: "20:00", pool: "25yd", ..Input::default() });
    assert_eq!((a.rates.per_100yd.as_str(), a.rates.per_100m.as_str(), a.rates.per_length.as_deref()), ("2:00", "2:11.2", Some("0:30")));
    assert_eq!(calc("", "", "2:00/100m").rates.per_100yd, "1:49.7");
    assert_eq!(calc("400 m", "6:40", "").rates.per_100m, "1:40");
}

/// Published CSS examples.
#[test]
fn css_examples() {
    for (t400, t200, pool, expected) in [
        // usms.org "How to Train With Critical Swim Speed Intervals": 5:05 and 2:25 for yards.
        ("5:05", "2:25", "25yd", "1:20"),
        // getfitcraft.com: a 400 in 7:00 and a 200 in 3:20 give (420 - 200) / 2 = 110 s.
        ("7:00", "3:20", "25yd", "1:50"),
        // "CSS Training Explained" PDF (squarespace.com): 6:46 and 3:12 give 1:47 per 100 m.
        ("6:46", "3:12", "25m", "1:47"),
        // Public Google Sheets "CSS CALCULATOR": 8:04 and 3:51 give 126.5 s, shown there as 2:07.
        ("8:04", "3:51", "50m", "2:06.5"),
    ] {
        let c = with(css(t400, t200, pool)).css.unwrap();
        assert_eq!(if c.unit == "yd" { c.rates.per_100yd } else { c.rates.per_100m }, expected, "{t400} {t200}");
    }
}

/// 24 cases computed with Python 3 `fractions.Fraction`, 1 yd = 0.9144 m (NIST SP 811), halves up.
#[test]
fn python_fractions() {
    for (d, t, per_100m, per_100yd, mps, t1500, t1650) in [
        ("100 yd", "56.8 s", "1:02.1", "0:56.8", 1.61, "15:31.76", "15:37.2"),
        ("50 m", "59.5 s", "1:59", "1:48.8", 0.84, "29:45", "29:55.42"),
        ("50 yd", "24.2 s", "0:52.9", "0:48.4", 1.89, "13:13.96", "13:18.6"),
        ("50 yd", "26.7 s", "0:58.4", "0:53.4", 1.71, "14:35.98", "14:41.1"),
        ("100 yd", "110.2 s", "2:00.5", "1:50.2", 0.83, "30:07.74", "30:18.3"),
        ("50 m", "54.9 s", "1:49.8", "1:40.4", 0.91, "27:27", "27:36.62"),
        ("1500 m", "2000.0 s", "2:13.3", "2:01.9", 0.75, "33:20", "33:31.68"),
        ("400 m", "555.6 s", "2:18.9", "2:07", 0.72, "34:43.5", "34:55.67"),
        ("50 m", "53.2 s", "1:46.4", "1:37.3", 0.94, "26:36", "26:45.32"),
        ("100 yd", "101.6 s", "1:51.1", "1:41.6", 0.9, "27:46.67", "27:56.4"),
    ] {
        let a = calc(d, t, "");
        assert_eq!((a.rates.per_100m.as_str(), a.rates.per_100yd.as_str(), a.rates.mps), (per_100m, per_100yd, mps), "{d} {t}");
        let (event, expected) = if a.yards { ("1650 yd", t1650) } else { ("1500 m", t1500) };
        assert_eq!(a.same_pace.iter().find(|r| r.distance == event).unwrap().time, expected, "{d} {t}");
    }
    for (pool, t400, t200, per_100m, per_100yd, mps) in [
        ("50m", "495.1 s", "224.7 s", "2:15.2", "2:03.6", 0.74),
        ("50m", "295.9 s", "131.1 s", "1:22.4", "1:15.3", 1.21),
        ("25m", "319.8 s", "148.4 s", "1:25.7", "1:18.4", 1.17),
        ("25yd", "518.8 s", "255.8 s", "2:23.8", "2:11.5", 0.7),
        ("50m", "487.9 s", "236.7 s", "2:05.6", "1:54.8", 0.8),
        ("25yd", "463.4 s", "218.8 s", "2:13.7", "2:02.3", 0.75),
        ("25m", "444.5 s", "205.3 s", "1:59.6", "1:49.4", 0.84),
        ("25m", "387.3 s", "184.0 s", "1:41.7", "1:32.9", 0.98),
    ] {
        let r = with(css(t400, t200, pool)).css.unwrap().rates;
        assert_eq!((r.per_100m.as_str(), r.per_100yd.as_str(), r.mps), (per_100m, per_100yd, mps), "{t400} {t200}");
    }
    for (t, p, m, yd) in [
        ("1:45:27", "1:28/100yd", 6574.33, 7189.77),
        ("1:28:26", "1:15/100m", 7074.67, 7736.95),
        ("0:56:54", "2:08/100yd", 2438.88, 2667.19),
        ("1:33:09", "1:41/100m", 5533.66, 6051.69),
        ("1:19:54", "1:20/100m", 5992.5, 6553.48),
        ("0:30:46", "1:48/100yd", 1562.95, 1709.26),
    ] {
        let d = calc("", t, p).distance.unwrap();
        assert_eq!((d.metres, d.yards), (m, yd), "{t} {p}");
    }
}

// ---- Behaviour ----

#[test]
fn accepted_forms() {
    for d in ["1500 m", "1500m", "1.5 km", "1.5k", "1500 METRES", "1500M", "1,500 m", "1.500 m", "1 500 m", "1\u{a0}500 m", "1 km 500 m", " 1500 meters "] {
        assert_eq!(metres(&calc(d, "25:00", "")), 1500.0, "{d}");
    }
    for d in ["1650 yd", "1650y", "1650 yards", "1,650 yds"] {
        assert_eq!(calc(d, "25:00", "").distance.unwrap().yards, 1650.0, "{d}");
    }
    for t in ["6:40", "0:06:40", "6:40.0", "6:40,0", "400 s", "6min40", "6 min 40 s", "6'40\"", "6′40″", "6:40 min"] {
        assert_eq!(time(&calc("400 m", t, "")), "6:40", "{t}");
    }
    for p in ["1:40/100m", "1:40/100 m", "1:40 /100M", "1:40 per 100 m", "1:40 min/100m", "1 min 40 s / 100 m", "100 s/100m", "0:50/50m", "1 m/s", "3.6 km/h", "3.6kph", "60 m/min", "16:40/km", "1:40", "1:40/100"] {
        assert_eq!(time(&calc("400 m", "", p)), "6:40", "{p}");
    }
    let a = with(Input { distance: "64 lengths", pace: "0:25/length", pool: "25 M", ..Input::default() });
    assert_eq!((metres(&a), time(&a)), (1600.0, "26:40"));
    assert!(a.notes.is_empty(), "{:?}", a.notes);
}

#[test]
fn splits() {
    let get = |distance: &str, pool: &str, splits: &str| {
        calculate(&Input { distance, pace: "1:40/100m", pool, splits, ..Input::default() }).map(|a| a.splits.map(|s| (s.every, s.rows.len(), s.rows.last().unwrap().distance.clone())))
    };
    for (d, pool, s, every, n, last) in [
        ("100 m", "25m", "", "25 m", 4, "100 m"),
        ("200 m", "", "auto", "50 m", 4, "200 m"),
        ("400 m", "50m", "auto", "100 m", 4, "400 m"),
        ("1650 yd", "25yd", "auto", "100 yd", 17, "1650 yd"),
        ("1650 yd", "", "length", "", 0, ""),
        ("5 km", "", "auto", "100 m", 50, "5000 m"),
        ("5001 m", "", "auto", "500 m", 11, "5001 m"),
        ("10 km", "", "auto", "500 m", 20, "10000 m"),
        ("200 km", "", "auto", "5000 m", 40, "200000 m"),
        ("1500 m", "25yd", "500", "500 yd", 4, "1640.42 yd"),
        ("2.4 mi", "", "1000", "1000 yd", 5, "4224 yd"),
        ("12500 yd", "25yd", "length", "25 yd", 500, "12500 yd"),
        ("10 m", "", "", "50 m", 1, "10 m"),
    ] {
        if n == 0 {
            assert!(get(d, pool, s).unwrap_err().contains("Choose the pool"));
            continue;
        }
        assert_eq!(get(d, pool, s).unwrap().unwrap(), (every.to_string(), n, last.to_string()), "{d} {pool} {s}");
    }
    assert_eq!(get("400 m", "", "none").unwrap(), None);
    assert!(get("12501 yd", "25yd", "length").unwrap_err().contains("501 splits; the limit is 500"));
    assert!(get("400 m", "", "75").unwrap_err().contains("splits must be one of auto, none, length"));
    for name in SPLITS {
        assert!(get("400 m", "50m", name).is_ok(), "{name}");
    }
    noted(&with(Input { pace: "1:40/100m", splits: "100", ..Input::default() }), "Splits need a distance");
}

#[test]
fn tenths_are_kept() {
    // 65.3 s for 100 yd: 16.325 s a length, half up to 16.33.
    let a = with(Input { distance: "100 yd", time: "1:05.3", pool: "25yd", ..Input::default() });
    assert_eq!((time(&a), a.rates.per_100yd.as_str(), a.rates.per_length.as_deref()), ("1:05.3", "1:05.3", Some("0:16.33")));
    let times: Vec<_> = a.splits.unwrap().rows.into_iter().map(|r| r.time).collect();
    assert_eq!(times, ["0:16.33", "0:32.65", "0:48.98", "1:05.3"]);
    // 59.96 s must not become 0:60.
    assert_eq!(calc("100 m", "59.96 s", "").rates.per_100m, "1:00");
    assert_eq!(time(&calc("1650 yd", "", "1:05/100yd")), "17:52.5");
}

#[test]
fn css_with_a_distance_or_a_time() {
    // CSS 1:45 per 100 m: 1500 m takes 15 × 105 = 1575 s, and 35:00 covers 2000 m.
    let a = with(Input { distance: "1500 m", ..css("6:40", "3:10", "25m") });
    assert_eq!((a.solved_for, time(&a)), ("time", "26:15"));
    noted(&a, "at the CSS pace");
    let a = with(Input { time: "35:00", ..css("6:40", "3:10", "25m") });
    assert_eq!((a.solved_for, metres(&a)), ("distance", 2000.0));
    // An entered pace wins, and CSS is still reported.
    let a = with(Input { distance: "1500 m", pace: "1:40/100m", ..css("6:40", "3:10", "25m") });
    assert_eq!((time(&a), a.css.as_ref().unwrap().rates.per_100m.as_str()), ("25:00", "1:45"));
}

#[test]
fn css_trials_that_do_not_fit() {
    for (t400, t200) in [("6:20", "3:10"), ("6:10", "3:10")] {
        noted(&with(css(t400, t200, "25m")), "The trials do not fit together, so do not train by this CSS");
    }
    assert!(with(css("6:20.01", "3:10", "25m")).notes.is_empty());
    noted(&with(css("10:00", "1:50", "25m")), "more than 2.5 times");
    noted(&with(css("6:40", "3:10", "")), "read as 400 m and 200 m. Choose the 25 yd pool");
    for (t400, t200, message) in [
        ("3:10", "6:40", "must be longer than the 200 time (6:40). Check that they are not swapped"),
        ("3:10", "3:10", "must be longer"),
        ("3:11", "3:10", "give a CSS pace of 0:00.5 per 100"),
        ("6:40", "", "Also enter the 200 time"),
        ("", "3:10", "Also enter the 400 time"),
        ("6:40:50", "3:10", "If it ends in hundredths, write 6:40.50"),
        ("1:00", "0:50", "The 400 time \"1:00\" cannot be right"),
        ("6.40", "3:10", "Write 6:40 for 6 min 40 s, or 6.40 s"),
        ("0:00", "3:10", "400 time must be above 0"),
        ("-6:40", "3:10", "400 time cannot be negative"),
    ] {
        let e = fails(css(t400, t200, "25m"));
        assert!(e.contains(message), "{t400} {t200}: {e}");
    }
}

#[test]
fn whole_lengths_are_checked() {
    let at = |distance: &str, pool: &str| with(Input { distance, pace: "1:40/100m", pool, ..Input::default() });
    let a = at("1500 m", "25yd");
    assert_eq!(a.distance.as_ref().unwrap().lengths, Some(65.62));
    noted(&a, "not a whole number of lengths in a 25 yd pool: 65 lengths are 1625 yd and 66 lengths are 1650 yd");
    noted(&at("25 m", "50m"), "in a 50 m pool: 1 length is 50 m");
    noted(&at("75 m", "50m"), "1 length is 50 m and 2 lengths are 100 m");
    assert!(at("1650 yd", "25yd").notes.is_empty());
    assert!(at("1500 m", "50m").notes.is_empty());
}

#[test]
fn full_report() {
    assert_eq!(
        report(&with(Input { distance: "150 yd", time: "2:15", pool: "25yd", splits: "50", ..Input::default() })),
        "Pace: 1:30 per 100 yd = 1:38.4 per 100 m\nTime: 2:15\nDistance: 150 yd = 137.16 m = 6 lengths\nPer 25 yd length: 0:22.5\n\
         Speed: 1.02 m/s = 3.66 km/h = 2.27 mph\n\n\
         Metres and yards are converted by distance only; the effect of more or fewer turns is not included.\n\n\
         Even splits, 0:45 per 50 yd:\n50 yd   0:45\n100 yd  1:30\n150 yd  2:15\n\n\
         The same pace over other distances (not a race prediction):\n\
         100 yd             1:30\n200 yd             3:00\n500 yd             7:30\n1000 yd           15:00\n1650 yd           24:45\n1 mi (1760 yd)    26:24\n1.2 mi          31:40.8\n2.4 mi          1:03:22"
    );
}

#[test]
fn all_three_must_agree() {
    // 402 s for 400 m is 1:40.5; a watch shows 1:40 or 1:41.
    for pace in ["1:40/100m", "1:41/100m", "1 m/s"] {
        noted(&calc("400 m", "6:42", pace), "time and pace agree");
    }
    assert!(error("400 m", "6:40", "1:45/100m").contains("takes 7:00, not 6:40. Leave out the one"));
    assert!(error("400 m", "6:40", "1:40/100yd").contains("do not agree"));
}

// ---- Inputs a person can mean in two ways ----

#[test]
fn ambiguous_input_is_rejected() {
    for (d, t, p, message) in [
        ("400", "6:40", "", "Write 400 m or 400 yd, or choose the pool"),
        ("mile", "30:00", "", "1650 yd (the mile in a yard pool), 1500 m (the metric mile) or a full mile"),
        ("64 laps", "30:00", "", "one length of the pool or two"),
        ("10M", "4:00:00", "", "Write 10 mi or 10 m"),
        ("100.000 m", "", "1:40/100m", "could be 100 m or 100000 m"),
        ("2.4 m", "1:10:00", "", "write mi for miles"),
        ("10 x 100 m", "", "1:40/100m", "looks like a set"),
        ("10×100 m", "", "1:40/100m", "looks like a set"),
        ("100 m", "1.05", "", "Write 1:05 for 1 min 5 s, or 1.05 s for seconds"),
        ("100 m", "1.05 min", "", "could be 1:05 or 1:03"),
        ("100 m", "1.05.32", "", "Write 1:05.32 for minutes, seconds and hundredths, or 1:05:32"),
        ("100 m", "1:05:32", "", "If it ends in hundredths, write 1:05.32"),
        ("100 m", "65", "", "Write 65 s for seconds or 65 min"),
        ("100 m", "65.5", "", "Write 65.5 s for seconds."),
        ("100 m", "1:5", "", "two digits after each colon"),
        ("100 m", "1,050 s", "", "Write 1.050 or 1050"),
        ("", "1:05", "1:40/100m", "Write 0:01:05 or 1:05:00"),
        ("", "", "1:40", "could be per 100 m or per 100 yd. Write 1:40/100m or 1:40/100yd"),
        ("1 mi", "", "1:40", "could be per 100 m or per 100 yd"),
        ("400 m", "", "1.40/100m", "Write 1:40 for 1 min 40 s"),
        ("400 m", "", "1:40/m", "Write 1:40/100m"),
        ("400 m", "", "3000 m/h", "miles or metres per hour"),
        ("1500 m", "", "0:25/length", "Choose the pool"),
    ] {
        let e = error(d, t, p);
        assert!(e.contains(message), "{d:?} {t:?} {p:?}: {e}");
    }
    // The pool says yards and the distance metres.
    assert!(fails(Input { distance: "1500 m", pace: "1:40", pool: "25yd", ..Input::default() }).contains("per 100 m or per 100 yd"));
}

#[test]
fn chosen_reading_is_noted() {
    let a = calc("3.8 km", "1:05", "");
    assert_eq!((time(&a), a.rates.per_100m.as_str()), ("1:05:00", "1:42.6"));
    noted(&a, "read as 1 h 5 min, because 1 min 5 s is too fast");
    let a = calc("100 m", "1:05", "");
    assert_eq!((time(&a), a.notes.len()), ("1:05", 0));
    let a = calc("", "30:00", "1:40/100m");
    assert_eq!(metres(&a), 1800.0);
    let a2 = calc("", "12:30", "1:40/100m");
    noted(&a2, "read as 12 min 30 s. Write 12:30:00 for 12 h 30 min");
    assert!(a.notes.is_empty());
    let a = calc("1650 yd", "", "1:30");
    assert_eq!(time(&a), "24:45");
    noted(&a, "\"1:30\" was read as 1:30 per 100 yd");
    let a = with(Input { distance: "400", pace: "1:40", pool: "50m", ..Input::default() });
    assert_eq!(time(&a), "6:40");
    noted(&a, "\"400\" was read as 400 m");
    for (d, expected, note) in [
        ("400M", 400.0, "\"400 M\" was read as 400 m"),
        ("1,500 m", 1500.0, "read as 1500 m"),
        ("3,800 km", 3800.0, "read as 3.8 km"),
        ("1 mile", 1609.34, "The mile in a yard pool is 1650 yd"),
        ("10 m", 10.0, "Write 10 mi for miles"),
    ] {
        let a = calc(d, "", "1:40/100m");
        assert_eq!(metres(&a), expected, "{d}");
        noted(&a, note);
    }
    noted(&calc("400 m", "6.5 min", ""), "decimal number, which is 6:30");
    noted(&calc("50 m", "14 s", ""), "faster than the best sprinters");
}

#[test]
fn bad_input_is_rejected() {
    for (d, t, p, message) in [
        ("", "", "", "Enter two of"),
        ("400 m", " ", "", "Also enter the time"),
        ("", "50:00", "", "Also enter the distance"),
        ("-400 m", "6:40", "", "cannot be negative"),
        ("400 m", "−6:40", "", "cannot be negative"),
        ("0 m", "6:40", "", "above 0"),
        ("400 m", "0:00", "", "above 0"),
        ("400 m", "", "0:00/100m", "above 0"),
        ("400 m", "", "0 m/s", "above 0"),
        ("400 m", "", "1:40/0m", "above 0"),
        ("9 m", "0:10", "", "below the limit of 10 m"),
        ("201 km", "", "1:40/100m", "above the limit of 200 km"),
        ("400 m", "1:39", "", "above the limit of 4 m/s"),
        ("400 m", "1:10:00", "", "below the limit of 0.1 m/s"),
        ("200 km", "", "0.2 m/s", "over the limit of 240 hours"),
        ("", "240:00:01", "1:40/100m", "at most 240 hours"),
        ("", "0:00:05", "1:40/100m", "must be from 10 m to 200 km"),
        ("400 m", "6:60", "", "below 60"),
        ("400 m", "", "/100m", "Could not read the pace"),
        ("400 m", "", "1:40-1:45/100m", "Could not read the pace"),
        ("ironman", "", "1:40/100m", "Could not read the distance"),
        ("５００ m", "6:40", "", "Could not read the distance"),
        ("400 m", "六分", "", "Could not read the time"),
        ("400 m", "1é", "", "Could not read the time"),
        ("400 m", "", "1:40/ßm", "Could not read the pace"),
        ("400 m", "", "İ/😀", "Could not read the pace"),
        ("99999999999999999999 m", "", "1:40/100m", "Could not read the distance"),
        ("400 m", "", "1:40/99999999999m", "Could not read the pace"),
    ] {
        let e = error(d, t, p);
        assert!(e.contains(message), "{d:?} {t:?} {p:?}: {e}");
    }
    let long = "é".repeat(MAX_CHARS + 1);
    for (d, t, p) in [(long.as_str(), "", "1:40/100m"), ("400 m", long.as_str(), ""), ("400 m", "", long.as_str())] {
        assert!(error(d, t, p).contains("at most 100 characters"));
    }
    assert!(fails(css(&long, "3:10", "")).contains("400 time is too long"));
    assert!(fails(Input { distance: "400 m", time: "6:40", pool: &long, ..Input::default() }).contains("pool must be one of"));
}
