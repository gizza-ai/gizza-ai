use super::*;

/// Fields in the order s, u, v, a, t.
fn ok(f: [&str; 5]) -> Answer {
    calculate(f).unwrap_or_else(|e| panic!("{f:?}: {e:?}"))
}

fn fail(f: [&str; 5]) -> String {
    match calculate(f) {
        Err(Problem::Invalid(m)) => m,
        other => panic!("{f:?}: {other:?}"),
    }
}

fn near(got: f64, want: f64, tolerance: f64) -> bool {
    (got - want).abs() <= tolerance * want.abs().max(1e-9)
}

/// One solution, compared at the precision of the published value.
fn single(f: [&str; 5], q: Quantity, want: f64, half_digit: f64) {
    let a = ok(f);
    assert_eq!(a.solutions.len(), 1, "{f:?}");
    let got = a.solutions[0].motion[q as usize];
    assert!((got - want).abs() <= half_digit, "{f:?}: {got}, not {want}");
}

/// 200 random cases, 20 for each choice of three values. sympy solved v = u + at and
/// s = ut + ½at² for the other two with exact fractions; negative times were dropped.
#[test]
fn sympy_reference() {
    let (mut count, mut two, mut none) = (0, 0, 0);
    for line in include_str!("sympy_cases.txt").lines().filter(|l| !l.starts_with('#')) {
        let (given, answers) = line.split_once(" ; ").unwrap();
        let fields: Vec<&str> = given.split('|').map(|x| if x == "-" { "" } else { x }).collect();
        let fields: [&str; 5] = fields.try_into().unwrap();
        count += 1;
        if answers == "none" {
            fail(fields);
            none += 1;
            continue;
        }
        let a = ok(fields);
        let want: Vec<Vec<f64>> = answers.split(" ; ").map(|m| m.split(',').map(|x| x.parse().unwrap()).collect()).collect();
        assert_eq!(a.solutions.len(), want.len(), "{line}");
        two += usize::from(want.len() == 2);
        for (s, w) in a.solutions.iter().zip(&want) {
            assert!(s.motion.iter().zip(w).all(|(g, w)| near(*g, *w, 1e-10)), "{line}: {:?}", s.motion);
        }
    }
    assert_eq!(count, 200);
    assert!(two > 5 && none > 5, "{two} {none}");
}

/// OpenStax, University Physics Volume 1, section 3.4, examples 3.7 to 3.11, as printed there.
#[test]
fn openstax_examples() {
    single(["", "70.0 m/s", "", "-1.50 m/s²", "40.0 s"], Final, 10.0, 0.05);
    single(["", "0", "", "26.0 m/s2", "5.56 s"], Displacement, 402.0, 0.5);
    single(["402 m", "0", "", "26.0", ""], Final, 145.0, 0.5);
    single(["", "30.0", "0", "-7.00", ""], Displacement, 64.3, 0.05);
    single(["", "30.0", "0", "-5.00", ""], Displacement, 90.0, 0.05);
    single(["200 m", "10.0 m/s", "", "2.00 m/s^2", ""], Time, 10.0, 0.05);
}

/// Worked example of albert.io/blog/kinematics-calculator: t = 3.70 s, v = -26.2 m/s, and a second root -1.66 s.
#[test]
fn published_ball_from_a_cliff() {
    let f = ["-30", "10", "", "-9.8", ""];
    single(f, Time, 3.70, 0.005);
    single(f, Final, -26.2, 0.05);
    assert!(ok(f).notes[0].contains("t = -1.65"), "{:?}", ok(f).notes);
}

/// The values of the task, where g = 9.81.
#[test]
fn values_of_the_task() {
    assert_eq!(ok(["", "0", "", "9.81", "3"]).solutions[0].motion, [44.145, 0.0, 29.43, 9.81, 3.0]);
    assert_eq!(ok(["", "20", "0", "-5", ""]).solutions[0].motion, [40.0, 20.0, 0.0, -5.0, 4.0]);
    assert_eq!(ok(["75", "10", "", "2", ""]).solutions[0].motion, [75.0, 10.0, 20.0, 2.0, 5.0]);
    let f = ["", "0", "100 km/h", "", "8 s"];
    single(f, Acceleration, 3.472, 0.0005);
    single(f, Displacement, 111.1, 0.05);
    let a = ok(["10", "15", "", "-9.81", ""]);
    let m: Vec<Motion> = a.solutions.iter().map(|s| s.motion).collect();
    assert!((m[0][4] - 0.982).abs() < 5e-4 && (m[0][2] - 5.367).abs() < 5e-4, "{m:?}");
    assert!((m[1][4] - 2.076).abs() < 5e-4 && (m[1][2] + 5.367).abs() < 5e-4, "{m:?}");
}

/// Conversion factors from scipy.constants (kmh, mph, foot, mile, knot, yard, inch, g).
#[test]
fn units_against_scipy() {
    for (field, text, si) in [
        (1, "1 km/h", 0.2777777777777778), (1, "1 kph", 0.2777777777777778), (1, "1 mph", 0.44703999999999994), (1, "1 ft/s", 0.3048), (1, "1 kt", 0.5144444444444445),
        (0, "1 mi", 1609.344), (0, "1 ft", 0.3048), (0, "1 yd", 0.9144), (0, "1 in", 0.0254), (0, "1 km", 1000.0), (0, "1 mm", 0.001),
        (3, "1 g", 9.80665), (3, "1 ft/s²", 0.3048), (3, "1 mph/s", 0.44704), (3, "1 km/h/s", 0.2777777777777778), (4, "1 min", 60.0), (4, "1 h", 3600.0), (4, "1 ms", 0.001),
    ] {
        let v = read::value(text, Quantity::ALL[field], &mut vec![]).unwrap().unwrap();
        assert!(near(read::float(&v.si), si, 1e-14), "{text}: {}", v.si);
    }
}

#[test]
fn accepted_forms() {
    for (field, si, texts) in [
        (3, 9.81, &["9.81", "9.81 m/s²", "9.81m/s2", "9.81 m/s^2", "9.81 M/S²", "9.81 m / s²", "9.81 ms⁻²", "9.81 m s^-2", "9.81 ms-2", "9.81 m/s/s", "9.81 m / s ^ 2", "9.81 m/s**2", "9.81 m.s-2", "9.81 m.s⁻²", "+9.81", "a = 9.81 m/s²", "Acceleration: 9.81.", "\"9.81\"", "“9.81 m/s²”", "'9.81'", "0.981e1", "981 cm/s²", "~9.81", "about 9.81 m/s²"][..]),
        (3, -9.80665, &["-g", "-1 g", "-1g", "\u{2212}g", "\u{2212} 1 g", "-9.80665", "- g", "-G"]),
        (1, 20.0, &["20", "20 m/s", "20m/s", "72 km/h", "72 kph", "72km/h", "72 KMH", "72 Km/h", "72 kmph", "u = 20", "v0=20 m/s", "2e1 m/s", "20 ms⁻¹", "20 m·s⁻¹", "20 m.s-1", "20 metres per second", "20 m/s,", "2000 cm/s"]),
        (0, 1500.0, &["1500", "1500 m", "1.5 km", "1.5km", "1.5e3 m", "s: 1500 m", "distance = 1500 m"]),
        (4, 90.0, &["90", "90 s", "90 sec.", "1.5 min", "0.025 h", "t = 90 s", "90000 ms", "90 S"]),
    ] {
        for text in texts {
            let v = read::value(text, Quantity::ALL[field], &mut vec![]).unwrap_or_else(|e| panic!("{text}: {e}")).unwrap();
            assert!(near(read::float(&v.si), si, 1e-14), "{text}: {}", v.si);
        }
    }
    for text in ["", "  ", "none", "None", "?", "unknown", "solve", "u = ?", "u ="] {
        assert_eq!(read::value(text, Initial, &mut vec![]), Ok(None), "{text}");
    }
}

/// Texts that a person could mean in two ways are refused. The error shows the standard
/// example and not a reading of the input.
#[test]
fn two_readings() {
    for (field, text, part) in [
        (0, "1,500 m", "after the number comes \",500 m\""),
        (0, "1 500 m", "after the number comes \"500 m\""),
        (0, "10, 75", "after the number comes \", 75\""),
        (0, "5 M", "not one of the units"),
        (0, "5 Mm", "not one of the units"),
        (4, "5 m", "not one of the units"),
        (4, "5 m s", "not one of the units"),
        (4, "1:30", "not one of the units"),
        (4, "1 min 30 s", "not one of the units"),
        (1, "5 m/h", "not one of the units"),
        (1, "20 m/s²", "not one of the units"),
        (3, "20 m/s", "not one of the units"),
        (3, "32.2", "looks like gravity in ft/s²"),
        (3, "-32.174", "looks like gravity in ft/s²"),
        (3, "9.81 g", "that many times gravity"),
        (0, "5 ft 6 in", "not one of the units"),
    ] {
        let mut f = ["", "", "", "", ""];
        f[field] = text;
        let error = fail(f);
        assert!(error.contains(part), "{text}: {error}");
    }
    // 100 km/h and 50: km/h or m/s
    let error = fail(["", "50", "100 km/h", "", "5"]);
    assert!(error.contains("Write the unit with both velocities"), "{error}");
    assert!(calculate(["", "50 m/s", "100 km/h", "", "5"]).is_ok());
    assert_eq!(ok(["", "4.5", "0", "", "3 s"]).notes, ["Numbers without a unit were read in SI units: u = 4.5 m/s."]);
}

/// A foot or inch mark was taken for a closing quote, so 6" became 6 m.
/// 1 in = 0.0254 m and 1 ft = 0.3048 m (NIST SP 811); v = √(2as) and t = v ÷ a with mpmath.
#[test]
fn foot_and_inch_marks() {
    for mark in ["\"", "'", "’", "”", "“", "‘", "`", "''", "′", "″", "\".", " \"", "' "] {
        for text in [format!("6{mark}"), format!("\"6{mark}\""), format!("s = 6{mark}"), format!("about 6{mark}")] {
            let error = fail([&text, "0", "", "2", ""]);
            assert!(error.contains("not one of the units") && error.contains("such as \"75 m\""), "{text}: {error}");
        }
    }
    for text in ["\"6", "'6\"", "5'6\"", "\"6\" m"] {
        fail([text, "0", "", "2", ""]);
    }
    single(["6 in", "0", "", "2", ""], Final, 0.780768851837725, 1e-12);
    single(["6 in", "0", "", "2", ""], Time, 0.390384425918863, 1e-12);
    single(["5 ft", "0", "", "2", ""], Final, 2.46900789792175, 1e-11);
    single(["5 ft", "0", "", "2", ""], Time, 1.23450394896088, 1e-11);
    single(["\"6 in\"", "0", "", "2", ""], Final, 0.780768851837725, 1e-12);
}

/// The documented rule: a point for decimals and no other marks in the number.
#[test]
fn separators_are_refused() {
    for text in ["1,500", "1,500.5", "1.500,5", "1'000", "1’000", "1_000", "1 000", "1\u{a0}000", "1\u{202f}000", "4,5", "2000,000", "1,00,000", "1.000.000", ",5"] {
        let error = fail([text, "0", "", "2", ""]);
        assert!(error.contains("with a point for decimals and no other marks or spaces"), "{text}: {error}");
    }
    assert_eq!(ok(["1500.5", "0", "", "2", ""]).solutions[0].motion[0], 1500.5);
}

/// A difference in the last digits was taken for noise and became 0.
/// Python's fractions with the decimal text as entered, and mpmath with 50 digits.
#[test]
fn small_differences() {
    let f = ["", "-12730.9", "-12730.899999999749", "1.40929e-05", ""];
    single(f, Time, 1.78103867905e-5, 1e-16);
    single(f, Displacement, -0.226742253191, 1e-12);
    single(["", "829577.0", "829576.999999922", "", "0.00106778"], Acceleration, -7.30487553616e-5, 1e-15);
    // Just below the top at 11.4678899082568807… m there are two answers, just above it none.
    let a = ok(["11.4678899082568", "15", "", "-9.81", ""]);
    let want = [(1.25857061780e-6, 1.52905185947), (-1.25857061780e-6, 1.52905211606)];
    assert_eq!(a.solutions.len(), 2);
    for (s, (v, t)) in a.solutions.iter().zip(want) {
        assert!(near(s.motion[2], v, 1e-11) && near(s.motion[4], t, 1e-11), "{:?}", s.motion);
    }
    fail(["11.4678899082569", "15", "", "-9.81", ""]);
}

#[test]
fn refused() {
    for (field, text) in [
        (0, "abc"), (0, "-"), (0, "1/2 m"), (0, "1_0 m"), (0, "0x10"), (0, "1O"), (0, "5 m (net)"), (0, "5² m"), (0, "½ m"), (0, "５ m"), (0, "5 é"), (0, "NaN"), (0, "inf"),
        (0, "1e400"), (0, "1e21"), (0, "1e-21"), (0, "1.5 x 10^3 m"), (0, "u = 5"), (1, "v = 5"), (1, "20 m/s 30 m/s"), (1, "20-30 m/s"), (3, "g g"), (3, "9.81 m/s 2"), (4, "-1 s"), (4, "e5"), (0, "10 m, 5 s"), (0, "5..0"), (0, "5 each"), (0, "5e"), (0, "1e5.5"), (0, "--5"), (0, "1e999999999"), (0, "1\u{200b}5"), (4, "5 s approx"),
    ] {
        let mut f = ["", "", "", "", ""];
        f[field] = text;
        let error = fail(f);
        assert!(error.len() < 400 && error.contains("such as") || error.contains("limits") || error.contains("negative"), "{text}: {error}");
    }
    assert!(fail(["", &"é".repeat(5000), "", "", ""]).contains("longer than 100 characters"));
    assert!(fail(["", &"1".repeat(100), "", "", ""]).contains("outside the limits"));
    let tiny = format!("0.{}1e80", "0".repeat(90));
    assert!(calculate([&tiny, "0", "", "2", ""]).is_ok());
}

#[test]
fn how_many_values() {
    assert!(matches!(calculate([""; 5]), Err(Problem::Missing(m)) if m.contains("0 so far, so 3 more")));
    assert!(matches!(calculate(["", "0", "", "9.81", "none"]), Err(Problem::Missing(m)) if m.contains("2 so far, so 1 more")));
    assert!(fail(["44.145", "0", "29.43", "9.81", "3"]).contains("5 of the five values are filled in"));
}

/// A fourth value used to replace an entered one: t = 2 came back as 2.0001. Now nothing is
/// chosen for the user, and the entered values come back unchanged.
#[test]
fn exactly_three_values() {
    for f in [
        ["20.001", "20", "0", "", "2"],
        ["15", "20", "", "-9.81", "3.08675"],
        ["", "0", "29.43", "9.81", "3"],
        ["50", "0", "30", "9.81", ""],
    ] {
        let error = fail(f);
        assert!(error.contains("4 of the five values are filled in") && error.contains("exactly three"), "{error}");
    }
    // By hand: s = ½(20 + 0) × 2 and a = −20 ÷ 2; 15 = 20t − 4.905t² has its roots from mpmath.
    assert_eq!(ok(["", "20", "0", "", "2"]).solutions[0].motion, [20.0, 20.0, 0.0, -10.0, 2.0]);
    let m = ok(["15", "20", "", "-9.81", ""]).solutions[1].motion;
    assert!(m[1] == 20.0 && near(m[4], 3.08675336697043, 1e-11), "{m:?}");
    // All digits of an entered value, and 100 ÷ 3.6 as the nearest f64
    assert_eq!(ok(["", "-12730.899999999749", "0", "", "2"]).solutions[0].motion[1], -12730.899999999749);
    assert_eq!(ok(["", "0", "100 km/h", "", "8"]).solutions[0].motion[2], 100.0 / 3.6);
}

/// Nothing may be divided by zero: every mix of 0, positive and negative values gives finite numbers or an error.
#[test]
fn zeros_and_signs() {
    let values = ["", "0", "3", "-3", "1e20", "-1e20", "1e-20", "0.1", "0.3"];
    let mut count = 0;
    for i in 0..values.len().pow(5) {
        let f: [&str; 5] = std::array::from_fn(|k| values[i / values.len().pow(k as u32) % values.len()]);
        if let Ok(a) = calculate(f) {
            count += 1;
            let text = a.report() + &a.headline();
            assert!(!text.contains("inf") && !text.contains("NaN") && !text.contains("-0 "), "{f:?}: {text}");
            for s in &a.solutions {
                assert!(s.motion.iter().all(|x| x.is_finite() && (*x != 0.0 || x.is_sign_positive())) && s.motion[4] >= 0.0, "{f:?}: {:?}", s.motion);
            }
        }
    }
    assert!(count > 1000, "{count}");
}

#[test]
fn special_cases() {
    // a = 0 with s, u, v given: t = s ÷ u
    assert_eq!(ok(["100", "20", "20", "", ""]).solutions[0].motion, [100.0, 20.0, 20.0, 0.0, 5.0]);
    assert_eq!(ok(["100", "20", "", "0", ""]).solutions[0].motion, [100.0, 20.0, 20.0, 0.0, 5.0]);
    for (f, part) in [
        (["10", "0", "0", "", ""], "starts and ends at rest"),
        (["0", "0", "0", "", ""], "does not move"),
        (["10", "0", "", "0", ""], "never moves"),
        (["0", "0", "", "0", ""], "does not move"),
        (["", "20", "20", "0", ""], "can have any value"),
        (["", "20", "10", "0", ""], "does not change"),
        (["0", "5", "-5", "", ""], "fits any acceleration"),
        (["3", "5", "-5", "", ""], "must be 0"),
        (["0", "5", "6", "", ""], "opposite velocity"),
        (["", "5", "6", "", "0"], "time above 0"),
        (["", "20", "0", "5", ""], "such as 20 m/s with -5 m/s²"),
        (["50", "-10", "-20", "", ""], "opposite signs"),
        (["20", "15", "", "-9.81", ""], "It stops at 11.46788990826 m"),
        (["-20", "15", "", "9.81", ""], "moves the other way"),
        (["-5", "15", "", "9.81", ""], "moves the other way"),
        (["-100", "20", "", "0", ""], "never gets there"),
        (["10", "", "5", "9.81", ""], "at least √(2as) = 14.00714103591 m/s"),
    ] {
        let error = fail(f);
        assert!(error.contains(part), "{f:?}: {error}");
    }
    // The advice of the sign error works
    assert_eq!(ok(["", "20", "0", "-5", ""]).solutions[0].motion[4], 4.0);
    // A rounded top from the JSON is just out of reach, and the error shows by how much.
    assert!(fail(["11.4678899083", "15", "", "-9.81", ""]).contains("s = 11.4678899083 m: v² = u² + 2as would be negative. It stops at 11.46788990826 m"));
    // Exactly the top: one answer. 20² ÷ (2 × 10) = 20
    assert_eq!(ok(["20", "20", "", "-10", ""]).solutions.len(), 1);
    // Back at the start: t = 0 and t = 2 × 15 ÷ 10
    let a = ok(["0", "15", "", "-10", ""]);
    assert_eq!(a.solutions.iter().map(|s| s.motion[4]).collect::<Vec<_>>(), [0.0, 3.0]);
    assert!(a.report().contains("This is the start itself."));
    // No noise: 0.1 × 3 is 0.30000000000000004 for the computer
    assert_eq!(ok(["0.3", "0.1", "", "", "3"]).solutions[0].motion[3], 0.0);
    assert!(ok(["", "0", "", "1e10", "1"]).notes.iter().any(|n| n.contains("speed of light")));
}

/// Up at 15 m/s with a = -10: top after 1.5 s at 11.25 m; after 2 s at 10 m, so 12.5 m travelled.
#[test]
fn turning_back() {
    let a = ok(["", "15", "", "-10", "2"]);
    assert_eq!(a.solutions[0].motion, [10.0, 15.0, -5.0, -10.0, 2.0]);
    assert_eq!(a.solutions[0].turn(), Some(Turn { time: 1.5, displacement: 11.25, travelled: 12.5 }));
    assert!(a.report().contains("It stops at t = 1.5 s, s = 11.25 m, and then goes back. Distance travelled: 12.5 m."));
}

#[test]
fn text() {
    assert_eq!(
        ok(["", "0", "100 km/h", "", "8"]).report(),
        "Displacement s = 111.111 m\nAcceleration a = 3.47222 m/s²\n\nGiven: u = 0 m/s, v = 27.7778 m/s (100 km/h), t = 8 s\n\nEquations\nv = u + at, so a = (v − u) ÷ t = (27.7778 − 0) ÷ 8 = 3.47222 m/s²\ns = ½(u + v)t = ½ × (0 + 27.7778) × 8 = 111.111 m\n\nNotes\nNumbers without a unit were read in SI units: t = 8 s."
    );
    assert_eq!(ok(["10 m", "15 m/s", "", "-9.81 m/s²", ""]).headline(), "Two answers: (1) final velocity v = 5.36656 m/s, time t = 0.982002 s; (2) final velocity v = -5.36656 m/s, time t = 2.0761 s");
    assert_eq!(ok(["", "60 mph", "0", "-20 ft/s²", ""]).headline(), "Displacement s = 59.0093 m (193.6 ft), time t = 4.4 s");
    assert_eq!(ok(["90 km", "", "", "0", "1.5 h"]).headline(), "Initial velocity u = 16.6667 m/s (60 km/h), final velocity v = 16.6667 m/s (60 km/h)");
    for (v, text) in [(1234567.8, "1234568"), (0.000012345678, "1.23457e-5"), (-2.5e12, "-2.5e12"), (0.1 + 0.2, "0.3"), (999999.96, "1000000"), (0.0, "0")] {
        assert_eq!(show::number(v), text);
    }
}
