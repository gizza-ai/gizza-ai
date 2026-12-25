use super::*;

fn calc(v: [&str; 4]) -> Result<Dilution, String> {
    let [stock_concentration, stock_volume, final_concentration, final_volume] = v;
    calculate(&Input { stock_concentration, stock_volume, final_concentration, final_volume })
}

fn ok(v: [&str; 4]) -> Dilution {
    calc(v).unwrap_or_else(|e| panic!("{v:?}: {e}"))
}

fn err(v: [&str; 4]) -> String {
    calc(v).map(|d| d.report).expect_err(&format!("{v:?}"))
}

/// Printed answers of the OpenStax textbook, Chemistry 2e, section 3.3, "Dilution of
/// Solutions" (https://openstax.org/books/chemistry-2e/pages/3-3-molarity, 2026-12-25).
#[test]
fn openstax_examples() {
    for (example, input, printed, digits) in [
        ("3.19", ["5.00 M", "0.850 L", "", "1.80 L"], 2.36, 2),
        ("3.19 check", ["2.04 M", "25.0 mL", "solve", "500.0 mL"], 0.102, 3),
        ("3.20", ["0.45 M", "11 mL", "0.12 M", ""], 0.041, 3),
        ("3.20 check", ["1.88 M", "0.250 L", "0.125 M", "?"], 3.76, 2),
        ("3.21", ["1.59 M", "", "0.100 M", "5.00 L"], 0.314, 3),
        ("3.21 check", ["3.00 M", "50.00 mL", "0.575 M", ""], 0.261, 3),
    ] {
        let d = ok(input);
        let found = match d.solved_for {
            "stock_volume" => d.liters.unwrap()[0],
            "final_volume" => d.liters.unwrap()[2],
            _ => {
                let (value, unit) = d.result.split_once(' ').unwrap();
                assert_eq!(unit, "M", "example {example}");
                value.parse().unwrap()
            }
        };
        assert_eq!(format!("{found:.digits$}"), format!("{printed:.digits$}"), "example {example}: {found}");
    }
}

/// York Region Public Health, "Preparing household bleach as a disinfectant" (PDF 23-5145):
/// printed volumes of bleach and water for each dilution of 5.25% bleach. The printed ppm
/// are rounded: 5000, 1000 and 100.
#[test]
fn york_region_bleach_table() {
    for (ratio, bleach, water, ppm) in [("1:10", "50 mL", "450 mL", 5000.0), ("1:50", "10 mL", "490 mL", 1000.0), ("1:500", "1 mL", "499 mL", 100.0)] {
        let d = ok(["5.25%", "", ratio, "500 mL"]);
        assert_eq!((d.stock_volume.as_deref(), d.solvent_to_add.as_deref()), (Some(bleach), Some(water)), "{ratio}");
        // The same with the printed ppm, within 6%.
        let from_ppm = ok(["5.25%", "", &format!("{ppm} ppm"), "500 mL"]);
        assert!((from_ppm.dilution_factor / d.dilution_factor - 1.0).abs() < 0.06, "{ratio}: {}", from_ppm.dilution_factor);
    }
    // 52,500 ppm to 1000 ppm.
    assert_eq!(ok(["5.25%", "", "1000 ppm", "500 mL"]).dilution_factor, 52.5);
}

/// Printed on https://www.omnicalculator.com/chemistry/dilution-factor (2026-12-25).
#[test]
fn omni_examples() {
    let d = ok(["", "10 cm3", "", "100 cm3"]);
    assert_eq!((d.dilution_factor, d.solvent_to_add.as_deref()), (10.0, Some("90 mL")));
    assert_eq!(ok(["", "100 ml", "1:10", ""]).solvent_to_add.unwrap(), "900 mL");
    assert_eq!(ok(["", "", "1:20", "20 mL"]).parts, "1 part of stock + 19 parts of solvent");
}

/// Reference values from a Python 3 script with `decimal` at 40 digits, which shares no
/// code with this tool: random values and units, seed 20261225. Stock, solvent and total
/// in L, and the dilution factor.
#[test]
fn python_decimal_reference() {
    for (input, liters, factor) in [
        (["5939.0 mmol/L", "", "757.09 mol/m3", "64.691 cm3"], [8.246660e-03, 5.644430e-02, 6.469100e-02], 7.844510e+00),
        (["3884.8 g/L", "", "5.06 g/L", "932.98 cm3"], [1.215220e-03, 9.317650e-01, 9.329800e-01], 7.677470e+02),
        (["453.12 mM", "8.364 cm3", "391.14 mM", ""], [8.364000e-03, 1.325360e-03, 9.689360e-03], 1.158460e+00),
        (["91.944 g/L", "34.036 L", "75.769 ng/uL", ""], [3.403600e+01, 4.126790e+04, 4.130190e+04], 1.213480e+03),
        (["9107.1 M", "", "39.139 mol/L", "30.972 dL"], [1.331060e-02, 3.083890e+00, 3.097200e+00], 2.326860e+02),
        (["15.750 ug/mL", "", "7.601 ug/mL", "431.50 dL"], [2.082430e+01, 2.232570e+01, 4.315000e+01], 2.072100e+00),
        (["7891.5 M", "817.67 dL", "69.739 mM", ""], [8.176700e+01, 9.252480e+06, 9.252560e+06], 1.131580e+05),
        (["233.49 ug/mL", "2598.4 L", "183.26 ppm", ""], [2.598400e+03, 7.121990e+02, 3.310600e+03], 1.274090e+00),
        (["1260.9 mmol/L", "", "14.72 mmol/L", "885.35 L"], [1.033580e+01, 8.750140e+02, 8.853500e+02], 8.565900e+01),
        (["8101.9 ppm", "", "781.53 ng/uL", "174.41 mL"], [1.682400e-02, 1.575860e-01, 1.744100e-01], 1.036670e+01),
        (["63.590 M", "722.74 cm3", "790.71 mmol/L", ""], [7.227400e-01, 5.740100e+01, 5.812380e+01], 8.042140e+01),
        (["82.091 % (w/v)", "30.296 dL", "557.30 mg/mL", ""], [3.029600e+00, 1.433040e+00, 4.462640e+00], 1.473010e+00),
        (["969.37 mol/L", "", "350.14 mol/L", "981.26 cm3"], [3.544350e-01, 6.268250e-01, 9.812600e-01], 2.768520e+00),
        (["6064.0 ng/uL", "", "94.302 ng/uL", "6106.5 dL"], [9.496290e+00, 6.011540e+02, 6.106500e+02], 6.430400e+01),
        (["30.078 mM", "347.14 dL", "16.283 mmol/L", ""], [3.471400e+01, 2.940980e+01, 6.412380e+01], 1.847200e+00),
        (["4399.0 ng/uL", "18.921 cm3", "806.35 ug/mL", ""], [1.892100e-02, 8.430150e-02, 1.032230e-01], 5.455450e+00),
        (["807.68 mol/m3", "", "9841.3 nM", "9763.1 dL"], [1.189600e-02, 9.762980e+02, 9.763100e+02], 8.207050e+04),
        (["474.8 g/L", "", "80.500 ug/mL", "5486.1 mL"], [9.301410e-04, 5.485170e+00, 5.486100e+00], 5.898140e+03),
        (["29.344 mol/m3", "818.37 cm3", "670.83 nM", ""], [8.183700e-01, 3.579700e+04, 3.579780e+04], 4.374280e+04),
        (["8014.3 g/L", "198.22 L", "600.98 g/L", ""], [1.982200e+02, 2.445120e+03, 2.643340e+03], 1.333540e+01),
        (["309.44 M", "", "9095.8 mM", "844.11 L"], [2.481210e+01, 8.192980e+02, 8.441100e+02], 3.402010e+01),
        (["1904.4 ug/mL", "", "400.6 ng/uL", "3.930 L"], [8.266950e-01, 3.103300e+00, 3.930000e+00], 4.753870e+00),
        (["196.89 M", "273.27 dL", "66.525 mM", ""], [2.732700e+01, 8.085070e+04, 8.087810e+04], 2.959640e+03),
        (["299.23 mg/mL", "554.79 mL", "77.244 ppm", ""], [5.547900e-01, 2.148610e+03, 2.149160e+03], 3.873830e+03),
    ] {
        let d = ok(input);
        assert_eq!((d.liters.unwrap(), d.dilution_factor), (liters, factor), "{input:?}");
    }
}

/// By hand: 12 M ÷ 250 = 48 mM, and 48 mM × 250 = 12 M. The other units are converted by
/// their definitions.
#[test]
fn concentrations_get_a_suitable_unit() {
    for (input, expected) in [
        (["12 M", "2 mL", "", "500 mL"], "48 mM"),
        (["", "2 mL", "48 mM", "500 mL"], "12 M"),
        (["5 mg/ml", "1 uL", "", "1 mL"], "5 µg/mL"),
        (["", "10 uL", "2 ug/mL", "1 mL"], "200 µg/mL"),
        (["", "1 uL", "20 µg/mL", "1 mL"], "20 mg/mL"),
        (["10%", "10 mL", "", "100 mL"], "1%"),
        (["50x", "", "1:50", ""], "1x"),
        (["2 N", "10 mL", "", "80 mL"], "0.25 N"),
        (["1e6 cells/mL", "1 mL", "", "4 mL"], "250000 cells/mL"),
        (["5 units per uL", "1 uL", "", "50 uL"], "0.1 units/µL"),
        (["1 mol L-1", "", "1/4", ""], "0.25 M"),
        (["10 g·L⁻¹", "1 mL", "", "2 mL"], "5 g/L"),
        (["10", "5 mL", "", "20 mL"], "2.5"),
    ] {
        assert_eq!(ok(input).result, expected, "{input:?}");
    }
}

/// The question in the backlog: how much water to dilute 50 mL of 5 M HCl to 1 M?
#[test]
fn full_report() {
    let d = ok(["5 M", "50 mL", "1 M", "solve"]);
    assert_eq!(
        d.report(),
        "Final volume: 250 mL\n\nStock volume: 50 mL\nSolvent to add: 200 mL\nStock concentration: 5 M\nFinal concentration: 1 M\n\
         Dilution factor: 5 (1 part of stock + 4 parts of solvent)\n\n\
         Calculation: final volume = stock volume × stock concentration ÷ final concentration = 50 mL × 5 M ÷ 1 M = 250 mL\n\n\
         To prepare it: Take 50 mL of the stock and fill up to a final volume of 250 mL with solvent. That is about 200 mL of solvent."
    );
}

/// Every reading of a ratio, with the volume of stock in 110 mL.
#[test]
fn ratios() {
    for (text, factor, noted) in [
        ("1:10", 10.0, true),
        ("1 : 10 dilution", 10.0, true),
        ("1/10", 10.0, true),
        ("1 in 10", 10.0, true),
        ("1 to 10", 10.0, true),
        ("1+10", 11.0, false),
        ("1 + 9", 10.0, false),
        ("3+7", 3.33333, false),
        ("2:5", 2.5, true),
        ("10-fold", 10.0, false),
        ("10 fold dilution", 10.0, false),
        ("1:1,000", 1000.0, true),
        ("1:2,5", 2.5, true),
        ("1:1e6", 1e6, true),
        ("1/1", 1.0, false),
    ] {
        let d = ok(["", "", text, "110 mL"]);
        assert_eq!(d.dilution_factor, factor, "{text}");
        assert_eq!(d.notes.iter().any(|n| n.contains("in total")), noted, "{text}: {:?}", d.notes);
    }
    assert_eq!(ok(["", "", "1:10", "110 mL"]).stock_volume.unwrap(), "11 mL");
    assert_eq!(ok(["", "", "1+10", "110 mL"]).stock_volume.unwrap(), "10 mL");
    let note = &ok(["", "", "1:10", "110 mL"]).notes[0];
    assert_eq!(note, "1:10 was read as 1 part of stock in 10 parts in total (1 + 9), as usual in laboratories. Product labels often mean 1 part of stock plus 10 parts of solvent: for that write 1+10.");
}

/// Text that a person could mean in two ways and that has no usual reading.
#[test]
fn ambiguous_input_is_rejected() {
    for (input, message) in [
        (["5 M", "", "1 M", "1,500 mL"], "could be 1500 or 1.500"),
        (["5 M", "", "1:1", "100 mL"], "For equal parts write 1+1"),
        (["5 M", "", "10:1", "100 mL"], "such as 1:10"),
        (["5 M", "10 mL", "1 M", "+40 mL"], "stock plus solvent"),
        (["5 M", "10 mL", "", "+40 mL"], "stock plus solvent"),
        (["5 m", "", "1 M", "100 mL"], "molality"),
        (["5 MM", "", "1 mM", "100 mL"], "If you mean mM, write mM"),
        (["5 M", "", "1 M", "100 ML"], "If you mean mL, write mL"),
        (["5 M", "", "0.1", "100 mL"], "Write the unit, such as 0.1 M. For a part of the stock write a dilution, such as 1/10"),
        (["5", "", "0.1 M", "100 mL"], "Write the unit, such as 5 M."),
        (["5 M", "10", "", "100 mL"], "Write the unit, such as 10 mL"),
        (["37% w/w", "", "1%", "100 mL"], "density"),
        (["35 ppt", "", "1 g/L", "100 mL"], "35 g/L for the first or 35 ng/L"),
        (["100 IU/mL", "", "1 IU/mL", "1 mL"], "not for doses"),
        (["5 M", "", "1 M", "1 gallon"], "different sizes"),
        (["5 M", "", "1 M", "1 500 mL"], "without spaces"),
        (["5 M", "", "50%", "1 L"], "write a dilution such as 1/2"),
        (["5 M", "", "10x", "1 L"], "For a dilution by a factor of 10 write 1/10"),
        (["5M HCl", "50 mL", "1 M", ""], "Leave out the name of the substance and write 5 M."),
        (["5 M", "", "10-3 M", "1 L"], "is not one number"),
    ] {
        let e = err(input);
        assert!(e.contains(message), "{input:?}: {e}");
    }
}

/// Text with a usual reading: the notes say which was used.
#[test]
fn chosen_reading_is_noted() {
    for (input, result, message) in [
        (["5 M", "", "1 M", "12,5 mL"], "2.5 mL", "12,5 was read as 12.5"),
        (["5", "", "0.1", "100"], "2", "same unit as the one that was entered"),
        (["5", "", "0.1", "100 mL"], "2 mL", "The concentrations have no unit"),
        (["5 M", "2", "", "100"], "0.1 M", "The volumes have no unit"),
        (["5%", "", "10 mg/mL", "100 mL"], "20 mL", "5% was read as grams per 100 mL (w/v), which is 50 g/L"),
        (["96% v/v", "", "70%", "96 mL"], "70 mL", "70% was read as 70% (v/v)"),
        (["100 mg/L", "", "10 ppm", "1 L"], "100 mL", "1 ppm was read as 1 mg/L"),
        (["37%", "", "1%", "370 mL"], "10 mL", "labelled in % by mass"),
        (["12 M", "", "1 M", "120 mL"], "10 mL", "then add the stock slowly"),
    ] {
        let d = ok(input);
        assert_eq!(d.result, result, "{input:?}");
        assert!(d.notes.iter().any(|n| n.contains(message)), "{input:?}: {:?}", d.notes);
    }
}

#[test]
fn impossible_dilutions() {
    for (input, message) in [
        (["1 M", "", "2 M", "100 mL"], "higher than the stock concentration (1 M)"),
        (["1 mM", "5 mL", "2 M", ""], "higher than the stock"),
        (["1 M", "100 mL", "", "50 mL"], "smaller than the stock volume (100 mL)"),
        (["", "100 mL", "1 M", "50 mL"], "smaller than the stock volume"),
        (["", "10 mL", "20%", "100 mL"], "200%, which is more than 100%"),
        (["1 M", "", "0.5-fold", "100 mL"], "stronger than the stock"),
        (["120%", "", "1%", "100 mL"], "more than 100%"),
        (["2e6 ppm", "", "1 ppm", "100 mL"], "more than the whole"),
        (["0 M", "", "1 M", "1 L"], "stock_concentration is 0"),
        (["1 M", "", "0", "1 L"], "final_concentration is 0"),
        (["1 M", "", "1:0", "1 L"], "part that is 0"),
        (["1 M", "", "0.1 M", "-1 L"], "cannot be negative"),
        (["1 M", "", "0.1 M", "\u{2212}1 L"], "cannot be negative"),
        (["1 M", "", "1 mg/mL", "1 L"], "molar mass"),
        (["1 M", "", "1 N", "1 L"], "equivalents"),
        (["10x", "", "1 M", "1 L"], "measure different things"),
        (["1 M", "5 g", "0.1 M", ""], "That is a mass"),
        (["1 M", "5 mM", "0.1 M", ""], "That is a concentration"),
        (["5 mL", "", "0.1 M", "1 L"], "That is a volume"),
        (["1:10", "", "0.1 M", "1 L"], "Enter it as final_concentration"),
        (["1e16 M", "", "0.1 M", "1 L"], "out of range"),
        (["1e-99999999999999999999 M", "", "0.1 M", "1 L"], "out of range"),
        (["1 M", "", "1:1e400", "1 L"], "out of range"),
        (["1 M", "", "1:10 M", "1 L"], "without a unit, such as 1:10"),
    ] {
        let e = err(input);
        assert!(e.contains(message), "{input:?}: {e}");
    }
}

#[test]
fn missing_and_superfluous_values() {
    for (input, message) in [
        (["5 M", "1 mL", "1 M", "5 mL"], "All values are filled in"),
        (["5 M", "1 mL", "1:5", "5 mL"], "The dilution and both volumes are given"),
        (["5 M", "1 mL", "", ""], "One more value is needed: the final concentration or the final volume"),
        (["5 M", "", "", "1 mL"], "One more value is needed: the final concentration or the stock volume"),
        (["", "1 mL", "5 M", ""], "One more value is needed: the stock concentration or the final volume"),
        (["", "", "5 M", "1 mL"], "One more value is needed: the stock concentration or the stock volume"),
        (["", "", "1:10", ""], "One more value is needed: besides the dilution"),
        (["", "", "", ""], "Not enough values"),
        (["", "1 L", "", ""], "Not enough values"),
    ] {
        let e = err(input);
        assert!(e.contains(message), "{input:?}: {e}");
    }
    let d = ok(["5 M", "", "100 mM", ""]);
    assert_eq!((d.solved_for, d.result.as_str(), d.liters), ("dilution_factor", "50", None));
    let d = ok(["5 M", "", "1:10", "solve"]);
    assert_eq!((d.solved_for, d.result.as_str()), ("final_concentration", "0.5 M"));
}

/// 0.3 M and 300 mM differ in binary, not in fact.
#[test]
fn equal_concentrations_and_noise() {
    for input in [["0.3 M", "", "300 mM", "10 mL"], ["0.7 mM", "", "700 uM", "10 mL"], ["1.1 g/L", "", "1100 mg/L", "10 mL"]] {
        let d = ok(input);
        assert_eq!((d.result.as_str(), d.solvent_to_add.as_deref(), d.dilution_factor), ("10 mL", Some("0 mL"), 1.0));
        assert!(d.notes[0].contains("nothing is diluted") && d.preparation.is_none(), "{:?}", d.notes);
    }
    assert_eq!(ok(["0.3 M", "", "0.1 M", "0.9 mL"]).solvent_to_add.unwrap(), "600 µL");
}

/// By hand: 100 mL ÷ 1,000,000 = 0.1 µL; after 1:10 it is 1 µL.
#[test]
fn small_volumes_get_a_two_step_plan() {
    let d = ok(["1 M", "", "1 uM", "100 mL"]);
    assert_eq!(d.result, "100 nL");
    assert!(d.notes[0].contains("first 1 part of stock + 9 parts of solvent, then take 1 µL of that and fill up to 100 mL"), "{:?}", d.notes);
    assert!(ok(["1 M", "", "0.2 M", "1 uL"]).notes[0].contains("make a larger volume"));
    assert!(ok(["1 M", "", "1 mM", "1 mL"]).notes.is_empty());
}

#[test]
fn any_text_is_handled() {
    let long = "9".repeat(MAX_CHARS + 1);
    assert!(err([&long, "", "1 M", "1 L"]).contains("at most 100 characters"));
    let edge = format!("0.{} M", "1".repeat(MAX_CHARS - 4));
    assert_eq!(ok([&edge, "", "0.01 M", "1 L"]).dilution_factor, 11.1111);
    for text in ["é", "µ", "5 é", "5 µ", "💧", "1:💧", "5‰", "∶", "1∶10", ":", "+", "/", "x", "10^", "10^-", "1e", "e", "fold", "-fold", "1 l", "５ M", ",", ".", "1,,5", "%", "5 ", "\u{0}", "5 M\u{301}", "1:2:3", "per", "u", "5 u", "5 per", "10⁻³ M", "1.5 × 10⁻³ M"] {
        for i in 0..4 {
            let mut input = ["5 M", "1 mL", "1 M", "5 mL"];
            input[(i + 1) % 4] = "";
            input[i] = text;
            let _ = calc(input);
        }
    }
    assert_eq!(ok(["1.5 × 10⁻³ M", "", "10⁻³ M", "3 mL"]).result, "2 mL");
    // Extreme but accepted.
    assert_eq!(ok(["1e15 g/L", "", "1e-15 g/L", "1 L"]).dilution_factor, 1e30);
}

#[test]
fn four_values_that_do_not_fit_are_named() {
    assert!(err(["5 M", "10 mL", "1 M", "40 mL"]).contains("do not fit together"));
    assert!(!err(["5 M", "10 mL", "1 M", "50 mL"]).contains("do not fit together"));
}

#[test]
fn a_stock_above_the_whole_solution_is_refused() {
    assert!(err(["", "10 mL", "500000 ppm", "100 mL"]).contains("more than the whole solution"));
    ok(["", "10 mL", "100 ppm", "100 mL"]);
    ok(["5 M", "1 mL", "solve", "1 Liter"]);
    // The second step would be no dilution.
    assert!(!ok(["5 uM", "", "500 nM", "1 uL"]).report.contains("fill up to 1 µL"));
}
