use super::*;

fn calc(from: &str, value: &str, constant: &str, ions: &str) -> Result<Solution, String> {
    calculate(&Input { from, value, constant, ions })
}

fn ok(from: &str, value: &str, constant: &str) -> Solution {
    calc(from, value, constant, "").unwrap_or_else(|e| panic!("{from} {value} {constant}: {e}"))
}

/// Whether `x` agrees with a published value to its last digit. `x` itself is already
/// rounded, to 3 decimals or 4 digits, which adds a little to the tolerance.
fn same(x: f64, published: &str) -> bool {
    let (mantissa, exp) = published.split_once('e').unwrap_or((published, "0"));
    let decimals = mantissa.split_once('.').map_or(0, |p| p.1.len()) as i32;
    let unit = 10f64.powi(exp.parse::<i32>().unwrap() - decimals);
    let own = if exp == "0" { 0.0005 } else { x * 0.0005 };
    (x - published.parse::<f64>().unwrap()).abs() <= unit / 2.0 + own
}

/// OpenStax, Chemistry 2e, 14.2: examples 14.4 to 14.6 and "Check Your Learning".
#[test]
fn openstax_conversions() {
    assert!(same(ok("h", "1.2 x 10^-3 M", "").ph, "2.92"));
    assert!(same(ok("h", "2.0e-6", "").ph, "5.70"));
    assert!(same(ok("ph", "7.3", "").h, "5e-8"));
    assert!(same(ok("ph", "-1.07", "").h, "12"));
    let koh = ok("strong_base", "0.0125 M", "");
    assert!(same(koh.poh, "1.903") && same(koh.ph, "12.10") && koh.character == "basic");
    let vinegar = ok("h", "4e-3", "");
    assert!(same(vinegar.poh, "11.6") && same(vinegar.ph, "2.4") && vinegar.character == "acidic");
    // The same section: pure water has 1.0 × 10⁻⁷ M, pH 7.00 and pOH 7.00 at 25 °C.
    let water = ok("oh", "1.0e-7", "");
    assert!(same(water.ph, "7.00") && same(water.poh, "7.00") && same(water.h, "1.0e-7") && water.character == "neutral");
}

/// Purdue University, "pH, pOH, pKa, and pKb" (chem.purdue.edu/gchelp).
#[test]
fn purdue_conversions() {
    assert!(same(ok("strong_acid", "0.0025 M", "").ph, "2.60"));
    assert!(same(ok("ph", "8.34", "").h, "4.57e-9"));
    assert!(same(ok("oh", "4.82e-5 M", "").poh, "4.32"));
    assert!(same(ok("poh", "5.70", "").oh, "2.00e-6"));
    assert!(same(ok("poh", "11.76", "").ph, "2.24"));
    // pKa of Ka 1.78e-5 is 4.75, pKb of Kb 4.4e-4 is 3.36.
    assert!(ok("weak_acid", "0.1", "Ka 1.78e-5").given.contains("(pKa 4.750)"));
    assert!(ok("weak_base", "0.1", "Kb 4.4e-4").given.contains("(pKb 3.357)"));
    // Kb of aniline with pKb 9.38 is 4.17 × 10⁻¹⁰.
    assert!(ok("weak_base", "0.1", "pKb 9.38").given.contains("Kb 4.169 × 10⁻¹⁰"));
}

/// OpenStax, Chemistry 2e, 14.3: examples 14.12 to 14.14 and "Check Your Learning".
#[test]
fn openstax_weak() {
    // The book's shortcut gives pH 2.01 for this one. The exact value from its Ka and
    // concentration with Python decimals: x = 0.0097145, pH 2.0126.
    let formic = ok("weak_acid", "0.534 M", "Ka 1.8e-4");
    assert!(same(formic.ph, "2.01"));
    assert!(same(ok("weak_acid", "0.100 M", "Ka 1.8e-5").percent_ionized.unwrap(), "1.3"));
    let trimethylamine = ok("weak_base", "0.25 M", "Kb 6.3e-5");
    assert!(same(trimethylamine.poh, "2.40") && same(trimethylamine.ph, "11.60") && same(trimethylamine.oh, "3.9e-3"));
    // Ammonia: 7.56 × 10⁻⁴ M by the shortcut, where the exact root is 7.476 × 10⁻⁴.
    let ammonia = ok("weak_base", "0.0325 M", "Kb 1.76e-5");
    assert!((ammonia.oh / 7.56e-4 - 1.0).abs() < 0.02 && (ammonia.percent_ionized.unwrap() / 2.33 - 1.0).abs() < 0.02);
    let bisulfate = ok("weak_acid", "0.50 M", "Ka 1.2e-2");
    assert!(same(bisulfate.h, "7.2e-2") && same(bisulfate.ph, "1.14"));
    // Caffeine: pH 11.16.
    assert!(same(ok("weak_base", "0.010 M", "Kb 2.5e-4").ph, "11.16"));
}

/// Results printed by other calculators.
#[test]
fn other_calculators() {
    // albert.io/blog/ph-calculator: acetic acid and HF. The shortcut gives 2.58 for HF.
    assert!(same(ok("weak_acid", "0.10", "Ka 1.8e-5").ph, "2.88"));
    let hf = ok("weak_acid", "0.010", "Ka 6.8e-4");
    assert!(same(hf.ph, "2.64") && same(hf.percent_ionized.unwrap(), "23"));
    assert!(hf.notes[0].contains("would give pH 2.58"), "{:?}", hf.notes);
    // The same page: 0.025 M Ba(OH)2 has 0.050 M OH-, 2.0 M HCl has pH -0.30,
    // [H+] 2.50 × 10⁻⁴ M has pH 3.602, and pH 3.50 has 3.2 × 10⁻⁴ M.
    assert_eq!(calc("strong_base", "0.025 M", "", "2").unwrap().oh, 0.05);
    assert!(same(ok("strong_acid", "2.0 M", "").ph, "-0.30"));
    assert!(same(ok("h", "2.50e-4", "").ph, "3.602"));
    assert!(same(ok("ph", "3.50", "").h, "3.2e-4"));
    // omnicalculator.com/chemistry/ph: 0.1 M formic acid with Ka 0.00018.
    let formic = ok("weak_acid", "0.1", "0.00018");
    assert!(same(formic.h, "4.154e-3") && same(formic.ph, "2.38"));
    // inchcalculator.com/ph-calculator: 0.0000463 M H+.
    assert!(same(ok("h", "0.0000463", "").ph, "4.334"));
}

/// aqion.de, "pH of an Extremely Dilute Acid": 10⁻⁸ M HCl has [H+] 10.51 × 10⁻⁸ M, pH 6.978.
#[test]
fn dilute_strong_acid_counts_water() {
    let s = ok("strong_acid", "1e-8 M", "");
    assert!(same(s.ph, "6.978") && same(s.h, "1.051e-7") && s.character == "acidic");
    assert!(s.notes[0].contains("Without it, pH would be 8.000"), "{:?}", s.notes);
    // The mirror image for a base.
    assert!(same(ok("strong_base", "10 nM", "").ph, "7.022"));
}

/// Python 3, decimal module with 50 digits: bisection of the cubic
/// h³ + K h² − (K C + Kw) h − K Kw = 0 for random C and K with Kw = 1e-14.
/// Concentration, constant, pH (or pOH), x and percent ionized.
#[test]
fn weak_matches_high_precision_cubic() {
    let cases: [(&str, &str, f64, f64, f64); 20] = [
        ("0.00203", "0.870", 2.694, 2.025e-3, 9.977e+1),
        ("0.544", "3.48e-8", 3.861, 1.376e-4, 2.529e-2),
        ("0.871", "0.0000253", 2.330, 4.682e-3, 5.375e-1),
        ("0.00000879", "1.74e-10", 6.969, 1.074e-7, 1.618e-1),
        ("0.0000749", "0.0000913", 4.312, 4.881e-5, 6.516e+1),
        ("2.83", "9.52e-10", 4.285, 5.190e-5, 1.834e-3),
        ("0.00765", "0.00389", 2.415, 3.847e-3, 5.028e+1),
        ("2.17", "5.68e-13", 5.953, 1.115e-6, 5.096e-5),
        ("0.222", "1.40e-10", 5.254, 5.576e-6, 2.511e-3),
        ("2.46", "3.89e-12", 5.509, 3.095e-6, 1.257e-4),
        ("0.00000284", "1.81e-13", 7.000, 1.000e-7, 1.810e-4),
        ("7.30e-7", "0.00969", 6.129, 7.434e-7, 9.999e+1),
        ("9.04", "0.00000730", 2.090, 8.120e-3, 8.982e-2),
        ("6.06e-8", "2.66e-9", 6.997, 1.008e-7, 2.571e+0),
        ("0.00000303", "4.78e-11", 6.997, 1.007e-7, 4.744e-2),
        ("0.00101", "6.53e-9", 5.591, 2.567e-6, 2.538e-1),
        ("0.0158", "5.43e-8", 4.534, 2.926e-5, 1.852e-1),
        ("0.0000381", "7.90e-8", 5.770, 1.699e-6, 4.444e+0),
        ("0.0000226", "5.67e-12", 6.997, 1.006e-7, 5.634e-3),
        ("0.000755", "2.82e-9", 5.835, 1.461e-6, 1.926e-1),
    ];
    for (c, k, p, x, percent) in cases {
        let acid = ok("weak_acid", c, &format!("Ka {k}"));
        assert_eq!((acid.ph, acid.h), (p, x), "{c} {k}");
        assert!((acid.percent_ionized.unwrap() / percent - 1.0).abs() < 1e-9, "{c} {k}");
        let base = ok("weak_base", c, &format!("Kb {k}"));
        assert_eq!((base.poh, base.oh), (p, x), "{c} {k}");
    }
}

/// The note about water appears only if water changes the pH that is shown. Python 3, decimal
/// module with 50 digits: pH from the cubic above (with water) and from the quadratic
/// h² + K h − K C = 0 (without). In the first three the two are equal to 3 decimals, although
/// they differ in the 4th digit of [H+]; an earlier build said there that the acid "releases
/// so few ions", even with 71.6% of it ionized.
#[test]
fn water_note_only_if_the_ph_changes() {
    for (c, k, with, without) in [
        ("1e-5", "1.8e-5", 5.145, 5.145),
        ("1e-4", "1e-7", 5.507, 5.507),
        ("0.01", "6.2e-10", 5.604, 5.604),
        ("0.001", "4.9e-10", 6.151, 6.155),
        ("1e-4", "4.9e-10", 6.615, 6.655),
        ("1e-6", "1.8e-5", 6.018, 6.022),
        ("1e-7", "1.8e-5", 6.793, 7.002),
    ] {
        let acid = ok("weak_acid", c, &format!("Ka {k}"));
        let base = ok("weak_base", c, &format!("Kb {k}"));
        assert_eq!((acid.ph, base.poh), (with, with), "{c} {k}");
        for (s, ion) in [(acid, "H+"), (base, "OH-")] {
            let noted = s.notes.iter().any(|n| n.contains(&format!("the {ion} from water itself counts")));
            assert_eq!(noted, with != without, "{c} {k}: {:?}", s.notes);
        }
    }
}

fn error(from: &str, value: &str, constant: &str, ions: &str, text: &str) {
    let e = calc(from, value, constant, ions).map(|s| s.result).expect_err(&format!("{from} {value} {constant} {ions}"));
    assert!(e.contains(text), "{from} {value} {constant} {ions}: {e}");
    assert!(e.chars().count() < 500, "{e}");
}

#[test]
fn ambiguous_input_is_refused() {
    for (from, value, constant, text) in [
        // 1500 or 1.5
        ("strong_acid", "1,500 µM", "none", "could be 1500 or 1.500"),
        ("ph", "7,400", "", "could be 7400 or 7.400"),
        // A pH in the field for a concentration, and the reverse
        ("h", "7.4", "", "Write 7.4 M, or choose pH (from: ph)"),
        ("oh", "3", "", "choose pOH (from: poh)"),
        ("ph", "1e-5", "", "write \"pH 1e-5\""),
        ("ph", "0.001", "", "choose [H+] (from: h)"),
        ("poh", "0.05", "", "choose [OH-] (from: oh)"),
        ("ph", "pOH 3", "", "hoose pOH (from: poh)"),
        ("poh", "pH 3", "", "hoose pH (from: ph)"),
        ("strong_acid", "pH 3", "", "hoose pH (from: ph)"),
        ("weak_base", "pOH=3", "pKb 4", "hoose pOH (from: poh)"),
        // Ka or pKa, pKb or the pKa of the conjugate acid
        ("weak_acid", "0.1", "0.5", "could be Ka or pKa"),
        ("weak_base", "0.1", "9.25", "pKb 9.25 or pKa 9.25"),
        ("weak_base", "0.1", "4.75", "conjugate acid"),
        ("weak_acid", "0.1", "Ka 4.76", "write pKa 4.76"),
        ("weak_acid", "0.1", "pKa 1.8e-5", "Write Ka 1.8e-5"),
        ("weak_base", "0.1", "pKb 0.000018", "Write Kb 0.000018"),
        // Units by capital letters
        ("strong_acid", "5 m", "", "molality or milli"),
        ("strong_acid", "5 MM", "", "write 5 mM"),
        ("strong_acid", "5 nm", "", "capital letter"),
        ("strong_acid", "5 Mmol/L", "", "not a unit"),
        ("strong_acid", "0.1 N", "", "normality"),
        // Lost raised digits
        ("h", "10-3", "", "Write a power of ten as 1e-3"),
        ("h", "1.5 x 103", "", "power of ten"),
        ("h", "1-3 M", "", "not one value"),
        ("ph", "6 8", "", "space between digits"),
        ("ph", "6.5-7.5", "", "not one value"),
        ("ph", "1/2", "", "not one value"),
    ] {
        error(from, value, constant, "", text);
    }
}

#[test]
fn chosen_reading_is_noted() {
    for (from, value, constant, ph, text) in [
        ("ph", "7,4", "", 7.4, "7,4 was read as 7.4"),
        ("strong_acid", "0,001", "", 3.0, "0,001 was read as 0.001"),
        ("strong_acid", "1", "", 0.0, "read as 1 M (mol/L). For millimolar write 1 mM"),
        // OpenStax (above): 0.10 M acetic acid
        ("weak_acid", "0.1", "1.8e-5", 2.875, "was read as Ka"),
        ("weak_acid", "0.1", "4.7447275", 2.875, "was read as pKa"),
        ("weak_base", "0.1", "1.8e-5", 11.125, "was read as Kb"),
        // Kb = 10⁻¹⁴ ÷ Ka: pKa 9.2552725 of ammonium is pKb 4.7447275.
        ("weak_base", "0.1", "pKa 9.2552725", 11.125, "converted with Kb = 10⁻¹⁴ ÷ Ka"),
        ("weak_acid", "0.1", "pKb 9.2552725", 2.875, "converted with Ka = 10⁻¹⁴ ÷ Kb"),
    ] {
        let s = ok(from, value, constant);
        assert_eq!(s.ph, ph, "{from} {value} {constant}");
        assert!(s.notes.iter().any(|n| n.contains(text)), "{from} {value} {constant}: {:?}", s.notes);
        assert!(s.report().contains(text));
    }
    // Clear input has no notes.
    for (from, value, constant) in [("ph", "7.4", ""), ("h", "2.5e-4", ""), ("strong_acid", "0.1", "none"), ("weak_acid", "0.1 M", "pKa 4.76")] {
        assert_eq!(ok(from, value, constant).notes, Vec::<String>::new(), "{from} {value}");
    }
}

#[test]
fn accepted_spellings() {
    // 0.001 M strong acid is pH 3.
    for value in [
        "0.001", ".001", "0.001 M", "1e-3", "1E-3M", "1 mM", "1000 µM", "1000 μM", "1000uM", "1,000.0 uM", "1000000 nM", "1e9 pM", "1 x 10^-3 M", "1 × 10⁻³ M", "1.0x10-3", "10^-3 M", "10⁻³ mol/L",
        "1 mmol/L", "1 mmol/l", "1 mmol L-1", "0.001 mol·L⁻¹", "0.001 mol dm-3", "1 mol/m3", "0.001 molar", "+0.001", " 0.001 ",
    ] {
        let s = ok("strong_acid", value, "");
        assert_eq!((s.ph, s.h), (3.0, 0.001), "{value}");
    }
    for value in ["7.4", "pH 7.4", "pH=7.4", "PH: 7.4", "ph7.4", "7.40", "+7.4"] {
        assert_eq!(ok("ph", value, "").ph, 7.4, "{value}");
    }
    for value in ["-1", "−1", "–1", "pH -1"] {
        assert_eq!(ok("ph", value, "").h, 10.0, "{value}");
    }
    assert_eq!(ok("ph", "pH 0.05", "").ph, 0.05);
    for constant in ["pKa 4.76", "pKa=4.76", "PKA 4.76", "pka4.76", "4.76"] {
        assert!(ok("weak_acid", "0.1", constant).given.contains("(pKa 4.760)"), "{constant}");
    }
    for from in ["strong_acid", "Strong acid", "STRONG-ACID"] {
        assert_eq!(ok(from, "0.1", "").ph, 1.0);
    }
    assert_eq!((ok("[H+]", "0.1", "").ph, ok("OH-", "0.1", "").ph, ok("pOH", "1", "").ph), (1.0, 13.0, 13.0));
}

#[test]
fn wrong_input() {
    let long = "9".repeat(101);
    let huge = "é".repeat(200_000);
    for (from, value, constant, ions, text) in [
        ("", "7", "", "", "from must be one of ph, poh, h, oh, strong_acid"),
        ("buffer", "7", "", "", "from must be one of"),
        (huge.as_str(), "7", "", "", "from must be one of"),
        ("ph", "", "", "", "value is empty. Enter the pH"),
        ("h", " ", "", "", "Enter [H+]"),
        ("ph", "é", "", "", "is not a value"),
        ("ph", "é7", "", "", "is not a value"),
        ("ph", "p é", "", "", "is not a value"),
        ("ph", "７", "", "", "is not a value"),
        ("weak_acid", "0.1", "é4", "", "is not a value"),
        ("weak_acid", "0.1", "acetic acid", "", "such as pKa 4.76"),
        ("ph", "NaN", "", "", "is not a value"),
        ("ph", "inf", "", "", "is not a value"),
        ("ph", "1.2.3", "", "", "is not a number"),
        ("ph", "7.4 M", "", "", "without a unit"),
        ("ph", &long, "", "", "at most 100 characters"),
        ("h", &huge, "", "", "at most 100 characters"),
        ("weak_acid", "0.1", &long, "", "at most 100 characters"),
        ("strong_acid", "0.1", "", &long, "at most 100 characters"),
        ("ph", "15.6", "", "", "from -1.5 to 15.5"),
        ("ph", "-1.6", "", "", "from -1.5 to 15.5"),
        ("ph", "pH 1e999", "", "", "from -1.5 to 15.5"),
        ("h", "0", "", "", "Pure water has pH 7"),
        ("strong_acid", "0", "", "", "Pure water has pH 7"),
        ("h", "1e-999", "", "", "from 3.2e-16 to 31 M"),
        ("strong_acid", "-0.1", "", "", "cannot be negative"),
        ("strong_acid", "100", "", "", "millimolar"),
        ("strong_acid", "1e400", "", "", "from 1e-15 to 30 M"),
        ("h", "3.1e-16", "", "", "from 3.2e-16"),
        ("strong_acid", "0.1 M HCl", "", "", "without the name"),
        ("strong_acid", "37%", "", "", "molar mass"),
        ("strong_acid", "4 g/L", "", "", "molar mass"),
        ("strong_acid", "2 mol", "", "", "amount"),
        ("strong_acid", "2 é", "", "", "is not a unit"),
        ("weak_acid", "0.1", "", "", "needs its Ka or pKa"),
        ("weak_base", "0.1", "none", "", "needs its Kb or pKb"),
        ("weak_acid", "0.1", "1.8e-5 M", "", "without a unit"),
        ("weak_acid", "0.1", "-3", "", "choose strong acid (from: strong_acid)"),
        ("weak_acid", "0.1", "pKa -3", "", "hoose strong acid (from: strong_acid)"),
        ("weak_acid", "0.1", "Ka 0", "", "must be above 0"),
        ("weak_acid", "0.1", "pKa 21", "", "above 20"),
        ("weak_acid", "0.1", "pKa 1000", "", "above 20"),
        ("strong_acid", "0.1", "pKa 4", "", "only for weak acids and bases"),
        ("ph", "7", "pKa 4", "", "only for weak acids and bases"),
        ("ph", "7", "", "2", "only for strong acids and bases"),
        ("weak_acid", "0.1", "pKa 4", "2", "first step"),
        ("strong_acid", "0.1", "", "3", "first Ka"),
        ("strong_acid", "0.1", "", "0", "is not possible"),
    ] {
        error(from, value, constant, ions, text);
    }
}

#[test]
fn limits_and_rounding() {
    for (from, value) in [("ph", "-1.5"), ("ph", "15.5"), ("poh", "-1.5"), ("poh", "15.5"), ("h", "3.2e-16"), ("h", "31 M"), ("oh", "31"), ("strong_acid", "30"), ("strong_base", "1e-15")] {
        let s = ok(from, value, "");
        assert!(s.ph.is_finite() && s.h > 0.0 && s.oh > 0.0);
        assert!((s.ph + s.poh - 14.0).abs() < 1e-9, "{from} {value}");
    }
    for (c, k) in [("30", "Ka 1"), ("30", "Ka 1e-20"), ("1e-15", "pKa 0"), ("1e-15", "pKa 20"), ("30", "pKa 14")] {
        let s = ok("weak_acid", c, k);
        assert!(s.ph <= 7.0 && s.percent_ionized.unwrap() <= 100.0, "{c} {k}: {}", s.ph);
    }
    // 1 M strong acid: never -0.000.
    let one = ok("strong_acid", "1 M", "");
    assert!(one.report().starts_with("pH: 0.000\npOH: 14.000\n[H+]: 1 M\n[OH-]: 1 × 10⁻¹⁴ M\nSolution: acidic"), "{}", one.report());
    assert!(one.notes[0].contains("activity"));
    // An acid never gets a pH above 7, a base never one below.
    assert_eq!(ok("strong_acid", "1e-15", "").character, "neutral");
    let mut last = 0.0;
    for e in 0..150 {
        let c = format!("1e-{}.{}", e / 10, e % 10);
        assert!(calc("strong_acid", &c, "", "").is_err());
        let c = format!("{:e}", 10f64.powf(-f64::from(e) / 10.0));
        let ph = ok("strong_acid", &c, "").ph;
        assert!(ph >= last && ph <= 7.0, "{c} {ph}");
        last = ph;
    }
}

/// Texts for the page and chat. The numbers are those of the tests above.
#[test]
fn report() {
    assert_eq!(
        ok("weak_acid", "0.10 M", "Ka 1.8e-5").report(),
        "pH: 2.875\npOH: 11.125\n[H+]: 1.333 × 10⁻³ M\n[OH-]: 7.504 × 10⁻¹² M\nSolution: acidic\nIonized: 1.333%\n\n\
         Given: weak acid, 0.1 M, Ka 1.8 × 10⁻⁵ (pKa 4.745)\n\nCalculation:\n\
         - Ka = x² ÷ (C − x), with C = 0.1 M and x = [H+]\n\
         - x = (−Ka + √(Ka² + 4 × Ka × C)) ÷ 2 = 1.333 × 10⁻³ M\n\
         - pH = −log10([H+]) = 2.875\n- pOH = 14 − pH = 11.125\n- [OH-] = 10⁻¹⁴ ÷ [H+] = 7.504 × 10⁻¹² M"
    );
}
