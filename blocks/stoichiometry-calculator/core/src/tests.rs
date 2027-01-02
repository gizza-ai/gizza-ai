use super::*;

fn run(equation: &str, amounts: &str) -> Answer {
    full(equation, amounts, "", "", "")
}
fn full(equation: &str, amounts: &str, actual_yield: &str, gas_temperature: &str, gas_pressure: &str) -> Answer {
    calculate(&Input { equation, amounts, actual_yield, gas_temperature, gas_pressure }).unwrap_or_else(|e| panic!("{amounts}: {e}"))
}
fn error(equation: &str, amounts: &str) -> String {
    calculate(&Input { equation, amounts, ..Default::default() }).map(|a| report(&a)).expect_err(amounts)
}
fn row<'a>(a: &'a Answer, formula: &str) -> &'a Row {
    a.reactants.iter().chain(&a.products).find(|r| r.formula == formula).unwrap()
}
fn grams(a: &Answer, formula: &str) -> f64 {
    row(a, formula).change.grams.unwrap()
}
fn limiting(a: &Answer) -> Vec<&str> {
    a.reactants.iter().filter(|r| r.limiting).map(|r| r.formula.as_str()).collect()
}
#[track_caller]
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!((actual - expected).abs() <= tolerance, "{actual} is not {expected} ± {tolerance}");
}

const WATER: &str = "H2 + O2 -> H2O";

// From the backlog, checked by hand with H 1.008, O 15.999, N 14.007, Fe 55.845, C 12.011.
#[test]
fn backlog_values() {
    let a = run("2 H2 + O2 -> 2 H2O", "10 g H2; 100 g O2");
    assert_eq!(limiting(&a), ["H2"]);
    near(grams(&a, "H2O"), 89.36, 0.005); // 10 / 2.016 × 18.015 = 89.3601
    near(row(&a, "O2").left.unwrap().grams.unwrap(), 20.64, 0.005);
    let a = run("N2 + 3H2 -> 2NH3", "28.0 g N2\n9.0 g H2");
    assert_eq!(limiting(&a), ["N2"]);
    near(grams(&a, "NH3"), 34.04, 0.005);
    near(grams(&run("Fe2O3 + 3CO -> 2Fe + 3CO2", "100 g Fe2O3"), "Fe"), 69.94, 0.005);
}

// OpenStax Chemistry 2e, section 4.3, examples 4.8 to 4.11 and "Check Your Learning".
#[test]
fn openstax_reaction_stoichiometry() {
    near(row(&run("Al + I2 -> AlI3", "0.429 mol Al"), "I2").change.mol, 0.644, 0.000501);
    near(row(&run("Ca(OH)2 + H3PO4 -> Ca3(PO4)2 + H2O", "1.36 mol H3PO4"), "Ca(OH)2").change.mol, 2.04, 0.005);
    // 1.4e24 and 4.8e24 molecules
    near(row(&run("C3H8 + O2 -> CO2 + H2O", "0.75 mol C3H8"), "CO2").change.mol * 6.02214076e23, 1.4e24, 0.05e24);
    near(row(&run("(NH4)2SO4 + Ca(OH)2 -> NH3 + CaSO4 + H2O", "4.0 mol Ca(OH)2"), "NH3").change.mol * 6.02214076e23, 4.8e24, 0.05e24);
    // From a product back to a reactant
    let a = run("MgCl2(aq) + NaOH(aq) -> Mg(OH)2(s) + NaCl(aq)", "16 g Mg(OH)2");
    assert_eq!(a.target.as_deref(), Some("Mg(OH)2(s)"));
    near(grams(&a, "NaOH(aq)"), 22.0, 0.5);
    assert!(limiting(&a).is_empty());
    near(grams(&run("Ga + O2 -> Ga2O3", "29.0 g Ga"), "Ga2O3"), 39.0, 0.05);
    near(grams(&run("C8H18 + O2 -> CO2 + H2O", "702 g C8H18"), "O2"), 2460.0, 5.0);
    near(grams(&run("Fe2O3 + CO -> Fe + CO2", "25.13 g Fe2O3"), "CO"), 13.22, 0.005);
}

// OpenStax Chemistry 2e, section 4.4, examples 4.12 and 4.13 and "Check Your Learning".
#[test]
fn openstax_reaction_yields() {
    let a = run("3Si(s) + 2N2(g) -> Si3N4(s)", "2.00 g Si\n1.50 g N2");
    assert_eq!(limiting(&a), ["Si(s)"]);
    near(row(&a, "Si3N4(s)").change.mol, 0.0237, 0.00005);
    near(row(&a, "N2(g)").per_coefficient.unwrap(), 0.0268, 0.00005);
    // The smaller mass does not limit
    assert_eq!(limiting(&run(WATER, "5.00 g H2, 10.0 g O2")), ["O2"]);
    let a = full("CuSO4(aq) + Zn(s) -> Cu(s) + ZnSO4(aq)", "1.274 g CuSO4; excess Zn", "0.392 g Cu", "", "");
    near(grams(&a, "Cu(s)"), 0.5072, 0.0001);
    near(a.percent_yield.unwrap().percent, 77.3, 0.05);
    let a = full("CCl4 + HF -> CF2Cl2 + HCl", "32.9 g CCl4; HF: excess", "12.5 g CF2Cl2", "", "");
    near(a.percent_yield.unwrap().percent, 48.3, 0.05);
}

// OpenStax Chemistry 2e, section 4.5, examples 4.14 and 4.15: solutions and ions.
#[test]
fn openstax_solutions() {
    let a = run("HCl(aq) + NaOH(aq) -> NaCl(aq) + H2O(l)", "35.23 mL of 0.250 M NaOH");
    near(row(&a, "HCl(aq)").change.mol, 8.81e-3, 0.005e-3);
    // 0.2648 M oxalic acid in 20.00 mL; unrounded it is 0.26473
    let a = run("MnO4-(aq) + H2C2O4(aq) + H+(aq) -> CO2(g) + Mn2+(aq) + H2O(l)", "23.24 mL of 0.09113 M MnO4-");
    near(row(&a, "H2C2O4(aq)").change.mol / 0.02, 0.2648, 0.0001);
    let a = run("MgSO4 + Ba(NO3)2 -> BaSO4 + Mg(NO3)2", "0.6168 g BaSO4");
    near(grams(&a, "MgSO4"), 0.3181, 0.0001);
}

// OpenStax Chemistry 2e, section 9.3, examples 9.17 to 9.19 and "Check Your Learning".
#[test]
fn openstax_gas_volumes() {
    let liters = |a: &Answer, f: &str| row(a, f).change.liters.unwrap();
    let a = full("C3H8(g) + O2(g) -> CO2(g) + H2O(l)", "2.7 L C3H8", "", "25 °C", "760 torr");
    near(liters(&a, "O2(g)"), 13.5, 1e-9);
    assert!(row(&a, "H2O(l)").change.liters.is_none());
    near(liters(&run("C2H2(g) + O2(g) -> CO2(g) + H2O(g)", "9340 L C2H2"), "O2(g)"), 2.34e4, 60.0);
    let a = full("Ga(s) + HCl(aq) -> GaCl3(aq) + H2(g)", "8.88 g Ga", "", "27 °C", "723 torr");
    near(liters(&a, "H2(g)"), 4.94, 0.01);
    let a = full("S + O2 -> SO2(g)", "1.00 kg S", "", "343 °C", "1.21 atm");
    near(liters(&a, "SO2(g)"), 1300.0, 5.0);
}

// Molar volumes: CODATA 2018, 22.41396954 L/mol at 273.15 K and 1 atm, 22.71095464 at 1 bar.
// 24.465 L/mol at 25 °C and 1 atm is the usual textbook value.
#[test]
fn molar_volume() {
    let v = |t, p| full(WATER, "1 L H2", "", t, p).gas.unwrap().liters_per_mol;
    near(v("", ""), 22.41396954, 1e-7);
    near(v("0 °C", "1 bar"), 22.71095464, 1e-7);
    near(v("0C", "100 kPa"), 22.71095464, 1e-7);
    near(v("25 °C", "1 atm"), 24.465, 0.0005);
    near(v("298.15 K", "760 mmHg"), 24.465, 0.0005);
    near(v("77 °F", "1013.25 hPa"), 24.465, 0.0005);
}

// Omni Calculator, theoretical yield page: 9 g acetic acid give 4.35 g acetone, with
// molar masses rounded to whole numbers; of that, 1 g is 23 %.
#[test]
fn omni_example() {
    let a = full("CH3COOH -> (CH3)2CO + H2O + CO2", "9 g CH3COOH", "1 g C3H6O", "", "");
    near(grams(&a, "(CH3)2CO"), 4.35, 0.01);
    near(a.percent_yield.unwrap().percent, 23.0, 0.05);
}

#[test]
fn mass_is_conserved() {
    for (e, x) in [(WATER, "3 g H2"), ("K4Fe(CN)6 + H2SO4 + H2O -> K2SO4 + FeSO4 + (NH4)2SO4 + CO", "7 g H2O"), ("CuSO4·5H2O -> CuSO4 + H2O", "1 kg CuSO4.5H2O")] {
        let a = run(e, x);
        let sum = |rows: &[Row]| rows.iter().map(|r| r.change.grams.unwrap()).sum::<f64>();
        near(sum(&a.reactants) / sum(&a.products), 1.0, 1e-12);
    }
}

#[test]
fn unbalanced_equation_is_balanced_first() {
    let a = run("H2 + O2 -> H2O", "10 g H2; 100 g O2");
    assert!(!a.entered_balanced && a.equation == "2H2 + O2 -> 2H2O");
    assert!(report(&a).starts_with("Balanced equation: 2H₂ + O₂ → 2H₂O\n(It was not balanced as entered."));
    let b = run("H2 + 3O2 -> H2O", "10 g H2; 100 g O2");
    assert_eq!(grams(&a, "H2O"), grams(&b, "H2O"));
    assert!(report(&b).contains("They were replaced"));
    assert!(!report(&b).contains("It was not balanced as entered"));
}

#[test]
fn ways_to_write_an_amount() {
    let e = "Zn + HCl -> ZnCl2 + H2";
    for (text, mol) in [
        ("0.5 L of 2 M HCl", 1.0), ("0.5L 2M HCl", 1.0), ("HCl 0.5 L 2 M", 1.0), ("HCl: 500 mL x 2 mol/L", 1.0), ("2 M HCl, 0.5 L", 1.0),
        ("HCl, 0.5 L, 2 M", 1.0), ("HCl,500,mL,2,M", 1.0), ("500 ml of a 2.0 M HCl solution", 1.0), ("0.5 L HCl (2 M)", 1.0), ("HCl(aq) 0.5 L @ 2 M", 1.0),
        ("500 cm³ 2 mol dm⁻³ HCl", 1.0), ("500 cm3 2 mol·L⁻¹ HCl", 1.0), ("0.5 L × 2000 mM HCl", 1.0), ("0.5 L 2 mol / L HCl", 1.0), ("0.5 L of 2 M HCl.", 1.0), ("0.5 L 2 mol L^-1 HCl", 1.0),
        ("2 mol HCl", 2.0), ("2 Moles of HCl", 2.0), ("HCl = 2mol", 2.0), ("2e-3 mol HCl", 0.002), ("2 x 10^-3 mol HCl", 0.002), ("2×10⁻³ mol HCl", 0.002),
        ("2 * 10-3 mol HCl", 0.002), ("2x10^3 mol HCl", 2000.0), ("2. mol HCl", 2.0), ("- 2 mol HCl", 2.0), ("| HCl | 2 mol |", 2.0), ("HCl\t2\tmol", 2.0),
        ("1\u{202f}500 mol HCl", 1500.0), ("1.500 mol HCl", 1.5), ("0,5 mol HCl", 0.5), ("\"HCl\",2,mol", 2.0), ("36.458 g HCl", 1.0), ("0.036458kg HCl", 1.0),
        ("22.41396954 L HCl gas", 1.0), ("22.41396954 L HCl(g)", 1.0), ("22.41396954 L HCl at STP", 1.0), ("22.41396954 L of HCl (g)", 1.0),
    ] {
        let a = run(e, text);
        near(row(&a, "HCl").start.unwrap().mol / mol, 1.0, 1e-8);
    }
    for text in ["10 g H2; 100 g O2", "10 g H2, 100 g O2", "10 g H2,100 g O2", "H2,10,g\nO2,100,g", "10 g H2 and 100 g O2", "10 g H2 with 100 g O2", "10 g H2 + 100 g O2", "10 grams of H₂\r\n100 grams of O₂", "Substance, Mass\nH2, 10 g\nO2, 100 g", "| formula | amount |\n|---|---|\n| H2 | 10 g |\n| O2 | 100 g |"] {
        near(row(&run(WATER, text), "O2").left.unwrap().grams.unwrap(), 20.64, 0.0005);
    }
    // A comma decimal and a heading are named
    assert!(run(e, "0,5 mol HCl").notes[0].contains("read as 0.5"));
    assert!(run(WATER, "Substance, Mass\nH2, 10 g").notes[0].contains("heading"));
}

#[test]
fn unclear_amounts_are_refused() {
    let hcl = "Mg + HCl -> MgCl2 + H2";
    for (equation, text, message) in [
        (hcl, "1,500 g Mg", "could be 1500 or 1.5"),
        (hcl, "1 500 g Mg", "could be the number 1500 or two numbers"),
        (hcl, "10 Mg", "For milligrams write mg"),
        (hcl, "10 Mg Mg", "has no unit"),
        (hcl, "10 Mg HCl", "has no unit"),
        (hcl, "5 L HCl", "For a gas write 5 L HCl gas"),
        (hcl, "2 M HCl", "volume of the 2 M HCl solution is missing"),
        (hcl, "0.5 L 2 m HCl", "metre or molality"),
        (hcl, "0.5 L 2 N HCl", "normality"),
        (hcl, "10 g HCl solution", "mass of solution is not the mass of HCl"),
        ("HCl(aq) + Mg -> MgCl2 + H2", "10 g HCl solution", "mass of solution is not the mass of HCl"),
        (hcl, "10 g of 37% HCl", "percentage"),
        (hcl, "10 HCl", "has no unit. Write 10 g HCl"),
        (hcl, "2HCl", "has no unit"),
        (hcl, "10 g 2HCl", "has no unit"),
        (hcl, "10 g", "does not say which substance"),
        (hcl, "10 g HCL", "Did you mean HCl"),
        (hcl, "10 g (0.27 mol) HCl", "more than one amount"),
        (hcl, "10 g HCl; 5 g HCl", "listed twice"),
        (hcl, "about 10 g HCl", "\"about\" was not understood"),
        (hcl, "10 g HCl (limiting)", "\"limiting\" was not understood"),
        (hcl, "10 g HCl 5 g Mg", "two substances without a separator"),
        (hcl, "2 M HCl, 0.5 L, 5 g Mg", "amount without a substance"),
        (hcl, "10-3 mol HCl", "range or a lost superscript"),
        (hcl, "5 x 103 mol HCl", "has no unit"),
        (hcl, "10-12 g HCl", "range"),
        (hcl, "1/2 mol HCl", "fraction"),
        (hcl, "-10 g HCl", "cannot be negative"),
        (hcl, "0 g HCl", "is 0"),
        (hcl, "1e-400 g HCl", "close to zero"),
        (hcl, "1e20 g HCl", "outside the limits"),
        (hcl, "10 G HCl", "grams write g"),
        (hcl, "10 ML HCl", "Did you mean mL"),
        (hcl, "10 g HCl 36.46 g/mol", "Leave it out"),
        (hcl, "5 L HCl 25 °C", "gas_temperature"),
        (hcl, "10 g NaCl", "is not in the equation, which has Mg, HCl"),
        (hcl, "HCl", "no amount for HCl"),
        (hcl, "excess HCl", "nothing limits"),
        (hcl, "excess 5 g HCl", "Keep one"),
        (hcl, "", "amounts is empty"),
        (hcl, "  ;\n", "amounts is empty"),
        (hcl, "10 g MgCl2; 5 g HCl", "put it in actual_yield"),
        (hcl, "10 g MgCl2; 5 g H2", "More than one product"),
        (hcl, "Substance, Mass (g)\nMg, 10", "has no unit"),
        (hcl, "10 é HCl", "no unit that is known"),
        (hcl, "水", "was not understood"),
        (WATER, "5 L H2O", "1 mL is about 1 g"),
        (WATER, "10 g H20", "zero was typed"),
        ("Co + O2 -> CoO", "10 g CO", "Did you mean Co"),
        ("H2O(l) -> H2O(g)", "10 g H2O", "could be H2O(l) or H2O(g)"),
        ("HCl(aq) + Mg -> MgCl2 + H2", "5 L HCl", "molarity of the HCl solution is missing"),
    ] {
        let e = error(equation, text);
        assert!(e.contains(message), "{text}: {e}");
    }
    assert!(error(hcl, &"é".repeat(MAX_CHARS + 1)).contains("longer than 2000"));
}

#[test]
fn equation_errors() {
    assert!(error("", "1 g H2").contains("The equation is empty"));
    assert!(error("10 g H2 + 100 g O2 -> H2O", "1 g H2").contains("put the amounts in the amounts field"));
    assert!(error("Pu + O2 -> PuO2", "1 g Pu").contains("no standard atomic weight for Pu"));
    let e = error("MnO4^- + Fe^2+ -> Mn^2+ + Fe^3+", "1 g Fe^2+");
    assert!(e.contains("In acidic solution it balances as") && !e.contains("medium"), "{e}");
}

#[test]
fn actual_yield() {
    let y = |t| calculate(&Input { equation: "N2 + H2 -> NH3", amounts: "28.0 g N2; 9.0 g H2", actual_yield: t, ..Default::default() });
    // 25 / 34.0444 = 73.43 %
    for t in ["25 g", "25 g NH3", "NH3: 25 g", "25 grams of NH3"] {
        assert_eq!(y(t).unwrap().percent_yield.unwrap().percent, 73.43);
    }
    let a = y("40 g").unwrap();
    assert!(a.percent_yield.as_ref().unwrap().percent > 100.0 && a.notes.last().unwrap().contains("above 100"));
    let zero = y("0 g").unwrap();
    assert_eq!(zero.percent_yield.unwrap().percent, 0.0);
    for (t, m) in [("85%", "not a percentage"), ("25", "no unit"), ("25 g N2", "is a reactant"), ("25 g NH3; 1 g H2", "one product only"), ("excess", "cannot be"), ("5 L", "For a gas write 5 L NH3 gas")] {
        let e = y(t).unwrap_err();
        assert!(e.contains(m), "{t}: {e}");
    }
    let two = |amounts, t| calculate(&Input { equation: "Fe2O3 + CO -> Fe + CO2", amounts, actual_yield: t, ..Default::default() }).unwrap_err();
    assert!(two("100 g Fe2O3", "60 g").contains("more than one product (Fe, CO2)"));
    assert!(two("70 g Fe", "60 g Fe").contains("needs the amount of a reactant"));
}

#[test]
fn gas_fields() {
    let g = |t, p| calculate(&Input { equation: WATER, amounts: "5 L H2 at STP", gas_temperature: t, gas_pressure: p, ..Default::default() }).map(|_| ());
    assert!(g("0 °C", "1 bar").is_ok() && g("273.15 K", "1 atm").is_ok());
    for (t, p, m) in [
        ("25 °C", "", "says STP"), ("25", "", "Write 25 °C, 25 K"), ("warm", "", "could not be read"), ("-300 °C", "", "from 1 K"), ("25 R", "", "unknown unit"),
        ("", "1", "no unit"), ("", "0 atm", "from 0.000001"), ("", "-1 atm", "from 0.000001"), ("", "1 mPa", "unclear"), ("", "500 mpa", "unclear"), ("", "50 mpa", "unclear"), ("", "1 MPA", "unclear"), ("", "1 Mbar", "unclear"), ("", "1 013 hPa", "1013 or two numbers"), ("", "10-3 atm", "range or a lost superscript"), ("", "1,013 hPa", "could be 1013 or 1.013"), ("", "é", "could not be read"),
    ] {
        let e = g(t, p).unwrap_err();
        assert!(e.contains(m), "{t} {p}: {e}");
    }
    let a = full("H2 + O2 -> H2O(g)", "5 L H2", "", "150 °C", "1 atm");
    near(row(&a, "H2O(g)").change.liters.unwrap(), 5.0, 1e-9);
    assert!(a.notes[0].contains("read as a gas volume"));
}

#[test]
fn names_of_substances() {
    let a = run("C2H6O + O2 -> CO2 + H2O", "46 g C2H5OH");
    assert!(a.notes[0].contains("C2H5OH was taken as C2H6O"));
    let e = "Fe^3+ + SCN^- -> FeSCN^2+";
    for t in ["1 mol Fe3+", "1 mol Fe^3+", "1 mol Fe³⁺", "1 mol Fe{3+}"] {
        assert_eq!(limiting(&run(e, t)), ["Fe^3+"]);
    }
    near(grams(&run("CuSO4.5H2O -> CuSO4 + H2O", "249.677 g CuSO4·5H2O"), "CuSO4"), 159.602, 1e-6);
    // Faraday: 2 mol of electrons for 1 mol of copper
    let a = run("Cu^2+ + 2e^- -> Cu", "2 mol e^-");
    near(grams(&a, "Cu"), 63.546, 1e-9);
    assert!(row(&a, "e^-").change.grams.is_none());
    assert!(error("Cu^2+ + 2e^- -> Cu", "2 g e^-").contains("Enter them in mol"));
}

#[test]
fn readings_are_named() {
    let a = run("HCl(aq) + Mg(s) -> MgCl2(aq) + H2(g)", "10 g HCl");
    assert!(a.notes[0].contains("10 g is the mass of HCl itself, not of the solution"));
    let a = run("HCl(aq) + Mg(s) -> MgCl2(aq) + H2(g)", "500 mL of 2 M HCl");
    assert!(report(&a).contains("Start: 500 mL × 2 M = 36.458 g = 1 mol"));
    assert!(run("In + Cl2 -> InCl3", "10 g In").reactants[0].start.is_some());
}

#[test]
fn both_run_out_together() {
    let a = run(WATER, "4.032 g H2; 31.998 g O2");
    assert_eq!(limiting(&a), ["H2", "O2"]);
    assert!(report(&a).contains("H₂ and O₂ run out together"));
}

#[test]
fn full_report() {
    let a = full(WATER, "10 g H2; 100 g O2", "80 g", "", "");
    assert_eq!(report(&a), "\
Balanced equation: 2H₂ + O₂ → 2H₂O
(It was not balanced as entered. The balanced form is used.)

Limiting reagent: H₂

Percent yield of H₂O: 89.53 %
  Actual: 80 g = 4.44074 mol
  Theoretical: 89.3601 g = 4.96032 mol

Reactants
  H₂
    Start: 10 g = 4.96032 mol
    Used: all of it
  O₂
    Start: 100 g = 3.1252 mol
    Used: 79.3601 g = 2.48016 mol
    Left: 20.6399 g = 0.645037 mol

Products (theoretical yield)
  H₂O
    Formed: 89.3601 g = 4.96032 mol

Moles ÷ coefficient (the smallest limits)
  H₂: 4.96032 ÷ 2 = 2.48016
  O₂: 3.1252 ÷ 1 = 3.1252

Molar masses
  H₂: 2.016 g/mol
  O₂: 31.998 g/mol
  H₂O: 18.015 g/mol");
}

// A list number or a count before the amount is not part of the amount.
#[test]
fn numbers_with_a_space_are_not_joined() {
    for (equation, text, joined) in [
        (WATER, "1 100 g H2\n2 200 g O2", "1100"),
        (WATER, "1\u{a0}100 g H2", "1100"),
        ("Zn + HCl -> ZnCl2 + H2", "Zn 2 100 g", "2100"),
        ("Zn + HCl -> ZnCl2 + H2", "2 100 mL of 1 M HCl", "2100"),
        ("Zn + HCl -> ZnCl2 + H2", "3 650 mg HCl", "3650"),
        (WATER, "1 500 000 g H2", "1500000"),
        (WATER, "1 100.5 g H2", "1100.5"),
    ] {
        let e = error(equation, text);
        assert!(e.contains(&format!("could be the number {joined} or two numbers")) && e.contains("list number"), "{text}: {e}");
    }
    for text in ["1 50 g H2", "1. 100 g H2", "1000 100 g H2", "0 100 g H2", "1.5 100 g H2", "1,5 100 g H2", "1\t100 g H2"] {
        assert!(error(WATER, text).contains("has no unit"), "{text}");
    }
    let yielded = calculate(&Input { equation: WATER, amounts: "100 g H2", actual_yield: "1 100 g", ..Default::default() });
    assert!(yielded.unwrap_err().contains("1100 or two numbers"));
    // Following the advice: 200 / 31.998 × 2 × 18.015 = 225.2 g, by hand
    let a = run(WATER, "100 g H2\n200 g O2");
    assert_eq!(limiting(&a), ["O2"]);
    near(grams(&a, "H2O"), 225.2, 0.05);
    assert!(a.notes.is_empty(), "{:?}", a.notes);
}

// 1.5 × 10⁻³ = 0.0015 and 1,5 = 1.5 by definition.
#[test]
fn every_reading_that_is_not_literal_has_a_note() {
    for (text, mol, note) in [
        ("1.5 x 10-3 mol H2", 0.0015, "\"1.5 x 10-3\" was read as 0.0015, with -3 as the exponent of 10."),
        ("1.5 x 10+3 mol H2", 1500.0, "\"1.5 x 10+3\" was read as 1500, with 3 as the exponent of 10."),
        ("1,5 x 10−3 mol H2", 0.0015, "\"1,5 x 10−3\" was read as 0.0015, with a decimal comma, with -3 as the exponent of 10."),
        ("12,5 mol H2", 12.5, "\"12,5\" was read as 12.5, with a decimal comma."),
        ("1,234.5 mol H2", 1234.5, "\"1,234.5\" was read as 1234.5."),
        ("1,234,567 mol H2", 1234567.0, "\"1,234,567\" was read as 1234567."),
        ("1.234.567 mol H2", 1234567.0, "\"1.234.567\" was read as 1234567."),
        ("1'500 mol H2", 1500.0, "\"1'500\" was read as 1500."),
        ("1\u{2009}500 mol H2", 1500.0, "\"1\u{2009}500\" was read as 1500."),
    ] {
        let a = run(WATER, text);
        near(row(&a, "H2").start.unwrap().mol / mol, 1.0, 1e-12);
        assert_eq!(a.notes[0], note);
    }
    for text in ["1.5 x 10^-3 mol H2; 1 mol O2", "1.5×10⁻³ mol H2; 1 mol O2", "1.5e-3 mol H2; 1 mol O2", "1500 mol H2; 1 mol O2"] {
        assert!(run(WATER, text).notes.is_empty(), "{text}");
    }
    // The gas fields have the same rules. 22.41396954 / 1.5 = 14.94264636 (CODATA)
    let a = full(WATER, "1 L H2; 1 mol O2", "", "", "1,5 atm");
    near(a.gas.as_ref().unwrap().liters_per_mol, 14.94264636, 1e-7);
    assert_eq!(a.notes[0], "gas_pressure: \"1,5\" was read as 1.5, with a decimal comma.");
    let a = full(WATER, "1 L H2; 1 mol O2", "", "-5,5 °C", "1.5 x 10-1 atm");
    assert!(a.notes[0].contains("read as 5.5, with a decimal comma") && a.notes[1].contains("read as 0.15, with -1 as"), "{:?}", a.notes);
    assert!(a.gas.unwrap().text.starts_with("-5.5 °C and 0.15 atm"));
}

// SI brochure: m is milli (10⁻³), M is mega (10⁶). 1 MPa = 10 bar.
#[test]
fn pressure_units_with_other_capitals() {
    let v = |p| full(WATER, "1 L H2", "", "", p).gas.unwrap().liters_per_mol;
    near(v("1 MPa"), 2.271095464, 1e-8);
    for p in ["1 BAR", "1000 mBar", "100 KPA", "1000 hpa", "750.061683 MMHG", "750.061683 Torr", "1e5 Pa", "1 x 10^5 Pa"] {
        near(v(p), 22.71095464, 1e-6);
    }
    assert!(error(WATER, "5 L H2 2 MPa").contains("gas_pressure"));
}

// CIAAW, ciaaw.org/abridged-atomic-weights.htm (2024 values, read 2027-01-02): H to U.
const CIAAW_ABRIDGED: [(&str, &str); 84] = [
    ("H", "1.0080"), ("He", "4.0026"), ("Li", "6.94"), ("Be", "9.0122"), ("B", "10.81"), ("C", "12.011"), ("N", "14.007"), ("O", "15.999"),
    ("F", "18.998"), ("Ne", "20.180"), ("Na", "22.990"), ("Mg", "24.305"), ("Al", "26.982"), ("Si", "28.085"), ("P", "30.974"), ("S", "32.06"),
    ("Cl", "35.45"), ("Ar", "39.95"), ("K", "39.098"), ("Ca", "40.078"), ("Sc", "44.956"), ("Ti", "47.867"), ("V", "50.942"), ("Cr", "51.996"),
    ("Mn", "54.938"), ("Fe", "55.845"), ("Co", "58.933"), ("Ni", "58.693"), ("Cu", "63.546"), ("Zn", "65.38"), ("Ga", "69.723"), ("Ge", "72.630"),
    ("As", "74.922"), ("Se", "78.971"), ("Br", "79.904"), ("Kr", "83.798"), ("Rb", "85.468"), ("Sr", "87.62"), ("Y", "88.906"), ("Zr", "91.222"),
    ("Nb", "92.906"), ("Mo", "95.95"), ("Ru", "101.07"), ("Rh", "102.91"), ("Pd", "106.42"), ("Ag", "107.87"), ("Cd", "112.41"), ("In", "114.82"),
    ("Sn", "118.71"), ("Sb", "121.76"), ("Te", "127.60"), ("I", "126.90"), ("Xe", "131.29"), ("Cs", "132.91"), ("Ba", "137.33"), ("La", "138.91"),
    ("Ce", "140.12"), ("Pr", "140.91"), ("Nd", "144.24"), ("Sm", "150.36"), ("Eu", "151.96"), ("Gd", "157.25"), ("Tb", "158.93"), ("Dy", "162.50"),
    ("Ho", "164.93"), ("Er", "167.26"), ("Tm", "168.93"), ("Yb", "173.05"), ("Lu", "174.97"), ("Hf", "178.49"), ("Ta", "180.95"), ("W", "183.84"),
    ("Re", "186.21"), ("Os", "190.23"), ("Ir", "192.22"), ("Pt", "195.08"), ("Au", "196.97"), ("Hg", "200.59"), ("Tl", "204.38"), ("Pb", "207.2"),
    ("Bi", "208.98"), ("Th", "232.04"), ("Pa", "231.04"), ("U", "238.03"),
];

#[test]
fn atomic_weights_are_those_of_iupac() {
    for (symbol, weight) in CIAAW_ABRIDGED {
        let a = run(&format!("{symbol}(s) -> {symbol}(g)"), &format!("1 mol {symbol}(s)"));
        let decimals = weight.split('.').nth(1).unwrap().len() as i32;
        near(a.reactants[0].molar_mass.unwrap(), weight.parse().unwrap(), 0.5 * 10f64.powi(-decimals) + 1e-9);
        assert!(a.notes.is_empty(), "{symbol}");
    }
    // The other eight have none: ciaaw.org/radioactive-elements.htm, with the mass number of
    // the most stable isotope. Tc has two there, 97 and 98.
    for (symbol, number) in [("Tc", "98"), ("Pm", "145"), ("Po", "209"), ("At", "210"), ("Rn", "222"), ("Fr", "223"), ("Ra", "226"), ("Ac", "227")] {
        let a = run(&format!("{symbol}(s) -> {symbol}(g)"), &format!("1 mol {symbol}(s)"));
        assert_eq!(row(&a, &format!("{symbol}(s)")).molar_mass.unwrap().to_string(), number);
        assert!(a.notes[0].contains("No IUPAC standard atomic weight") && a.notes[0].ends_with(&format!("was used: {number} for {symbol}.")), "{:?}", a.notes);
    }
    let a = run("Tc + O2 -> TcO2", "1 mol Tc");
    assert_eq!(a.notes.iter().filter(|n| n.contains("98 for Tc")).count(), 1);
}

// 80 / 89.3601 = 89.5254 % and 0.5 / 89.3601 = 0.559534 %, by hand.
#[test]
fn percent_yield_has_the_documented_digits() {
    let y = |t| full(WATER, "10 g H2; 100 g O2", t, "", "").percent_yield.unwrap().percent;
    assert_eq!(y("80 g H2O"), 89.53);
    assert_eq!(y("0.5 g H2O"), 0.56);
    assert_eq!(y("0.05 g H2O"), 0.056);
    for text in [include_str!("../../page/content.md"), include_str!("../../src/lib.rs")] {
        assert!(text.contains("percent yield has two decimals, or three significant digits below 1"));
    }
}

#[test]
fn errors_name_the_cause() {
    for e in ["H2O -> H2O", "2H2O = 2H2O", "H2O(l) -> H2O(l)", "Fe^3+ -> Fe3+"] {
        let e = error(e, "1 g H2O");
        assert!(e.contains("is on both sides of the arrow") && e.contains("H2O(l) -> H2O(g)"), "{e}");
    }
    assert_eq!(limiting(&run("H2O(l) -> H2O(g)", "1 g H2O(l)")), ["H2O(l)"]);
    assert!(error("H2O -> H2O(g)", "1 g H2O").contains("after each of them in the equation"));
    let isomers = "CH3CH2OH -> CH3OCH3";
    assert!(error(isomers, "1 g C2H6O").contains("Write the formula exactly as in the equation"));
    assert_eq!(limiting(&run(isomers, "1 g CH3CH2OH")), ["CH3CH2OH"]);
    let zn = "Zn + HCl -> ZnCl2 + H2";
    for (equation, text, advice) in [
        (zn, "10gZn", "10 g Zn"), (zn, "5LH2", "5 L H2"), (zn, "0.5 L 2MHCl", "2 M HCl"), (zn, "10 mgZn", "10 mg Zn"), (zn, "2molHCl", "2 mol HCl"), (zn, "10gramsZn", "10 g Zn"),
        ("H2O(l) -> H2O(g)", "10gH2O(l)", "10 g H2O(l)"), (zn, "10gZn(s)", "10 g Zn(s)"),
    ] {
        let e = error(equation, text);
        assert!(e.contains("no space between the unit and the formula") && e.ends_with(&format!("Write {advice}.")), "{text}: {e}");
    }
    for (equation, text) in [(zn, "10 g Zn"), (zn, "5 L H2"), (zn, "0.5 L 2 M HCl"), ("H2O(l) -> H2O(g)", "10 g H2O(l)")] {
        run(equation, text);
    }
}

#[test]
fn steam_without_a_volume_gets_a_note() {
    let has = |a: &Answer| a.notes.iter().any(|n| n.contains("No gas volume is given for water"));
    assert!(has(&full("H2(g) + O2(g) -> H2O(g)", "10 L H2", "", "25 °C", "")));
    assert!(!has(&full("H2(g) + O2(g) -> H2O(g)", "10 L H2", "", "150 °C", "")));
    assert!(!has(&full("H2 + O2 -> H2O(l)", "10 L H2", "", "25 °C", "")));
}
