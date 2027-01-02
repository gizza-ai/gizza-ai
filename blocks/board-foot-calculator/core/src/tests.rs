use super::*;

fn calc(boards: &str) -> Outcome {
    with(boards, "", "").unwrap_or_else(|e| panic!("{boards}: {e}"))
}

fn with(boards: &str, price: &str, waste_percent: &str) -> Result<Outcome, String> {
    calculate(&Input { boards, price, waste_percent })
}

#[track_caller]
fn refused(boards: &str, message: &str) {
    match with(boards, "", "") {
        Ok(o) => panic!("{boards} was read: {}", o.report()),
        Err(e) => assert!(e.contains(message), "{boards}: {e}"),
    }
}

fn has_note(o: &Outcome, text: &str) -> bool {
    o.notes.iter().any(|n| n.contains(text))
}

// ---- Known answers ----

// Omni Calculator, "How many board feet are in a 2x4?" (omnicalculator.com/construction/board-foot,
// read 2027-01-02): thirds, for lengths from 6 to 24 ft.
#[test]
fn omni_2x4_table() {
    for (feet, thirds) in [(6, 12), (8, 16), (10, 20), (12, 24), (14, 28), (16, 32), (18, 36), (20, 40), (22, 44), (24, 48)] {
        let o = calc(&format!("2x4x{feet}"));
        assert!((o.board_feet - f64::from(thirds) / 3.0).abs() < 0.0051, "{feet}: {}", o.board_feet);
    }
}

// Omni Calculator, example on the same page: 5 boards of 1.25 in × 10 in × 8 ft at $4.15:
// 8.33 each, 41.67 together, $172.92.
#[test]
fn omni_example() {
    let o = with("5 pcs 5/4 x 10 x 8", "$4.15", "").unwrap();
    assert_eq!((o.rows[0].board_feet_each, o.board_feet, o.cost), (8.333, 41.67, Some(172.92)));
    assert!(o.summary.ends_with("$172.92 at $4.15 per board foot"), "{}", o.summary);
}

// Engineering ToolBox, "Board Feet Chart and Calculator" (engineeringtoolbox.com/board-foot-d_1453.html,
// read 2027-01-02): 3 in × 2 in × 12 ft = 6, and the board feet in one linear foot of eight sizes.
#[test]
fn engineering_toolbox() {
    assert_eq!(calc("3x2x12").board_feet, 6.0);
    for (size, in_24_feet) in [("1x4", 8.0), ("1x6", 12.0), ("1x8", 16.0), ("1x12", 24.0), ("2x4", 16.0), ("2x6", 24.0), ("2x8", 32.0), ("2x12", 48.0)] {
        assert_eq!(calc(&format!("24 lf of {size}")).board_feet, in_24_feet, "{size}");
    }
}

// Given with the task, checked with Python fractions.
#[test]
fn sure_values() {
    for (boards, bf) in [
        ("1 in x 6 in x 8 ft", 4.0),
        ("2x4x8", 5.333),
        ("10 pcs 2x4x8", 53.33),
        ("1.5 x 3.5 in x 8 ft", 3.5),
        ("8/4 x 7 in x 96 in", 9.333),
        ("5/4 x 8 in x 10 ft", 8.333),
        ("20 pcs 2x6x12", 240.0),
        ("1 in x 12 in x 1 ft", 1.0),
    ] {
        assert_eq!(calc(boards).board_feet, bf, "{boards}");
    }
}

// 1 in = 2.54 cm exactly (NIST SP 811), so 144 in³ = 2359.737216 cm³ and 1 m³ = 423.776 board feet.
#[test]
fn cubic_metres() {
    assert!((CUBIC_METRES * 1e6 - 144.0 * 2.54 * 2.54 * 2.54).abs() < 1e-9);
    assert!((1.0 / CUBIC_METRES - 423.776).abs() < 0.0005);
    // 100 boards of 20 mm × 100 mm × 5 m are 1 m³.
    let o = calc("100 pcs 20 mm x 100 mm x 5 m");
    assert_eq!((o.cubic_metres, o.board_feet), (1.0, 423.78));
}

// 200 random boards with Python's fractions, exact until the last rounding; random.seed(20270102).
// boards | price | waste | board feet | m³ | board feet with waste | cost with waste
#[test]
fn python_cases() {
    let mut n = 0;
    for line in include_str!("python_cases.txt").lines() {
        let c: Vec<&str> = line.split('|').collect();
        let o = with(c[0], c[1], c[2]).unwrap_or_else(|e| panic!("{line}: {e}"));
        let got = [o.board_feet, o.cubic_metres, o.board_feet_with_waste, o.cost_with_waste.unwrap()];
        for (got, want) in got.iter().zip(&c[3..]) {
            assert_eq!(*got, want.parse::<f64>().unwrap(), "{line}");
        }
        n += 1;
    }
    assert_eq!(n, 200);
}

// Archtoolbox table of nominal and actual sizes (see nominal.rs); 1.5 × 3.5 × 8 ÷ 12 = 3.5.
#[test]
fn nominal_and_actual() {
    let o = calc("2x4x8");
    assert_eq!(o.notes.len(), 1);
    assert!(has_note(&o, "(2 × 4 in → 1.5 × 3.5 in). With the planed sizes the total is 3.5 board feet (0.008259 m³)"), "{:?}", o.notes);
    // Ten 1x8: 0.75 × 7.25 × 8 ÷ 12 × 10 = 36.25
    assert!(has_note(&calc("10 pcs 1x8x8"), "the total is 36.25 board feet"));
    let o = calc("1 1/2 x 3 1/2 x 8");
    assert_eq!((o.board_feet, o.notes.len()), (3.5, 1));
    assert!(has_note(&o, "(1.5 × 3.5 in → 2 × 4 in). Billed like that the total is 5.333 board feet"), "{:?}", o.notes);
    // Not a nominal softwood size: quarters, odd widths and metric sizes.
    for boards in ["4/4 x 6 x 8", "2x7x8", "1x5x8", "51 mm x 102 mm x 2.4 m"] {
        assert!(!has_note(&calc(boards), "planed"), "{boards}");
    }
    // UK order, and both kinds in one list: 5.333 + 3.5
    assert!(has_note(&calc("4x2x8"), "(4 × 2 in → 1.5 × 3.5 in)"));
    let o = calc("2x4x8\n1.5x3.5x8");
    assert_eq!((o.board_feet, o.notes.len()), (8.833, 2));
    assert!(has_note(&o, "With the planed sizes the total is 7 board feet"));
    assert!(has_note(&o, "Billed like that the total is 10.67 board feet"));
}

#[test]
fn thin_boards() {
    // 0.5 × 6 × 8 ÷ 12 = 2; counted as 1 inch it is 4.
    let o = calc("1/2 x 6 x 8");
    assert_eq!(o.board_feet, 2.0);
    assert!(has_note(&o, "boards under 1 in (1/2 × 6 in). Some yards bill them as 1 in thick. Billed like that the total is 4 board feet"), "{:?}", o.notes);
    assert!(!has_note(&calc("3/4 x 5.5 x 8"), "Some yards"));
}

// ---- Forms ----

#[test]
fn same_board() {
    for boards in [
        "2x4x8", "2 x 4 x 8", "2X4X8", "2×4×8", "2*4*8", "2 by 4 by 8", "2by4by8", "2x4x8'", "2x4x8’", "2x4x8 ft", "2x4x8ft", "2x4x8 FT.", "2x4x8 feet",
        "2x4x96\"", "2x4x96”", "2x4x96''", "2x4x96 in", "2x4x96 inches", "2\"x4\"x8'", "2\" x 4\" x 8'", "2 in. x 4 in. x 8 ft.", "2inx4inx8ft", "2-in x 4-in x 8-ft",
        "50.8 mm x 101.6 mm x 2438.4 mm", "5.08cm x 10.16cm x 243.84cm", "5,08 cm x 10,16 cm x 2.4384 m", "50.8 Mm x 101.6 MM x 2.4384 M",
        "8/4 x 4 x 8", "8/4\" x 4\" x 8'", "1 pc 2x4x8", "2x4x8 x1", "\"2x4x8\"", "“2x4x8”", "`2x4x8`.", "2x4x8,", "2x4x8?", "Size: 2x4x8", "boards: 2x4x8", "- 2x4x8", "• 2x4x8", "* 2x4x8",
        "2.0x4.00x8", "8 lf of 2x4", "8 linear feet 2x4", "2x4x8 lf", "2x4x8 linear ft", "2x4x8 ft 0 in",
    ] {
        let o = calc(boards);
        assert_eq!((o.board_feet, o.linear_feet), (5.333, 8.0), "{boards}");
    }
    let o = calc("about 2x4x8");
    assert!(has_note(&o, "\"about\" was left out"));
}

#[test]
fn fractions_and_feet_with_inches() {
    for (boards, t, w, l) in [
        ("1 1/2 x 3 1/2 x 8", 1.5, 3.5, 8.0),
        ("1-1/2 x 3-1/2 x 8", 1.5, 3.5, 8.0),
        ("1½ x 3½ x 8", 1.5, 3.5, 8.0),
        ("1 1/2\" x 3 1/2\" x 8 1/2'", 1.5, 3.5, 8.5),
        ("13/16 in x 5 in x 7 ft 6 in", 0.8125, 5.0, 7.5),
        ("2x4x8'6\"", 2.0, 4.0, 8.5),
        ("2x4x8' 6\"", 2.0, 4.0, 8.5),
        ("2x4x8'-6\"", 2.0, 4.0, 8.5),
        ("2x4x8’ 4 1/2”", 2.0, 4.0, 8.375),
        ("12/4 x 1 ft x 8 ft", 3.0, 12.0, 8.0),
        ("1,5x3,5x8", 1.5, 3.5, 8.0),
        ("1.500 x 3.500 x 8", 1.5, 3.5, 8.0),
    ] {
        let r = &calc(boards).rows[0];
        assert_eq!((r.thickness_in, r.width_in, r.length_ft), (t, w, l), "{boards}");
    }
}

#[test]
fn quantities() {
    for boards in [
        "10 pcs 1x6x8", "10pcs 1x6x8", "10 pcs. 1x6x8", "1x6x8 10 pcs.", "10 pc 1x6x8", "10 pieces of 1x6x8", "10 boards 1 x 6 x 8 ft", "10 ea 1x6x8", "1x6x8 x10", "1 x 6 x 8 x10", "1x6x8 ×10", "1x6x8 ft x 10", "1x6x8' x 10", "1x6x8'x10",
        "1x6x8 10 pcs", "1x6x8, 10 pcs", "1x6x8 x 10 pcs", "1x6x96 in 10 pieces", "1x6x8 qty 10", "1x6x8 qty: 10", "1x6x8, Qty 10",
    ] {
        let o = calc(boards);
        assert_eq!((o.board_feet, o.pieces, o.rows[0].length_ft), (40.0, Some(10), 8.0), "{boards}");
    }
    assert_eq!(calc("1,000 pcs 1x6x8").board_feet, 4000.0);
    for boards in ["0 pcs 1x6x8", "2.5 pcs 1x6x8", "1.000 pcs 1x6x8", "1,50 pcs 1x6x8", "100001 pcs 1x6x8", "007 pcs 1x6x8", "1x6x8 x0"] {
        refused(boards, "not a whole number from 1 to 100,000");
    }
    refused("10 pcs 1x6x8 x10", "two quantities");
    refused("10 pcs 1x6x8 5 pcs", "two quantities");
    refused("1 x 6 x 10 pcs", "the length is missing");
    refused("-5 pcs 1x6x8", "above zero");
}

#[test]
fn lists() {
    // 53.33 + 40 + 9.333 + 50 = 152.67
    let o = with("Boards:\n10 pcs 2x4x8\n\n- 1x6x8 x10;8/4 x 7 in x 96 in\r\n100 lf of 1x6\n", "4", "").unwrap();
    assert_eq!((o.rows.len(), o.board_feet, o.cost), (4, 152.67, Some(610.67)));
    assert_eq!((o.pieces, o.rows[3].quantity, o.linear_feet), (None, None, 268.0));
    assert!(o.steps.is_empty());
    assert_eq!(calc("\"2x4x8\"\n\"1x6x8\"").board_feet, 9.333);
    refused("2x4x8\n2x4\n1x6x8\n1x6x8z", "Board 2 of 4, \"2x4\": there are only two sizes");
    refused("2x4x8\n2x4\n1x6x8\n1x6x8z", "Board 4 of 4, \"1x6x8z\"");
    refused("a\nb\nc\nd\ne", "2 more boards could not be read");
}

// ---- Two meanings ----

#[test]
fn bare_length() {
    refused("2x4x96", "Write 96 in for inches (that is 8 ft), or 96 ft for feet");
    assert_eq!(calc("2x4x96 in").board_feet, 5.333);
    assert_eq!(calc("2x4x96 ft").board_feet, 64.0);
    refused("1x6x24.5", "probably in inches");
    refused("1x6x144", "144 lf for a total in linear feet");
    assert_eq!(calc("1x6x144 lf").board_feet, 72.0);
    for (boards, noted) in [("1x6x24", true), ("1x6x2.4", true), ("1x6x7", true), ("1 in x 6 in x 8", true), ("1x6x8", false), ("1x6x16", false), ("1x6x24 ft", false)] {
        assert_eq!(has_note(&calc(boards), "without a unit was read as feet"), noted, "{boards}");
    }
}

#[test]
fn metric_neighbours() {
    refused("19 x 140 x 2400 mm", "only the length has a metric unit");
    refused("2x4x2400 mm", "only the length has a metric unit");
    refused("19 mm x 140 x 2.4 m", "only one of thickness and width has a unit");
    refused("19 mm x 140 mm x 2400", "the length 2400 has no unit");
    refused("19 mm x 140 mm x 2.4", "the length 2.4 has no unit");
    refused("38x89x2.4 m", "the thickness 38 has no unit and is over 12");
    refused("10x50x3 m", "the width 50 has no unit and is over 12");
    refused("38x89x8", "the thickness 38 has no unit");
    assert!(has_note(&calc("2x4x2.4 m"), "was read as inches, although the length is in metres"));
    // 2.400 mm and 1.500 lf
    refused("19 mm x 140 mm x 30.000 mm", "Write 30 mm or 30000 mm");
    refused("19 mm x 1.234 mm x 2.4 m", "Write 1.2340 mm or 1234 mm");
    calc("19 mm x 1.2340 mm x 2.4 m");
    refused("1.500 lf of 1x6", "Write 1.5 lf or 1500 lf");
    refused("19 mm x 140 mm x 2.400 mm", "outside the limits");
    // 100137 mm is no board, so this has one meaning.
    let o = calc("19.050 mm x 100.137 mm x 2.4 m");
    assert_eq!((o.rows[0].thickness_in, o.rows[0].width_in), (0.75, 3.942));
    refused("19 mm x 140 mm x 2,400 mm", "a decimal mark or separate thousands");
    refused("1,500x3.5x8", "a decimal mark or separate thousands");
}

#[test]
fn quantity_or_size() {
    refused("1x6x8x10", "not clear which one is the quantity");
    refused("1 x 6 x 8 x 10", "not clear which one is the quantity");
    refused("10 x 1x6x8", "not clear which one is the quantity");
    refused("10x 1x6x8", "not clear which one is the quantity");
    refused("1 x6 x8 x10", "not clear which one is the quantity");
    refused("10 x 2 x 4 x 8'", "not clear which one is the quantity");
    refused("10 1x6x8", "two numbers next to each other");
    refused("1x6x8 10", "two numbers next to each other");
    refused("1 100x6x8", "two numbers next to each other");
    refused("1 100", "not thickness x width x length");
    refused("10 5/4 x 6 x 8", "a quantity and a thickness in quarters");
    refused("10 3/4 x 6 x 8", "10 pieces of a thinner board");
    assert!(has_note(&calc("3 3/4 x 6 x 8"), "not as a quantity: 3.75 × 6 in × 8 ft"));
    assert!(calc("1 3/4 x 6 x 8").notes.is_empty());
    refused("10 pcs 1x6x100 lf", "the length of each board or of all");
    refused("10 pcs 100 lf of 1x6", "the length of each board or of all");
    refused("1x6x100 lf x 3 pcs", "the length of each board or of all");
}

#[test]
fn refusals() {
    for (boards, message) in [
        ("", "boards is missing"),
        ("  \n ", "boards is missing"),
        (";", "there is no size in"),
        ("oak", "no size in it"),
        ("oak 2x4x8", "does not start with a number"),
        ("2x4x8 oak", "is not a unit"),
        ("2x4x8 (net)", "is not a unit"),
        ("2x4x8, 1x6x10", "more than four values"),
        ("shelf: 2x4x8", "does not start with a number"),
        ("2x4", "only two sizes"),
        ("2x4 8'", "only two sizes"),
        ("2xx8", "the width is missing"),
        ("x4x8", "the thickness is missing"),
        ("2x4x", "the length is missing"),
        ("0x4x8", "outside the limits, 1 mm to 24 in"),
        ("2x4x0", "outside the limits, 1 in to 100 ft"),
        ("-2x4x8", "above zero"),
        ("2x4x−8", "above zero"),
        ("8 ft x 2 x 4", "only one of thickness and width has a unit"),
        ("2x61 in x 8", "the width was read as 61 in"),
        ("2x4x101 ft", "write for example 250 lf"),
        ("1x6x100001 lf", "1 in to 100,000 linear ft"),
        ("2x5/4x8", "they come first"),
        ("2x4x8/4", "they come first"),
        ("9/8 x 4 x 8", "is 1 or more"),
        ("1/3 x 4 x 8", "not one of halves"),
        ("1/0 x 4 x 8", "not one of halves"),
        ("5/4 mm x 4 in x 8", "a thickness in inches"),
        ("2x4x8'14\"", "12 or more inches"),
        ("2x4x8 ft long", "leave out \"long\""),
        ("2x4x8 (rough)", "is not a unit"),
        ("2x4x8\t10", "two numbers next to each other"),
        ("1. 2x4x8", "\"1.\" is not a number"),
        ("1x6x8 @ $4", "is not a unit"),
        ("2x4x8'6", "could not be read as feet and inches"),
        ("2x4x8 ft 96 in", "12 or more inches"),
        ("2x4x8 ft (96 in)", "could not be read as feet and inches"),
        ("2x4x96 in 8 ft", "more than one size"),
        ("2x4x1e1", "is not a unit"),
        ("2x4x1_0", "is not a unit"),
        ("0x10x2x8", "not clear which"),
        ("2x4x1O", "is not a unit"),
        ("2x4x8 yd", "is not a unit"),
        ("2;4;8", "not thickness x width x length"),
        ("1,6,8", "a table or a list with commas"),
        ("1\t6\t8", "a table or a list with commas"),
        ("Thickness x Width x Length\n1x6x8", "Leave out headings"),
        // A full-width digit.
        ("２x4x8", "does not start with a number"),
        ("2x4x8é", "is not a unit"),
        ("½½x4x8", "is not a unit"),
        ("100 lf of 1x6x8", "write only thickness x width"),
        ("1 lf x 6 x 8", "after linear feet write only"),
        ("1x6 lf x 8", "linear feet are a length"),
    ] {
        refused(boards, message);
    }
}

// The text of every error that shows an example must work when it is followed.
#[test]
fn advice_works() {
    for boards in [
        "2x4x8", "10 pcs 1x6x8", "5/4 x 8 in x 10 ft", "1x6x96 in", "19 mm x 140 mm x 2.4 m", "19 mm x 140 mm x 2400 mm", "10 pcs 5/4 x 6 x 8", "1x6x8 x10", "100 lf of 2x4", "1x6x100 lf", "5/4 x 6 x 8",
        "3 pcs 3/4 x 6 x 8", "1 1/2 x 6 x 8", "0.75 x 6 x 8", "2x4x8 ft 6 in", "2x4x8'6\"", "10 pcs 3/4 x 6 x 8", "10.75 in x 6 x 8", "38 mm x 89 mm x 2.4 m", "2x4x250 lf",
    ] {
        calc(boards);
    }
}

#[test]
fn prices() {
    for (price, cost, shown) in [
        ("4.50", 24.0, "24.00 at 4.50 per"),
        ("4,50", 24.0, "24.00 at 4.50 per"),
        ("$4.50", 24.0, "$24.00 at $4.50 per"),
        ("$ 4.50/bf", 24.0, "$24.00 at $4.50 per"),
        ("4.50 per board foot", 24.0, "24.00 at 4.50 per"),
        ("Price: $4.50 per bd. ft.", 24.0, "$24.00 at $4.50 per"),
        ("4.50 EUR", 24.0, "24.00 EUR at 4.50 EUR per"),
        ("4.50€", 24.0, "€24.00 at €4.50 per"),
        ("$4.50 CAD", 24.0, "$24.00 CAD at $4.50 CAD per"),
        ("0.855", 4.56, "4.56 at 0.855 per"),
        ("1500", 8000.0, "8,000.00 at 1,500.00 per"),
    ] {
        let o = with("2x4x8", price, "").unwrap_or_else(|e| panic!("{price}: {e}"));
        assert_eq!(o.cost, Some(cost), "{price}");
        assert!(o.summary.contains(shown), "{price}: {}", o.summary);
    }
    assert!(has_note(&with("2x4x8", "4.500", "").unwrap(), "was read as 4.500"));
    assert!(has_note(&with("2x4x8", "about 4.5", "").unwrap(), "left out of the price"));
    for (price, message) in [
        ("$1,500", "the comma can be a decimal mark"),
        ("2000,000", "the comma can be a decimal mark"),
        ("$850 per MBF", "Divide it by 1000"),
        ("$850/MBF", "Divide it by 1000"),
        ("85 cents", "0.85"),
        ("85¢", "0.85"),
        ("-4", "below zero"),
        ("0", "outside the limits"),
        ("10001", "outside the limits"),
        ("$4 each", "could not be read"),
        ("$4 per linear foot", "could not be read"),
        ("$4/ft", "could not be read"),
        ("4 5", "could not be read"),
        ("4-5", "could not be read"),
        ("$", "could not be read"),
        ("é", "could not be read"),
    ] {
        let e = with("2x4x8", price, "").unwrap_err();
        assert!(e.starts_with("price: ") && e.contains(message), "{price}: {e}");
    }
}

#[test]
fn waste() {
    // 240 × 1.1 = 264; 264 × 2 = 528
    for w in ["10", "10%", "10 %", "10.0", "waste: 10%"] {
        let o = with("20 pcs 2x6x12", "2", w).unwrap();
        assert_eq!((o.board_feet, o.board_feet_with_waste, o.cost, o.cost_with_waste), (240.0, 264.0, Some(480.0), Some(528.0)), "{w}");
        assert!(o.summary.starts_with("Total with 10% waste: 264 board feet"));
    }
    let o = with("20 pcs 2x6x12", "", "0").unwrap();
    assert_eq!((o.board_feet_with_waste, o.summary.as_str()), (240.0, "Total: 240 board feet (0.5663 m³)"));
    assert!(!o.report().to_lowercase().contains("waste"));
    for (w, message) in [("0.1", "Write 10 for 10%"), ("101", "over 100"), ("-5", "could not be read"), ("5-10", "could not be read"), ("ten", "could not be read"), ("1 0", "could not be read")] {
        let e = with("2x4x8", "", w).unwrap_err();
        assert!(e.contains(message), "{w}: {e}");
    }
}

#[test]
fn report_text() {
    let o = with("10 pcs 2x4x8", "$4.50", "").unwrap();
    assert_eq!(
        o.report(),
        "Total: 53.33 board feet (0.1259 m³), $240.00 at $4.50 per board foot\n\
         10 boards, 80 linear ft in total\n\n\
         Size             Qty  bf each     bf     Cost\n\
         2 × 4 in × 8 ft   10    5.333  53.33  $240.00\n\n\
         Steps\n\
         - 2 in × 4 in × 8 ft ÷ 12 ≈ 5.333 board feet\n\
         - 5.333 × 10 ≈ 53.33 board feet\n\
         - 53.33 × $4.50 ≈ $240.00\n\n\
         Notes\n\
         - The result uses the sizes as entered. If they are nominal names, as yards use to sell and bill softwood, the planed boards are smaller (2 × 4 in → 1.5 × 3.5 in). With the planed sizes the total is 35 board feet (0.08259 m³)."
    );
    assert!(calc("1 in x 12 in x 1 ft").summary.starts_with("Total: 1 board foot ("));
}

#[test]
fn limits() {
    let many = vec!["2x4x8"; 500].join("\n");
    assert_eq!(calc(&many).board_feet, 2666.67);
    refused(&format!("{many}\n2x4x8"), "500 is the most");
    refused(&"2x4x8 ".repeat(4000), "longer than 20,000");
    for long in ["x".repeat(20_000), "9".repeat(20_000), format!("{}x4x8", "9".repeat(19_000)), format!("2x4x{}8", "é".repeat(300))] {
        assert!(with(&long, "", "").unwrap_err().len() < 800);
        refused(&long, "at most 200 characters");
    }
    refused(&"x".repeat(200), "no size in it");
    refused(&"1x".repeat(100), "more than four values");
    refused(&format!("{}x4x8", "9".repeat(190)), "more than 15 digits");
    refused(&"é\n".repeat(400), "more boards could not be read");
    let o = with("100000 pcs 24 in x 60 in x 100 ft", "10000", "100").unwrap();
    assert_eq!((o.board_feet, o.cost_with_waste), (1.2e9, Some(2.4e13)));
}
