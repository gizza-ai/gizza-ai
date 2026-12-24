//! Expected values come from outside this code; the source is named at each test.
use crate::*;

/// speed|angle|height|landing_height|distance|gravity|units|table_points
fn try_solve(fields: &str) -> Result<Solution, String> {
    let mut f = fields.split('|');
    let mut next = || f.next().unwrap_or("");
    solve(&Input {
        speed: next(),
        angle: next(),
        height: next(),
        landing_height: next(),
        distance: next(),
        gravity: next(),
        units: next(),
        table_points: next(),
    })
}

fn ok(fields: &str) -> Solution {
    try_solve(fields).unwrap_or_else(|e| panic!("{fields}: {e}"))
}

fn path(fields: &str) -> Path {
    ok(fields).paths[0].clone()
}

fn err(fields: &str) -> String {
    match try_solve(fields) {
        Ok(s) => panic!("{fields} was accepted:\n{}", s.report()),
        Err(e) => e,
    }
}

/// Equal to a printed value, within half of its last digit.
#[track_caller]
fn printed(value: f64, print: &str) {
    let decimals = print.split_once('.').map_or(0, |(_, d)| d.len() as i32);
    let expected: f64 = print.parse().unwrap();
    assert!((value - expected).abs() <= 0.5000001 * 10f64.powi(-decimals), "{value} is not {print}");
}

#[track_caller]
fn near(value: f64, expected: f64, tolerance: f64) {
    assert!((value - expected).abs() <= tolerance, "{value} is not {expected}");
}

// OpenStax University Physics Vol. 1, Example 4.7 (College Physics 2e, Example 3.4):
// a shell at 70.0 m/s and 75.0°, g = 9.80: v0y 67.6, vx 18.1, 233 m high after 6.90 s, 125 m away.
#[test]
fn openstax_fireworks() {
    let p = path("70.0|75.0||||9.80");
    printed(p.vy, "67.6");
    printed(p.vx, "18.1");
    printed(p.top, "233");
    printed(p.top_time, "6.90");
    printed(p.vx * p.top_time, "125");
}

// OpenStax University Physics Vol. 1, Example 4.8: 30 m/s at 45° to a spectator 10 m higher,
// g = 9.8: caught on the way down after 3.79 s at 26.5 m/s, 36.9° below the horizontal.
#[test]
fn openstax_tennis_ball_lands_higher() {
    let s = ok("30|45||10||9.8");
    let p = &s.paths[0];
    printed(p.time, "3.79");
    printed(p.end_vy, "-15.9");
    printed(p.vx.hypot(p.end_vy), "26.5");
    printed((-p.end_vy).atan2(p.vx).to_degrees(), "36.9");
    assert!(s.notes[0].contains("on the way down"));
}

// OpenStax College Physics 2e, Example 3.5: a rock at 25.0 m/s and 35.0° lands 20.0 m lower,
// g = 9.80: 3.96 s, 31.9 m/s, 50.1° below the horizontal. The book rounds in between, so the
// angle (50.05° without that) gets a tolerance of 0.1.
#[test]
fn openstax_volcano_lands_lower() {
    for fields in ["25.0|35.0|20.0|||9.80", "25.0|35.0|0|-20.0||9.80"] {
        let p = path(fields);
        printed(p.time, "3.96");
        printed(p.vx.hypot(p.end_vy), "31.9");
        near((-p.end_vy).atan2(p.vx).to_degrees(), 50.1, 0.1);
    }
}

// OpenStax University Physics Vol. 1, Example 4.9: a range of 90 m needs 31.9 m/s at 30° and
// 37.0 m/s at 70°, g = 9.8. The paths are y = 0.58x - 0.0064x² and y = 2.75x - 0.0306x²;
// the book uses the rounded speed there, so the last digit can differ by one.
#[test]
fn openstax_golf_speed_for_a_distance() {
    for (angle, speed, slope, bend) in [("30", "31.9", "0.58", 0.0064), ("70", "37.0", "2.75", 0.0306)] {
        for blank in ["", "solve", " ? "] {
            let s = ok(&format!("{blank}|{angle}|||90|9.8"));
            assert_eq!(s.solved, Solved::Speed);
            let p = &s.paths[0];
            printed(p.speed, speed);
            printed(p.vy / p.vx, slope);
            near(9.8 / (2.0 * p.vx * p.vx), bend, 1e-4);
        }
    }
}

// OpenStax University Physics Vol. 1, Figure 4.15, g = 9.8: ranges at 45° for three speeds,
// and at 50 m/s for three angles.
#[test]
fn openstax_ranges() {
    for (speed, angle, range) in [(30, 45, "91.8"), (40, 45, "163"), (50, 45, "255"), (50, 15, "128"), (50, 75, "128")] {
        printed(path(&format!("{speed}|{angle}||||9.8")).range, range);
    }
}

// Printed results of other calculators for 20 m/s at 45° (read 2026-12-24).
// albert.io, g = 9.8: 2.886 s, 40.82 m, 10.20 m. pearson.com, g = 9.8: 40.8 m, 10.2 m.
// miniwebtool.com: 40.7886 m after 2.8842 s; it does not name g there, 9.80665 fits.
#[test]
fn other_calculators() {
    let p = path("20|45||||9.8");
    printed(p.time, "2.886");
    printed(p.range, "40.82");
    printed(p.top, "10.20");
    let p = path("20|45");
    printed(p.range, "40.7886");
    printed(p.time, "2.8842");
}

// A Python 3 reference that uses no formula for the answers: it finds the landing by
// bisection of y(t), and the best angle by a scan and golden section search over the range.
#[test]
fn numerical_reference_flights() {
    for (v, a, h, l, g, [time, range, top, best, farthest]) in [
        (37.0, 52.5, 1.8, 0.0, 9.81, [6.045225, 136.163696, 45.717515, 44.6352, 141.340017]),
        (14.2, -25.0, 12.0, 0.0, 9.80665, [1.067872, 13.743053, 12.0, 34.1874, 30.269705]),
        (55.0, 71.0, 0.0, 40.0, 9.8, [9.778113, 175.089318, 137.977871, 49.2810, 265.679192]),
        (9.0, 12.0, 2.5, 1.0, 1.62, [2.940009, 25.881869, 3.580682, 44.1655, 51.478151]),
        (80.0, 3.0, 100.0, -20.0, 24.79, [3.284957, 262.436383, 100.353569, 35.7496, 358.624459]),
        (18.5, 63.3, -4.0, 2.75, 3.71, [8.480557, 70.493791, 32.813205, 47.2640, 85.233812]),
    ] {
        let s = ok(&format!("{v}|{a}|{h}|{l}||{g}"));
        let p = &s.paths[0];
        near(p.time, time, 2e-6);
        near(p.range, range, 2e-6);
        near(p.top, top, 2e-6);
        let (angle, distance) = s.farthest.unwrap();
        near(angle, best, 1e-3);
        near(distance, farthest, 2e-6);
    }
}

// The same Python reference: bisection for the speed, and on both sides of the best angle.
#[test]
fn numerical_reference_targets() {
    for (a, h, l, d, g, speed) in [
        (40.0, 2.0, 3.05, 6.75, 9.81, 9.085193),
        (-15.0, 30.0, 0.0, 45.0, 9.80665, 24.354274),
        (75.0, 0.0, 12.0, 20.0, 9.8, 21.612371),
        (20.0, 1.5, 0.0, 33.0, 1.62, 8.598577),
    ] {
        near(path(&format!("|{a}|{h}|{l}|{d}|{g}")).speed, speed, 2e-6);
    }
    for (v, h, l, d, g, low, high) in [
        (25.0, 0.0, 0.0, 50.0, 9.81, 25.851092, 64.148908),
        (12.0, 2.1, 3.05, 7.0, 9.80665, 22.545837, 75.182800),
        (40.0, 35.0, 0.0, 60.0, 9.8, -20.500543, 80.244106),
        (22.0, 0.0, 15.0, 20.0, 3.71, 41.571579, 85.298319),
    ] {
        let s = ok(&format!("{v}||{h}|{l}|{d}|{g}"));
        assert_eq!((s.solved, s.paths.len()), (Solved::Angle, 2));
        near(s.paths[0].angle, low, 2e-6);
        near(s.paths[1].angle, high, 2e-6);
    }
}

// NASA/JPL "Planetary Physical Parameters", equatorial gravity; Moon and Pluto: NASA NSSDC
// fact sheets; standard gravity: ISO 80000-3. A free fall from g/2 m takes 1 s.
#[test]
fn gravity_of_planets() {
    for (name, g) in [
        ("earth", 9.80665),
        ("Moon", 1.62),
        ("MARS", 3.71),
        ("mercury", 3.70),
        ("venus", 8.87),
        ("jupiter", 24.79),
        ("saturn", 10.44),
        ("uranus", 8.87),
        ("neptune", 11.15),
        ("pluto", 0.62),
        ("", 9.80665),
        ("the moon", 1.62),
    ] {
        near(path(&format!("0|0|{}|||{name}", g / 2.0)).time, 1.0, 1e-12);
    }
}

// Exact by definition: NIST SP 811 (foot 0.3048 m, inch 0.0254 m, yard 0.9144 m, mile
// 1609.344 m) and the international knot of 1852 m per hour.
#[test]
fn units() {
    let speed = |s: &str| path(&format!("{s}|45")).speed;
    for (text, v) in [
        ("20 m/s", 20.0),
        ("36 km/h", 10.0),
        ("36kph", 10.0),
        ("60 mph", 26.8224),
        ("10 ft/s", 3.048),
        ("36 knots", 18.52),
        ("0.5 km/s", 500.0),
        ("2e1", 20.0),
        ("+20 M/S", 20.0),
    ] {
        near(speed(text), v, 1e-12);
    }
    for (text, h) in [
        ("150 cm", 1.5),
        ("2 yd", 1.8288),
        ("1 mi", 1609.344),
        ("6 ft", 1.8288),
        ("5 ft 6 in", 1.6764),
        ("5'6\"", 1.6764),
        ("5\u{2032}6\u{2033}", 1.6764),
        ("5' 6", 1.6764),
        ("6 feet", 1.8288),
        ("72 in", 1.8288),
        ("0.001 km", 1.0),
    ] {
        near(ok(&format!("20|45|{text}")).height.value, h, 1e-12);
    }
    let s = ok("88|45|6||||imperial");
    near(s.paths[0].speed, 26.8224, 1e-12);
    near(s.height.value, 1.8288, 1e-12);
    // 32.174 ft/s² is standard gravity (NIST SP 811: 32.17405).
    assert!(s.report().contains("Gravity: 32.174 ft/s² (Earth)"));
    near(ok("20|45||||32.17405 ft/s2").gravity.value, 9.80665, 1e-6);
    near(ok("20|45||||0.5 g").gravity.value, 4.903325, 1e-12);
    for angle in ["45", "45°", "45 deg", "pi/4", "π/4", "0.25 pi rad", "0.785398163397448 rad"] {
        near(ok(&format!("20|{angle}")).angle.unwrap().value, 45.0, 1e-9);
    }
    assert_eq!(ok("20|1.5708 rad").angle.unwrap().value, 90.0);
}

/// Input that people mean in two ways, and that is not guessed.
#[test]
fn ambiguous_input_is_rejected() {
    for (fields, both) in [
        ("1,500|45", ["1500", "1.500"]),
        ("20|45|1,500", ["1500", "1.500"]),
        ("20|45|10M", ["10 m", "10 mi"]),
        ("20 m/h|45", ["20 mph", "20 km/h"]),
        ("20|45|-20", ["height 20 m", "landing_height 20 m"]),
        ("20|45||||32.2", ["32.2 ft/s2", "32.2 m/s2"]),
        ("20|45||||9.81|imperial", ["9.81 m/s2", "9.81 ft/s2"]),
        ("20|45||||9.8 g", ["9.8 m/s2", "1 g"]),
        ("20|135", ["135° points backward", "use 45"]),
        ("20|45 rad", ["45 rad is 2578.31°", "without a unit"]),
        ("1 500|45", ["1500", "two numbers"]),
        ("-20|45", ["negative", "negative angle"]),
        ("20|45°30'", ["45.5", "45°30'"]),
        ("20|45|5 ft 13 in", ["5 ft 6 in", "12 inches"]),
        ("solve|solve|||30", ["Only one", "distance"]),
    ] {
        let e = err(fields);
        assert!(both.iter().all(|b| e.contains(b)), "{fields}: {e}");
    }
}

/// Input with a likely reading; the result says which one was used.
#[test]
fn chosen_reading_is_noted() {
    for (fields, note) in [
        ("12,5|45", "\"12,5\" was read as 12.5"),
        ("20|45|0,500", "\"0,500\" was read as 0.500"),
        ("1,500.5|45", "\"1,500.5\" was read as 1500.5"),
        ("1.500,5|45", "\"1.500,5\" was read as 1500.5"),
        ("20|45|1,234,567", "was read as 1234567"),
        ("20|0.785", "0.785 was read as degrees"),
        ("20|45|5.11 ft", "not as 5 ft 11 in"),
        ("20|45||||-9.8", "minus sign was dropped"),
        ("60|45|||||imperial", "60 was read as feet per second"),
        ("20|45||||32.2|imperial", "32.2 was read as ft/s²"),
        ("30|45||10", "passes the landing height twice"),
    ] {
        let s = ok(fields);
        assert!(s.notes.iter().any(|n| n.contains(note)), "{fields}: {:?}", s.notes);
        assert!(s.report().contains(&format!("Note: {}", s.notes[0])));
    }
    assert!(ok("20|45|1.5||30|9.8").notes.is_empty());
    assert!(ok("20|0.785 rad").notes.is_empty());
}

#[test]
fn errors_say_what_to_do() {
    for (fields, text) in [
        ("", "Enter a speed and an angle"),
        ("20", "angle is missing"),
        ("|45", "speed is missing"),
        ("solve|45", "enter the distance"),
        ("abc|45", "does not start with a number"),
        ("é😀|45", "does not start with a number"),
        ("20 é😀|45", "is not a known unit"),
        ("20 m|45", "is a unit of length. Use m/s"),
        ("20|45|3 m/s", "is a unit of speed. Use m, cm"),
        ("20|45|1/2", "Write 0.5 instead of 1/2"),
        ("1.2.3|45", "dots and commas are not clear"),
        ("1,23,456|45", "dots and commas are not clear"),
        ("1e400|45", "too large"),
        ("1e9|45", "between 0.001 and 100000 m/s"),
        ("20|45|1e9", "10000 km"),
        ("20|45||||0", "gravity cannot be 0"),
        ("20|45||||1e6", "between 0.01 and 1000"),
        ("20|45||||krypton", "one of: earth, moon"),
        ("20|45|||||nautical", "metric or imperial"),
        ("20|45|||0", "more than 0"),
        ("20|45|||-5", "more than 0"),
        ("20|45||||||1", "from 2 to 500"),
        ("20|45||||||501", "from 2 to 500"),
        ("20|45||||||2.5", "from 2 to 500"),
        ("20|45||||||NaN", "from 2 to 500"),
        ("20|0", "on the ground from the start"),
        ("20|-10", "on the ground from the start"),
        ("0|45", "nothing moves"),
        ("20|45||20", "its highest point is 10.1972 m"),
        ("20|-45||1", "never gets up to the landing height"),
        ("|90|||10", "vertical launch"),
        ("|5||10|10", "The angle must be more than 45°"),
        // v² = g d, so v = sqrt(9.80665 · 100) = 31.3156 m/s.
        ("20||||100", "The lowest speed that reaches it is 31.3156 m/s, at 45°"),
        ("0||||100", "too slow"),
        // The reason for an error can be how the input was read.
        ("40||||90||imperial", "at 45°. Note: speed: 40 was read as feet per second"),
    ] {
        let e = err(fields);
        assert!(e.contains(text), "{fields}: {e}");
    }
    let long = "9".repeat(MAX_CHARS + 1);
    assert!(err(&format!("{long}|45")).contains("longer than 60 characters"));
    assert!(err(&format!("20|{}", "é".repeat(100_000))).contains("longer than 60 characters"));
    assert!(try_solve(&format!("20{}m/s|45", " ".repeat(MAX_CHARS - 5))).is_ok());
}

#[test]
fn no_rounding_noise() {
    let r = ok("12|90||||||5").report();
    assert!(r.starts_with("Range: 0 m\nMaximum height: 7.34196 m, after 1.22366 s at a distance of 0 m\n"), "{r}");
    assert!(r.contains("Path: x = 0 (vertical)") && r.contains("horizontal 0 m/s, vertical -12 m/s"));
    assert!(r.contains("\n1.22366,0,7.34196,0,0,0\n") && r.ends_with("\n2.44732,0,0,0,-12,12"), "{r}");
    assert!(!r.contains("-0,") && !r.contains(",-0") && !r.contains("e-"));
    assert_eq!(sig(0.1 + 0.2), "0.3");
    assert_eq!((sig(-0.0), sig(1234567.4), sig(0.00012345678), sig(999999.7)), ("0".into(), "1234567".into(), "0.000123457".into(), "1000000".into()));
    // A landing height equal to the highest point, written with 15 digits.
    near(path("20|45||10.1971621297792").time, 1.4421, 1e-4);
}

#[test]
fn height_at_a_distance() {
    // y = h + x tan(a) - g x² / (2 v² cos² a) = 1.5 + 30 - 9.8 · 900 / 400 = 9.45
    let s = ok("20|45|1.5||30|9.8");
    assert!(matches!(s.at, Some(At::Height { y, .. }) if (y - 9.45).abs() < 1e-12));
    assert!(s.report().contains("At a distance of 30 m: height 9.45 m after 2.12132 s, coming down"));
    assert_eq!(ok("20|45|||50").at, Some(At::LandedBefore));
    assert_eq!(ok("20|90|||50").at, Some(At::Vertical));
    // The range itself, as printed.
    assert!(ok("20|45|||40.7886").report().contains("At a distance of 40.7886 m: height 0"));
}

#[test]
fn target_hit_on_the_way_up() {
    let s = ok("|45||3.05|4.6");
    assert!(s.paths[0].rising());
    assert_eq!(s.paths[0].top, 3.05);
    let r = s.report();
    assert!(r.contains("on the way up") && r.contains("above the horizontal"), "{r}");
    // 29.6985 is sqrt(9.8 · 90) = 29.698485 rounded; 29.6984 is a little less.
    let s = ok("29.6984||||90|9.8");
    assert_eq!(s.paths.len(), 1);
    near(s.paths[0].angle, 45.0, 1e-9);
}

/// The formulas of the page, worked out by hand: t = (vy + sqrt(vy² + 2gh)) / g with
/// vy = sqrt(200), and halfway vy = (14.1421 - 15.1460) / 2 = -0.5019.
#[test]
fn full_report() {
    assert_eq!(
        ok("72 km/h|45|1.5|||9.8||3").report(),
        "Range: 42.2649 m\n\
         Maximum height: 11.7041 m (10.2041 m above the launch), after 1.44308 s at a distance of 20.4082 m\n\
         Flight time: 2.98858 s\n\
         Impact: 20.722 m/s at 46.963° below the horizontal\n\
         Velocity at launch: horizontal 14.1421 m/s, vertical 14.1421 m/s\n\
         Velocity at impact: horizontal 14.1421 m/s, vertical -15.146 m/s\n\
         Path: y = 1.5 + x - 0.0245x² (x and y in m)\n\n\
         Used for this result\n\
         Launch speed: 20 m/s (72 km/h)\n\
         Launch angle: 45°\n\
         Launch height: 1.5 m\n\
         Landing height: 0 m\n\
         Gravity: 9.8 m/s²\n\
         Air resistance, wind and spin are ignored.\n\n\
         Farthest possible at this speed: 42.2897 m, at 43.9843°\n\n\
         time_s,x_m,y_m,vx_m_per_s,vy_m_per_s,speed_m_per_s\n\
         0,0,1.5,14.1421,14.1421,20\n\
         1.49429,21.1325,11.6912,14.1421,-0.50191,14.151\n\
         2.98858,42.2649,0,14.1421,-15.146,20.722"
    );
}

#[test]
fn pictures() {
    for fields in ["20|45", "20|45|1.5||30", "9.5||2.1|3.05|4.6", "12|90", "0|0|5", "20|89.9", "300|0.1", "1e5|45||||0.01", "0.001|45||||1000", "15|-89|1e7", "20|45|||9999 km", "|45||3.05|4.6", "20|45|-1e7|-1e7"] {
        let svg = ok(fields).svg();
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>") && svg.len() < 12_000, "{fields}");
        assert!(!svg.contains("NaN") && !svg.contains("inf"), "{fields}: {svg}");
        assert_eq!(svg.matches("<text").count(), svg.matches("</text>").count());
    }
    let svg = ok("9.5||2.1|3.05|4.6").svg();
    assert_eq!(svg.matches("stroke-linecap").count(), 2);
    assert!(svg.contains("Low: 27.7193°") && svg.contains("High: 73.9494°"));
}

#[test]
fn table_sizes() {
    for (fields, lines) in [("20|45||||||500", 501), ("20||||30|||500", 2 * 501)] {
        let r = ok(fields).report();
        assert_eq!(r.lines().filter(|l| l.matches(',').count() == 5).count(), lines);
    }
}
