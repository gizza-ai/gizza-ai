use super::*;

fn calc(molarity: &str, mass: &str, volume: &str, molar_mass: &str) -> Result<Solution, String> {
    calculate(&Input { molarity, mass, volume, molar_mass })
}

fn ok(molarity: &str, mass: &str, volume: &str, molar_mass: &str) -> Solution {
    calc(molarity, mass, volume, molar_mass).unwrap_or_else(|e| panic!("{molarity} | {mass} | {volume} | {molar_mass}: {e}"))
}

/// The calculated value in base units.
fn answer(s: &Solution) -> f64 {
    match s.solved_for {
        "molarity" => s.molarity,
        "mass" => s.grams.unwrap(),
        "volume" => s.liters,
        "amount" => s.moles,
        _ => s.molar_mass.unwrap(),
    }
}

/// Printed answers of the OpenStax textbook, Chemistry 2e, section 3.3 Molarity
/// (https://openstax.org/books/chemistry-2e/pages/3-3-molarity).
#[test]
fn openstax_examples() {
    for (example, [c, m, v, mm], printed, digits) in [
        ("3.14", ["", "0.133 mol", "355 mL", ""], 0.375, 3),
        ("3.14 check", ["", "0.01 mol", "200 mL", ""], 0.05, 2),
        ("3.15", ["0.375 M", "", "10 mL", ""], 0.004, 3),
        ("3.16", ["", "25.2 g", "0.500 L", "60.052"], 0.839, 3),
        ("3.16 with a formula", ["", "25.2 g", "0.500 L", "CH3CO2H"], 0.839, 3),
        ("3.16 check", ["", "6.52 g", "75.0 mL", "128.9"], 0.674, 3),
        ("3.17", ["5.30 M", "solve", "0.250 L", "58.44"], 77.4, 1),
        ("3.17 with a formula", ["5.30 M", "solve", "0.250 L", "NaCl"], 77.4, 1),
        ("3.17 check", ["0.200 M", "", "250.0 mL", "110.98"], 5.55, 2),
        ("3.17 check with a formula", ["0.200 M", "", "250.0 mL", "CaCl2"], 5.55, 2),
        ("3.18", ["0.839 M", "75.6 g", "", "60.05"], 1.50, 2),
        ("3.18 check", ["1.50 M", "66.0 g", "?", "KBr"], 0.370, 3),
    ] {
        let found = answer(&ok(c, m, v, mm));
        assert_eq!(format!("{found:.digits$}"), format!("{printed:.digits$}"), "example {example}: {found}");
    }
}

/// Printed on https://www.omnicalculator.com/chemistry/molarity (2026-12-24).
#[test]
fn omni_examples() {
    assert_eq!(ok("", "970 g", "2.1 L", "98").molarity, 4.71331);
    assert_eq!(format!("{:.3}", ok("", "5 g", "1.2 liter", "36.46").molarity), "0.114");
    assert_eq!(format!("{:.1}", ok("", "1000 g", "1 L", "18.02").molarity), "55.5");
    // 10 g/ml at 98 g/mol.
    assert_eq!(ok("", "10 g", "1 ml", "98").molarity, 102.041);
}

/// Molecular weights from PubChem (PUG REST, 2026-12-24), printed with 2 or 3 decimals.
#[test]
fn pubchem_molar_masses() {
    for (formula, printed, digits) in [
        ("CuSO4·5H2O", "249.69", 1),
        ("KH2PO4", "136.086", 2),
        ("Ca(OH)2", "74.09", 2),
        ("C6H12O6", "180.16", 2),
        ("K4[Fe(CN)6]", "368.34", 1),
        ("C4H11NO3", "121.14", 2),
        ("KBr", "119.00", 2),
    ] {
        let mm = ok("1 M", "", "1 L", formula).molar_mass.unwrap();
        // PubChem rounds the atomic weights first, so the last digit can differ by 2.
        let off = (mm - printed.parse::<f64>().unwrap()).abs();
        assert!(off < 2.0 * 0.1_f64.powi(digits), "{formula}: {mm} and {printed}");
    }
}

/// Reference values from a Python 3 script with `decimal` at 40 digits, which shares no
/// code with this tool: random values and units, seed 20261224.
#[test]
fn python_decimal_reference() {
    for (c, m, v, mm, expected) in [
        ("789.93 mM", "", "362.36 dL", "60.28", 1.72545e3),
        ("", "737.66 ng", "1.01 mL", "288.81", 2.52885e-6),
        ("917.29 mM", "401.89 mg", "", "679.41", 6.44865e-4),
        ("305.38 nM", "970.14 ng", "177.58 cm3", "", 1.78896e1),
        ("171.55 mmol/L", "", "820.08 m3", "702.75", 9.88662e7),
        ("", "59.25 mg", "324.31 uL", "232.92", 7.84370e-1),
        ("268.96 mmol/L", "152.78 kg", "", "138.79", 4.09280e3),
        ("998.83 mol/m3", "241.11 g", "691.74 m3", "", 3.48964e-4),
        ("558.03 mmol/L", "", "106.84 cm3", "261.89", 1.56139e1),
        ("", "284.18 mg", "551.67 dL", "497.19", 1.03608e-5),
        ("806.99 uM", "690.87 g", "", "104.74", 8.17364e3),
        ("444.57 mmol/L", "411.23 kg", "347.12 dL", "", 2.66480e4),
        ("898.13 mmol/L", "", "682.3 L", "114.56", 7.02017e4),
        ("", "413.66 mg", "151.68 mL", "112.47", 2.42481e-2),
        ("699.93 uM", "11.45 ng", "", "114.21", 1.43234e-7),
        ("978.5 mmol/mL", "518.97 ug", "950.58 L", "", 5.57947e-10),
        ("629.66 mmol/L", "", "959.9 uL", "787.22", 4.75804e-1),
        ("", "532.09 ng", "421.57 uL", "759.07", 1.66278e-6),
        ("861.48 mol/m3", "610.44 mg", "", "645.69", 1.09742e-3),
        ("941.81 mol/m3", "625.29 kg", "429.13 cm3", "", 1.54714e6),
        ("272.05 uM", "", "880.56 dL", "571.26", 1.36849e1),
        ("", "188.03 g", "291.14 m3", "416.8", 1.54952e-6),
        ("635.65 mol/m3", "618.26 mg", "", "288.91", 3.36659e-3),
        ("820.16 mol/m3", "465.92 mg", "123.14 dL", "", 4.61332e-2),
    ] {
        let found = answer(&ok(c, m, v, mm));
        assert!((found / expected - 1.0).abs() < 1.1e-5, "{c} | {m} | {v} | {mm}: {found}, expected {expected}");
    }
}

/// At least one test per input that a person could mean in two ways: an error that says
/// how to write each, or a note.
#[test]
fn ambiguous_input_is_rejected() {
    let base = ["solve", "1 g", "1 L", "NaCl"];
    for (field, text, message) in [
        // 1500 or 1.5
        (1, "1,500 mg", "could be 1500 or 1.500"),
        (3, "1,500", "could be 1500 or 1.500"),
        // milliliters or liters, millimolar or molar
        (2, "250", "Write 250 mL or 250 L"),
        (2, "10", "Write 10 mL or 10 L"),
        (0, "150", "Write 150 mM or 150 M"),
        // milli or mega
        (2, "5 ML", "If you mean mL"),
        (1, "5 Mg", "If you mean mg"),
        (0, "5 MM", "If you mean mM"),
        (0, "5 UM", "If you mean µM"),
        (0, "5 um", "If you mean µM"),
        (0, "5 nm", "If you mean nM"),
        (0, "5 Mmol/L", "If you mean mmol/L"),
        (3, "5 KDA", "If you mean kDa"),
        // molality or molarity
        (0, "0.5 m", "could be molality"),
        (0, "0.5 mol/kg", "is a molality"),
        (0, "0.5 N", "N is normality"),
        // grams or grains; US or UK
        (1, "5 gr", "grams or grains"),
        (2, "1 gal", "US and the UK"),
        // one number or several
        (2, "1 500 mL", "between digits"),
        (2, "1-2 L", "not one number"),
        (0, "10-3 M", "not one number"),
        (0, "1/2 M", "not one number"),
        // copper or carbon and uranium, and so on
        (3, "CUSO4", "Write Cu if you mean"),
        (3, "COSO4", "Write Co if you mean"),
        (3, "CSOH", "Write Cs if you mean"),
        (3, "SNO2", "Write Sn if you mean"),
        (3, "PBS", "Write Pb if you mean"),
        // zero or the letter O
        (3, "H20", "letter O"),
        (3, "C02", "letter O"),
        (3, "NaN03", "letter O"),
        (3, "C2H50H", "letter O"),
        (3, "CuSO4.5H20", "letter O"),
        // actinium or acetate
        (3, "NaAc", "is actinium"),
        // two molecules or a typing mistake
        (3, "2NaCl", "number before the formula"),
        (3, "CaSO4.0.5H2O", "fraction such as 0.5 H2O"),
        (3, "CuSO4 5H2O", "with a dot"),
    ] {
        let mut input = base;
        input[field] = text;
        if field == 0 {
            input[1] = "";
        }
        let error = calc(input[0], input[1], input[2], input[3]).map(|s| s.report).unwrap_err();
        assert!(error.contains(message), "{text}: {error}");
        assert!(error.starts_with(["molarity", "mass", "volume", "molar_mass"][field]), "{text}: {error}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    let s = ok("0.5", "", "2", "NaCl");
    assert_eq!((s.molarity, s.liters), (0.5, 2.0));
    assert!(s.notes[0].contains("was read as 0.5 M") && s.notes[1].contains("was read as 2 L"));
    let s = ok("", "5", "1 L", "NaCl");
    assert!(s.notes[0].contains("was read as 5 g") && s.grams == Some(5.0));
    for (text, liters, note) in [("12,5 L", 12.5, true), ("0,125 L", 0.125, true), ("1.234,5 L", 1234.5, true), ("1,234.5 L", 1234.5, false), ("1,234,000 L", 1234000.0, false), ("1.500 L", 1.5, false)] {
        let s = ok("1 M", "", text, "");
        assert_eq!((s.liters, s.notes.iter().any(|n| n.starts_with("volume"))), (liters, note), "{text}");
    }
    // Carbon monoxide and cobalt: the result says which atoms were counted.
    assert_eq!(ok("1 M", "", "1 L", "CO").formula.unwrap(), "CO: 1 carbon, 1 oxygen");
    assert_eq!(ok("1 M", "", "1 L", "Co").formula.unwrap(), "Co: 1 cobalt");
    assert!(ok("1 M", "", "1 L", "").notes[0].contains("Without a molar mass"));
}

#[test]
fn spellings() {
    for (text, c) in [
        ("5e-3 M", 5e-3), ("5E-3M", 5e-3), ("5 x 10^-3 M", 5e-3), ("5×10⁻³ mol/L", 5e-3), ("5 x 10-3 M", 5e-3), ("10^-3 M", 1e-3), ("10⁻³ M", 1e-3), ("+2 M", 2.0), (".5 M", 0.5), ("5. M", 5.0),
        ("3 μM", 3e-6), ("3 µM", 3e-6), ("3 uM", 3e-6), ("3 umol/L", 3e-6), ("3 mmol/mL", 3.0), ("3 mol·L⁻¹", 3.0), ("3 mol L-1", 3.0), ("3 mol dm⁻³", 3.0), ("3 mol/dm^3", 3.0), ("3 mol/m³", 3e-3), ("3 nmol/uL", 3e-3), ("3 pmol/µL", 3e-6), ("3 molar", 3.0),
    ] {
        assert_eq!(ok(text, "", "1 L", "").molarity, c, "{text}");
    }
    for (text, atoms) in [("H₂SO₄", "H2SO4: 2 hydrogen, 1 sulfur, 4 oxygen"), ("CuSO4 · 5H2O", "CuSO4 · 5H2O: 1 copper, 1 sulfur, 9 oxygen, 10 hydrogen"), ("CH4", "CH4: 1 carbon, 4 hydrogen"), ("CS2", "CS2: 1 carbon, 2 sulfur")] {
        assert_eq!(ok("1 mM", "", "1 L", text).formula.unwrap(), atoms);
    }
    for text in ["KH2PO4", "CO(NH2)2", "KSCN", "CH3COOH", "KNO3", "HF", "NH4OH", "HNO3", "KI", "CH3(CH2)11OSO3Na", "Na2CO3*10H2O"] {
        ok("1 mM", "", "1 L", text);
    }
    assert_eq!(ok("1 mM", "", "1 L", "58.44 g/mol").molar_mass, Some(58.44));
    assert_eq!(ok("1 mM", "SOLVE", "1 L", "58.44 g mol⁻¹").molar_mass, Some(58.44));
    assert_eq!(ok("1 mM", "", "1 L", "150 kDa").molar_mass, Some(150000.0));
}

#[test]
fn wrong_input_is_explained() {
    for ([c, m, v, mm], message) in [
        (["", "", "", ""], "molarity, mass and volume are"),
        (["1 M", "", "", "NaCl"], "mass and volume are"),
        (["", "5 g", "", "NaCl"], "molarity and volume are"),
        (["", "5 g", "1 L", ""], "molar mass is missing"),
        (["1 M", "5 g", "", "solve"], "molar mass is missing"),
        (["1 M", "5 g", "1 L", "NaCl"], "nothing to calculate"),
        (["1 M", "5 mol", "1 L", ""], "cannot be calculated from an amount"),
        (["0 M", "", "1 L", ""], "molarity is 0"),
        (["0.000", "", "1 L", ""], "molarity is 0"),
        (["-1 M", "", "1 L", ""], "cannot be negative"),
        (["", "−5 g", "1 L", "NaCl"], "mass cannot be negative"),
        (["", "5 mL", "1 L", "NaCl"], "multiply the volume by the density"),
        (["5 g", "", "1 L", "NaCl"], "That is a mass"),
        (["", "5 mM", "1 L", "NaCl"], "That is a molarity"),
        (["5 mg/mL", "", "1 L", "NaCl"], "enter mass 5 mg and volume 1 mL"),
        (["5 % w/v", "", "1 L", "NaCl"], "5 g in 100 mL"),
        (["5 ppm", "", "1 L", "NaCl"], "\"ppm\" is not a unit"),
        (["1e-31 M", "", "1 L", ""], "out of range"),
        (["1e99999999999 M", "", "1 L", ""], "out of range"),
        (["1e-999 M", "", "1 L", ""], "out of range"),
        (["1 M", "", "1 L", "0.05844"], "less than a hydrogen atom"),
        (["1 M", "", "1 L", "nacl"], "capital letters"),
        (["1 M", "", "1 L", "Tris"], "Names and abbreviations"),
        (["1 M", "", "1 L", "Ca(OH2"], "bracket"),
        (["1 M", "", "1 L", "SO4²⁻"], "charge"),
        (["1 M", "", "1 L", "NaCl."], "has a dot"),
        (["1 M", "", "1 L", "(((H999999)99999)99999)99999"], "too many atoms"),
        (["1.2.3 M", "", "1 L", ""], "is not a number"),
        (["1,2,3 M", "", "1 L", ""], "is not a number"),
        (["five", "", "1 L", ""], "is not a number with a unit"),
        (["é😀", "", "1 L", ""], "is not a number with a unit"),
        (["5 é😀", "", "1 L", ""], "is not a unit"),
        (["1 M", "", "1 L", "é😀"], "is not a formula"),
        (["10^ M", "", "1 L", ""], "is not a number"),
        (["1.", "", "1.2 L", "."], "is not a number"),
    ] {
        let error = calc(c, m, v, mm).map(|s| s.report).unwrap_err();
        assert!(error.contains(message), "{c} | {m} | {v} | {mm}: {error}");
    }
    let long = "9".repeat(MAX_CHARS + 1);
    for i in 0..4 {
        let mut input = ["", "1 g", "1 L", "NaCl"];
        input[i] = &long;
        assert!(calc(input[0], input[1], input[2], input[3]).map(|s| s.report).unwrap_err().contains("at most 100 characters"));
    }
    // 100 characters are fine.
    assert_eq!(ok(&format!("0.5{} M", "0".repeat(95)), "", "1 L", "").molarity, 0.5);
}

#[test]
fn doubtful_results_are_noted() {
    assert!(ok("100 M", "", "1 L", "NaCl").notes[0].contains("pure water"));
    assert!(ok("", "60 g", "10 mL", "300").notes[0].contains("6 g of solute per mL"));
    assert!(ok("1 M", "0.5 g", "1 L", "").notes[0].contains("not possible"));
    assert!(ok("5 M", "", "1 L", "NaCl").notes.is_empty());
}

/// No 0.30000000000000004, and units of a convenient size.
#[test]
fn numbers_are_readable() {
    assert_eq!(ok("0.1 M", "", "3 L", "").result, "300 mmol (0.3 mol)");
    assert_eq!(ok("", "0.3 mol", "3 L", "").result, "0.1 M");
    assert_eq!(ok("", "1 mmol", "3 L", "").result, "333.333 µM (0.000333333 M)");
    assert_eq!(ok("1 nM", "", "1 mL", "100").result, "100 pg (1e-10 g)");
    assert_eq!(ok("1 M", "", "10 L", "NaCl").result, "584.398 g");
    assert_eq!(ok("1 M", "", "100 L", "NaCl").result, "5.84398 kg (5843.98 g)");
    // 0.9999999 rounds to 1 before the unit is chosen.
    assert_eq!(ok("0.9999999 M", "", "1 L", "100").result, "100 g");
    assert_eq!(ok("1 M", "", "0.009999999 L", "100").result, "1 g");
    assert_eq!(ok("1e-30 M", "", "1 L", "").result, "1e-18 pmol (1e-30 mol)");
}

#[test]
fn report() {
    assert_eq!(
        ok("0.5 M", "solve", "500 mL", "58.44").report(),
        "Mass: 14.61 g\n\nMolarity: 0.5 M\nVolume of solution: 500 mL\nAmount: 250 mmol\nMolar mass: 58.44 g/mol\nMass concentration: 29.22 g/L (= mg/mL)\n\n\
         Calculation: mass = molarity × volume × molar mass = 0.5 mol/L × 0.5 L × 58.44 g/mol = 14.61 g\n\n\
         To prepare it: Dissolve 14.61 g in less solvent than you need, then fill up to 500 mL of solution."
    );
}
