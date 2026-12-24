use super::*;

fn calc(vin: &str, r1: &str, r2: &str, vout: &str, load: &str) -> Result<Solution, String> {
    calculate(&Input { vin, r1, r2, vout, load })
}

fn ok(vin: &str, r1: &str, r2: &str, vout: &str, load: &str) -> Solution {
    calc(vin, r1, r2, vout, load).unwrap_or_else(|e| panic!("{vin} | {r1} | {r2} | {vout} | {load}: {e}"))
}

fn answer(s: &Solution) -> f64 {
    match s.solved_for {
        "vin" => s.vin,
        "r1" => s.r1,
        "r2" => s.r2,
        _ => s.vout,
    }
}

/// Printed examples of https://www.pearson.com/channels/calculators/voltage-divider-calculator
/// (2026-12-24).
#[test]
fn pearson_examples() {
    let s = ok("5 V", "10 kΩ", "20 kΩ", "", "");
    assert_eq!(format!("{:.2} {:.3} {:.2}", s.vout, s.current * 1e3, s.total_power * 1e3), "3.33 0.167 0.83");
    assert_eq!(ok("5", "10k", "", "2.5", "").r2, 10_000.0);
    assert_eq!(ok("9 V", "", "10k", "5 V", "").r1, 8_000.0);
    // Loaded: 1.667 V, 2.381 V.
    let s = ok("5", "1k", "1k", "", "1k");
    assert_eq!((format!("{:.3}", s.vout), s.vout_without_load), ("1.667".into(), Some(2.5)));
    assert_eq!(format!("{:.3}", ok("5", "10k", "10k", "", "100k").vout), "2.381");
    // A 10 kΩ potentiometer at 50% with 10 kΩ, and at 9 V without a load.
    assert_eq!(ok("5", "5k", "5k", "", "10k").vout, 2.0);
    assert_eq!(ok("9", "5k", "5k", "", "").vout, 4.5);
}

/// Texas Instruments, datasheet TPS629210-Q1 (SLVSFS6C), table 9-2 "Setting the Output
/// Voltage": the divider R1, R2 keeps its tap at 0.6 V, so the "exact output voltage"
/// of the table is the input of the divider.
#[test]
fn ti_feedback_table() {
    for (r1, r2, exact) in [
        ("51k", "150k", "0.804"),
        ("130k", "130k", "1.200"),
        ("150k", "100k", "1.500"),
        ("475k", "237k", "1.803"),
        ("523k", "165k", "2.502"),
        ("619k", "137k", "3.311"),
        ("619k", "84.5k", "4.995"),
    ] {
        assert_eq!(format!("{:.3}", ok("", r1, r2, "0.6 V", "").vin), exact, "{r1} {r2}");
        assert_eq!(format!("{:.2}", ok(exact, r1, r2, "", "").vout), "0.60", "{r1} {r2}");
    }
}

/// https://www.tutorialspoint.com/loaded-and-unloaded-voltage-dividers (2026-12-24): 200 V,
/// 100 Ω and 150 Ω with a load of 250 Ω. It cuts off digits instead of rounding.
#[test]
fn tutorialspoint_loaded_example() {
    let s = ok("200 V", "100", "150", "", "250");
    for (found, printed) in [(s.vout, 96.77), (s.current, 1.032), (s.load_current.unwrap(), 0.387), (s.r2_current, 0.645)] {
        assert!((found - printed).abs() < 0.0011 * printed, "{found} {printed}");
    }
}

/// https://spinningnumbers.org/a/voltage-divider-design.html (2026-12-24): dividers for 50%, 90%
/// and 10% with a load of 10 × R2 give 0.48, 0.89 and 0.091 of the input. The last one is cut off, not rounded (0.0917).
#[test]
fn spinning_numbers_loaded_ratios() {
    for (r1, r2, load, printed, last_digit) in [("1k", "1k", "10k", 0.48, 0.01), ("1k", "9k", "90k", 0.89, 0.01), ("9k", "1k", "10k", 0.091, 0.001)] {
        let found = ok("1 V", r1, r2, "", load).vout;
        assert!((found - printed).abs() < last_digit, "{found} {printed}");
    }
}

/// https://forum.digikey.com/t/voltage-divider-fundamentals/43460 (2026-12-24): a 1 MΩ meter reads
/// 5.00 V on a pair of 1 kΩ and 4.76 V on a pair of 100 kΩ, where 5 V is ideal.
#[test]
fn digikey_meter_loading() {
    assert_eq!(format!("{:.2}", ok("10", "1k", "1k", "", "1M").vout), "5.00");
    assert_eq!(format!("{:.2}", ok("10", "100k", "100k", "", "1M").vout), "4.76");
}

/// Wikipedia, "Voltage divider": 6 V from 9 V needs R2 = 2 × R1.
#[test]
fn wikipedia_ratio() {
    assert_eq!(ok("9 V", "1k", "", "6 V", "").r2, 2_000.0);
    assert_eq!(ok("9 V", "", "2k", "6 V", "").r1, 1_000.0);
}

/// From a Python 3 script with exact fractions that solves Kirchhoff's current law at the
/// output, (Vin - Vout) / R1 = Vout / R2 + Vout / load. Random values, seed 20261224.
#[test]
fn python_fraction_reference() {
    for (vin, r1, r2, vout, load, expected) in [
        ("13.45 V", "65.33Ω", "6.03kΩ", "", "", 13.3058),
        ("-30.148 V", "", "23.07k", "-21.405 V", "", 9423.08),
        ("13.408 V", "23.15Ω", "", "4.022 V", "", 9.92002),
        ("", "706.8Ω", "87.34k", "5.037 V", "", 5.07776),
        ("34.503 V", "37.96kΩ", "69.83k", "", "1.12k", 0.973658),
        ("-1.065 V", "", "52.27kΩ", "-0.447 V", "529.5kΩ", 65773.1),
        ("-12.238 V", "90.36Ω", "", "-9.178 V", "198.3kΩ", 271.392),
        ("", "883.6M", "12.77k", "0.77 V", "12.37kΩ", 108281.0),
        ("14.183 V", "79.58kΩ", "89.77M", "", "", 14.1704),
        ("7.818 V", "", "243.7kΩ", "5.082 V", "", 131201.0),
        ("32.395 V", "34.61Ω", "", "2.268 V", "", 2.60549),
        ("", "492.8M", "594.2Ω", "3.933 V", "", 3.26184e+06),
        ("-24.905 V", "35.68kΩ", "65.69k", "", "85.05k", -12.6893),
        ("-25.508 V", "", "30.76M", "-5.102 V", "972.3kΩ", 3.76966e+06),
        ("23.087 V", "42.01Ω", "", "21.702 V", "27.64kΩ", 674.328),
        ("", "61.81Ω", "516.4k", "-6.535 V", "915.8Ω", -6.97685),
        ("31.491 V", "24.94k", "248.2Ω", "", "", 0.310307),
        ("37.357 V", "", "809.2kΩ", "29.138 V", "", 228252.0),
        ("3.778 V", "868.4k", "", "1.851 V", "", 834151.0),
        ("", "87.4k", "701.7Ω", "1.044 V", "", 131.079),
        ("8.734 V", "61.47M", "261.9k", "", "36.73Ω", 5.21807e-06),
        ("33.705 V", "", "30.9M", "22.582 V", "49.82k", 24499.9),
        ("-39.726 V", "50.2Ω", "", "-10.726 V", "328.9M", 18.5671),
        ("", "780.3k", "64.9Ω", "35.526 V", "593.0k", 427215.0),
        ("36.423 V", "66.86k", "858.4M", "", "", 36.4202),
        ("-23.063 V", "", "65.43k", "-9.917 V", "", 86734.2),
        ("-16.158 V", "30.6kΩ", "", "-13.896 V", "", 187983.0),
        ("", "157.9M", "1.98Ω", "4.286 V", "", 3.41798e+08),
    ] {
        let found = answer(&ok(vin, r1, r2, vout, load));
        assert!((found - expected).abs() <= 1.01e-5 * f64::abs(expected), "{vin} | {r1} | {r2} | {vout} | {load}: {found}, not {expected}");
    }
}

/// Wikipedia, "E series of preferred numbers", list of E96 values.
#[test]
fn e96_values() {
    let listed = [
        100, 102, 105, 107, 110, 113, 115, 118, 121, 124, 127, 130, 133, 137, 140, 143, 147, 150, 154, 158, 162, 165, 169, 174, //
        178, 182, 187, 191, 196, 200, 205, 210, 215, 221, 226, 232, 237, 243, 249, 255, 261, 267, 274, 280, 287, 294, 301, 309, //
        316, 324, 332, 340, 348, 357, 365, 374, 383, 392, 402, 412, 422, 432, 442, 453, 464, 475, 487, 499, 511, 523, 536, 549, //
        562, 576, 590, 604, 619, 634, 649, 665, 681, 698, 715, 732, 750, 768, 787, 806, 825, 845, 866, 887, 909, 931, 953, 976,
    ];
    assert_eq!(series::all()[1].2, listed);
}

#[test]
fn standard_values() {
    let names = |s: &Solution| s.standard.iter().map(|s| format!("{} {} {} {}", s.series, s.ohms, s.vout, s.error_percent)).collect::<Vec<_>>();
    // 12 V to 3.3 V over 10k: 3793.10 Ω. By hand: 12 × 3.9 / 13.9 = 3.36691, 12 × 3.83 / 13.83 = 3.32321,
    // 12 × 3.74 / 13.74 = 3.26638.
    let s = ok("12", "10k", "", "3.3", "");
    assert_eq!((s.r2, names(&s)), (3793.1, vec!["E24 3900 3.36691 2.03".into(), "E96 3830 3.32321 0.7".into()]));
    // In both series, one of them, and at the ends of the range.
    assert_eq!(names(&ok("10", "10k", "", "5", "")), ["E24 10000 5 0", "E96 10000 5 0"]);
    assert!(ok("10", "10k", "", "5", "").report().contains("E24 (±5%): 10 kΩ gives Vout = 5 V (exactly the calculated value)"));
    assert_eq!(names(&ok("2", "", "1", "1", "")), ["E24 1 1 0", "E96 1 1 0"]);
    assert_eq!(names(&ok("2", "", "10M", "1", "")), ["E24 10000000 1 0", "E96 10000000 1 0"]);
    // Just below a decade.
    assert_eq!(ok("2", "", "9.99k", "1", "").standard[0].ohms, 10_000.0);
    for (r2, shown) in [("0.9", "900"), ("11M", "11 MΩ")] {
        let s = ok("2", "", r2, "1", "");
        assert!(s.standard.is_empty() && s.notes.iter().any(|n| n.contains(shown) || n.contains("0.9 Ω")), "{:?}", s.notes);
    }
    assert!(ok("5", "1k", "1k", "", "").standard.is_empty());
    // With a load, the voltage is the loaded one: 5 × 2k∥2k / (1k + 1k).
    let s = ok("5", "1k", "", "2.5", "2k");
    assert_eq!((s.r2, s.standard[0].vout, s.vout_without_load), (2000.0, 2.5, Some(3.33333)));
}

#[test]
fn notations() {
    for (text, value) in [
        ("4700", 4700.0), ("4.7k", 4700.0), ("4k7", 4700.0), ("4K7", 4700.0), ("4k7Ω", 4700.0), ("4.7 kΩ", 4700.0), ("4.7 k\u{2126}", 4700.0), ("4.7 kohm", 4700.0), ("4.7 kiloohms", 4700.0),
        ("0R47", 0.47), ("330R", 330.0), ("330 r", 330.0), ("330 ohms", 330.0), ("1M", 1e6), ("1M5", 1.5e6), ("1 MOhm", 1e6), ("1meg", 1e6), ("1 megohm", 1e6), ("1G", 1e9), ("10 milliohm", 0.01),
        (".5k", 500.0), ("5.k", 5000.0), ("+5k", 5000.0), ("1.5e4", 1.5e4), ("1e+5", 1e5), ("4.7E3", 4700.0), ("1E+3", 1000.0), ("4.7x10^3", 4700.0), ("4.7 × 10³ Ω", 4700.0), ("10^4", 1e4), ("10⁴ Ω", 1e4),
        ("1,234.5", 1234.5), ("1,234,560", 1_234_560.0), ("  47k  ", 47000.0),
    ] {
        assert_eq!(ok("2 V", text, "1k", "", "").r1, value, "{text}");
    }
    for (text, value) in [
        ("5", 5.0), ("5V", 5.0), ("5 volts", 5.0), ("5 VDC", 5.0), ("3V3", 3.3), ("5v0", 5.0), ("500 mV", 0.5), ("500 uV", 5e-4), ("500 μV", 5e-4), ("1.2 kV", 1200.0), ("1.2 KV", 1200.0),
        ("-12 V", -12.0), ("\u{2212}12 V", -12.0), ("1e-3", 1e-3), ("5E1", 50.0),
    ] {
        assert_eq!(ok(text, "1k", "1k", "", "").vin, value, "{text}");
    }
    for none in ["", " ", "none", "Open", "no load", "∞"] {
        assert_eq!(ok("5", "1k", "1k", "?", none).load, None);
    }
}

fn error(field: &str, text: &str) -> String {
    let mut i = Input { vin: "10 V", r1: "1k", r2: "1k", vout: "", load: "" };
    match field {
        "vin" => i.vin = text,
        "r1" => i.r1 = text,
        "r2" => i.r2 = text,
        "load" => i.load = text,
        _ => (i.r2, i.vout) = ("", text),
    }
    let e = calculate(&i).err().unwrap_or_else(|| panic!("{field} {text} was accepted"));
    assert!(e.contains(field), "{field} {text}: {e}");
    e
}

/// Each of these could mean two things. The message says how to write either.
#[test]
fn ambiguous_input_is_rejected() {
    for (field, text, hint) in [
        // Thousands or decimals.
        ("vin", "1,500", "could be 1500 or 1.500"),
        ("r1", "4,700", "could be 4700 or 4.700"),
        ("r1", "4,700k", "could be 4700 or 4.700"),
        ("r1", "1.500.000", "is not a number"),
        // Milliohms or megohms.
        ("r1", "10m", "write 10M, for milliohms write 10 milliohm"),
        ("r2", "10 mΩ", "write 10M"),
        ("r2", "4m7", "write 4.7M"),
        // Power of ten or decimal point.
        ("r1", "4E7", "4 × 10^7 Ω or, in an older notation, 4.7 Ω"),
        // Megavolts or millivolts, and a missing V.
        ("vin", "500 MV", "write 500 mV"),
        ("vin", "500m", "write 500 mV"),
        ("vin", "5k", "for kilovolts write 5 kV"),
        // RMS, peak or peak-to-peak.
        ("vin", "12 VAC", "RMS, peak"),
        ("vin", "10 Vpp", "write 10 V"),
        // One number or two.
        ("r1", "1 500", "without spaces"),
        ("r1", "4.7k-10k", "not one value"),
        ("r1", "10k || 10k", "Combine"),
        ("vin", "5V-12V", "not one value"),
        ("r1", "1/4", "not one value"),
        // A part of vin or a voltage; a value or its tolerance.
        ("vout", "50%", "Enter the voltage"),
        ("r1", "10k 5%", "Tolerances"),
        // A load given by its current or power.
        ("load", "10 mA", "330 Ω"),
        ("load", "0.5 W", "50 Ω"),
        ("load", "0", "leave it empty if there is no load"),
        ("load", "solve", "cannot be calculated"),
    ] {
        let e = error(field, text);
        assert!(e.contains(hint), "{field} {text}: {e}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    let note = |s: Solution, text: &str| assert!(s.notes.iter().any(|n| n.contains(text)), "{:?}", s.notes);
    note(ok("5", "10", "10k", "", ""), "r1: 10 has no unit and was read as 10 Ω. For kilohms write 10k.");
    note(ok("12,5 V", "1k", "1k", "", ""), "vin: 12,5 was read as 12.5.");
    note(ok("5", "4,7k", "1k", "", ""), "r1: 4,7 was read as 4.7.");
    assert!(ok("5", "1000", "10R", "", "").notes.is_empty());
    // Which resistor is which, and that vout is with the load.
    let s = ok("5", "1k", "1k", "", "1k");
    for text in ["R1 (top, from input to output): 1 kΩ", "R2 (bottom, from output to ground): 1 kΩ", "across R2, with the load): 1.66667 V", "without the load: 2.5 V"] {
        assert!(s.report().contains(text), "{}", s.report());
    }
    note(s, "lowers the output by 33%, from 2.5 V to 1.66667 V");
}

#[test]
fn wrong_input() {
    let long = "9".repeat(101);
    for (field, text, hint) in [
        ("r1", "-5k", "always above 0"),
        ("r1", "0", "same as vin"),
        ("r2", "0 Ω", "directly to ground"),
        ("vin", "0", "nothing to divide"),
        ("vout", "0 V", "short circuit"),
        ("vout", "12 V", "Resistors can only lower"),
        ("vout", "9.9999999999", "no divider is needed"),
        ("vout", "10 V", "no divider is needed"),
        ("vout", "10000 mV", "no divider is needed"),
        ("vout", "-5 V", "opposite signs"),
        ("vin", "10k ohm", "is a resistance"),
        ("r1", "5 V", "is a voltage"),
        ("vin", "é5", "not a value"),
        ("r1", "5é", "\"é\" is not a unit"),
        ("r1", "٤٧", "not a value"),
        ("r1", "4.7k5", "Use one of them"),
        ("r1", ".", "not a value"),
        ("r1", "-", "not a value"),
        ("vin", "nan", "not a value"),
        ("vin", "inf", "not a value"),
        ("r1", "1e999", "out of range"),
        ("r1", "1e-999", "out of range"),
        ("vin", "1e-999", "out of range"),
        ("vin", "1e99999999999999999999", "out of range"),
        ("r1", "1001G", "out of range"),
        ("r1", "0.0009", "out of range"),
        ("vin", "1000.1 kV", "out of range"),
        ("vin", "-1000.1 kV", "out of range"),
        ("r1", &long, "at most 100 characters"),
        ("load", &long, "at most 100 characters"),
    ] {
        let e = error(field, text);
        assert!(e.contains(hint), "{field} {text}: {e}");
    }
    for (values, hint) in [
        (["", "", "", "", ""], "vin, r1, r2, vout are empty"),
        (["5", "1k", "", "", ""], "r2, vout are empty"),
        (["5", "1k", "1k", "2.5", ""], "nothing to calculate"),
        // 10k × (5 - 3.3) / 3.3 = 5151.52
        (["5", "", "", "3.3", ""], "r2 = 10k needs r1 = 5.15152 kΩ. R1 is always 0.515152 × R2."),
        (["5", "", "", "2.5", "10k"], "r2 = 10k needs r1 = 5 kΩ. R1 is always 1 × (R2 ∥ load)."),
        // The load alone gives exactly 5 V, or less.
        (["10", "1k", "", "5", "1k"], "No r2 can give 5 V with this load. R1 and the load alone already give 5 V"),
        (["10", "1k", "", "5", "500"], "already give 3.33333 V, and r2 can only lower that. Use an r1 below 500 Ω"),
    ] {
        let [vin, r1, r2, vout, load] = values;
        let e = calc(vin, r1, r2, vout, load).unwrap_err();
        assert!(e.contains(hint), "{values:?}: {e}");
    }
}

#[test]
fn power_and_negative_voltages() {
    // 10 V over 2 × 100 Ω: 50 mA, 0.25 W each. At 10.1 V it is 0.255 W.
    assert!(ok("10", "100R", "100R", "", "").notes.is_empty());
    let s = ok("10.1", "100R", "100R", "", "");
    assert_eq!((s.notes.len(), s.r1_power), (2, 0.255025));
    let s = ok("-12", "10k", "10k", "", "");
    assert_eq!((s.vout, s.current, s.r1_power, s.total_power), (-6.0, 6e-4, 3.6e-3, 7.2e-3));
    let s = ok("-12", "10k", "", "-3.3", "");
    assert_eq!((s.r2, s.standard[0].error_percent), (3793.1, 2.03));
}

#[test]
fn limits_and_noise() {
    // The largest and the smallest values stay finite.
    for vin in ["1e6", "1e-6", "-1e6"] {
        for r1 in ["1e-3", "1e12"] {
            for r2 in ["1e-3", "1e12"] {
                for load in ["", "1e-3", "1e12"] {
                    let s = ok(vin, r1, r2, "", load);
                    assert!([s.vout, s.current, s.total_power, s.output_resistance].iter().all(|v| v.is_finite() && *v != 0.0));
                    assert!(!s.report().contains("NaN") && !s.report().contains("inf"));
                }
            }
        }
    }
    // 0.1 + 0.2 and friends.
    let s = ok("0.3", "", "10k", "0.1", "");
    assert_eq!(s.result, "20 kΩ");
    assert_eq!(ok("3.3", "1k", "2k", "", "").result, "2.2 V");
    assert_eq!(ok("1 V", "999k", "1k", "", "").result, "1 mV");
    assert_eq!(ok("5", "10k", "", "4.99999", "").r2, 4.99999e9);
}

#[test]
fn whole_report() {
    assert_eq!(
        ok("5 V", "10k", "20k", "solve", "").report(),
        "Output voltage (Vout, across R2): 3.33333 V\n\n\
         Input voltage (Vin): 5 V\n\
         R1 (top, from input to output): 10 kΩ\n\
         R2 (bottom, from output to ground): 20 kΩ\n\n\
         Current: 166.667 µA\n\
         Power: R1 277.778 µW, R2 555.556 µW, total 833.333 µW\n\
         Output resistance (R1 ∥ R2): 6.66667 kΩ\n\n\
         Calculation: Vout = Vin × R2 ÷ (R1 + R2) = 5 V × 20 kΩ ÷ (10 kΩ + 20 kΩ) = 3.33333 V"
    );
}
