use super::*;

/// Crosswind (+ from the right), headwind (- is a tailwind).
fn parts(p: Parts) -> (f64, f64) {
    (if p.from == "left" { -p.crosswind } else { p.crosswind }, p.headwind)
}

fn one(wind: &str, runway: &str) -> (f64, f64) {
    let a = calculate(wind, runway, "").unwrap_or_else(|e| panic!("{wind} {runway}: {e:?}"));
    assert_eq!(a.rows.len(), 1, "{runway}");
    parts(a.rows[0].steady)
}

fn fail(wind: &str, runway: &str, heading: &str) -> String {
    match calculate(wind, runway, heading) {
        Err(Problem::Invalid(m)) => m,
        other => panic!("{wind} | {runway} | {heading}: {other:?}"),
    }
}

/// 300 random cases from a Python script that projects the wind as an east/north vector on the
/// runway with dot and cross products, in 50-digit arithmetic (mpmath).
#[test]
fn python_reference() {
    let mut count = 0;
    for line in include_str!("python_cases.txt").lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('|').collect();
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let a = calculate(&format!("{} at {} gusting {}", f[1], f[2], f[3]), f[0], "").unwrap();
        assert_eq!(parts(a.rows[0].steady), (n(4), n(5)), "{line}");
        assert_eq!(parts(a.rows[0].gust.unwrap()), (n(6), n(7)), "{line}");
        count += 1;
    }
    assert_eq!(count, 300);
}

#[test]
fn published_values() {
    // FAA-H-8083-25 (Pilot's Handbook of Aeronautical Knowledge), crosswind chart example, as
    // quoted by aerocorner.com: runway 17, 140 at 25: 13 kt from the left, 22 kt headwind.
    let (x, h) = one("140 at 25", "17");
    assert_eq!((x.round(), h.round()), (-13.0, 22.0));
    // pilotinstitute.com/crosswind-calculator: runway 27, 240 at 20: 10 kt from the left, 17.3
    assert_eq!(one("240/20", "27"), (-10.0, 17.3));
    // wiki.ivao.aero, Crosswind and Headwind calculation: heading 60, 100 at 8: 5.14 and 6.12 (cut off, 6.128)
    assert_eq!(one("10008KT", "06"), (5.1, 6.1));
    // eoas.ubc.ca ATSC 113, example 1: facing east, wind from the south at 30 kt: 30 and 0
    assert_eq!(one("180 at 30", "9"), (30.0, 0.0));
    // The same page, example 2: 60° off at 23 km/h, read off a chart: 20 and about 11 km/h
    let a = calculate("60 at 23 km/h", "36", "").unwrap();
    let (x, h) = parts(a.rows[0].steady);
    assert_eq!((x.round(), (h - 11.0).abs() < 1.0, a.wind.speed.unit), (20.0, true, Unit::KilometresPerHour));
}

/// From the task description.
#[test]
fn given_values() {
    for (wind, runway, expected) in [
        ("300 at 20", "27", (10.0, 17.3)),
        ("120 at 15", "09", (7.5, 13.0)),
        ("040 at 25", "36", (16.1, 19.2)),
        ("190 at 18", "22", (-9.0, 15.6)),
        ("270 at 10", "18", (10.0, 0.0)),
        ("280 at 12", "09", (-2.1, -11.8)),
    ] {
        assert_eq!(one(wind, runway), expected, "{wind} {runway}");
    }
}

#[test]
fn straight_along_has_no_side() {
    let a = calculate("270 at 10 kt", "27, 09", "").unwrap();
    assert_eq!((a.rows[0].steady.from, a.rows[0].steady.headwind), ("none", 10.0));
    assert_eq!((a.rows[1].steady.from, a.rows[1].steady.headwind, a.rows[1].angle), ("none", -10.0, Some(180.0)));
    // No "-0.0" in the JSON
    assert!(calculate("270 at 10", "18", "").unwrap().rows[0].steady.headwind.is_sign_positive());
}

#[test]
fn accepted_winds() {
    use Unit::*;
    for (text, direction, steady, gust, unit) in [
        ("300 at 20", 300, 20.0, None, Knots),
        ("300at20", 300, 20.0, None, Knots),
        ("300/20", 300, 20.0, None, Knots),
        (" 300 / 20 kt ", 300, 20.0, None, Knots),
        ("300° at 20 knots", 300, 20.0, None, Knots),
        ("300°/20kts", 300, 20.0, None, Knots),
        ("300 degrees at 20", 300, 20.0, None, Knots),
        ("30020KT", 300, 20.0, None, Knots),
        ("30020 kt", 300, 20.0, None, Knots),
        ("30020G30KT", 300, 20.0, Some(30.0), Knots),
        ("30020 G30 KT", 300, 20.0, Some(30.0), Knots),
        ("300100KT", 300, 100.0, None, Knots),
        ("30010MPS", 300, 10.0, None, MetresPerSecond),
        ("30036KMH", 300, 36.0, None, KilometresPerHour),
        ("300 at 20 gusting 30", 300, 20.0, Some(30.0), Knots),
        ("300 at 20 kt gusting to 30 kt", 300, 20.0, Some(30.0), Knots),
        ("300 at 20 gusts 30 mph", 300, 20.0, Some(30.0), MilesPerHour),
        ("300 at 20 mph G30", 300, 20.0, Some(30.0), MilesPerHour),
        ("300/20G30", 300, 20.0, Some(30.0), Knots),
        ("300 at 12.5 m/s", 300, 12.5, None, MetresPerSecond),
        ("300 at 20 km/h", 300, 20.0, None, KilometresPerHour),
        ("Wind: 300 at 20", 300, 20.0, None, Knots),
        ("wind 300 at 20.", 300, 20.0, None, Knots),
        ("\"300 at 20\"", 300, 20.0, None, Knots),
        ("360 at 5", 360, 5.0, None, Knots),
        ("40 at 25", 40, 25.0, None, Knots),
        ("300\u{a0}at\t20", 300, 20.0, None, Knots),
    ] {
        let a = calculate(text, "27", "").unwrap_or_else(|e| panic!("{text}: {e:?}"));
        assert_eq!(a.wind, Wind { direction: Some(direction * 100), speed: Speed { steady, gust, unit } }, "{text}");
    }
}

#[test]
fn refused_winds() {
    for text in [
        "300", "300 20", "300@20", "300-20", "20 kt at 300", "NW at 20", "300 at 20-30", "300/20/30", "300 20KT", "3005KT", "9010KT",
        "300015KT", "18005KT 150V210", "METAR 30020KT", "300 at 20 kt and rain", "300 at", "at 20", "-300 at 20", "300 at -20", "300 at 1e1",
        "300T at 20", "300 at 20 m", "300 at 20 ms", "300 at 20 G", "300 at 20 kt kt", "VRB", "VRB 300 at 20", "300 at 20.125", "300.5.1 at 20",
        "３００ at 20", "300 at 20 💨", "é", "°", "30020P30KT", "about 300 at 20", "300 at 20\n310 at 15", "99999999999999999999 at 5", "calm 5",
    ] {
        let m = fail(text, "27", "");
        assert!(m.contains("could not be read as a wind") && m.contains("\"300 at 20\""), "{text}: {m}");
    }
    for (text, message) in [
        ("30020", "has no unit. Add KT"),
        ("30020G30", "has no unit. Add KT"),
        ("361 at 5", "above 360 degrees"),
        ("37020KT", "above 360 degrees"),
        ("20 at 300", "The speed 300 kt in \"20 at 300\" is above the limit of 100 kt. The direction comes first"),
        ("300 at 52 m/s", "limit of 51 m/s"),
        ("300 at 186 km/h", "limit of 185 km/h"),
        ("300 at 116 mph", "limit of 115 mph"),
        ("300 at 90 G101", "The speed 101 kt"),
        ("300 at 20 gusting 15", "must be above the steady speed"),
        ("300 at 20 G20", "must be above the steady speed"),
        ("300 at 0 gusting 20", "steady speed of 0"),
        ("300 at 20 kt gusting 30 mph", "two units, kt and mph"),
        ("300 at 12,5", "Use a point for decimals"),
        ("300 at 20, gusting 30", "has a comma"),
    ] {
        let m = fail(text, "27", "");
        assert!(m.contains(message), "{text}: {m}");
    }
    assert!(fail(&"3".repeat(201), "27", "").contains("longer than 200"));
    assert!(fail(&"é".repeat(200), "27", "").contains("could not be read"));
}

#[test]
fn runway_forms() {
    let labels = |text: &str| -> Vec<(String, i64)> {
        calculate("300 at 20", text, "").unwrap_or_else(|e| panic!("{text}: {e:?}")).rows.into_iter().map(|r| (r.runway.label, r.runway.heading / 100)).collect()
    };
    for (text, expected) in [
        ("27", &[("27", 270)][..]),
        ("9", &[("09", 90)]),
        ("09", &[("09", 90)]),
        ("1", &[("01", 10)]),
        ("36", &[("36", 360)]),
        ("27L", &[("27L", 270)]),
        ("27 r", &[("27R", 270)]),
        ("27c", &[("27C", 270)]),
        ("Runway 27", &[("27", 270)]),
        ("RWY27L", &[("27L", 270)]),
        ("Runway: 27", &[("27", 270)]),
        ("\"27\"", &[("27", 270)]),
        ("27.", &[("27", 270)]),
        ("09/27", &[("09", 90), ("27", 270)]),
        ("9 / 27", &[("09", 90), ("27", 270)]),
        ("36/18", &[("36", 360), ("18", 180)]),
        ("09L/27R", &[("09L", 90), ("27R", 270)]),
        ("09C/27C", &[("09C", 90), ("27C", 270)]),
        ("27,18; 9\r\nrwy 36", &[("27", 270), ("18", 180), ("09", 90), ("36", 360)]),
    ] {
        let expected: Vec<(String, i64)> = expected.iter().map(|(l, h)| (l.to_string(), *h)).collect();
        assert_eq!(labels(text), expected, "{text}");
    }
    for text in ["27X", "27 09", "2 7", "27-09", "27LR", "27L R", "H1", "27°", "-9", "27.5", "27 left", "27 and 09", "27 (closed)", "２７", "27É", "09/27/18", "27, x", "27T"] {
        let m = fail("300 at 20", text, "");
        assert!(m.contains("could not be read as a runway") && m.contains("09L"), "{text}: {m}");
    }
    for (text, message) in [
        ("270", "write 270 in the heading field (0 to 360)"),
        ("090", "write 90 in the heading field"),
        ("036", "write 36 in the heading field"),
        ("37", "write 37 in the heading field"),
        ("400", "go from 1 to 36. A heading"),
        ("99999999999999999999999", "go from 1 to 36. A heading"),
        ("0", "north is runway 36"),
        ("00", "north is runway 36"),
        ("27,,09", "empty place"),
        ("Runway", "empty place"),
        ("09/28", "\"09/28\" is not one runway: the other end of 09 is 27"),
        ("27L/27R", "the other end of 27L is 09R"),
        ("09L/27L", "the other end of 09L is 27R"),
    ] {
        let m = fail("300 at 20", text, "");
        assert!(m.contains(message), "{text}: {m}");
    }
    let all: Vec<String> = (1..=21).map(|n| n.to_string()).collect();
    assert!(fail("300 at 20", &all.join(","), "").contains("There are 21 runways, and the limit is 20"));
    assert_eq!(labels(&all[..20].join(",")).len(), 20);
}

#[test]
fn exact_heading() {
    for (text, label) in [("274", "274°"), ("274.3", "274.3°"), ("93.15°", "093.15°"), ("0", "000°"), ("360", "360°"), ("5", "005°"), ("Heading: 90", "090°"), ("090 degrees", "090°")] {
        let a = calculate("300 at 20", "none", text).unwrap();
        assert_eq!((a.rows[0].runway.label.as_str(), a.rows[0].runway.exact), (label, true), "{text}");
    }
    // Python: 20*sin(radians(25.7)) = 8.673, 20*cos(radians(25.7)) = 18.021
    let a = calculate("300 at 20", "", "274.3").unwrap();
    assert_eq!((parts(a.rows[0].steady), a.rows[0].angle), ((8.7, 18.0), Some(25.7)));
    assert!(a.report().starts_with("Heading 274.3°: crosswind 8.7 kt from the right, headwind 18.0 kt\n"));
    for text in ["361", "-5", "274,3", "090, 270", "27L", "west", "274T", "1,0", "274.123"] {
        let m = fail("300 at 20", "", text);
        assert!(m.contains("from 0 to 360"), "{text}: {m}");
    }
    assert!(fail("300 at 20", "27", "274").contains("not both"));
}

#[test]
fn several_runways() {
    let best = |wind: &str, runways: &str| {
        let a = calculate(wind, runways, "").unwrap();
        (a.best.join(" "), a.headline())
    };
    // The same numbers as above; 300 on 18: 20 × cos 120° = -10
    assert_eq!(best("300 at 20", "09/27, 18/36"), ("27".into(), "Most headwind: runway 27, 17.3 kt".into()));
    assert_eq!(best("300 at 20", "27L, 27R, 18").1, "Most headwind: runways 27L, 27R, 17.3 kt each");
    // 30° to either side
    assert_eq!(best("300 at 20", "27, 33").0, "27 33");
    assert_eq!(best("280 at 12", "09, 10").1, "No runway with a headwind. Least tailwind: runway 09, 11.8 kt");
    assert_eq!(best("360 at 10", "09/27").1, "No runway with a headwind. No tailwind either: runways 09, 27, 0.0 kt each");
    assert_eq!(best("300 at 20", "27, 27").0, "");
}

#[test]
fn calm_and_variable() {
    for text in ["00000KT", "calm", "000/0", "0 at 0", "270 at 0", "VRB00KT", "00000MPS", "Calm."] {
        let a = calculate(text, "27, 18", "").unwrap();
        assert_eq!((a.wind.speed.steady, parts(a.rows[0].steady), a.best.len(), a.wind_text().as_str()), (0.0, (0.0, 0.0), 0, "calm"), "{text}");
    }
    assert_eq!(calculate("00000KT", "27", "").unwrap().report(), "Runway 27: no crosswind, headwind or tailwind\n\nWind: calm\nRunway heading: 270°");
    for text in ["VRB05KT", "VRB 05 KT", "vrb at 5 kt", "VRB/05KT", "variable at 5 kt"] {
        let a = calculate(text, "27", "").unwrap();
        assert_eq!((a.rows[0].steady.crosswind, a.rows[0].steady.headwind, a.rows[0].steady.from), (5.0, -5.0, "either"), "{text}");
    }
    assert_eq!(
        calculate("VRB05G15KT", "27", "").unwrap().report(),
        "Runway 27: crosswind up to 5 kt from either side, headwind or tailwind up to 5 kt\nIn gusts: crosswind up to 15 kt from either side, headwind or tailwind up to 15 kt\n\nWind: variable direction at 5 kt, gusting 15 kt\nRunway heading: 270°"
    );
    // Rounded to 0.1 like the other results
    assert!(calculate("VRB at 5.14 m/s", "27", "").unwrap().headline().ends_with("up to 5.1 m/s"));
    assert!(calculate("VRB05KT", "09/27", "").unwrap().headline().starts_with("The wind has no fixed direction"));
}

/// Inputs that a person could mean in two ways: refused, or the reading is in the result.
#[test]
fn two_readings() {
    let notes = |wind: &str, runway: &str| calculate(wind, runway, "").unwrap().notes.join("\n");
    // 1. Direction and speed the wrong way round
    assert!(fail("20 at 300", "27", "").contains("direction comes first"));
    assert!(fail("20/120", "27", "").contains("three digits"));
    // 2. 30 as short for 300
    assert!(notes("30 at 20 kt", "27").contains("read as 30°, not as 300°"));
    assert!(!notes("030 at 20 kt", "27").contains("read as"));
    assert!(!notes("90 at 20 kt", "27").contains("read as"));
    assert!(fail("30/20", "27", "").contains("three digits"));
    // 3. Without a unit
    assert!(notes("300 at 20", "27").contains("read as knots"));
    assert!(!notes("300 at 20 kt", "27").contains("knots"));
    // 4. 20,5: a decimal comma, or a speed and a gust
    assert!(fail("300 at 20,5", "27", "").contains("point for decimals"));
    // 5. 036: runway 36 or a heading of 36°
    assert!(fail("300 at 20", "036", "").contains("If 36 is the heading"));
    // 6. 2 7: runway 27, or 2 and 7
    assert!(fail("300 at 20", "2 7", "").contains("comma between several"));
    // 7. gusting 10 more, or up to 10
    assert!(fail("300 at 20 gusting 10", "27", "").contains("full speed of the gust"));
    // 8. 00020KT: north, or a missing direction
    assert!(notes("00020KT", "36").contains("read as north"));
    assert_eq!(one("00020KT", "36"), (0.0, 20.0));
    // 9. 3005KT: 300 at 5, or 30 at 05
    assert!(fail("3005KT", "27", "").contains("could not be read"));
    // 10. A runway entered twice
    assert!(notes("300 at 20 kt", "27, 27, 9/27").contains("shown once: 27."));
    // 11. 090,270 as a heading: 90.27, or two headings
    assert!(fail("300 at 20", "", "090,270").contains("one number"));
    // 12. 27 as a heading: 27°, or runway 27
    let heading = |text: &str| calculate("300 at 20 kt", "", text).unwrap().notes.join("\n");
    assert!(heading("27").contains("The heading 27 was read as 27°, not as runway 27"));
    assert!(!heading("027").contains("read as") && !heading("27.5").contains("read as") && !heading("90").contains("read as"));
}

#[test]
fn whole_report() {
    assert_eq!(
        calculate("30020G30KT", "27", "").unwrap().report(),
        format!("Runway 27: crosswind 10.0 kt from the right, headwind 17.3 kt\nIn gusts: crosswind 15.0 kt from the right, headwind 26.0 kt\n\nWind: from 300° at 20 kt, gusting 30 kt\nRunway heading: 270°\nAngle between wind and runway: 30°\n\n{NO_CORRECTION}")
    );
    assert_eq!(
        calculate("300 at 20 kt", "09/27", "").unwrap().report(),
        format!("Most headwind: runway 27, 17.3 kt\n\nWind: from 300° at 20 kt\n\nRunway 09 (090°): crosswind 10.0 kt from the left, tailwind 17.3 kt\nRunway 27 (270°): crosswind 10.0 kt from the right, headwind 17.3 kt\n\n{NO_CORRECTION}")
    );
}

#[test]
fn missing_fields_are_hints() {
    assert!(matches!(calculate("", "27", ""), Err(Problem::Missing(m)) if m.starts_with("Enter the wind")));
    assert!(matches!(calculate("300 at 20", "", "none"), Err(Problem::Missing(m)) if m.starts_with("Enter the runway")));
    // A mistake in the wind is shown before the runway is filled in.
    assert!(fail("300 at", "", "").contains("as a wind"));
}
