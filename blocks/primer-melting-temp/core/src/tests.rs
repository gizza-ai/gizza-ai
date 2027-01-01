use super::*;

/// (primer, nM, Na mM, Mg mM, dNTP mM, nearest neighbor, GC formula, Wallace).
/// Calculated with Biopython 1.89, Bio.SeqUtils.MeltingTemp:
/// Tm_NN(nn_table=DNA_NN3, saltcorr=5, dnac1=dnac2=nM/2; for self-complementary primers
/// selfcomp=True, dnac1=nM), Tm_GC(valueset=3) and Tm_Wallace.
/// The nearest-neighbor values are the same to 0.001 in Primer3's oligotm.c
/// (santalucia_auto table, santalucia salt correction).
const REFERENCE: &[(&str, f64, f64, f64, f64, f64, f64, f64)] = &[
    ("GTAAAACGACGGCCAGT", 50.0, 10.0, 3.00, 0.00, 56.0506, 52.5133, 52.0),
    ("CAGGAAACAGCTATGAC", 1.0, 1000.0, 2.00, 0.80, 52.0028, 61.9786, 50.0),
    ("TAATACGACTCACTATAGGG", 100000.0, 10.0, 100.00, 20.00, 71.5370, 64.7269, 56.0),
    ("GGAATTCC", 250.0, 115.0, 1.00, 1.60, 14.6837, 2.0326, 24.0),
    ("CGCGAATTCGCG", 250.0, 69.0, 1.50, 0.80, 52.0499, 39.7833, 40.0),
    ("AAAAAAAAAAAA", 50.0, 50.0, 2.00, 0.80, 21.7608, 12.9455, 24.0),
    ("GCGCGCGCGCGCGCGC", 250.0, 69.0, 3.00, 0.00, 81.3549, 71.0537, 64.0),
    ("CAGCTTAGT", 50.0, 115.0, 1.50, 0.00, 19.2122, 15.0652, 26.0),
    ("TATCAGAAGATTGATTGTGTG", 1000.0, 69.0, 0.00, 0.00, 51.0184, 43.7487, 56.0),
    ("GTGGGTAGATCCTGTAGACG", 500.0, 1000.0, 2.00, 0.80, 69.7809, 71.1904, 62.0),
    ("AGCGGTTGT", 100000.0, 50.0, 0.00, 0.00, 44.6919, 7.6807, 28.0),
    ("GGACCGAGTTATGACTTATTAGTCGCAGGAGGCTAGACACGCTGAAATCTTATAGTTAGA", 100000.0, 50.0, 100.00, 20.00, 89.8078, 88.8550, 172.0),
    ("TTGTTTCTCAGTTA", 1000.0, 69.0, 100.00, 20.00, 51.4521, 45.9592, 36.0),
    ("GATGGAGGCCAGAATAACTTGGCGCATCGACCCTGACGACATCGA", 1000.0, 50.0, 1.00, 1.60, 73.4759, 67.6807, 140.0),
    ("CATTACGCCCGACGCTAATT", 500.0, 50.0, 2.00, 0.80, 62.4964, 55.9455, 60.0),
    ("AGCCCCTGGGCAA", 1000.0, 10.0, 0.00, 0.00, 44.9263, 24.7615, 44.0),
    ("TCCATCGAGTTAAAAGCTCGT", 50.0, 115.0, 1.50, 0.00, 59.7601, 57.2715, 60.0),
    ("AGATGGATAACCCGGTAGTGGTGAC", 500.0, 1.0, 1.50, 0.00, 65.8396, 62.0449, 76.0),
    ("CAACTAAGGAAGATTGAGTGACGAC", 250.0, 69.0, 1.50, 0.00, 62.8753, 61.4909, 72.0),
    ("CCTAAATCTGGGTCTGTTGTATGTTGCCGCAACACTGATGGACCA", 200.0, 1000.0, 1.50, 0.00, 87.1449, 87.5330, 134.0),
    ("GAGAGCCCCTGTGAAAGATC", 50.0, 1.0, 2.00, 0.80, 56.6240, 55.7262, 62.0),
    ("CGGAACCTGTTCTGTGTCTG", 250.0, 1000.0, 1.50, 0.00, 70.6395, 71.2886, 62.0),
    ("TTACGTGCGAGGCTCAATTGCTTCTCCTTAGCCAGGACCTGTTAA", 1.0, 10.0, 1.50, 0.80, 70.8678, 70.6577, 134.0),
    ("GAGTCCCGCACTAAGCATCCGGGAATCAAATGAATCTAACTCTTC", 1.0, 1.0, 1.50, 0.00, 69.7796, 71.8582, 132.0),
    ("TACGGAGTAAAGTTATGGAGCATAACCTACTTAGTGTACAACCTA", 1.0, 69.0, 1.50, 0.00, 67.8478, 70.9398, 124.0),
    ("CCGGGACGATCTAGAGGGGCGTTTT", 1.0, 50.0, 1.00, 1.60, 57.6863, 57.5029, 80.0),
    ("AATGCGCGCATTACGTCG", 250.0, 50.0, 1.00, 1.60, 56.5628, 45.1807, 56.0),
    ("GCCGCTGACTTCC", 50.0, 10.0, 0.00, 0.00, 36.8668, 24.7615, 44.0),
    ("TATCATATGTTTTGCGCC", 1.0, 1000.0, 1.50, 0.80, 53.6651, 60.6342, 50.0),
    ("GCTCGCTTTAAACAAAATAGG", 250.0, 50.0, 0.00, 0.00, 50.2804, 43.3791, 58.0),
    ("TGATGTGGGCGGCTCCTCGCT", 250.0, 10.0, 0.00, 0.00, 56.8559, 43.4905, 70.0),
    ("CGATCTACTGTGT", 100000.0, 50.0, 0.00, 0.00, 48.5680, 26.9029, 38.0),
    ("GCAAGGGTGGCACATTTG", 1000.0, 69.0, 0.00, 0.00, 57.7400, 47.5027, 56.0),
    ("TATTCTGAAGCTTCAGAATA", 100000.0, 50.0, 2.00, 0.80, 61.3740, 47.7455, 52.0),
    ("TCTGCCACAGTTCCCGTTAACGGGAACTGTGGCAGA", 50.0, 1000.0, 1.50, 0.80, 86.6880, 86.2175, 112.0),
    ("TTCAGTCAATCCGGATTGACTGAA", 500.0, 1000.0, 1.50, 0.80, 74.1701, 71.1481, 68.0),
];

fn at(primer: f64, sodium: f64, magnesium: f64, dntp: f64) -> Conditions {
    Conditions { primer, sodium, magnesium, dntp }
}

fn get(s: &str) -> Outcome {
    calculate(s, Conditions::default()).unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn error(s: &str) -> String {
    calculate(s, Conditions::default()).map(|o| o.sequence).expect_err(s)
}

fn near(s: Span, v: f64) -> bool {
    s.min == s.max && (s.min - v).abs() < 0.0501
}

#[test]
fn biopython_and_primer3() {
    for &(s, c, na, mg, dntp, nn, gc, wallace) in REFERENCE {
        let o = calculate(s, at(c, na, mg, dntp)).unwrap();
        assert!(near(o.nearest_neighbor, nn), "{s}: {:?}, {nn}", o.nearest_neighbor);
        assert!(near(o.gc_formula, gc), "{s}: {:?}, {gc}", o.gc_formula);
        assert!(near(o.wallace, wallace), "{s}: {:?}, {wallace}", o.wallace);
    }
}

/// OpenWetWare, "Primer Tm estimation methods", column SantaLucia '98 of the example table, and
/// its column for 2 × AT + 4 × GC. Primer3's old defaults: 50 nM, 50 mM.
#[test]
fn openwetware_table() {
    for (s, nn, wallace) in [("TTGCTGACAGGATGCAGAAG", 52.4, 60.0), ("GATCGGTGCTAAGTTCTGGGA", 53.7, 64.0)] {
        let o = get(s);
        assert_eq!((o.nearest_neighbor.min, o.wallace.min), (nn, wallace), "{s}");
    }
}

/// The docstrings of Biopython: Tm_Wallace('ACGTTGCAATGCCGTA') is 48.0, and Tm_NN with its
/// defaults (Na=50, dnac1=dnac2=25, table DNA_NN3) returns 48.448 when run.
#[test]
fn biopython_docstring() {
    let o = get("ACGTTGCAATGCCGTA");
    assert_eq!((o.wallace.min, o.nearest_neighbor.min), (48.0, 48.4));
    assert_eq!(get("ACGT TGCA ATGC CGTA").wallace.min, 48.0);
}

/// Table 2 of SantaLucia (1998) as copied in Biopython (DNA_NN3) and in Primer3
/// (SantaLucia_1998_dH and _dS): both strands of every pair.
#[test]
fn table_values() {
    for (pair, h, s) in [
        ("AA", -7.9, -22.2), ("AT", -7.2, -20.4), ("TA", -7.2, -21.3), ("CA", -8.5, -22.7), ("GT", -8.4, -22.4),
        ("CT", -7.8, -21.0), ("GA", -8.2, -22.2), ("CG", -10.6, -27.2), ("GC", -9.8, -24.4), ("GG", -8.0, -19.9),
    ] {
        let code = |c: u8| b"ACGT".iter().position(|b| *b == c).unwrap() as u8;
        let p: Vec<u8> = pair.bytes().map(code).collect();
        // The same pair read on the other strand.
        let q: Vec<u8> = p.iter().rev().map(|b| 3 - b).collect();
        for p in [p, q] {
            let (dh, ds) = NN[p[0] as usize][p[1] as usize];
            assert_eq!((dh as f64 / -10.0, ds as f64 / -10.0), (h, s), "{pair}");
        }
    }
}

/// Dickerson dodecamer: 2 × 0.1 + 4 × −10.6 + 2 × −9.8 + 2 × −8.2 + 2 × −7.9 − 7.2 = −101.2, and
/// −5.6 − 1.4 − 108.8 − 48.8 − 44.4 − 44.4 − 20.4 = −273.8 with the published table, by hand.
#[test]
fn symmetry_and_initiation() {
    let o = get("CGCGAATTCGCG");
    assert_eq!(o.thermodynamics, Some((-101.2, -273.8)));
    assert_eq!((o.self_complementary, o.excess_differs()), (1, false));
    assert!(o.warnings.iter().any(|w| w.contains("its own reverse complement")), "{:?}", o.warnings);
    assert!(o.calculation().unwrap().contains("ln(C))"));
    // Odd lengths cannot be self-complementary.
    assert_eq!(get("CGCGATCGCGA").self_complementary, 0);
}

/// Range of the degenerate 16S primer 27F: both variants with Biopython (default settings):
/// AGAGTTTGATCATGGCTCAG 49.3590, AGAGTTTGATCCTGGCTCAG 51.0847.
#[test]
fn degenerate_bases_give_a_range() {
    let o = get("AGAGTTTGATCMTGGCTCAG");
    assert_eq!(o.nearest_neighbor, Span { min: 49.4, max: 51.1 });
    assert_eq!(o.wallace, Span { min: 58.0, max: 60.0 });
    assert_eq!((o.variants, o.thermodynamics), (2, None));
    assert!(o.notes.iter().any(|n| n == "Degenerate bases: M = A/C."));
    // Each code stands for the bases of the IUPAC table (NC-IUB 1984).
    for (code, set) in [("R", "AG"), ("Y", "CT"), ("S", "CG"), ("W", "AT"), ("K", "GT"), ("M", "AC"), ("B", "CGT"), ("D", "AGT"), ("H", "ACT"), ("V", "ACG"), ("N", "ACGT")] {
        let single: Vec<f64> = set.chars().map(|b| get(&format!("GATTACA{b}GATTACA")).nearest_neighbor.min).collect();
        let o = get(&format!("GATTACA{code}GATTACA"));
        let (min, max) = (single.iter().copied().fold(f64::MAX, f64::min), single.iter().copied().fold(f64::MIN, f64::max));
        assert_eq!((o.nearest_neighbor, o.variants), (Span { min, max }, set.len()), "{code}");
    }
    assert_eq!(get("NNNNNNGATTACA").variants, 4096);
    assert!(error("NNNNNNRGATTACA").contains("more than 4096"));
    assert!(error(&"N".repeat(60)).contains("more than 4096"));
}

/// Inputs that can mean two things: refused, or read one way with a note.
#[test]
fn two_readings() {
    // 1. Two lines or two long parts: one primer or two.
    assert!(error("GTAAAACGACGGCCAGT\nCAGGAAACAGCTATGAC").contains("2 lines"));
    assert!(error("GTAAAACGACGGCCAGT CAGGAAACAGCTATGAC").contains("one primer or several"));
    assert!(error("GTAAAACGACGGCCAGT, CAGGAAACAGCTATGAC").contains("without separators"));
    let o = get("GTAAAACGAC GGCCAGT");
    assert_eq!(o.sequence, "GTAAAACGACGGCCAGT");
    assert!(o.notes[0].contains("2 parts were read as one primer of 17 bases"));
    // 2. The direction: the nearest-neighbor Tm of the reversed order is different.
    let plain = get("GTAAAACGACGGCCAGT");
    for s in ["3'-TGACCGGCAGCAAAATG-5'", "3′ TGACCGGCAGCAAAATG 5′", "3-TGACCGGCAGCAAAATG-5", "3'TGACCGGCAGCAAAATG", "TGACCGGCAGCAAAATG–5’"] {
        let o = get(s);
        assert_eq!((&o.sequence, o.nearest_neighbor), (&plain.sequence, plain.nearest_neighbor), "{s}");
        assert!(o.notes[0].contains("turned around"), "{s}");
    }
    for s in ["5'-GTAAAACGACGGCCAGT-3'", "5´GTAAAACGACGGCCAGT3´", "5-gtaaaacgacggccagt-3", " 5' GTAAAACGACGGCCAGT", "GTAAAACGACGGCCAGT-3'"] {
        let o = get(s);
        assert_eq!((&o.sequence, o.notes.len()), (&plain.sequence, 0), "{s}");
    }
    assert!(error("5'-GTAAAACGACGGCCAGT-5'").contains("Both ends are marked 5'"));
    // 3. A 3 or 5 without a prime at one end only: a mark or a number in a list.
    for s in ["3 GTAAAACGACGGCCAGT", "5. GTAAAACGACGGCCAGT", "GTAAAACGACGGCCAGT5"] {
        assert!(error(s).contains("Leave out numbers"), "{s}");
    }
    // 4. Lower case: a tail or just typing.
    assert!(get("gaattcGTAAAACGACGGCCAGT").notes[0].contains("only the part that binds"));
    // 5. U: RNA, or a DNA primer typed as RNA. 6. I: inosine.
    assert!(error("GUAAAACGACGGCCAGU").contains("write T instead of U"));
    assert!(error("GTAAAICGACGGCCAGT").contains("Write N instead"));
    // 7. Units: 0.25 µM as nM, 0.05 M as mM, 200 µM of each dNTP, 1500 µM.
    for (c, hint) in [
        (at(0.25, 50.0, 0.0, 0.0), "0.25 µM, enter 250."),
        (at(50.0, 0.05, 0.0, 0.0), "0.05 M, enter 50."),
        (at(50.0, 50.0, 1500.0, 0.0), "1500 µM, enter 1.5."),
        (at(50.0, 50.0, 0.0015, 0.0), "0.0015 M, enter 1.5."),
        (at(50.0, 50.0, 1.5, 200.0), "200 µM, enter 0.2."),
    ] {
        let e = calculate("GTAAAACGACGGCCAGT", c).unwrap_err();
        assert!(e.contains(hint), "{e}");
    }
    let o = calculate("GTAAAACGACGGCCAGT", at(50.0, 50.0, 1.5, 0.2)).unwrap();
    assert!(o.notes[0].contains("all four dNTPs together (0.2 mM of each is 0.8 mM)"));
    // 8. A gene name made of letters that are also degenerate bases.
    assert!(get("ACTB GTAAAACGACGGCCAGT").notes.iter().any(|n| n.contains("B = C/G/T")));
}

#[test]
fn wrong_sequences() {
    for (s, message) in [
        ("", "Enter the sequence"),
        (" \n ", "Enter the sequence"),
        ("5'-3'", "has 0 bases"),
        ("ACGTACG", "has 7 bases"),
        ("Fwd: GTAAAACGACGGCCAGT", "without a name"),
        ("GTAAAACGAXGGCCAGT", "\"X\" (character 10"),
        ("/5Phos/GTAAAACGACGGCCAGT", "without modifications"),
        ("GTAAAACGACGG*C*C", "without modifications"),
        ("GTA-AAA-CGA", "Leave out dashes"),
        ("1 GTAAAACGAC 11 GGCCAGT", "Leave out numbers"),
        ("GTAАAACGACGGCCAGT", "U+0410"),
        ("é😀GTAAAACGAC", "U+00E9"),
        (">M13 GTAAAACGACGGCCAGT", "on the line below"),
        (">a\nGTAAAACGACGGCCAGT\n>b\nCAGGAAACAGCTATGAC", "more than one FASTA"),
    ] {
        let e = error(s);
        assert!(e.contains(message), "{s}: {e}");
    }
    assert!(error(&"ACGT".repeat(16)).contains("64 bases, the limit is 60"));
    assert!(error(&"é".repeat(MAX_CHARS + 1)).contains("longer than 1000 characters"));
    assert_eq!((get("ACGTACGT").length, get(&"ACGT".repeat(15)).length), (8, 60));
    let o = get(">M13 forward\nGTAAAACGACGG\r\nCCAGT\n");
    assert_eq!(o.sequence, "GTAAAACGACGGCCAGT");
    assert!(o.notes[0].contains("read as a name"));
}

#[test]
fn wrong_conditions() {
    let s = "GTAAAACGACGGCCAGT";
    for c in [
        at(0.0, 50.0, 0.0, 0.0), at(-5.0, 50.0, 0.0, 0.0), at(100001.0, 50.0, 0.0, 0.0), at(f64::NAN, 50.0, 0.0, 0.0),
        at(50.0, -50.0, 0.0, 0.0), at(50.0, 1001.0, 0.0, 0.0), at(50.0, 50.0, -1.0, 0.0), at(50.0, 50.0, 0.0, 21.0),
        at(50.0, f64::INFINITY, 0.0, 0.0),
    ] {
        let e = calculate(s, c).unwrap_err();
        assert!(e.contains("must be") && !e.contains("inf") && !e.contains("NaN"), "{c:?}: {e}");
    }
    assert!(calculate(s, at(50.0, 0.0, 0.0, 0.0)).unwrap_err().contains("no salt left"));
    assert!(calculate(s, at(50.0, 0.0, 1.0, 1.0)).unwrap_err().contains("no salt left"));
    assert!(calculate(s, at(50.0, 0.0, 1.5, 0.0)).is_ok());
    for c in [at(1.0, 1.0, 0.0, 0.0), at(100000.0, 1000.0, 100.0, 20.0)] {
        assert!(calculate(s, c).is_ok());
    }
}

/// Stretches worked out by hand from the reverse complement.
#[test]
fn self_complementary_stretches() {
    // The reverse complement is ACTGGCCGTCGTTTTAC: only GGCC is in both.
    let o = get("GTAAAACGACGGCCAGT");
    assert_eq!(o.stretch, "GGCC");
    assert!(o.checks.iter().any(|c| c.contains("at most 4 bases")));
    // GAATTC inside; at the 3' end only the last A finds a T.
    let o = get("ACAGAATTCACAACAACA");
    assert_eq!((o.stretch.as_str(), o.stretch_3), ("GAATTC", 1));
    assert!(o.warnings.iter().any(|w| w.contains("stretch of 6 bases (GAATTC)")), "{:?}", o.warnings);
    // AGCT at the 3' end.
    let o = get("CACAACCACAACCAAGCT");
    assert_eq!(o.stretch_3, 4);
    assert!(o.warnings.iter().any(|w| w.contains("the last 4 bases")), "{:?}", o.warnings);
    // The two ends pair: GGGTTT with AAACCC.
    let o = get("GGGTTTACACACACAAACCC");
    assert_eq!((o.stretch.len(), o.stretch_3), (6, 6));
    assert_eq!(get("AAAAAAAAAAAA").stretch, "");
    assert_eq!(get("CGCGAATTNNCG").self_complementary, 1);
}

#[test]
fn length_and_gc_checks() {
    for (s, text) in [
        ("GATTACAGATTACAGCC", "17 bases, shorter"),
        ("GATTACAGATTACAGCCA", "18 bases, within"),
        (&"GATTACAGCC".repeat(3), "30 bases, within"),
        (&("GATTACAGCC".repeat(3) + "A"), "31 bases, longer"),
        ("GCGCGCGCGCGCAAAAAAAA", "60%, within"),
        ("GCGCGCGCAAAAAAAAAAAA", "40%, within"),
        ("GCGCGCGCGCGCGAAAAAAA", "65%, above"),
        ("GCGCGCGAAAAAAAAAAAAA", "35%, below"),
        ("GCGCGCGNAAAAAAAAAAAA", "35 to 40%, partly outside"),
    ] {
        let o = get(s);
        let list = if text.contains("within") { &o.checks } else { &o.warnings };
        assert!(list.iter().any(|c| c.contains(text)), "{s}: {list:?}");
    }
    let has = |s: &str, text: &str| get(s).notes.iter().any(|n| n.contains(text));
    assert!(has(&"GATTACA".repeat(3), "Do not use the Wallace") && !has("GATTACAGATTACAGATTAC", "Do not use"));
    assert!(has("GATTACAGATTAC", "Do not use the GC formula") && !has("GATTACAGATTACA", "Do not use"));
}

/// 52.4, 60 and 50% are the reference values above; ΔH and ΔS are Biopython's sums before the salt.
#[test]
fn text_report() {
    assert_eq!(
        get("ttgctgacag gatgcagaag").report(),
        "Tm, nearest neighbor: 52.4 °C (best estimate)
Tm, GC formula: 46.7 °C (rough)
Tm, Wallace rule: 60 °C (rough)

Primer: 5'-TTGCTGACAGGATGCAGAAG-3'
Length: 20 bases
GC content: 50%
Conditions: 50 nM primer, 50 mM Na+

Checks passed:
- Length: 20 bases, within the usual 18 to 30 for a PCR primer.
- GC content: 50%, within the usual 40 to 60%.
- Self-complementary stretch: at most 4 bases in a row, less than the 6 (or 4 at the 3' end) that get a warning.

Notes:
- The spaces were left out: the 2 parts were read as one primer of 20 bases.

Methods:
- Nearest neighbor: SantaLucia 1998 table and salt correction, primer concentration counted as C ÷ 4.
- With C instead of C ÷ 4, for a primer in large excess over its target: 54.3 °C.
- Tm = 1000 × ΔH ÷ (ΔS + 0.368 × 19 × ln[Na+] + 1.987 × ln(C ÷ 4)) − 273.15, with ΔH = −154.9 kcal/mol, ΔS = −418.7 cal/(mol·K), [Na+] = 0.05 M, C = 50 × 10^-9 M.
- GC formula: 81.5 + 0.41 × %GC − 675 ÷ length + 16.6 × log10[Na+].
- Wallace rule: 2 °C × (A+T) + 4 °C × (G+C), without salt or concentration."
    );
}

#[test]
fn no_negative_zero() {
    // Scan concentrations until a value rounds to 0.
    for c in 1..3000 {
        let o = calculate("TATATATA", at(c as f64, 50.0, 0.0, 0.0)).unwrap();
        assert!(!o.report().contains("-0 "), "{c}");
    }
}
