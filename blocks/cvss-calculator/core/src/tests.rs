use super::*;

/// Every example in FIRST's "CVSS v3.1 Examples" document (first.org/cvss/v3-1/examples):
/// the vector made from its metric table, and the base score printed above the table.
const FIRST_EXAMPLES: &[(&str, &str, f64)] = &[
    ("CVE-2013-0375", "AV:N/AC:L/PR:L/UI:N/S:C/C:L/I:L/A:N", 6.4),
    ("CVE-2014-3566", "AV:N/AC:H/PR:N/UI:R/S:U/C:L/I:N/A:N", 3.1),
    ("CVE-2012-1516", "AV:N/AC:L/PR:L/UI:N/S:C/C:H/I:H/A:H", 9.9),
    ("CVE-2009-0783", "AV:L/AC:L/PR:H/UI:N/S:U/C:L/I:L/A:L", 4.2),
    ("CVE-2012-0384", "AV:N/AC:L/PR:H/UI:N/S:U/C:H/I:H/A:H", 7.2),
    ("CVE-2015-1098", "AV:L/AC:L/PR:N/UI:R/S:U/C:H/I:H/A:H", 7.8),
    ("CVE-2014-0160", "AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:N/A:N", 7.5),
    ("CVE-2014-6271", "AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", 9.8),
    ("CVE-2008-1447", "AV:N/AC:H/PR:N/UI:N/S:C/C:N/I:H/A:N", 6.8),
    ("CVE-2014-2005", "AV:P/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", 6.8),
    ("CVE-2010-0467", "AV:N/AC:L/PR:N/UI:N/S:C/C:L/I:N/A:N", 5.8),
    ("CVE-2012-1342", "AV:N/AC:L/PR:N/UI:N/S:C/C:N/I:L/A:N", 5.8),
    ("CVE-2013-6014", "AV:A/AC:L/PR:N/UI:N/S:C/C:H/I:N/A:H", 9.3),
    ("CVE-2019-7551", "AV:N/AC:L/PR:L/UI:R/S:C/C:H/I:H/A:H", 9.0),
    ("CVE-2009-0658", "AV:L/AC:L/PR:N/UI:R/S:U/C:H/I:H/A:H", 7.8),
    ("CVE-2011-1265", "AV:A/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", 8.8),
    ("CVE-2014-2019", "AV:P/AC:L/PR:N/UI:N/S:U/C:N/I:H/A:N", 4.6),
    ("CVE-2015-0970", "AV:N/AC:L/PR:N/UI:R/S:U/C:H/I:H/A:H", 8.8),
    ("CVE-2014-0224", "AV:N/AC:H/PR:N/UI:N/S:U/C:H/I:H/A:N", 7.4),
    ("CVE-2012-5376", "AV:N/AC:L/PR:N/UI:R/S:C/C:H/I:H/A:H", 9.6),
    ("CVE-2016-1645", "AV:N/AC:L/PR:N/UI:R/S:U/C:H/I:H/A:H", 8.8),
    ("CVE-2016-0128", "AV:N/AC:H/PR:N/UI:R/S:U/C:H/I:H/A:N", 6.8),
    ("CVE-2016-2118", "AV:N/AC:H/PR:N/UI:R/S:U/C:H/I:H/A:H", 7.5),
    ("CVE-2017-5942", "AV:N/AC:L/PR:N/UI:R/S:C/C:L/I:L/A:N", 6.1),
    ("CVE-2018-18913", "AV:L/AC:L/PR:N/UI:R/S:U/C:H/I:H/A:H", 7.8),
    ("CVE-2016-5558", "AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:L/A:L", 8.6),
    ("CVE-2016-5729", "AV:L/AC:L/PR:H/UI:N/S:C/C:H/I:H/A:H", 8.2),
    ("CVE-2015-2890", "AV:L/AC:L/PR:H/UI:N/S:U/C:N/I:H/A:H", 6.0),
    ("CVE-2018-3652", "AV:P/AC:L/PR:N/UI:N/S:C/C:H/I:H/A:H", 7.6),
    ("CVE-2019-0884 in Internet Explorer", "AV:N/AC:H/PR:N/UI:R/S:U/C:H/I:H/A:H", 7.5),
    ("CVE-2019-0884 in Edge", "AV:N/AC:H/PR:N/UI:R/S:U/C:L/I:L/A:N", 4.2),
];

const CRITICAL: &str = "CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H";

fn ok(vector: &str) -> Scores {
    calculate(vector).unwrap_or_else(|e| panic!("{vector}: {e}"))
}

#[test]
fn examples_of_first() {
    for (name, vector, score) in FIRST_EXAMPLES {
        assert_eq!(ok(&format!("CVSS:3.1/{vector}")).base.score, *score, "{name}");
    }
}

/// All 2,592 base vectors. The scores come from FIRST's own calculator code
/// (first.org/cvss/calculator/cvsscalc31.js), run with Node.js.
#[test]
fn every_base_vector_like_the_calculator_of_first() {
    let mut expected = include_str!("reference/base_scores.txt").split_whitespace();
    let metrics = [("AV", "NALP"), ("AC", "LH"), ("PR", "NLH"), ("UI", "NR"), ("S", "UC"), ("C", "HLN"), ("I", "HLN"), ("A", "HLN")];
    let mut vectors = vec!["CVSS:3.1".to_string()];
    for (key, letters) in metrics {
        vectors = vectors.iter().flat_map(|v| letters.chars().map(move |l| format!("{v}/{key}:{l}"))).collect();
    }
    assert_eq!(vectors.len(), 2592);
    for vector in &vectors {
        assert_eq!(format!("{:.1}", ok(vector).base.score), expected.next().unwrap(), "{vector}");
    }
    assert!(expected.next().is_none());
}

fn compare_full(lines: &str) -> usize {
    let mut count = 0;
    for line in lines.lines() {
        let [vector, base, temporal, environmental] = line.split(' ').collect::<Vec<_>>()[..] else { panic!("{line}") };
        let s = ok(vector);
        let env = s.environmental.map_or("-".to_string(), |e| format!("{:.1}", e.score));
        assert_eq!((format!("{:.1}", s.base.score).as_str(), format!("{:.1}", s.temporal.score).as_str(), env.as_str()), (base, temporal, environmental), "{vector}");
        count += 1;
    }
    count
}

/// Random vectors with metrics of all groups in random order: base, temporal and
/// environmental score from the same code of FIRST.
#[test]
fn full_vectors_like_the_calculator_of_first() {
    assert_eq!(compare_full(include_str!("reference/full_vectors.txt")), 60);
}

/// The same for a large file that is not in the repository: CVSS_VECTORS=path.
#[test]
#[ignore]
fn vectors_from_a_file() {
    let path = std::env::var("CVSS_VECTORS").expect("CVSS_VECTORS");
    println!("{} vectors", compare_full(&std::fs::read_to_string(path).unwrap()));
}

/// Specification, section 7: Roundup(4.02) = 4.1 and Roundup(4.00) = 4.0. Appendix A:
/// 1.200003 is 1.2. The comment in FIRST's code: 0.000001 is 0.0 and 0.000009 is 0.1.
#[test]
fn roundup_with_integers() {
    for (value, expected) in [(4.02, 4.1), (4.0, 4.0), (1.200003, 1.2), (0.000001, 0.0), (0.000009, 0.1), (0.1 + 0.2, 0.3), (10.0, 10.0)] {
        assert_eq!(roundup(value), expected, "{value}");
    }
}

/// Specification, table 14.
#[test]
fn severity_bands() {
    for (score, severity) in [(0.0, "None"), (0.1, "Low"), (3.9, "Low"), (4.0, "Medium"), (6.9, "Medium"), (7.0, "High"), (8.9, "High"), (9.0, "Critical"), (10.0, "Critical")] {
        assert_eq!(rated(score).severity, severity, "{score}");
    }
}

/// The two vectors in section 6 of the specification, scored with FIRST's code: 3.8, and
/// 3.7 with E:F. The second has another order and an explicit X.
#[test]
fn vectors_in_the_specification() {
    let first = ok("CVSS:3.1/AV:N/AC:L/PR:H/UI:N/S:U/C:L/I:L/A:N");
    assert_eq!((first.base.score, first.temporal.score, first.temporal_metrics_set), (3.8, 3.8, false));
    let second = ok("CVSS:3.1/S:U/AV:N/AC:L/PR:H/UI:N/C:L/I:L/A:N/E:F/RL:X");
    assert_eq!((second.base.score, second.temporal.score, second.temporal_metrics_set), (3.8, 3.7, true));
    assert_eq!(second.vector, "CVSS:3.1/AV:N/AC:L/PR:H/UI:N/S:U/C:L/I:L/A:N/E:F");
}

/// Table 16: PR:L is 0.62, or 0.68 if the scope is changed; PR:H 0.27 or 0.5. The scores
/// are from FIRST's code.
#[test]
fn privileges_depend_on_the_scope() {
    let pr = |s: &Scores, key: &str| s.metrics.iter().find(|m| m.metric == key).unwrap().weight;
    for (scope, privileges, weight, score) in [("U", "L", 0.62, 8.8), ("C", "L", 0.68, 9.9), ("U", "H", 0.27, 7.2), ("C", "H", 0.5, 9.1)] {
        let s = ok(&format!("CVSS:3.1/AV:N/AC:L/PR:{privileges}/UI:N/S:{scope}/C:H/I:H/A:H"));
        assert_eq!((pr(&s, "PR"), s.base.score), (Some(weight), score));
    }
    // The modified scope counts for the environmental score, also for an unmodified PR.
    let s = ok("CVSS:3.1/AV:N/AC:L/PR:L/UI:N/S:U/C:H/I:H/A:H/MPR:H/MS:C");
    assert_eq!((pr(&s, "PR"), pr(&s, "MPR"), s.base.score, s.environmental.unwrap().score), (Some(0.62), Some(0.5), 8.8, 9.1));
}

/// FIRST's code: impact -0.218 with a changed scope and no impact, so all scores are 0.
#[test]
fn no_impact_is_zero() {
    let s = ok("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:C/C:N/I:N/A:N/E:H");
    assert_eq!((s.base, s.temporal.score, s.impact_subscore, s.exploitability_subscore), (Score { score: 0.0, severity: "None" }, 0.0, 0.0, 3.9));
}

/// Without environmental metrics there is no environmental score, also if all are X: the
/// formula would give 9.7 here instead of 9.6.
#[test]
fn environmental_score_only_if_set() {
    let v = "CVSS:3.1/AV:N/AC:L/PR:N/UI:R/S:C/C:H/I:H/A:H";
    assert!(ok(v).environmental.is_none());
    let s = ok(&format!("{v}/CR:X/MAV:X/MS:X"));
    assert!(s.environmental.is_none());
    assert_eq!(s.vector, v);
    // FIRST's code: 9.7.
    assert_eq!(ok(&format!("{v}/CR:M")).environmental.unwrap().score, 9.7);
}

fn refused(vector: &str, message: &str) {
    match calculate(vector) {
        Ok(s) => panic!("{vector:?} was accepted: {}", s.summary),
        Err(e) => assert!(e.contains(message), "{vector:?}: {e}"),
    }
}

/// Inputs that a person could mean in two ways and that are refused.
#[test]
fn ambiguous_input_is_refused() {
    let base = "AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H";
    // Which of the two counts? Also if they are the same: the specification forbids it.
    refused("CVSS:3.1/AV:N/AV:L/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", "twice, as AV:N and AV:L");
    refused(&format!("{CRITICAL}/AV:N"), "twice (AV:N)");
    refused(&format!("{CRITICAL}/E:P/E:X"), "twice, as E:P and E:X");
    // v3.0 or v3.1?
    refused(&format!("CVSS:3/{base}"), "could be v3.0 or v3.1");
    // v3.0 has another environmental formula.
    refused(&format!("CVSS:3.0/{base}/CR:H"), "v3.0 vector with environmental metrics");
    // C:C is Complete in v2; C and P are not High or Low here.
    refused("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:C/I:C/A:C", "is from CVSS v2");
    refused("AV:N/AC:M/Au:N/C:P/I:P/A:P", "\"AC:M\" is from CVSS v2");
    refused("AV:N/AC:L/Au:N/C:N/I:N/A:N", "\"Au:N\" is from CVSS v2");
    // One of two scores?
    refused(&format!("{CRITICAL} CVSS:3.1/AV:L/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H"), "more than one vector");
    // Two metrics, or one broken over two lines?
    refused("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H\n/A:H", "space or line break");
    refused("CVSS:3.1/AV:N/AC:L/PR:N//S:U/C:H/I:H/A:H", "empty place");
    refused(&format!("{CRITICAL}/"), "empty place");
    // Whose score is it, given or calculated?
    refused(&format!("9.8/{CRITICAL}"), "text before the vector");
    refused(&format!("{CRITICAL} 9.8 CRITICAL"), "space or line break");
}

/// Inputs with two readings where the chosen one is named in a note.
#[test]
fn chosen_reading_is_noted() {
    let base = "AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H";
    let s = ok(base);
    assert_eq!((s.base.score, s.vector.as_str()), (9.8, CRITICAL));
    assert!(s.notes[0].contains("read as v3.1") && s.notes[0].contains("same in v3.0"));
    assert!(ok(&format!("{base}/MAV:L")).notes[0].contains("environmental score can be different"));
    let s = ok(&format!("CVSS:3.0/{base}/E:P"));
    assert_eq!((s.base.score, s.vector.as_str()), (9.8, "CVSS:3.0/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H/E:P"));
    assert!(s.notes[0].contains("same in v3.0 and v3.1"));
    let s = ok(&CRITICAL.to_lowercase());
    assert_eq!((s.base.score, s.vector.as_str()), (9.8, CRITICAL));
    assert!(s.notes[0].contains("Small letters"));
    assert!(ok(CRITICAL).notes.is_empty());
}

#[test]
fn malformed_input() {
    refused("", "vector is missing");
    refused(" \n\t", "vector is missing");
    refused("CVSS:3.1", "no metrics after CVSS:3.1");
    refused("CVSS:3.1/", "no metrics after CVSS:3.1");
    refused("CVSS:3.2/AV:N", "not a version");
    refused("CVSS:/AV:N", "not a version");
    refused("CVSS3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", "must be exactly CVSS:3.1/");
    refused("CVSS:4.0/AV:N/AC:L/AT:N/PR:N/UI:N/VC:H/VI:H/VA:H/SC:N/SI:N/SA:N", "v4.0 vector");
    refused("AV:N/AC:L/AT:N/PR:N/UI:N/VC:H/VI:H/VA:H/SC:N/SI:N/SA:N", "AT is a CVSS v4.0 metric");
    refused("CVSS:2.0/AV:N/AC:L/Au:N/C:P/I:P/A:P", "v2 vector");
    refused("CVSS:3.1/AV:N/AC:L/UI:N/C:H/I:H/A:H", "missing: PR (Privileges Required), S (Scope).");
    refused("CVSS:3.1/AV:X/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", "Base metrics cannot be Not Defined");
    refused("CVSS:3.1/AV:NETWORK/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", "must be N (Network), A (Adjacent), L (Local) or P (Physical).");
    refused("CVSS:3.1/AV:/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", "\"AV:\" is not valid");
    refused(&format!("{CRITICAL}/E:POC"), "P (Proof-of-Concept)");
    refused("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/AH", "\"AH\" is not a metric");
    refused("CVSS:3.1/AX:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", "\"AX\" is not a CVSS v3.1 metric");
    refused("CVE-2021-44228", "not looked up here");
    refused("-1", "is not a metric");
}

#[test]
fn text_outside_ascii_and_long_input() {
    refused("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A：H", "is not a metric");
    refused("CVSS:3.1/AV:Ñ/AC:L", "\"AV:Ñ\" is not valid");
    refused("CVSS:3.1/😀:N", "is not a CVSS v3.1 metric");
    refused("é", "is not a metric");
    refused("CVSS:3.1/AV:N\u{200b}/AC:L", "\\u{200b}");
    assert_eq!(ok(&format!("\u{feff}\u{a0}{CRITICAL}\u{200b}\n")).base.score, 9.8);
    for wrapped in [format!("({CRITICAL})"), format!("[{CRITICAL}]"), format!("\"{CRITICAL}\""), format!("`{CRITICAL}`")] {
        assert_eq!(ok(&wrapped).base.score, 9.8);
    }
    refused("(", "is not a metric");
    refused("()", "vector is missing");
    // The longest valid vector fits.
    let all = format!("{CRITICAL}/E:H/RL:U/RC:C/CR:H/IR:H/AR:H/MAV:N/MAC:L/MPR:N/MUI:N/MS:C/MC:H/MI:H/MA:H");
    assert!(all.len() < MAX_CHARS / 2);
    assert_eq!(ok(&all).environmental.unwrap().score, 10.0);
    // At the limit, and one over.
    let pad = |n: usize| format!("{CRITICAL}{}", " ".repeat(n - CRITICAL.len()));
    assert_eq!(ok(&pad(MAX_CHARS)).base.score, 9.8);
    refused(&pad(MAX_CHARS + 1), "longer than 300 characters");
    refused(&"é".repeat(1_000_000), "longer than 300 characters");
}

/// 8.8 and the environmental score: FIRST's code.
#[test]
fn report() {
    let text = ok(&format!("{CRITICAL}/E:P/RL:O/RC:C/MAV:L")).report();
    let expected = "Base score: 9.8 (Critical)\nTemporal score: 8.8 (High)\nEnvironmental score: 7.6 (High)\n\nVector: CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H/E:P/RL:O/RC:C/MAV:L\nSubscores: impact 5.9, exploitability 3.9\n\nBase metrics\n- Attack Vector (AV): Network, weight 0.85\n- Attack Complexity (AC): Low, weight 0.77\n- Privileges Required (PR): None, weight 0.85\n- User Interaction (UI): None, weight 0.85\n- Scope (S): Unchanged\n- Confidentiality (C): High, weight 0.56\n- Integrity (I): High, weight 0.56\n- Availability (A): High, weight 0.56\n\nTemporal metrics\n- Exploit Code Maturity (E): Proof-of-Concept, weight 0.94\n- Remediation Level (RL): Official Fix, weight 0.95\n- Report Confidence (RC): Confirmed, weight 1\n\nEnvironmental metrics\n- Modified Attack Vector (MAV): Local, weight 0.55";
    assert_eq!(text, expected);
    assert!(ok(CRITICAL).report().contains("Temporal score: 9.8 (Critical), same as base: no temporal metrics set"));
}

/// The page's picker gets every metric with every value of table 15.
#[test]
fn picker_choices() {
    let text = choices();
    assert_eq!(text.lines().count(), 22);
    assert!(text.starts_with("AV\tAttack Vector\tN|Network\tA|Adjacent\tL|Local\tP|Physical\n"));
    assert!(text.contains("\nMPR\tModified Privileges Required\tX|Not Defined\tN|None\tL|Low\tH|High\n"));
}

#[test]
fn a_cve_number_is_named() {
    assert!(parse::parse("CVE-2021-44228").err().unwrap().contains("not looked up here"));
}
