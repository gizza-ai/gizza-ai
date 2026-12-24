use super::*;

fn calc(voltage: &str, current: &str, resistance: &str, power: &str) -> Result<Solution, String> {
    calculate(&Input { voltage, current, resistance, power })
}

fn ok(v: &str, i: &str, r: &str, p: &str) -> Solution {
    calc(v, i, r, p).unwrap_or_else(|e| panic!("{v} | {i} | {r} | {p}: {e}"))
}

fn err(v: &str, i: &str, r: &str, p: &str) -> String {
    calc(v, i, r, p).map(|s| panic!("{v} | {i} | {r} | {p}: {}", s.result)).unwrap_err()
}

/// https://www.pearson.com/channels/calculators/ohms-law-calculator (2026-12-24), examples 1 to 4.
#[test]
fn pearson_examples() {
    let s = ok("12 V", "", "24 Ω", "");
    assert_eq!((s.current, s.power), (0.5, 6.0));
    assert_eq!(ok("5 V", "200 mA", "", "").resistance, 25.0);
    let s = ok("9 V", "", "220 Ω", "");
    assert_eq!(format!("{:.3} {:.2}", s.current, s.power), "0.041 0.37");
    let s = ok("12 V", "", "", "6 W");
    assert_eq!((s.resistance, s.current), (24.0, 0.5));
}

/// https://www.inchcalculator.com/ohms-law-calculator/ (2026-12-24), examples 1, 2 and 4. Example 3
/// (5 V and 20 W) prints 0.25 Ω, which is 5 ÷ 20. V² ÷ P is 1.25 Ω, so it is not used.
#[test]
fn inch_calculator_examples() {
    assert_eq!(ok("", "10 A", "2 Ω", "").voltage, 20.0);
    assert_eq!(ok("5 V", "2 A", "", "").power, 10.0);
    assert_eq!(ok("", "", "10 Ω", "40 W").current, 2.0);
}

/// OpenStax, College Physics 2e, examples 20.4 and 20.7, and the car outlet in 20.4 (2026-12-24).
#[test]
fn openstax_college_physics() {
    let hot = ok("12.0 V", "2.50 A", "", "");
    assert_eq!((hot.resistance, hot.power), (4.8, 30.0));
    let cold = ok("12.0 V", "", "0.350 Ω", "");
    assert_eq!(format!("{:.0}", cold.power), "411");
    assert_eq!(format!("{:.1}", ok("", "", "0.350 Ω", "411 W").current), "34.3");
    assert_eq!(ok("12 V", "20 A", "", "").power, 240.0);
}

/// OpenStax, Physics, 19.4 (2026-12-24): light bulb, boot warmers and the circuit in figure 19.21.
#[test]
fn openstax_physics() {
    assert_eq!(ok("120 V", "", "", "60 W").current, 0.5);
    let s = ok("18 V", "", "", "10 W");
    assert_eq!(format!("{:.0} {:.2}", s.resistance, s.current), "32 0.56");
    let s = ok("12 V", "", "100 Ω", "");
    assert_eq!(format!("{:.2} {:.1}", s.current, s.power), "0.12 1.4");
}

/// Siyavula, Physical Sciences grade 11, electric circuits, worked examples 8 to 11 and
/// exercise 11.6 (2026-12-24).
#[test]
fn siyavula_examples() {
    assert_eq!(ok("5 V", "", "2 Ω", "").power, 12.5);
    assert_eq!(ok("", "4 A", "15 Ω", "").power, 240.0);
    assert_eq!(ok("6 V", "0,25 A", "", "").resistance, 24.0);
    let s = ok("", "1,07 A", "", "6,42 W");
    assert_eq!(format!("{:.2} {:.2}", s.voltage, s.resistance), "6.00 5.61");
    assert_eq!(ok("1.00 × 10^8 V", "2.00 × 10^4 A", "", "").power, 2e12);
    assert_eq!(ok("", "5.00 A", "0.06 Ω", "").power, 1.5);
    assert_eq!(ok("", "5.00 A", "0.30 Ω", "").power, 7.5);
    let s = ok("6 V", "", "", "9.8 W");
    assert_eq!(format!("{:.2} {:.2}", s.resistance, s.current), "3.67 1.63");
}

/// From a Python 3 script with 50-digit decimals that uses only V = I × R and P = V × I. All six
/// pairs, random values, seed 20261224: [V, A, Ω, W].
#[test]
fn python_decimal_reference() {
    for (v, i, r, p, expected) in [
        ("212990.0", "0.0218", "", "", [2.12990e+5, 2.18000e-2, 9.77018e+6, 4.64318e+3]),
        ("0.27461", "", "0.383", "", [2.74610e-1, 7.16997e-1, 3.83000e-1, 1.96895e-1]),
        ("3359.6", "", "", "141440.0", [3.35960e+3, 4.21003e+1, 7.98000e+1, 1.41440e+5]),
        ("", "0.104", "0.988", "", [1.02752e-1, 1.04000e-1, 9.88000e-1, 1.06862e-2]),
        ("", "-3.11e-05", "", "9.5851e-07", [-3.08203e-2, -3.11000e-5, 9.91005e+2, 9.58510e-7]),
        ("", "", "4140.0", "292120.0", [3.47761e+4, 8.40002e+0, 4.14000e+3, 2.92120e+5]),
        ("0.5661", "0.000616", "", "", [5.66100e-1, 6.16000e-4, 9.18994e+2, 3.48718e-4]),
        ("47.018", "", "54800.0", "", [4.70180e+1, 8.57993e-4, 5.48000e+4, 4.03411e-2]),
        ("5358600.0", "", "", "12271000.0", [5.35860e+6, 2.28996e+0, 2.34004e+6, 1.22710e+7]),
        ("", "-0.74", "0.723", "", [-5.35020e-1, -7.40000e-1, 7.23000e-1, 3.95915e-1]),
        ("", "0.00239", "", "5.6436e-06", [2.36134e-3, 2.39000e-3, 9.88008e-1, 5.64360e-6]),
        ("", "", "79300.0", "0.0098815", [2.79929e+1, 3.53000e-4, 7.93000e+4, 9.88150e-3]),
        ("0.00015283", "4.93e-05", "", "", [1.52830e-4, 4.93000e-5, 3.10000e+0, 7.53452e-9]),
        ("180.26", "", "193000.0", "", [1.80260e+2, 9.33990e-4, 1.93000e+5, 1.68361e-1]),
        ("-129.34", "", "", "175.9", [-1.29340e+2, -1.35998e+0, 9.51042e+1, 1.75900e+2]),
        ("", "6.4", "78700.0", "", [5.03680e+5, 6.40000e+0, 7.87000e+4, 3.22355e+6]),
        ("", "0.592", "", "1.8785", [3.17314e+0, 5.92000e-1, 5.36004e+0, 1.87850e+0]),
        ("", "", "373.0", "3115.3", [1.07796e+3, 2.88998e+0, 3.73000e+2, 3.11530e+3]),
        ("1941700.0", "6.03", "", "", [1.94170e+6, 6.03000e+0, 3.22007e+5, 1.17085e+7]),
        ("-47.773", "", "101000.0", "", [-4.77730e+1, -4.73000e-4, 1.01000e+5, 2.25966e-2]),
        ("2.7083", "", "", "1.9771", [2.70830e+0, 7.30015e-1, 3.70992e+0, 1.97710e+0]),
        ("", "43.5", "9470000.0", "", [4.11945e+8, 4.35000e+1, 9.47000e+6, 1.79196e+10]),
        ("", "0.00605", "", "0.1541", [2.54711e+1, 6.05000e-3, 4.21009e+3, 1.54100e-1]),
        ("", "", "85100.0", "121590000.0", [3.21672e+6, 3.77993e+1, 8.51000e+4, 1.21590e+8]),
    ] {
        let s = ok(v, i, r, p);
        for (found, expected) in [s.voltage, s.current, s.resistance, s.power].into_iter().zip(expected) {
            assert!((found - expected).abs() <= 1.01e-5 * f64::abs(expected), "{v} | {i} | {r} | {p}: {found}, not {expected}");
        }
    }
}

#[test]
fn zeros_and_signs() {
    // A resistor without voltage, and an ideal wire.
    let s = ok("0", "", "4", "");
    assert_eq!((s.result.as_str(), s.notes.len()), ("Current: 0 A, Power: 0 W", 0));
    assert_eq!(ok("", "0", "4", "").result, "Voltage: 0 V, Power: 0 W");
    assert_eq!(ok("0 V", "5 A", "", "").result, "Resistance: 0 Ω, Power: 0 W");
    assert_eq!(ok("", "5 A", "0", "").result, "Voltage: 0 V, Power: 0 W");
    assert_eq!(ok("", "-5 A", "", "0").result, "Voltage: 0 V, Resistance: 0 Ω");
    let s = ok("", "", "4", "0 W");
    assert_eq!((s.result.as_str(), s.notes.len()), ("Voltage: 0 V, Current: 0 A", 0));
    for (v, i, r, p, message) in [
        ("0", "0", "", "", "both 0, which is true for every resistance"),
        ("0", "", "0", "", "the current can be anything"),
        ("0", "", "", "0", "current and resistance can be anything"),
        ("", "0", "", "0", "voltage and resistance can be anything"),
        ("", "", "0", "0", "the current can be anything"),
        ("12", "0", "", "", "open circuit"),
        ("12", "", "", "0", "open circuit"),
        ("-12", "", "0", "", "short circuit"),
        ("0", "", "", "5", "Check the value that is 0"),
        ("", "0", "", "5", "Check the value that is 0"),
        ("", "", "0", "5", "Check the value that is 0"),
        ("-12", "2", "", "", "opposite signs"),
        ("12", "−2 A", "", "", "opposite signs"),
        ("12", "", "-4", "", "never below 0"),
        ("12", "", "", "-4", "only takes up power"),
    ] {
        let e = err(v, i, r, p);
        assert!(e.contains(message), "{v} | {i} | {r} | {p}: {e}");
    }
    let s = ok("-12", "", "4", "");
    assert_eq!((s.result.as_str(), s.calculation[1].as_str()), ("Current: -3 A, Power: 36 W", "P = V² ÷ R = (-12 V)² ÷ 4 Ω = 36 W"));
    assert_eq!(ok("-12", "-3", "", "").result, "Resistance: 4 Ω, Power: 36 W");
}

#[test]
fn number_of_values() {
    assert!(err("", "", "", "").contains("Enter two of"));
    assert!(err("", "?", "solve", "5 W").contains("Only power is given"));
    assert!(err("5", "1", "5", "").contains("3 values are given (voltage, current, resistance)"));
    assert!(err("5", "1", "5", "5").contains("4 values are given"));
}

/// Input that a person could mean in two ways, and that names the ways out.
#[test]
fn ambiguous_input_is_refused() {
    for (v, i, r, p, message) in [
        ("1,500", "", "1", "", "could be 1500 or 1.500"),
        ("1", "", "10m", "", "write 10M, for milliohms write 10 mΩ"),
        ("1", "", "4m7", "", "milliohms or megohms"),
        ("1", "", "4E7", "", "in an older notation, 4.7 Ω"),
        ("500 MV", "", "1", "", "For millivolts write 500 mV"),
        ("1", "20 MA", "", "", "For milliamps write 20 mA"),
        ("1", "20m", "", "", "Write 20 mA for thousandths"),
        ("500m", "", "1", "", "Write 500 mV for thousandths"),
        ("5k", "", "1", "", "written like a resistance"),
        ("1", "", "", "5M", "written like a resistance"),
        ("10 Vpp", "", "1", "", "peak-to-peak value by 2.82843"),
        ("1", "3 A peak", "", "", "Enter the RMS value"),
        ("1", "", "", "1 hp", "735.5 W (metric)"),
        ("1", "", "", "100 BTU/h", "0.293071 W"),
        ("1", "", "", "5 kVA", "apparent"),
        ("1", "", "", "2 kWh", "energy, not power"),
        ("1", "2000 mAh", "", "", "charge of a battery"),
        ("1 500", "", "1", "", "without spaces"),
        ("12/24 V", "", "1", "", "not one value"),
        ("12V2A", "", "1", "", "every value in its own field"),
        ("12 V 2 A", "", "1", "", "every value in its own field"),
        ("5-12 V", "", "1", "", "not one value"),
        ("1", "", "4k7 5%", "", "tolerance"),
        ("2 A", "", "1", "", "is a current, but this field is the voltage. Put it in current"),
        ("1", "", "5 V", "", "Put it in voltage"),
        ("1", "", "", "10 ohm", "Put it in resistance"),
        ("1", "60 W", "", "", "Put it in power"),
    ] {
        let e = err(v, i, r, p);
        assert!(e.contains(message), "{v} | {i} | {r} | {p}: {e}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    for (v, i, r, p, value, note) in [
        ("12,5", "", "1", "", 12.5, "12,5 was read as 12.5"),
        ("230 VAC", "", "1", "", 230.0, "read as an RMS value"),
        ("0.4 kV (AC)", "", "1", "", 400.0, "read as an RMS value"),
        ("230 V RMS", "", "1", "", 230.0, "read as an RMS value"),
        ("1", "20", "", "", 20.0, "For milliamps write 20 mA"),
        ("1", "2 A AC", "", "", 2.0, "read as an RMS value"),
        ("1", "", "50 mΩ", "", 0.05, "was read as milliohms"),
        ("1", "", "", "5 MW", 5e6, "For milliwatts write 5 mW"),
    ] {
        let s = ok(v, i, r, p);
        let found = if v != "1" { s.voltage } else if !i.is_empty() { s.current } else if !r.is_empty() { s.resistance } else { s.power };
        assert_eq!(found, value, "{v} | {i} | {r} | {p}");
        assert!(s.notes.len() == 1 && s.notes[0].contains(note), "{:?}", s.notes);
        assert!(s.report().contains(note));
    }
}

#[test]
fn accepted_spellings() {
    for (text, value) in [("12", 12.0), ("+12 V", 12.0), (" 12\u{a0}V ", 12.0), ("12 volts", 12.0), ("12 Vdc", 12.0), ("12 V DC", 12.0), ("1.500", 1.5), (".5", 0.5), ("5.", 5.0), ("1,234,567.5", 1234567.5), ("−12 V", -12.0), ("- 12", -12.0), ("3V3", 3.3), ("3 uV", 3e-6), ("3 μV", 3e-6), ("3 µV", 3e-6), ("2 kilovolts", 2000.0), ("1E3", 1000.0), ("10^3 V", 1000.0), ("10³ V", 1000.0), ("5×10⁻³ V", 0.005)] {
        // 6 significant digits
        let expected: f64 = format!("{value:.5e}").parse().unwrap();
        assert_eq!(ok(text, "", "1", "").voltage, expected, "{text}");
    }
    for (text, value) in [("4k7", 4700.0), ("4K7Ω", 4700.0), ("0R22", 0.22), ("2.2 kΩ", 2200.0), ("2.2 k\u{2126}", 2200.0), ("1meg", 1e6), ("1 Mohm", 1e6), ("3 megohms", 3e6), ("5 milliohm", 0.005), ("1 TΩ", 1e12), ("1.5e3", 1500.0)] {
        assert_eq!(ok("1", "", text, "").resistance, value, "{text}");
    }
    for (text, value) in [("1/4 W", 0.25), ("1/8", 0.125), ("1/2W", 0.5), ("1.5 kilowatts", 1500.0), ("2W5", 2.5), ("5 megawatts", 5e6)] {
        assert_eq!(ok("1", "", "", text).power, value, "{text}");
    }
    for (text, value) in [("1A5", 1.5), ("5 amps", 5.0), ("3 nA", 3e-9), ("3 pA", 3e-12), ("20 milliamps", 0.02)] {
        assert_eq!(ok("1", text, "", "").current, value, "{text}");
    }
}

#[test]
fn hostile_input() {
    let long = "9".repeat(101);
    for text in ["é", "Ω", "12 é", "1/", "1/0", "1/é", "1/99999999", "V", "-", ".", ",", "1..2", "1,,2", "1,23,456", "1e", "1e400", "1e-400", "1e99999999999999999999", "1.1e15", "9e-16", "12 V😀", "10^", "10⁻", "2 x 10", "2 x 103", "NaN", "inf", "¹", "٣", "12\0", &long, "5 PA", "5 mm"] {
        for k in 0..4 {
            let mut f = [""; 4];
            f[k] = text;
            f[if k == 0 { 2 } else { 0 }] = "1";
            let e = err(f[0], f[1], f[2], f[3]);
            assert!(e.starts_with(KINDS[k].name()) && e.chars().count() < 350, "{text}: {e}");
        }
    }
    assert!(err(&"9".repeat(200_000), "1", "", "").contains("at most 100 characters"));
    // The largest and smallest results are still finite numbers.
    assert_eq!(ok("1e15", "", "1e-15", "").power, 1e45);
    assert_eq!(ok("1e-15", "", "1e15", "").current, 1e-30);
}

#[test]
fn no_floating_point_noise() {
    // In binary, 0.1 × 3 is 0.30000000000000004.
    assert_eq!(ok("", "0.1", "3", "").result, "Voltage: 0.3 V, Power: 30 mW");
    assert_eq!(ok("0.3", "0.1", "", "").result, "Resistance: 3 Ω, Power: 30 mW");
    // 999.9999 mA rounds up to the next unit.
    assert_eq!(ok("0.9999999", "", "1", "").result, "Current: 1 A, Power: 1 W");
    assert_eq!(ok("", "5 A", "0.01 mΩ", "").result, "Voltage: 50 µV, Power: 250 µW");
    assert_eq!(ok("1e15", "", "1", "").result, "Current: 1e12 kA, Power: 1e21 GW");
}

#[test]
fn page_report() {
    assert_eq!(
        ok("", "", "1k", "1/4 W").report(),
        "Voltage: 15.8114 V\nCurrent: 15.8114 mA\n\nGiven:\nResistance: 1 kΩ\nPower: 250 mW\n\nCalculation:\n- V = √(P × R) = √(250 mW × 1 kΩ) = 15.8114 V\n- I = √(P ÷ R) = √(250 mW ÷ 1 kΩ) = 15.8114 mA\n\nNotes:\n- Power and resistance do not tell the direction of the current, so voltage and current are given as positive."
    );
}
