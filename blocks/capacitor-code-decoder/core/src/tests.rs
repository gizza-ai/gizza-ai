//! Expected values come from the documents named at each test, not from this code.
use super::*;

fn one(text: &str) -> Capacitor {
    let mut o = calculate(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert_eq!(o.capacitors.len(), 1, "{text}");
    o.capacitors.remove(0)
}

fn pf(text: &str) -> f64 {
    one(text).capacitance.pf
}

fn err(text: &str) -> String {
    match calculate(text) {
        Err(e) => e,
        Ok(o) => panic!("{text} was read: {}", o.text),
    }
}

fn limits(text: &str) -> (String, String) {
    let t = one(text).tolerance.unwrap_or_else(|| panic!("{text}: no tolerance"));
    (t.lowest.text, t.highest.text)
}

fn others(text: &str) -> Vec<String> {
    one(text).alternatives.into_iter().map(|a| a.capacitance).collect()
}

/// https://cs.umb.edu/cs341/Lab08/CapacitorCodes.pdf (from csgnetwork.com): pF, nF form, µF, code.
#[test]
fn table_umass_boston() {
    for (p, n, u, code) in [
        ("1000", "1n", "0.001", "102"), ("1500", "1n5", "0.0015", "152"), ("2200", "2n2", "0.0022", "222"), ("3300", "3n3", "0.0033", "332"),
        ("4700", "4n7", "0.0047", "472"), ("6800", "6n8", "0.0068", "682"), ("10000", "10n", "0.01", "103"), ("15000", "15n", "0.015", "153"),
        ("22000", "22n", "0.022", "223"), ("33000", "33n", "0.033", "333"), ("47000", "47n", "0.047", "473"), ("68000", "68n", "0.068", "683"),
        ("100000", "100n", "0.1", "104"), ("150000", "150n", "0.15", "154"), ("220000", "220n", "0.22", "224"), ("330000", "330n", "0.33", "334"),
        ("470000", "470n", "0.47", "474"),
    ] {
        let want: f64 = p.parse().unwrap();
        assert_eq!(pf(code), want);
        assert_eq!(pf(n), want);
        assert_eq!(pf(u), want, "no unit: {u}");
        assert_eq!(pf(&format!("{u} uF")), want);
        assert_eq!(one(code).capacitance.uf, u.parse::<f64>().unwrap());
        assert_eq!(one(&format!("{p} pF")).codes.three_digit.as_deref(), Some(code));
    }
}

/// KEMET, ceramic chip ordering information: "2.2pF = 229 or 0.50 pF = 508".
/// Murata, part numbering page 4: R50 = 0.50pF, 1R0 = 1.0pF, 100 = 10pF, 103 = 10000pF.
/// Vishay 45028: 301 = 300 pF, 8R2 = 8.2 pF.
#[test]
fn examples_of_the_makers() {
    for (code, want) in [("229", 2.2), ("508", 0.5), ("R50", 0.5), ("1R0", 1.0), ("100", 10.0), ("103", 10000.0), ("301", 300.0), ("8R2", 8.2)] {
        assert_eq!(pf(code), want, "{code}");
        let back = one(&format!("{want} pF")).codes;
        assert!(back.three_digit.as_deref() == Some(code) || back.decimal_r.as_deref() == Some(code), "{code}: {back:?}");
    }
    // KEMET T2076_T52X-530: T520D108M2R5 is 1000 µF, so 8 means eight zeros there.
    assert_eq!(others("108"), ["1,000 µF"]);
}

/// TDK Electronics, "Marking and ordering code system", page 5: to IEC 60062, and the short code.
#[test]
fn letter_codes_of_tdk() {
    for (want, codes) in [
        (100.0, ["100p", "n1"]), (150.0, ["150p", "n15"]), (1e3, ["1n0", "1n"]), (1.5e3, ["1n5", "1n5"]), (1e4, ["10n", "10n"]), (1e5, ["100n", "µ1"]),
        (1.5e5, ["150n", "µ15"]), (1e6, ["1µ0", "1µ"]), (1.5e6, ["1µ5", "1µ5"]), (1e7, ["10µ", "10µ"]), (1.5e7, ["15µ", "15µ"]),
    ] {
        for code in codes {
            assert_eq!(pf(code), want, "{code}");
            assert_eq!(pf(&code.replace('µ', "u")), want, "{code}");
        }
        assert_eq!(one(&format!("{want} pF")).codes.letter[0], codes[0]);
    }
}

/// Vishay Vitramon, document 45028, page 1: the whole table, digits 0 to 7.
#[test]
fn two_characters_of_vishay() {
    const TABLE: &str = "\
A 1 10 100 1000 10000 100000 1000000 10000000\n\
B 1.1 11 110 1100 11000 110000 1100000 11000000\n\
C 1.2 12 120 1200 12000 120000 1200000 12000000\n\
D 1.3 13 130 1300 13000 130000 1300000 13000000\n\
E 1.5 15 150 1500 15000 150000 1500000 15000000\n\
F 1.6 16 160 1600 16000 160000 1600000 -\n\
G 1.8 18 180 1800 18000 180000 1800000 -\n\
H 2 20 200 2000 20000 200000 2000000 -\n\
J 2.2 22 220 2200 22000 220000 2200000 -\n\
K 2.4 24 240 2400 24000 240000 2400000 -\n\
L 2.7 27 270 2700 27000 270000 2700000 -\n\
M 3 30 300 3000 30000 300000 3000000 -\n\
N 3.3 33 330 3300 33000 330000 3300000 -\n\
P 3.6 36 360 3600 36000 360000 3600000 -\n\
Q 3.9 39 390 3900 39000 390000 3900000 -\n\
R 4.3 43 430 4300 43000 430000 4300000 -\n\
S 4.7 47 470 4700 47000 470000 4700000 -\n\
T 5.1 51 510 5100 51000 510000 5100000 -\n\
U 5.6 56 560 5600 56000 560000 5600000 -\n\
V 6.2 62 620 6200 62000 620000 6200000 -\n\
W 6.8 68 680 6800 68000 680000 6800000 -\n\
X 7.5 75 750 7500 75000 750000 7500000 -\n\
Y 8.2 82 820 8200 82000 820000 8200000 -\n\
Z 9.1 91 910 9100 91000 910000 9100000 -\n\
a 2.5 25 250 2500 25000 250000 2500000 -\n\
b 3.5 35 350 3500 35000 350000 3500000 -\n\
d 4 40 400 4000 40000 400000 4000000 -\n\
e 4.5 45 450 4500 45000 450000 4500000 -\n\
f 5 50 500 5000 50000 500000 5000000 -\n\
m 6 60 600 6000 60000 600000 6000000 -\n\
n 7 70 700 7000 70000 700000 7000000 -\n\
t 8 80 800 8000 80000 800000 8000000 -\n\
y 9 90 900 9000 90000 900000 9000000 -\n\
";
    let mut n = 0;
    for row in TABLE.lines() {
        let mut cells = row.split(' ');
        let letter = cells.next().unwrap();
        for (digit, cell) in cells.enumerate().filter(|(_, c)| *c != "-") {
            let (code, want) = (format!("V{letter}{digit}"), cell.parse::<f64>().unwrap());
            // Behind the logo, because n1, m1 and R1 alone have a second reading.
            if "nR".contains(letter) {
                assert_eq!(encode::codes(Dec::parse(cell).unwrap()).eia_198.unwrap(), code[1..]);
            } else {
                assert_eq!(pf(&code), want, "{code}");
                assert_eq!(one(&format!("{cell} pF")).codes.eia_198.as_deref(), Some(&code[1..]));
            }
            n += 1;
        }
    }
    assert_eq!(n, 236);
    // Page 2: VA9 = 0.1 pF, Vd9 = 0.4 pF, VA3 = 1000 pF, VS4 = 47 000 pF
    assert_eq!([pf("VA9"), pf("Vd9"), pf("VA3"), pf("VS4")], [0.1, 0.4, 1000.0, 47000.0]);
    // KEMET CC103_AUTO, page 287: "KA8" designates 100 µF.
    assert_eq!(one("KA8").capacitance.uf, 100.0);
    assert_eq!((pf("A5"), pf("a5")), (1e5, 2.5e5));
}

/// Murata, part numbering page 4, and Nichicon, CAT.8100M, typed from the documents.
#[test]
fn voltage_codes() {
    let murata = "0D 2 0E 2.5 0G 4 0J 6.3 1A 10 1C 16 1E 25 1H 50 1J 63 1K 80 2A 100 2D 200 2E 250 2W 450 2H 500 2J 630 3A 1000 3B 1250 3D 2000 3F 3150";
    let nichicon = "0E 2.5 0G 4 0L 5.5 0J 6.3 1A 10 1C 16 1D 20 1E 25 1V 35 1H 50 1J 63 1K 80 2A 100 2Q 110 2B 125 2C 160 2Z 180 2D 200 2P 220 2E 250 2F 315 2V 350 2G 400 2W 450 2H 500 2L 550 2X 600";
    let mut seen = std::collections::BTreeSet::new();
    for (code, volts) in [murata, nichicon].iter().flat_map(|t| t.split(' ').collect::<Vec<_>>().chunks(2).map(|c| (c[0].to_string(), c[1].parse::<f64>().unwrap())).collect::<Vec<_>>()) {
        for text in [format!("{code}104J"), format!("104J{code}"), format!("104 {code}"), format!("{code} 104")] {
            let c = one(&text);
            let v = c.voltage.unwrap();
            assert_eq!((v.volts, v.current, v.code.as_deref()), (volts, Some("dc"), Some(code.as_str())), "{text}");
            assert_eq!(c.capacitance.pf, 1e5, "{text}");
        }
        seen.insert(code);
    }
    assert_eq!(seen.len(), tables::VOLTAGES.len());
}

/// Whole parts from the catalogs. Murata GRM188B11H102KA01D; TDK C5750X7R2E684K is 0.68 µF,
/// 250 V, ±10%; TDK C4520C0G3A150K is 15 pF.
#[test]
fn part_numbers() {
    let c = one("1H102K");
    assert_eq!((c.capacitance.nf, c.voltage.unwrap().volts, c.tolerance.unwrap().letter), (1.0, 50.0, Some('K')));
    let c = one("2E684K");
    assert_eq!((c.capacitance.uf, c.voltage.unwrap().volts), (0.68, 250.0));
    assert_eq!(pf("3A150K"), 15.0);
    // TDK, same document: 3F is 3,000 V, and F at 10 pF is ±1 pF.
    assert!(one("3F100F").notes.iter().any(|n| n.contains("3,000 V at TDK")));
    assert!(one("3F100F").notes.iter().any(|n| n.contains("±1 pF")));
}

/// IEC 60062 as in https://en.wikipedia.org/wiki/RKM_code. The Murata and Vishay keys have the
/// same B, C, D, F, G, J, K, M; thinkrobotics.com gives 90 to 110 nF for 104K.
#[test]
fn tolerance_letters() {
    for (letter, low, high) in [
        ("B", "99.9", "100.1"), ("C", "99.75", "100.25"), ("D", "99.5", "100.5"), ("F", "99", "101"), ("G", "98", "102"), ("H", "97", "103"),
        ("J", "95", "105"), ("K", "90", "110"), ("M", "80", "120"), ("Q", "90", "130"), ("S", "80", "150"), ("T", "90", "150"), ("Z", "80", "180"),
    ] {
        // Not "104 F", which is read as farads.
        for text in [format!("104{letter}"), format!("104{}", letter.to_lowercase())] {
            assert_eq!(limits(&text), (format!("{low} nF"), format!("{high} nF")), "{text}");
        }
    }
    assert_eq!(limits("100 nF N"), ("70 nF".into(), "130 nF".into()));
    // Below 10 pF in picofarads
    for (letter, low, high) in [("B", "4.9", "5.1"), ("C", "4.75", "5.25"), ("D", "4.5", "5.5"), ("F", "4", "6"), ("G", "3", "7"), ("W", "4.95", "5.05")] {
        assert_eq!(limits(&format!("5R0{letter}")), (format!("{low} pF"), format!("{high} pF")));
    }
    assert_eq!(limits("9R9C").1, "10.15 pF");
    assert!(one("4R7F").notes.iter().any(|n| n.contains("Some makers, such as Vishay, use it for ±1% there")), "the other use is named");
    assert!(one("100D").notes[0].contains("±0.5 pF"));
    assert!(err("104W").contains("below 10 pF"));
    assert!(err("104E").contains("not a capacitor marking"));
    assert!(err("104A").contains("agreed in other documents"));
}

/// E24 of IEC 60063 (Wikipedia, "E series of preferred numbers"); E6 and E12 are part of it.
#[test]
fn round_trip_of_all_e24_values() {
    let mut n = 0;
    for power in 0..=7 {
        for v in [10u32, 11, 12, 13, 15, 16, 18, 20, 22, 24, 27, 30, 33, 36, 39, 43, 47, 51, 56, 62, 68, 75, 82, 91] {
            let text = Dec::new(u128::from(v), power - 1).plain();
            let want: f64 = text.parse().unwrap();
            if want > 1e7 {
                continue;
            }
            let c = one(&format!("{text} pF"));
            assert_eq!(c.capacitance.pf, want);
            assert!(c.nearest_e24.is_empty(), "{text}");
            let codes = c.codes;
            let eia = codes.eia_198.unwrap();
            let mut all = vec![codes.three_digit.unwrap()];
            all.extend(codes.decimal_r);
            all.extend(codes.letter);
            all.extend(codes.plain);
            if !eia.starts_with('R') {
                all.push(eia);
            }
            for code in all {
                assert_eq!(pf(&code), want, "{code}");
                n += 1;
            }
        }
    }
    assert!(n > 500, "{n}");
}

#[test]
fn values_without_a_code() {
    let c = one("4.99 nF");
    assert_eq!((c.codes.three_digit, c.codes.letter), (None, vec!["4n99".to_string()]));
    let near: Vec<_> = c.nearest_e24.iter().map(|n| (n.capacitance.as_str(), n.code.as_deref())).collect();
    assert_eq!(near, [("4.7 nF", Some("472")), ("5.1 nF", Some("512"))]);
    assert_eq!(one("95 pF").nearest_e24[1].capacitance, "100 pF");
    assert_eq!(one("1000 uF").codes.three_digit, None);
    assert_eq!(one("12.5 pF").codes.decimal_r.as_deref(), Some("12R5"));
    assert_eq!(one("100 nF ±10%").codes.three_digit.as_deref(), Some("104"));
    assert!(calculate("100 nF ±10%").unwrap().text.starts_with("100 nF ±10% = code 104K ("));
}

/// Two meanings: one is used and the other is named.
#[test]
fn a_chosen_reading_is_named() {
    for (text, used, other) in [
        ("100", "10 pF", "100 µF"),
        ("220", "22 pF", "220 pF"),
        ("47", "47 pF", "47 µF"),
        ("4.7", "4.7 µF", "4.7 pF"),
        ("4R7", "4.7 pF", "4.7 µF"),
        ("108", "0.1 pF", "1,000 µF"),
        ("104 pF", "104 pF", "100 nF"),
        ("104n", "104 nF", "100 nF"),
        ("104F", "100 nF", "104 F"),
        ("0.47F", "0.47 F", "470 nF"),
        ("100N", "100 nF", "10 pF"),
        ("100P", "100 pF", "10 pF"),
        ("n1", "100 pF", "70 pF"),
        ("P5", "360 nF", "0.5 pF"),
        ("A5", "100 nF", "250 nF"),
        ("1K100", "1 µF", "10 pF"),
        ("1K125", "1.2 µF", "1 µF"),
        ("35 MF", "35 µF", "35,000 µF"),
        ("35 mF", "35,000 µF", "35 µF"),
        ("1,500 pF", "1.5 nF", "1.5 pF"),
        ("901", "900 pF", "10 µF"),
        ("104 F", "104 F", "100 nF"),
    ] {
        assert_eq!(one(text).capacitance.text, used, "{text}");
        assert!(others(text).iter().any(|o| o == other), "{text}: {:?}", others(text));
        assert!(calculate(text).unwrap().report().contains("Other readings"), "{text}");
    }
    assert!(one("X2").notes[0].contains("safety class"));
    assert!(one("104K").parts[2].meaning.contains("not kilo"));
    assert!(others("104").is_empty() && others("472J").is_empty() && others("1H101J").is_empty());
}

/// Two meanings without a usual one: refused, with the way to write it.
#[test]
fn ambiguous_input_is_refused() {
    for (text, advice) in [
        ("1000", "1000 pF"),
        ("1002", "10 nF with the last digit as the multiplier"),
        ("10000", "10000 µF on an electrolytic."),
        ("047", ".047 µF"),
        ("2A", "rated voltage of 100 V"),
        ("1C", "1 pF C"),
        ("10F", "10 farad"),
        ("10m", "10 mF or 10M"),
        ("104N", "104 nF"),
        ("104P", "104 pF"),
        ("4.7D", "4.7 pF D or 4.7 µF D"),
        ("R5", "R50 or 430 nF"),
        ("m1", "60 pF"),
        ("35 mf", "µF or uF"),
        ("104,223", "104; 223"),
        ("104,223,472", "semicolon"),
        ("10,5", "semicolon"),
        ("104 223", "104; 223"),
        ("104 50", "50V"),
        ("1,500", "1500 pF"),
        ("2E47", "1E104"),
        ("4n750V", "4n7 50V"),
        ("10450V", "a space between"),
        ("104K223", "104K; 223J"),
        ("4K7", "resistor"),
        ("100R", "100 pF"),
        ("c3", "C3 is 1.2 nF"),
        ("1O4K", "Did you mean 104K?"),
    ] {
        assert!(err(text).contains(advice), "{text}: {}", err(text));
    }
}

#[test]
fn what_is_printed_next_to_the_code() {
    let volts = |t: &str| one(t).voltage.map(|v| (v.volts, v.current));
    for (text, want) in [
        ("104 50V", (50.0, None)), ("104/50V", (50.0, None)), ("104K 1kV", (1000.0, None)), ("102K1KV", (1000.0, None)), ("0.1 X2 275V~", (275.0, Some("ac"))),
        ("104 250 V AC", (250.0, Some("ac"))), ("100uF 6,3V", (6.3, None)), ("104K250", (250.0, None)), ("47uF50V", (50.0, None)), ("104\n50V", (50.0, None)),
        ("100n, 10%, 63 VDC", (63.0, Some("dc"))),
    ] {
        assert_eq!(volts(text), Some(want), "{text}");
    }
    assert_eq!(one("104K X7R 50V").dielectric.as_deref(), Some("X7R"));
    assert_eq!(one("Y5V 103Z").capacitance.nf, 10.0);
    assert_eq!(one("100nF +80/-20%").tolerance.unwrap().letter, Some('Z'));
    assert_eq!(one("4.7 pF ± 0.25 pF").tolerance.unwrap().letter, Some('C'));
    assert!(one("104K250").notes[0].contains("250 V"));
    assert!(one("2K102J").voltage.is_none() && one("2K102J").notes[0].contains("2K"));
    assert_eq!((volts("104 1V"), volts("104 1 V")), (Some((35.0, Some("dc"))), Some((1.0, None))));
    assert!(one("104J1V").notes[0].contains("1 V with a space"));
    assert_eq!((volts("1E104F"), volts("1e-7 F"), volts("1E5 pF")), (Some((25.0, Some("dc"))), None, None));
    for text in ["50V", "C0G", "±10%"] {
        assert!(err(text).contains("Put the capacitance first"), "{text}");
    }
    for text in ["104 50V 100V", "2A104J 50V", "104K 10%", "2A104J2E"] {
        assert!(err(text).contains("two "), "{text}: {}", err(text));
    }
}

#[test]
fn lists() {
    for text in ["104; 223", "104, 223", "104 and 223", "104\n223\n", "104;;223;"] {
        let values: Vec<f64> = calculate(text).unwrap().capacitors.iter().map(|c| c.capacitance.nf).collect();
        assert_eq!(values, [100.0, 22.0], "{text}");
    }
    assert_eq!(calculate("104K,223J").unwrap().capacitors.len(), 2);
    assert!(calculate(&vec!["104"; MAX_ITEMS].join(";")).is_ok());
    assert!(err(&vec!["104"; MAX_ITEMS + 1].join(";")).contains("more than 50"));
    assert!(err(&"1".repeat(MAX_CHARS + 1)).contains("longer than 2000"));
    assert!(err("104; hello").contains("\"hello\""));
}

#[test]
fn strange_input() {
    for text in ["", "  ", ";", ",", "é", "104é", "µ", "µF", "±", "±%", "V", "kV", "%", "+-%", "Ω", "4.7 kΩ", "🙂4", "4🙂7", "-104", "0", "000", "0 pF", "1e999 F", "1e-999 F", "1e5", "n", "R", "RR", "1.2.3", "..", "104KK", "ß5", "K104", "V4a"] {
        let e = err(text);
        assert!(e.len() < 400 && (e.contains("104") || e.contains("1234.5")|| e.contains("100 nF")|| e.contains("1e5") || e.contains("0.001 pF")), "{text}: {e}");
    }
    for c in ["1", "0", ".", ",", "é", "K", "V", "µ", "±", " ", "1V", "4n7"] {
        let _ = calculate(&c.repeat(MAX_CHARS / c.chars().count()));
    }
    assert_eq!(pf("１０４"), 1e5);
    assert_eq!(pf("0.001 pF"), 0.001);
    assert_eq!(one("10000 F").capacitance.farads, 1e4);
    for text in ["0.0009 pF", "10001 F", "20000 F", "1.234567890123 nF"] {
        assert!(err(text).contains("outside what this tool reads"), "{text}");
    }
    assert!(limits("R10C").0.starts_with("0 pF"));
}

/// Every short text over the characters that matter: no panic, and no result without a value.
#[test]
fn short_texts_do_not_panic() {
    let set: Vec<char> = "0158.,AKMVRnpuµFE%±/-; ".chars().collect();
    let n = set.len();
    for i in 0..n.pow(4) {
        let text: String = [i % n, i / n % n, i / n / n % n, i / n / n / n].iter().map(|k| set[*k]).collect();
        if let Ok(o) = calculate(&text) {
            assert!(o.capacitors.iter().all(|c| c.capacitance.pf > 0.0 && c.capacitance.pf.is_finite()), "{text}");
        }
    }
}

#[test]
fn report_for_the_page() {
    assert_eq!(
        calculate("2A104J").unwrap().report(),
        "2A104J = 100 nF\n100,000 pF = 100 nF = 0.1 µF = 1 × 10⁻⁷ F\nTolerance: ±5%, so 95 nF to 105 nF\nRated voltage: 100 V DC (code 2A)\n\n\
         How it was read\n2A: rated voltage 100 V DC (Murata, chip MLCC part numbering)\n10: the first two digits\n\
         4: multiplier 10,000 (4 zeros): 10 × 10,000 = 100,000 pF\nJ: tolerance ±5%\n\n\
         Codes for 100 nF\nThree digits: 104J\nWith a letter: 100nJ or µ1J\nSMD, two characters (EIA-198): A5\n\n\
         Notes\n2A is the code of Murata and others. Panasonic uses 2A in the part numbers of its ECQE film capacitors for 250 V AC."
    );
    assert_eq!(calculate("2A104J").unwrap().text, "2A104J = 100 nF (100,000 pF, 0.1 µF), ±5%, 95 nF to 105 nF, 100 V DC (code 2A)");
}

/// https://stompboxlayout.com/tools/capacitor-code-decoder, "What does .1K63 or 1K63 mean on a
/// capacitor?": .1K63 = 0.1 µF ±10% 63V, 1K63 = 1 µF ±10% 63V, .22J100 = 0.22 µF ±5% 100V,
/// 2u2K63 = 2.2 µF ±10% 63V, u1J63 = 0.1 µF ±5% 63 V.
/// https://en.uraltone.com/blog/identifying-components-effect-building/: .1K63 is 100 nF, 10%, 63V;
/// J is 5%. https://specap.com/resources/blog/how-to-read-capacitor-markings-codes: .022 K 400.
#[test]
fn film_number_tolerance_voltage() {
    for (text, uf, tolerance, volts) in [
        (".1K63", 0.1, "±10%", 63.0), ("1K63", 1.0, "±10%", 63.0), (".22J100", 0.22, "±5%", 100.0), ("2u2K63", 2.2, "±10%", 63.0),
        ("u1J63", 0.1, "±5%", 63.0), (".022 K 400", 0.022, "±10%", 400.0),
        // The same form with the other letter, digit, voltage and spacing
        ("1J63", 1.0, "±5%", 63.0), ("1j63", 1.0, "±5%", 63.0), ("1 J 63", 1.0, "±5%", 63.0), ("1J63V", 1.0, "±5%", 63.0), ("1J100", 1.0, "±5%", 100.0),
        ("1K100", 1.0, "±10%", 100.0), ("2K100", 2.0, "±10%", 100.0), ("4K100", 4.0, "±10%", 100.0), ("4K 100V", 4.0, "±10%", 100.0), ("1M250", 1.0, "±20%", 250.0), ("1K1KV", 1.0, "±10%", 1000.0),
    ] {
        let c = one(text);
        assert_eq!((c.capacitance.uf, c.voltage.unwrap().volts), (uf, volts), "{text}");
        assert_eq!(c.tolerance.unwrap().text, tolerance, "{text}");
        if text.starts_with(|c: char| c.is_ascii_digit()) && !text.contains('u') {
            assert!(c.alternatives.iter().any(|a| a.capacitance.ends_with(" pF")), "{text}: {:?}", c.alternatives);
        }
    }
    // Two digits are usual in pF too: refused, and both pieces of advice work.
    for (text, n, l, v) in [("10K63", 10.0, "K", "63"), ("22K100", 22.0, "K", "100"), ("47J250", 47.0, "J", "250"), ("10F63", 10.0, "F", "63"), ("1G63", 1.0, "G", "63")] {
        let e = err(text);
        for (unit, factor) in [("µF", 1e6), ("pF", 1.0)] {
            let advice = format!("{n} {unit} {l} {v}V");
            assert!(e.contains(&advice), "{text}: {e}");
            assert_eq!(pf(&advice), n * factor);
        }
    }
    // With a V, as on ceramic parts: pF, and µF is named. Three digits are a code.
    for (text, used, other) in [("47J 50V", "47 pF", "47 µF"), ("47J", "47 pF", "47 µF"), ("100K63", "10 pF", "100 µF"), ("4R7M50", "4.7 pF", "4.7 µF"), ("221M25", "220 pF", "220 µF")] {
        assert_eq!(one(text).capacitance.text, used, "{text}");
        assert!(others(text).iter().any(|o| o == other), "{text}: {:?}", others(text));
    }
    // B, C, D and W are ceramic tolerances in pF.
    assert!(others("5C50").is_empty() && pf("5C50") == 5.0);
    assert!(others("104K250").is_empty());
    assert!(err("1J 63V").contains("1 µF J"));
    assert!(err("1J63 50V").contains("two voltages"));
}

/// Maxwell 3003123, "2.7V 100F": a cell of 100 F and 2.7 V, so 100F is not only 10 pF ±1%.
#[test]
fn farads_and_the_tolerance_f() {
    for (text, farads) in [
        ("100F", 100.0), ("100F 2.7V", 100.0), ("100F2.7V", 100.0), ("100f 2.7V", 100.0), ("500F 2.7V", 500.0), ("350F", 350.0), ("350F 50V", 350.0), ("325F", 325.0),
        ("105F 2.7V", 105.0), ("3000F 2.7V", 3000.0), ("10F", 10.0), ("1F", 1.0),
    ] {
        let e = err(text);
        let advice = format!("{farads} farad");
        assert!(e.contains("two readings") && e.contains(&advice), "{text}: {e}");
        assert_eq!(one(&advice).capacitance.farads, farads);
        let other = e.rsplit(", or ").next().unwrap().trim_end_matches('.');
        assert_eq!(one(other).tolerance.unwrap().letter, Some('F'), "{other}");
    }
    // A usual code, and a code behind a voltage code, keep the tolerance.
    assert_eq!((pf("104F"), pf("104F 50V"), pf("2A100F"), pf("1H471F")), (1e5, 1e5, 10.0, 470.0));
    assert!(others("2A100F").iter().all(|o| !o.ends_with(" F")));
}

/// IEC 60062 as in Wikipedia, "RKM code": F is ±1 pF below 10 pF and ±1% from there.
#[test]
fn the_note_about_f_has_the_tolerance_of_the_result() {
    for (text, want) in [("4R7F", "±1 pF"), ("9R1 F", "±1 pF"), ("4p7F", "±1 pF"), ("47R5F", "±1%"), ("4n7F 50V", "±1%")] {
        let c = one(text);
        let note = c.notes.iter().find(|n| n.contains("not as farad"));
        assert_eq!(c.tolerance.as_ref().unwrap().text, want, "{text}");
        assert!(note.is_some_and(|n| n.contains(&format!("the tolerance {want}, not"))), "{text}: {note:?}");
    }
    assert!(one("0.000001F").alternatives[0].reading.contains("±1 pF"));
    assert!(one("0.47F").alternatives[0].reading.contains("±1%"));
}

/// Murata page 4 and Nichicon CAT.8100M: every voltage code starts with 0, 1, 2 or 3.
#[test]
fn prefix_that_is_not_a_voltage_code() {
    for text in ["9Z104", "4J104", "5A104K", "7K222", "4E104", "9z104"] {
        let e = err(text);
        assert!(e.contains("is not a voltage code") && e.contains("0, 1, 2 or 3"), "{text}: {e}");
        assert!(!e.contains("usual voltage"), "{text}: {e}");
    }
    assert_eq!(pf(err("9Z104").split("write only ").nth(1).unwrap().split(' ').next().unwrap()), 1e5);
    for text in ["1m104", "4m104", "1m104J", "0m222", "1m10n"] {
        assert!(err(text).contains("a small m is millifarads"), "{text}: {}", err(text));
    }
    for (text, advice) in [("104m250", "104M 250V"), ("10m63", "10.63 mF"), ("1m63", "1M 63V"), ("4m250", "4M 250V"), ("1m100", "1M 100V")] {
        assert!(err(text).contains(advice), "{text}: {}", err(text));
    }
    assert!(err("10Z104").contains("Z was read as the tolerance letter"));
    // Unknown, but of the right form: shown as unknown.
    assert!(one("2K104J").voltage.is_none() && one("2K104J").notes[0].contains("2K is not in"));
    assert_eq!((pf("4R104"), pf("4n104"), pf("5e4 pF"), pf("1m5")), (4.104, 4104.0, 5e4, 1.5e9));
}

/// Digit 8 in EIA-198 is eight zeros. Two sources besides KEMET's "KA8 is 100 µF":
/// https://forum.digikey.com/t/surface-mount-capacitors-and-their-markings/30122, multiplier table:
/// 8 is 100,000,000 and 9 is 0.1; letter table: A 1.0, B 1.1.
#[test]
fn digit_eight_in_the_two_character_code() {
    for (text, want) in [("A8", 1e8), ("KA8", 1e8), ("B8", 1.1e8), ("A9", 0.1), ("B9", 0.11)] {
        assert_eq!(pf(text), want, "{text}");
    }
    assert!(one("A8").notes.iter().any(|n| n.contains("KEMET") && n.contains("Vishay")));
}

/// Wikipedia, "RKM code": the widest letters are Z (-20% +80%) and N (±30%). Real high voltage
/// ceramics exist up to tens of kV, so 50 kV is accepted.
#[test]
fn impossible_tolerances_and_voltages() {
    for text in ["104 ±999%", "104 +20-150%", "104 ±100%", "104 -100+20%", "104 +999/-20%", "104 1000%", "100 nF ±99999%", "4.7 pF ±999 pF", "4.7 pF ±4.7pF"] {
        assert!(err(text).contains("not a possible tolerance"), "{text}: {}", err(text));
    }
    for text in ["104 999999V", "104K999999V", "104 1000kV", "104 0.5V", "104 123456789012V", "100nF 200kV"] {
        assert!(err(text).contains("not a likely rated voltage"), "{text}: {}", err(text));
    }
    for (text, low, high) in [("104 +80-20%", "80 nF", "180 nF"), ("104 ±30%", "70 nF", "130 nF"), ("104 -20+50%", "80 nF", "150 nF"), ("0.1 pF ±0.05 pF", "0.05 pF", "0.15 pF")] {
        assert_eq!(limits(text), (low.into(), high.into()), "{text}");
    }
    assert_eq!(one("102 50kV").voltage.unwrap().volts, 5e4);
    assert_eq!(one("104 2.5V").voltage.unwrap().volts, 2.5);
}

/// IEC 60062: decimals follow the letter directly. Film and tantalum parts print the voltage
/// behind a space, without a V.
#[test]
fn a_number_after_a_space_is_the_voltage() {
    for (text, want, volts) in [
        ("100n 63", 1e5, 63.0), ("10µ 35", 1e7, 35.0), ("47u 25", 4.7e7, 25.0), ("1u 50", 1e6, 50.0), ("4n7 100", 4700.0, 100.0),
        ("100 n 63", 1e5, 63.0), ("100nF 63", 1e5, 63.0), ("0.1 µF 400", 1e5, 400.0), ("n47 250", 470.0, 250.0), ("4R7 50", 4.7, 50.0), ("10 MFD 25", 1e7, 25.0),
    ] {
        let c = one(text);
        assert_eq!(c.capacitance.pf, want, "{text}");
        assert_eq!(c.voltage.as_ref().map(|v| v.volts), Some(volts), "{text}");
        assert!(c.notes.iter().any(|n| n.contains("read as the rated voltage")), "{text}: {:?}", c.notes);
    }
    for text in ["100n 104", "4 n 7", "10u 10", "10u 6.3", "10m 47", "4R 7"] {
        assert!(err(text).contains("second number"), "{text}: {}", err(text));
    }
    assert!(err("100n 63 50V").contains("two voltages"));
    assert!(err("10m 63").contains("two readings"));
    assert_eq!(one("100n J 63").voltage.map(|v| v.volts), Some(63.0));
    // One after the other, and a value with a space between the thousands.
    assert_eq!(pf("100 000 pF"), 1e5);
}

#[test]
fn glued_digits_are_decimals_but_the_voltage_is_named() {
    for (text, want, other) in [("22u16", 2.216e7, "22 µF"), ("47u25", 4.725e7, "47 µF"), ("1u100", 1.1e6, "1 µF"), ("1n25", 1250.0, "1 nF")] {
        assert_eq!(pf(text), want, "{text}");
        assert_eq!(others(text), [other], "{text}");
    }
    assert!(others("4n7").is_empty() && others("2u2").is_empty());
}

#[test]
fn small_m_behind_a_code() {
    let c = one("430m");
    assert_eq!(c.capacitance.pf, 43.0);
    assert!(c.alternatives.iter().any(|a| a.pf == 4.3e11), "{:?}", c.alternatives);
    assert!(c.notes.iter().any(|n| n.contains("430 mF")));
    assert!(one("2A104m").notes.iter().all(|n| !n.contains("millifarads")));
}

#[test]
fn a_comma_that_can_be_a_slip() {
    assert!(err("2000,000 pF").contains("2000000 pF"));
    assert_eq!(pf("1234,5 pF"), 1234.5);
    assert_eq!(pf("4,7 nF"), 4700.0);
}
