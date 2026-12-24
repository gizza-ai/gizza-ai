use super::*;

fn calc(v: [&str; 5]) -> Result<Solution, String> {
    calculate(&Input { pressure: v[0], volume: v[1], amount: v[2], temperature: v[3], molar_mass: v[4] })
}

fn ok(v: [&str; 5]) -> Solution {
    calc(v).unwrap_or_else(|e| panic!("{v:?}: {e}"))
}

fn fails(v: [&str; 5], message: &str) {
    match calc(v) {
        Ok(s) => panic!("{v:?} gave {}", s.report()),
        Err(e) => assert!(e.contains(message), "{v:?}: {e}"),
    }
}

/// To the number of significant digits of the printed value.
fn close(found: f64, printed: f64, relative: f64, what: &str) {
    assert!((found / printed - 1.0).abs() <= relative, "{what}: {found}, expected {printed}");
}

/// CODATA 2022 (https://physics.nist.gov/cuu/Constants/): molar volume of an ideal gas
/// and Loschmidt constant, both at 273.15 K.
#[test]
fn codata_molar_volume_and_loschmidt_constant() {
    let at_atm = ok(["101.325 kPa", "", "1 mol", "273.15 K", ""]);
    assert_eq!(at_atm.liters, 22.4140); // 22.413 969 54e-3 m³/mol
    let at_bar = ok(["100 kPa", "", "1 mol", "273.15 K", ""]);
    assert_eq!(at_bar.liters, 22.7110); // 22.710 954 64e-3 m³/mol
    // 2.686 780 111e25 and 2.651 645 804e25 per m³.
    assert_eq!(ok(["1 atm", "1 m3", "", "0 °C", ""]).molecules, "2.68678e25");
    assert_eq!(ok(["1 bar", "1 m3", "", "0 °C", ""]).molecules, "2.65165e25");
}

/// Values of the gas constant in other units: Wikipedia, "Gas constant" (2026-12-24),
/// after CODATA 2018. n = 1 and T = 1, so P × V is R.
#[test]
fn gas_constant_in_other_units() {
    for (pressure_unit, volume_unit, amount, temperature, r) in [
        ("atm", "L", "1 mol", "1 K", 0.082057366080960),
        ("bar", "L", "1 mol", "1 K", 0.0831446261815324),
        ("Torr", "L", "1 mol", "1 K", 62.363598221529),
        ("psi", "ft3", "1 lbmol", "1 °R", 10.731577089016),
        ("atm", "ft3", "1 lbmol", "1 °R", 0.7302405072952731),
        ("Pa", "m3", "1 mol", "1 K", 8.31446261815324),
    ] {
        let s = ok([&format!("{r} {pressure_unit}"), "solve", amount, temperature, ""]);
        let one = ok([&format!("{r} {pressure_unit}"), &format!("1 {volume_unit}"), "solve", temperature, ""]);
        close(one.moles, if amount == "1 mol" { 1.0 } else { 453.59237 }, 2e-5, pressure_unit);
        close(s.liters, one.liters, 2e-5, pressure_unit);
    }
}

/// Printed answers of OpenStax Chemistry 2e, sections 9.2 and 9.3
/// (https://openstax.org/books/chemistry-2e/pages/9-2-relating-pressure-volume-amount-and-temperature-the-ideal-gas-law).
#[test]
fn openstax_examples() {
    // Example 9.9: 655 g of CH4 at 25 °C and 745 torr: 1.02 × 10³ L.
    close(ok(["745 torr", "", "655 g", "25 °C", "CH4"]).liters, 1.02e3, 0.005, "9.9");
    // Its exercise: 2520 mol of hydrogen at 27 °C in 180 L: 350 bar.
    close(ok(["", "180 L", "2520 mol", "27 °C", ""]).kilopascals / 100.0, 350.0, 0.005, "9.9 check");
    // Example 9.11: N2 at STP (1 atm in the book): 1.25 g/L. Exercise: H2, 0.0847 g/L.
    close(ok(["1 atm", "1 L", "", "0 °C", "28.01"]).density.unwrap(), 1.25, 0.004, "9.11");
    close(ok(["760 torr", "1 L", "", "17.0 °C", "H2"]).density.unwrap(), 0.0847, 0.002, "9.11 check");
    // Example 9.12: 1.56 g in 1.00 L at 0.984 atm and 50 °C: 42.0 g/mol.
    let s = ok(["0.984 atm", "1.00 L", "1.56 g", "50 °C", ""]);
    assert_eq!(s.solved_for, "molar_mass");
    close(s.molar_mass.unwrap(), 42.0, 0.002, "9.12");
    // Example 9.13: 120 g/mol. Exercise: P4, 124 g/mol.
    close(ok(["742.1 mm Hg", "129 cm³", "0.494 g", "99.6 °C", "solve"]).molar_mass.unwrap(), 120.0, 0.005, "9.13");
    close(ok(["31.89 kPa", "56.0 mL", "3.243 ×10⁻² g", "550 °C", ""]).molar_mass.unwrap(), 124.0, 0.005, "9.13 check");
    // Example 9.14: 2.50 × 10⁻³ mol of H2 in 10.0 L at 35 °C: 6.32 × 10⁻³ atm.
    close(ok(["", "10.0 L", "2.50 x 10^-3 mol", "35 °C", ""]).kilopascals / 101.325, 6.32e-3, 0.001, "9.14");
    // Example 9.19: 0.191 mol at 27 °C and 723 torr: 4.94 L.
    close(ok(["723 torr", "", "0.191 mol", "27 °C", ""]).liters, 4.94, 0.002, "9.19");
}

/// Printed on omnicalculator.com and calctool.org (2026-12-24).
#[test]
fn published_calculator_examples() {
    // 40 mol at 1013 hPa and 250 K: 0.82 m³.
    close(ok(["1013 hPa", "", "40 mol", "250 K", ""]).liters / 1000.0, 0.82, 0.003, "omni");
    // 0.1 mol at 50 °C in 1 m³: 268.7 Pa, 0.00265 atm.
    let s = ok(["", "1 m³", "0.1 mol", "50 °C", ""]);
    close(s.kilopascals * 1000.0, 268.7, 0.0002, "omni");
    assert!(s.other_units[0].starts_with("0.00265"), "{:?}", s.other_units);
    // 140.5 kg of air in 120 m³ at 25 °C: 100.2063 kPa, with a slightly different molar mass.
    close(ok(["", "120 m3", "140.5 kg", "25 °C", "air"]).kilopascals, 100.2063, 0.001, "calctool");
}

/// Conversion factors of NIST SP 811, appendix B.8, with 7 digits.
#[test]
fn nist_unit_factors() {
    for (unit, pascals) in [
        ("atm", 101325.0), ("bar", 1e5), ("mbar", 100.0), ("Torr", 133.3224), ("mmHg", 133.3224), ("inHg", 3386.389), ("cmHg", 1333.224),
        ("psi", 6894.757), ("ksi", 6894757.0), ("lbf/ft²", 47.88026), ("cmH2O", 98.0665), ("inH₂O", 249.0889), ("kgf/cm^2", 98066.5),
        ("Pa", 1.0), ("hPa", 100.0), ("kPa", 1e3), ("MPa", 1e6), ("GPa", 1e9), ("N/m2", 1.0), ("dyn/cm2", 0.1), ("µbar", 0.1), ("ubar", 0.1),
    ] {
        close(ok([&format!("1 {unit}"), "1 L", "", "300 K", ""]).kilopascals * 1000.0, pascals, 5e-6, unit);
    }
    for (unit, cubic_meters) in [
        ("ft3", 0.02831685), ("cu ft", 0.02831685), ("in³", 1.638706e-5), ("yd3", 0.7645549), ("US gal", 3.785412e-3), ("UK gal", 4.54609e-3),
        ("L", 1e-3), ("l", 1e-3), ("mL", 1e-6), ("ml", 1e-6), ("µL", 1e-9), ("uL", 1e-9), ("m3", 1.0), ("m^3", 1.0), ("dm3", 1e-3), ("cm3", 1e-6), ("cc", 1e-6), ("cubic feet", 0.02831685),
    ] {
        close(ok(["1 kPa", &format!("1 {unit}"), "", "300 K", ""]).liters / 1000.0, cubic_meters, 5e-6, unit);
    }
    for (amount, grams) in [("1 lb", 453.59237), ("1 kg", 1000.0), ("1 mg", 1e-3), ("1 ug", 1e-6), ("1 t", 1e6)] {
        close(ok(["1 kPa", "", amount, "300 K", "CO2"]).grams.unwrap(), grams, 5e-6, amount);
    }
}

/// Random cases calculated with Python 3 `decimal` (40 digits) and the exact unit
/// definitions, rounded to 6 significant digits.
#[test]
fn python_decimal_cases() {
    for ([p, v, n, t], expected) in [
        (["", "770.89 ft3", "30.494 kmol", "221.5 K"], 2572.68),
        (["185.38 bar", "", "45.294 mmol", "169.9 °C"], 0.00900046),
        (["394.1 bar", "593.7 ft3", "", "-35.1 °F"], 337837.0),
        (["345.75 bar", "105.11 mL", "5.441 mol", ""], 80.3329),
        (["", "568.77 mL", "35.566 mmol", "475.9 °R"], 137.46),
        (["553.82 psia", "", "25.148 kmol", "419.1 K"], 22949.2),
        (["846.68 psia", "468.29 L", "", "493.3 °R"], 1199.72),
        (["888.48 atm", "769.12 L", "31.285 lbmol", ""], 586.843),
        (["", "432.19 US gal", "26.425 kmol", "55.5 °C"], 44136.2),
        (["104.88 mmHg", "", "32.335 lbmol", "198.4 °C"], 4112490.0),
        (["139.67 mmHg", "186.91 ft3", "", "299.9 K"], 39.5251),
        (["895.59 mmHg", "704.04 mL", "20.141 lbmol", ""], 0.0011067),
        (["", "265.93 L", "44.683 kmol", "196.7 °F"], 509431.0),
        (["90.34 bar", "", "14.062 mmol", "124.7 °C"], 0.00514897),
        (["575.82 Pa", "512.85 ft3", "", "611.2 K"], 1.64552),
        (["226.08 psia", "809.17 mL", "5.09 mmol", ""], 29803.6),
        (["", "644.94 mL", "48.871 kmol", "476.6 °R"], 166820000.0),
        (["143.08 Pa", "", "11.165 kmol", "297.0 K"], 192695000.0),
        (["631.35 psia", "259.68 L", "", "827.7 K"], 164.256),
        (["257.1 mmHg", "480.02 L", "3.997 lbmol", ""], 1.09152),
        (["", "585.82 mL", "20.542 mol", "758.9 °R"], 122921.0),
        (["732.64 MPa", "", "30.495 mmol", "-31.0 °F"], 8.24181e-05),
        (["120.68 atm", "450.51 L", "", "224.0 K"], 2957.84),
        (["683.48 MPa", "101.96 L", "39.793 mol", ""], 210627.0),
    ] {
        let s = ok([p, v, n, t, ""]);
        let found = match s.solved_for {
            "pressure" => s.kilopascals,
            "volume" => s.liters,
            "amount" => s.moles,
            _ => s.kelvin,
        };
        assert_eq!(found, expected, "{p} | {v} | {n} | {t}");
    }
}

/// Fixed points: SP 811 and the definition of the scales.
#[test]
fn temperatures() {
    for (typed, kelvin) in [
        ("0 °C", 273.15), ("25C", 298.15), ("25 ºC", 298.15), ("25 ℃", 298.15), ("-40 °F", 233.15), ("−40 °C", 233.15), ("32 F", 273.15), ("212 °F", 373.15),
        ("98.6 degrees Fahrenheit", 310.15), ("491.67 °R", 273.15), ("300 k", 300.0), ("300 °K", 300.0), ("4.2 K", 4.2), ("50 mK", 0.05), ("37 deg C", 310.15),
    ] {
        let s = ok(["1 kPa", "1 L", "", typed, ""]);
        assert_eq!(s.kelvin, kelvin, "{typed}");
    }
    // The answer in other scales has no noise: 0 °C, not 5.7e-14 °C.
    let s = ok(["101.325 kPa", "22.413969545014137 L", "1 mol", "", ""]);
    assert_eq!((s.result.as_str(), s.other_units.join(" ")), ("273.15 K", "0 °C 32 °F".into()));
    for (t, message) in [
        ("-300 °C", "below absolute zero"), ("-5 K", "write -5 °C"), ("0 K", "absolute zero"), ("-273.15 °C", "absolute zero"), ("-459.67 F", "absolute zero"), ("25 kPa", "That is a pressure"),
    ] {
        fails(["1 atm", "1 L", "", t, ""], message);
    }
}

/// Input that a person could mean in two ways, and that is refused.
#[test]
fn ambiguous_input_is_rejected() {
    let p = |p: &str, message: &str| fails([p, "1 L", "", "300 K", ""], message);
    p("1", "Write for example 1 atm, 1 kPa, 1 bar or 1 Pa");
    p("101,325 Pa", "could be 101325 or 101.325");
    p("5 mpa", "Write 5 MPa or 5 mPa");
    p("5 MPA", "Write 5 MPa or 5 mPa");
    p("900 MBAR", "Write 900 mbar");
    p("900 Mbar", "megabar");
    p("1 at", "Write 1 atm");
    p("STP", "more than one definition");
    p("1 013 hPa", "without spaces");
    p("1-2 atm", "ranges");
    p("1/2 atm", "fractions");
    p("10-3 atm", "ranges");
    let v = |v: &str, message: &str| fails(["1 atm", v, "", "300 K", ""], message);
    v("500", "Write for example 500 L, 500 mL or 500 m3");
    v("1,500 mL", "could be 1500 or 1.500");
    v("5 ML", "Write 5 mL");
    v("5 gal", "Write 5 US gal or 5 UK gal");
    v("5 scf", "standard conditions");
    v("5 Nm3", "standard conditions");
    v("5 NL", "standard conditions");
    let t = |t: &str, message: &str| fails(["1 atm", "1 L", "", t, ""], message);
    t("25", "Write for example 25 °C, 25 K or 25 °F");
    t("298.15", "298.15 K");
    t("25°", "has no unit");
    t("stp", "0 °C and 1 bar");
    let n = |n: &str, mm: &str, message: &str| fails(["1 atm", "", n, "300 K", mm], message);
    n("5", "O2", "Write 5 mol or 5 g");
    n("5 Mg", "O2", "Write 5 mg for milligrams or 5 t");
    n("5 MMOL", "", "Write 5 mmol");
    n("5e23 atoms", "", "molecule can have several atoms");
    n("5 M", "", "concentration");
    n("2 mol O2", "", "enter only 2 mol here, and the gas in molar_mass: O2");
    n("5 g of air", "", "the gas in molar_mass: air");
    for (mm, message) in [("O", "Write O2"), ("N", "Write N2"), ("Cl", "Write Cl2"), ("Co", "Write CO for"), ("2O2", "number before the formula"), ("C02", "starts with 0"), ("N20", "Write N2O"), ("co2", "Write CO2"), ("HE", "Write He"), ("co", "Write CO "), ("natural gas", "average molar mass"), ("1,008", "could be 1008 or 1.008")] {
        n("5 g", mm, message);
    }
}

/// Input that is read the usual way, with a note that says so.
#[test]
fn chosen_reading_is_noted() {
    let note = |v: [&str; 5], text: &str| {
        let s = ok(v);
        assert!(s.notes.iter().any(|n| n.contains(text)), "{v:?}: {:?}", s.notes);
        s
    };
    assert_eq!(note(["1 atm", "", "2", "300 K", ""], "read as 2 mol").moles, 2.0);
    assert_eq!(note(["12,5 kPa", "1 L", "", "300 K", ""], "12,5 was read as 12.5").kilopascals, 12.5);
    assert_eq!(note(["1.013,25 hPa", "1 L", "", "300 K", ""], "read as 1013.25").kilopascals, 101.325);
    note(["32 psi", "1 L", "", "300 K", ""], "write 32 psig");
    note(["5 mPa", "1 L", "", "300 K", ""], "millipascal");
    // 32 + 14.69595 = 46.69595 psi = 321.957 kPa.
    for unit in ["psig", "psi gauge", "psi (g)", "PSIG"] {
        assert_eq!(note([&format!("32 {unit}"), "1 L", "", "300 K", ""], "gauge pressure").kilopascals, 321.957);
    }
    // A vacuum gauge.
    assert_eq!(note(["-0.5 barg", "1 L", "", "300 K", ""], "51.325 kPa absolute").kilopascals, 51.325);
    assert_eq!(note(["0 psig", "1 L", "", "300 K", ""], "gauge").kilopascals, 101.325);
    fails(["-15 psig", "1 L", "", "300 K", ""], "perfect vacuum");
    fails(["-5 psi", "1 L", "", "300 K", ""], "psig or barg");
    // Clear, so no note.
    for p in ["14.7 psia", "1 bara", "1 bar abs", "1,013.25 hPa", "101.325 kpa", "1 ATM", "760 MMHG", "1 Bar", "1.500 atm", "1e-3 atm", "10^-3 atm", "5 x 10-3 atm"] {
        let s = ok([p, "1 L", "", "300 K", ""]);
        assert!(s.notes.is_empty(), "{p}: {:?}", s.notes);
    }
    assert_eq!(ok(["5 x 10-3 bar", "1 L", "", "300 K", ""]).kilopascals, 0.5);
}

/// Atomic weights are those of the molecular weight tool; the values here are from PubChem.
#[test]
fn gases_by_formula_and_name() {
    for (gas, printed) in [("CO2", 44.009), ("carbon dioxide", 44.009), ("SF6", 146.06), ("O₂", 31.999), ("Oxygen", 31.999), ("helium", 4.0026), ("NH3", 17.031), ("propane", 44.10), ("C3H8", 44.10), ("0.04401 kg/mol", 44.01), ("28.97 kg/kmol", 28.97)] {
        close(ok(["1 atm", "1 L", "", "0 °C", gas]).molar_mass.unwrap(), printed, 2e-4, gas);
    }
    for (_, formula) in [("", "H2O"), ("", "NO"), ("", "CO"), ("", "Hg"), ("", "UF6")] {
        ok(["1 atm", "1 L", "", "0 °C", formula]);
    }
    fails(["1 atm", "1 L", "", "0 °C", "freon"], "common gases such as oxygen or air");
    fails(["1 atm", "1 L", "", "0 °C", "0.5"], "less than a hydrogen atom");
}

#[test]
fn missing_and_surplus_values() {
    fails(["1 atm", "1 L", "", "", ""], "amount and temperature are empty");
    fails(["", "", "", "", ""], "pressure, volume, amount and temperature are empty");
    fails(["1 atm", "1 L", "1 mol", "300 K", ""], "nothing to calculate");
    fails(["1 atm", "1 L", "1 g", "300 K", "O2"], "nothing to calculate");
    fails(["1 atm", "1 L", "1 mol", "300 K", "solve"], "only be calculated from a mass");
    fails(["1 atm", "", "5 g", "300 K", ""], "molar mass is missing");
    fails(["1 atm", "", "5 g", "300 K", "solve"], "volume and molar_mass");
    fails(["1 atm", "1 L", "solve", "300 K", "solve"], "amount and molar_mass");
    assert_eq!(ok(["1 atm", "?", "1 mol", "300 K", ""]).solved_for, "volume");
    assert_eq!(ok(["1 atm", " Solve ", "1 mol", "300 K", ""]).solved_for, "volume");
}

#[test]
fn doubtful_results_are_noted() {
    let notes = |v| ok(v).notes.join(" ");
    assert!(notes(["1 atm", "", "1 mol", "0 °C", ""]).is_empty());
    assert!(notes(["200 bar", "", "1 mol", "300 K", ""]).contains("1% or much more"));
    assert!(notes(["", "1 mL", "1 mol", "300 K", ""]).contains("as closely as in a liquid"));
    assert!(notes(["1 atm", "22.4 L", "1 g", "0 °C", ""]).contains("lightest gas"));
}

#[test]
fn bad_input() {
    for bad in ["é", "🎈 atm", "½ atm", "1 🎈", "one atm", "٣ atm", "NaN", "inf atm", "1 atm atm", ".", ",", "1..2 atm", "1,2,3 atm", "--1 atm", "1e16 kPa", "1e-25 kPa", "1e999 atm", "1e-999 atm", "0 atm", "-1 atm", "1e atm", "1 L", "5 g", "1 µ", "1 ßg", "2² atm"] {
        let e = calc([bad, "1 L", "", "300 K", ""]).err().unwrap_or_else(|| panic!("{bad} was accepted"));
        assert!(e.starts_with("pressure"), "{bad}: {e}");
    }
    for bad in ["é", "0 L", "-1 L", "1 mol", "1 cup", "1 L 2", "0.0 mL"] {
        assert!(calc(["1 atm", bad, "", "300 K", ""]).unwrap_err().starts_with("volume"), "{bad}");
    }
    for bad in ["é", "0 mol", "-1 mol", "1 L", "1 é g", "1 oz"] {
        assert!(calc(["1 atm", "1 L", bad, "", "O2"]).unwrap_err().starts_with("amount"), "{bad}");
    }
    for bad in ["é", "Ünobtainium", "-1", "0", "O2+", "(CH4", "1 kPa"] {
        assert!(calc(["1 atm", "1 L", "", "300 K", bad]).unwrap_err().starts_with("molar_mass"), "{bad}");
    }
    let long = "é".repeat(MAX_CHARS + 1);
    for i in 0..5 {
        let mut v = ["1 atm", "1 L", "1 mol", "300 K", "O2"];
        v[i] = &long;
        fails(v, "at most 100 characters");
    }
    let padded = format!("1{}atm", " ".repeat(MAX_CHARS - 4));
    assert_eq!(ok([&padded, "1 L", "", "300 K", ""]).kilopascals, 101.325);
}

#[test]
fn extremes_stay_finite_and_readable() {
    for p in ["1e-24 kPa", "1e15 kPa"] {
        for v in ["1e-24 L", "1e15 L"] {
            for t in ["1e-24 K", "1e15 K"] {
                for x in [ok([p, v, "", t, "H2"]), ok(["", v, "1e15 mol", t, ""]), ok([p, "", "1e-24 mol", t, ""]), ok([p, v, "1e15 mol", "", ""])] {
                    assert!([x.kilopascals, x.liters, x.moles, x.kelvin].iter().all(|n| n.is_finite() && *n > 0.0));
                    assert!(x.report().lines().all(|l| l.starts_with("- ") || l.chars().count() < 160), "{}", x.report());
                }
            }
        }
    }
}

/// Avogadro constant 6.02214076e23 (exact in the SI): 602214 molecules are 1e-18 mol.
#[test]
fn molecules_as_input() {
    let s = ok(["1e-10 Pa", "", "602214 molecules", "300 K", ""]);
    assert_eq!((s.moles, s.molecules.as_str()), (1e-18, "602214"));
}

#[test]
fn report() {
    let s = ok(["", "10 L", "5 g", "25 °C", "O2"]);
    // 5 / 31.998 × 8.314462618 × 298.15 / 10 = 38.736125 kPa (Python 3)
    assert_eq!(
        s.report(),
        "Pressure (absolute): 38.7361 kPa
= 0.382296 atm
= 0.387361 bar
= 290.545 mmHg
= 5.6182 psi
= 38736.1 Pa

Volume: 10 L
Amount: 0.15626 mol
Temperature: 25 °C = 298.15 K
Molar mass: 31.998 g/mol (O2: 2 oxygen)
Mass: 5 g
Density: 0.5 g/L (= kg/m³)
Molar volume: 63.996 L/mol
Molecules: 9.41018e22

Calculation:
n = m ÷ M = 5 g ÷ 31.998 g/mol = 0.15626 mol
P = n × R × T ÷ V = 0.15626 mol × 8.314462618 × 298.15 K ÷ 10 L = 38.7361 kPa
R = 8.314462618 L·kPa/(mol·K)"
    );
}
