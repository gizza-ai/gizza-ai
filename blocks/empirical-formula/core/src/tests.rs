use super::*;

fn solve(text: &str, molar_mass: &str) -> Outcome {
    calculate(text, molar_mass, DEFAULT_TOLERANCE).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn error(text: &str) -> String {
    calculate(text, "", DEFAULT_TOLERANCE).expect_err(text)
}

fn mass_error(molar_mass: &str) -> String {
    calculate("C 40.0%, H 6.71%, O 53.28%", molar_mass, DEFAULT_TOLERANCE).expect_err(molar_mass)
}

/// The formula in the order entered, which is how books print it.
fn known(cases: &[(&str, &str)]) {
    for (text, formula) in cases {
        let o = solve(text, "");
        assert_eq!((o.formula_as_entered.as_str(), o.certain), (*formula, true), "{text}: {:?}", o.notes);
    }
}

fn known_molecular(cases: &[(&str, &str, &str, &str)]) {
    for (text, mass, empirical, molecular) in cases {
        let o = solve(text, mass);
        let m = o.molecular.unwrap_or_else(|| panic!("{text}: {:?}", o.notes));
        assert_eq!((o.formula_as_entered.as_str(), m.formula_as_entered.as_str(), o.certain), (*empirical, *molecular, true), "{text}");
    }
}

/// OpenStax Chemistry 2e, section 3.2: examples 3.11 and 3.12, "Check Your Learning".
#[test]
fn openstax_examples_empirical() {
    known(&[
        ("Fe 34.97 g, O 15.03 g", "Fe2O3"),
        ("N 0.130 g, O 0.370 g", "N2O5"),
        ("C 27.29%, O 72.71%", "CO2"),
        ("C 40.0%, H 6.71%, O 53.28%", "CH2O"),
    ]);
}

/// OpenStax Chemistry 2e, example 3.13 (nicotine) and its "Check Your Learning" (caffeine).
#[test]
fn openstax_examples_molecular() {
    known_molecular(&[
        ("C 74.02%, H 8.710%, N 17.27%", "162.3", "C5H7N", "C10H14N2"),
        ("C 49.47%, H 5.201%, N 28.84%, O 16.48%", "194.2", "C4H5N2O", "C8H10N4O2"),
    ]);
}

/// OpenStax Chemistry 2e, chapter 3, exercises 37, 39, 41 and 43, from its answer key.
#[test]
fn openstax_exercises() {
    known(&[("C 15.8%, S 84.2%", "CS2"), ("C 40.0%, H 6.7%, O 53.3%", "CH2O")]);
    known_molecular(&[
        ("C 92.3%, H rest", "78.1", "CH", "C6H6"),
        ("Mg 28.03%, Si 21.60%, H 1.16%, O 49.21%", "520.8", "Mg3Si2H3O8", "Mg6Si4H6O16"),
        // The answer key has C15H15N3.
        ("C 75.95%, N 17.72%, H 6.33%", "about 240", "C5NH5", "C15N3H15"),
    ]);
}

/// OpenStax Chemistry 2e, exercises 38, 40 and 42 name the substance or have no printed
/// answer. Expected here: the known formulas of dichloroethane, methyl methacrylate,
/// vinylidene chloride (C2H2Cl2), ethylene, styrene (C8H8) and acrylonitrile.
#[test]
fn openstax_named_substances() {
    known_molecular(&[("C 24.3%, H 4.1%, Cl rest", "99", "CH2Cl", "C2H4Cl2")]);
    known(&[
        ("C 59.9%, H 8.06%, O 32.0%", "C5H8O2"),
        ("C 24.8%, H 2.0%, Cl 73.1%", "CHCl"),
        ("C 92.3%, H 7.7%", "CH"),
        ("C 67.9%, H 5.70%, N 26.4%", "C3H3N"),
    ]);
}

/// omnicalculator.com/chemistry/empirical-formula prints CH2O, moles 3.33028, 6.64683 and
/// 3.33146, 30.026 g/mol, and C6H12O6 for 180.16 g/mol.
#[test]
fn printed_steps() {
    let o = solve("C 40.0%, H 6.7%, O 53.3%", "180.16");
    let moles: Vec<f64> = o.rows.iter().map(|r| round(r.moles, 6)).collect();
    assert_eq!(moles, [3.33028, 6.64683, 3.33146]);
    assert_eq!(number(o.mass), "30.026");
    assert_eq!(o.molecular.unwrap().formula, "C6H12O6");
}

/// Known formulas; the percentages are from an independent Python script with the atomic
/// weights of the shared table. Ratios of .5, .33, .67, .25 and .09.
#[test]
fn ratios_are_multiplied_not_rounded() {
    known(&[
        ("Al 52.93%, O 47.07%", "Al2O3"),
        ("Fe 72.36%, O 27.64%", "Fe3O4"),
        ("C 81.71%, H 18.29%", "C3H8"),
        ("C 60.00%, H 4.48%, O 35.53%", "C9H8O4"),
        ("P 43.64%, O 56.36%", "P2O5"),
        ("C 82.66%, H 17.34%", "C2H5"),
        ("U 84.80%, O 15.20%", "U3O8"),
        ("C 42.11%, H 6.48%, O 51.41%", "C12H22O11"),
        ("C 83.87%, H 11.99%, O 4.14%", "C27H46O"),
    ]);
    assert_eq!(solve("Fe 72.36%, O 27.64%", "").multiplier, 3);
}

/// Neither everything nor nothing may be accepted.
#[test]
fn tolerance() {
    let burnt = |t: f64| calculate("Mg 2.43 g, O 1.50 g", "", t);
    let e = burnt(DEFAULT_TOLERANCE).unwrap_err();
    assert!(e.contains("Mg 1.066, O 1") && e.contains("MgO (off by 1.5 percentage points)") && e.contains("tolerance"), "{e}");
    assert_eq!(burnt(2.0).unwrap().formula, "MgO");
    // More digits allow the odd formula, and the note names the simple one.
    let o = solve("Mg 2.432 g, O 1.501 g", "");
    assert_eq!((o.formula.as_str(), o.certain), ("Mg16O15", false));
    assert!(o.notes[0].contains("MgO differs by 1.5 percentage points") && o.alternatives[0] == "MgO", "{:?}", o.notes);
    for t in [0.0, -1.0, 5.01, f64::NAN, f64::INFINITY] {
        assert!(calculate("C 1 g", "", t).unwrap_err().contains("tolerance must be from 0.1 to 5"));
    }
    // Ratio 1.3: not 1 and not 1.5.
    assert!(error("Cr 0.5 g, O 0.2 g").contains("Cr 1, O 1.3"));
    assert!(error("U 1 g, H 1e-9 g").contains("No formula with up to 250 atoms"));
}

/// The ratios are m ÷ M of one element over that of the other, from a separate script with
/// the IUPAC abridged weights U 238.03, Au 196.97, C 12.011 and H 1.008.
#[test]
fn a_trace_is_not_rounded_up_to_an_atom() {
    let extreme = "U 999999999999 g, H 1e-12 g";
    // 239.038 g/mol is UH: it was reported as certain. 1e6 gave a list with HU as "closest".
    for (text, mass, tolerance, ratio) in [
        (extreme, "1e6", 5.0, "4.235e21 atoms of U for each atom of H"),
        (extreme, "239", 5.0, "4.235e21 atoms of U for each atom of H"),
        (extreme, "3571", 0.4, "4.235e21 atoms of U for each atom of H"),
        (extreme, "", 0.1, "4.235e21 atoms of U for each atom of H"),
        ("U 1 g, H 1e-9 g", "239", 5.0, "atoms of U for each atom of H"),
        ("Au 99 g, H 1 g, C 0.001 g", "", 5.0, "atoms of H for each atom of C"),
        // Benzene with a trace of nitrogen: 92.0 / 12.011 over 0.3 / 14.007.
        ("C 92.0%, H 7.7%, N 0.3%", "78.1", 5.0, "357.6 atoms of C for each atom of N"),
    ] {
        let e = calculate(text, mass, tolerance).expect_err(text);
        assert!(e.contains(ratio) && e.contains("only an impurity"), "{text}: {e}");
        assert!(!e.contains("Closest") && !e.contains("tolerance") && !e.contains("percentage points"), "{text}: {e}");
    }
}

/// One heavy atom in a large molecule is no trace. Vitamin B12 (C63H88CoN14O14P, 1355.4) and
/// chlorophyll a (C55H72MgN4O5, 893.5): formulas and molar masses from PubChem.
#[test]
fn a_single_atom_in_a_large_molecule_is_kept() {
    for (text, mass, formula) in [
        ("C 55.83%, H 6.54%, Co 4.35%, N 14.47%, O 16.53%, P 2.29%", "1355.4", "C63H88CoN14O14P"),
        ("C 73.93%, H 8.12%, Mg 2.72%, N 6.27%, O 8.95%", "893.5", "C55H72MgN4O5"),
        ("C 73.9%, H 8.1%, Mg 2.7%, N 6.3%, O 9.0%", "893.5", "C55H72MgN4O5"),
    ] {
        assert_eq!(solve(text, mass).molecular.map(|m| m.formula).as_deref(), Some(formula), "{text}");
    }
}

/// Errors do not advise what cannot help, or what was already done.
#[test]
fn advice_in_errors_is_true() {
    let advice = "a larger tolerance (up to 5) prefers simpler formulas";
    // Works with a larger tolerance, as the message says.
    let burnt = "Mg 2.43 g, O 1.50 g";
    assert!(error(burnt).contains(advice));
    assert_eq!(calculate(burnt, "", 5.0).unwrap().formula, "MgO");
    // 8.31 atoms of C for each H: no tolerance settles it.
    for t in [0.4, 5.0] {
        let e = calculate("C 99%, H 1%", "", t).unwrap_err();
        assert!(e.contains("C 8.308, H 1") && e.contains("add the molar mass") && !e.contains(advice), "{e}");
    }
    let e = calculate("C 99%, H 1%", "50", 0.4).unwrap_err();
    assert!(e.contains("molar mass does not settle it either") && !e.contains("add the molar mass"), "{e}");
}

/// The limits at once: 20 elements by name, each twice. The masses
/// are the atomic weights, so by definition there is 1 mol and thus 1 atom of each.
#[test]
fn slowest_input_is_accepted() {
    let text = "Uranium (Uranium) 238.03 g, Protactinium (Protactinium) 231.04 g, Thorium (Thorium) 232.04 g, Bismuth (Bismuth) 208.98 g, Lead (Lead) 207.2 g, Thallium (Thallium) 204.38 g, Mercury (Mercury) 200.59 g, Gold (Gold) 196.97 g, Platinum (Platinum) 195.08 g, Iridium (Iridium) 192.22 g, Osmium (Osmium) 190.23 g, Rhenium (Rhenium) 186.21 g, Tungsten (Tungsten) 183.84 g, Tantalum (Tantalum) 180.95 g, Hafnium (Hafnium) 178.49 g, Lutetium (Lutetium) 174.97 g, Ytterbium (Ytterbium) 173.05 g, Thulium (Thulium) 168.93 g, Erbium (Erbium) 167.26 g, Holmium (Holmium) 164.93 g";
    assert!(text.chars().count() <= MAX_CHARS);
    let o = solve(text, "3875.39");
    assert_eq!((o.rows.len(), o.multiplier), (MAX_ELEMENTS, 1));
    assert!(o.rows.iter().all(|r| r.atoms == 1), "{:?}", o.rows);
    assert_eq!(o.molecular.map(|m| m.multiple), Some(1));
}

#[test]
fn few_digits_are_uncertain() {
    for (text, formula, note) in [
        ("Cu 4 g, O 1 g", "CuO", "so few digits"),
        ("Fe 1 g, O 0.43 g", "Fe2O3", "only if your numbers are more accurate"),
        ("C 45%, H 5%, O 50%", "C6H8O5", "The digits entered also allow"),
        // Pentacene, C22H14, has 94.93 % C and 5.07 % H.
        ("C 94.9%, H 5.1%", "C3H2", "The digits entered also allow C11H7"),
        ("Mg 3 g, O 2 g", "MgO", "so few digits"),
        // OpenStax Chemistry 2e, exercise 42 (ethylene): H / C is 1.94, but may be 1.86 to 2.02.
        ("C 86%, H 14%", "CH2", "so few digits"),
        // Pentane has 83.24 % C, and hexane, C3H7, 83.63 %.
        ("C 83.40%, H 16.60%", "C5H12", "C3H7 would also be within 0.4"),
        ("C 42.1%, H 6.48%, O 51.4%", "C12H22O11", "The digits entered also allow"),
        // Often printed like this, with atomic weights of 12, 1 and 16.
        ("C 42.1%, H 6.4%, O 51.5%", "C12H22O11", "The digits entered also allow"),
        ("C 91.25%, H 8.75%", "C7H8", "would also be within 0.4"),
    ] {
        let o = solve(text, "");
        assert_eq!((o.formula.as_str(), o.certain), (formula, false), "{text}");
        assert!(o.notes[0].starts_with("Not certain") && o.notes[0].contains(note), "{text}: {:?}", o.notes);
    }
    // The molar mass settles it: KH2PO4, cholesterol, nitroglycerin, ascorbic acid.
    for (text, mass, molecular) in [
        ("K 29%, H 1%, P 23%, O 47%", "136.1", "H2KO4P"),
        ("C 84%, H 12%, O 4%", "386.7", "C27H46O"),
        ("C 16%, H 2%, N 19%, O 63%", "227.1", "C3H5N3O9"),
        ("C 41%, H 5%, O 54%", "176.1", "C6H8O6"),
    ] {
        let o = solve(text, mass);
        assert_eq!((o.molecular.unwrap().formula.as_str(), o.certain), (molecular, true), "{text}");
        assert!(o.notes[0].contains("matches the molar mass"), "{:?}", o.notes);
    }
}

#[test]
fn molar_mass_that_does_not_fit() {
    let o = solve("C 40.0%, H 6.7%, O 53.3%", "45");
    assert!(o.molecular.is_none() && !o.certain);
    assert!(o.notes.iter().any(|n| n.contains("45 g/mol ÷ 30.026 g/mol = 1.499") && n.contains("60.052 g/mol for C2H4O2")), "{:?}", o.notes);
    let o = solve("C 60.3%, H 4.7%, O 35.0%", "180.2");
    assert!(o.molecular.is_none() && o.notes.iter().any(|n| n.contains("C9H8O4 matches the molar mass but differs by 0.52")), "{:?}", o.notes);
    let o = solve("C 40.0%, H 6.7%, O 53.3%", "178");
    assert_eq!(o.molecular.unwrap().formula, "C6H12O6");
    assert!(o.notes[0].contains("differs by 1.2 %"), "{:?}", o.notes);
}

#[test]
fn hill_order() {
    for (text, hill, entered) in [
        ("Na 39.34%, Cl 60.66%", "ClNa", "NaCl"),
        ("H 2.06%, S 32.69%, O 65.25%", "H2O4S", "H2SO4"),
        ("O 53.28%, H 6.71%, C 40.0%", "CH2O", "OH2C"),
    ] {
        let o = solve(text, "");
        assert_eq!((o.formula.as_str(), o.formula_as_entered.as_str()), (hill, entered), "{text}");
    }
    assert_eq!(hill(&["Cl", "Br", "H", "C"], &[1, 1, 2, 1]), "CH2BrCl");
    assert_eq!(hill(&["Cl", "H"], &[1, 1]), "ClH");
}

/// The percentages of 1,2-dichloroethane in many textbooks, 98.96 g/mol: C2H4Cl2.
#[test]
fn dichloroethane() {
    known_molecular(&[("Cl 71.65%, C 24.27%, H 4.07%", "98.96", "ClCH2", "Cl2C2H4")]);
}

/// All of these mean CH2O.
#[test]
fn ways_to_write_it() {
    for text in [
        "C 40.0% H 6.7% O 53.3%",
        "40.0% C, 6.7% H, 53.3% O",
        "C: 40.0 %; H: 6.7 %; O: 53.3 %",
        "C=40.0%, H=6.7%, O=53.3%",
        "C40.0%H6.7%O53.3%",
        "C - 40.0%, H - 6.7%, O - 53.3%",
        "C,40.0\nH,6.7\nO,53.3",
        "C\t40.0\r\nH\t6.7\r\nO\t53.3\r\n",
        "C\n40.0\nH\n6.7\nO\n53.3",
        "Carbon 40.0%, HYDROGEN 6.7%, oxygen 53.3%",
        "40.0% carbon, 6.7% hydrogen, and 53.3% oxygen.",
        "Carbon (C): 40.0%, Hydrogen (H): 6.7%, Oxygen (O): 53.3%",
        "C 40.0 wt%, H 6.7 % w/w, O 53.3 % by mass",
        "C 40.0 percent, H 6.7 percent, O 53.3 percent",
        "C 40.0%, H 6.7%, O rest",
        "C 40.0%, H 6.7%, remainder O",
        "C 4.00 g, H 0.67 g, O 5.33 g",
        "C 4.00e-3 kg, H 670 mg, O 5.33 grams",
        "4.00 g of C, 0.67 g of H, 5.33 g of O",
        "| C | 40.0% |\n| H | 6.7% |\n| O | 53.3% |",
        "c 40.0%, h 6.7%, o 53.3%",
        "C 40.0%, H 6.7%, O 53.3%, N 0%",
    ] {
        assert_eq!(solve(text, "").formula, "CH2O", "{text}");
    }
}

/// Inputs that a person can mean in two ways and that are refused.
#[test]
fn ambiguous_input_is_rejected() {
    for (text, message) in [
        ("CO 27.3%, O 72.7%", "could be Co (cobalt) or the two elements C (carbon) and O (oxygen)"),
        ("co 27.3%, O 72.7%", "could be Co (cobalt)"),
        ("SN 78.8%, O 21.2%", "could be Sn (tin)"),
        ("NI 1 g", "could be Ni (nickel)"),
        ("Fe 1,500 mg, O 645 mg", "1,500 could be 1500 or 1.500"),
        ("C 92.3%", "7.7 % is missing"),
        ("C 40.0%, H 6.7%", "it is not assumed"),
        ("Fe 34.97, O 15.03", "Write % after percentages by mass, or g after masses"),
        ("Fe 34.97 g, O 15.03", "There is no unit for O"),
        ("C 40.0%, H 6.7 g", "are mixed"),
        ("O2 53.3%, C 40.0%, H 6.7%", "For O2 or N2 write O or N"),
        ("C40 H6.7 O53.3", "\"C40\" looks like a formula"),
        ("C6H12O6", "\"C6H12O6\" looks like a formula"),
        ("C₆H₁₂O₆", "\"C6H12O6\" looks like a formula"),
        ("CO2 3.14 g, H2O 1.29 g", "combustion analysis"),
        ("C 40 mol%, H 60 mol%", "atomic percent"),
        ("C 1 mol, H 2 mol", "Amounts in mol"),
        ("C -40%, H 6.7%", "minus sign or a dash"),
        ("C 39-41%, H 6.7%", "minus sign or a dash"),
        ("Fe 1 500 mg, O 645 mg", "\"1 500\" is two numbers"),
        ("1. C 40.0%\n2. H 6.7%\n3. O 53.3%", "There is no element for \"40.0\""),
        ("C 20%, C 20%, H 6.7%, O 53.3%", "entered twice"),
        ("C 5 G", "small letters"),
    ] {
        let e = error(text);
        assert!(e.contains(message), "{text}: {e}");
    }
    assert!(mass_error("1,802").contains("1802 or 1.802"));
}

/// Inputs with two readings that are read the usual way, and the result says so.
#[test]
fn chosen_reading_is_noted() {
    for (text, note) in [
        ("C 40,0%, H 6,7%, O 53,3%", "40,0 was read as 40.0."),
        ("Fe 1,500.5 mg, O 645.0 mg", "1,500.5 was read as 1500.5."),
        ("C 40.0, H 6.7, O 53.3", "read as percent by mass"),
        ("NA 39.34%, CL 60.66%", "CL was read as Cl (chlorine)."),
        ("C 40.0%, H 6.7%, O rest", "O was taken as the rest, 53.3 %."),
        ("C 40.0%, H 6.7%, O 53.3%, N 0.0%", "N is 0 and was left out."),
        ("C 39.7%, H 6.65%, O 52.9%", "add up to 99.25 %, not 100 %. If an element is missing"),
        ("Tc 75.4%, O 24.6%", "Tc has no standard atomic weight"),
    ] {
        let o = solve(text, "");
        assert!(o.notes.iter().any(|n| n.contains(note)), "{text}: {:?}", o.notes);
    }
    assert!(solve("C 40.0%, H 6.7%, O 53.3%", "180,16").notes[0].contains("180,16 was read as 180.16"));
    // Cobalt is named in the result.
    assert_eq!(solve("Co 78.65%, O 21.35%", "").rows[0].name, "cobalt");
}

#[test]
fn sums() {
    assert!(solve("C 40.2%, H 6.7%, O 53.6%", "").notes.is_empty());
    assert!(solve("C 40.3%, H 6.7%, O 53.6%", "").notes[0].contains("100.6 %"));
    assert!(error("C 40.4%, H 6.8%, O 53.9%").contains("1.1 % too much"));
    assert!(error("C 40.0%, H 6.0%, O 52.9%").contains("1.1 % is missing"));
    assert!(solve("C 40.0%, H 6.3%, O 52.7%", "").notes.iter().any(|n| n.contains("99 %")));
    assert!(error("C 60%, H 40%, O rest").contains("Nothing is left for O"));
    assert!(error("C 60%, H rest, O rest").contains("Only one"));
    assert!(error("C 60 g, O rest").contains("only with percentages"));
    assert!(error("C 140%").contains("cannot be above 100"));
}

#[test]
fn hostile_input() {
    for text in ["", "  \n", ",", ".", "%", "g", "rest", "é 5%", "😀", "C", "5", "C %", "C 5 5", "C 0%", "C 1e999 g", "C 1e-30 g", "C 1..2 g", "C 1/2 g", "C ±1 g", "w/", "C 5% w/v", "Pu 1 g", "D 1 g", "C 1e+ g", "İ 5 g", "ǆ 5 g", "Ω₂ 5", "C5", "(", "\u{0}"] {
        let e = error(text);
        assert!(!e.is_empty() && e.chars().count() < 700, "{text}: {e}");
    }
    for (long, message) in [("C 1 g ".repeat(1000), "too long"), ("9".repeat(2000), "too many digits"), ("é".repeat(2000), "not an element"), ("C 1% ".repeat(300), "entered twice")] {
        assert!(error(&long).contains(message));
    }
    let many: String = "H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc".split(' ').map(|s| format!("{s} 1 g ")).collect();
    assert!(error(&many).contains("at most 20 elements"));
    for mass in ["abc", "-5", "0", "0.5", "1e7", "C6H12O6", "100-200", "é", "18 g", "5 mol", "9e99999999999"] {
        assert!(mass_error(mass).contains("molar_mass"), "{mass}");
    }
    assert_eq!(solve("S 100%", "256.5").molecular.unwrap().formula, "S8");
}

#[test]
fn report() {
    // OpenStax Chemistry 2e, exercise 41, chrysotile.
    assert_eq!(
        solve("Mg 28.03%, Si 21.60%, H 1.16%, O 49.21%", "520.8").report(),
        "Empirical formula: H3Mg3O8Si2 (Hill order), or Mg3Si2H3O8 in your order
Molecular formula: H6Mg6O16Si4 (Hill order), or Mg6Si4H6O16 in your order

Empirical formula mass: 260.101 g/mol
Molar mass ÷ this: 2.002, so 2 × the empirical formula (520.202 g/mol)

Elements: magnesium, silicon, hydrogen, oxygen

Moles in 100 g and their ratio
   Moles    Ratio   × 2     Atoms
Mg 1.1533   1.500   2.999   3
Si 0.76909  1.000   2.000   2
H  1.1508   1.496   2.993   3
O  3.0758   3.999   7.999   8

Check: percent by mass
   Entered  Formula  Difference
Mg 28.03    28.03    0.00
Si 21.60    21.60    0.00
H  1.16     1.16     0.00
O  49.21    49.21    0.00
Sum of the percentages entered: 100 %"
    );
}

/// Formula, molecular formula, certain and the other formulas named.
fn found(text: &str, molar_mass: &str) -> (String, Option<String>, bool, Vec<String>) {
    let o = solve(text, molar_mass);
    (o.formula, o.molecular.map(|m| m.formula), o.certain, o.alternatives)
}

/// LSD, C20H25N3O, 323.44 g/mol, and CuSO4 with 5 H2O, 249.68 g/mol (formulas and masses from
/// PubChem) with errors below 0.3 points. One atom of H more or less fits the percentages
/// better, but not the molar mass.
#[test]
fn molar_mass_decides_between_formulas() {
    for (text, mass, formula) in [
        ("C 74.29%, H 7.49%, N 12.96%, O 4.92%", "323.44", "C20H25N3O"),
        ("Cu 25.19%, H 4.30%, S 12.89%, O 57.58%", "249.68", "CuH10O9S"),
        // Taken as measured with 0.29 points of error: cocaine, 303.35 g/mol.
        ("C 67.32%, H 7.27%, N 4.59%, O 21.30%", "303.35", "C17H21NO4"),
    ] {
        assert_eq!(found(text, mass), (formula.into(), Some(formula.into()), true, vec![]), "{text}");
    }
}

/// Measured percentages with errors below 0.3 points. The true formulas are cocaine, chloroform,
/// phosphoric acid and progesterone.
#[test]
fn measured_percentages_are_not_taken_as_exact() {
    for (text, truth) in [
        ("C 67.32%, H 7.27%, N 4.59%, O 21.30%", "C17H21NO4"),
        ("C 9.98%, H 0.63%, Cl 88.87%", "CHCl3"),
        ("H 3.30%, P 31.50%, O 65.24%", "H3O4P"),
        ("C 80.20%, H 9.70%, O 10.10%", "C21H30O2"),
    ] {
        let (formula, _, certain, others) = found(text, "");
        assert!(formula == truth || (!certain && others.iter().any(|o| o == truth)), "{text}: {formula} {certain} {others:?}");
    }
    // The simple formulas win at the default tolerance.
    assert_eq!(found("C 9.98%, H 0.63%, Cl 88.87%", "").0, "CHCl3");
    assert_eq!(found("H 3.30%, P 31.50%, O 65.24%", "").0, "H3O4P");
}

/// 158 compounds from a separate script, see the head of the file.
#[test]
fn known_compounds() {
    let (mut silent, mut doubted) = (Vec::new(), 0);
    for line in include_str!("known_compounds.tsv").lines().filter(|l| !l.starts_with('#')) {
        let [molecular, empirical, mass, exact, measured] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("{line}") };
        for text in [exact, measured] {
            let (formula, whole, certain, _) = found(text, mass);
            assert_eq!((formula.as_str(), whole.as_deref(), certain), (empirical, Some(molecular), true), "{text} {mass}");
        }
        let o = solve(exact, "");
        assert_eq!(o.formula, empirical, "{exact}");
        doubted += u32::from(!o.certain);
        if let Ok(o) = calculate(measured, "", DEFAULT_TOLERANCE) {
            if o.certain && o.formula != empirical {
                silent.push(format!("{molecular} {measured} -> {}", o.formula));
            }
        }
    }
    assert!(doubted <= 4, "{doubted} exact compositions are not certain");
    // An error can turn the numbers of one compound into exactly those of another.
    assert!(silent.len() <= 1, "{silent:?}");
}

/// A formula never differs by more than the tolerance, unless the digits typed are coarser.
#[test]
fn tolerance_is_a_limit_and_enough() {
    // CHCl3 has 10.06 % C, 0.84 % H and 89.09 % Cl: 0.24 and 0.44 points off.
    let at = |text: &str, t: f64| calculate(text, "119.37", t).map(|o| o.formula);
    assert_eq!(at("C 9.98%, H 0.63%, Cl 88.87%", 0.4).as_deref(), Ok("CHCl3"));
    assert_ne!(at("C 9.62%, H 0.63%, Cl 89.70%", 0.4).as_deref(), Ok("CHCl3"));
    assert_eq!(at("C 9.62%, H 0.63%, Cl 89.70%", 0.7).as_deref(), Ok("CHCl3"));
}

/// H2O is 18.015 g/mol and CH2 14.027 g/mol, so 18000 g/mol are 999.2 and 28000 are 1996.2 units.
#[test]
fn large_molecules() {
    for (text, mass, molecular, certain, note) in [
        ("H 11.19%, O 88.81%", "18 kg/mol", "H1998O999", false, "972 to 1026 are possible"),
        ("H 11.19%, O 88.81%", "1e3", "H112O56", false, "56 is the closest number of units"),
        ("H 11.19%, O 88.81%", "1000000", "H111018O55509", false, "55509 is the closest number of units"),
        ("C 85.63%, H 14.37%", "28 kDa", "C1996H3992", false, "1996 is the closest number of units"),
        ("S 100%", "1000", "S31", false, "30 to 32 are possible"),
        ("H 11.19%, O 88.81%", "18015.3", "H2000O1000", true, ""),
    ] {
        let o = solve(text, mass);
        assert_eq!((o.molecular.unwrap().formula.as_str(), o.certain), (molecular, certain), "{mass}");
        // It said that H2O matches but needs a larger tolerance.
        assert!(o.notes.iter().all(|n| !n.contains("tolerance")) && o.notes.concat().contains(note), "{mass}: {:?}", o.notes);
    }
}

/// CH2O is 30.026 g/mol, 6 of them 180.156.
#[test]
fn rough_molar_mass() {
    for (mass, certain, note) in [("183", false, "Not certain, check the molar mass or the composition"), ("178", true, "differs by 1.2 %"), ("180.2", true, "")] {
        let o = solve("C 40.0%, H 6.71%, O 53.28%", mass);
        assert_eq!((o.molecular.unwrap().formula.as_str(), o.certain), ("C6H12O6", certain), "{mass}");
        assert!(o.notes.concat().contains(note), "{mass}: {:?}", o.notes);
    }
    // 1.1 units: it was accepted as CH2O.
    assert!(solve("C 40.0%, H 6.71%, O 53.28%", "33").molecular.is_none());
}

/// The hint names another formula, and following it works.
#[test]
fn hint_for_the_tolerance_is_true() {
    // Aspirin, 180.16 g/mol, has 60.00 % C, 4.48 % H and 35.52 % O.
    let text = "C 60.3%, H 4.7%, O 35.0%";
    let o = solve(text, "180.2");
    assert!(o.formula != "C9H8O4" && o.notes[0].contains("C9H8O4 matches the molar mass") && o.notes[0].contains("set the tolerance to 0.6"), "{:?}", o.notes);
    assert_eq!(calculate(text, "180.2", 0.6).unwrap().molecular.unwrap().formula, "C9H8O4");
}

/// Percentages without decimals can be off by 0.5 points. The formula is right only by luck.
#[test]
fn whole_percentages_are_not_certain() {
    for (text, formula) in [("Tc 50%, O rest", "O6Tc"), ("C 60%, O rest", "C2O"), ("Mg 60%, O 40%", "MgO"), ("C 40%, H 7%, O 53%", "CH2O")] {
        let o = solve(text, "");
        assert_eq!((o.formula.as_str(), o.certain), (formula, false), "{text}");
        assert!(o.notes[0].contains("so few digits"), "{text}: {:?}", o.notes);
    }
    // With the molar mass of glucose from PubChem.
    assert!(solve("C 40%, H 7%, O 53%", "180.16").certain);
}

/// 40.57 g ÷ 0.25 mol = 162.28 g/mol. Mg is magnesium, mg are milligrams.
#[test]
fn unit_errors_say_what_to_write() {
    for text in ["C 40.0 Mg, H 6.71 Mg, O 53.28 Mg", "C 40.0 Mg H 6.71 mg", "Mg 5 Mg, O 3 Mg", "Fe 5 MG"] {
        let e = error(text);
        assert!(e.contains("is magnesium. For milligrams write mg in small letters"), "{text}: {e}");
    }
    for text in ["O 39.69 Mg 60.31", "O 39.69, Mg 60.31", "O,39.69\nMg,60.31", "39.69 O 60.31 Mg", "O 39.69 Mg rest", "O 39.69 Mg (magnesium) 60.31"] {
        assert_eq!(solve(text, "").formula, "MgO", "{text}");
    }
    for mass in ["40.57 g for 0.25 mol", "0.25 mol = 40.57 g", "40.57 g/0.25 mol", "40570 mg per 250 mmol"] {
        let e = mass_error(mass);
        assert!(e.contains("Divide the mass by the amount") && e.contains("= 162.3 g/mol"), "{mass}: {e}");
    }
    for mass in ["5 g for 0 mol", "0 g for 1 mol", "g mol", "1e30 kg for 1e-30 mol", "9 g 9,99,9 mol"] {
        assert!(mass_error(mass).contains("molar_mass"), "{mass}");
    }
}

/// Follows the advice in the error for an isotope: the factor for the mass, then g.
fn converted(error: &str, percent: f64) -> f64 {
    let (_, after) = error.split_once("multiply its mass by ").expect(error);
    percent * after.split(' ').next().and_then(|f| f.parse::<f64>().ok()).expect(error)
}

/// The message said "For deuterium, enter hydrogen", which made H4O of heavy water, D2O.
/// Percentages from the formula with the atomic masses of NIST, D 2.0141, T 3.0160 and
/// C-13 13.0034, and O 15.999: D2O has 20.11 % D, T2O 27.38 % T, and CO2 of C-13 28.90 % C.
#[test]
fn isotopes_are_refused_with_advice_that_works() {
    for (names, percent, other, symbol, formula) in [
        (&["D", "d", "deuterium", "Deuterium", "2H", "²H", "^2H", "H-2", "hydrogen-2"][..], 20.11, 79.89, "H", "H2O"),
        (&["T", "t", "tritium", "3H", "³H", "H-3"][..], 27.38, 72.62, "H", "H2O"),
        (&["13C", "¹³C", "C-13", "carbon-13"][..], 28.90, 71.10, "C", "CO2"),
    ] {
        for name in names {
            let e = error(&format!("{name} {percent}%, O {other}%"));
            assert!(e.starts_with(name) && e.contains("is a single isotope, which is not supported") && e.contains("the formula would be wrong"), "{name}: {e}");
            let o = solve(&format!("{symbol} {:.2} g, O {other} g", converted(&e, percent)), "");
            assert_eq!((o.formula.as_str(), o.certain), (formula, true), "{name}");
        }
    }
    assert!(error("protium 11.19%, O 88.81%").contains("is ordinary hydrogen. Enter H"));
    // Numbers that are no mass numbers keep their own messages.
    for (text, message) in [("C-40%, H-6.7%, O-53.3%", "minus sign or a dash"), ("C 39-41%, H 6.7%", "minus sign or a dash"), ("40Mg 53.3% O", "6.7 % is missing"), ("Fe 5 t, O 2 t", "\"5 t\" is not a percentage")] {
        let e = error(text);
        assert!(e.contains(message) && !e.contains("isotope"), "{text}: {e}");
    }
    assert_eq!(solve("40.0C 6.7H 53.3O", "").formula, "CH2O");
}

/// They got the message for unknown words; only formulas with digits were recognized.
#[test]
fn formulas_without_digits_are_named() {
    for (text, elements) in [
        ("NaCl 39.34 60.66", "write Na and Cl separately"),
        ("39.34% NaCl", "write Na and Cl separately"),
        ("NaCl39.34%", "write Na and Cl separately"),
        ("NaOH 100%", "write Na, O and H separately"),
        ("NO 46.7%", "write N and O separately"),
        ("CHCl 5%", "write C, H and Cl separately"),
        ("DCl 5%", "write D and Cl separately"),
    ] {
        let e = error(text);
        assert!(e.contains("looks like a formula") && e.contains(elements), "{text}: {e}");
    }
    for word in ["Oh", "Water", "nacl", "X", "NAX"] {
        assert!(error(&format!("{word} 5%")).contains("is not an element symbol or name"), "{word}");
    }
}

/// Nonane, hexacontane, nitroglycerin and C7H12 (formulas from PubChem) with errors below 0.3
/// points. The results C4H9, CH2, C2H3N2O6 and C4H7 were certain. C4H9, C2H3N2O6 and C4H7 have an
/// odd number of bonds, so their molecules are at least twice as large.
#[test]
fn neighbours_in_a_series_are_named() {
    for (text, truth) in [
        ("C 84.08%, H 15.88%", "C9H20"),
        ("C 15.87%, H 2.04%, N 18.57%, O 63.60%", "C3H5N3O9"),
        ("C 87.19%, H 12.81%", "C7H12"),
    ] {
        let (formula, _, certain, others) = found(text, "");
        assert!(formula == truth || (!certain && others.iter().any(|o| o == truth)), "{text}: {formula} {certain} {others:?}");
    }
    // Alkanes of this length differ by 0.01 points, too little to name the right one.
    let (formula, _, certain, others) = found("C 85.27%, H 14.57%", "");
    assert!(!certain && formula == "CH2" && others.iter().any(|o| o.starts_with("C2")), "{others:?}");
    for (text, mass, molecular) in [("C 84.08%, H 15.88%", "128.25", "C9H20"), ("C 85.27%, H 14.57%", "843.6", "C60H122"), ("C 87.19%, H 12.81%", "96.17", "C7H12")] {
        let (_, whole, certain, _) = found(text, mass);
        assert_eq!((whole.as_deref(), certain), (Some(molecular), true), "{text}");
    }
    // Calculated percentages of cyclohexane, octane and pentane are certain.
    known(&[("C 85.63%, H 14.37%", "CH2"), ("C 84.12%, H 15.88%", "C4H9"), ("C 83.24%, H 16.76%", "C5H12")]);
    // n atoms of C bind at most 2n + 2 of H: C11H26, C8H19 and C27H64 were named here.
    for text in ["C 83.40%, H 16.60%", "C 83.33%, H 16.67%", "C 83.30%, H 16.65%"] {
        let (formula, _, _, others) = found(text, "");
        assert_eq!(formula, "C5H12", "{text}");
        for other in &others {
            let (c, h) = other[1..].split_once('H').unwrap();
            let count = |n: &str| if n.is_empty() { 1 } else { n.parse::<u32>().unwrap() };
            assert!(count(h) <= 2 * count(c) + 2, "{text}: {other}");
        }
    }
}

/// Measured data of 222 compounds, a third of them hydrocarbons. See the head of the file.
#[test]
fn measured_compounds_are_not_falsely_certain() {
    let (mut silent, mut right) = (Vec::new(), 0);
    let lines: Vec<&str> = include_str!("measured_compounds.tsv").lines().filter(|l| !l.starts_with('#')).collect();
    for line in &lines {
        let [_, empirical, mass, text] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("{line}") };
        for (mass, may_be_wrong) in [("", true), (mass, false)] {
            let Ok(o) = calculate(text, mass, DEFAULT_TOLERANCE) else { continue };
            right += u32::from(o.certain && o.formula == empirical && may_be_wrong);
            if o.certain && o.formula != empirical {
                assert!(may_be_wrong, "{line} -> {}", o.formula);
                silent.push(format!("{line} -> {}", o.formula));
            }
        }
    }
    println!("{} compounds, {right} right and certain, {silent:?}", lines.len());
    assert!(silent.len() <= 2 && right >= 60, "{right} {silent:?}");
}

/// 1e6 has one digit, 1000000 has seven. CH2O is 30.026 g/mol: 500000 to 1500000 g/mol are
/// 16652.2 to 49956.7 units, and 998000 to 1002000 (0.2 %) are 33237.9 to 33371.1.
#[test]
fn the_error_assumed_for_the_molar_mass_is_stated() {
    for (mass, range) in [
        ("1e6", "16653 to 49956 are possible if it may be off by 500000 g/mol. That is half a unit of its last digit"),
        ("1000 kg/mol", "33238 to 33371 are possible if it may be off by 2000 g/mol."),
        ("1000000", "33238 to 33371 are possible if it may be off by 2000 g/mol."),
    ] {
        let o = solve("C 40.0%, H 6.71%, O 53.28%", mass);
        assert_eq!((o.molecular.unwrap().multiple, o.certain), (33304, false), "{mass}");
        assert!(o.notes.concat().contains(range), "{mass}: {:?}", o.notes);
    }
}

/// Percentages and molar mass from C 12, H 1, O 16, N 14, as in many school books. A formula
/// with one H too few has an odd number of bonds, so it must never be called certain.
#[test]
fn rounded_atomic_weights_do_not_lose_a_hydrogen() {
    let (mut wrong, mut uncertain, mut all) = (Vec::new(), 0, 0);
    let mut check = |c: u64, h: u64, n: u64, o: u64| {
        let total = 12 * c + h + 14 * n + 16 * o;
        for digits in [1, 2] {
            let part = |symbol: &str, mass: u64| if mass == 0 { String::new() } else { format!("{symbol} {:.digits$}%, ", mass as f64 / total as f64 * 100.0) };
            let text = [part("C", 12 * c), part("H", h), part("N", 14 * n), part("O", 16 * o)].concat();
            let (_, molecular, certain, _) = found(text.trim_end_matches(", "), &total.to_string());
            let atoms = |symbol: &str, n: u64| match n { 0 => String::new(), 1 => symbol.to_string(), _ => format!("{symbol}{n}") };
            let expected = [atoms("C", c), atoms("H", h), atoms("N", n), atoms("O", o)].concat();
            all += 1;
            if !certain {
                uncertain += 1;
            } else if molecular.as_deref() != Some(&expected) {
                wrong.push(format!("{expected} {digits}: {molecular:?}"));
            }
        }
    };
    check(40, 56, 0, 0);
    check(27, 46, 0, 1);
    for c in 4..=40 {
        check(c, 2 * c + 2, 0, 0);
        check(c, 2 * c, 0, 0);
        check(c, 2 * c - 2, 0, 0);
        check(c, 2 * c, 0, 2);
        check(c, 2 * c + 2, 0, 1);
        check(c, 2 * c + 3, 1, 0);
    }
    assert!(wrong.is_empty(), "{} of {all}, {uncertain} uncertain: {wrong:?}", wrong.len());
    println!("{uncertain} uncertain of {all}");
}

/// Ions and radicals do have an odd number, and good numbers still find them.
#[test]
fn ions_with_a_molar_mass() {
    for (text, molar_mass, formula) in [("C 40.68%, H 5.12%, O 54.20%", "59.04", "C2H3O2"), ("C 79.89%, H 20.11%", "15.035", "CH3")] {
        let (_, molecular, _, notes) = found(text, molar_mass);
        assert_eq!(molecular.as_deref(), Some(formula), "{notes:?}");
    }
}
