use super::*;

fn calc(expression: &str) -> Result<Output, String> {
    calculate(&Input { expression, ..Input::default() })
}

fn with(expression: &str, kind: &str, combine: &str, impedance: &str) -> Result<Output, String> {
    calculate(&Input { expression, kind, combine, impedance })
}

/// (value, unit) of every answer
fn values(o: Output) -> Vec<(f64, String)> {
    o.answers.into_iter().map(|a| (a.quantity.value, a.quantity.unit)).collect()
}

fn one(expression: &str) -> f64 {
    let v = values(calc(expression).unwrap_or_else(|e| panic!("{expression}: {e}")));
    assert_eq!(v.len(), 1, "{expression}");
    v[0].0
}

#[track_caller]
fn near(got: f64, want: f64, relative: f64) {
    assert!((got - want).abs() <= want.abs() * relative + 1e-12, "{got} is not {want}");
}

#[track_caller]
fn fails(expression: &str, part: &str) {
    match calc(expression) {
        Ok(o) => panic!("{expression}: {}", o.result),
        Err(e) => assert!(e.contains(part), "{expression}: {e}"),
    }
}

/// Wikipedia, "Decibel", table of dB, power ratio and amplitude ratio (read 2027-01-01).
/// Printed with 3 to 5 digits.
#[test]
fn published_ratio_table() {
    for (db, power, field) in [
        (100.0, 1e10, 1e5),
        (90.0, 1e9, 31623.0),
        (70.0, 1e7, 3162.0),
        (50.0, 1e5, 316.2),
        (40.0, 1e4, 100.0),
        (30.0, 1e3, 31.62),
        (20.0, 100.0, 10.0),
        (10.0, 10.0, 3.162),
        (6.0, 3.981, 1.995),
        (3.0, 1.995, 1.413),
        (1.0, 1.259, 1.122),
        (0.0, 1.0, 1.0),
        (-1.0, 0.794, 0.891),
        (-3.0, 0.501, 0.708),
        (-6.0, 0.251, 0.501),
        (-10.0, 0.1, 0.3162),
        (-30.0, 0.001, 0.03162),
        (-90.0, 1e-9, 0.00003162),
    ] {
        let v = values(calc(&format!("{db} dB")).unwrap());
        near(v[0].0, power, 1e-3);
        near(v[1].0, field, 1e-3);
        // And back, for the exact rows.
        if db % 10.0 == 0.0 {
            near(one(&format!("ratio {power:e} power")), db, 1e-9);
        }
    }
}

/// RapidTables, "dBm to Watt" (read 2027-01-01), printed with 4 digits.
#[test]
fn published_dbm_to_watt() {
    for (dbm, watt) in [
        (-30, 0.000001),
        (-10, 0.0001),
        (0, 0.001),
        (3, 0.001995),
        (6, 0.003981),
        (13, 0.01995),
        (15, 0.03162),
        (17, 0.05012),
        (23, 0.1995),
        (27, 0.5012),
        (30, 1.0),
        (31, 1.259),
        (33, 1.995),
        (37, 5.012),
        (43, 19.95),
        (60, 1000.0),
        (90, 1e6),
    ] {
        near(one(&format!("{dbm} dBm in W")), watt, 3e-4);
        near(one(&format!("{dbm} dBm in mW")), watt * 1e3, 3e-4);
        near(one(&format!("{dbm} dBm in dBW")), f64::from(dbm) - 30.0, 1e-9);
    }
    // Wikipedia, "dBm": -100 dBm is 0.1 pW, 24 dBm 251 mW, 120 dBm 1 GW.
    near(one("-100 dBm in pW"), 0.1, 1e-9);
    near(one("24 dBm in mW"), 251.0, 1e-3);
    near(one("1 GW in dBm"), 120.0, 1e-9);
}

/// sengpielaudio.com, "dB volt calculator" (read 2027-01-01).
#[test]
fn published_audio_levels() {
    near(one("+4 dBu in V"), 1.228, 5e-4);
    near(one("+6 dBu in V"), 1.55, 3e-3);
    near(one("0 dBu in V"), 0.7746, 1e-4);
    near(one("-10 dBV in V"), 0.3162, 2e-4);
    near(one("-10 dBV in dBu"), -7.78, 3e-4);
    near(one("+4 dBu in dBV"), 1.78, 1e-3);
    near(one("1 V in dBu"), 2.22, 1e-3);
    assert_eq!(one("1 V"), 0.0);
}

/// sengpielaudio.com, "Adding acoustic levels" (read 2027-01-01): what the lower of two
/// levels adds to the higher one, and what n equal sources add.
#[test]
fn published_sums_of_levels() {
    for (difference, added) in [(0, 3.01), (1, 2.54), (2, 2.12), (3, 1.76), (4, 1.46), (5, 1.19), (6, 0.97), (7, 0.79), (8, 0.64), (9, 0.51), (10, 0.41)] {
        let got = values(with(&format!("80 dB + {} dB", 80 - difference), "", "levels", "").unwrap())[0].0;
        assert!((got - 80.0 - added).abs() < 0.0051, "{difference}: {got}");
    }
    for (n, added) in [(1, 0.0), (2, 3.01), (3, 4.77), (4, 6.02), (10, 10.0), (16, 12.04), (20, 13.01)] {
        let got = one(&format!("{n} sources"));
        assert!((got - added).abs() < 0.0051, "{n}: {got}");
        if n > 1 {
            assert!((one(&format!("{n} sources of 60 dB")) - 60.0 - added).abs() < 0.0051);
        }
    }
}

/// Wikipedia, "dBm": 0 dBm is 0.224 V in 50 ohm and 0.775 V in 600 ohm. RapidTables:
/// 30 dBm is 7.071 V in 50 ohm. Exact: √(P × R), and √0.6 V by definition of the dBu.
#[test]
fn published_dbm_to_volt() {
    near(one("0 dBm in V at 50 ohm"), 0.224, 2e-3);
    near(one("0 dBm in V at 50 ohm"), 0.05f64.sqrt(), 1e-10);
    near(one("0 dBm in V at 600 ohm"), 0.775, 6e-4);
    near(one("30 dBm in V at 50 ohm"), 7.071, 2e-5);
    assert_eq!(one("0 dBm in dBu at 600 ohm"), 0.0);
}

/// A separate script with Python's decimal module and 40 digits.
#[test]
fn reference_script() {
    for (e, want) in [
        ("3 x 80 dB SPL + 85 dB SPL", 87.897_412_628_809_9),
        ("-20 dBm in V at 50 ohm", 0.022_360_679_774_997_9),
        ("40 dBmV in dBm at 75 ohm", -8.750_612_633_917_0),
        ("2 V + 6 dB", 3.990_524_629_937_76),
        ("100 dB SPL at 1 m to 7 m", 83.098_039_199_714_9),
        ("63.7 dB SPL in Pa", 0.030_621_749_233_640_6),
        ("2.5 V in dBu", 10.177_287_669_604_3),
    ] {
        near(one(e), want, 1e-10);
    }
    near(values(with("90 dB - 85 dB", "", "levels", "").unwrap())[0].0, 88.349_114_613_732_3, 1e-10);
}

/// The values in the task: power ratio 2 is 3.0103 dB, voltage ratio 2 is 6.0206 dB
/// (10 and 20 times log10(2) = 0.30103, as in any table of logarithms).
#[test]
fn kind_is_named_and_both_are_given() {
    let o = calc("ratio 2").unwrap();
    assert_eq!(o.answers.iter().map(|a| (a.kind.as_str(), a.quantity.text.as_str())).collect::<Vec<_>>(), [("power", "3.0103 dB"), ("field", "6.0206 dB")]);
    assert!(o.notes.iter().any(|n| n.contains("same impedance")));
    for e in ["ratio 2 voltage", "voltage ratio 2", "x2 voltage", "2x current", "2:1 pressure", "10 V / 5 V", "2 A / 1 A", "2 in dB as voltage"] {
        near(one(e), 6.020_599_913, 1e-9);
    }
    for e in ["ratio 2 power", "power ratio of 2", "10 W / 5 W", "2 mW / 1 mW", "1 kW / 500 W"] {
        near(one(e), 3.010_299_957, 1e-9);
    }
    near(values(with("ratio 2", "field", "", "").unwrap())[0].0, 6.020_599_913, 1e-9);
    assert!(with("30 dBm", "field", "", "").unwrap_err().contains("power quantity"));
    assert!(with("ratio 2 power", "field", "", "").unwrap_err().contains("set kind to auto"));
}

#[test]
fn chains_and_levels() {
    assert_eq!(one("-10 dBm + 20 dB - 3 dB"), 7.0);
    assert_eq!(values(with("20 dB - 3 dB + 2 x 10 dB", "", "gains", "").unwrap())[0].0, 37.0);
    assert_eq!(with("0.1 dB + 0.2 dB", "", "gains", "").unwrap().answers[0].quantity.text, "0.3 dB");
    near(one("30 dBm + 0 dBW in W"), 2.0, 1e-10);
    // 80 + 80 is 83, not 160.
    assert_eq!(calc("80 dB SPL + 80 dB SPL").unwrap().answers[0].quantity.text, "83.0103 dB SPL");
    fails("10 dBm + 10 dBV", "different kinds");
    fails("1 W + 1 W", "not added here");
    fails("10 dBm + 10 dBm + 3 dB", "one absolute level");
}

#[test]
fn nothing_left_to_subtract() {
    for e in ["80 dB - 80 dB", "80 dB - 85 dB"] {
        assert!(with(e, "", "levels", "").unwrap_err().contains("subtracted from a higher one"));
        let o = calc(e).unwrap();
        assert_eq!(o.answers.len(), 1);
        assert!(o.notes.iter().any(|n| n.contains("no answer")));
    }
    // The same levels in another order leave rounding noise, not a level.
    assert!(with("71.3 dB + 73.1 dB + 64.7 dB - 64.7 dB - 73.1 dB - 71.3 dB", "", "levels", "").is_err());
}

#[test]
fn no_decibel_value() {
    for e in ["ratio 0", "ratio -2", "0 W in dBm", "-5 V in dBV", "0 / 5", "5 / -1"] {
        fails(e, "no decibel value");
    }
    fails("5 / 0", "cannot be 0");
}

#[test]
fn notes_and_sources() {
    assert_eq!(calc("1,500 W / 1,500 W").unwrap().notes.iter().filter(|n| n.contains("thousands")).count(), 1);
    // Sources add as powers, also if the kind is field.
    assert_eq!(values(with("10 equal sources", "field", "", "").unwrap()), [(10.0, "dB".to_string())]);
}

#[test]
fn impedance_is_never_assumed() {
    for e in ["0 dBm in V", "1 V in dBm", "1 W in dBu", "4 dBu in W"] {
        fails(e, "needs the impedance");
    }
    near(values(with("0 dBm in V", "", "", "0.6 kohm").unwrap())[0].0, 0.6f64.sqrt(), 1e-10);
    assert!(with("0 dBm in V at 50 ohm", "", "", "75").unwrap_err().contains("different impedances"));
    assert!(with("3 dB", "", "", "75").unwrap().notes.iter().any(|n| n.contains("not used")));
    for z in ["0", "-50", "fifty", "50 V", "50 75"] {
        assert!(with("0 dBm in V", "", "", z).is_err(), "{z}");
    }
}

#[test]
fn relative_units_are_explained() {
    for (e, part) in [
        ("80 dBA", "A-weighting"),
        ("80 dB(A) in Pa", "A-weighting"),
        ("80 dB A", "A-weighting"),
        ("-12 dBFS in V", "full scale"),
        ("3 dBi", "isotropic"),
        ("120 dB re 1 uPa", "26.02 dB"),
        ("3 dB in W", "no reference"),
        ("10 W in dB", "only a ratio"),
        ("30 dBm / 27 dBm", "not divided"),
    ] {
        fails(e, part);
    }
    near(one("94 dB re 20 µPa"), 1.00237, 1e-5);
}

/// Inputs with two meanings are refused or the reading is named.
#[test]
fn ambiguous_input() {
    for (e, part) in [
        ("5", "has no unit"),
        ("voltage gain 20", "could be a factor or decibels"),
        ("50%", "unclear"),
        ("100 mw in dBm", "milli"),
        ("2 dBv", "old name"),
        ("2 Vpp in dBu", "RMS"),
        ("80-85 dB", "range"),
        ("80 – 85 dB", "range"),
        ("80,85,90 dB", "Put + or ;"),
        ("80 85 dB", "Put + or ;"),
        ("80 dB   85 dB", "write + as %2B"),
        ("3 dB loss", "negative gain"),
        ("80 dB SPL + 85 dB", "second sound level or a gain"),
        ("ratio 2 V", "unclear"),
        ("5 V to 1 V", "10 W / 2 W"),
        ("30 dBm + 3", "unit after every number"),
    ] {
        fails(e, part);
    }
    for (e, text, part) in [
        ("1,500 W in dBm", "61.7609 dBm", "thousands separator"),
        ("1.500 W in dBm", "31.7609 dBm", "decimal mark"),
        ("80,85 dB power", "ratio 1.21619e8", "decimal number 80.85"),
        ("80, 85 dB", "86.1933 dB", "used for every number"),
        ("100 MW in dBm", "110 dBm", "megawatts"),
        ("94 dB in Pa", "1.00237 Pa", "read as dB SPL"),
        ("30 dBm + 3 dBm", "30.0087 dBm", "is a gain"),
        ("2 V + 6 dB", "3.99052 V", "gain or loss"),
    ] {
        let o = calc(e).unwrap();
        assert_eq!(o.answers[0].quantity.text, text, "{e}");
        assert!(o.notes.iter().any(|n| n.contains(part)), "{e}: {:?}", o.notes);
    }
    for (e, a, b) in [
        ("80 dB + 85 dB", "86.1933 dB", "165 dB"),
        ("10 x 80 dB", "90 dB", "800 dB"),
        ("30 dBm - 27 dBm", "26.9794 dBm", "3 dB"),
        ("3 dB", "ratio 1.99526", "ratio 1.41254"),
    ] {
        let o = calc(e).unwrap();
        assert_eq!(o.answers.iter().map(|x| x.quantity.text.as_str()).collect::<Vec<_>>(), [a, b], "{e}");
        assert!(o.notes.iter().any(|n| n.contains("both are shown")), "{e}");
    }
}

#[test]
fn ways_to_write_it() {
    for e in ["30 dBm in W", "30dBm to watts", "what is 30 dBm in watts?", "30 dBm → W", "30 dBm = ? W", "30 DBM -> W", "30 dBm as W", "  30\u{a0}dBm\u{200b} in W ", "0 dBW in W", "+30 dBm into W"] {
        assert_eq!(one(e), 1.0, "{e}");
    }
    for e in ["0 dBm 50 ohm", "0 dBm, 50 Ω", "0 dBm at 50Ω in V", "0 dBm in 50 ohms", "voltage of 0 dBm at 0.05 kohm", "0 dBm to voltage at 50 ohm", "0 dBm @ 50 ohm"] {
        near(one(e), 0.05f64.sqrt(), 1e-10);
    }
    near(one("−3 dB power"), 0.501_187_233_6, 1e-9);
    assert_eq!(calc("3 dB + 7 dB in power ratio").unwrap().answers[0].quantity.text, "ratio 10");
}

#[test]
fn strange_and_long_input() {
    for e in ["", "  ", "é", "日本 dB", "3 dBé", "3 dB(", "dB(é)", "½", "= = =", "+++", "-", "3 dB +", "in W", "30 dBm in", "1e", "1e999 W", "..", "3 dB dB", "(3 dB)", "10^3 W", "\u{1F600}", "50 ohm", "3 m", "x", "x x", "at", "/", "1//2", "3 dB at 1 m"] {
        assert!(calc(e).is_err(), "{e}");
    }
    assert!(calc(&"é".repeat(MAX_CHARS + 1)).unwrap_err().contains("longer than 2000"));
    assert!(calc(&"9".repeat(MAX_CHARS)).is_err());
    let many = |n: usize| vec!["80 dB"; n].join("+");
    near(values(calc(&many(100)).unwrap())[0].0, 100.0, 1e-10);
    assert!(calc(&many(101)).unwrap_err().contains("At most 100"));
    // Extremes stay finite or are refused.
    fails("1e300 V at 0.001 ohm", "outside the limits");
    fails("-3000 dBm", "outside the limits");
    fails("3001 dB", "from -3000 to 3000");
    near(one("ratio 1e300 voltage"), 6000.0, 1e-12);
    near(one("ratio 1e-300 power"), -3000.0, 1e-12);
}

#[test]
fn numbers_as_shown() {
    use crate::report::{base, db, linear};
    assert_eq!([linear(0.1 + 0.2), linear(1.0 / 3.0), linear(1e-13), linear(1_234_567.891), linear(1.000_000_000_1)], ["0.3", "0.333333", "1e-13", "1,234,567.891", "1.0000000001"]);
    assert_eq!([db(0.1 + 0.2), db(86.193_314), db(0.0), db(-3.010_299_956_6), db(4.342_944_8e-10)], ["0.3", "86.193314", "0", "-3.0103", "4.34294e-10"]);
    assert_eq!([base(1e-13, "W"), base(0.001, "W"), base(2e4, "V"), base(1e30, "W")], ["1e-13 W (100 fW)", "0.001 W (1 mW)", "20,000 V (20 kV)", "1e30 W"]);
}
