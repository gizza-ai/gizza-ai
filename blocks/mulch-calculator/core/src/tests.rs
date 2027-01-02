use super::*;

fn run(bed: &str, depth: &str) -> Result<Amount, String> {
    calculate(&Input { bed, depth, ..Input::default() })
}

fn full(bed: &str, depth: &str, bag_size: &str, price: &str, density: &str) -> Result<Amount, String> {
    calculate(&Input { bed, depth, bag_size, price, density })
}

fn close(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

fn noted(r: &Amount, text: &str) -> bool {
    r.notes.iter().any(|n| n.contains(text))
}

// ---- Expected values from outside this code ----

/// Iowa State University Extension, "How to Determine the Amount of Mulch Needed for a Garden
/// Bed": 265 ft² at 1.5 in is 33.125 ft³, 17 bags of 2 cu ft, 1.22 cubic yards.
#[test]
fn iowa_state_example() {
    let r = run("265 ft²", "1.5 inches").unwrap();
    assert_eq!((r.cubic_feet, r.bags), (33.125, 17));
    assert!(close(r.cubic_yards, 1.22, 0.01));
}

/// inchcalculator.com, mulch calculator, "Coverage of one cubic yard of mulch at various depths".
#[test]
fn inch_calculator_coverage() {
    for (inches, covers, tolerance) in [(1, 324.0, 0.0), (2, 162.0, 0.0), (3, 108.0, 0.0), (4, 81.0, 0.0), (5, 64.0, 1.0)] {
        let r = run("100 sq ft", &format!("{inches} in")).unwrap();
        assert!(close(r.one_cubic_yard_covers_sq_ft, covers, tolerance), "{inches}");
    }
}

/// inchcalculator.com, same page: bags of 2 and 3 cu ft for 1 to 5 cubic yards.
#[test]
fn inch_calculator_bags() {
    for (yards, two, three) in [(1, 14, 9), (2, 27, 18), (3, 41, 27), (4, 54, 36), (5, 68, 45)] {
        // 324 sq ft at 1 in is one cubic yard.
        let bed = format!("{} sq ft", 324 * yards);
        assert_eq!(full(&bed, "1 in", "2 cu ft", "", "").unwrap().bags, two);
        assert_eq!(full(&bed, "1 in", "3 cu ft", "", "").unwrap().bags, three);
    }
}

/// calculatorsoup.com, mulch planning guide, "Cubic Yards of Mulch Needed by Project Area and Depth".
#[test]
fn calculator_soup_table() {
    for (area, two, three, four) in [(100, 0.62, 0.93, 1.23), (250, 1.54, 2.31, 3.09), (500, 3.09, 4.63, 6.17), (1000, 6.17, 9.26, 12.35), (1500, 9.26, 13.89, 18.52)] {
        for (inches, yards) in [(2, two), (3, three), (4, four)] {
            let r = run(&format!("{area} sq ft"), &format!("{inches} in")).unwrap();
            assert!(close(r.cubic_yards, yards, 0.00501), "{area} {inches}: {}", r.cubic_yards);
        }
    }
}

/// calculatorsoup.com, mulch calculator: a bed of 10' 6" x 3' at 3" is 7.875 cu ft; five are
/// 39.375 cu ft, 1.458 cu yd.
#[test]
fn calculator_soup_five_beds() {
    assert_eq!(run("10' 6\" x 3'", "3\"").unwrap().cubic_feet, 7.875);
    let r = run(&["10' 6\" x 3'"; 5].join("\n"), "3\"").unwrap();
    assert_eq!(r.cubic_feet, 39.375);
    assert!(close(r.cubic_yards, 1.458, 0.0005));
}

/// gigacalculator.com, mulch calculator: 10 ft x 22 ft at 1 in is 18.333 cu ft.
#[test]
fn giga_calculator_example() {
    assert!(close(run("10 ft x 22 ft", "1 in").unwrap().cubic_feet, 18.333, 0.0005));
}

/// The values in the backlog entry for this tool.
#[test]
fn backlog_values() {
    let r = run("10 ft x 20 ft", "3 in").unwrap();
    assert_eq!((r.cubic_feet, r.bags, r.one_cubic_yard_covers_sq_ft), (50.0, 25, 108.0));
    assert!(close(r.cubic_yards, 1.85, 0.005));
    let r = run("circle 6 ft diameter", "3 in").unwrap();
    assert!(close(r.cubic_feet, 7.07, 0.005));
    assert_eq!(r.bags, 4);
    let r = full("5 m x 2 m", "7.5 cm", "50 L", "", "").unwrap();
    assert_eq!((r.cubic_meters, r.liters, r.bags), (0.75, 750.0, 15));
}

/// NIST SP 811, appendix B: 1 ft³ = 28.316846592 L, 1 yd³ = 0.764554857984 m³, 1 lb/ft³ =
/// 16.01846 kg/m³, 1 lb = 0.45359237 kg.
#[test]
fn nist_factors() {
    let r = full("1 sq yd", "1 yd", "1 cu ft", "", "1 lb/cu ft").unwrap();
    assert_eq!((r.cubic_yards, r.cubic_feet, r.bags, r.weight_lb), (1.0, 27.0, 27, Some(27.0)));
    assert!(close(r.cubic_meters, 0.764554857984, 1e-12));
    let r = full("1 sq ft", "1 ft", "1 cu ft", "", "1 lb/cu ft").unwrap();
    assert!(close(r.liters, 28.316846592, 1e-9));
    assert!(close(r.weight_kg.unwrap(), 0.45359237, 1e-12));
}

/// 200 random cases from a Python script with exact fractions and mpmath (40 digits):
/// bed | depth | bag | cubic yards | cubic feet | litres | bags
#[test]
fn python_cases() {
    let mut count = 0;
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split('|').collect();
        let r = full(f[0], f[1], f[2], "", "").unwrap_or_else(|e| panic!("{line}: {e}"));
        for (ours, theirs) in [(r.cubic_yards, f[3]), (r.cubic_feet, f[4]), (r.liters, f[5])] {
            let theirs: f64 = theirs.parse().unwrap();
            assert!((ours / theirs - 1.0).abs() < 1e-11, "{line}: {ours}");
        }
        assert_eq!(r.bags.to_string(), f[6], "{line}");
        count += 1;
    }
    assert_eq!(count, 200);
}

// ---- Reading input ----

fn area_of(bed: &str) -> f64 {
    run(bed, "3 in").unwrap_or_else(|e| panic!("{bed}: {e}")).area_sq_ft
}

#[test]
fn beds_that_mean_200_sq_ft() {
    for bed in [
        "10 ft x 20 ft", "10ft x 20ft", "10ftx20ft", "10' x 20'", "10'x20'", "10′ × 20′", "10 x 20 ft", "10x20ft", "10 ft by 20 ft", "10 FT X 20 FT.", "10 ft * 20 ft",
        "120 in x 240 in", "200 sq ft", "200 sq. ft.", "200sqft", "200 ft2", "200 ft²", "200 ft^2", "200 SF", "200 square feet", "\"10 ft x 20 ft\"", "Bed: 10 ft x 20 ft", "Area: 200 sq ft",
        "rectangle 10 ft x 20 ft", "10 ft x 20 ft rectangle", "10 ft wide x 20 ft long", "100 sq ft; 100 sq ft", "100 sq ft\n100 sq ft\n", "100 sq ft, 100 sq ft", "100 sq ft + 100 sq ft", "100 sq ft and 100 sq ft",
        "triangle 20 ft x 20 ft", "20 x 20 ft triangle", "right triangle 20 ft x 20 ft", "square 10 ft; square 10 ft x 10 ft", "9' 6\" x 20'; 20 ft x 6 in",
    ] {
        assert_eq!(area_of(bed), 200.0, "{bed}");
    }
    assert_eq!(area_of("10 yd x 2 yd"), 180.0);
    assert_eq!(area_of("20 sq yd"), 180.0);
    assert_eq!(area_of("12' 6\" x 10'"), 125.0);
    assert_eq!(area_of("12'-6\" x 10'"), 125.0);
    assert_eq!(area_of("12 ft 6 in x 10 ft"), 125.0);
    assert_eq!(area_of("12½ ft x 10 ft"), 125.0);
    assert_eq!(run("1 m 50 cm x 2 m", "5 cm").unwrap().area_sq_m, 3.0);
}

/// π × 3² = 28.2743 sq ft.
#[test]
fn circles() {
    for bed in ["circle 6 ft diameter", "circle 3 ft radius", "6 ft diameter", "6 ft diameter circle", "6-foot diameter circle", "circle: 6 ft across", "circle diameter 6 ft", "diameter = 6 ft", "round 6 ft in diameter", "circle 72 in diameter", "circle 72 in in diameter", "Ø 6 ft", "3 ft radius", "circle of 6 ft diameter", "6 ft wide circle"] {
        assert!(close(area_of(bed), 28.274333882308, 1e-9), "{bed}");
    }
}

#[test]
fn depths() {
    for depth in ["3 in", "3in", "3\"", "3 inches", "3 inches deep", "3-inch", "0.25 ft", "1/4 ft", "3 in.", "depth: 3 in", "7.62 cm", "76.2 mm", "2 2/2 in", "0.0762 m"] {
        let r = run("10 ft x 20 ft", depth);
        if depth == "2 2/2 in" {
            assert!(r.unwrap_err().contains("the fraction 2/2"));
        } else {
            assert_eq!(r.unwrap().cubic_feet, 50.0, "{depth}");
        }
    }
    assert_eq!(run("12 sq ft", "2½ in").unwrap().cubic_feet, 2.5);
    assert_eq!(run("12 sq ft", "2 1/2 in").unwrap().cubic_feet, 2.5);
    assert_eq!(run("12 sq ft", "1 ft 6 in").unwrap().cubic_feet, 18.0);
}

#[test]
fn bag_sizes() {
    for (bag, bags) in [("", 25), ("2 cu ft", 25), ("2 cu. ft.", 25), ("2 cubic feet", 25), ("2cf", 25), ("2 ft3", 25), ("2 ft³ bags", 25), ("bag size: 2 cuft", 25), ("2 cu ft per bag", 25), ("2 cu ft/bag", 25), ("1.5 cu ft", 34), ("3 cu ft", 17), ("50 L", 29), ("50 litres", 29), ("1 cu yd", 2), ("1 m3", 2), ("1 1/2 cu ft", 34)] {
        assert_eq!(full("200 sq ft", "3 in", bag, "", "").unwrap().bags, bags, "{bag}");
    }
}

/// By hand: 25 bags x 4.50 = 112.50; 50/27 x 35 = 64.81; 50 x 2 = 100; 1.4158 x 60 = 84.95.
#[test]
fn costs() {
    for (price, cost, currency) in [("$4.50 per bag", 112.5, "$"), ("4.50/bag", 112.5, ""), ("€ 4,50 per bag", 112.5, "€"), ("35 per cu yd", 64.81, ""), ("USD 35 per cubic yard", 64.81, "USD"), ("$35/yd3", 64.81, "$"), ("$35 per yard", 64.81, "$"), ("2 per cu ft", 100.0, ""), ("60 EUR per m3", 84.95, "EUR"), ("0.06/L", 84.95, "")] {
        let r = full("200 sq ft", "3 in", "", price, "").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((r.cost, r.currency.as_deref()), (Some(cost), Some(currency)), "{price}");
    }
    let r = full("200 sq ft", "3 in", "", "$35 per yard", "").unwrap();
    assert!(noted(&r, "read as cubic yard"));
    assert!(r.report().contains("Cost: $64.81 for 1.85 cu yd, not rounded up"));
}

/// By hand: 50 cu ft x 100 lb = 5000 lb; 50/27 x 1.4 x 2000 = 5185.2 lb; 50/2 x 40 = 1000 lb.
#[test]
fn weights() {
    for (density, lb) in [("100 lb/cu ft", 5000.0), ("2700 lb per cu yd", 5000.0), ("2,700 lbs per yard", 5000.0), ("1.4 tons per cu yd", 5185.185), ("1.4 US tons/cu yd", 5185.185), ("40 lb per bag", 1000.0), ("1600 kg/m3", 4994.2), ("1,600 kg/m3", 4994.2), ("1.6 t/m3", 4994.2), ("1.6 metric tons per m3", 4994.2), ("1.6 kg/L", 4994.2), ("1.6 g/cm3", 4994.2)] {
        let r = full("200 sq ft", "3 in", "", "", density).unwrap_or_else(|e| panic!("{e}"));
        assert!(close(r.weight_lb.unwrap(), lb, 0.1), "{density}: {:?}", r.weight_lb);
    }
    assert_eq!(run("200 sq ft", "3 in").unwrap().weight_lb, None);
}

// ---- Two readings ----

#[test]
fn ambiguous_input_is_refused() {
    for (bed, message) in [
        ("10x20", "could be feet or meters"),
        ("10 x 20", "could be feet or meters"),
        ("200", "has no unit"),
        ("circle 6 ft", "the diameter or the radius"),
        ("6 ft circle", "the diameter or the radius"),
        ("10 ft square", "a square with this side or an area"),
        ("10 ft sq", "a square with this side or an area"),
        ("10 ft x 20 ft x 3 in", "Enter the depth in the field for it"),
        ("3 x 4 ft x 8 ft", "3 measurements"),
        ("3 beds of 4 ft x 8 ft", "counts beds"),
        ("1,500 m2", "1500 or 1.5"),
        ("1 500 sq ft", "two numbers next to each other"),
        ("2000,000 sq ft", "comma in an unusual place"),
        ("4 m x 350", "only one of its two sides"),
        ("12' 6\" x 10", "only one of its two sides"),
        ("10 ft 20 ft", "two measurements next to each other"),
        ("10-20 ft x 5 ft", "range"),
        ("10 ft - 2 ft x 5 ft", "range"),
        ("10 ft x 20 ft (200 sq ft)", "\"(\""),
        ("10 ft x 20 ft = 200 sq ft", "\"=\""),
        ("200 sq ft 18 m2", "the number 18"),
        ("10 yards", "only one length"),
        ("triangle 6 ft", "the base and the height"),
        ("triangle 3 ft x 4 ft x 5 ft", "only the base and the height"),
        ("square 10 ft x 12 ft", "sides differ"),
        ("circle 200 sq ft", "Write the area alone"),
        ("10² x 5 ft", "\"²\""),
        ("10 ft x 2O ft", "\"o\""),
        ("10 ft.5 in x 3 ft", "a point between"),
        ("front bed: 10 ft x 20 ft", "\"front\""),
        ("length, width\n10 ft x 20 ft", "\"length\""),
        ("10,20,ft", "has no unit"),
        ("-10 ft x 20 ft", "Negative"),
        ("0 ft x 20 ft", "size of zero"),
        ("10 ft x", "no number at the end"),
        ("10 Mm x 5 Mm", "out of range"),
        ("600 m x 2 m", "out of range"),
        ("1_000 sq ft", "\"_\""),
        ("200 sq ft, 3 in", "only one length"),
        ("日本 10 ft", "日本"),
    ] {
        let e = run(bed, "3 in").map(|r| r.summary).unwrap_err();
        assert!(e.starts_with("bed: \"") && e.contains(message), "{bed}: {e}");
    }
    for (depth, message) in [("3", "inches or centimeters"), ("2-3 in", "range"), ("2 to 3 in", "\"to\""), ("3 in 7.5 cm", "two measurements"), ("3 in (7.5 cm)", "\"(\""), ("1,500 mm", "1500 or 1.5"), ("0 in", "is zero"), ("-3 in", "Negative"), ("3 in; 4 in", "more than one depth"), ("3 yd", "out of range"), ("3 cu ft", "\"cu\""), ("3 in of mulch", "\"of\""), ("one inch", "\"one\""), ("", "depth is missing"), ("21/2 in", "fraction")] {
        let e = run("200 sq ft", depth).map(|r| r.summary).unwrap_err();
        assert!(e.contains(message), "{depth}: {e}");
    }
    for (bag, message) in [("2", "cubic feet or liters"), ("40 lb", "is a weight"), ("25 kg", "is a weight"), ("64 qt", "quarts"), ("1,500 L", "1500 or 1.5"), ("0 cu ft", "is zero"), ("2 or 3 cu ft", "\"or\""), ("2 cu ft 50 lb", "the number 50"), ("2 ft", "\"ft\""), ("200 cu ft", "out of range")] {
        let e = full("200 sq ft", "3 in", bag, "", "").map(|r| r.summary).unwrap_err();
        assert!(e.starts_with("bag_size: ") && e.contains(message), "{bag}: {e}");
    }
    for (price, message) in [("4.50", "what it is for"), ("$4.50 each", "\"each\""), ("1,500 per cu yd", "1500 or 1.5"), ("$30 per ton", "price by weight"), ("$4 per bag, $35 per yard", "\",\""), ("$ 4 USD per bag", "two currencies"), ("0 per bag", "must be from"), ("-4 per bag", "Negative"), ("$35 per sq ft", "\"sq\"")] {
        let e = full("200 sq ft", "3 in", "", price, "").map(|r| r.summary).unwrap_err();
        assert!(e.starts_with("price: ") && e.contains(message), "{price}: {e}");
    }
    for (density, message) in [("50", "lb/cu ft or kg/m3"), ("1.4 tons per m3", "ton with a metric volume"), ("50 lb", "for which volume"), ("1.6", "no unit"), ("gravel", "\"gravel\""), ("1600 lb/cu ft", "out of range"), ("1 ton per bag", "ton per bag")] {
        let e = full("200 sq ft", "3 in", "", "", density).map(|r| r.summary).unwrap_err();
        assert!(e.starts_with("density: ") && e.contains(message), "{density}: {e}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    for (bed, depth, area, note) in [
        ("1,500 sq ft", "3 in", 1500.0, "1,500 was read as 1500, with a thousands comma"),
        ("10 ft x 20", "3 in", 200.0, "both sides were read in ft"),
        ("100 x 3 ft", "3 in", 300.0, "both sides were read in ft"),
        ("12' 6 x 10'", "3 in", 125.0, "12' 6 was read as 12 ft 6 in"),
        ("10,5 ft x 2 ft", "3 in", 21.0, "10,5 was read as 10.5"),
        ("about 200 sq ft", "3 in", 200.0, "\"about\" was left out"),
        ("200 sq ft", "~3 in", 200.0, "\"~\" was left out"),
        ("200 sq ft", "3'", 200.0, "the mark ' means feet"),
        ("200 sq ft", "3 ft", 200.0, "Check the unit"),
        ("200 sq ft", "5 in", 200.0, "For mulch this is deep"),
        ("200 sq ft", "4 in", 200.0, "The depth is your choice"),
        ("5 in x 5 in", "3 in", 25.0 / 144.0, "Check the units of the bed"),
    ] {
        let r = run(bed, depth).unwrap();
        assert!(close(r.area_sq_ft, area, 1e-9), "{bed}");
        assert!(noted(&r, note), "{bed} {depth}: {:?}", r.notes);
    }
    let r = run("1.500 m2", "5 cm").unwrap();
    assert!(r.area_sq_m == 1.5 && noted(&r, "For the larger number write 1500"));
    assert!(noted(&run("1.500 sq ft", "3 in").unwrap(), "1.500 was read as 1.5"));
    // 2375 m is beyond the limit, so there is only one reading.
    let r = run("2,375 m x 2 m", "5 cm").unwrap();
    assert!(r.area_sq_m == 4.75 && noted(&r, "2,375 was read as 2.375"));
    assert!(!noted(&run("200 sq ft", "4 in").unwrap(), "this is deep"));
}

// ---- Output and limits ----

#[test]
fn report_text() {
    let r = full("10 ft x 20 ft", "3 in", "", "$4.50 per bag", "").unwrap();
    assert_eq!(
        r.report(),
        "1.85 cu yd, or 25 bags of 2 cu ft\nCost: $112.50 for 25 bags\n\nVolume: 50 cu ft = 1.85 cu yd = 1.42 m³ = 1,415.84 L\nArea: 200 sq ft (18.58 m²)\nDepth: 3 in (7.62 cm)\nBags: 50 ÷ 2 cu ft = 25\nAt this depth, 1 cu yd covers 108 sq ft and 1 m³ covers 13.12 m²\n\nRead as\n- Bed: 10 ft × 20 ft = 200 sq ft\n- Depth: 3 in\n- Bag: 2 cu ft, because no other size was given\n\nNotes\n- The depth is your choice. For mulch, extension services name 2 to 4 inches (5 to 10 cm)."
    );
    let r = full("5 m x 2 m", "7.5 cm", "50 L", "", "1600 kg/m3").unwrap();
    assert!(r.report().starts_with("0.75 m³, or 15 bags of 50 L\n\nVolume: 26.49 cu ft = 0.98 cu yd = 0.75 m³ = 750 L\nArea: 10 m² (107.64 sq ft)\nDepth: 7.5 cm (2.95 in)\nBags: 750 ÷ 50 L = 15\n"), "{}", r.report());
    assert!(r.report().contains("Weight: 1,200 kg (2,645.55 lb), or 1.32 US tons of 2,000 lb"));
    assert_eq!(r.summary, "0.75 m³ = 750 L = 0.98 cu yd = 26.49 cu ft of material for 10 m² at 7.5 cm deep. That is 15 bags of 50 L. Weight: 1,200 kg (2,645.55 lb), or 1.32 US tons of 2,000 lb.");
}

#[test]
fn beds_read_as() {
    let r = run("1500 sq ft; 2 sq yd; 2 m x 3 ft; circle 1 m radius; 1,500.5 m2", "3 in").unwrap();
    assert_eq!(r.beds_read_as, ["1,500 sq ft", "2 sq yd = 18 sq ft", "2 m × 3 ft = 19.69 sq ft", "circle, 1 m radius = 3.14 m²", "1,500.5 m²"]);
}

/// 24.0001 bags are 25 bags, and the text must not show 24.
#[test]
fn rounding_up() {
    let r = run("192.001 sq ft", "3 in").unwrap();
    assert_eq!(r.bags, 25);
    assert!(r.report().contains("= 24.0001, rounded up to 25"), "{}", r.report());
    let r = run("192.00000001 sq ft", "3 in").unwrap();
    assert!(r.bags == 25 && r.report().contains("is not exactly whole, rounded up to 25"));
    // 0.1 + 0.2 in floating point is more than 0.3; this must stay 3 bags.
    assert_eq!(full("0.1 m2; 0.2 m2", "1 m", "100 L", "", "").unwrap().bags, 3);
}

#[test]
fn limits() {
    assert!(run("100000 m2", "2 m").is_ok());
    assert!(run("100000 m2; 1 m2", "2 m").unwrap_err().contains("together"));
    assert!(run(&["1 m2"; 100].join(";"), "5 cm").is_ok());
    assert!(run(&["1 m2"; 101].join(";"), "5 cm").unwrap_err().contains("101 beds"));
    assert!(run(&"é".repeat(2001), "5 cm").unwrap_err().contains("too long"));
    assert!(run("1 m2", &"5".repeat(101)).unwrap_err().contains("too long"));
    assert!(run(&format!("{} sq ft", "9".repeat(21)), "3 in").unwrap_err().contains("20 digits"));
    let many = (0..100).map(|i| format!("1,{:03} sq ft", i + 100)).collect::<Vec<_>>().join("; ");
    let r = run(&many, "3 in").unwrap();
    assert_eq!(r.notes.len(), 12);
    assert!(r.notes[11].starts_with("And ") && r.report().contains("And 80 more beds"));
}

/// Nothing may panic, whatever is typed.
#[test]
fn odd_text() {
    for text in ["", " ", ";", ",", "'", "\"", "''", "x", ".", "-", "/", "1/", "/2", "1/2/3", "½", "²", "é2", "5é3", "ft", "1e5 ft", "10 ft x ½", "٣ in", "😀", "1 m³", "6 ft in", "circle", "circle:", "right", "diameter", "~", "about", "bed:", "$", "1ſ", "10 ftx", "İ 3 in", "3-", "3-é", "sq ft", "1 ton", "1 per", "1 kg per", "5 in x 5 in x 5 in x", "&", "1\t2"] {
        let _ = run(text, "3 in");
        let _ = run("200 sq ft", text);
        let _ = full("200 sq ft", "3 in", text, text, text);
    }
}

/// 200 sq ft at 3 in = 50 cu ft = 1.8519 cu yd; 1.4 t of 2204.62 lb each
#[test]
fn a_metric_tonne_per_cubic_yard_is_noted() {
    for density in ["1.4 t/cu yd", "1.4 T per cu yd", "1.4 tonnes per cu yd"] {
        let r = full("200 sq ft", "3 in", "", "", density).unwrap();
        assert!(close(r.weight_lb.unwrap(), 5715.69, 0.1) && noted(&r, "metric tonne"), "{density}: {:?}", r.weight_lb);
    }
    assert!(!noted(&full("200 sq ft", "3 in", "", "", "1.6 t/m3").unwrap(), "metric tonne"));
}
