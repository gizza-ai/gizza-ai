use super::*;

fn ok(value: &str) -> Conversion {
    convert(value).unwrap_or_else(|e| panic!("{value}: {e}"))
}

fn err(value: &str) -> String {
    match convert(value) {
        Ok(c) => panic!("{value} was accepted: {}", c.summary),
        Err(e) => e,
    }
}

/// Nathan et al., Diabetes Care 2008;31:1473-1478, table 2 (PMC2742903): A1C, eAG in mg/dL and
/// its 95% limits, eAG in mmol/L and its 95% limits.
const ADAG: [(&str, &str, [f64; 2], &str, [f64; 2]); 8] = [
    ("5%", "97", [76.0, 120.0], "5.4", [4.2, 6.7]),
    ("6%", "126", [100.0, 152.0], "7.0", [5.5, 8.5]),
    ("7%", "154", [123.0, 185.0], "8.6", [6.8, 10.3]),
    ("8%", "183", [147.0, 217.0], "10.2", [8.1, 12.1]),
    ("9%", "212", [170.0, 249.0], "11.8", [9.4, 13.9]),
    ("10%", "240", [193.0, 282.0], "13.4", [10.7, 15.7]),
    ("11%", "269", [217.0, 314.0], "14.9", [12.0, 17.5]),
    ("12%", "298", [240.0, 347.0], "16.5", [13.3, 19.3]),
];

#[test]
fn adag_table_2() {
    for (a1c, mg, mg_range, mmol, mmol_range) in ADAG {
        let c = ok(a1c);
        assert!(c.summary.ends_with(&format!("means an estimated average glucose of {mg} mg/dL ({mmol} mmol/L).")), "{}", c.summary);
        let r = c.range_95_percent.unwrap();
        assert_eq!((r.mg_per_dl, r.mmol_per_l), (mg_range, mmol_range), "{a1c}");
    }
}

/// The same table backwards: each average gives its A1C.
#[test]
fn adag_table_2_from_glucose() {
    for (a1c, mg, _, mmol, _) in ADAG {
        let a1c = a1c.replace('%', ".0%");
        for value in [format!("{mg} mg/dL"), format!("{mmol} mmol/L")] {
            let c = ok(&value);
            assert!(c.summary.contains(&format!("means an estimated A1C of {a1c} (")), "{}", c.summary);
            assert!(c.range_95_percent.is_none());
        }
    }
}

/// ADA, eAG/A1C Conversion Calculator (professional.diabetes.org/glucose_calc), table, mg/dL.
#[test]
fn ada_table() {
    for (a1c, mg) in [("6%", "126"), ("6.5%", "140"), ("7%", "154"), ("7.5%", "169"), ("8%", "183"), ("8.5%", "197"), ("9%", "212"), ("9.5%", "226"), ("10%", "240")] {
        assert!(ok(a1c).summary.contains(&format!("glucose of {mg} mg/dL")), "{a1c}");
    }
}

/// NGSP (ngsp.org/ifccngsp.asp), table 1: NGSP % and IFCC mmol/mol.
#[test]
fn ngsp_ifcc_table() {
    for (ngsp, ifcc) in [(5, 31), (6, 42), (7, 53), (8, 64), (9, 75), (10, 86), (11, 97), (12, 108)] {
        assert!(ok(&format!("{ngsp}%")).summary.contains(&format!("({ifcc} mmol/mol)")));
        assert!(ok(&format!("{ifcc} mmol/mol")).summary.contains(&format!("({ngsp}.0%)")));
    }
}

/// ADA diagnostic cut-offs: 5.7% is 39 and 6.5% is 48 mmol/mol (Standards of Care, section 2).
#[test]
fn ada_cut_offs() {
    assert!(ok("6.5%").summary.contains("(48 mmol/mol)"));
    assert!(ok("5.7%").summary.contains("(39 mmol/mol)"));
    assert!(ok("48 mmol/mol").summary.contains("(6.5%)"));
}

/// Molar mass of glucose: 180.16 g/mol (PubChem CID 5793), so 1 mmol/L is 18.016 mg/dL.
#[test]
fn glucose_units() {
    assert_eq!(ok("10 mmol/L").average_glucose_mg_per_dl, 180.16);
    assert_eq!(ok("180.16 mg/dL").average_glucose_mmol_per_l, 10.0);
    assert_eq!(ok("1.8016 g/L").average_glucose_mmol_per_l, 10.0);
    assert!(ok("1.54 g/L").summary.starts_with("An average glucose of 1.54 g/L (8.55 mmol/L) means an estimated A1C of 7.0%"));
}

/// By hand from the published equations: 28.7 x 7.2 - 46.7 = 159.94, 1.5944 x 7.2 - 2.594 =
/// 8.88568, 10.93 x 7.2 - 23.5 = 55.196; (200 + 46.7) / 28.7 = 8.59582.
#[test]
fn equations_by_hand() {
    let c = ok("7.2%");
    assert_eq!((c.average_glucose_mg_per_dl, c.average_glucose_mmol_per_l, c.a1c_mmol_per_mol), (159.94, 8.886, 55.196));
    // 0.09148 x 42 + 2.152 = 5.99416; 28.7 x 5.99416 - 46.7 = 125.332. Not the 126 of exactly 6%.
    let c = ok("42 mmol/mol");
    assert_eq!((c.a1c_percent, c.average_glucose_mg_per_dl), (5.994, 125.332));
    let c = ok("200 mg/dL");
    assert_eq!((c.a1c_percent, c.average_glucose_mmol_per_l), (8.596, 11.101));
}

#[test]
fn report() {
    let expected = [
        "An A1C of 7% (53 mmol/mol) means an estimated average glucose of 154 mg/dL (8.6 mmol/L).",
        "",
        "A1C in % (NGSP)              7%",
        "A1C in mmol/mol (IFCC)       53 mmol/mol",
        "Estimated average glucose    154 mg/dL = 8.6 mmol/L",
        "95% of people with this A1C  123 to 185 mg/dL = 6.8 to 10.3 mmol/L",
        "",
        FROM_A1C,
        "",
        "Equation: ADAG study (Nathan et al., Diabetes Care 2008).",
    ];
    assert_eq!(ok("7%").report(), expected.join("\n"));
}

/// Inputs that a person could mean in two ways: refused, and the message has both readings.
#[test]
fn ambiguous_input_is_refused() {
    for (value, messages) in [
        ("7", vec!["7% (A1C)", "7 mmol/L (average glucose)"]),
        ("48", vec!["48 mmol/mol (A1C)", "48 mg/dL (average glucose)"]),
        ("154", vec!["154 mmol/mol (A1C)", "154 mg/dL (average glucose)"]),
        ("12", vec!["12% (A1C)", "12 mmol/mol (A1C)", "12 mmol/L (average glucose)"]),
        ("48%", vec!["from 3 to 20%", "Did you mean 48 mmol/mol (A1C) or 48 mg/dL"]),
        ("7 mmol/mol", vec!["from 10 to 195 mmol/mol", "7% (A1C) or 7 mmol/L"]),
        ("53 mmol/L", vec!["from 2.2 to 29 mmol/L", "53 mmol/mol (A1C) or 53 mg/dL"]),
        ("8.6 mg/dL", vec!["8.6% (A1C) or 8.6 mmol/L (average glucose)?"]),
        ("1.540 mg/dL", vec!["1.54 mg/dL is outside", "Did you mean 1.54 g/L"]),
        ("0.07", vec!["7% (A1C)"]),
        ("0.07%", vec!["Did you mean 7% (A1C)?"]),
        ("53 mmol", vec!["mmol/mol for A1C", "mmol/L for average glucose"]),
        ("154 mg", vec!["write mg/dL"]),
        ("1,540 g/L", vec!["Write 1540 or 1.540."]),
        ("1,234.5 mg/dL", vec!["is not clear"]),
        ("6.5-7%", vec!["more than one number"]),
        ("7% (53 mmol/mol)", vec!["enter only one of them"]),
        ("7/8.6", vec!["more than one number"]),
        ("1 54 mg/dL", vec!["more than one number"]),
        (">14%", vec!["not one exact value"]),
        ("5.2% JDS", vec!["only NGSP"]),
        ("5% IFCC", vec!["only NGSP"]),
        ("100 mg/dL fasting", vec!["fasting value cannot"]),
    ] {
        let e = err(value);
        for message in messages {
            assert!(e.contains(message), "{value}: {e}");
        }
    }
}

/// Accepted, but the result says how it was read or that something looks wrong.
#[test]
fn chosen_reading_is_noted() {
    for (value, summary, note) in [
        ("7,5%", "A1C of 7.5%", "7,5 was read as 7.5, with a decimal comma"),
        ("48 mg/dL", "glucose of 48 mg/dL", "Did you mean 48 mmol/mol (A1C)?"),
        ("12 mmol/mol", "A1C of 12 mmol/mol", "Did you mean 12% (A1C) or 12 mmol/L"),
        ("16%", "A1C of 16%", "Did you mean 16 mmol/L (average glucose)?"),
        ("14%", "A1C of 14%", "covers 5 to 12%"),
        ("130 mmol/mol", "A1C of 130 mmol/mol", "Did you mean 130 mg/dL (average glucose)?"),
        ("4.5%", "A1C of 4.5%", "covers 5 to 12%"),
        ("90 mg/dL", "glucose of 90 mg/dL", "covers 5 to 12%"),
        ("10.5%", "A1C of 10.5%", "Only 1.5% of the samples"),
    ] {
        let c = ok(value);
        assert!(c.summary.contains(summary), "{}", c.summary);
        assert!(c.notes.iter().any(|n| n.contains(note)), "{value}: {:?}", c.notes);
        assert!(c.report().contains(note));
    }
    for value in ["5%", "7%", "10%", "31 mmol/mol", "97 mg/dL", "8.6 mmol/L"] {
        assert!(ok(value).notes.is_empty(), "{value}: {:?}", ok(value).notes);
    }
    assert!(!ok("14%").notes.iter().any(|n| n.contains("Did you mean")));
    // 90 mg/dL is a normal average, so no question about the unit.
    assert_eq!(ok("90 mg/dL").notes.len(), 1);
}

#[test]
fn spellings() {
    for value in ["7%", " 7.0 % ", "+7%", "7％", "7 percent", "7 PCT", "7% A1C", "7% HbA1c", "7% (NGSP)", "7\u{a0}%", "7.%"] {
        assert_eq!(ok(value).input, "7%", "{value}");
    }
    for value in ["53 mmol/mol", "53MMOL/MOL", "53 mmol per mol", "53 mmol\u{2044}mol", "53 mmol/mol Hb"] {
        assert_eq!(ok(value).input, "53 mmol/mol", "{value}");
    }
    for value in ["154 mg/dL", "154mg/dl", "154 MG/DL", "154 mg%", "154 mg per dL"] {
        assert_eq!(ok(value).input, "154 mg/dL", "{value}");
    }
    for value in ["8.6 mmol/L", "8.6mmol/l", "8,6 mmol per liter", "8.6 millimoles per liter"] {
        assert_eq!(ok(value).input, "8.6 mmol/L", "{value}");
    }
}

#[test]
fn limits() {
    for unit in Unit::ALL {
        let (low, high) = unit.limits();
        for v in [low, high] {
            let c = ok(&unit.with(v));
            assert!((2.99..=20.01).contains(&c.a1c_percent), "{}: {}", c.input, c.a1c_percent);
            assert!(c.average_glucose_mg_per_dl > 39.0 && c.average_glucose_mmol_per_l > 2.1);
        }
        for v in [low - 0.01, high + 0.01] {
            assert!(err(&unit.with(v)).contains("outside the limits"));
        }
    }
    assert!(ok(&format!("7.{}%", "0".repeat(97))).summary.contains("154 mg/dL"));
    assert!(err(&format!("7.{}%", "0".repeat(98))).contains("At most 100 characters"));
}

#[test]
fn bad_input() {
    for (value, message) in [
        ("", "Enter a value with its unit"),
        ("  \n", "Enter a value with its unit"),
        ("0%", "must be above 0"),
        ("0 mg/dL", "must be above 0"),
        ("-7%", "is negative"),
        ("\u{2212}7 %", "is negative"),
        ("abc", "does not start with a number"),
        ("é😀\u{301}", "does not start with a number"),
        ("7é😀", "is not known"),
        ("7..5%", "is not clear"),
        ("7 bananas", "is not known"),
        ("1e2 mg/dL", "more than one number"),
        ("NaN%", "does not start with a number"),
        ("99999999999999999999999999", "Which unit"),
        (".", "does not start with a number"),
    ] {
        assert!(err(value).contains(message), "{value}: {}", err(value));
    }
    assert!(err(&"9".repeat(200_000)).len() < 200);
    assert!(err(&"é".repeat(100)).contains('…'));
}

/// No jump and no reversal anywhere inside the limits.
#[test]
fn rising() {
    for unit in Unit::ALL {
        let (low, high) = unit.limits();
        let mut last = 0.0;
        for i in 0..=500 {
            let v = round(low + (high - low) * f64::from(i) / 500.0, 6);
            let c = ok(&unit.with(v));
            assert!(c.average_glucose_mg_per_dl > last, "{}", c.input);
            last = c.average_glucose_mg_per_dl;
        }
    }
}
