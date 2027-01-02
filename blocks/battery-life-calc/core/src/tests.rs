use super::*;

fn input<'a>(fields: &[(&str, &'a str)]) -> Input<'a> {
    let mut i = Input::default();
    for (name, value) in fields {
        *match *name {
            "capacity" => &mut i.capacity,
            "load" => &mut i.load,
            "voltage" => &mut i.voltage,
            "usable" => &mut i.usable,
            "efficiency" => &mut i.efficiency,
            "sleep" => &mut i.sleep_load,
            "active" => &mut i.active_share,
            "runtime" => &mut i.runtime,
            _ => panic!("{name}"),
        } = value;
    }
    i
}

fn ok(fields: &[(&str, &str)]) -> Answer {
    calculate(&input(fields)).unwrap_or_else(|e| panic!("{fields:?}: {e:?}"))
}

fn err(fields: &[(&str, &str)]) -> String {
    match calculate(&input(fields)) {
        Err(e) => e.message(),
        Ok(a) => panic!("{fields:?} gave {}", a.report()),
    }
}

/// Load 50 mA unless the field is the load itself.
fn with(name: &str, value: &str) -> Vec<(&'static str, String)> {
    let mut f = vec![("capacity", "2000 mAh".to_string()), ("load", "50 mA".to_string())];
    f.retain(|x| x.0 != name);
    let name = ["capacity", "load", "voltage", "usable", "efficiency", "sleep", "active", "runtime"].into_iter().find(|n| *n == name).unwrap();
    f.push((name, value.to_string()));
    f
}

fn ok1(name: &str, value: &str) -> Answer {
    let f = with(name, value);
    ok(&f.iter().map(|(n, v)| (*n, v.as_str())).collect::<Vec<_>>())
}

fn err1(name: &str, value: &str) -> String {
    let f = with(name, value);
    err(&f.iter().map(|(n, v)| (*n, v.as_str())).collect::<Vec<_>>())
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * b.abs()
}

/// 300 cases from a Python script with exact fractions, which calculates in coulombs,
/// joules and seconds. The last column is the runtime in h, or the capacity in Ah.
#[test]
fn python_fractions() {
    let mut count = 0;
    for line in include_str!("python_cases.txt").lines() {
        let c: Vec<&str> = line.split('|').collect();
        let a = calculate(&Input { capacity: c[0], load: c[1], voltage: c[2], usable: c[3], efficiency: c[4], sleep_load: c[5], active_share: c[6], runtime: c[7] }).unwrap();
        let got = if c[7].is_empty() { a.hours } else { a.ah }.unwrap();
        assert!(near(got, c[8].parse().unwrap()), "{line}: {got}");
        count += 1;
    }
    assert_eq!(count, 300);
}

/// The reference table on https://www.easyunitconverter.com/battery-life-calculator.
#[test]
fn published_table() {
    for (mah, ma, efficiency, hours) in [
        ("500 mAh", "50 mA", "80", 8.0),
        ("1000 mAh", "100 mA", "80", 8.0),
        ("1500 mAh", "50 mA", "85", 25.5),
        ("2000 mAh", "100 mA", "80", 16.0),
        ("2000 mAh", "500 mA", "70", 2.8),
        ("3000 mAh", "150 mA", "85", 17.0),
        ("5000 mAh", "100 mA", "90", 45.0),
        ("10000 mAh", "200 mA", "85", 42.5),
        ("20000 mAh", "1000 mA", "80", 16.0),
    ] {
        assert!(near(ok(&[("capacity", mah), ("load", ma), ("efficiency", efficiency)]).hours.unwrap(), hours), "{mah} {ma}");
    }
    // Same page: 100 mA for 10% and 5 mA asleep are 14.5 mA, and 110.3 h at 80%.
    let a = ok(&[("capacity", "2000 mAh"), ("load", "100 mA"), ("sleep", "5 mA"), ("active", "10%"), ("efficiency", "80%")]);
    assert!(near(a.amps.unwrap(), 0.0145));
    assert_eq!(a.result, "110.345 h (4.6 days)");
}

/// Worked examples that others published.
#[test]
fn published_examples() {
    // https://www.circuits-diy.com/tools/battery-life-calculator: 1.01 mA, 2,021 hours, 84 days
    // (they round the average of 1.0095 mA first).
    let a = ok(&[("capacity", "2400 mAh"), ("load", "20 mA"), ("sleep", "10 µA"), ("active", "5%"), ("usable", "85%")]);
    assert!(near(a.amps.unwrap(), 0.0010095));
    assert_eq!(a.result, "2,020.8 h (84.2 days)");
    // Same page: 220 mAh at 10 µA with 85% is 779 days, or 2.1 years.
    assert_eq!(ok(&[("capacity", "220 mAh"), ("load", "10 µA"), ("usable", "85")]).result, "18,700 h (779.17 days, 2.13 years)");
    // https://applied-ee.github.io, battery life estimation: 230 mAh at 2.25 µA is 102,222 h, 11.7 years.
    assert_eq!(ok(&[("capacity", "230 mAh"), ("load", "2.25 µA")]).result, "102,222 h (4,259.26 days, 11.66 years)");
    // Same page: 5 µA for 3 years with a margin of 0.80 needs 164 mAh (164.3625).
    assert_eq!(ok(&[("load", "5 µA"), ("runtime", "3 years"), ("usable", "80%")]).result, "164.363 mAh (0.164363 Ah)");
    // https://learn.adafruit.com/energy-budgets: 100 mAh at 10 mA is 10 hours.
    assert_eq!(ok(&[("capacity", "100mAh"), ("load", "10mA")]).result, "10 h");
}

/// Values from the task, recalculated by hand.
#[test]
fn sure_values() {
    assert_eq!(ok(&[("capacity", "2000 mAh"), ("load", "50 mA")]).result, "40 h (1.67 days)");
    assert_eq!(ok(&[("capacity", "100 Ah"), ("voltage", "12 V"), ("load", "60 W")]).result, "20 h");
    assert_eq!(ok(&[("capacity", "100 Ah"), ("voltage", "12"), ("load", "60 W"), ("usable", "50%"), ("efficiency", "85%")]).result, "8.5 h (8 h 30 min)");
    let a = ok(&[("capacity", "10,000 mAh"), ("voltage", "3.7 V")]);
    assert_eq!((a.solved, a.result.as_str()), (Solved::Conversion, "10,000 mAh at 3.7 V = 37 Wh"));
    assert!(a.notes.iter().any(|n| n.contains("7,400 mAh at 5 V")), "{:?}", a.notes);
    assert_eq!(ok(&[("capacity", "37 Wh"), ("voltage", "5 V")]).result, "37 Wh at 5 V = 7,400 mAh (7.4 Ah)");
    assert_eq!(ok(&[("capacity", "225 mAh"), ("load", "20 uA")]).result, "11,250 h (468.75 days, 1.28 years)");
    let a = ok(&[("load", "80 mA"), ("sleep", "10 µA"), ("active", "1%")]);
    assert_eq!((a.solved, a.result.as_str()), (Solved::AverageLoad, "0.8099 mA"));
    // 2000 mAh back from 50 mA and 40 h
    assert_eq!(ok(&[("load", "50 mA"), ("runtime", "40 h"), ("voltage", "3.7")]).result, "2,000 mAh (2 Ah), 7.4 Wh at 3.7 V");
    assert_eq!(ok(&[("load", "60 W"), ("runtime", "20 h"), ("voltage", "12 V")]).result, "1,200 Wh, or 100 Ah (100,000 mAh) at 12 V");
}

#[test]
fn reports() {
    let a = ok(&[("capacity", "100 Ah"), ("voltage", "12 V"), ("load", "60 W"), ("usable", "50%"), ("efficiency", "85%")]);
    assert_eq!(
        a.report(),
        "Runtime: 8.5 h (8 h 30 min)\n\nCapacity: 100 Ah at 12 V = 1,200 Wh\nUsable share: 50%\nEfficiency: 85%\nLoad: 60 W\n\n\
         Calculation: 1,200 Wh × 50% × 85% ÷ 60 W = 8.5 h\n\n\
         This is an estimate. The real runtime is shorter at high currents, in the cold and with an old battery."
    );
    let a = ok(&[("load", "80 mA"), ("sleep", "0"), ("active", "1")]);
    assert_eq!(
        a.report(),
        "Average load: 0.8 mA\n\nNote: active_share: \"1\" was read as 1%.\n\nLoad: 80 mA for 1% of the time, 0 µA for 99%\n\n\
         Calculation: 80 mA × 1% + 0 µA × 99% = 0.8 mA"
    );
}

#[test]
fn a_missing_voltage_is_asked_for() {
    for f in [
        &[("capacity", "2000 mAh"), ("load", "5 W")][..],
        &[("capacity", "37 Wh"), ("load", "500 mA")],
        &[("load", "80 mA"), ("sleep", "1 mW"), ("active", "1%")],
    ] {
        assert!(err(f).contains("so the battery voltage is needed. Add voltage"), "{f:?}");
    }
    assert!(matches!(calculate(&input(&[("capacity", "2000 mAh")])), Err(Problem::Missing(_))));
    assert!(matches!(calculate(&input(&[("capacity", "2000")])), Err(Problem::Invalid(_))));
    for (f, text) in [
        (&[][..], "Fill in capacity and load"),
        (&[("load", "5 W")], "Add capacity"),
        (&[("runtime", "5 h")], "Fill in capacity and load"),
        (&[("capacity", "5 Ah"), ("runtime", "5 h")], "load is empty"),
        (&[("capacity", "5 Ah"), ("load", "1 A"), ("runtime", "5 h")], "nothing to calculate"),
        (&[("load", "1 A"), ("sleep", "1 mA")], "active_share is empty"),
        (&[("load", "1 A"), ("active", "1%")], "sleep_load is empty"),
        (&[("sleep", "1 A"), ("active", "1%")], "load is empty"),
        (&[("load", "1 A"), ("sleep", "0"), ("active", "0")], "there is no load"),
    ] {
        assert!(err(f).contains(text), "{f:?}: {}", err(f));
    }
}

/// Texts that a person could mean in two ways: refused, or named in a note.
#[test]
fn two_readings() {
    for (name, text, message) in [
        ("capacity", "2000", "has no unit"),
        ("load", "50", "has no unit"),
        ("load", "5V 2A", "write 10 W"),
        ("load", "5 V / 2 A", "write 10 W"),
        ("load", "5V⎓2.4A", "write 12 W"),
        ("load", "5V, 500mA", "write 2.5 W"),
        ("load", "2A @ 5V", "write 10 W"),
        ("load", "5V x 2A", "write 10 W"),
        ("capacity", "12V 100Ah", "Enter 100 Ah as the capacity and 12 V as the voltage"),
        ("capacity", "10000mAh/37Wh", "not one value"),
        ("capacity", "10 000 mAh", "space inside the number"),
        ("capacity", "2000,000 mAh", "unusual place"),
        ("capacity", "50 MWh", "means mega"),
        ("load", "50 MW", "means mega"),
        ("voltage", "3700 MV", "means mega"),
        ("load", "50-100 mA", "not a range"),
        ("load", "50 mA 100 mA", "not one value"),
        ("load", "2000 mAh", "is a charge"),
        ("capacity", "2000 mA", "is a current"),
        ("usable", "1", "could be 100% or 1%"),
        ("active", "0.05", "could be 5% or 0.05%"),
        ("runtime", "30", "without a unit"),
        ("runtime", "6 m", "minutes or months"),
        ("runtime", "8:30", "hours and minutes or minutes and seconds"),
        ("runtime", "1 day 24 h", "more than one time"),
        ("runtime", "24 h 1 day", "more than one time"),
        ("runtime", "1.5 h 20 min", "decimals before the last part"),
    ] {
        let e = err1(name, text);
        assert!(e.starts_with(if name == "active" { "active_share" } else { name }) && e.contains(message), "{name} {text}: {e}");
    }
    for (name, text, hours, note) in [
        ("capacity", "10,000 mAh", 200.0, "was read as 10000, with the comma as a thousands separator"),
        ("capacity", "10.000 mAh", 0.2, "If you mean 10000, write it like that"),
        ("capacity", "2,5 Ah", 50.0, "was read as 2.5"),
        ("capacity", "2000 MAH", 40.0, "\"MAH\" was read as mAh"),
        ("load", "50 MA", 40.0, "\"MA\" was read as mA"),
        ("load", "about 50 mA", 40.0, "calculated as exactly 50 mA"),
        ("efficiency", "0.5", 20.0, "was read as 50%"),
    ] {
        let a = ok1(name, text);
        assert!(near(a.hours.unwrap(), hours), "{text}: {:?}", a.hours);
        assert!(a.notes.iter().any(|n| n.contains(note)), "{text}: {:?}", a.notes);
    }
}

/// Words for an empty field, and what the shares leave of a conversion.
#[test]
fn empty_on_purpose() {
    let a = ok(&[("capacity", "2000 mAh"), ("load", "50 mA"), ("voltage", "none"), ("runtime", "Solve"), ("sleep", "none"), ("active", "none")]);
    assert_eq!(a.result, "40 h (1.67 days)");
    assert_eq!(ok(&[("capacity", "solve"), ("load", "50 mA"), ("runtime", "40 h")]).result, "2,000 mAh (2 Ah)");
    // By hand: 37 Wh × 80% × 90% = 26.64 Wh
    let a = ok(&[("capacity", "10000 mAh"), ("load", "none"), ("voltage", "3.7"), ("usable", "80%"), ("efficiency", "90%")]);
    assert_eq!(a.left.as_deref(), Some("7,200 mAh = 26.64 Wh"));
    assert!(a.report().contains("Left for the device: 7,200 mAh = 26.64 Wh"));
    assert_eq!(ok(&[("capacity", "10000 mAh"), ("voltage", "3.7")]).left, None);
}

#[test]
fn accepted_forms() {
    for text in ["2000mAh", "2000 mah", "2000 mAH", "2 Ah", "2ah", "2 A h", "2000 mA·h", "2 amp-hours", "2000 milliamp hours", "Capacity: 2000 mAh", "\"2000 mAh\"", "2000 mAh.", "\u{feff}2000\u{a0}mAh ", "2e3 mAh", "battery capacity: 2000 mAh"] {
        let a = ok1("capacity", text);
        assert_eq!(a.hours, Some(40.0), "{text}");
        assert!(a.notes.is_empty(), "{text}: {:?}", a.notes);
    }
    for text in ["50mA", "50 ma", "0.05 A", "50000 µA", "50000 μA", "50000 uA", "50000 UA", "50 milliamps", "Load current: 50 mA", ".05 amps"] {
        assert!(near(ok1("load", text).hours.unwrap(), 40.0), "{text}");
    }
    for text in ["12 V", "12V", "12", "12 volts", "12 V DC", "12000 mV"] {
        let a = ok(&[("capacity", "100 Ah"), ("voltage", text), ("load", "0.06 kW")]);
        assert_eq!(a.hours, Some(20.0), "{text}");
    }
    for (text, hours) in [("24h", 24.0), ("90 min", 1.5), ("8 h 30 min", 8.5), ("8h 30m", 8.5), ("1 day 12 hours", 36.0), ("2 weeks", 336.0), ("6 months", 4383.0), ("1 year", 8766.0), ("60 min", 1.0), ("90 s", 0.025)] {
        let a = ok(&[("load", "1 A"), ("runtime", text)]);
        assert!(near(a.ah.unwrap(), hours), "{text}: {:?}", a.ah);
        assert_eq!(a.notes.iter().any(|n| n.contains("365.25")), text.contains("month") || text.contains("year"), "{text}");
    }
    for text in ["80", "80%", "80 %", "80 percent", "Efficiency: 80%"] {
        assert_eq!(ok1("efficiency", text).hours, Some(32.0), "{text}");
    }
}

#[test]
fn refused_with_advice() {
    for (name, text, message) in [
        ("capacity", "-5 Ah", "cannot be negative"),
        ("capacity", "0 Ah", "above 0"),
        ("capacity", "0.0009 mAh", "above 0"),
        ("capacity", "1000001 Ah", "1,000,000 Ah"),
        ("capacity", "1e999 Ah", "not one number"),
        ("capacity", "é", "no number in front"),
        ("capacity", "5 é", "not a unit"),
        ("capacity", "1/2 Ah", "not one value"),
        ("capacity", "1_000 mAh", "not one value"),
        ("capacity", "0x10 Ah", "not one value"),
        ("capacity", "2000 mAh battery", "not a unit"),
        ("capacity", "2000 mA/h", "not a unit"),
        ("load", "0", "above 0"),
        ("load", "0 W", "above 0"),
        ("load", "50 mA average", "not a unit"),
        ("load", "1001 kW", "1,000 kW"),
        ("voltage", "0", "0.1 V"),
        ("voltage", "1501", "1,500 V"),
        ("voltage", "5 A", "is a current"),
        ("usable", "0", "from 1% to 100%"),
        ("usable", "0.5%", "from 1% to 100%"),
        ("usable", "101", "more than 100%"),
        ("efficiency", "80 V", "not a percentage"),
        ("runtime", "é", "no number in front"),
        ("runtime", "3 fortnights", "not a time"),
        ("runtime", "24/7", "not a time"),
    ] {
        let e = err1(name, text);
        assert!(e.contains(message), "{name} {text}: {e}");
    }
    for name in ["capacity", "load", "voltage", "usable", "efficiency", "sleep", "active", "runtime"] {
        assert!(err1(name, &"9".repeat(MAX_CHARS + 1)).contains("longer than 100 characters"), "{name}");
        // Awkward texts must give a message, not a panic.
        for text in ["µ", "µ5", "5µ", "e", "5e", "5e+", "5e−", "é5 mA", "“5", "\"", "'", "~", ":", "load:", "capacity:", "about ", ",", "5 m\u{300}A", "５ mA", "∞ A", "1e400 A", "NaN", "5 V A 5", "\u{200b}", "5-", "- 5"] {
            let f = with(name, text);
            let _ = calculate(&input(&f.iter().map(|(n, v)| (*n, v.as_str())).collect::<Vec<_>>()));
        }
    }
    assert!(err(&[("load", "1 A"), ("runtime", "101 years")]).contains("100 years"));
    assert!(err(&[("load", "1 A"), ("runtime", "0 h")]).contains("1 second"));
}

/// The advice in the messages works when it is followed.
#[test]
fn advice_works() {
    let e = err(&[("capacity", "10000 mAh"), ("voltage", "3.7 V"), ("load", "5V 2A")]);
    assert!(e.contains("write 10 W."), "{e}");
    assert_eq!(ok(&[("capacity", "10000 mAh"), ("voltage", "3.7 V"), ("load", "10 W")]).result, "3.7 h (3 h 42 min)");
    assert_eq!(ok1("usable", "100%").hours, Some(40.0));
    assert!(near(ok1("usable", "1%").hours.unwrap(), 0.4));
}

#[test]
fn notes_about_the_result() {
    let has = |f: &[(&str, &str)], text: &str| ok(f).notes.iter().any(|n| n.contains(text));
    // Just below and above 10 years: 87,660 h
    assert!(!has(&[("capacity", "8766 mAh"), ("load", "0.1 mA")], "Self-discharge"));
    assert!(has(&[("capacity", "8767 mAh"), ("load", "0.1 mA")], "Self-discharge"));
    assert!(has(&[("load", "1 µA"), ("runtime", "11 years")], "Self-discharge"));
    let bank = "power bank";
    assert!(has(&[("capacity", "10000 mAh"), ("load", "500 mA")], "enter 3.7 V as the voltage and the load in W"));
    assert!(has(&[("capacity", "10000 mAh"), ("load", "500 mA"), ("voltage", "3.7")], "7,400 mAh at 5 V, before losses. For a device at the 5 V output, enter the load in W"));
    assert!(!has(&[("capacity", "10000 mAh"), ("load", "2 W"), ("voltage", "3.7")], "enter the load"));
    assert!(has(&[("capacity", "10000 mAh"), ("load", "2 W"), ("voltage", "5")], "Then enter 3.7 V"));
    assert!(!has(&[("capacity", "4999 mAh"), ("load", "500 mA")], bank));
    assert!(!has(&[("capacity", "100 Ah"), ("load", "500 mA")], bank));
    assert!(!has(&[("capacity", "10000 mAh"), ("load", "60 W"), ("voltage", "12")], bank));
    assert!(has(&[("capacity", "100 Ah"), ("load", "60 W"), ("voltage", "230 V")], "mains voltage"));
    assert!(has(&[("load", "10 µA"), ("sleep", "80 mA"), ("active", "1%")], "swapped"));
}

#[test]
fn shown_values() {
    use crate::show::*;
    for (hours, text) in [
        (1e-4, "0.0001 h (0.36 s)"), (0.5, "0.5 h (30 min)"), (1.0, "1 h"), (0.9999, "0.9999 h"), (1.9999, "1.9999 h"),
        (23.9999, "23.9999 h (1 day)"), (24.0, "24 h (1 day)"), (8766.0, "8,766 h (365.25 days, 1 year)"), (0.1 + 0.2, "0.3 h (18 min)"),
    ] {
        assert_eq!(time(hours), text);
    }
    assert_eq!([current(1.0), current(0.99999999), current(0.0008099), current(2e-5), current(1e-9)], ["1 A", "1 A", "0.8099 mA", "20 µA", "0.001 µA"]);
    assert_eq!([power(60.0), power(12000.0), power(0.5)], ["60 W", "12 kW", "500 mW"]);
    assert_eq!([energy(37.0), energy(13500.0), energy(0.5)], ["37 Wh", "13.5 kWh", "500 mWh"]);
}
