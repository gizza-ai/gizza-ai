use super::*;

fn slope(text: &str) -> Result<Conversion, String> {
    calculate(&Input { slope: text, ..Default::default() })
}

fn ok(text: &str) -> Conversion {
    slope(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn run_to_rise(text: &str) -> Result<Conversion, String> {
    calculate(&Input { slope: text, ratio_order: "run_to_rise", ..Default::default() })
}

fn sides(slope: &str, rise: &str, run: &str, slope_length: &str) -> Result<Conversion, String> {
    calculate(&Input { slope, rise, run, slope_length, ..Default::default() })
}

fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} is not {b}");
}

/// 2010 ADA Standards 405.2 and 405.3: 1:12 is 8.33% and 1:48 is 2.08%. The angles of
/// 1:12 and 1:20 are from the brief and from 1728.org/gradient.htm (1 in 20 is 2.8624°).
#[test]
fn published_ramps() {
    for (text, percent, degrees) in [("1:12", 8.33, 4.76), ("1:20", 5.0, 2.8624), ("1:48", 2.08, 1.19)] {
        near(ok(text).grade_percent, percent, 0.005);
        near(ok(text).degrees, degrees, 0.005);
    }
}

/// 1728.org/gradient.htm, table of angle, rise / run and rise / slope length.
const TANGENT_AND_SINE: [(f64, f64, f64); 17] = [
    (5.0, 8.74887, 8.71557), (10.0, 17.63270, 17.36482), (15.0, 26.79492, 25.88190), (20.0, 36.39702, 34.20201),
    (25.0, 46.63077, 42.26183), (30.0, 57.73503, 50.0), (35.0, 70.02075, 57.35764), (40.0, 83.90996, 64.27876),
    (45.0, 100.0, 70.71068), (50.0, 119.17536, 76.60444), (55.0, 142.81480, 81.91520), (60.0, 173.20508, 86.60254),
    (65.0, 214.45069, 90.63078), (70.0, 274.74774, 93.96926), (75.0, 373.20508, 96.59258), (80.0, 567.12818, 98.48078),
    (85.0, 1143.00523, 99.61947),
];

#[test]
fn published_tangent_and_sine() {
    for (degrees, tangent, sine) in TANGENT_AND_SINE {
        let r = ok(&format!("{degrees} deg"));
        near(r.grade_percent, tangent, 6e-6);
        near(r.percent_of_slope_length, sine, 6e-6);
        near(ok(&format!("{tangent}%")).degrees, degrees, 1e-5);
        let r = calculate(&Input { slope: &format!("{sine}%"), grade_basis: "slope_length", ..Default::default() }).unwrap();
        near(r.degrees, degrees, 1e-4);
        near(r.percent_of_slope_length, sine, 1e-9);
    }
}

/// en.wikipedia.org/wiki/Grade_(slope), table "Grades expressed as": degrees, per mille, 1 in n.
#[test]
fn published_per_mille() {
    for (degrees, per_mille, n) in [(60.0, 1732.0, 0.58), (45.0, 1000.0, 1.0), (30.0, 577.0, 1.73), (5.71, 100.0, 10.0), (2.29, 40.0, 25.0), (1.43, 25.0, 40.0), (0.573, 10.0, 100.0), (0.458, 8.0, 125.0), (0.2865, 5.0, 200.0), (0.1146, 2.0, 500.0), (0.0434, 0.7575, 1320.0)] {
        let r = ok(&format!("1 in {n}"));
        near(r.per_mille, per_mille, per_mille * 0.005);
        near(r.degrees, degrees, degrees * 0.005);
        let r = ok(&format!("{per_mille}‰"));
        near(r.degrees, degrees, degrees * 0.002);
        near(r.run_per_rise.unwrap(), n, n * 0.006);
    }
}

/// roofobservations.com/roof-pitch-multiplier: pitch, degrees, rafter length for 1 of run.
#[test]
fn published_roof_pitches() {
    for (rise, degrees, factor) in [("0.25", 1.19, 1.000), ("1.5", 7.13, 1.008), ("2", 9.46, 1.014), ("3", 14.04, 1.031), ("4", 18.43, 1.054), ("5", 22.62, 1.083), ("6", 26.57, 1.118), ("7", 30.26, 1.158), ("8", 33.69, 1.202), ("9", 36.87, 1.250), ("10", 39.81, 1.302), ("12", 45.0, 1.414), ("18", 56.31, 1.803), ("24", 63.43, 2.236)] {
        for text in [format!("{rise}/12"), format!("{rise} / 12 pitch"), format!("{rise}:12"), format!("{rise} in 12"), format!("{rise} in per ft"), format!("{rise}\"/12\"")] {
            let r = ok(&text);
            near(r.degrees, degrees, 0.0051);
            near(r.slope_length_per_run, factor, 0.00051);
            near(r.rise_per_12, rise.parse().unwrap(), 1e-9);
        }
    }
}

/// engineeringtoolbox.com, slope-degrees-gradient-grade-d_1562: X of "1 : X" and percent for
/// each angle. County of Monterey, "Slope calculation": 1H:1V is 100%, 1.5H:1V is 66.7%.
#[test]
fn published_horizontal_to_vertical() {
    for (degrees, x, percent) in [(1.0, 57.29, 1.75), (3.0, 19.08, 5.24), (5.0, 11.43, 8.75), (30.0, 1.732, 57.7), (53.0, 0.7536, 132.7), (89.0, 0.01746, 5729.0)] {
        for r in [ok(&format!("1:{x}")), ok(&format!("{x}H:1V")), run_to_rise(&format!("{x}:1")).unwrap()] {
            near(r.degrees, degrees, 0.01);
            // The table has three digits.
            near(r.grade_percent, percent, percent * 0.003);
        }
    }
    near(ok("1.5H:1V").grade_percent, 66.7, 0.05);
    assert_eq!(ok("1H:1V").grade_percent, 100.0);
}

/// 1728.org/gradient.htm: 396 ft in 3 miles is 2.5%, 1.4321° and 1 in 40, over 15,844.95 ft
/// of road, and 2.49922% of that.
#[test]
fn published_road() {
    for r in [sides("", "396 ft", "3 mi", ""), sides("", "396 ft", "", "15844.95 ft"), sides("", "", "15840 ft", "15844.95 ft"), sides("2.5%", "396 ft", "", ""), sides("1 in 40", "", "3 miles", ""), sides("1.4321 deg", "", "", "15844.95 ft")] {
        let r = r.unwrap();
        near(r.grade_percent, 2.5, 0.0002);
        // The run and the slope length are given to 0.01 ft, which moves the angle by up to this.
        near(r.degrees, 1.4321, 0.0002);
        near(r.run_per_rise.unwrap(), 40.0, 0.004);
        near(r.percent_of_slope_length, 2.49922, 0.0002);
        let feet = if r.length_unit == Some("mi") { 5280.0 } else { 1.0 };
        near(r.rise.unwrap() * feet, 396.0, 0.05);
        near(r.run.unwrap() * feet, 15840.0, 0.01);
        near(r.slope_length.unwrap() * feet, 15844.95, 0.01);
    }
}

/// Exact right triangles: 3-4-5 and 5-12-13. The brief: 100% is 45 degrees.
#[test]
fn triangles() {
    for (rise, run, along) in [("3 m", "4 m", "5 m"), ("5 ft", "12 ft", "13 ft"), ("3", "4", "5"), ("-3 m", "4 m", "5 m")] {
        let n = |s: &str| s.split(' ').next().unwrap().parse::<f64>().unwrap();
        for r in [sides("", rise, run, ""), sides("", rise, "", along)] {
            let r = r.unwrap();
            assert_eq!((r.rise, r.run, r.slope_length), (Some(n(rise)), Some(n(run)), Some(n(along))));
        }
    }
    let r = ok("100%");
    assert_eq!((r.degrees, r.rise_per_12, r.per_mille, r.ratio_rise_to_run.as_deref()), (45.0, 12.0, 1000.0, Some("1:1")));
    assert_eq!(ok("45°").grade_percent, 100.0);
}

#[test]
fn report_and_summary() {
    let r = ok("5%");
    assert_eq!(r.report(), "5% = 2.86° = 1:20 (rise to run)\nRead as: 5%, rise over run\n\n- Percent grade: 5%\n- Degrees: 2.86° (2°51′45″)\n- Ratio, rise to run: 1:20\n- Ratio, horizontal to vertical: 20:1\n- Roof pitch, rise over 12: 0.6/12\n- Per mille: 50‰\n- Rise over slope length: 4.99%\n- Slope length for each 1 of run: 1.0012");
    let r = sides("1:12", "30 in", "", "").unwrap();
    assert_eq!(r.summary, "8.33% = 4.76° = 1:12 (rise to run). Rise 30 in (2 ft 6 in), run 360 in (30 ft), slope length 361.248 in (30 ft 1.25 in). Read as: 1:12, 1 up for 12 of run.");
    assert!(sides("4/12", "", "12 ft", "").unwrap().report().contains("Slope length: 12.649 ft (12 ft 7.79 in)"));
}

/// Each of these can mean two things, so it is refused, and the message says how to write it.
#[test]
fn ambiguous_input_is_refused() {
    for (text, message) in [
        ("5", "\"5\" has no unit. Write 5% (percent), 5 deg (degrees), 5‰ (per mille) or a ratio such as 1:5"),
        ("45", "45 deg (degrees)"),
        ("0.05", "If it is rise divided by run, write 5%"),
        ("4 1/2", "has no unit"),
        ("1,500%", "could be 1500 or 1.500"),
        ("1:1,500", "could be 1500 or 1.500"),
        ("4-12", "could be the ratio 4:12 or a range from 4 to 12"),
        ("5-8%", "is a range"),
        ("5% - 8%", "has more than one value"),
        ("4 to 12 degrees", "has more than one value"),
        ("1 in 20 ft", "could be 1 in or 1 ft for each 20 ft. Write 1 in per 20 ft, or 1 ft per 20 ft"),
        ("6 in 1 m", "could be 6 in or 6 m for each 1 m"),
        ("1/4 pitch", "rise over the whole width of the roof (1/4 is then 6/12)"),
        ("4/12%", "could be the ratio 4/12 or a part of 1%"),
        ("5 grad", "\"Grad\" in German"),
        ("1 ft : 20", "has a unit on only one side"),
        ("4 1/2/12", "Write the ratio with a colon, such as 4 1/2:12"),
        ("5 ft", "is a length, not a slope"),
        ("8'6\"", "is a length, not a slope"),
        ("2H:1", "needs one H (horizontal) and one V (vertical)"),
        ("1:12:20", "more than one colon"),
        ("1 000‰", "two numbers next to each other. Write 1000"),
    ] {
        let e = slope(text).expect_err(text);
        assert!(e.contains(message), "{text}: {e}");
    }
    assert!(run_to_rise("4/12").unwrap_err().contains("Write 4:12 for run to rise"));
    for (rise, run, message) in [
        ("1", "12 ft", "rise: \"1\" has no unit, but run has one. Write a unit on both, such as 1 ft"),
        ("1.500 mm", "20 m", "could be 1500 or 1.500"),
        ("1,500 cm", "20 m", "could be 1500 or 1.500"),
        ("1,500 mm", "20 m", "could be 1500 or 1.500"),
        ("1,500", "20000", "could be 1500 or 1.500"),
        ("1'000", "20'000", "thousands apostrophe"),
        ("11/2 in", "1 ft", "1 1/2 instead of 11/2"),
        ("5%", "20 ft", "is a slope, not a length"),
        ("2-3 ft", "20 ft", "is a range"),
        ("8 ft 6", "20 ft", "second number without a clear unit"),
    ] {
        let e = sides("", rise, run, "").expect_err(rise);
        assert!(e.contains(message), "{rise}: {e}");
    }
}

/// These are read the usual way, and the result says how.
#[test]
fn chosen_reading_is_noted() {
    let note = |r: Conversion, text: &str| assert!(r.notes.iter().any(|n| n.contains(text)), "{text}: {:?}", r.notes);
    let r = ok("2:1");
    assert_eq!((r.grade_percent, r.read_as.as_str()), (200.0, "2:1, 2 up for 1 of run"));
    note(r, "set ratio_order to run_to_rise: 50% or 26.57°");
    let r = run_to_rise("2:1").unwrap();
    assert_eq!((r.grade_percent, r.read_as.as_str(), r.notes.len()), (50.0, "2:1, 1 up for 2 of run", 0));
    let r = run_to_rise("1:20").unwrap();
    assert_eq!(r.grade_percent, 2000.0);
    note(r, "set ratio_order to rise_to_run: 5% or 2.86°");
    note(run_to_rise("1 in 20").unwrap(), "ratio_order was not used");
    note(ok("1/4"), "write 1/4 in per ft");
    assert_eq!(ok("1/4").grade_percent, 25.0);
    note(ok("2,5%"), "2,5 was read as 2.5");
    note(sides("", "3", "4", "").unwrap(), "taken to be in the same unit");
    note(sides("", "", "4 m", "5 m").unwrap(), "do not show the direction");
    note(sides("", "8'6", "20 ft", "").unwrap(), "8'6 was read as 8 ft 6 in");
    note(sides("", "1 ft", "1,500 ft", "").unwrap(), "1,500 was read as 1500");
    note(sides("1:12", "30 in", "30 ft", "30.1 ft").unwrap(), "agree to within 1%");
    note(sides("", "3 m", "4 m", "5 m").unwrap(), "agree to within 1%");
    assert_eq!(sides("", "2.125 cm", "4.250 cm", "").unwrap().grade_percent, 50.0);
    // The same grade by the two meanings: 45 degrees is 100% of the run, 70.71% of the slope.
    let r = calculate(&Input { slope: "50%", grade_basis: "slope_length", ..Default::default() }).unwrap();
    assert_eq!((r.degrees, r.read_as.as_str()), (30.0, "50%, rise over slope length"));
}

#[test]
fn ways_to_write() {
    for (texts, percent) in [
        (&["5%", " 5 % ", "+5%", "5 percent", "5 per cent grade", "5％", "50‰", "50 per mille", "50 per thousand", "1:20", "1 : 20", "1∶20", "1 in 20", "1in20", "1 to 20", "1/20", "0.5/10", "1V:20H", "20H:1V", "20h : 1v", "20:1 H:V", "20:1 (H:V)", "1:20 (V:H)", "H:V 20:1", "1 ft in 20 ft", "1 in 20 in", "1 in in 20 in", "5 cm per m", "5 cm/m", "50 mm / 1 m", "1 m per 20 m", "5 vertical : 100 horizontal", "264 ft/mi", "264 feet per mile", "1' : 20'"][..], 5.0),
        (&["1/4 in per ft", "1/4\" per foot", "¼\"/ft", "1/4 inch / ft", "0.25 in per 12 in", "1/4:12", "1:48", "1/4 in 12"][..], 100.0 / 48.0),
        (&["4 1/2:12", "4½:12", "4-1/2 in 12", "4.5/12 pitch", "slope 4.5 in 12"][..], 37.5),
        (&["8'6\" per 100 ft", "8 ft 6 in : 100 ft", "8.5%"][..], 8.5),
    ] {
        for text in texts {
            near(ok(text).grade_percent, percent, 1e-9);
            near(ok(&format!("-{text}").replace("-+", "-").replace("- ", "-")).grade_percent, -percent, 1e-9);
        }
    }
    for text in ["4°45'49\"", "4° 45′ 49″", "4°45.8167'", "4.7636 deg", "4.7636 degrees slope"] {
        near(ok(text).degrees, 4.7636, 0.0001);
    }
    assert!(slope("4°75'").unwrap_err().contains("60 or more minutes"));
}

#[test]
fn negative_zero_and_limits() {
    let r = sides("−5%", "", "20 m", "").unwrap();
    assert_eq!((r.direction, r.rise, r.ratio_rise_to_run.as_deref(), r.run_per_rise), ("down", Some(-1.0), Some("-1:20"), Some(-20.0)));
    assert!(r.summary.starts_with("-5% = -2.86° = -1:20 (rise to run), downhill. Rise -1 m, run 20 m"));
    assert_eq!(ok("-1:12").degrees_minutes_seconds, "-4°45′49″");
    for text in ["0", "0%", "-0°", "0:20", "0‰"] {
        let r = ok(text);
        assert_eq!((r.direction, r.grade_percent.to_bits(), r.degrees.to_bits(), r.run_per_rise), ("flat", 0, 0, None), "{text}");
        assert!(r.summary.starts_with("0% = 0°, flat."), "{}", r.summary);
    }
    assert_eq!(sides("", "0", "20 ft", "").unwrap().slope_length, Some(20.0));
    for (r, message) in [
        (slope("90 deg"), "is 90 degrees. That is vertical, and a vertical line has no grade"),
        (slope("-90°"), "is 90 degrees"),
        (slope("120°"), "more than 90 degrees"),
        (slope("89.999°"), "steeper than 1000000%"),
        (slope("1:0"), "run of 0"),
        (slope("1000001%"), "steeper than 1000000%"),
        (slope("1:1000001"), "flatter than 0.0001%"),
        (slope("--5%"), "minus sign in an unusual place"),
        (slope("1:-20"), "minus sign in an unusual place"),
        (slope(""), "Nothing to convert"),
        (slope("°"), "does not start with a number"),
        (slope(&"9".repeat(201)), "At most 200 characters"),
        (sides("5%", "2 ft", "20 ft", ""), "rise does not fit the other values, which give 1 ft. Leave out"),
        (sides("5%", "-1 ft", "20 ft", ""), "rise does not fit"),
        (sides("5%", "2 ft", "", "20 ft"), "rise does not fit"),
        (sides("", "1 ft", "20 ft", "21 ft"), "slope_length does not fit the other values, which give 20.025 ft"),
        (sides("5%", "1", "20 ft", ""), "\"1\" has no unit"),
        (sides("", "1 ft", "", ""), "Only rise is given"),
        (sides("", "5 ft", "", "4 ft"), "must be longer than the rise"),
        (sides("", "5 ft", "", "5 ft"), "as long as the slope"),
        (sides("", "", "5 ft", "4 ft"), "at least as long as the run"),
        (sides("", "5 ft", "0 ft", ""), "run: \"0 ft\" must be above 0"),
        (sides("", "5 ft", "-3 ft", ""), "must be above 0"),
        (sides("-5%", "3 ft", "", ""), "different signs"),
        (sides("0%", "3 ft", "", ""), "Enter run instead of rise"),
        (sides("5%", "0 ft", "", ""), "does not fit a slope that is not flat"),
        (sides("5%", "", "1001 km", ""), "from 0.001 mm to 1000 km"),
        (calculate(&Input { slope: "100%", grade_basis: "slope_length", ..Default::default() }), "must be below 100%"),
        (calculate(&Input { slope: "5%", grade_basis: "sine", ..Default::default() }), "Use one of: run, slope_length"),
    ] {
        let e = r.expect_err(message);
        assert!(e.contains(message), "{message}: {e}");
    }
    assert_eq!(ok("1000000%").run_per_rise, Some(0.0001));
    assert_eq!(ok("1:1000000").grade_percent, 0.0001);
    assert_eq!(sides("5%", "", "1000 km", "").unwrap().rise, Some(50.0));
}

#[test]
fn numbers_without_noise() {
    for (v, places, text) in [(0.0, 2, "0"), (0.0573, 2, "0.0573"), (0.1 + 0.2, 2, "0.3"), (1.005, 2, "1.01"), (99.999, 2, "100"), (5729.0, 2, "5729"), (-0.6, 2, "-0.6"), (100.0, 0, "100"), (0.000123456, 2, "0.000123")] {
        assert_eq!(show(v, places), text);
    }
    assert_eq!(ok("7%").grade_percent.to_string(), "7");
    // 11.999 in must not become "0 ft 12 in".
    assert_eq!(show_length(1.99999, Some("ft")), "2 ft");
}

/// Hostile text gives an answer or an error, never a panic.
#[test]
fn any_text() {
    let parts = ["", "1", "4/12", "-", "é", "😀", ":", "/", " in ", "°", "'", "\"", "½", "per ", " to ", "%", "h", "v", ",", ".", "deg", "İ", "\u{301}", "ft", "pitch", "0"];
    for a in parts {
        for b in parts {
            for c in parts {
                let text = format!("{a}{b}{c}");
                let _ = slope(&text);
                let _ = sides("", &text, "20 ft", "");
            }
        }
    }
}
