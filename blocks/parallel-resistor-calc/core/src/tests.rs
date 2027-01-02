use super::*;

fn ok(values: &str, component: &str, connection: &str, target: &str) -> Answer {
    calculate(values, component, connection, target).unwrap_or_else(|e| panic!("{values:?} {component} {connection} {target:?}: {}", e.message()))
}
fn err(values: &str, component: &str, connection: &str, target: &str) -> String {
    match calculate(values, component, connection, target) {
        Ok(a) => panic!("{values:?} {target:?} was accepted: {}", a.report()),
        Err(e) => e.message(),
    }
}
fn total(values: &str, component: &str, connection: &str) -> f64 {
    number(&ok(values, component, connection, "").total)
}
fn parallel(values: &str) -> f64 {
    total(values, "resistor", "parallel")
}
/// The values as they were read, in Ω.
fn read(values: &str) -> Vec<f64> {
    ok(values, "resistor", "parallel", "").parts.iter().map(|p| number(&p.value)).collect()
}
fn notes(values: &str) -> String {
    ok(values, "resistor", "parallel", "").notes.join("\n")
}
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-11 * b.abs()
}

/// 300 random cases, calculated with Python's `fractions` (version 3) from 1/R = Σ 1/Ri and R = Σ Ri.
#[test]
fn python_fractions() {
    let mut n = 0;
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split('|').collect();
        let a = ok(f[2], f[0], f[1], f[3]);
        assert!(close(number(&a.total), f[4].parse().unwrap()), "{line}: {}", a.report());
        assert_eq!(f[5] == "-", a.added.is_none());
        if let Some(x) = &a.added {
            assert!(close(number(&x.value), f[5].parse().unwrap()), "{line}: {}", a.report());
        }
        let shares: Vec<f64> = f[6].split(' ').map(|x| x.parse().unwrap()).collect();
        assert_eq!(shares.len(), a.parts.len());
        for (p, s) in a.parts.iter().zip(shares) {
            assert!(close(number(p.share.as_ref().unwrap()), s), "{line}: {}", a.report());
        }
        n += 1;
    }
    assert_eq!(n, 300);
}

/// Given with the task, checked there and here by hand: 100 × 220 / 320 = 68.75.
#[test]
fn values_of_the_task() {
    assert_eq!(parallel("100, 220"), 68.75);
    assert_eq!(parallel("10k, 10k"), 5000.0);
    assert!(ok("4.7k, 10k, 22k", "resistor", "parallel", "").headline().contains("about 2.79158 kΩ"));
    assert_eq!(parallel("8, 8, 4"), 2.0);
    assert_eq!(number(&ok("100", "resistor", "parallel", "75").added.unwrap().value), 300.0);
    assert_eq!(total("10 µF, 22 µF", "capacitor", "series"), 6.875e-6);
    assert_eq!(total("10 µF, 22 µF", "capacitor", "parallel"), 32e-6);
}

/// OpenStax University Physics 2, example 10.3: 1, 2 and 2 Ω in parallel are 0.50 Ω, and at 3 V
/// the currents are 3, 1.5 and 1.5 A of 6 A.
#[test]
fn openstax_resistors() {
    let a = ok("1.00 Ω; 2.00 Ω; 2.00 Ω", "resistor", "parallel", "");
    assert_eq!(number(&a.total), 0.5);
    assert_eq!(a.parts.iter().map(|p| number(p.share.as_ref().unwrap())).collect::<Vec<_>>(), [0.5, 0.25, 0.25]);
}

/// OpenStax University Physics 2, section 8.2: 1, 5 and 8 µF are 0.755 µF in series and 14.0 µF in parallel.
#[test]
fn openstax_capacitors() {
    assert_eq!((total("1.0 µF, 5.0 µF, 8.0 µF", "capacitor", "series") * 1e9).round(), 755.0);
    assert_eq!(total("1.0 µF, 5.0 µF, 8.0 µF", "capacitor", "parallel"), 14e-6);
}

/// kunkune.co.uk, page of its parallel resistor calculator: 1 kΩ and 3 kΩ in parallel are 750 Ω.
#[test]
fn published_750() {
    assert_eq!(parallel("1k, 3k"), 750.0);
    assert_eq!(number(&ok("1k", "resistor", "parallel", "750").added.unwrap().value), 3000.0);
}

/// Inductors follow the rules of resistors: 10 × 15 / 25 = 6.
#[test]
fn inductors() {
    assert_eq!(total("10 mH, 15 mH", "inductor", "parallel"), 6e-3);
    assert_eq!(total("10 mH, 15 mH", "inductor", "series"), 25e-3);
    assert_eq!(total("4u7, 4.7uH, 4700 nH, 4.7 microhenries", "inductor", "series"), 18.8e-6);
}

#[test]
fn accepted_forms() {
    for (text, ohms) in [
        ("470", 470.0), ("470R", 470.0), ("470 r", 470.0), ("470 Ω", 470.0), ("470\u{2126}", 470.0), ("470 ohm", 470.0), ("470 Ohms", 470.0),
        ("4.7k", 4700.0), ("4.7 K", 4700.0), ("4.7 kΩ", 4700.0), ("4.7kohm", 4700.0), ("4.7 kilohms", 4700.0), ("4k7", 4700.0), ("4K7", 4700.0), ("4k7 Ω", 4700.0),
        ("4R7", 4.7), ("0R47", 0.47), (".47", 0.47), ("2M2", 2.2e6), ("1 MΩ", 1e6), ("1M", 1e6), ("1 Mohm", 1e6), ("1 MOHM", 1e6), ("1meg", 1e6), ("1G", 1e9),
        ("10 mΩ", 0.01), ("10 mohm", 0.01), ("10 milliohms", 0.01), ("10m", 0.01), ("2m2", 0.0022), ("100 µΩ", 1e-4), ("0", 0.0), ("0R", 0.0),
    ] {
        assert_eq!(read(&format!("{text}\n1R")), [ohms, 1.0], "{text}");
    }
    for (text, farads) in [("100n", 1e-7), ("100 nF", 1e-7), ("100NF", 1e-7), ("4u7", 4.7e-6), ("4µ7", 4.7e-6), ("4μ7F", 4.7e-6), ("4.7 uf", 4.7e-6), ("6p8", 6.8e-12), ("10 mF", 0.01), ("1 F", 1.0), ("2 farads", 2.0), ("10 microfarads", 1e-5)] {
        assert_eq!(number(&ok(&format!("{text}; 1p"), "capacitor", "parallel", "").parts[0].value), farads, "{text}");
    }
}

#[test]
fn lists() {
    for text in ["100, 220, 330", "100;220;330", "100\n220\r\n330\n", "100 || 220 || 330", "100||220||330", "100 ∥ 220 ∥ 330", "100 // 220 // 330", "100,220,330", "100,\n220,\n330,", "\u{feff}\"100, 220, 330\"", "Resistors: 100, 220, 330.", "values: 100, 220, 330", "100R,220R,330R"] {
        assert_eq!(read(text), [100.0, 220.0, 330.0], "{text:?}");
    }
    assert_eq!(total("100 + 220", "resistor", "series"), 320.0);
    assert!(err("100 + 220", "resistor", "parallel", "").contains("+ stands for series"));
    assert!(err("100 || 220", "resistor", "series", "").contains("|| stands for parallel"));
    assert!(err("10 µF + 22 µF", "capacitor", "parallel", "").contains("10 µF, 22 µF"));
    assert!(err("100 + 220 || 330", "resistor", "series", "").contains("Mixed circuits"));
    assert!(err("100,, 220", "resistor", "parallel", "").contains("value 2 is empty"));
    assert!(err("100 | 220", "resistor", "parallel", "").contains("space between numbers"));
    for text in ["", "  \n", "none"] {
        assert!(matches!(calculate(if text == "none" { "" } else { text }, "resistor", "parallel", "none"), Err(Problem::Missing(_))));
    }
    assert!(matches!(calculate("100", "resistor", "parallel", ""), Err(Problem::Missing(_))));
}

/// Input that a person can mean in two ways: refused, or the reading is named.
#[test]
fn two_readings_refused() {
    for (text, part) in [
        ("1 100, 220", "space between numbers"),
        ("1\u{a0}100, 220", "space between numbers"),
        ("4k7 10k", "space between numbers"),
        ("1,500", "comma between digits"),
        ("1,500, 2,200", "comma between digits"),
        ("10,000,220", "comma between digits"),
        ("4,7k, 10k", "comma between digits"),
        ("4,7k", "comma between digits"),
        ("0,47,0,22", "comma between digits"),
        ("1,500.5,100", "comma between digits"),
        ("1.500,25", "comma between digits"),
        ("10,22k", "comma between digits"),
        ("100,220\n330", "comma between digits"),
        ("1e3, 100", "\"1e3\" contains an E"),
        ("1e+3 + 100", "\"1e+3\" contains an E"),
        ("4E7, 100", "\"4E7\" contains an E"),
        ("100E || 100", "\"100E\" contains an E"),
        ("R47, 1", "starts with a letter"),
        ("R1,100\nR2,220", "starts with a letter"),
        ("10, 22, 47 kΩ", "not clear if that unit is for all"),
        ("100 5%, 220", "tolerance"),
        ("3 x 100, 220", "calculation"),
        ("1/2, 3", "not a unit"),
        ("1_000, 3", "not a unit"),
        ("-100, 3", "negative"),
        ("100-220, 3", "not a unit"),
        ("4.7k5, 3", "more after the letter"),
        ("4k7J, 3", "more after the letter"),
        ("4.7.1, 3", "not a number"),
        ("1g, 3", "not a unit"),
        ("Resistance (ohm)\n100\n220", "not a value"),
        ("100 and 220", "space between numbers"),
        ("about 100, 220", "not a value"),
        ("१००, 220", "not a value"),
        ("10 uF, 22 uF", "Choose capacitor"),
        ("10u, 22u", "looks like a capacitor"),
        ("10 mH, 22 mH", "Choose inductor"),
        ("0.0000001, 3", "out of range"),
        ("2000G, 3", "out of range"),
        ("1.2345678901234, 3", "12 digits"),
    ] {
        for connection in ["parallel", "series"] {
            if text.contains("||") && connection == "series" || text.contains(" + ") && connection == "parallel" {
                continue;
            }
            let e = err(text, "resistor", connection, "");
            assert!(e.contains(part), "{text}: {e}");
        }
    }
    for (text, part) in [
        ("104, 100n", "104 is 100 nF"),
        ("10, 22", "no unit"),
        ("4R7, 100n", "write 4p7"),
        ("10 MF, 100n", "Write 10 µF or 10 mF"),
        ("10 MFD, 1n", "can be micro, milli or mega"),
        ("4.7k, 100n", "Choose resistor"),
        ("0 F, 100n", "above 0"),
        ("4F7, 1 F", "not a unit"),
        ("4,7u, 100n", "comma between digits"),
    ] {
        let e = err(text, "capacitor", "series", "");
        assert!(e.contains(part), "{text}: {e}");
    }
    assert!(err("101, 1u", "inductor", "series", "").contains("101 is 100 µH"));
    assert!(err("10 MH, 1u", "inductor", "series", "").contains("micro, milli or mega"));
}

#[test]
fn two_readings_named() {
    for (text, part) in [
        ("10m, 1M", "10m read as milliohms. For megohms write a capital M."),
        ("100,220", "two values, 100 and 220"),
        ("8,8,4", "two values, 8 and 8"),
        ("10, 22, 47k", "10, 22 without a unit: read in Ω, although \"47k\" has a prefix"),
        ("472, 1R", "472 is 4.7 kΩ there"),
        ("1.500, 2R", "1.500 is 1.5, not 1500"),
        ("0, 100", "short circuit"),
    ] {
        assert!(notes(text).contains(part), "{text}: {}", notes(text));
    }
    assert!(ok("10 mF, 1u", "capacitor", "series", "").notes[0].contains("For microfarads write µF"));
    for quiet in ["100, 220", "4.7k, 10k, 22k", "4k7,10k", "6.875, 3", "100R,4.7k", "10 milliohms; 1 Ω", "0.470, 1", "330, 470"] {
        assert_eq!(notes(quiet), "", "{quiet}");
    }
    // Ten of a kind give one note.
    let many = ok("1m, 2m, 3m, 4m, 5m, 6m", "resistor", "series", "");
    assert!(many.notes.len() == 1 && many.notes[0].contains("1m, 2m, 3m and 3 more"));
}

#[test]
fn targets() {
    let needed = |v: &str, c: &str, k: &str, t: &str| number(&ok(v, c, k, t).added.unwrap().value);
    // Opposite rules: 1/(1/6.875 − 1/10) = 22, 32 − 10 = 22
    assert_eq!(needed("10 µF", "capacitor", "series", "6.875 µF"), 22e-6);
    assert_eq!(needed("10 µF", "capacitor", "parallel", "32 µF"), 22e-6);
    assert_eq!(needed("100", "resistor", "series", "320R"), 220.0);
    assert_eq!(needed("100, 220", "resistor", "parallel", "50"), number(&(BigRational::new(5500.into(), 30.into()))));
    assert_eq!(needed("10 mH", "inductor", "parallel", "Target: 6 mH."), 15e-3);
    for (v, c, k, t, part) in [
        ("100", "resistor", "parallel", "100", "already the target"),
        ("10k, 22k", "resistor", "parallel", "6.875k", "already the target"),
        ("100", "resistor", "parallel", "120", "not possible in parallel. Your value is 100 Ω, and every resistor added in parallel makes the total lower. Enter a target below 100 Ω, or choose series"),
        ("100", "resistor", "series", "75", "not possible in series"),
        ("10 µF", "capacitor", "parallel", "5 µF", "choose series for a lower total"),
        ("10 µF", "capacitor", "series", "15 µF", "choose parallel for a higher total"),
        ("100", "resistor", "parallel", "0", "above 0"),
        ("0", "resistor", "parallel", "10", "not possible"),
        ("100", "resistor", "parallel", "4,7", "not one value"),
        ("100", "resistor", "parallel", "50, 60", "not one value"),
        ("100", "resistor", "parallel", "50 60", "space between numbers"),
        ("100", "resistor", "parallel", "1e1", "contains an E"),
        ("100", "resistor", "parallel", "about 50", "not a value"),
        ("100,220", "resistor", "parallel", "50", "comma between digits"),
        ("1000G", "resistor", "parallel", "999G", "outside the range"),
        ("100k", "resistor", "parallel", "99999.9999", "about "),
    ] {
        match calculate(v, c, k, t) {
            Ok(a) => assert!(a.headline().contains(part), "{v} {t}: {}", a.report()),
            Err(e) => {
                let e = e.message();
                assert!(e.contains(part), "{v} {t}: {e}");
            }
        }
    }
    assert!(ok("10", "resistor", "series", "15k").notes[0].contains("although the target has a prefix"));
    assert!(ok("100,4.7k", "resistor", "parallel", "").notes.iter().all(|n| !n.contains("Commas")));
    assert!(ok("10 µF", "capacitor", "series", "6.875 µF").notes.is_empty());
    assert!(ok("10k", "resistor", "parallel", "75").notes[0].contains("read as 75 Ω"));
}

#[test]
fn shorts() {
    let a = ok("0, 0, 100", "resistor", "parallel", "");
    assert!(a.total.is_zero() && a.parts[0].share.is_none() && a.parts[2].share.as_ref().unwrap().is_zero());
    assert!(a.notes[0].contains("How 2 values of 0 share"));
    let a = ok("0, 100", "resistor", "series", "");
    assert_eq!((number(&a.total), a.notes.len()), (100.0, 0));
    assert!(ok("0, 0", "resistor", "series", "").report().contains("not known"));
    assert!(ok("0 H, 1 H", "inductor", "parallel", "").notes[0].contains("0 H in parallel"));
}

#[test]
fn display() {
    let r = |n: i64, d: i64| BigRational::new(n.into(), d.into());
    for (v, text) in [(r(9999999, 10000), "1 kΩ"), (r(470, 1000), "0.47 Ω"), (r(1, 100), "10 mΩ"), (r(1, 50_000_000), "20 nΩ"), (r(50_000_000_000_000, 1), "50000 GΩ"), (r(1_000_000, 1), "1 MΩ")] {
        assert_eq!(amount(&v, Component::Resistor, 6).0, text);
    }
    assert_eq!(amount(&r(4700, 1_000_000), Component::Capacitor, 6).0, "4700 µF");
    for (s, text) in [(r(1, 3), "33.33%"), (r(1, 1), "100%"), (r(0, 1), "0%"), (r(999_999, 1_000_000), "over 99.99%"), (r(1, 1_000_000), "under 0.001%")] {
        assert_eq!(percent(&s), text);
    }
    assert_eq!(ok("100, 220", "resistor", "parallel", "").report(), "Total resistance: 68.75 Ω (2 resistors in parallel)\n\n1/R = 1/(100 Ω) + 1/(220 Ω)\n\nShare of the current\nR1  100 Ω  68.75%\nR2  220 Ω  31.25%");
    assert!(ok("1, 2, 3, 4, 5, 6, 7", "resistor", "parallel", "").formula().ends_with("1/R1 + 1/R2 + … + 1/R7"));
    assert!(ok("1, 2, 3, 4, 5, 6, 7", "resistor", "series", "").formula().ends_with("R1 + R2 + … + R7"));
}

#[test]
fn limits() {
    let list = |n: usize| vec!["1k"; n].join(", ");
    assert_eq!(parallel(&list(MAX_PARTS)), 20.0);
    assert!(err(&list(MAX_PARTS + 1), "resistor", "parallel", "").contains("51 values"));
    assert!(err(&"1, ".repeat(700), "resistor", "parallel", "").contains("2000 characters"));
    assert!(err(&"9".repeat(1999), "resistor", "parallel", "").contains("30 characters"));
    assert!(err("5", "resistor", "parallel", &"9".repeat(5000)).contains("one value"));
    assert!(err("1, 2", "diode", "parallel", "").contains("component must be"));
    assert!(err("1, 2", "resistor", "mixed", "").contains("connection must be"));
}
