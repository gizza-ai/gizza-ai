use super::*;

fn run(shape: &str, size: &str) -> Result<Concrete, String> {
    calculate(&Input { shape, size, waste_percent: Some(0.0), ..Default::default() })
}

fn bags(shape: &str, size: &str, waste: f64, bag_size: &str) -> f64 {
    calculate(&Input { shape, size, waste_percent: Some(waste), bag_size, ..Default::default() }).unwrap().bag_count as f64
}

fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} is not {b}");
}

/// inchcalculator.com/concrete-calculator, table "80-lb bags per slab size", without waste.
#[test]
fn published_slab_table() {
    for (size, yards4, bags4, yards6, bags6) in [
        ("8 ft x 10 ft", 0.99, 45.0, 1.48, 67.0),
        ("10 ft x 10 ft", 1.23, 56.0, 1.85, 84.0),
        ("10 ft x 12 ft", 1.48, 67.0, 2.22, 100.0),
        ("12 ft x 12 ft", 1.78, 80.0, 2.67, 120.0),
        ("10 ft x 20 ft", 2.47, 112.0, 3.70, 167.0),
        ("20 ft x 20 ft", 4.94, 223.0, 7.41, 334.0),
        ("24 ft x 24 ft", 7.11, 320.0, 10.67, 480.0),
    ] {
        for (thick, yards, count) in [("4 in", yards4, bags4), ("6 in", yards6, bags6)] {
            let r = run("slab", &format!("{size} x {thick}")).unwrap();
            near(r.cubic_yards, yards, 0.005);
            assert_eq!(r.bag_count as f64, count, "{size} x {thick}");
        }
    }
}

/// Same page, table "bags by volume". A slab of 81 sq ft, 4 in thick, is 1 cu yd.
#[test]
fn published_bags_per_yard() {
    for (area, expected) in [("20.25", [18.0, 15.0, 12.0]), ("40.5", [36.0, 30.0, 23.0]), ("60.75", [54.0, 45.0, 34.0]), ("81", [72.0, 60.0, 45.0])] {
        for (bag, count) in ["50lb", "60lb", "80lb"].into_iter().zip(expected) {
            assert_eq!(bags("slab", &format!("{area} sq ft x 4 in"), 0.0, bag), count, "{area} {bag}");
        }
    }
    // calculatorsoup.com: 90 bags of 40 lb per cubic yard.
    assert_eq!(bags("slab", "81 sq ft x 4 in", 0.0, "40lb"), 90.0);
}

/// concretenetwork.com/concrete/howmuch: 10 x 10 ft with 10% extra: 1.36 cu yd, 62 bags and a
/// ready-mix order of 1.50 cu yd at 4 in; 2.04 cu yd and 92 bags at 6 in.
#[test]
fn published_waste() {
    for (thick, yards, count) in [("4 in", 1.36, 62.0), ("6 in", 2.04, 92.0)] {
        let r = calculate(&Input { shape: "slab", size: &format!("10 ft x 10 ft x {thick}"), ..Default::default() }).unwrap();
        near(r.cubic_yards, yards, 0.005);
        assert_eq!((r.bag_count as f64, r.waste_percent), (count, 10.0));
        if thick == "4 in" {
            assert_eq!((r.ready_mix_order, r.ready_mix_unit), (1.5, "cubic yards"));
        }
    }
}

/// calculate.co.nz, concrete bags: 3 x 3 x 0.1 m is 0.9 m3, 0.99 m3 with 10%, 110 bags of
/// 20 kg or 55 of 40 kg. (Its own calculator shows 111, from floating-point noise.)
#[test]
fn published_metric_bags() {
    let r = calculate(&Input { shape: "slab", size: "3 m x 3 m x 100 mm", ..Default::default() }).unwrap();
    assert_eq!((r.net_cubic_meters, r.cubic_meters, r.bag_count, r.bag_size.as_deref()), (0.9, 0.99, 110, Some("20kg")));
    assert_eq!(bags("slab", "3 m x 3 m x 0.1 m", 10.0, "40kg"), 55.0);
}

/// Easy Mix Concrete data sheet (March 2020): 100 bags of 20 kg at 0.01 m3 are 1 m3.
#[test]
fn published_own_yield() {
    let r = calculate(&Input { shape: "slab", size: "10 m2 x 100 mm", waste_percent: Some(0.0), bag_yield: "0.01 m3", bag_size: "20kg", ..Default::default() }).unwrap();
    assert_eq!(r.bag_count, 100);
    assert!(r.other_bag_sizes.is_empty());
}

/// Sonoco, "Sonotube Builder's Tube concrete forms" (2016): cubic feet per foot of height.
/// The sheet rounds to 0.05, so 12 in (0.785) is 0.80 there.
#[test]
fn published_tube_table() {
    for (diameter, feet) in [(6, 0.20), (8, 0.35), (10, 0.55), (12, 0.80)] {
        near(run("round_column", &format!("{diameter} in x 1 ft")).unwrap().cubic_feet, feet, 0.025);
    }
    // calculatorsoup.com: tubes of 10 in x 4 ft are 0.08 cu yd each, 50 of them about 4.
    let r = calculate(&Input { shape: "round_column", size: "10 in x 4 ft", quantity: Some(50.0), waste_percent: Some(0.0), ..Default::default() }).unwrap();
    near(r.cubic_yards / 50.0, 0.08, 0.005);
    near(r.cubic_yards, 4.0, 0.05);
}

/// omnicalculator.com/construction/concrete-slab: 4 pieces of 3 x 3 x 3 ft are 108 cu ft,
/// 4 cu yd and about 16,200 lb at 150 lb/cu ft.
#[test]
fn published_quantity_and_weight() {
    let r = calculate(&Input { shape: "column", size: "3 ft x 3 ft x 3 ft", quantity: Some(4.0), waste_percent: Some(0.0), ..Default::default() }).unwrap();
    assert_eq!((r.cubic_feet, r.cubic_yards, r.concrete_weight_lb), (108.0, 4.0, 16200.0));
}

/// Random cases from a Python script with exact fractions and 40 digits of pi:
/// shape, size, quantity, waste, bag, cubic yards, cubic metres, bags.
#[test]
fn exact_reference() {
    for (shape, size, quantity, waste, bag_size, yards, metres, count) in [
        ("column", "5 in x 13.5 in x 3.4 ft", 8.0, 15.0, "80lb", 0.543055556, 0.415195763, 25.0),
        ("footing", "3.5 m x 570 mm x 410 mm", 1.0, 12.5, "25kg", 1.20356799, 0.92019375, 82.0),
        ("column", "19.75 in x 23.75 in x 9.7 ft", 1.0, 12.5, "80lb", 1.3165238, 1.00655467, 60.0),
        ("round_slab", "13.2 m x 550 mm", 1.0, 5.0, "20kg", 103.366802, 79.0295906, 8782.0),
        ("round_slab", "8.9 ft x 12.75 in", 1.0, 15.0, "40lb", 2.81535335, 2.15249208, 254.0),
        ("slab", "4.4 m x 29 m x 410 mm", 1.0, 10.0, "40kg", 75.2694191, 57.5476, 3198.0),
        ("slab", "3.6 ft x 16.3 ft x 22.5 in", 24.0, 0.0, "40lb", 97.8, 74.7734651, 8802.0),
        ("slab", "11.6 m x 15.2 m x 130 mm", 3.0, 5.0, "40kg", 94.4380109, 72.20304, 4012.0),
        ("round_slab", "1.1 ft x 17.5 in", 24.0, 5.0, "50lb", 1.29350714, 0.988957169, 94.0),
        ("column", "410 mm x 250 mm x 6.9 m", 24.0, 15.0, "40kg", 25.5313269, 19.5201, 1085.0),
        ("round_column", "7 in x 6.1 ft", 1.0, 0.0, "80lb", 0.0603795039, 0.046163443, 3.0),
        ("round_slab", "8.1 m x 450 mm", 3.0, 10.0, "30kg", 100.087011, 76.5220106, 5669.0),
        ("round_column", "5.25 in x 18 ft", 1.0, 12.5, "80lb", 0.112747588, 0.0862017161, 6.0),
        ("footing", "28.3 m x 60 mm x 530 mm", 1.0, 10.0, "25kg", 1.29478479, 0.989934, 88.0),
        ("round_slab", "25.7 ft x 13.25 in", 1.0, 0.0, "50lb", 21.2142165, 16.2194323, 1528.0),
        ("round_column", "100 mm x 11.7 m", 8.0, 5.0, "30kg", 1.00959311, 0.771889315, 58.0),
        ("footing", "18.1 ft x 22.5 in x 4.5 in", 3.0, 0.0, "40lb", 1.4140625, 1.08112835, 128.0),
        ("round_column", "560 mm x 7.9 m", 3.0, 5.0, "25kg", 8.01668701, 6.129197, 545.0),
        ("slab", "1.2 ft x 5.7 ft x 18.75 in", 24.0, 10.0, "50lb", 10.45, 7.98959827, 753.0),
        ("round_slab", "7.1 m x 390 mm", 1.0, 12.5, "20kg", 22.720352, 17.3709555, 1931.0),
        ("round_column", "3.75 in x 17.1 ft", 24.0, 15.0, "80lb", 1.34069921, 1.02503809, 61.0),
        ("round_slab", "3.7 m x 330 mm", 3.0, 12.5, "25kg", 15.6629079, 11.9751523, 1065.0),
        ("column", "18.5 in x 10.25 in x 29.1 ft", 1.0, 15.0, "40lb", 1.63215037, 1.24786849, 147.0),
        ("column", "240 mm x 550 mm x 6.7 m", 3.0, 5.0, "40kg", 3.64376731, 2.78586, 155.0),
        ("footing", "8.8 ft x 23.25 in x 9 in", 3.0, 10.0, "80lb", 1.56291667, 1.19493553, 71.0),
        ("column", "60 mm x 290 mm x 17.4 m", 1.0, 5.0, "20kg", 0.415794886, 0.317898, 36.0),
        ("slab", "14 ft x 14.4 ft x 3.25 in", 24.0, 15.0, "50lb", 55.8133333, 42.6723551, 4019.0),
        ("slab", "14.7 m x 3.4 m x 560 mm", 1.0, 0.0, "30kg", 36.6079683, 27.9888, 2074.0),
        ("slab", "23.7 ft x 1 ft x 12.75 in", 3.0, 0.0, "60lb", 2.79791667, 2.13916078, 168.0),
        ("footing", "11 m x 230 mm x 330 mm", 1.0, 0.0, "20kg", 1.09200797, 0.8349, 93.0),
    ] {
        let r = calculate(&Input { shape, size, quantity: Some(quantity), waste_percent: Some(waste), bag_size, ..Default::default() }).unwrap();
        near(r.cubic_yards / yards, 1.0, 1e-8);
        near(r.cubic_meters / metres, 1.0, 1e-8);
        assert_eq!(r.bag_count as f64, count, "{shape} {size}");
    }
}

/// 1 in = 25.4 mm and 1 ft = 12 in, by definition.
#[test]
fn ways_to_write_a_size() {
    for size in [
        "10 ft x 12 ft x 4 in", "10' x 12' x 4\"", "10' X 12' X 4''", "10′ × 12′ × 4″", "10’ x 12’ x 4”", "10ft*12ft*4in", "10 feet by 12 foot by 4 inches",
        "120 in x 144 in x 4 in.", "10-foot x 12-foot x 4-inch", "9' 12/16\" x 12' x 4\"", "3 yd 1 ft x 4 yd x 1/3 ft", "3.048 m x 3657.6 mm x 10.16 cm", "120 sq ft x 4 in", "120 ft² x 4 in",
        " 10 FT  x 12 ft x\u{a0}4 in ",
    ] {
        let r = run("slab", size);
        if size.starts_with("9'") {
            near(r.unwrap().cubic_feet, 9.0625 * 12.0 / 3.0, 1e-9);
            continue;
        }
        near(r.unwrap_or_else(|e| panic!("{size}: {e}")).cubic_feet, 40.0, 1e-9);
    }
    for (text, inches) in [("10 1/2 in", 10.5), ("10-1/2\"", 10.5), ("10½ in", 10.5), ("3/4 in", 0.75), ("¾\"", 0.75), (".5 in", 0.5), ("5' 6\"", 66.0), ("5'-6\"", 66.0), ("5 ft 6 1/2 in", 66.5), ("5'6½\"", 66.5), ("1 m 50 cm", 150.0 / 2.54), ("1,234.5 in", 1234.5)] {
        let r = run("footing", &format!("12 in x 12 in x {text}")).unwrap_or_else(|e| panic!("{text}: {e}"));
        near(r.cubic_feet, inches / 12.0, 1e-9);
    }
}

fn error(shape: &str, size: &str, message: &str) {
    let e = run(shape, size).unwrap_err();
    assert!(e.contains(message), "{size}: {e}");
}

#[test]
fn ambiguous_input_is_rejected() {
    // Feet, inches or metres.
    error("slab", "10 x 10 x 4", "\"10\" has no unit. Write 10 ft, 10 in, 10 m");
    // The unit at the end: for all, or for the last?
    error("slab", "3 x 3 x 0.1 m", "\"3\" has no unit");
    // Thousands or decimals.
    error("slab", "1,500 mm x 2 m x 100 mm", "could be 1500 or 1.500");
    error("slab", "1.500 mm x 2 m x 100 mm", "could be 1500 or 1.500");
    error("slab", "10,5000 ft x 2 ft x 4 in", "comma in an unusual place");
    // 5.5 or 1 1/2 without the space.
    error("slab", "10 ft x 10 ft x 11/2 in", "instead of 11/2");
    error("slab", "10 ft x 10 ft x 4-6 in", "is a range");
    error("slab", "1 500 mm x 2 m x 100 mm", "two numbers next to each other. Write 1500");
    // 10 ft 6 in, or two measurements.
    error("round_slab", "10 ft, 6 in", "has a comma after a unit");
    error("round_slab", "10 ft 6 in", "needs 2 measurements: diameter x thickness, such as 10 ft x 4 in. This has 1: 10 ft 6 in");
    error("round_column", "6 in radius x 4 ft", "twice the radius");
    error("slab", "5.5 ft 6 in x 10 ft x 4 in", "must be a whole number");
    error("slab", "5' 18\" x 10 ft x 4 in", "less than 1 ft");
    let waste = |w| calculate(&Input { shape: "slab", size: "10 ft x 10 ft x 4 in", waste_percent: Some(w), ..Default::default() });
    assert!(waste(0.1).unwrap_err().contains("0.1% or 10%"));
    assert!(waste(1.1).unwrap_err().contains("1.1% or a factor of 1.1, which is 10% extra"));
    assert!(waste(110.0).unwrap_err().contains("from 0 to 50"));
    assert!(waste(1.0).is_ok() && waste(12.5).is_ok() && waste(50.0).is_ok() && waste(-1.0).is_err() && waste(50.1).is_err() && waste(f64::NAN).is_err());
}

#[test]
fn chosen_reading_is_noted() {
    let note = |shape: &str, size: &str, text: &str| {
        let r = run(shape, size).unwrap();
        assert!(r.report().contains(text), "{size}: {}", r.report());
    };
    note("slab", "1,500 ft x 10 ft x 4 in", "1,500 was read as 1500, with a thousands comma");
    note("slab", "2,5 m x 3 m x 100 mm", "2,5 was read as 2.5, with a decimal comma");
    note("slab", "5'6 x 10' x 4\"", "5'6 was read as 5 ft 6 in");
    // Not 6 ft 5 in.
    note("slab", "6.5 ft x 10 ft x 4 in", "6.5 ft (6 ft 6 in) long");
    // ' and " mixed up.
    note("slab", "10' x 10' x 4'", "this slab is 4 ft thick");
    note("slab", "4 in x 10 ft x 10 ft", "The last measurement is the thickness, so this slab is 10 ft thick");
    note("round_column", "4 ft x 12 in", "this column is 4 ft across and 12 in high");
    note("round_slab", "10 ft x 1 in", "1 in is thin for a slab");
    assert!(run("slab", "10 ft x 10 ft x 2 in").unwrap().notes.is_empty());
    assert!(run("round_column", "12 in x 4 ft").unwrap().notes.is_empty());
}

#[test]
fn errors() {
    for (shape, size, message) in [
        ("", "1 m x 1 m x 1 m", "shape is missing"),
        ("wall", "1 m x 1 m x 1 m", "A wall can be entered as a footing"),
        ("slab", "", "size is missing"),
        ("slab", "10 ft x 10 ft", "needs 3 measurements"),
        ("slab", "10 ft x 10 ft x", "an x without a measurement"),
        ("round_column", "1 ft x 1 ft x 4 ft", "This has 3: 1 ft x 1 ft x 4 ft. For a rectangular one"),
        ("footing", "10 sq ft x 4 in", "an area is only possible for a slab"),
        ("slab", "10 sq ft x 1 ft x 4 in", "an area is only possible"),
        ("slab", "0 ft x 10 ft x 4 in", "out of range"),
        ("slab", "-3 ft x 10 ft x 4 in", "is negative"),
        ("slab", "1001 m x 10 ft x 4 in", "out of range"),
        ("slab", "0.9 mm x 10 ft x 4 in", "out of range"),
        ("slab", "1000 m x 1000 m x 11 m", "more than 10,000,000 cubic meters"),
        ("slab", "10 mil x 10 ft x 4 in", "has \"mil\" where a unit should be"),
        ("slab", "10 ft long x 10 ft x 4 in", "has \"long\" after the unit"),
        ("slab", "10 ft 6 x 10 ft x 4 in", "second number without a clear unit"),
        ("slab", "1/0 ft x 10 ft x 4 in", "divides by 0"),
        ("slab", "1.2.3 ft x 1 ft x 4 in", "separators"),
        ("slab", "1.500,50 mm x 1 m x 100 mm", "separators in unusual places"),
        ("slab", "1,500.5,5 mm x 1 m x 100 mm", "separators in unusual places"),
        ("slab", "é😀 x \u{202e} x ß", "does not start with a number"),
        ("slab", "10 é x 10 ft x 4 in", "where a unit should be"),
        ("slab", ", ft x . ft x 4 in", "does not start with a number"),
    ] {
        error(shape, size, message);
    }
    for size in ["1000 m x 1000 m x 10 m", "1 mm x 1 mm x 1 mm", "1000000 m2 x 10 m"] {
        assert!(calculate(&Input { shape: "slab", size, waste_percent: Some(0.0), ..Default::default() }).is_ok(), "{size}");
    }
    let long = "9".repeat(MAX_CHARS);
    assert!(run("slab", &long).is_err());
    assert!(run("slab", &format!("{long}é")).unwrap_err().contains("too long"));
    for quantity in [0.0, -1.0, 2.5, 10001.0, f64::NAN, f64::INFINITY] {
        assert!(calculate(&Input { shape: "slab", size: "1 m x 1 m x 1 m", quantity: Some(quantity), ..Default::default() }).unwrap_err().contains("from 1 to 10000"), "{quantity}");
    }
}

#[test]
fn bag_choice() {
    let with = |bag_size, bag_yield| calculate(&Input { shape: "slab", size: "10 ft x 10 ft x 4 in", bag_size, bag_yield, ..Default::default() });
    // Quikrete data sheet 1101: the yields in litres next to the cubic feet.
    for (size, litres) in [("40lb", 8.5), ("50lb", 10.6), ("60lb", 12.7), ("80lb", 17.0), ("90lb", 19.1)] {
        near(with(size, "").unwrap().bag_yield_liters, litres, 0.05);
    }
    let r = with("auto", "0.45 cu ft").unwrap();
    assert_eq!((r.bag_size.as_deref(), r.bag_count as f64), (None, bags("slab", "10 ft x 10 ft x 4 in", 10.0, "60lb")));
    assert_eq!(with("60 LB", "").unwrap().bag_size.as_deref(), Some("60lb"));
    for (yields, same) in [("17 L", 0.017), ("17 liters", 0.017), ("0.017 m3", 0.017), ("0.017 m³", 0.017), ("0.6 ft³", 0.6 * 0.028316846592), ("0,6 cu. ft.", 0.6 * 0.028316846592), ("0.022 cu yd", 0.022 * 0.764554857984)] {
        near(with("80lb", yields).unwrap().bag_yield_liters, same * 1000.0, 1e-9);
    }
    for (size, yields, message) in [("80lb", "0.6", "has no unit"), ("80lb", "17 cu ft", "not a possible yield"), ("20kg", "0.6 cu ft", ""), ("20kg", "50 L", "which usually makes about 9 L"), ("80lb", "9 L", "about 0.6 cu ft"), ("80lb", "0 L", "not a possible yield"), ("80lb", "3 kg", "not a volume"), ("94lb", "", "Use one of")] {
        let r = with(size, yields);
        if message.is_empty() {
            // 20 kg in 17 L would be a light mix; it is accepted from 1000 kg/m3.
            assert!(r.is_ok(), "{r:?}");
        } else {
            let e = r.unwrap_err();
            assert!(e.contains(message), "{e}");
        }
    }
}

#[test]
fn report_text() {
    let r = calculate(&Input { shape: "slab", size: "10 ft x 10 ft x 4 in", ..Default::default() }).unwrap();
    assert_eq!(r.report(), "Concrete: 1.36 cu yd (1.04 m³), with 10% extra for waste\nBags: 62 bags of 80 lb, at about 0.6 cu ft per bag\n\n- Slab: 10 ft long × 10 ft wide × 4 in thick\n- Without extra: 1.23 cu yd = 33.33 cu ft = 0.944 m³\n- Ready-mix order: 1.5 cu yd, rounded up to a quarter\n- Or in other bags: 82 × 60 lb, 98 × 50 lb, 123 × 40 lb, 55 × 90 lb\n- Weight of the concrete: about 5,000 lb\n\nNotes\n- For more than about 1 cubic yard (0.76 m³), delivered ready-mix is usually less work than bags.");
    assert!(run("slab", "81 sq ft x 4 in").unwrap().report().starts_with("Concrete: 1.00 cu yd (0.765 m³), with nothing extra"));
    let r = calculate(&Input { shape: "round_column", size: "300 mm x 1.2 m", quantity: Some(1000.0), ..Default::default() }).unwrap();
    assert!(r.report().contains("\n- Round column: 1,000 round columns, each 300 mm in diameter × 1.2 m high\n"), "{}", r.report());
    assert!(r.report().contains("Bags: 10,368 bags of 20 kg, at about 9 L per bag"), "{}", r.report());
}
