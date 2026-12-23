use super::*;

fn coefficients(text: &str, medium: &str) -> (Vec<u64>, Vec<u64>) {
    let b = balance(text, medium).unwrap_or_else(|e| panic!("{text}: {e}"));
    let list = |i: &[Item]| i.iter().map(|i| i.coefficient).collect();
    (list(&b.reactants), list(&b.products))
}

fn known(cases: &[(&str, &[u64], &[u64])]) {
    for (text, left, right) in cases {
        assert_eq!(coefficients(text, ""), (left.to_vec(), right.to_vec()), "{text}");
    }
}

fn error(text: &str) -> String {
    balance(text, "").expect_err(text)
}

/// OpenStax Chemistry 2e, section 4.1, examples and "Check Your Learning" answers.
#[test]
fn openstax_4_1() {
    known(&[
        ("CH4 + O2 -> CO2 + H2O", &[1, 2], &[1, 2]),
        ("N2 + O2 -> N2O5", &[2, 5], &[2]),
        ("NH4NO3 -> N2 + O2 + H2O", &[2], &[2, 1, 4]),
        ("C2H6 + O2 -> H2O + CO2", &[2, 7], &[6, 4]),
        ("N2 + H2 -> NH3", &[1, 3], &[2]),
        ("Na(s) + H2O(l) -> NaOH(aq) + H2(g)", &[2, 2], &[2, 1]),
        ("CaCl2(aq) + AgNO3(aq) -> Ca(NO3)2(aq) + AgCl(s)", &[1, 2], &[1, 2]),
        ("CO2(aq) + OH−(aq) ⟶ CO32−(aq) + H2O(l)", &[1, 2], &[1, 1]),
        ("Cl−(aq) + H2O(l) ⟶ OH−(aq) + H2(g) + Cl2(g)", &[2, 2], &[2, 1, 1]),
    ]);
}

/// OpenStax Chemistry 2e, section 17.1, examples 17.1 and 17.2 with their
/// "Check Your Learning" answers.
#[test]
fn openstax_17_1_ionic_redox() {
    known(&[
        ("Cu(s) + H+(aq) + HNO3(aq) -> Cu2+(aq) + NO(g) + H2O(l)", &[3, 6, 2], &[3, 2, 4]),
        ("Cu(s) + H+(aq) + HNO3(aq) -> Cu2+(aq) + NO2(g) + H2O(l)", &[1, 2, 2], &[1, 2, 2]),
        ("OH- + Cr(OH)3 + MnO4- -> CrO42- + MnO2 + H2O", &[1, 1, 1], &[1, 1, 2]),
        // half-reactions
        ("e- + H+ + HNO3 -> NO + H2O", &[3, 3, 1], &[1, 2]),
        ("H2O + Cr(OH)3 -> CrO42- + H+ + e-", &[1, 1], &[1, 5, 3]),
    ]);
    // The same two basic reactions with H2O and OH- left to the tool.
    let b = balance("Cr(OH)3 + MnO4- -> CrO42- + MnO2", "basic").unwrap();
    assert_eq!(b.equation, "Cr(OH)3 + MnO4^- + OH^- -> CrO4^2- + MnO2 + 2H2O");
    let b = balance("MnO4- + Br- -> MnO2 + BrO3-", "basic").unwrap();
    assert_eq!(b.equation, "2MnO4^- + Br^- + H2O -> 2MnO2 + BrO3^- + 2OH^-");
    assert_eq!(b.notes, ["Added H₂O and OH⁻ for basic solution."]);
}

/// ChemTeam, "Balancing redox equations when four half-reactions are required",
/// web.chemteam.info/Redox/Redox-FourEquations.html, problems 1 to 3, 5a and 8.
#[test]
fn chemteam_four_half_reactions() {
    known(&[
        (
            "K4Fe(CN)6 + Ce(NO3)4 + KOH ---> Fe(OH)3 + Ce(OH)3 + KNO3 + K2CO3 + H2O",
            &[1, 61, 258],
            &[1, 61, 250, 6, 36],
        ),
        (
            "Fe(CN)64¯ + Ce4+ + OH¯ ---> Fe(OH)3 + Ce(OH)3 + NO3¯ + CO32¯ + H2O",
            &[1, 61, 258],
            &[1, 61, 6, 6, 36],
        ),
        (
            "K4Fe(CN)6 + H2SO4 + KMnO4 ---> Fe2(SO4)3 + MnSO4 + H2O + K2SO4 + HNO3 + CO2",
            &[10, 218, 122],
            &[5, 122, 188, 81, 60, 60],
        ),
        (
            "K4Fe(CN)6 + H2SO4 + KMnO4 ---> Fe2(SO4)3 + MnSO4 + H2O + KNO3 + K2SO4 + CO2",
            &[10, 188, 122],
            &[5, 122, 188, 60, 51, 60],
        ),
        ("CuCNS + HCl + KIO3 ---> HCN + CuSO4 + ICl + H2O + KCl", &[4, 14, 7], &[4, 4, 7, 5, 7]),
        (
            "Ce2(SO4)3 + HgSO4 + HNO3 + CO2 + H2SO4 ---> Ce(SO4)2 + Hg2(CN)2 + H2O",
            &[11, 2, 2, 2, 9],
            &[22, 1, 10],
        ),
    ]);
}

/// The same page, problems 9, 10, 13, 14, 16 and 17 (second solution).
#[test]
fn chemteam_large_coefficients() {
    known(&[
        (
            "As2S3 + Mn(NO3)2 + K2CO3 ---> K3AsO4 + K2SO4 + K2MnO4 + NO + CO2",
            &[1, 14, 20],
            &[2, 3, 14, 28, 20],
        ),
        ("Pb(N3)2 + Cr(MnO4)2 ---> Cr2O3 + MnO2 + Pb3O4 + NO", &[15, 44], &[22, 88, 5, 90]),
        (
            "K4Fe(SCN)6 + K2Cr2O7 + H2SO4 ---> Fe2(SO4)3 + Cr2(SO4)3 + CO2 + H2O + K2SO4 + KNO3",
            &[6, 97, 355],
            &[3, 97, 36, 355, 91, 36],
        ),
        (
            "K4Fe(SCN)6 + K2Cr2O7 + H2SO4 ---> Fe2(SO4)3 + Cr2(SO4)3 + CO + H2O + K2SO4 + KNO3",
            &[6, 85, 307],
            &[3, 85, 36, 307, 79, 36],
        ),
        ("Cu2S + HNO3 ---> CuSO4 + Cu(NO3)2 + NO2 + H2O", &[1, 12], &[1, 1, 10, 6]),
        (
            "[Cr(N2H4CO)6]4[Cr(CN)6]3 + KMnO4 + H2SO4 ---> K2Cr2O7 + MnSO4 + CO2 + KNO3 + K2SO4 + H2O",
            &[10, 1176, 1399],
            &[35, 1176, 420, 660, 223, 1879],
        ),
    ]);
}

/// ChemTeam problem 18 publishes 14, 18 -> 7, 18, 6, 6, 33 and says other sets
/// are equally correct: there must be no single answer, but this one checks out.
#[test]
fn several_independent_reactions() {
    let e = error("Al + NH4ClO4 -> Al2O3 + NO + Cl2 + HCl + H2O");
    assert!(e.contains("no single answer") && e.contains("2Al + 2NH4ClO4 -> Al2O3 + 2NO + 2HCl + 3H2O"), "{e}");
    let b = balance("14Al + 18NH4ClO4 -> 7Al2O3 + 18NO + 6Cl2 + 6HCl + 33H2O", "").unwrap();
    assert!(b.already_balanced && b.notes[0].contains("other proportions"));
    // Problem 15 there: one published set out of many.
    let b = balance("91H2SO4 + 25K2Cr2O7 + 6As2S3 ---> 12H3AsO4 + 25K2SO4 + 9SO2 + 25Cr2(SO4)3 + 73H2O", "").unwrap();
    assert!(b.already_balanced && b.notes[0].contains("other proportions"));
    assert!(error("C + O2 -> CO + CO2").contains("2C + O2 -> 2CO; C + O2 -> CO2."));
    assert!(error("H2 + O2 + Ar -> H2O + Ar").starts_with("Ar is on both sides"));
    assert!(error("O2 + O2 -> O3").contains("O2 is listed twice"));
}

#[test]
fn result_fields() {
    let b = balance("MnO4- + Fe2+ + H+ -> Mn2+ + Fe3+ + H2O", "").unwrap();
    assert_eq!(b.equation, "MnO4^- + 5Fe^2+ + 8H^+ -> Mn^2+ + 5Fe^3+ + 4H2O");
    assert_eq!(b.pretty, "MnO₄⁻ + 5Fe²⁺ + 8H⁺ → Mn²⁺ + 5Fe³⁺ + 4H₂O");
    assert_eq!(b.atoms, [("Mn", 1.0), ("O", 4.0), ("Fe", 5.0), ("H", 8.0)]);
    assert_eq!(b.charge, Some(17));
    assert!(!b.already_balanced);
    let b = balance("N2 + H2 <=> NH3", "").unwrap();
    assert_eq!((b.pretty.as_str(), b.equation.as_str()), ("N₂ + 3H₂ ⇌ 2NH₃", "N2 + 3H2 <=> 2NH3"));
    assert_eq!(b.charge, None);
}

#[test]
fn entered_coefficients() {
    for text in ["2H2 + O2 -> 2H2O", "H2 + 1/2 O2 -> H2O", "H2 + 0.5O2 -> H2O", "H2 + ½O2 -> H2O", "4H2 + 2O2 -> 4H2O"] {
        let b = balance(text, "").unwrap();
        assert!(b.already_balanced, "{text}");
        assert_eq!(b.equation, "2H2 + O2 -> 2H2O");
    }
    let b = balance("3H2 + O2 -> 2H2O", "").unwrap();
    assert!(!b.already_balanced && b.notes[0].contains("do not balance"));
}

#[test]
fn notations_for_the_same_equation() {
    for text in [
        "Fe3+ + SO42- -> Fe2(SO4)3",
        "Fe^3+ + SO4^2- = Fe2(SO4)3",
        "Fe^{3+}+SO_4^{2-}->Fe_2(SO_4)_3",
        "Fe{3+} + SO4{2-} => Fe2(SO4)3",
        "Fe³⁺ + SO₄²⁻ → Fe₂(SO₄)₃",
        "Fe+3 + SO4-2 --> Fe2(SO4)3",
        "Fe+++ + SO4-- ⟶ Fe2(SO4)3",
        "Fe 3+ + SO4 2- -> Fe2(SO4)3",
        "Fe(3+) + SO₄2- -> Fe2(SO4)3↓",
        "Fe3+\u{a0}+ SO4^−2 -> Fe2{SO4}3",
    ] {
        assert_eq!(coefficients(text, ""), (vec![2, 3], vec![1]), "{text}");
    }
    for text in ["CuSO4.5H2O -> CuSO4 + H2O", "CuSO4*5H2O->CuSO4+H2O", "CuSO4 · 5 H2O = CuSO4 + H2O"] {
        assert_eq!(coefficients(text, ""), (vec![1], vec![1, 5]), "{text}");
    }
    for half in ["CaSO4.0.5H2O", "CaSO4·½H2O", "CaSO4·1/2H2O"] {
        assert_eq!(coefficients(&format!("{half} + H2O -> CaSO4·2H2O"), ""), (vec![2, 3], vec![2]), "{half}");
    }
}

#[test]
fn charge_after_a_digit() {
    let read = |t: &str| -> Vec<String> {
        let e = parse::equation(&format!("{t} -> H2")).unwrap();
        e.left[0].readings.iter().map(|r| r.plain.clone()).collect()
    };
    for (text, plain) in [
        ("Fe3+", "Fe^3+"), ("Hg22+", "Hg2^2+"), ("NH4+", "NH4^+"), ("NO3-", "NO3^-"), ("Cr2O72-", "Cr2O7^2-"),
        ("S2-", "S^2-"), ("I3-", "I3^-"), ("[PtCl6]2-", "[PtCl6]^2-"), ("Ag(NH3)2+", "Ag(NH3)2^+"),
        ("Cu(NH3)42+", "Cu(NH3)4^2+"), ("C603-", "C60^3-"), ("e-", "e^-"), ("O₂-", "O2^-"),
    ] {
        if text == "O₂-" { assert_eq!(read("O₂- "), [plain]); } else { assert_eq!(read(&format!("{text} ")), [plain], "{text}"); }
    }
    assert_eq!(read("O2- "), ["O^2-", "O2^-"]);
    assert_eq!(read("VO2+ + H2"), ["VO^2+", "VO2^+"]);

    // Only one reading balances, and the result says which.
    let b = balance("Fe3+ + O2- -> Fe2O3", "").unwrap();
    assert_eq!(b.equation, "2Fe^3+ + 3O^2- -> Fe2O3");
    assert!(b.notes[0].contains("\"O2-\" was read as O²⁻"));
    let b = balance("Fe3+ + SCN- -> FeSCN2+", "").unwrap();
    assert_eq!(b.products[0].formula, "FeSCN^2+");
    assert!(error("Al + O2- -> Al2O3").contains("write O^2- or O2^-"));
}

#[test]
fn errors_say_how_to_fix_the_input() {
    for (text, part) in [
        ("", "Enter an equation"),
        ("H2 + O2", "There is no arrow"),
        ("H2 + O2 ->", "nothing on the right"),
        ("-> H2O", "nothing on the left"),
        ("H2 -> H -> H2", "more than one arrow"),
        ("H2O <- H2 + O2", "points to the left"),
        ("H2 + + O2 -> H2O", "no substance before or after"),
        ("H2 + O2 -> H20", "letter O"),
        ("H2 + 02 -> H2O", "letter O"),
        ("CH4 + O2 -> CO2 + H20", "letter O"),
        ("C6H1206 + O2 -> CO2 + H2O", "1206 hydrogen atoms"),
        ("H2S04 + Fe -> FeS04 + H2", "letter O"),
        ("fe + O2 -> Fe2O3", "capital letter"),
        ("NACL -> Na + Cl2", "A is not an element"),
        ("PhH + O2 -> CO2 + H2O", "C6H5"),
        ("Ca(OH2 -> CaO", "( is not closed"),
        ("CaOH)2 -> CaO", "no matching opening bracket"),
        ("Ca(OH]2 -> CaO", "no matching opening bracket"),
        ("Ca()2 -> CaO", "are empty"),
        ("Na Cl -> Na + Cl2", "space inside"),
        ("Fe1.5O2 -> Fe + O2", "whole numbers"),
        ("Fe0.95O -> Fe + O2", "whole numbers"),
        ("1,000 H2 + O2 -> H2O", "thousands separators"),
        ("-2H2 + O2 -> H2O", "cannot be negative"),
        ("0H2 + O2 -> H2O", "is zero"),
        ("1/0 H2 + O2 -> H2O", "below the line"),
        ("1234567890H2 + O2 -> H2O", "at most 9 digits"),
        ("Fe^3 + Cl2 -> FeCl3", "charge is not readable"),
        ("e+ + e- -> H2", "Positrons"),
        ("é + 😀 -> ß", "\"é\" is not expected"),
        ("Na+ Cl- -> NaCl", "Na+ + ..."),
        ("Ag+ + Cl--> AgCl", "space between its charge and the arrow"),
        ("Fe + O2 -> Fe2O3 + Cu", "Cu"),
        ("CH4 -> CO2 + H2O", "add O2: CH4 + 2O2 -> CO2 + 2H2O"),
        ("Fe + Fe2O3 -> O2", "Fe moved to the other side"),
        ("H2 + O2 + N2 -> H2O", "N2 removed: 2H2 + O2 -> 2H2O"),
        ("MnO4- + Fe2+ -> Mn2+ + Fe3+", "set medium to acidic"),
        ("MnO4- -> Mn2+", "MnO4^- + 8H^+ + 5e^- -> Mn^2+ + 4H2O"),
        ("Fe2+ -> Fe3+", "add e^-: Fe^2+ -> Fe^3+ + e^-"),
    ] {
        let e = error(text);
        assert!(e.contains(part), "{text}: {e}");
    }
    assert!(balance("H2 + O2 -> H2O", "neutral").unwrap_err().contains("acidic or basic"));
    assert!(balance("OH- + Fe -> FeO", "acidic").unwrap_err().contains("does not fit an acidic"));
    assert!(balance("H+ + Fe -> FeO", "basic").unwrap_err().contains("does not fit a basic"));
}

#[test]
fn limits() {
    let ok = format!("{}H2 + O2 -> H2O", " ".repeat(MAX_CHARS - 14));
    assert_eq!(ok.len(), MAX_CHARS);
    assert!(balance(&ok, "").is_ok());
    assert!(error(&format!(" {ok}")).contains("longer than 2000"));
    assert!(error(&"😀".repeat(100_000)).contains("longer than 2000"));
    assert!(balance("C1000000 + O2 -> CO2", "").is_ok());
    assert!(error("C1000001 + O2 -> CO2").contains("1000000 atoms of C"));
    assert!(error(&format!("{}C{} -> C", "(".repeat(900), ")".repeat(500))).contains("is not closed"));
    let e = error(&format!("{}C{} -> C", "(".repeat(500), ")9".repeat(500)));
    assert!(e.contains("1000000 atoms of C"), "{e}");
    let many = |n: usize| format!("{} -> H2", vec!["H2"; n].join(" + "));
    assert!(error(&many(MAX_SUBSTANCES)).contains("limit is 30"));
    assert!(!error(&many(MAX_SUBSTANCES - 1)).contains("limit"));
    // coefficients of about 10^18
    assert!(error("Fe999983 + O999979 + C999961 -> FeOC").contains("larger than 9007199254740991"));
}

#[test]
fn page_text() {
    let b = balance("Al + Fe3+ -> Al3+ + Fe", "").unwrap();
    assert_eq!(
        report(&b),
        "Al + Fe³⁺ → Al³⁺ + Fe\n\nReactants\n  1 Al\n  1 Fe³⁺\n\nProducts\n  1 Al³⁺\n  1 Fe\n\n\
         Check: the same on both sides\n  Al: 1\n  Fe: 1\n  charge: +3\n\nThe equation was already balanced as entered."
    );
}
