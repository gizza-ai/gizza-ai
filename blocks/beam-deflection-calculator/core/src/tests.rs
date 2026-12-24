//! Expected values come from outside this code; the source is named at each test.
use crate::*;

/// support|span|overhang|loads|E|section|depth|limit|position|units
fn try_solve(fields: &str) -> Result<Solution, String> {
    let mut f = fields.split('|');
    let mut next = || f.next().unwrap_or("");
    solve(&Input { support: next(), span: next(), overhang: next(), loads: next(), elastic_modulus: next(), section: next(), depth: next(), limit: next(), position: next(), units: next() })
}

#[track_caller]
fn ok(fields: &str) -> Solution {
    try_solve(fields).unwrap_or_else(|e| panic!("{fields}: {e}"))
}

#[track_caller]
fn err(fields: &str) -> String {
    match try_solve(fields) {
        Ok(s) => panic!("{fields} was accepted:\n{}", s.report()),
        Err(e) => e,
    }
}

#[track_caller]
fn load_err(load: &str, part: &str) {
    let e = err(&format!("|6 m||{load}"));
    assert!(e.contains(part), "{load}: {e}");
}

/// Equal to a printed value, within half of its last digit.
#[track_caller]
fn printed(value: f64, print: &str) {
    let decimals = print.split_once('.').map_or(0, |(_, d)| d.len() as i32);
    let expected: f64 = print.parse().unwrap();
    assert!((value - expected).abs() <= 0.5000001 * 10f64.powi(-decimals), "{value} is not {print}");
}

#[track_caller]
fn near(value: f64, expected: f64, relative: f64) {
    assert!((value - expected).abs() <= relative * expected.abs().max(1e-12), "{value} is not {expected}");
}

fn deflection(s: &Solution) -> f64 {
    s.largest(Kind::Deflection, 0.0, s.beam.total)
}
fn moment(s: &Solution) -> f64 {
    s.largest(Kind::Moment, 0.0, s.beam.total)
}
fn sagging(s: &Solution) -> Extreme {
    s.extreme(Kind::Moment, true).unwrap()
}
fn down(s: &Solution) -> Extreme {
    s.extreme(Kind::Deflection, false).unwrap()
}

// engineeringtoolbox.com/beam-stress-deflection-d_1312.html (2026-12-24): UB 305x127x42,
// 5000 mm, 6 N/mm: 2.98 mm and 34.3 MPa. W12x35, 100 in, 100 lb/in: 0.016 in and 2741 psi;
// 10000 lb at the center: 0.025 in and 5482 psi.
#[test]
fn engineering_toolbox_simple_beams() {
    let s = ok("simply-supported|5000 mm||6 N/mm|200 GPa|81960000 mm4|300 mm");
    printed(deflection(&s) * 1e3, "2.98");
    printed(s.stress(moment(&s)).unwrap() / 1e6, "34.3");
    let s = ok("|100 in||100 lb/in|29000000 psi|285 in4|12.5 in");
    printed(deflection(&s) / 0.0254, "0.016");
    printed(s.stress(moment(&s)).unwrap() / 6894.757293168, "2741");
    let s = ok("|100 in||10000 lb at 50 in|29000 ksi|285 in^4|12.5 in");
    printed(deflection(&s) / 0.0254, "0.025");
    printed(s.stress(moment(&s)).unwrap() / 6894.757293168, "5482");
}

// engineeringtoolbox.com/cantilever-beams-d_1848.html (2026-12-24): 3000 N at the end of
// 5000 mm, 8196 cm⁴, 200 GPa: 1.5e4 Nm, 7.6 mm and 27.4 MPa.
// beam-calculator.github.io (2026-12-24): 8 kN at 3 m, 210 GPa, 3200 cm⁴: 10.71 mm.
#[test]
fn published_cantilevers() {
    let s = ok("cantilever|5000 mm||3000 N at end|200 GPa|8196 cm4|300 mm");
    near(moment(&s), 1.5e4, 1e-12);
    printed(deflection(&s) * 1e3, "7.6");
    // The page cuts off 27.45 instead of rounding it.
    near(s.stress(moment(&s)).unwrap() / 1e6, 27.4, 0.0025);
    assert_eq!(sig(s.beam.left_force), "3000");
    printed(deflection(&ok("cantilever|3 m||8 kN at 3 m|210 GPa|3200 cm4")) * 1e3, "10.71");
}

// omnicalculator.com/construction/beam-deflection (2026-12-24): bench of 1.5 m, 30 cm x 4 cm,
// 6800 MPa, 400 N at the center: 160 cm⁴ and 2.5850 mm; 4 m, 45 kN, 2.4e5 N/mm², 72e6 mm⁴:
// 3.47 mm; 20 cm x 30 cm: 45000 cm⁴, and 20000 cm⁴ on its side.
#[test]
fn omni_examples() {
    let s = ok("|1.5 m||400 N at midspan|6,8 GPa|rectangle 30 x 4 cm");
    printed(s.section.as_ref().unwrap().inertia * 1e8, "160.0");
    printed(deflection(&s) * 1e3, "2.5850");
    printed(deflection(&ok("|4 m||45 kN|2.4 x 10^5 N/mm²|72×10⁶ mm⁴")) * 1e3, "3.47");
    near(ok("|4 m||1 kN||20 x 30 cm").section.unwrap().inertia, 45000e-8, 1e-12);
    near(ok("|4 m||1 kN||rect 30 cm x 20 cm").section.unwrap().inertia, 20000e-8, 1e-12);
}

// engineeringtoolbox.com/beams-fixed-end-d_560.html (2026-12-24), F = q = L = 1, EI = 1.
#[test]
fn propped_cantilever_table() {
    let unit = |loads: &str| ok(&format!("propped-cantilever|1 m||{loads}"));
    let s = unit("1 N/m");
    near(s.beam.left_moment, -1.0 / 8.0, 1e-12);
    near(sagging(&s).value, 9.0 / 128.0, 1e-12);
    near(sagging(&s).places[0].0, 0.625, 1e-9);
    near(s.beam.left_force, 5.0 / 8.0, 1e-12);
    near(s.beam.right_force, 3.0 / 8.0, 1e-12);
    printed(1.0 / deflection(&s), "185");
    // Printed as 0.579; exactly it is (15 - sqrt(33)) / 16, the zero of the slope.
    near(down(&s).places[0].0, (15.0 - 33f64.sqrt()) / 16.0, 1e-9);
    near(s.beam.value(Kind::Deflection, 0.5, true), -1.0 / 192.0, 1e-12);
    // Declining to the roller.
    let s = unit("1 to 0 N/m");
    near(s.beam.left_moment, -1.0 / 15.0, 1e-12);
    near(s.beam.left_force, 0.4, 1e-12);
    near(s.beam.right_force, 0.1, 1e-12);
    printed(1.0 / deflection(&s), "419");
    printed(1.0 / sagging(&s).value, "33.5"); // Printed as 33.6; exactly it is 15 * sqrt(5).
    printed(sagging(&s).places[0].0, "0.553");
    printed(down(&s).places[0].0, "0.553");
    // End moment.
    let s = unit("1 Nm ccw at 1 m");
    near(s.beam.left_moment, -0.5, 1e-12);
    near(s.beam.left_force.abs(), 1.5, 1e-12);
    printed(1.0 / deflection(&s), "27");
    near(down(&s).places[0].0, 2.0 / 3.0, 1e-9);
    // Point load with a = 0.3, b = 0.7.
    let (a, b): (f64, f64) = (0.3, 0.7);
    let s = unit("1 N at 0.3 m");
    near(s.beam.left_moment, -a * b * (1.0 + b) / 2.0, 1e-12);
    near(s.beam.left_force, b * (3.0 - b * b) / 2.0, 1e-12);
    near(s.beam.right_force, a * a * (b + 2.0) / 2.0, 1e-12);
    near(s.beam.value(Kind::Deflection, a, true), -a.powi(3) * b * b * (3.0 + b) / 12.0, 1e-12);
}

// engineeringtoolbox.com/beams-fixed-both-ends-support-loads-deflection-d_809.html
// (2026-12-24), F = q = L = 1, EI = 1.
#[test]
fn fixed_beam_table() {
    let unit = |loads: &str| ok(&format!("fixed-fixed|1 m||{loads}"));
    let s = unit("1 N/m");
    near(s.beam.left_moment, -1.0 / 12.0, 1e-12);
    near(s.beam.right_moment, -1.0 / 12.0, 1e-12);
    near(sagging(&s).value, 1.0 / 24.0, 1e-12);
    near(deflection(&s), 1.0 / 384.0, 1e-12);
    let s = unit("1 to 0 N/m");
    near(s.beam.left_moment, -1.0 / 20.0, 1e-12);
    near(s.beam.right_moment, -1.0 / 30.0, 1e-12);
    near(s.beam.left_force, 7.0 / 20.0, 1e-12);
    near(s.beam.right_force, 3.0 / 20.0, 1e-12);
    printed(1.0 / deflection(&s), "764");
    printed(down(&s).places[0].0, "0.475");
    near(s.beam.value(Kind::Deflection, 0.5, true), -1.0 / 768.0, 1e-12);
    let (a, b): (f64, f64) = (0.3, 0.7);
    let s = unit("1 N at 0.3 m");
    near(s.beam.left_moment, -a * b * b, 1e-12);
    near(s.beam.right_moment, -a * a * b, 1e-12);
    near(sagging(&s).value, 2.0 * a * a * b * b, 1e-12);
    near(s.beam.value(Kind::Deflection, a, true), -(a * b).powi(3) / 3.0, 1e-12);
    // Uniform load on the first 0.4.
    let s = unit("1 N/m from 0 to 0.4 m");
    near(s.beam.left_moment, -(0.16 / 6.0) * (3.0 - 1.6 + 1.5 * 0.16), 1e-12);
    near(s.beam.right_moment, -(0.16 / 3.0) * (0.4 - 0.75 * 0.16), 1e-12);
}

// mathalino.com, Strength of Materials, problem 403, mirrored (2026-12-24): supports 5 m apart,
// 50 kN at 2 m, 30 kN at the end of a 1 m overhang: reactions 24 and 56 kN, moments 48 and
// -30 kNm, shears 24, -26 and 30 kN.
#[test]
fn mathalino_overhang() {
    let s = ok("|5 m|1 m|50 kN at 2 m; 30 kN at right end");
    near(s.beam.left_force, 24e3, 1e-12);
    near(s.beam.right_force, 56e3, 1e-12);
    near(sagging(&s).value, 48e3, 1e-12);
    let hogging = s.extreme(Kind::Moment, false).unwrap();
    near(hogging.value, -30e3, 1e-12);
    near(hogging.places[0].0, 5.0, 1e-12);
    near(s.extreme(Kind::Shear, true).unwrap().value, 30e3, 1e-12);
    near(s.extreme(Kind::Shear, false).unwrap().value, -26e3, 1e-12);
}

// A finite element program written for this check (Hermite beam elements with consistent
// loads, Python with 50 digits; it shares no code with this one). 2500 random beams agreed
// to 1e-11; these four come from it too: left and right reaction in N, deflection in m at x.
#[test]
fn finite_element_reference() {
    for (beam, left, right, x, y) in FINITE_ELEMENTS {
        let s = ok(beam);
        near(s.beam.left_force, left, 1e-10);
        near(s.beam.right_force, right, 1e-10);
        near(s.beam.value(Kind::Deflection, x / s.span.value, true) * s.factor(Kind::Deflection), y, 1e-9);
    }
}

/// Beam, reactions in N, position in m and deflection in m.
const FINITE_ELEMENTS: [(&str, f64, f64, f64, f64); 4] = [
    ("simply-supported|7.3 m|2.1 m|12 kN at 1.9 m; 4 to 9 kN/m from 3.2 m to 8.6 m; 15 kNm ccw at 5 m|210 GPa|8500 cm4", 15998.630136986301, 31101.369863013697, 4.4, -0.010206417645258679),
    ("cantilever|2.7 m|0 m|1.5 kN up at end; 7 kN/m from 0.4 m to 2.2 m; 2 kNm cw at 1.3 m|70 GPa|640 cm4", 11100.0, 0.0, 2.5, -0.044877232142857146),
    ("fixed-fixed|9.4 m|0 m|31 kN at 6.6 m; 0 to 11 kN/m from 0 to 5.1 m; 8 kNm cw at 3.3 m|200 GPa|12510 cm4", 24698.222684279976, 34351.77731572002, 4.0, -0.006906931963854051),
    ("propped-cantilever|4.8 m|0 m|5 kN at 1.1 m; 6 to 1 kN/m from 2 m to 4.8 m; 3 kNm ccw at 4 m|11 GPa|20600 cm4", 10508.632631655093, 4291.367368344908, 3.1, -0.00541671799305731),
];

/// Two readings: refused, with a message that says how to write each of them.
#[test]
fn ambiguous_input_is_refused() {
    load_err("1,500 N at 2 m", "Write 1500 or 1.500");
    load_err("-10 kN at 2 m", "down or up");
    load_err("-4 kNm at 2 m", "clockwise or counterclockwise");
    load_err("10 at 2 m", "Write 10 kN for a point load, 10 kN/m for a uniform load");
    load_err("uniform 10 kN", "If it is the total, divide it");
    load_err("triangular 6 kN/m", "0 to 6 kN/m if it grows");
    load_err("5 t at 2 m", "2000 lb");
    load_err("3 mN at 2 m", "3 MN or 0.003 N");
    load_err("4 kNm at 2 m; 1 kN at 3 m", "direction matters");
    load_err("10 kN at 1 m from midspan", "either side");
    load_err("10 kN at end", "left end or right end");
    load_err("10 kN at 1 m and 3 m", "Separate loads with a semicolon");
    load_err("5 kN/m over 3 m", "starts and ends");
    load_err("3 kN/m2", "load per area");
    assert!(err("|6000 mm||5 kN at 2").contains("could be 2 mm or 2 m"));
    assert!(err("|120 in||5 kip at 5").contains("could be 5 in or 5 ft"));
    assert!(err("|6000 mm|1|5 kN at 2 m").contains("overhang: 1 has no unit and could be 1 mm or 1 m"));
    assert!(err("|20||5 kip").contains("Write 20 ft or 20 m"));
    assert!(err("fixed|6 m||5 kN").contains("one or both ends"));
    assert!(err("cantilever|6 m||5 kN at 2 m from the left").contains("from the fixed end or from the free end"));
    assert!(err("|6 m|2 m|5 kN at middle").contains("midspan"));
    assert!(err("|6 m|2 m|5 kN at 1 m from the right support").contains("either side"));
    assert!(err("|6 m|2 m|5 kN/m over the span").contains("overhang"));
    assert!(err("|6 m||5 kN|200").contains("200 GPa, 200 MPa or 200 ksi"));
    assert!(err("|6 m||5 kN|200 GPa|8196").contains("8196 cm4, 8196 mm4 or 8196 in4"));
    assert!(err("|6 m||5 kN|200 GPa|2x10").contains("has no unit"));
    assert!(err("|6 m||5 kN|200 GPa|8196 cm4||10").contains("10 mm or 10 in for a length, or L/10"));
    assert!(err("|6 m||5 kN|200 GPa|tube 60 x 54 mm").contains("not the inside diameter"));
}

/// Two readings where one is much more likely: used, and named in a note.
#[test]
fn chosen_reading_is_noted() {
    for (fields, note) in [
        ("|6 m||12,5 kN at 2 m", "\"12,5\" was read as 12.5"),
        ("|6 m||10 kN", "put at midspan"),
        ("cantilever|6 m||10 kN", "put at the free end"),
        ("|6 m||4 kNm at 2 m", "read as clockwise"),
        ("|6 m||10 k at 2 m", "k was read as kips"),
        ("|6 m||100 kg at 2 m", "weight, 980.665 N"),
        ("|6 m|1 m|5 kN/m", "with the overhang"),
        ("|60||5 kN at 2", "60 was read as 60 m"),
        ("|5.11 ft||5 lb at 2", "not as 5 ft 11 in"),
        ("|6 m||5 kN|steel|8196 cm4", "Eurocode 3 uses 210 GPa"),
        ("|6 m||5 kN|11 GPa|2 x 10 in", "1.5 x 9.25 in"),
        ("|6 m||5 kN|11 GPa|200 x 50 mm", "lies flat"),
        ("|6 m||5 kN|11 GPa|8196 cm4||360", "360 was read as L/360"),
        ("cantilever|6 m||5 kN|11 GPa|8196 cm4||L/180", "twice this length"),
        ("|6 m||5 kN|200 MPa|8196 cm4", "Check the unit"),
    ] {
        let s = ok(fields);
        assert!(s.notes.iter().any(|n| n.contains(note)), "{fields}: {:?}", s.notes);
    }
}

#[test]
fn ways_to_write_the_same_load() {
    let expected = ok("|6 m||10 kN at 2 m; 5 kN/m").report();
    let expected = expected.split("\nNote").next().unwrap().trim_end();
    for loads in [
        "10kN@2m;5kN/m", "10 kN down at 2 m\n5 kN/m over the full span", "10000 N at L/3 + 5 N/mm", "point load of 10 kN at 4 m from the right end, uniform load 5 kN/m from 0 to 6 m",
        "1e4 N at 200 cm; udl 5000 N/m from 0 to L", "0.01 MN at 2; 5 to 5 kN/m", "10 KN at 2 m; 5 kN per m",
    ] {
        assert_eq!(ok(&format!("|6 m||{loads}")).report().split("\nNote").next().unwrap().trim_end(), expected, "{loads}");
    }
    for (load, newton_meters) in [("1 kip-ft", 1355.8179483314), ("1 ft-lb", 1.3558179483314), ("1 lb·in", 0.1129848290276), ("1 kN.m", 1000.0), ("1 k-ft", 1355.8179483314), ("1 Nmm", 0.001)] {
        // Factors: NIST SP 811, appendix B.8.
        near(moment(&ok(&format!("cantilever|1 m||{load} cw at end"))), newton_meters, 1e-12);
    }
    for (load, newtons) in [("1 plf", 14.593902937206), ("1 klf", 14593.902937206), ("1 lb/in", 175.12683524648), ("1 kgf/m", 9.80665)] {
        near(ok(&format!("cantilever|1 m||{load}")).beam.left_force, newtons, 1e-12);
    }
    // Both ends of a stretch have the unit that one of them has.
    for loads in ["1 kN/m from 1 to 3 ft", "1 kN/m from 1 ft to 3"] {
        near(ok(&format!("cantilever|6 m||{loads}")).beam.left_force, 609.6, 1e-12);
    }
}

#[test]
fn signs_and_symmetry() {
    // Upward load: everything is reversed.
    let (a, b) = (ok("|6 m||10 kN at 2 m"), ok("|6 m||10 kN up at 2 m"));
    near(down(&a).value, -b.extreme(Kind::Deflection, true).unwrap().value, 1e-12);
    assert!(b.notes.iter().any(|n| n.contains("hold the beam down")));
    // Loads that cancel leave nothing, and no rounding noise.
    let s = ok("|6 m||3.3 kN at 1.7 m; 3.3 kN up at 1.7 m");
    assert!(s.report().contains("Largest deflection: 0\n") && s.extreme(Kind::Shear, true).is_none());
    // Four-point bending: the moment is constant between the loads.
    let s = ok("|6 m||9 kN at 2 m; 9 kN at 4 m");
    assert!(s.report().contains("Largest sagging moment: 18 kN·m, from 2 m to 4 m"), "{}", s.report());
    assert!(ok("|6 m||9 kN at 0").notes.iter().any(|n| n.contains("directly on the supports")));
    assert!(ok("|6 m||9 kN/m||||||").report().contains("Largest deflection: 151.875 kN·m³ / EI down, at 3 m"));
}

#[test]
fn deflection_limit() {
    // 6 m, 5 kN/m, 210 GPa, 8500 cm⁴: 4.73 mm (beam-calculator.github.io); 6 m / 360 = 16.67 mm.
    let limit = |l: &str| ok(&format!("|6 m||5 kN/m|210 GPa|8500 cm4||{l}")).report();
    assert!(limit("L/360").contains("Limit L/360 = 16.6667 mm: met, the deflection is 28.4% of it"));
    assert!(limit("span/2000").contains("exceeded"));
    assert!(limit("4 mm").contains("Limit 4 mm: exceeded"));
    // Exactly at the limit: 48 EI / (P L²) = 480 for P = 1 kN, L = 10 m, EI = 1e6 N·m².
    assert!(ok("|10 m||1 kN|10 GPa|10000 cm4||L/480").report().contains("met, the deflection is 100.0%"));
    assert!(ok("|6 m||5 kN||||L/360").notes.iter().any(|n| n.contains("was not checked")));
    // The overhang is checked against its own length.
    assert!(ok("|5 m|1 m|50 kN at 2 m; 30 kN at 6 m|200 GPa|8196 cm4||L/360").report().contains("Limit of the overhang L/360 = 2.77778 mm: met"));
}

#[test]
fn wrong_input_is_explained() {
    for (fields, part) in [
        ("|||5 kN", "span is missing"),
        ("|6 m||", "loads is missing"),
        ("|6 m||;;", "loads is empty"),
        ("|0||5 kN", "more than 0"),
        ("|-6 m||5 kN", "more than 0"),
        ("|6000||5 kN", "write 6000 mm"),
        ("|1000.1 m||5 kN", "at most 1000 m"),
        ("|6 é😀||5 kN", "not a known unit of length"),
        ("|6 m||0 kN", "nothing bends"),
        ("|6 m||10 kN at 7 m", "from 0 at the left end to 6 m"),
        ("|6 m||10 kN at -1 m", "outside the beam"),
        ("|6 m||10 kN 2 m", "with a semicolon between loads"),
        ("|6 m||10 kN at é😀", "position"),
        ("cantilever|6 m||10 kN at /😀'.end", "position"),
        ("|6 m||5 kN/m from 3 m to 1 m", "to the right"),
        ("|6 m||5 kN/m from 2 m to 2 m", "to the right"),
        ("|6 m||2 to 6 kN at 2 m", "only a load per length"),
        ("|6 m||4 kNm", "where the moment acts"),
        ("|6 m||4 kN cw at 1 m", "down or up"),
        ("cantilever|6 m|1 m|4 kN", "only works with support simply-supported"),
        ("|6 m|-1 m|4 kN at 1 m", "cannot be negative"),
        ("|6 m|61 m|4 kN at 1 m", "at most 10 times"),
        ("|6 m||4 kN|wood", "Wood and concrete"),
        ("|6 m||4 kN|0 GPa", "between 0.1 MPa"),
        ("|6 m||4 kN|-200 GPa", "between 0.1 MPa"),
        ("|6 m||4 kN||IPE 300", "not built in"),
        ("|6 m||4 kN||W12x35", "not built in"),
        ("|6 m||4 kN||557 cm3", "section modulus"),
        ("|6 m||4 kN||50 cm2", "an area"),
        ("|6 m||4 kN||300 mm", "which shape"),
        ("|6 m||4 kN||0 cm4", "more than 0"),
        ("|6 m||4 kN||box 100 x 5 mm", "needs three"),
        ("|6 m||4 kN||100 cm4|0 mm", "depth must be more than 0"),
        ("|6 m||4 kN||50 x 100 mm|100 mm", "depth is not needed"),
        ("|6 m||4 kN|||100 mm", "together with section"),
        ("|6 m||4 kN||||L/0", "cannot be read"),
        ("|6 m||4 kN|||||7 m", "outside the beam"),
        ("|6 m||4 kN||||||si", "auto, metric or imperial"),
        ("continuous|6 m||4 kN", "must be simply-supported"),
    ] {
        let e = err(fields);
        assert!(e.contains(part), "{fields}: {e}");
    }
}

#[test]
fn size_limits() {
    let many = |n: usize| try_solve(&format!("|6 m||{}", vec!["1 kN at 1 m"; n].join(";")));
    assert!(many(MAX_LOADS).is_ok());
    assert!(many(MAX_LOADS + 1).unwrap_err().contains("at most 20 loads; these are 21"));
    let long = |n: usize| try_solve(&format!("|6 m||{}1 kN at 1 m", "0".repeat(n - 11)));
    assert!(long(MAX_LOAD_CHARS).is_ok());
    assert!(long(MAX_LOAD_CHARS + 1).unwrap_err().contains("longer than 1000 characters"));
    assert!(try_solve(&format!("|{}6||1 kN", "é".repeat(200_000))).unwrap_err().contains("longer than 60 characters"));
    // Extreme but allowed sizes give finite numbers in the text and the picture.
    for fields in ["|0.001 mm||1000000000 kN|0.1 MPa|1e-8 mm4", "|1000 m|10000 m|0.000001 N at end|2000 GPa|1000000 m4", "|1000 m||1000000000 kN/m from 0 to 1 mm|0.1 MPa|1 mm4"] {
        let s = ok(fields);
        for text in [s.report(), s.svg()] {
            assert!(!text.contains("NaN") && !text.contains("inf"), "{fields}\n{text}");
        }
    }
}
