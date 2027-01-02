use super::*;

fn room(size: &str) -> Input<'_> {
    Input { surface: "room", size, ..Default::default() }
}

fn walls(size: &str) -> Input<'_> {
    Input { surface: "walls", size, ..Default::default() }
}

fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} is not {b}");
}

fn mix(paint: &Paint) -> Vec<(&str, u64)> {
    paint.least_left_over.iter().map(|c| (c.can_size.as_str(), c.count)).collect()
}

/// almanac.com, "How Much Paint Do I Need?": a room of 10 x 15 ft, 8 ft high, has 400 sq ft of wall.
/// Two doors of 21 and two windows of 15 sq ft leave 328, so 1 gallon at 400 sq ft is one coat.
/// The ceiling of 150 sq ft takes two quarts.
#[test]
fn published_almanac() {
    let r = calculate(&Input { doors: "2", windows: "2", coats: Some(1.0), coverage: "400 sq ft/gal", ceiling: "separate_paint", ..room("10 ft x 15 ft x 8 ft") }).unwrap();
    assert_eq!((r.wall_area_sq_ft, r.openings_area_sq_ft, r.ceiling_area_sq_ft), (400.0, 72.0, 150.0));
    assert_eq!((r.paints[0].area_sq_ft, r.paints[0].cans, r.paints[0].used_for), (328.0, 1, "walls"));
    assert_eq!((r.paints[1].used_for, mix(&r.paints[1])), ("ceiling", vec![("1 US qt", 2)]));
}

/// thisoldhouse.com, "How Much Paint Do I Need?": 20 x 10 ft, 8 ft high: 480 sq ft, less two windows
/// of 10 and two doors of 20 is 420. Two coats at 400 sq ft: 2.1 gallons, so 2 gallons and a quart,
/// or 3 gallons. The ceiling: 200 sq ft, half a gallon for one coat, a gallon for two.
/// Primer at 300 sq ft: 1.4, so 2 gallons.
#[test]
fn published_this_old_house() {
    let base = Input { doors: "2 x 20 sq ft", windows: "2 x 10 sq ft", ..room("20 ft x 10 ft x 8 ft") };
    let r = calculate(&Input { coverage: "400 sq ft per gallon", ceiling: "separate_paint", ..base }).unwrap();
    assert_eq!((r.wall_area_sq_ft, r.paints[0].area_sq_ft, r.paints[0].us_gallons, r.paints[0].cans), (480.0, 420.0, 2.1, 3));
    assert_eq!(mix(&r.paints[0]), [("1 US gal", 2), ("1 US qt", 1)]);
    assert_eq!((r.paints[1].us_gallons, r.paints[1].cans), (1.0, 1));
    let base = Input { doors: "2 x 20 sq ft", windows: "2 x 10 sq ft", ..room("20 ft x 10 ft x 8 ft") };
    let primer = calculate(&Input { coverage: "300 sq ft/gal", coats: Some(1.0), ..base }).unwrap();
    assert_eq!((primer.us_gallons, primer.cans), (1.4, 2));
}

/// bobvila.com, "How Much Paint Do I Need?": 500 sq ft, two coats at 325 sq ft per gallon: 3.08 gallons,
/// so 4 gallons, or 3 gallons and a quart. A 12 x 10 ft wall without a 4 x 6 ft window is 96 sq ft,
/// without a 3 x 6 ft door 102; walls of 12 x 10 and 10 x 10 ft are 220.
#[test]
fn published_bob_vila() {
    let r = calculate(&Input { coverage: "325 sq ft/gal", ..walls("500 sq ft") }).unwrap();
    near(r.us_gallons, 3.08, 0.005);
    assert_eq!((r.cans, mix(&r.paints[0])), (4, vec![("1 US gal", 3), ("1 US qt", 1)]));
    assert_eq!(calculate(&Input { windows: "4 ft x 6 ft", ..walls("12 ft x 10 ft") }).unwrap().area_to_paint_sq_ft, 96.0);
    assert_eq!(calculate(&Input { doors: "3 ft x 6 ft", ..walls("12 ft x 10 ft") }).unwrap().area_to_paint_sq_ft, 102.0);
    assert_eq!(calculate(&walls("12 ft x 10 ft; 10 ft x 10 ft")).unwrap().area_to_paint_sq_ft, 220.0);
}

/// gigacalculator.com, paint calculation example: rooms of 12 x 15 and 12 x 18 ft, 8 ft high, are 912 sq ft;
/// four windows of 3 x 4 ft and two doors of 19.4 sq ft leave 825.2. Two coats at 108 sq ft per
/// gallon: 15.2 (cut off) gallons, so 16.
#[test]
fn published_two_rooms() {
    let r = calculate(&Input { doors: "2 x 19.4 sq ft", windows: "4 x 3 ft x 4 ft", coverage: "108 sq ft/gal", ..room("12 ft x 15 ft x 8 ft; 12 ft x 18 ft x 8 ft") }).unwrap();
    assert_eq!((r.wall_area_sq_ft, r.area_to_paint_sq_ft, r.cans), (912.0, 825.2, 16));
    near(r.us_gallons, 15.25, 0.05);
}

/// resene.co.nz (a paint maker), "How much paint do I need?": four walls of 3.5 m, 3 m high, are 42 m2. Two
/// coats at 11 m2 per litre: 7.6 litres, so buy 8.
#[test]
fn published_resene() {
    let r = calculate(&Input { coverage: "11 m2/L", can_size: "1 L", ..walls("4 x 3.5 m x 3 m") }).unwrap();
    assert_eq!((r.area_to_paint_sq_m, r.cans), (42.0, 8));
    near(r.liters, 7.6, 0.05);
}

/// dulux.com.pk: 4 x 6 m, 2.5 m high: 20 x 2.5 = 50 m2, so paint for 100 m2 with two coats.
/// idealhome.co.uk: 4 x 4 m, 2.5 m high: 40 m2, 80 with two coats.
#[test]
fn published_perimeter_times_height() {
    for (size, area, litres) in [("4 m x 6 m x 2.5 m", 50.0, 10.0), ("4 m x 4 m x 2.5 m", 40.0, 8.0)] {
        let r = calculate(&room(size)).unwrap();
        // 10 m2 per litre is the metric default.
        assert_eq!((r.wall_area_sq_m, r.liters, r.coverage_sq_m_per_liter), (area, litres, 10.0));
    }
}

/// Benjamin Moore UK data sheet for Regal Select Matte (N548): 37.1 - 41.8 m2 (400 - 450 sq ft) per gallon.
/// NIST Handbook 44, appendix C: 1 US gallon is 3.785 411 784 L, 1 UK gallon 4.546 09 L, 1 sq ft 0.092 903 04 m2.
#[test]
fn published_units() {
    for (feet, metres) in [("400 sq ft/gal", 37.1), ("450 sq ft/gal", 41.8)] {
        near(calculate(&Input { coverage: feet, ..walls("10 m2") }).unwrap().coverage_sq_m_per_liter * 3.785411784, metres, 0.07);
    }
    let us = calculate(&Input { coverage: "350 sq ft/US gallon", ..walls("350 sq ft") }).unwrap();
    let uk = calculate(&Input { coverage: "350 sq ft per imperial gallon", ..walls("350 sq ft") }).unwrap();
    near(us.liters, 2.0 * 3.785411784, 1e-9);
    near(uk.liters, 2.0 * 4.54609, 1e-9);
    assert_eq!((us.can_size.as_str(), uk.can_size.as_str()), ("1 US gal", "2.5 L"));
    near(us.coverage_sq_m_per_liter, 350.0 * 0.09290304 / 3.785411784, 1e-9);
}

/// Random cases from a Python script with exact fractions: size, doors, windows, ceiling, coats,
/// coverage, can, extra, sq ft to paint, litres, cans.
#[test]
fn exact_reference() {
    for (size, doors, windows, ceiling, coats, coverage, can_size, extra, feet, litres, cans) in [
        ("17.25 ft x 11.75 ft x 8.5 ft", "2", "1 x 22 in x 54 in", "same_paint", 1.0, "343 sq ft/gal", "1 gal", 5.0, 645.4375, 7.47932669, 2),
        ("4.6 m x 2.4 m x 2.35 m", "0", "3 x 104 cm x 57 cm", "none", 2.0, "281 sq ft/imperial gal", "2.5 L", 0.0, 334.990114, 10.8391118, 5),
        ("8.5 ft x 14 ft x 7 ft", "2", "1 x 29 in x 46 in", "none", 1.0, "388 sq ft/gal", "2.5 L", 10.0, 263.736111, 2.8303731, 2),
        ("3.1 m x 2.6 m x 2.9 m", "2", "3 x 74 cm x 97 cm", "same_paint", 1.0, "390 sq ft/gal", "2.5 L", 0.0, 377.432992, 3.66343409, 2),
        ("24 ft x 20.5 ft x 10 ft", "1", "2 x 38 in x 49 in", "none", 2.0, "10.5 m2/L", "5 L", 5.0, 843.138889, 15.6660332, 4),
        ("2.5 m x 5.6 m x 2.45 m", "2", "2 x 93 cm x 107 cm", "same_paint", 1.0, "15.5 m2/L", "2.5 L", 0.0, 514.492016, 3.0837337, 2),
        ("17.75 ft x 11.75 ft x 8.5 ft", "1", "1 x 50 in x 24 in", "same_paint", 3.0, "396 sq ft/imperial gal", "5 L", 10.0, 680.729167, 25.7888005, 6),
        ("5.1 m x 5.7 m x 2.7 m", "0", "1 x 84 cm x 110 cm", "none", 1.0, "420 sq ft/imperial gal", "5 L", 0.0, 617.805402, 6.68714038, 2),
        ("21.25 ft x 16 ft x 9.5 ft", "1", "3 x 31 in x 21 in", "same_paint", 2.0, "11.5 m2/L", "1 imperial gal", 0.0, 1013.1875, 16.3701215, 4),
        ("6.9 m x 3.8 m x 2.2 m", "2", "1 x 100 cm x 100 cm", "none", 2.0, "7 m2/L", "1 imperial gal", 12.5, 454.000992, 13.5572375, 3),
        ("11.25 ft x 20.75 ft x 10 ft", "2", "2 x 42 in x 46 in", "same_paint", 2.0, "12 m2/L", "1 gal", 5.0, 804.604167, 13.0812803, 4),
        ("3.4 m x 6.2 m x 2.35 m", "0", "2 x 125 cm x 73 cm", "none", 1.0, "10.5 m2/L", "1 imperial gal", 5.0, 466.023501, 4.3295, 1),
        ("17 ft x 11 ft x 9.5 ft", "2", "3 x 40 in x 23 in", "same_paint", 4.0, "14.5 m2/L", "1 imperial gal", 12.5, 657.833333, 18.9666361, 5),
        ("5 m x 6 m x 2.6 m", "0", "1 x 58 cm x 76 cm", "same_paint", 1.0, "8.5 m2/L", "2.5 L", 10.0, 933.868257, 11.2276612, 5),
        ("7 ft x 11.75 ft x 9 ft", "0", "2 x 39 in x 21 in", "same_paint", 4.0, "303 sq ft/gal", "5 L", 5.0, 408.375, 21.4278669, 5),
        ("4.2 m x 5.8 m x 2.55 m", "1", "1 x 64 cm x 112 cm", "same_paint", 4.0, "13.5 m2/L", "1 gal", 10.0, 782.452718, 23.6922844, 7),
        ("17.75 ft x 15.25 ft x 8.5 ft", "2", "1 x 36 in x 21 in", "none", 3.0, "385 sq ft/gal", "5 L", 5.0, 513.75, 15.9116343, 4),
        ("2.1 m x 6.8 m x 2.8 m", "1", "3 x 61 cm x 139 cm", "none", 3.0, "14 m2/L", "1 qt", 5.0, 488.093136, 10.2027006, 11),
        ("24 ft x 23 ft x 8 ft", "2", "1 x 39 in x 32 in", "same_paint", 2.0, "352 sq ft/gal", "2.5 L", 5.0, 1253.33333, 28.3045563, 12),
        ("6.6 m x 2.1 m x 2 m", "1", "2 x 83 cm x 74 cm", "none", 3.0, "404 sq ft/imperial gal", "0.75 L", 12.5, 340.361695, 12.9262074, 18),
        ("18 ft x 18.5 ft x 7 ft", "0", "1 x 27 in x 50 in", "none", 2.0, "336 sq ft/gal", "2.5 L", 12.5, 501.625, 12.7155615, 6),
        ("5.9 m x 2 m x 2.75 m", "2", "2 x 132 cm x 60 cm", "none", 4.0, "280 sq ft/imperial gal", "1 imperial gal", 5.0, 408.641874, 27.865841, 7),
        ("20.75 ft x 17.5 ft x 7 ft", "2", "2 x 34 in x 45 in", "same_paint", 2.0, "271 sq ft/imperial gal", "5 gal", 5.0, 835.375, 29.4285936, 2),
        ("5.7 m x 4.9 m x 3 m", "0", "3 x 126 cm x 110 cm", "same_paint", 2.0, "339 sq ft/imperial gal", "1 gal", 5.0, 940.464381, 26.485, 7),
    ] {
        let r = calculate(&Input { doors, windows, ceiling, coats: Some(coats), coverage, can_size, extra_percent: Some(extra), ..room(size) }).unwrap_or_else(|e| panic!("{size}: {e}"));
        near(r.area_to_paint_sq_ft / feet, 1.0, 1e-8);
        near(r.liters / litres, 1.0, 1e-8);
        assert_eq!(r.cans, cans, "{size}");
    }
}

fn error(input: Input, message: &str) {
    let e = calculate(&input).map(|r| r.report).unwrap_err();
    assert!(e.contains(message), "{} {} {}: {e}", input.size, input.doors, input.coverage);
}

/// Inputs that a person could mean in two ways, and that are refused.
#[test]
fn ambiguous_input_is_rejected() {
    // Feet or metres.
    error(room("12 x 15 x 8"), "could be feet, inches or meters");
    // The floor, or one wall? The height is missing.
    error(room("12 ft x 15 ft"), "a room needs 3");
    error(room("180 sq ft"), "cannot be worked out from its floor area");
    error(room("180 sq ft x 8 ft"), "cannot be worked out from its floor area");
    error(walls("12 ft x 15 ft x 8 ft"), "set surface to room");
    // Thousands or decimals.
    error(walls("1,500 mm x 2 m"), "could be 1500 or 1.500");
    error(walls("1,500 m2"), "could be 1500 or 1.500");
    error(walls("1.500 m2"), "could be 1500 or 1.500");
    error(walls("10-12 ft x 8 ft"), "is a range");
    // 10 ft 6 in, or two entries.
    error(walls("10 ft, 6 in x 8 ft"), "without a comma");
    // Two units, so the third is unclear.
    error(room("12 ft x 96 in x 8"), "has no unit after 8");
    let base = || room("12 ft x 15 ft x 8 ft");
    // A count or an area.
    error(Input { doors: "2.5", ..base() }, "not a whole number");
    error(Input { windows: "1,2", ..base() }, "not a whole number");
    error(Input { windows: "1, 2", ..base() }, "more than one number stands alone");
    error(Input { doors: "120", ..base() }, "for an area write 120 sq ft");
    error(Input { windows: "3 x 4", ..base() }, "has no unit");
    error(Input { coverage: "350-400 sq ft/gal", ..base() }, "the lower one is safer");
    error(Input { coverage: "350 to 400 sq ft/gal", ..base() }, "the lower one is safer");
    // Per litre, quart or gallon.
    error(Input { coverage: "100", ..base() }, "has no unit");
    error(Input { coverage: "350 sq ft", ..base() }, "per what amount");
    error(Input { coverage: "350 m2/L", ..base() }, "not a possible coverage");
    error(Input { can_size: "5", ..base() }, "gallons or liters");
    for (extra, message) in [(0.1, "0.1% or 10%"), (1.1, "1.1% or a factor of 1.1, which is 10% extra"), (110.0, "from 0 to 50"), (f64::NAN, "from 0 to 50"), (-1.0, "from 0 to 50")] {
        error(Input { extra_percent: Some(extra), ..base() }, message);
    }
}

/// Inputs that a person could mean in two ways, where the result says which was used.
#[test]
fn chosen_reading_is_noted() {
    let note = |input: Input, text: &str| {
        let r = calculate(&input).unwrap();
        assert!(r.notes.iter().any(|n| n.contains(text)), "{}: {:?}", input.size, r.notes);
        r
    };
    // 8.6 ft is not 8'6"; 8.5 ft is.
    let r = note(room("12 ft x 15 ft x 8.6 ft"), "8.6 ft (8 ft 7.2 in) is not 8 feet 6 inches. For that, write 8'6\"");
    assert!(r.size_read_as.ends_with("8.6 ft (8 ft 7.2 in) high"));
    near(r.wall_area_sq_ft, 464.4, 1e-9);
    for (size, area) in [("12' x 15' x 8'6\"", 459.0), ("12 ft x 15 ft x 8.5 ft", 459.0), ("12 ft x 15 ft x 8 ft 6 in", 459.0), ("12' × 15' × 8’6”", 459.0)] {
        let r = calculate(&room(size)).unwrap();
        assert_eq!((r.wall_area_sq_ft, r.notes.len()), (area, 0), "{size}");
    }
    assert_eq!(note(room("12 x 15 x 8 ft"), "read as ft too").wall_area_sq_ft, 432.0);
    assert_eq!(note(room("12' x 15' x 8'6"), "8'6 was read as 8 ft 6 in").wall_area_sq_ft, 459.0);
    assert_eq!(note(walls("1,500 sq ft"), "1,500 was read as 1500").wall_area_sq_ft, 1500.0);
    assert_eq!(note(walls("2,5 m x 4 m"), "2,5 was read as 2.5").wall_area_sq_m, 10.0);
    // The height typed first.
    assert_eq!(note(room("8 ft x 12 ft x 15 ft"), "The last measurement is the height").wall_area_sq_ft, 600.0);
    // Two walls, or a room of 2 x 12 x 8 ft.
    assert_eq!(note(walls("2 x 12 ft x 8 ft"), "2 equal walls of 12 ft × 8 ft").wall_area_sq_ft, 192.0);
    error(walls("10 x 12 x 8 ft"), "set surface to room");
    assert_eq!(note(room("2 x 12 x 15 x 8 ft"), "read as ft too").wall_area_sq_ft, 864.0);
    let r = note(Input { windows: "2 x 3 x 4 ft", ..room("12 ft x 15 ft x 8 ft") }, "read as ft too");
    assert_eq!((r.openings_area_sq_ft, r.windows_read_as.as_str()), (24.0, "2 × 3 ft × 4 ft"));
    // One wall, or a floor.
    note(walls("12 ft x 15 ft"), "was read as one wall");
    // The order.
    note(room("8 ft x 12 ft x 16 ft"), "this room is 16 ft high");
    note(room("12 ft x 15 ft x 4 ft"), "only 4 ft high");
    // 15 windows, or 15 sq ft.
    note(Input { windows: "15", ..room("30 ft x 40 ft x 8 ft") }, "write 15 sq ft");
    let with = |coverage| Input { coverage, ..room("12 ft x 15 ft x 8 ft") };
    near(note(with("400"), "400 was read as 400 sq ft per US gal").us_gallons, 2.16, 1e-9);
    assert_eq!(note(with("12"), "12 was read as 12 m² per L").coverage_sq_m_per_liter, 12.0);
    assert_eq!(note(with("12,5 m2/L"), "read as 12.5 m² per L").coverage_sq_m_per_liter, 12.5);
    note(Input { windows: "2 x 130 sq ft", ..room("30 ft x 10 ft x 6 ft") }, "more than half");
}

/// Ways to write 432 sq ft of wall. 1 ft is 0.3048 m by definition.
#[test]
fn ways_to_write_a_size() {
    for size in ["12 ft x 15 ft x 8 ft", "12'x15'x8'", "12 feet by 15 foot by 8 FT.", "144 in × 5 yd × 96″", "3.6576 m x 457.2 cm x 2438.4 mm", " 12ft*15ft*8ft; ", "12-foot x 15-foot x 7' 12/16\" x"] {
        let r = calculate(&room(size.trim_end_matches(" x")));
        if size.contains("/16") {
            assert!(r.is_ok());
            continue;
        }
        near(r.unwrap_or_else(|e| panic!("{size}: {e}")).wall_area_sq_ft, 432.0, 1e-9);
    }
    for list in ["12 ft x 8 ft; 10 ft x 8 ft", "12 ft x 8 ft, 10 ft x 8 ft", "12 ft x 8 ft\n10 ft x 8 ft\n", "12 ft x 8 ft + 80 sq ft", "12 ft x 8 ft and 10 ft x 8 ft", "22 ft x 8 ft", "176 ft²", "2 x 88 sq. ft."] {
        near(calculate(&walls(list)).unwrap_or_else(|e| panic!("{list}: {e}")).wall_area_sq_ft, 176.0, 1e-9);
    }
    for (doors, area) in [("", 0.0), ("0", 0.0), ("none", 0.0), ("1", 21.0), ("2 doors", 42.0), ("1; 3 ft x 6 ft", 39.0), ("30 in x 80 in", 2400.0 / 144.0), ("30 x 80 in", 2400.0 / 144.0), ("2'6\" x 6'8\"", 2400.0 / 144.0), ("2 x 30\" x 80\", 21 sq ft", 4800.0 / 144.0 + 21.0)] {
        near(calculate(&Input { doors, ..room("12 ft x 15 ft x 8 ft") }).unwrap_or_else(|e| panic!("{doors}: {e}")).openings_area_sq_ft, area, 1e-9);
    }
}

#[test]
fn errors() {
    for (input, message) in [
        (Input::default(), "surface is missing"),
        (Input { surface: "ceiling", ..walls("1 m2") }, "Use room or walls"),
        (room(""), "size is missing"),
        (walls(" ; "), "size is missing"),
        (room("12 ft x 15 ft x"), "an x without a measurement"),
        (room("12 ft x 15 ft x 8 in"), "too small for a room"),
        (room("0 ft x 15 ft x 8 ft"), "out of range"),
        (walls("0 sq ft"), "out of range"),
        (walls("-3 ft x 8 ft"), "is negative"),
        (walls("1001 m x 3 m"), "out of range"),
        (walls("100 x 1000 m x 1000 m"), "more than 1,000,000"),
        (room("100 x 1000 m x 1000 m x 0.5 m"), "more than 1,000,000"),
        (walls("0 x 3 m x 3 m"), "whole number from 1 to 100"),
        (walls("101 x 3 m x 3 m"), "whole number from 1 to 100"),
        (walls("12 ft"), "is one length"),
        (walls("12 ft wide x 8 ft"), "after the unit"),
        (walls("12 mil x 8 ft"), "where a unit should be"),
        (walls("é😀 x \u{202e} x ß"), "does not start with a number"),
        (walls("10 é x 8 ft"), "where a unit should be"),
        (Input { doors: "3 ft x 70 ft", ..room("12 ft x 15 ft x 8 ft") }, "larger than the largest wall of 120 sq ft"),
        (Input { windows: "20 x 3 ft x 7.2 ft", ..room("12 ft x 15 ft x 8 ft") }, "nothing left to paint"),
        (Input { windows: "-1", ..room("12 ft x 15 ft x 8 ft") }, "is negative"),
        (Input { windows: "3 ft x 4 ft x 1 ft", ..room("12 ft x 15 ft x 8 ft") }, "a width x height, or one area"),
        (Input { ceiling: "same_paint", ..walls("400 sq ft") }, "only a room has a ceiling"),
        (Input { ceiling: "yes", ..room("12 ft x 15 ft x 8 ft") }, "Use none, same_paint"),
        (Input { coverage: "12 kg/L", ..walls("400 sq ft") }, "does not start with an area"),
        (Input { coverage: "12 m2/bucket", ..walls("400 sq ft") }, "\"bucket\" where"),
        (Input { can_size: "0 L", ..walls("400 sq ft") }, "not a possible can"),
        (Input { can_size: "251 L", ..walls("400 sq ft") }, "not a possible can"),
        (Input { can_size: "3 kg", ..walls("400 sq ft") }, "where a unit should be"),
    ] {
        error(input, message);
    }
    for coats in [0.0, -1.0, 2.5, 11.0, f64::NAN, f64::INFINITY] {
        error(Input { coats: Some(coats), ..walls("400 sq ft") }, "from 1 to 10");
    }
    let many = |n| vec!["1 m x 1 m"; n].join(";");
    assert!(calculate(&walls(&many(MAX_ITEMS))).is_ok());
    error(walls(&many(MAX_ITEMS + 1)), "At most 100");
    error(walls(&"é".repeat(MAX_LIST_CHARS + 1)), "too long");
    error(Input { coverage: &"9".repeat(MAX_CHARS + 1), ..walls("1 m2") }, "too long");
    error(Input { doors: &"9".repeat(MAX_LIST_CHARS), ..walls("1 m2") }, "");
    for input in [walls("1000 m x 1000 m"), walls("1 cm x 1 cm"), walls("1000000 m2"), Input { coats: Some(10.0), coverage: "1 m2/L", can_size: "0.1 L", extra_percent: Some(50.0), ..walls("1000000 m2") }] {
        assert!(calculate(&input).is_ok(), "{}", input.size);
    }
}

/// Whole cans are rounded up once, and never because of floating-point noise.
#[test]
fn cans() {
    // 0.7 gallons for each of 30 walls: 21 cans, not 30.
    assert_eq!(calculate(&Input { coverage: "400 sq ft/gal", coats: Some(1.0), ..walls("30 x 280 sq ft") }).unwrap().cans, 21);
    for n in 1..=100_u64 {
        let size = format!("{} sq ft", n * 35);
        let r = calculate(&Input { coats: Some(10.0), ..walls(&size) }).unwrap();
        assert_eq!((r.cans, r.us_gallons), (n, n as f64), "{size}");
    }
    // Every amount up to 40 L: the mix covers it, with less than 1 L (0.5 L steps) left over.
    let litres = |name: &str| name.trim_end_matches(" L").parse::<f64>().unwrap();
    for n in 1..=400 {
        let need = n as f64 / 10.0;
        let total: f64 = least(need, false).iter().map(|c| litres(&c.can_size) * c.count as f64).sum();
        assert!(total >= need - 1e-9 && total < need + 1.0, "{need}: {total}");
    }
    let names = |l| least(l, false).iter().map(|c| format!("{} x {}", c.count, c.can_size)).collect::<Vec<_>>().join(" + ");
    assert_eq!((names(7.6), names(3.0), names(16.0), names(1e6 + 5.0)), ("1 x 5 L + 3 x 1 L".into(), "3 x 1 L".into(), "1 x 10 L + 1 x 5 L + 1 x 1 L".into(), "100000 x 10 L + 1 x 5 L".into()));
}

#[test]
fn report_text() {
    let r = calculate(&Input { doors: "1", windows: "2", ceiling: "separate_paint", ..room("12 ft x 15 ft x 8 ft") }).unwrap();
    assert_eq!(r.report(), "Paint for the walls: 2.18 US gal (8.25 L) for 2 coats\nBuy: 3 cans of 1 US gal\nOr: 9 × 1 US qt, or 1 × 5 US gal\nLeast left over: 2 × 1 US gal + 1 × 1 US qt\n\nPaint for the ceiling: 1.03 US gal (3.90 L) for 2 coats\nBuy: 2 cans of 1 US gal\nOr: 5 × 1 US qt, or 1 × 5 US gal\nLeast left over: 1 × 1 US gal + 1 × 1 US qt\n\n- Room: 12 ft long × 15 ft wide × 8 ft high\n- Walls: 432 sq ft (40.1 m²)\n- Doors: minus 21 sq ft, for 1 standard door of 21 sq ft (1.95 m²)\n- Windows: minus 30 sq ft, for 2 standard windows of 15 sq ft (1.39 m²)\n- Ceiling: 180 sq ft (16.7 m²)\n- To paint: 561 sq ft (52.1 m²), each coat\n- Coverage: 350 sq ft per US gal (8.59 m² per L) per coat, a usual value. Check the label of your paint");
    let r = calculate(&Input { can_size: "5 L", extra_percent: Some(10.0), coats: Some(1.0), ..walls("4 m x 2,5 m") }).unwrap();
    assert_eq!(r.report(), "Paint: 1.10 L (0.30 US gal) for 1 coat, with 10% extra\nBuy: 1 can of 5 L\nOr: 2 × 1 L, or 1 × 2.5 L, or 1 × 10 L\n\n- Size: 4 m × 2.5 m\n- Walls: 10 m² (107.6 sq ft)\n- Doors and windows: nothing subtracted\n- To paint: 10 m² (107.6 sq ft), each coat\n- Coverage: 10 m² per L (407.5 sq ft per US gal) per coat, a usual value. Check the label of your paint\n\nNotes\n- 2,5 was read as 2.5, with a decimal comma.");
}

/// Random pieces of input: an answer or an error, never a crash, and amounts that make sense.
#[test]
fn random_input() {
    const PIECES: [&str; 40] = ["1", "0", "12", "8.6", "1,500", "999999999", "½", "1/2", "3/", "ft", "'", "\"", "in", "m", "cm", "m2", "sq ft", "x", " x ", " by ", ";", ",", "+", " and ", "-", ".", "/", "gal", "L", "per", " to ", "é", "😀", "²", "\n", "İ", "ß", "none", "doors", " "];
    let mut state = 1_u64;
    let mut next = |n: usize| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 33) as usize % n
    };
    let mut answers = 0;
    for _ in 0..8_000 {
        let mut text = |n: usize| (0..next(n)).map(|_| PIECES[next(PIECES.len())]).collect::<String>();
        let (size, doors, windows, coverage, can_size) = (text(9), text(4), text(4), text(5), text(4));
        let (surface, ceiling) = (SURFACES[next(2)], CEILINGS[next(3)]);
        let _ = calculate(&Input { surface, size: &size, doors: &doors, windows: &windows, ceiling, coverage: &coverage, can_size: &can_size, ..Default::default() });
        for alone in [Input { surface, size: &size, ..Default::default() }, Input { doors: &doors, windows: &windows, ..walls("9 m x 9 m") }, Input { coverage: &coverage, ..walls("9 m2") }, Input { can_size: &can_size, ..walls("9 m2") }] {
            if let Ok(r) = calculate(&alone) {
                answers += 1;
                assert!(r.liters.is_finite() && r.liters > 0.0 && r.cans > 0 && r.openings_area_sq_m < r.wall_area_sq_m, "{r:?}");
            }
        }
    }
    assert!(answers > 500, "{answers}");
}
