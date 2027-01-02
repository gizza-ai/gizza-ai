use super::*;

const SQUARE_FOOT: f64 = 0.09290304;

/// room, minus, tile_size, waste_percent, pieces_per_box, box_coverage, price
fn all(f: [&str; 7]) -> Result<Estimate, String> {
    calculate(&Input { room: f[0], minus: f[1], tile_size: f[2], waste_percent: f[3], pieces_per_box: f[4], box_coverage: f[5], price: f[6] })
}

fn room(text: &str) -> Result<Estimate, String> {
    all([text, "", "", "", "", "", ""])
}

fn tile(text: &str) -> Result<Estimate, String> {
    all(["12 ft x 15 ft", "", text, "", "", "", ""])
}

fn label(text: &str) -> Result<Estimate, String> {
    all(["12 ft x 15 ft", "", "", "", "", text, ""])
}

fn price(text: &str) -> Result<Estimate, String> {
    all(["12 ft x 15 ft", "", "12 x 24 in", "", "8", "", text])
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

/// Fails with the text if the result has no note that contains `part`.
fn noted(result: Result<Estimate, String>, part: &str) -> Estimate {
    let r = result.unwrap_or_else(|e| panic!("{part}: {e}"));
    assert!(r.notes.iter().any(|n| n.contains(part)), "{part}: {:?}", r.notes);
    r
}

fn refused(result: Result<Estimate, String>, part: &str) {
    match result {
        Ok(r) => panic!("{part}: {}", r.summary),
        Err(e) => assert!(e.contains(part), "{part}: {e}"),
    }
}

/// builderology.com/calculators/flooring-calculator, read on 2027-01-02: 15 x 12 ft is 180 sq ft
/// (16.72 m²); 5% waste is 189 sq ft and 10 boxes of 20 sq ft (200 sq ft); 15% is 207 sq ft and 11 boxes.
#[test]
fn builderology() {
    for (waste, area, boxes) in [("5", 189.0, 10), ("15", 207.0, 11)] {
        let r = all(["15 ft x 12 ft", "", "", waste, "", "20 sq ft", ""]).unwrap();
        assert_eq!((r.net_area_sq_ft, r.area_with_waste_sq_ft, r.boxes, r.boxes_cover_sq_ft), (180.0, area, Some(boxes), Some(20.0 * boxes as f64)));
        assert!(r.summary.contains("180 sq ft (16.72 m²)"));
    }
}

/// fieldtics.com/tools/flooring-calculator, table "Boxes of flooring by room size", read on
/// 2027-01-02: boxes of 20 sq ft without and with 10% extra.
#[test]
fn fieldtics_table() {
    for (area, without, with) in [("12 x 12 ft", 8, 8), ("200 sq ft", 10, 11), ("300 sq ft", 15, 17), ("500 sq ft", 25, 28), ("1,000 sq ft", 50, 55), ("1,500 sq ft", 75, 83)] {
        for (waste, boxes) in [("0", without), ("10", with), ("", with)] {
            assert_eq!(all([area, "", "", waste, "", "20 sq ft", ""]).unwrap().boxes, Some(boxes), "{area} {waste}");
        }
    }
}

/// omnicalculator.com/construction/flooring, read on 2027-01-02: 16' x 13' is 208 sq ft, 218.4
/// with 5%, and $565.66 at $2.59 per square foot. 10' x 15' with 5% is 157.5 sq ft.
#[test]
fn omni() {
    let r = all(["16' x 13'", "", "", "5", "", "", "$2.59 per square foot"]).unwrap();
    assert_eq!((r.net_area_sq_ft, r.area_with_waste_sq_ft, r.cost, r.currency.as_deref()), (208.0, 218.4, Some(565.66), Some("$")));
    assert_eq!(all(["10’ × 15’", "", "", "5", "", "", ""]).unwrap().area_with_waste_sq_ft, 157.5);
}

/// The tool's backlog entry gives these as sure values, worked out by hand.
#[test]
fn backlog_values() {
    let r = all(["12 ft x 15 ft", "", "12 x 24 in", "", "8", "", ""]).unwrap();
    assert_eq!((r.net_area_sq_ft, r.area_with_waste_sq_ft, r.pieces, r.boxes), (180.0, 198.0, Some(99), Some(13)));
    assert_eq!(label("22.5 sq ft").unwrap().boxes, Some(9));
    let r = all(["4 m x 3.5 m", "", "60 x 60 cm", "10", "4", "", ""]).unwrap();
    assert_eq!((r.net_area_sq_m, r.pieces_without_waste, r.pieces, r.boxes), (14.0, Some(39), Some(43), Some(11)));
}

/// 1 ft² = 0.09290304 m² exactly (NIST SP 811, appendix B.8), and 1 yd² = 9 ft².
#[test]
fn units() {
    for (text, metres) in [("1,000 sq ft", 92.90304), ("20 sq yd", 16.7225472), ("100 m2", 100.0), ("1 yd x 1 yd", 0.83612736), ("10 ft x 10 ft", 9.290304), ("3 m 50 cm x 4 m", 14.0), ("3500 mm x 400 cm", 14.0), ("4 yd 1 ft x 13 ft", 169.0 * SQUARE_FOOT)] {
        let r = room(text).unwrap();
        assert!(close(r.net_area_sq_m, metres), "{text}: {}", r.net_area_sq_m);
        assert!(close(r.net_area_sq_ft * SQUARE_FOOT, metres), "{text}");
    }
}

/// 300 random floors, calculated with Python's exact fractions by a separate script.
#[test]
fn python_cases() {
    let mut n = 0;
    for line in include_str!("python_cases.txt").lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(" | ").map(str::trim).collect();
        let r = all([f[0], f[1], f[2], f[3], f[4], f[5], f[6]]).unwrap_or_else(|e| panic!("{line}: {e}"));
        let shown = |v: Option<u64>| v.map_or("-".to_string(), |v| v.to_string());
        assert!(close(r.net_area_sq_m, f[7].parse().unwrap()) && close(r.area_with_waste_sq_m, f[8].parse().unwrap()), "{line}");
        assert_eq!((shown(r.pieces), shown(r.boxes)), (f[9].to_string(), f[10].to_string()), "{line}");
        assert_eq!(r.cost.map_or("-".to_string(), |c| format!("{c:.2}")), f[11], "{line}");
        n += 1;
    }
    assert_eq!(n, 300);
}

/// L-shapes: by hand, 12 x 15 + 4 x 6 = 204 sq ft; 20 x 15 - 8 x 5 = 260 sq ft.
#[test]
fn several_rectangles() {
    for text in ["12 ft x 15 ft; 4 ft x 6 ft", "12 x 15 ft\n4 x 6 ft\n", "12 ft x 15 ft + 4 ft x 6 ft", "12 ft x 15 ft, 4 ft x 6 ft", "12'x15',4'x6'", "12 by 15 ft and 4 by 6 ft", "180 sq ft; 4 ft x 6 ft"] {
        assert_eq!(room(text).unwrap().net_area_sq_ft, 204.0, "{text}");
    }
    for minus in ["8 ft x 5 ft", "40 sq ft", "4 ft x 5 ft; 20 sq ft"] {
        assert_eq!(all(["20 ft x 15 ft", minus, "", "", "", "", ""]).unwrap().net_area_sq_ft, 260.0, "{minus}");
    }
    for minus in ["", " ", "none", "0", "No"] {
        assert_eq!(all(["20 ft x 15 ft", minus, "", "", "", "", ""]).unwrap().net_area_sq_ft, 300.0, "{minus}");
    }
    refused(all(["10 ft x 10 ft", "100 sq ft", "", "", "", "", ""]), "no floor is left");
    noted(all(["10 ft x 10 ft", "51 sq ft", "", "", "", "", ""]), "More than half");
}

#[test]
fn spellings_of_a_length() {
    for text in ["12' 6\" x 10'", "12'6\" x 10'", "12'-6\" x 10'", "12’ 6” × 10’", "12 ft 6 in x 10 ft", "12ft 6in by 10ft", "12.5 ft x 10 ft", "12½ ft x 10 ft", "12 1/2 ft x 10 ft", "12-1/2 ft x 10 ft", "12' 6'' X 10'", "12 Feet 6 Inches * 10 FEET", "150 in x 10 ft", "12 ft. 6 in. x 10 ft.", "12′ 6″ x 120″", "12 ft - 6 in x 10 ft"] {
        assert_eq!(room(text).unwrap_or_else(|e| panic!("{text}: {e}")).net_area_sq_ft, 125.0, "{text}");
    }
    for text in ["180 sq ft", "180 sq. ft.", "180sqft", "180 ft²", "180 ft^2", "180 SF", "180 square feet", "20 yd2"] {
        assert_eq!(room(text).unwrap().net_area_sq_ft, 180.0, "{text}");
    }
    for text in ["14 m²", "14m2", "14 sqm", "14 sq m", "14 square metres", "14,0 m2", "3.5m x 4m", "3.5 x 4 M", "350cm x 4000mm"] {
        assert_eq!(room(text).unwrap().net_area_sq_m, 14.0, "{text}");
    }
    for text in ["12 x 24 in", "12x24in", "12\"x24\"", "12 x 24\"", "1 ft x 2 ft", "1 x 2 ft", "12 in. x 24 in."] {
        assert_eq!(tile(text).unwrap().pieces, Some(99), "{text}");
    }
}

/// Inputs that could mean two things: refused.
#[test]
fn ambiguous_input_is_refused() {
    refused(room("12 x 15"), "could be feet or meters");
    refused(tile("12x24"), "inches in the US and in centimeters");
    refused(tile("60x60"), "inches in the US and in centimeters");
    refused(tile("12 in"), "also for a square tile");
    refused(room("12 ft x 15 ft x 8 ft"), "Leave out the height");
    refused(room("2 x 12 ft x 15 ft"), "3 measurements");
    refused(tile("7 in x 48 in x 5 mm"), "Leave out the thickness");
    refused(room("1,500 m2"), "could be 1500 or 1.5");
    refused(room("1.500 m2"), "could be 1500 or 1.5");
    refused(room("1 500 sq ft"), "two numbers 1 and 500");
    refused(room("2000,000 sq ft"), "unusual place");
    refused(room("12 ft, 6 in x 10 ft"), "without a comma");
    refused(room("4 m x 350"), "Write a unit after 350 too");
    refused(room("3.5 m x 400"), "Write a unit after 400 too");
    refused(room("12 ft x 15 ft - 3 ft x 3 ft"), "areas to leave out in minus");
    // The advice must work.
    refused(room("1.125 m2"), "could be 1125 or 1.1250");
    assert_eq!(room("1.1250 m2").unwrap().net_area_sq_m, 1.125);
    refused(price("3.495 per sq ft"), "could be 3495 or 3.4950");
    assert_eq!(price("3.4950 per sq ft").unwrap().cost, Some(726.96));
}

/// Inputs that could mean two things: a note says how they were read.
#[test]
fn chosen_reading_is_noted() {
    assert_eq!(noted(room("12 ft x 15"), "15 was read as ft too").net_area_sq_ft, 180.0);
    assert_eq!(noted(room("12' 6 x 10'"), "12' 6 was read as 12 ft 6 in").net_area_sq_ft, 125.0);
    assert_eq!(noted(room("1,500 sq ft"), "1,500 was read as 1500, with a thousands comma").net_area_sq_ft, 1500.0);
    assert_eq!(noted(room("3,5 m x 4 m"), "3,5 was read as 3.5, with a decimal comma").net_area_sq_m, 14.0);
    assert_eq!(noted(room("3,500 m x 4 m"), "3,500 was read as 3.5, because 3500 is not possible").net_area_sq_m, 14.0);
    assert_eq!(noted(room("3,500 mm x 4.000 mm"), "4.000 was read as 4000, because 4 is not possible").net_area_sq_m, 14.0);
    assert!(close(noted(room("8.6 ft x 10 ft"), "is not 8 ft 6 in").net_area_sq_ft, 86.0));
}

/// The label of a box and the pieces in it.
#[test]
fn boxes_by_label_and_by_pieces() {
    let with = |tile, pieces, label| all(["12 ft x 15 ft", "", tile, "", pieces, label, ""]);
    // They agree: 8 x 2 sq ft.
    assert_eq!(with("12 x 24 in", "8", "16 sq ft").unwrap().boxes, Some(13));
    refused(with("12 x 24 in", "8", "15.5 sq ft"), "8 pieces of this tile_size cover 16 sq ft, but box_coverage is 15.5 sq ft");
    refused(with("12 x 24 in", "8", "22.5 sq ft"), "leave out tile_size");
    // The advice works.
    assert_eq!(with("", "8", "15.5 sq ft").unwrap().boxes, Some(13));
    // 2 sq ft in 15.5: no whole number.
    noted(with("12 x 24 in", "", "15.5 sq ft"), "would hold 7.75 pieces");
    let r = with("12 x 24 in", "", "16.05 sq ft").unwrap();
    assert_eq!((r.pieces_per_box, r.box_coverage_sq_ft), (Some(8), Some(16.0)));
    refused(with("", "8", ""), "Add tile_size");
    refused(with("24 x 48 in", "", "2 sq ft"), "one piece of this tile_size is 8 sq ft");
    // 198 / 15.9 = 12.45 and 208 / 16 = 13: a label a little too large must not give too few pieces.
    let r = all(["208 sq ft", "", "12 x 24 in", "0", "8", "16.1 sq ft", ""]).unwrap();
    assert_eq!((r.pieces, r.boxes, r.notes.len()), (Some(104), Some(13), 1));
    let r = noted(all(["209 sq ft", "", "12 x 24 in", "0", "8", "16.1 sq ft", ""]), "The smaller area was used: 16 sq ft");
    assert_eq!((r.pieces, r.boxes), (Some(105), Some(14)));
    for (text, metres) in [("1,44 m2", 1.44), ("1.858 m2", 1.858), ("1,858 m2", 1.858), ("2.13 m² per box", 2.13), ("2.13 m2/box", 2.13)] {
        assert_eq!(label(text).unwrap().box_coverage_sq_m, Some(metres), "{text}");
    }
    refused(label("22.5"), "could be square feet or square meters");
    refused(label("1,500 sq ft"), "could be 1500 or 1.5");
    refused(label("about 22.5 sq ft"), "not one number with an area unit");
    refused(label("22.5 sq ft (2.09 m2)"), "not one number with an area unit");
}

#[test]
fn counts_and_percentages() {
    let waste = |w| all(["100 m2", "", "", w, "", "", ""]);
    for (text, v) in [("", 10.0), ("10%", 10.0), ("10 %", 10.0), ("7,5", 7.5), ("0", 0.0), ("50", 50.0), ("1", 1.0), ("12.5", 12.5)] {
        let r = waste(text).unwrap();
        assert_eq!((r.waste_percent, r.area_with_waste_sq_m), (v, 100.0 + v), "{text}");
    }
    for (text, part) in [("0.1", "could be 0.1% or 10%"), ("1.1", "which is 10% extra"), ("-5", "negative"), ("51", "too much"), ("ten", "not a number"), ("10-15", "not a number"), ("10 15", "without spaces"), ("1,500", "two things"), ("NaN", "not a number")] {
        refused(waste(text), part);
    }
    let pieces = |n| all(["12 ft x 15 ft", "", "12 x 24 in", "", n, "", ""]);
    for text in ["8", "8 pieces", "8.0", "8 tiles per box", "8 per box", "8 pcs/box"] {
        assert_eq!(pieces(text).unwrap().boxes, Some(13), "{text}");
    }
    for (text, part) in [("0", "from 1 to 10000"), ("10001", "from 1 to 10000"), ("8.5", "whole number"), ("-8", "negative"), ("16 sq ft", "Use box_coverage"), ("1,500", "two things"), ("1 500", "without spaces"), ("8 or 9", "without spaces")] {
        refused(pieces(text), part);
    }
}

/// By hand: 13 boxes of 8 tiles of 2 sq ft are 104 tiles and 208 sq ft.
#[test]
fn prices() {
    for (text, cost, basis) in [
        ("45 per box", 585.0, "13 boxes"),
        ("$45/box", 585.0, "13 boxes"),
        ("45 € / box", 585.0, "13 boxes"),
        ("45 USD per carton", 585.0, "13 boxes"),
        ("2.10 per tile", 218.4, "the 104 pieces in 13 boxes"),
        ("£3.49 per sq ft", 725.92, "the 208 sq ft in 13 boxes"),
        ("3,49/sqft", 725.92, "the 208 sq ft in 13 boxes"),
        ("10 per sq yd", 231.11, "the 208 sq ft in 13 boxes"),
    ] {
        let r = price(text).unwrap();
        assert_eq!((r.cost, r.cost_is_for.as_deref()), (Some(cost), Some(basis)), "{text}");
    }
    assert!(price("$45/box").unwrap().report().contains("Cost: $585.00 for 13 boxes"));
    assert!(price("45 usd per box").unwrap().report().contains("Cost: USD 585.00 for 13 boxes"));
    for (text, part) in [("3.49", "does not say what it is for"), ("45 box", "after the amount"), ("45 each", "after the amount"), ("45 per room", "where box, piece"), ("1,500 per box", "could be 1500 or 1.5"), ("1.500 per box", "could be 1500 or 1.5"), ("0 per box", "above 0"), ("-1 per box", "negative"), ("10001 per box", "at most 10000"), ("$45 € per box", "two currencies"), ("40-45 per box", "range"), ("1/2 per box", "fraction")] {
        refused(price(text), part);
    }
    refused(all(["12 ft x 15 ft", "", "12 x 24 in", "", "", "", "45 per box"]), "Add pieces_per_box");
    refused(all(["12 ft x 15 ft", "", "", "", "", "22.5 sq ft", "2 per piece"]), "Add tile_size");
    let r = all(["12 ft x 15 ft", "", "12 x 24 in", "", "", "", "2 per piece"]).unwrap();
    assert_eq!((r.cost, r.cost_is_for.as_deref()), (Some(198.0), Some("99 pieces")));
}

/// Rounding up happens once, and floating-point noise does not add a box.
#[test]
fn exact_rounding() {
    // 0.1 x 3 and 1.1 x 1.1 have noise in f64. 12.1 m² with 10% is 13.31 = 11 x 1.21.
    let r = all(["11 m x 1.1 m", "", "1.1 m x 1.1 m", "10", "1", "", ""]).unwrap();
    assert_eq!((r.pieces, r.boxes), (Some(11), Some(11)));
    // 100.0001 m² in boxes of 2 m²: 51, and the quotient does not look like 50.
    let r = all(["100.0001 m2", "", "", "0", "", "2 m2", ""]).unwrap();
    assert_eq!(r.boxes, Some(51));
    assert!(r.report().contains("= 50.0001, rounded up to 51") || r.report().contains("= 50.00005, rounded up to 51"), "{}", r.report());
    // 90 tiles with 10% are 99, not 100.
    assert_eq!(tile("12 x 24 in").unwrap().pieces, Some(99));
}

#[test]
fn limits() {
    assert!(room("500 m x 200 m").is_ok());
    refused(room("501 m x 2 m"), "out of range");
    refused(room("500 m x 201 m"), "out of range");
    refused(room("60000 m2; 50000 m2"), "the total is more than");
    refused(room("5 cm x 2 m"), "out of range");
    refused(room("0 ft x 15 ft"), "out of range");
    refused(room("0 sq ft"), "out of range");
    refused(room("-12 ft x 15 ft"), "negative");
    refused(tile("5 mm x 5 mm"), "out of range");
    refused(tile("12' x 24'"), "out of range");
    refused(tile("12' x 15'"), "too large for one tile");
    refused(label("51 m2"), "out of range");
    refused(room(""), "room is missing");
    refused(room(" ; "), "there is no size");
    assert!(room(&vec!["1 m x 1 m"; 100].join(";")).is_ok());
    refused(room(&vec!["1 m x 1 m"; 101].join(";")), "101 entries");
    refused(room(&"9".repeat(2001)), "too long");
    refused(tile(&"é".repeat(201)), "too long");
    refused(room(&"9".repeat(1999)), "has no unit");
    refused(room(&format!("{} ft x 2 ft", "9".repeat(100))), "more than 20 digits");
    noted(room("12 in x 15 in"), "The floor is only 1.25 sq ft");
    noted(room("12\" x 15'"), "The floor is only 15 sq ft");
    noted(all(["1 m x 1 m", "", "1.2 x 1.2 m", "", "", "", ""]), "larger than the whole floor");
}

/// Words, other tables and typing errors are not guessed.
#[test]
fn other_text_is_refused() {
    for text in ["about 12 ft x 15 ft", "kitchen: 12 ft x 15 ft", "12 ft x 15 ft (net)", "12 ft x 15 ft = 180 sq ft", "length,width\n12 ft,15 ft", "12 ft,15 ft", "12 ft wide x 15 ft long", "12 ft 15 ft", "12 fx x 15 ft", "1O ft x 12 ft", "12 ft x", "x 12 ft", "12 ft x x 15 ft", "1_000 sq ft", "1e3 sq ft", "0x10 ft", "12-15 ft x 10 ft", "12 x 15 sq ft", "180 sq ft - 20 sq ft", "15 ft - 3 ft x 10 ft", "12 ft 14 in x 10 ft", "12.5 ft 6 in x 10 ft", "3 m 50 x 4 m", "3m50 x 4m", "12/5 ft x 10 ft", "1/0 ft x 10 ft", "12 m x 10 ft 6 cm", "ft", "☃", "１２ ft x 15 ft", "12 ft x 15 ft; 4 ft x 6", "180 sq in", "180 acres", "1/2/3 ft x 2 ft"] {
        if text == "12 ft x 15 ft; 4 ft x 6" {
            noted(room(text), "6 was read as ft too");
            continue;
        }
        match room(text) {
            Ok(r) => panic!("{text}: {}", r.summary),
            Err(e) => assert!(e.starts_with("room: \"") && e.contains("Enter length x width"), "{text}: {e}"),
        }
    }
    refused(tile("12 x 24 in; 6 x 6 in"), "more than one size");
    refused(tile("2 sq ft"), "both sides are needed");
}

#[test]
fn texts_agree_with_fields() {
    let r = all(["12 ft x 15 ft", "3 ft x 2 ft", "12 x 24 in", "10", "8", "", "$45 per box"]).unwrap();
    for text in [r.report(), &r.summary] {
        for part in ["174 sq ft (16.17 m²)", "191.4 sq ft (17.78 m²)", "Buy 12 boxes (96 pieces)", "$540.00 for 12 boxes", "12 ft × 15 ft", "3 ft × 2 ft", "12 in × 24 in"] {
            assert!(text.contains(part), "{part}: {text}");
        }
    }
    assert_eq!((r.pieces, r.pieces_without_waste, r.boxes, r.cost), (Some(96), Some(87), Some(12), Some(540.0)));
    let many = vec!["8.6 ft x 9.7 ft"; 50].join("; ") + "; " + &(1..=40).map(|i| format!("{i},5 m x 2 m")).collect::<Vec<_>>().join("; ");
    let r = room(&many).unwrap();
    assert!(r.notes.len() == 12 && r.notes[10].starts_with("And ") && r.notes[11].contains("trade habit"), "{:?}", r.notes);
    assert!(r.room_read_as.ends_with("and 84 more"));
}
