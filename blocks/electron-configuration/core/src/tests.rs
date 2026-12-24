use super::*;

fn ok(element: &str) -> Answer {
    configure(element, "", "").unwrap_or_else(|e| panic!("{element}: {e}"))
}
fn err(element: &str) -> String {
    configure(element, "", "").expect_err(element)
}
fn is(element: &str, z: u8, charge: i32) {
    let a = ok(element);
    assert_eq!((a.z, a.charge), (z, charge), "{element}");
}
fn noted(element: &str, z: u8, charge: i32, note: &str) {
    is(element, z, charge);
    assert!(ok(element).notes.iter().any(|n| n.contains(note)), "{element}: {:?}", ok(element).notes);
}

/// NIST Atomic Spectra Database, "Ground Shells" of all 6019 atoms and ions from
/// H I to Ds CX. The file is NIST's own notation, copied by script.
#[test]
fn every_nist_ground_state() {
    let table = include_str!("../testdata/nist-ground-shells.tsv");
    let mut checked = 0;
    for line in table.lines().filter(|l| !l.starts_with('#')) {
        let (z, shells) = line.split_once('\t').unwrap();
        let z: u8 = z.parse().unwrap();
        for (q, expected) in shells.split(' ').enumerate() {
            let got = configure(&z.to_string(), &format!("{q}+"), "");
            // NIST has no entry for the atoms Mt and Ds; those are in the next test.
            if expected == "-" {
                assert!(got.is_err() || (q == 0 && z >= 109), "{z} {q}+ is not in NIST");
                continue;
            }
            // [Cd] and [Hg] written out, 4s as 4s1, 4f before 5s
            let expected = expected.replace("[Cd]", "[Kr].4d10.5s2").replace("[Hg]", "[Xe].4f14.5d10.6s2").replace('.', " ");
            let tidy = |text: &str| {
                let mut parts: Vec<String> = text.split(' ').map(|p| if p.len() == 2 { format!("{p}1") } else { p.into() }).collect();
                parts.sort();
                parts.join(" ")
            };
            let got = got.unwrap();
            assert_eq!(got.electrons as usize, z as usize - q);
            // Compare in full, because NIST and this tool choose the core differently.
            let core = expected.strip_prefix('[').and_then(|t| t.split_once(']'));
            let full = match core {
                Some((gas, rest)) => format!("{}{rest}", ok(gas).full(false)),
                None => expected.clone(),
            };
            assert_eq!(tidy(&got.full(false)), tidy(&full), "{z} {q}+");
            checked += 1;
        }
    }
    assert_eq!(checked, 6019);
}

/// PubChem periodic table (pubchem.ncbi.nlm.nih.gov/rest/pug/periodictable/CSV), marked
/// "calculated" or "predicted" there.
#[test]
fn superheavy_atoms() {
    for (s, expected) in [
        ("Mt", "[Rn] 5f14 6d7 7s2"),
        ("Ds", "[Rn] 5f14 6d8 7s2"),
        ("Rg", "[Rn] 5f14 6d9 7s2"),
        ("Cn", "[Rn] 5f14 6d10 7s2"),
        ("Nh", "[Rn] 5f14 6d10 7s2 7p1"),
        ("Fl", "[Rn] 5f14 6d10 7s2 7p2"),
        ("Mc", "[Rn] 5f14 6d10 7s2 7p3"),
        ("Lv", "[Rn] 5f14 6d10 7s2 7p4"),
        ("Ts", "[Rn] 5f14 6d10 7s2 7p5"),
        ("Og", "[Rn] 5f14 6d10 7s2 7p6"),
    ] {
        assert_eq!(ok(s).short(false), expected);
        assert!(ok(s).notes[0].contains("Calculated, not measured"));
    }
}

/// Ning and Lu, "Electron Affinities of Atoms and Structures of Atomic Negative Ions",
/// J. Phys. Chem. Ref. Data 51, 021502 (2022), Table 3, column "Neg. ion state" (P- and
/// S-, printed there as 2p, from the 1999 review below). The full inner subshells are
/// added here. Andersen, Haugen, Hotop, J. Phys. Chem. Ref. Data 28, 1511 (1999),
/// Table 3 has the same states, except for Hf-, which was not yet measured.
#[test]
fn measured_negative_ions() {
    for (ion, expected) in [
        ("H-", "1s2"), ("Li-", "2s2"), ("B-", "2p2"), ("C-", "2p3"), ("O-", "2p5"), ("F-", "2p6"),
        ("Na-", "3s2"), ("Al-", "3p2"), ("Si-", "3p3"), ("P-", "3p4"), ("S-", "3p5"), ("Cl-", "3p6"),
        ("K-", "4s2"), ("Ca-", "4s2 4p1"), ("Sc-", "3d1 4s2 4p1"), ("Ti-", "3d3 4s2"), ("V-", "3d4 4s2"),
        ("Cr-", "3d5 4s2"), ("Fe-", "3d7 4s2"), ("Co-", "3d8 4s2"), ("Ni-", "3d9 4s2"), ("Cu-", "3d10 4s2"),
        ("Ga-", "4p2"), ("Ge-", "4p3"), ("As-", "4p4"), ("Se-", "4p5"), ("Br-", "4p6"),
        ("Rb-", "5s2"), ("Sr-", "5s2 5p1"), ("Y-", "4d1 5s2 5p1"), ("Zr-", "4d3 5s2"), ("Nb-", "4d4 5s2"),
        ("Mo-", "4d5 5s2"), ("Tc-", "4d6 5s2"), ("Ru-", "4d7 5s2"), ("Rh-", "4d8 5s2"), ("Pd-", "4d10 5s1"),
        ("Ag-", "4d10 5s2"), ("In-", "5p2"), ("Sn-", "5p3"), ("Sb-", "5p4"), ("Te-", "5p5"), ("I-", "5p6"),
        ("Cs-", "6s2"), ("Ba-", "6s2 6p1"), ("La-", "5d2 6s2"), ("Hf-", "5d2 6s2 6p1"), ("Ta-", "5d4 6s2"),
        ("W-", "5d5 6s2"), ("Re-", "5d6 6s2"), ("Os-", "5d7 6s2"), ("Ir-", "5d8 6s2"), ("Pt-", "5d9 6s2"),
        ("Au-", "5d10 6s2"), ("Tl-", "6p2"), ("Pb-", "6p3"), ("Bi-", "6p4"), ("Po-", "6p5"), ("At-", "6p6"),
    ] {
        let a = ok(ion);
        assert!(a.full(false).ends_with(expected), "{ion}: {}", a.full(false));
        assert_eq!(a.electrons, a.z + 1);
    }
    // The same table: no stable negative ion
    for atom in ["He", "Be", "Ne", "Mg", "Ar", "Mn", "Zn", "Kr", "Cd", "Xe", "Hg", "Rn"] {
        assert!(err(&format!("{atom}-")).contains("stable ion"), "{atom}");
    }
}

/// Shorthand and full forms as printed by Omni Calculator, Pearson and Albert.io on
/// their electron configuration pages (read 2026-12-24).
#[test]
fn published_examples() {
    for (s, expected) in [
        ("Fe3+", "[Ar] 3d⁵"), ("Fe2+", "[Ar] 3d⁶"), ("Cu2+", "[Ar] 3d⁹"), ("Zn2+", "[Ar] 3d¹⁰"),
        ("Cr", "[Ar] 3d⁵ 4s¹"), ("Cu", "[Ar] 3d¹⁰ 4s¹"), ("Au", "[Xe] 4f¹⁴ 5d¹⁰ 6s¹"), ("Pd", "[Kr] 4d¹⁰"),
        ("Fe", "[Ar] 3d⁶ 4s²"),
    ] {
        assert_eq!(ok(s).short(true), expected);
    }
    assert_eq!(ok("Mg2+").full(true), "1s² 2s² 2p⁶");
    assert_eq!(ok("Cl-").full(true), "1s² 2s² 2p⁶ 3s² 3p⁶");
    assert_eq!(ok("O^2-").full(true), "1s² 2s² 2p⁶");
    let filling = |s| configure(s, "", "filling").unwrap();
    assert_eq!(filling("Fe").short(true), "[Ar] 4s² 3d⁶");
    assert_eq!(filling("Fe").full(true), "1s² 2s² 2p⁶ 3s² 3p⁶ 4s² 3d⁶");
    assert_eq!(filling("Au").short(true), "[Xe] 6s¹ 4f¹⁴ 5d¹⁰");
}

/// Shells summed by hand from the NIST configurations of these atoms
/// (Og: PubChem); unpaired electrons from the NIST ground terms (multiplicity 2S+1):
/// N 4S, Cr 7S, Fe 5D, Eu 8S, Gd 9D, U 5L, Pd 1S.
#[test]
fn shells_and_unpaired_electrons() {
    for (s, shells, unpaired) in [
        ("N", vec![2, 5], 3),
        ("Cr", vec![2, 8, 13, 1], 6),
        ("Fe", vec![2, 8, 14, 2], 4),
        ("Pd", vec![2, 8, 18, 18], 0),
        ("Eu", vec![2, 8, 18, 25, 8, 2], 7),
        ("Gd", vec![2, 8, 18, 25, 9, 2], 8),
        ("U", vec![2, 8, 18, 32, 21, 9, 2], 4),
        ("Og", vec![2, 8, 18, 32, 32, 18, 8], 0),
    ] {
        assert_eq!((ok(s).shells, ok(s).unpaired), (shells, unpaired), "{s}");
    }
}

#[test]
fn shorthand_of_noble_gases_and_light_ions() {
    assert_eq!(ok("H").short(true), "1s¹");
    assert_eq!(ok("He").short(true), "1s²");
    assert_eq!(ok("Ne").short(true), "[He] 2s² 2p⁶");
    assert_eq!(ok("Na+").short(true), "[Ne]");
    assert_eq!(ok("Li+").short(true), "[He]");
    assert_eq!(ok("Pb2+").short(true), "[Xe] 4f¹⁴ 5d¹⁰ 6s²");
    assert!(ok("H+").report().contains("bare nucleus"));
    assert_eq!(ok("H+").electrons, 0);
}

#[test]
fn accepted_forms() {
    for s in ["Fe3+", "Fe^3+", "Fe+3", "Fe^+3", "Fe³⁺", "Fe 3+", "Fe +3", "Fe{3+}", "Fe^{3+}", "Fe(3+)", "Fe+++", "Fe(III)", "iron(III)", "Iron (iii) ion", "iron 3+", "fe3+", "26 3+", "26 +3", "⁵⁶Fe³⁺", " Fe3+ ", "Fe\u{a0}3+"] {
        is(s, 26, 3);
    }
    for s in ["Cl-", "Cl^-", "Cl⁻", "Cl−", "Cl–", "Cl-1", "Cl1-", "chloride", "Chloride ion", "chloride-", "chlorine-"] {
        is(s, 17, -1);
    }
    for s in ["Fe", "fe", "FE", "Iron", "IRON", "26", "026", "Fe(0)", "Fe0+", "iron atom"] {
        is(s, 26, 0);
    }
    for (s, z) in [("aluminium", 13), ("aluminum", 13), ("sulphur", 16), ("caesium", 55), ("tin", 50), ("D", 1), ("tritium", 1)] {
        is(s, z, 0);
    }
    for (charge, q) in [("3+", 3), ("+3", 3), ("3", 3), ("³⁺", 3), ("+++", 3), ("0", 0), (" ", 0)] {
        assert_eq!(configure("Fe", charge, "").unwrap().charge, q, "{charge}");
    }
    assert_eq!(configure("O", "-2", "").unwrap().charge, -2);
    assert_eq!(configure("O2-", "2-", "").unwrap().charge, -2);
}

// Inputs that can be read in two ways; listed in the notes file.

#[test]
fn ambiguous_digit_before_the_sign() {
    noted("O2-", 8, -2, "not as the molecular ion O2^-");
    noted("N3-", 7, -3, "not as the molecular ion N3^-");
    assert!(ok("O^2-").notes.is_empty() && ok("O 2-").notes.is_empty() && ok("Fe3+").notes.is_empty());
    assert!(err("O2^-").contains("not a single atom"));
    assert!(err("O₂⁻").contains("not a single atom"));
    assert!(err("Hg2^2+").contains("not a single atom"));
    let e = err("H2+");
    assert!(e.contains("only 1 electron") && e.contains("molecular ion H2^+"), "{e}");
}

#[test]
fn ambiguous_isotope_or_charge() {
    noted("C-14", 6, 0, "mass number: carbon-14");
    noted("uranium-235", 92, 0, "mass number");
    noted("uranium 235", 92, 0, "mass number");
    noted("hydrogen-1", 1, 0, "mass number");
    noted("Cl-35", 17, 0, "mass number");
    noted("H-2", 1, 0, "mass number");
    is("O-2", 8, -2);
    is("N-3", 7, -3);
    is("C-4", 6, -4);
    assert!(err("H-1").contains("For the ion write H^-, for the atom write H"));
    noted("14C", 6, 0, "mass number or atomic number");
    noted("²³⁸U", 92, 0, "mass number");
    noted("26Fe", 26, 0, "atomic number");
    assert!(err("3Fe").contains("neither a mass number"));
}

#[test]
fn ambiguous_roman_numeral() {
    let e = err("Fe II");
    assert!(e.contains("write Fe(II) or Fe^2+") && e.contains("charge 1+, write Fe^+"), "{e}");
    assert!(err("FeIII").contains("two meanings"));
    assert!(err("Cu I").contains("neutral atom write Cu"));
}

#[test]
fn ambiguous_capitals() {
    for s in ["CO", "NO", "HF", "CN", "HS", "NO3-", "CO2"] {
        assert!(err(s).contains("Molecules are not supported"), "{s}");
    }
    assert!(err("CO").contains("For cobalt write Co"));
    noted("co", 27, 0, "co was read as cobalt (Co)");
    noted("CU", 29, 0, "CU was read as copper (Cu)");
    noted("SI", 14, 0, "silicon");
    assert!(ok("Co").notes.is_empty());
}

#[test]
fn ambiguous_number_without_sign() {
    for s in ["Fe3", "Fe^3", "Fe 3", "O2", "U235"] {
        assert!(err(s).contains("has no sign"), "{s}: {}", err(s));
    }
    for s in ["26+", "26-", "8-2"] {
        assert!(err(s).contains("could be an atomic number or a charge"), "{s}: {}", err(s));
    }
    let a = configure("Fe", "3", "").unwrap();
    assert!(a.notes[0].contains("read as 3+"));
}

#[test]
fn conflicting_charges() {
    assert!(configure("Fe3+", "2+", "").unwrap_err().contains("Remove one of them"));
    assert!(configure("Fe3+", "0", "").unwrap_err().contains("Remove one of them"));
    assert!(err("chloride+").contains("means Cl⁻"));
    assert!(err("sodium ion").contains("charge of the sodium ion is missing"));
}

#[test]
fn errors() {
    for (s, part) in [
        ("", "Enter an element"), ("  ", "Enter an element"),
        ("0", "no element with atomic number 0"), ("119", "no element with atomic number 119"), ("99999999999999999999999", "no element"),
        ("-1", "whole number from 1 to 118"), ("+", "whole number"), ("26.5", "whole number"), ("1,1", "whole number"), ("1e1", "is not an element"),
        ("H2O", "not a single atom"), ("NaCl", "not a single atom"), ("KI", "not a single atom"), ("SO4^2-", "not a single atom"), ("OH-", "not a single atom"), ("Fe, Cu", "not a single atom"), ("NH4+", "Molecules"),
        ("irn", "is not an element"), ("phosphorous", "Did you mean phosphorus (P)?"), ("sodum", "Did you mean sodium"), ("é", "is not an element"), ("Fé", "is not an element"), ("железо", "is not an element"), ("😀", "is not an element"), ("Fe😀", "is not a charge"), ("２６", "is not an element"),
        ("Na12+", "cannot be above 11+"), ("Na9999+", "not possible"), ("Fe99999999999+", "is not a charge"),
        ("F2-", "at most 1 more electron, giving F⁻"), ("C5-", "at most 4"), ("Fe2-", "only negative ion"), ("Ce-", "is not supported"), ("Fr-", "is not supported"), ("Ne-", "full shells"),
        ("Cn2+", "NIST lists no configuration"), ("Rf20+", "NIST lists no configuration"),
    ] {
        assert!(err(s).contains(part), "{s}: {}", err(s));
    }
    for charge in ["1.5", "1,000", "x", "2+-", "99999", "é"] {
        assert!(configure("Fe", charge, "").is_err(), "{charge}");
    }
    assert!(configure("Fe", "", "madelung").is_err());
    assert_eq!(configure(&" ".repeat(9000), "", "").unwrap_err(), err(""));
    assert!(err(&"é".repeat(MAX_CHARS + 1)).contains("longer than 60 characters"));
    assert!(!err(&"é".repeat(MAX_CHARS)).contains("longer"));
}

/// Every element and charge gives an answer or an error, and electrons add up.
#[test]
fn all_atoms_and_charges() {
    for z in 1..=118u8 {
        for q in -130..=130 {
            for order in ["shell", "filling"] {
                if let Ok(a) = configure(&z.to_string(), &format!("{q:+}"), order) {
                    assert_eq!(i32::from(a.electrons), i32::from(z) - q);
                    assert_eq!(a.shells.iter().sum::<u8>(), a.electrons);
                    a.report();
                    is(&ion_plain(z, q), z, q);
                    assert_eq!(configure(&ion_text(z, q), "", "").unwrap().electrons, a.electrons);
                }
            }
        }
        assert_eq!(ok(symbol(z)).z, z);
        assert_eq!(ok(name(z)).z, z);
    }
}

#[test]
fn report_text() {
    assert_eq!(
        ok("Fe^3+").report(),
        "Iron ion (Fe³⁺)\nAtomic number 26, 23 electrons\n\nShorthand: [Ar] 3d⁵\nFull: 1s² 2s² 2p⁶ 3s² 3p⁶ 3d⁵\n\n\
         Shells: 2, 8, 13\nK  2 ●●\nL  8 ●●●●●●●●\nM 13 ●●●●●●●●●●●●●\n\n\
         Orbitals:\n3d [↑ ][↑ ][↑ ][↑ ][↑ ]\n\nUnpaired electrons: 5 (paramagnetic)"
    );
    assert_eq!(ok("O").orbital_diagram(), "2s [↑↓]\n2p [↑↓][↑ ][↑ ]");
    assert_eq!(ok("Na+").orbital_diagram(), "2s [↑↓]\n2p [↑↓][↑↓][↑↓]");
    assert!(ok("V+").report().contains("would give [Ar] 3d³ 4s¹. NIST lists"));
}

/// Configurations that notes give as the result of the textbook rule.
fn textbook_note(s: &str) -> Option<String> {
    let notes = ok(s).notes;
    let note = notes.iter().find(|n| n.contains("textbook rule"))?;
    Some(note.split_once("would give ")?.1.split_once(". NIST")?.0.into())
}

/// The textbook rule gives [Xe] 4f^n for all Ln3+: Wikipedia "Lanthanide", row "Ln3+
/// electron configuration" (4f0 to 4f14), and Open University, "Metals in medicine",
/// section 3.5 (Nd3+ 4f3, Eu3+ 4f6). NIST has the same, so there is no exception.
#[test]
fn lanthanide_3_plus_ions_are_no_exceptions() {
    let digits = ["", "¹", "²", "³", "⁴", "⁵", "⁶", "⁷", "⁸", "⁹", "¹⁰", "¹¹", "¹²", "¹³", "¹⁴"];
    for (n, power) in digits.iter().enumerate() {
        let a = ok(&format!("{}^3+", symbol(57 + n as u8)));
        assert_eq!(a.short(true), if n == 0 { "[Xe]".into() } else { format!("[Xe] 4f{power}") });
        assert!(a.notes.is_empty(), "{}: {:?}", a.symbol, a.notes);
    }
    // NIST ground shells; the reported actinides lose 7s, then 6d, then 5f
    for (s, expected) in [("Pu3+", "[Rn] 5f5"), ("Am3+", "[Rn] 5f6"), ("Bk3+", "[Rn] 5f8"), ("U4+", "[Rn] 5f2"), ("Pu4+", "[Rn] 5f4"), ("Ce4+", "[Xe]"), ("Lu4+", "[Xe] 4f13")] {
        assert_eq!((ok(s).short(false), ok(s).notes), (expected.into(), vec![]), "{s}");
    }
}

/// Real exceptions keep their note. Outer electrons removed by hand from the NIST atoms:
/// V 3d3 4s2, Ni 3d8 4s2, La 5d 6s2, Lu 4f14 5d 6s2, Th 6d2 7s2.
#[test]
fn textbook_rule_in_notes() {
    for (s, rule) in [("V+", "[Ar] 3d³ 4s¹"), ("Ni+", "[Ar] 3d⁸ 4s¹"), ("La+", "[Xe] 5d¹ 6s¹"), ("Lu+", "[Xe] 4f¹⁴ 5d¹ 6s¹"), ("Th+", "[Rn] 6d² 7s¹")] {
        assert_eq!(textbook_note(s).as_deref(), Some(rule), "{s}");
    }
    // The rule never opens the noble-gas core of the atom, and it never agrees with NIST.
    for z in 1..=118u8 {
        let core = NOBLE.into_iter().rev().find(|g| *g < z);
        for q in 1..=i32::from(z) {
            let ion = ion_plain(z, q);
            let Some(rule) = configure(&ion, "", "").is_ok().then(|| textbook_note(&ion)).flatten() else { continue };
            assert!(rule.starts_with(&format!("[{}]", symbol(core.unwrap()))), "{ion}: {rule}");
            assert_ne!(rule, ok(&ion).short(true), "{ion}");
        }
    }
}

/// NIST ASD, Th II levels, read 2026-12-24: 0 cm-1 is 6d.7s2 2D3/2 (levels strongly
/// mixed); 6d2.(3F).7s 4F5/2 is at 1521.9 cm-1.
#[test]
fn thorium_1_plus() {
    assert_eq!(ok("Th+").short(false), "[Rn] 6d1 7s2");
}

/// NIST column "Ground Level", copied by script. 2S+1 is given for all levels in LS
/// notation; a note appears exactly where it differs from the count by Hund's rule.
#[test]
fn spin_of_every_nist_ground_level() {
    let (mut checked, mut noted) = (0, 0);
    for line in include_str!("../testdata/nist-ground-levels.tsv").lines().filter(|l| !l.starts_with('#')) {
        let (z, levels) = line.split_once('\t').unwrap();
        for (q, level) in levels.split('|').enumerate() {
            let Ok(a) = configure(z, &format!("{q}+"), "") else { continue };
            let note = a.notes.iter().find(|n| n.contains("Hund's rule"));
            let digits: String = level.chars().take_while(char::is_ascii_digit).collect();
            // jj notation, or only J
            let ls = level[digits.len()..].starts_with(|c: char| c.is_ascii_uppercase());
            let Some(multiplicity) = digits.parse::<u8>().ok().filter(|_| ls) else {
                assert!(note.is_none(), "{z} {q}+ {level}");
                continue;
            };
            assert_eq!(note.is_some(), multiplicity != a.unpaired + 1, "{z} {q}+ {level}");
            if let Some(note) = note {
                let letter = level.chars().nth(digits.len()).unwrap();
                assert!(note.contains(&format!("is {}{letter},", superscript(&digits))), "{z} {q}+ {level}: {note}");
                noted += 1;
            }
            checked += 1;
        }
    }
    assert_eq!((checked, noted), (5483, 96));
}

/// Ce: NIST, 1G4. Sc- and Y-: 1D2 in the 2022 review, Table 3. La- 3F2 and Hf- 4G5/2
/// there have the spin that Hund's rule gives.
#[test]
fn singlets_with_two_open_subshells() {
    noted("Ce", 58, 0, "gives 2 unpaired electrons. The ground term of Ce is ¹G, so their spins cancel and the total spin is zero.");
    noted("Sc-", 21, -1, "The ground term of Sc⁻ is ¹D,");
    noted("Y-", 39, -1, "The ground term of Y⁻ is ¹D,");
    for (s, unpaired) in [("La-", 2), ("Hf-", 3)] {
        assert_eq!(ok(s).unpaired, unpaired);
        assert!(!ok(s).notes.iter().any(|n| n.contains("Hund")), "{s}");
    }
}

/// Both reviews of negative ions: N- (2p4 3P) is not bound, EA = -0.07 eV (1999) or < 0 (2022).
#[test]
fn unbound_nitrogen_ion() {
    noted("N-", 7, -1, "N⁻ is not a stable ion");
    assert_eq!(ok("N-").short(false), "[He] 2s2 2p4");
    assert!(ok("N^3-").notes.is_empty() && ok("P-").notes.is_empty());
}

/// The mercury(I) ion is Hg2^2+ (Wikipedia, "Mercury (element)"); a space keeps the number of
/// atoms and the charge apart.
#[test]
fn ambiguous_number_of_atoms_and_charge() {
    for s in ["Hg2 2+", "Fe2 3+", "Fe 2 3+", "Hg 2 2+", "Hg2  +2", "Hg2 ²⁺", "O2 2-", "Fe(2 3+)", "Hg2\u{a0}2+", "Fe 2 3"] {
        assert!(err(s).contains("not a single atom"), "{s}: {}", err(s));
    }
    noted("Hg22+", 80, 22, "not as the molecular ion Hg2^2+");
    noted("Fe10+", 26, 10, "not as the molecular ion Fe10^+");
    noted("O2 -", 8, -2, "not as the molecular ion O2^-");
    noted(" O2-", 8, -2, "not as the molecular ion O2^-");
    noted("O2- ion", 8, -2, "not as the molecular ion O2^-");
    assert!(err("O22-").contains("not as the molecular ion O2^2-"));
    for s in ["Hg^22+", "Hg 22+", "Hg2+", "O 2-", "Fe 3 +"] {
        assert!(ok(s).notes.iter().all(|n| !n.contains("molecular")), "{s}");
    }
    assert!(configure("Hg", "2 2+", "").unwrap_err().contains("not a whole number with a sign"));
    assert_eq!(configure("Hg", "2 +", "").unwrap().charge, 2);
}

/// Latin names: Wikipedia "Chemical symbol". Ion names: LibreTexts "Ionic Nomenclature",
/// table "The Common System of Cation Names" (cobalt and mercury are not in it).
#[test]
fn latin_and_older_names() {
    for (s, z) in [("natrium", 11), ("Kalium", 19), ("ferrum", 26), ("cuprum", 29), ("argentum", 47), ("stannum", 50), ("stibium", 51), ("aurum", 79), ("hydrargyrum", 80), ("plumbum", 82)] {
        is(s, z, 0);
    }
    for (s, z, q) in [
        ("ferrous", 26, 2), ("ferric ion", 26, 3), ("cuprous", 29, 1), ("cupric", 29, 2), ("stannous", 50, 2), ("stannic", 50, 4),
        ("plumbous", 82, 2), ("plumbic", 82, 4), ("chromous", 24, 2), ("chromic", 24, 3), ("aurous", 79, 1), ("auric", 79, 3),
        ("cobaltous", 27, 2), ("cobaltic", 27, 3), ("mercuric", 80, 2), ("ferric 3+", 26, 3),
    ] {
        is(s, z, q);
    }
    assert!(err("ferric 2+").contains("means Fe³⁺"));
    assert!(err("mercurous").contains("Hg2^2+, is not a single atom"));
    // Suggestions only for near misses
    for (s, hint) in [("berilium", "beryllium"), ("flourine", "fluorine"), ("potasium", "potassium")] {
        assert!(err(s).contains(&format!("Did you mean {hint}")), "{s}: {}", err(s));
    }
    for s in ["nitrium", "none", "titan", "mangan"] {
        assert!(!err(s).contains("Did you mean"), "{s}: {}", err(s));
    }
}

/// Iron has 26 electrons. Wikipedia, "Oxidation state": oxygen in most compounds is -2, (-II).
#[test]
fn oxidation_states() {
    assert!(err("Fe(XXVII)").contains("iron has only 26 electrons, so the charge cannot be above 26+"));
    assert!(err("Fe XXVIII").contains("cannot be above 26+"));
    assert!(err("Fe(-II)").contains("Fe²⁻ is not supported") && !err("Fe(-II)").contains("molecule"));
    is("O(-II)", 8, -2);
    is("Fe(+III)", 26, 3);
    assert!(err("Fe -II").contains("write Fe^2-"));
    // Fe XIV is Fe13+ in spectroscopy
    let e = err("Fe(XIV)");
    assert!(e.contains("For the charge 14+ write Fe^14+") && e.contains("charge 13+, write Fe^13+"), "{e}");
    assert!(err("Fe XXVII").contains("27+ is not possible for iron. For the spectrum name, charge 26+, write Fe^26+"));
    for s in ["KI", "Fe L", "Fe CI", "Fe(CL)"] {
        assert!(err(s).contains("not a single atom"), "{s}: {}", err(s));
    }
}

#[test]
fn numbers_with_exponent() {
    for s in ["1e2", "2E1", "26e0"] {
        assert!(err(s).contains(&format!("\"{s}\" is not an element. An atomic number is one whole number")), "{s}: {}", err(s));
    }
}

/// 56Fe, 238U, 14C and 35Cl are known isotopes; the charge does not depend on them.
#[test]
fn isotope_with_charge() {
    for (s, z, q) in [
        ("Fe-56 3+", 26, 3), ("Fe-56^3+", 26, 3), ("Fe-56(III)", 26, 3), ("iron-56 3+", 26, 3), ("uranium-238 4+", 92, 4),
        ("uranium 238 4+", 92, 4), ("C-14 4-", 6, -4), ("H-2 +", 1, 1), ("Cl-35 - ion", 17, -1), ("chloride-35", 17, -1), ("chloride-35 -", 17, -1),
    ] {
        noted(s, z, q, "mass number");
    }
    assert!(err("Fe-56 ion").contains("charge of the iron ion is missing"));
    assert!(err("Fe-56 3").contains("has no sign"));
    assert!(err("Fe-5 3+").contains("is not a charge"));
}
