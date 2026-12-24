use super::*;

fn calc(supply: &str, forward_voltage: &str, current: &str, leds: &str, e_series: &str) -> Result<Solution, String> {
    calculate(&Input { supply, forward_voltage, current, leds, e_series })
}

fn ok(supply: &str, forward: &str, current: &str, leds: &str, series: &str) -> Solution {
    calc(supply, forward, current, leds, series).unwrap_or_else(|e| panic!("{supply} | {forward} | {current} | {leds} | {series}: {e}"))
}

fn pair(s: &Solution) -> (f64, f64) {
    (s.nearest.as_ref().unwrap().ohms, s.next_higher.as_ref().unwrap().ohms)
}

/// https://en.wikipedia.org/wiki/LED_circuit (2026-12-24), examples 1 and 2 with 1.8 V:
/// 2040 Ω, 1440 Ω "maybe round up to a 1.5 kΩ", 3200 Ω "maybe round up to a 3.3 kΩ", 1500 Ω.
#[test]
fn wikipedia_led_circuit() {
    for (supply, current, ohms) in [("12 V", "5 mA", 2040.0), ("9 V", "5 mA", 1440.0), ("5 V", "1 mA", 3200.0), ("3.3 V", "1 mA", 1500.0)] {
        assert_eq!(ok(supply, "1.8 V", current, "", "").resistance, ohms, "{supply}");
    }
    assert_eq!(pair(&ok("9 V", "1.8 V", "5 mA", "", "E24")), (1500.0, 1500.0));
    assert_eq!(pair(&ok("5 V", "1.8 V", "1 mA", "", "E24")).1, 3300.0);
}

/// https://www.firgelliauto.com/blogs/engineering-calculators/led-calculator (2026-12-24).
#[test]
fn firgelli_examples() {
    // "R = (9 − 2) V ÷ 0.020 A = 350 Ω. The next E12 value is 390 Ω, giving about 17.95 mA and
    // 126 mW of nominal resistor dissipation. The LED takes 22.2%".
    let s = ok("9 V", "2 V", "20 mA", "1", "E12");
    let h = s.next_higher.clone().unwrap();
    assert_eq!((s.resistance, h.ohms), (350.0, 390.0));
    assert_eq!(format!("{:.2} {:.0} {:.1}", h.current * 1e3, h.resistor_power * 1e3, s.efficiency_percent), "17.95 126 22.2");
    // 12 V, 2 V, 20 mA: 500 Ω, 200 mW, LED share 16.7%, total 240 mW.
    let s = ok("12 V", "2 V", "20 mA", "1", "E12");
    assert_eq!((s.resistance, s.resistor_power, s.total_power), (500.0, 0.2, 0.24));
    assert_eq!(format!("{:.1}", s.efficiency_percent), "16.7");
    // 14.5 V and 1.98 V: at least 626 Ω, next E12 value 680 Ω, 18.41 mA and 0.231 W.
    let s = ok("14.5 V", "1.98 V", "20 mA", "1", "E12");
    let h = s.next_higher.unwrap();
    assert_eq!((s.resistance, h.ohms), (626.0, 680.0));
    assert_eq!(format!("{:.2} {:.3}", h.current * 1e3, h.resistor_power), "18.41 0.231");
}

/// Three red LEDs of 1.8 V at 20 mA on 9 V need 180 Ω, one at 10 mA on 5 V needs 320 Ω:
/// https://lastminuteengineers.com/led-series-resistor-calculator/ (2026-12-24).
#[test]
fn last_minute_engineers_examples() {
    let s = ok("9 V", "1.8 V", "20 mA", "3", "");
    assert_eq!((s.resistance, pair(&s)), (180.0, (180.0, 180.0)));
    assert_eq!(ok("5 V", "1.8 V", "10 mA", "", "").resistance, 320.0);
}

/// Table "Typical Forward Voltage" of https://www.inchcalculator.com/led-resistor-calculator
/// (2026-12-24), for 5 V and 20 mA: forward voltage, resistor, power.
#[test]
fn inch_calculator_table() {
    for (forward, ohms, power) in [("2", 150.0, 0.06), ("2.1", 145.0, 0.058), ("3.6", 70.0, 0.028), ("2.2", 140.0, 0.056), ("1.7", 165.0, 0.066)] {
        let s = ok("5", forward, "20 mA", "", "");
        assert_eq!((s.resistance, s.resistor_power), (ohms, power), "{forward}");
    }
}

/// 9 V, 3.2 V, 20 mA: 290 Ω and 0.116 W, https://forum.digikey.com/t/choosing-the-correct-resistor-for-your-led/183.
/// 5 V, 2 V, 15 mA: 200 Ω and 45 mW, https://www.build-electronic-circuits.com/current-limiting-resistor/ (both 2026-12-24).
#[test]
fn digikey_and_build_electronic_circuits() {
    let s = ok("9 V", "3.2 V", "20 mA", "", "");
    assert_eq!((s.resistance, s.resistor_voltage, s.resistor_power), (290.0, 5.8, 0.116));
    let s = ok("5 V", "2 V", "15 mA", "", "");
    assert_eq!((s.resistance, s.resistor_power), (200.0, 0.045));
}

/// From a Python 3 script with exact fractions and its own search for the standard values
/// (E12 and E24 from Wikipedia, E48 and E96 calculated). Random values, seed 20261224.
/// Resistance, nearest, next higher, the current with each, resistor power.
#[test]
fn python_fraction_reference() {
    for (supply, forward, current, leds, series, ohms, nearest, higher, i_nearest, i_higher, power) in [
        ("46.8 V", "3.14 V", "875.8 mA", 3, "E12", 42.681, 39.0, 47.0, 0.958462, 0.795319, 32.7374),
        ("46.9 V", "2.94 V", "27 mA", 2, "E12", 1519.26, 1500.0, 1800.0, 0.0273467, 0.0227889, 1.10754),
        ("7.2 V", "3.42 V", "531.1 mA", 1, "E12", 7.1173, 6.8, 8.2, 0.555882, 0.460976, 2.00756),
        ("33.7 V", "2.6 V", "250.7 mA", 8, "E24", 51.4559, 51.0, 56.0, 0.252941, 0.230357, 3.23403),
        ("36.7 V", "1.53 V", "24 mA", 1, "E96", 1465.42, 1470.0, 1470.0, 0.0239252, 0.0239252, 0.84408),
        ("47.3 V", "2.57 V", "2.7 mA", 2, "E24", 15614.8, 16000.0, 16000.0, 0.002635, 0.002635, 0.113832),
        ("6.9 V", "1.72 V", "6.4 mA", 3, "E96", 271.875, 274.0, 274.0, 0.00635036, 0.00635036, 0.011136),
        ("38.8 V", "3.32 V", "893.4 mA", 1, "E48", 39.7135, 40.2, 40.2, 0.882587, 0.882587, 31.6978),
        ("24.7 V", "2.81 V", "332.3 mA", 5, "E48", 32.0494, 31.6, 33.2, 0.337025, 0.320783, 3.53899),
        ("41.1 V", "3.56 V", "718.3 mA", 3, "E24", 42.35, 43.0, 43.0, 0.707442, 0.707442, 21.8507),
        ("43.5 V", "2.27 V", "27.4 mA", 1, "E24", 1504.74, 1500.0, 1600.0, 0.0274867, 0.0257687, 1.1297),
        ("28.2 V", "3.51 V", "542.7 mA", 3, "E96", 32.5594, 32.4, 33.2, 0.54537, 0.532229, 9.58951),
        ("48 V", "2.01 V", "56.3 mA", 8, "E96", 566.963, 562.0, 576.0, 0.0567972, 0.0554167, 1.7971),
        ("30.9 V", "2.91 V", "19 mA", 8, "E12", 401.053, 390.0, 470.0, 0.0195385, 0.0162128, 0.14478),
        ("8.8 V", "1.38 V", "928.4 mA", 2, "E96", 6.50582, 6.49, 6.65, 0.930663, 0.908271, 5.60754),
        ("44.8 V", "3.51 V", "963.4 mA", 1, "E12", 42.8586, 39.0, 47.0, 1.05872, 0.878511, 39.7788),
        ("41.1 V", "2.21 V", "7.1 mA", 1, "E96", 5477.46, 5490.0, 5490.0, 0.00708379, 0.00708379, 0.276119),
        ("20.7 V", "3.07 V", "733.5 mA", 3, "E96", 15.6646, 15.8, 15.8, 0.727215, 0.727215, 8.42792),
        ("42.3 V", "2.64 V", "19.8 mA", 2, "E48", 1869.7, 1870.0, 1870.0, 0.0197968, 0.0197968, 0.732996),
        ("27.4 V", "2.87 V", "855.5 mA", 2, "E48", 25.3185, 24.9, 26.1, 0.86988, 0.829885, 18.5301),
        ("39.7 V", "3.34 V", "24.8 mA", 5, "E48", 927.419, 909.0, 953.0, 0.0253025, 0.0241343, 0.5704),
        ("22.5 V", "1.72 V", "22 mA", 1, "E24", 944.545, 910.0, 1000.0, 0.0228352, 0.02078, 0.45716),
        ("14.3 V", "2.98 V", "16 mA", 1, "E96", 707.5, 715.0, 715.0, 0.0158322, 0.0158322, 0.18112),
        ("27.1 V", "3.2 V", "366.1 mA", 3, "E12", 47.8011, 47.0, 56.0, 0.37234, 0.3125, 6.40675),
    ] {
        let s = ok(supply, forward, current, &leds.to_string(), series);
        let (n, h) = (s.nearest.clone().unwrap(), s.next_higher.clone().unwrap());
        assert_eq!((n.ohms, h.ohms), (nearest, higher), "{supply} {forward} {current} {leds} {series}");
        for (found, expected) in [(s.resistance, ohms), (n.current, i_nearest), (h.current, i_higher), (s.resistor_power, power)] {
            assert!((found - expected).abs() <= 1.01e-5 * f64::abs(expected), "{supply} {forward} {current} {leds}: {found}, not {expected}");
        }
    }
}

/// Wikipedia, "E series of preferred numbers", lists of E96 and E48 (every other value of E96).
#[test]
fn e_series_values() {
    let listed = [
        100, 102, 105, 107, 110, 113, 115, 118, 121, 124, 127, 130, 133, 137, 140, 143, 147, 150, 154, 158, 162, 165, 169, 174, //
        178, 182, 187, 191, 196, 200, 205, 210, 215, 221, 226, 232, 237, 243, 249, 255, 261, 267, 274, 280, 287, 294, 301, 309, //
        316, 324, 332, 340, 348, 357, 365, 374, 383, 392, 402, 412, 422, 432, 442, 453, 464, 475, 487, 499, 511, 523, 536, 549, //
        562, 576, 590, 604, 619, 634, 649, 665, 681, 698, 715, 732, 750, 768, 787, 806, 825, 845, 866, 887, 909, 931, 953, 976,
    ];
    assert_eq!(series::find("E96").unwrap().2, listed);
    assert_eq!(series::find("e48").unwrap().2, listed.iter().step_by(2).copied().collect::<Vec<u16>>());
    assert_eq!(series::find("").unwrap().0, "E24");
    assert!(series::find("E13").is_err());
}

#[test]
fn standard_values() {
    // 10 mA through drop V is 100 × drop Ω: 345 Ω is equally far from 330 and 360.
    let s = ok("5.45", "2", "10 mA", "", "");
    assert_eq!((s.resistance, pair(&s)), (345.0, (360.0, 360.0)));
    // 344 Ω: the nearest lets more current through, and the report says so.
    let s = ok("5.44", "2", "10 mA", "", "");
    assert_eq!(pair(&s), (330.0, 360.0));
    // By hand: 3.44 / 330 = 10.4242 mA, 3.44 / 360 = 9.55556 mA.
    assert!(s.report().contains("Nearest E24 value (±5%): 330 Ω gives 10.4242 mA (+4.24%), more than you want\nNext higher E24 value: 360 Ω gives 9.55556 mA (-4.44%), the safer choice"), "{}", s.report());
    assert_eq!(s.result, "344 Ω (nearest E24 value: 330 Ω; next higher: 360 Ω)");
    // Over the end of a decade, and at both ends of the range.
    assert_eq!(pair(&ok("11.8", "2", "10 mA", "", "")), (1000.0, 1000.0));
    assert_eq!(pair(&ok("3", "2", "10 A", "", "")), (0.1, 0.1));
    assert_eq!(pair(&ok("3.5", "2", "10 A", "", "")), (0.15, 0.15));
    assert_eq!(pair(&ok("12", "2", "1 uA", "", "")), (1e7, 1e7));
    for (supply, current, shown) in [("2.9", "10 A", "90 mΩ"), ("13", "1 uA", "11 MΩ")] {
        let s = ok(supply, "2", current, "", "");
        assert!(s.nearest.is_none() && s.next_higher.is_none() && s.notes.iter().any(|n| n.contains(shown)), "{:?}", s.notes);
        assert_eq!(s.result, shown);
    }
    assert!(ok("17", "2", "15 mA", "", "").report().contains("1 kΩ gives 15 mA (exactly the calculated value)"));
}

#[test]
fn notations() {
    for (text, volts) in [("5", 5.0), ("5V", 5.0), ("5 volts", 5.0), ("5 VDC", 5.0), ("5 V DC", 5.0), ("3V3", 3.3), ("12v0", 12.0), ("5000 mV", 5.0), ("0.5 kV", 500.0), ("+5 V", 5.0), ("5e0", 5.0), ("0.5 x 10^1 V", 5.0), ("  5 V ", 5.0), ("1,000.0", 1000.0)] {
        assert_eq!(ok(text, "2", "20 mA", "", "").supply, volts, "{text}");
    }
    for (text, amps) in [("20 mA", 0.02), ("20mA", 0.02), ("20 ma", 0.02), ("20 milliamps", 0.02), ("0.02 A", 0.02), (".02 A", 0.02), ("2e-2 A", 0.02), ("500 uA", 5e-4), ("500 µA", 5e-4), ("500 μA", 5e-4), ("1 amp", 1.0), ("0.5 mA", 5e-4), ("10 A", 10.0), ("1 µA", 1e-6)] {
        let s = ok("5", "2", text, "", "");
        assert_eq!((s.current, s.notes.iter().any(|n| n.starts_with("current"))), (amps, false), "{text}");
    }
    for (text, leds) in [("", 1), ("1", 1), (" 3 ", 3), ("3.0", 3)] {
        assert_eq!(ok("12", "2", "20 mA", text, "").leds, leds);
    }
}

fn error(field: &str, text: &str) -> String {
    let mut i = Input { supply: "12 V", forward_voltage: "2 V", current: "20 mA", leds: "", e_series: "" };
    match field {
        "supply" => i.supply = text,
        "forward_voltage" => i.forward_voltage = text,
        "current" => i.current = text,
        "leds" => i.leds = text,
        _ => i.e_series = text,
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
        ("supply", "1,500", "could be 1500 or 1.500"),
        ("current", "1,500 mA", "could be 1500 or 1.500"),
        // Amps or milliamps.
        ("current", "0.02", "Write 0.02 A (20 mA) or 0.02 mA"),
        ("current", ".5", "could be amps or milliamps"),
        ("current", "20 MA", "write 20 mA"),
        ("current", "20m", "write 20 mA"),
        ("supply", "500 MV", "write 500 mV"),
        ("supply", "500m", "write 500 mV"),
        // Which end of a range.
        ("supply", "11-14.5 V", "the highest voltage"),
        ("forward_voltage", "1.8 – 2.2 V", "the typical value"),
        ("forward_voltage", "1.8V to 2.2V", "the typical value"),
        ("forward_voltage", "3.0~3.4", "the typical value"),
        ("current", "10-20 mA", "the one current you want"),
        ("supply", "12 V ±10%", "the highest voltage"),
        // A colour has no exact voltage.
        ("forward_voltage", "red", "2 V"),
        ("forward_voltage", "Green LED", "2.1 V for a simple indicator or 3 V"),
        ("forward_voltage", "warm white", "3 to 3.4 V"),
        // RMS or peak, and not DC.
        ("supply", "12 VAC", "DC only"),
        ("supply", "230 V AC", "mains"),
        // One number or two.
        ("supply", "1 2", "space between digits"),
        ("forward_voltage", "2.1V@20mA", "not one value"),
        // Another quantity, or swapped fields.
        ("current", "2 V", "is a voltage"),
        ("supply", "20 mA", "is a current"),
        ("current", "1 W", "is a power"),
        ("current", "2000 mAh", "charge of a battery"),
        ("leds", "2.5", "whole number"),
    ] {
        let e = error(field, text);
        assert!(e.contains(hint), "{field} {text}: {e}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    let note = |s: Solution, text: &str| {
        assert!(s.notes.iter().any(|n| n.contains(text)), "{:?}", s.notes);
        assert!(s.report().contains(text));
    };
    let s = ok("12", "2", "20", "", "");
    assert_eq!(s.current, 0.02);
    note(s, "current: 20 has no unit and was read as 20 mA. For amps write 20 A.");
    note(ok("12", "2,1", "20 mA", "", ""), "forward_voltage: 2,1 was read as 2.1.");
    // 6 V for each LED, or for the two together?
    note(ok("24", "6", "20 mA", "2", ""), "read as 6 V for each LED, 12 V for all 2. If 6 V is for all of them together, set leds to 1.");
    assert!(ok("24", "6", "20 mA", "1", "").notes.is_empty());
    assert!(ok("24", "4", "20 mA", "2", "").notes.is_empty());
}

#[test]
fn wrong_input() {
    let long = "9".repeat(101);
    for (field, text, hint) in [
        ("supply", "", "is missing"),
        ("forward_voltage", "  ", "is missing"),
        ("current", "", "is missing"),
        ("supply", "0", "is 0"),
        ("forward_voltage", "0 V", "is 0"),
        ("current", "0 mA", "is 0"),
        ("supply", "-12 V", "without the minus sign"),
        ("current", "\u{2212}20 mA", "without the minus sign"),
        ("supply", "é5", "not a value"),
        ("supply", "5é", "\"é\" is not a unit"),
        ("current", "5 😀", "is not a unit"),
        ("supply", "٤", "not a value"),
        ("supply", "3.3V3", "Use one of them"),
        ("supply", "1.500.0", "is not a number"),
        ("supply", ".", "not a value"),
        ("supply", "nan", "not a value"),
        ("supply", "inf", "not a value"),
        ("supply", "1e999", "out of range"),
        ("supply", "1e-999", "out of range"),
        ("supply", "1001 V", "out of range"),
        ("forward_voltage", "0.09", "out of range"),
        ("current", "10.1 A", "out of range"),
        ("current", "20 A", "check the unit"),
        ("current", "0.9 uA", "out of range"),
        ("leds", "0", "from 1 to 100"),
        ("leds", "101", "from 1 to 100"),
        ("leds", "-1", "from 1 to 100"),
        ("leds", "99999999999", "from 1 to 100"),
        ("leds", "two", "from 1 to 100"),
        ("supply", &long, "at most 100 characters"),
        ("forward_voltage", &long, "at most 100 characters"),
        ("current", &long, "at most 100 characters"),
        ("e_series", "E13", "E12, E24, E48 or E96"),
    ] {
        let e = error(field, text);
        assert!(e.contains(hint), "{field} {text}: {e}");
    }
}

#[test]
fn supply_too_low() {
    for (supply, forward, leds, hint) in [
        ("12", "3.2", "4", "4 LEDs in series need 4 × 3.2 V = 12.8 V, but the supply is 12 V. It must be higher, so that some voltage is left for the resistor. At most 3 of"),
        // Exactly used up, also with rounding noise: 3 × 1.1 = 3.3000000000000003.
        ("12", "3", "4", "At most 3 of"),
        ("3.3", "1.1", "3", "At most 2 of"),
        ("3", "3.2", "1", "The LED needs 3.2 V, but the supply is 3 V"),
        ("2", "2", "1", "a boost LED driver"),
        ("2", "12", "1", "not swapped"),
    ] {
        let e = calc(supply, forward, "20 mA", leds, "").unwrap_err();
        assert!(e.contains(hint), "{e}");
    }
}

#[test]
fn power_and_notes() {
    // 0.0625 W × 2 is exactly 1/8 W, 0.125 W × 2 exactly 1/4 W: 2.5 V over 100 Ω and 5 V over 200 Ω.
    assert_eq!(ok("4.5", "2", "25 mA", "", "").rating, Some(0.125));
    assert_eq!(ok("7", "2", "25 mA", "", "").rating, Some(0.25));
    // 350 Ω is 0.14 W, and the nearest E12 value, 330 Ω, 0.148 W.
    assert_eq!(ok("9", "2", "20 mA", "", "E12").rating, Some(0.5));
    let s = ok("48", "3", "350 mA", "", "");
    assert!(s.rating.is_none() && s.report().contains("more than a 10 W resistor should take") && s.notes[0].contains("constant-current"), "{}", s.report());
    // 12 − 3 × 3.6 = 1.2 V: 0.3 V less for the LEDs is 25% more current.
    let s = ok("12", "3.6", "20 mA", "3", "");
    assert!(s.notes[0].contains("Only 1.2 V is left") && s.notes[0].contains("rises by 25%"), "{:?}", s.notes);
    // 0.1 V of 0.5 V is exactly 20%.
    assert!(ok("3.7", "3.2", "20 mA", "", "").notes.is_empty());
    assert!(ok("5", "0.7", "20 mA", "", "").notes[0].contains("unusually low"));
    assert!(ok("60", "3", "5 mA", "10", "").notes.is_empty());
    assert!(ok("61", "3", "5 mA", "10", "").notes[0].contains("dangerous to touch"));
}

#[test]
fn limits_and_noise() {
    for supply in ["0.2", "1000"] {
        for forward in ["0.1", "9.9"] {
            for current in ["1 uA", "10 A"] {
                for leds in ["1", "100"] {
                    if let Ok(s) = calc(supply, forward, current, leds, "E96") {
                        assert!([s.resistance, s.total_power, s.led_power, s.resistor_power].iter().all(|v| v.is_finite() && *v > 0.0));
                        assert!(!s.report().contains("NaN") && !s.report().contains(" inf"));
                    }
                }
            }
        }
    }
    // 0.3 − 0.1 is 0.19999999999999998.
    assert_eq!(ok("0.3", "0.1", "20 mA", "", "").resistance, 10.0);
    assert_eq!(ok("5", "3.2", "20 mA", "", "").resistor_voltage, 1.8);
}

#[test]
fn whole_report() {
    assert_eq!(
        ok("9 V", "2 V", "20 mA", "", "E12").report(),
        "Resistor: 350 Ω\n\
         Nearest E12 value (±10%): 330 Ω gives 21.2121 mA (+6.06%), more than you want\n\
         Next higher E12 value: 390 Ω gives 17.9487 mA (-10.26%), the safer choice\n\n\
         Supply: 9 V\n\
         LEDs: 1 LED, 2 V\n\
         Current: 20 mA\n\
         Voltage across the resistor: 7 V\n\n\
         Power in the resistor: 140 mW (use a resistor rated 1/2 W or more)\n\
         Power in the LED: 40 mW\n\
         Total power: 180 mW, 22.2% of it in the LED\n\n\
         Calculation: R = (supply − forward voltage) ÷ current = (9 V − 2 V) ÷ 20 mA = 350 Ω"
    );
}
