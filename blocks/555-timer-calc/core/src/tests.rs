//! Expected values come from outside this crate; each test names its source.
use crate::*;

fn input<'a>(mode: &'a str, r1: &'a str, r2: &'a str, c: &'a str) -> Input<'a> {
    Input { mode, r1, r2, c, ..Input::default() }
}
fn design<'a>(mode: &'a str, frequency: &'a str, duty: &'a str, c: &'a str) -> Input<'a> {
    Input { mode, frequency, duty, c, ..Input::default() }
}
fn pulse<'a>(pulse_width: &'a str, c: &'a str) -> Input<'a> {
    Input { mode: "monostable", pulse_width, c, ..Input::default() }
}
fn solve(i: Input) -> Solution {
    calculate(&i).unwrap_or_else(|e| panic!("{e}"))
}
fn fails(i: Input) -> String {
    calculate(&i).err().expect("should be refused")
}
fn near(got: f64, expected: f64, relative: f64) {
    assert!((got - expected).abs() <= expected.abs() * relative, "{got} is not {expected}");
}

/// Wikipedia, "555 timer IC", "Astable mode examples with common values": every row has
/// 8.2 kΩ and 68 kΩ, a deviation of +0.048% and a duty cycle of 52.8%.
#[test]
fn wikipedia_astable_table() {
    for (c, hertz) in [("100 μF", 0.1), ("10 μF", 1.0), ("1 μF", 10.0), ("100 nF", 100.0), ("10 nF", 1e3), ("1 nF", 1e4), ("100 pF", 1e5)] {
        let t = solve(input("astable", "8.2 kΩ", "68 kΩ", c)).timing;
        assert_eq!(format!("{:+.3}", (t.frequency() / hertz - 1.0) * 100.0), "+0.048", "{c}");
        assert_eq!(format!("{:.1}", t.duty()), "52.8");
    }
}

/// Wikipedia, same article, "Monostable mode examples with common values": 91 kΩ, −0.026%.
#[test]
fn wikipedia_monostable_table() {
    for (c, seconds) in [("1 nF", 1e-4), ("10 nF", 1e-3), ("100 nF", 0.01), ("1 μF", 0.1), ("10 μF", 1.0), ("100 μF", 10.0)] {
        let t = solve(input("monostable", "91 kΩ", "", c)).timing;
        assert_eq!(format!("{:.3}", (t.high / seconds - 1.0) * 100.0), "-0.026", "{c}");
    }
}

/// Wikipedia, same article, "Shorter duty cycle": 1.00 R1 C at 5 V with 0.7 V across the
/// diode, 45% longer than 0.693; 0.725 R1 C at 15 V with 0.3 V.
#[test]
fn wikipedia_diode_factor() {
    assert_eq!(format!("{:.2}", diode_factor(5.0, 0.7)), "1.00");
    assert_eq!(format!("{:.0}", (diode_factor(5.0, 0.7) / std::f64::consts::LN_2 - 1.0) * 100.0), "45");
    assert_eq!(format!("{:.3}", diode_factor(15.0, 0.3)), "0.725");
}

/// https://circuitdigest.com/calculators/555-timer-astable-circuit-calculator: 1 kΩ, 100 kΩ
/// and 10 µF give 0.699 s, 0.693 s, 1.393 s, 0.716 Hz and 50.249%, with rounded constants.
#[test]
fn circuitdigest_example() {
    let s = solve(input("astable", "1k", "100k", "10uF"));
    near(s.timing.high, 0.699, 0.002);
    near(s.timing.low, 0.693, 0.001);
    near(s.timing.period(), 1.393, 0.001);
    near(s.datasheet_value(), 0.716, 0.001);
    assert_eq!(format!("{:.3}", s.timing.duty()), "50.249");
}

/// Formulas printed in the TI NE555 datasheet, SLFS022K, section 6.3 (0.693, 1.44, 1.1),
/// with its own parts: figure 6-6 (5 kΩ, 3 kΩ, 0.15 µF) and figure 6-3 (9.1 kΩ, 0.01 µF).
/// By hand: 0.693 × 8000 × 0.15e-6 = 831.6 µs; 0.693 × 3000 × 0.15e-6 = 311.85 µs;
/// 1.44 ÷ (11000 × 0.15e-6) = 872.727 Hz; 1.1 × 9100 × 1e-8 = 100.1 µs; duty 8 ÷ 11.
#[test]
fn datasheet_formulas() {
    let s = solve(input("astable", "5k", "3k", "0.15 µF"));
    near(s.timing.high, 831.6e-6, 0.0003);
    near(s.timing.low, 311.85e-6, 0.0003);
    near(s.datasheet_value(), 872.727, 1e-6);
    near(s.timing.duty(), 72.727_272_7, 1e-8);
    let m = solve(input("monostable", "9.1k", "", "0.01 µF"));
    near(m.datasheet_value(), 100.1e-6, 1e-9);
    near(m.timing.high, 100.1e-6, 0.0013);
}

/// Python with 50-digit decimals, not derived from this code: mode, R1, R2, C, time high,
/// time low, frequency, duty cycle.
#[test]
fn reference_forward() {
    #[rustfmt::skip]
    let cases = [
        ("astable", 18000.0, 1600.0, 4.700000e-09, 6.385271827e-05, 5.212466798e-06, 1.447907508e+04, 9.245283019e+01),
        ("astable_diode", 15000.0, 3600.0, 4.700000e-07, 4.886687623e-03, 1.172805030e-03, 1.650303181e+02, 8.064516129e+01),
        ("monostable", 62000.0, 0.0, 5.600000e-09, 3.814381866e-04, 0.0, 0.0, 0.0),
        ("astable", 43000.0, 1100.0, 6.800000e-09, 2.078609765e-04, 5.184740911e-06, 4.693828217e+03, 9.756637168e+01),
        ("astable_diode", 12000.0, 620000.0, 8.200000e-06, 6.820568257e-02, 3.523960266e+00, 2.783835753e-01, 1.898734177e+00),
        ("monostable", 62000.0, 0.0, 8.200000e-09, 5.585344876e-04, 0.0, 0.0, 0.0),
        ("astable", 510000.0, 6800.0, 4.700000e-08, 1.683626776e-02, 2.215298389e-04, 5.862421537e+01, 9.870129870e+01),
        ("astable_diode", 22000.0, 2700.0, 8.200000e-08, 1.250437514e-03, 1.534627858e-04, 7.123012940e+02, 8.906882591e+01),
        ("monostable", 82000.0, 0.0, 1.200000e-05, 1.081034492e+00, 0.0, 0.0, 0.0),
        ("astable", 18000.0, 750000.0, 8.200000e-07, 4.365163684e-01, 4.262855160e-01, 1.159014622e+00, 5.059288538e+01),
        ("astable_diode", 22000.0, 2000.0, 2.200000e-07, 3.354832354e-03, 3.049847594e-04, 2.732376971e+02, 9.166666667e+01),
        ("monostable", 430000.0, 0.0, 1.200000e-07, 5.668839410e-02, 0.0, 0.0, 0.0),
        ("astable", 750000.0, 47000.0, 3.300000e-06, 1.823046400e+00, 1.075071277e-01, 5.179861557e-01, 9.443127962e+01),
        ("astable_diode", 100000.0, 91000.0, 8.200000e-06, 5.683806881e-01, 5.172264261e-01, 9.211435582e-01, 5.235602094e+01),
        ("monostable", 110000.0, 0.0, 5.600000e-08, 6.767451698e-03, 0.0, 0.0, 0.0),
    ];
    for (mode, r1, r2, c, high, low, frequency, duty) in cases {
        let (r1, r2, c) = (r1.to_string(), if r2 > 0.0 { r2.to_string() } else { String::new() }, format!("{c:e} F"));
        let t = solve(input(mode, &r1, &r2, &c)).timing;
        near(t.high, high, 1e-9);
        near(t.low, low, 1e-9);
        if mode != "monostable" {
            near(t.frequency(), frequency, 1e-9);
            near(t.duty(), duty, 1e-9);
        }
    }
}

/// The same Python script, with its own search for the nearest standard value: mode, series,
/// frequency or pulse width, duty cycle, C, R1, R2, standard R1 and R2, and what they give.
#[test]
fn reference_resistors() {
    #[rustfmt::skip]
    let cases = [
        ("astable", "E24", 1812.0, 95.00, 2.200000e-07, 3.257138112e+03, 1.809521173e+02, 3300.0, 180.0, 1.791722604e+03, 9.508196721e+01),
        ("astable_diode", "E12", 135.0, 54.00, 2.700000e-06, 2.137325987e+03, 1.820685100e+03, 2200.0, 1800.0, 1.335828742e+02, 5.500000000e+01),
        ("monostable", "E24", 0.359, 0.0, 3.300000e-08, 9.902299465e+06, 0.0, 10000000.0, 0.0, 3.625420553e-01, 0.0),
        ("astable", "E12", 239.0, 93.00, 2.200000e-08, 2.359676179e+05, 1.920666658e+04, 220000.0, 18000.0, 2.561603411e+02, 9.296875000e+01),
        ("astable_diode", "E24", 512.0, 47.00, 3.300000e-06, 4.013178677e+02, 4.525499359e+02, 390.0, 470.0, 5.083492040e+02, 4.534883721e+01),
        ("monostable", "E12", 0.8173, 0.0, 1.200000e-06, 6.199487666e+05, 0.0, 560000.0, 0.0, 7.382674580e-01, 0.0),
        ("astable", "E24", 1466.0, 61.00, 1.500000e-07, 1.443351110e+03, 2.558667876e+03, 1500.0, 2700.0, 1.393908252e+03, 6.086956522e+01),
        ("astable_diode", "E12", 1809.0, 5.00, 3.900000e-06, 1.022448329e+01, 1.942651825e+02, 10.0, 180.0, 1.946956870e+03, 5.263157895e+00),
        ("monostable", "E24", 0.2143, 0.0, 1.000000e-08, 1.950642663e+07, 0.0, 20000000.0, 0.0, 2.197224577e-01, 0.0),
        ("astable", "E12", 1970.0, 61.00, 2.700000e-08, 5.967153769e+03, 1.057813623e+04, 5600.0, 10000.0, 2.087232409e+03, 6.093750000e+01),
        ("astable_diode", "E24", 1680.0, 5.00, 8.200000e-07, 5.236262489e+01, 9.948898729e+02, 51.0, 1000.0, 1.674009701e+03, 4.852521408e+00),
        ("monostable", "E12", 0.4335, 0.0, 1.500000e-08, 2.630591365e+07, 0.0, 27000000.0, 0.0, 4.449379769e-01, 0.0),
        ("astable", "E24", 989.0, 59.00, 6.800000e-08, 3.861373749e+03, 8.795351317e+03, 3900.0, 9100.0, 9.600046852e+02, 5.882352941e+01),
        ("astable_diode", "E12", 879.0, 68.00, 3.300000e-08, 3.382054772e+04, 1.591555187e+04, 33000.0, 15000.0, 9.107923238e+02, 6.875000000e+01),
        ("monostable", "E24", 0.3084, 0.0, 6.800000e-06, 4.128202610e+04, 0.0, 43000.0, 0.0, 3.212342332e-01, 0.0),
        ("astable", "E12", 779.0, 55.00, 8.200000e-08, 2.258516298e+03, 1.016332334e+04, 2200.0, 10000.0, 7.925154037e+02, 5.495495495e+01),
        ("astable_diode", "E24", 189.0, 16.00, 5.600000e-06, 2.180944884e+02, 1.144996064e+03, 220.0, 1100.0, 1.951697837e+02, 1.666666667e+01),
        ("monostable", "E12", 0.4606, 0.0, 3.900000e-06, 1.075015866e+05, 0.0, 100000.0, 0.0, 4.284587926e-01, 0.0),
    ];
    for (mode, e_series, target, duty, c, r1, r2, std1, std2, gives, gives_duty) in cases {
        let (target, duty, c) = (target.to_string(), format!("{duty}%"), format!("{c:e} F"));
        let i = if mode == "monostable" { pulse(&target, &c) } else { design(mode, &target, &duty, &c) };
        let s = solve(Input { e_series, ..i });
        near(s.parts.r1, r1, 1e-9);
        near(s.parts.r2, r2, 1e-9);
        let standard = s.standard.unwrap();
        assert_eq!((standard.parts.r1, standard.parts.r2), (std1, std2), "{mode} {target} {duty} {c}");
        if mode == "monostable" {
            near(standard.timing.high, gives, 1e-9);
        } else {
            near(standard.timing.frequency(), gives, 1e-9);
            near(standard.timing.duty(), gives_duty, 1e-9);
        }
    }
}

/// E12 and E24 as listed in IEC 60063 (Wikipedia, "E series of preferred numbers").
#[test]
fn standard_values() {
    let e12 = [1.0, 1.2, 1.5, 1.8, 2.2, 2.7, 3.3, 3.9, 4.7, 5.6, 6.8, 8.2];
    let e24 = [1.0, 1.1, 1.2, 1.3, 1.5, 1.6, 1.8, 2.0, 2.2, 2.4, 2.7, 3.0, 3.3, 3.6, 3.9, 4.3, 4.7, 5.1, 5.6, 6.2, 6.8, 7.5, 8.2, 9.1];
    for (list, step) in [(&e12[..], 2), (&e24[..], 1)] {
        for decade in [1.0, 10.0, 1e3, 1e6, 1e7] {
            for v in list {
                near(series::nearest(step, v * decade * 1.001), v * decade, 1e-12);
            }
        }
    }
    // Equally near: the higher one.
    assert_eq!(series::nearest(1, 1050.0), 1100.0);
    assert_eq!(series::nearest(2, 1e8), 1e8);
    assert_eq!(series::nearest(1, 9.7), 10.0);
}

#[test]
fn spread_by_hand() {
    // f ∝ 1 ÷ (R C): ÷ 1.05 ÷ 1.1 and ÷ 0.95 ÷ 0.9. Duty: R1 0.95, R2 1.05 and the reverse:
    // (7.79 + 71.4) ÷ (7.79 + 142.8) and (8.61 + 64.6) ÷ (8.61 + 129.2).
    let s = solve(Input { r_tolerance: "5%", c_tolerance: "±10", ..input("astable", "8.2k", "68k", "10n") });
    let spread = s.spread.unwrap();
    near(spread.frequency.0, s.timing.frequency() / 1.155, 1e-12);
    near(spread.frequency.1, s.timing.frequency() / 0.855, 1e-12);
    near(spread.duty.0, 100.0 * 79.19 / 150.59, 1e-9);
    near(spread.duty.1, 100.0 * 73.21 / 137.81, 1e-9);
    let m = solve(Input { c_tolerance: "20%", ..input("monostable", "91k", "", "10n") });
    // 1 is 1%, the usual tolerance of metal film resistors, and not 100%.
    assert_eq!(solve(Input { r_tolerance: "1", ..input("monostable", "91k", "", "10n") }).spread.unwrap().r_tolerance, 1.0);
    near(m.spread.unwrap().pulse_width.0, m.timing.high * 0.8, 1e-12);
    near(m.spread.unwrap().pulse_width.1, m.timing.high * 1.2, 1e-12);
    assert!(m.report().contains("resistors ±0% and capacitor ±20%"));
}

#[test]
fn notations_for_one_value() {
    for r in ["4.7k", "4k7", "4K7", "4.7 kΩ", "4.7 k\u{2126}", "4700", "4,700.0", "4.7 kohm", "4.7 Kilohms", "4700R", "4700 ohms", "0.0047M", "4.7e3", "4.7 x 10^3 Ω", "4,7k", "\u{a0}4.7k ", "4k7Ω", "0.0047 meg"] {
        assert_eq!(solve(input("monostable", r, "", "100n")).parts.r1, 4700.0, "{r}");
    }
    for r in ["1M", "1 MΩ", "1Mohm", "1 megohm", "1 MEG", "1M0", "1,000,000"] {
        assert_eq!(solve(input("monostable", r, "", "100n")).parts.r1, 1e6, "{r}");
    }
    for c in ["100n", "100nF", "0.1uF", "0.1 µF", "0.1 μF", "0.1UF", "100 NF", "100000p", "100000 pF", "0,1 uF", "1e-7", "1E-7 F", "1 x 10^-7 F", "0.1 ufd", "0.1 microfarad", "0u1", "100 n"] {
        near(solve(input("monostable", "10k", "", c)).parts.c, 1e-7, 1e-12);
    }
    // No noise such as 1.0000000000000001e-7.
    assert_eq!(solve(input("monostable", "10k", "", "0,100uF")).parts.c, 1e-7);
    for (c, farads) in [("2n2", 2.2e-9), ("4µ7", 4.7e-6), ("4u7F", 4.7e-6), ("n47", 4.7e-10), ("6p8", 6.8e-12)] {
        near(solve(input("monostable", "10k", "", c)).parts.c, farads, 1e-12);
    }
    for f in ["1000", "1 kHz", "1k", "1KHZ", "1000 hertz", "1e3 Hz", "0.001 MHz", "1 ms", "1000 us"] {
        near(solve(design("", f, "60%", "10n")).wanted.unwrap().frequency, 1000.0, 1e-12);
    }
    for t in ["90 s", "90", "90 sec", "1.5 min", "90000 ms", "0.025 h"] {
        near(solve(pulse(t, "100uF")).wanted.unwrap().pulse_width, 90.0, 1e-12);
    }
    for d in ["60%", "60", "60 %", "60 percent", "60.0"] {
        assert_eq!(solve(design("", "1 kHz", d, "10n")).wanted.unwrap().duty, 60.0, "{d}");
    }
}

/// Inputs with two meanings that are read, with a note that says how.
#[test]
fn a_chosen_reading_is_named() {
    let noted = |i: Input, text: &str| {
        let s = solve(i);
        assert!(s.notes.iter().any(|n| n.contains(text)), "{text}: {:?}", s.notes);
        s
    };
    assert_eq!(noted(input("monostable", "1,500", "", "100n"), "read as 1500").parts.r1, 1500.0);
    assert_eq!(noted(input("monostable", "1.500k", "", "100n"), "If you mean 1500").parts.r1, 1500.0);
    assert_eq!(noted(input("monostable", "47", "", "100n"), "write 47k").parts.r1, 47.0);
    assert_eq!(noted(input("monostable", "4E7", "", "100n"), "power of ten").parts.r1, 4e7);
    near(noted(input("monostable", "10k", "", "1,500 pF"), "1,500").parts.c, 1.5e-9, 1e-12);
    near(noted(input("monostable", "10k", "", "1e-6"), "read as farads").parts.c, 1e-6, 1e-12);
    near(noted(design("", "20 ms", "60%", "1uF"), "read as the period: 50 Hz").wanted.unwrap().frequency, 50.0, 1e-12);
    near(noted(design("", "500 mHz", "60%", "10uF"), "0.5 Hz").wanted.unwrap().frequency, 0.5, 1e-12);
    near(noted(pulse("10", "100uF"), "write 10 ms").wanted.unwrap().pulse_width, 10.0, 1e-12);
}

/// Inputs with two meanings that are refused. The advice in the message works.
#[test]
fn unclear_input_is_refused() {
    let r = |r1| fails(input("monostable", r1, "", "100n"));
    let c = |c| fails(input("monostable", "10k", "", c));
    for (error, text) in [
        (r("1m"), "capital M"),
        (r("10 mΩ"), "milliohms"),
        (r("10k ±5%"), "Resistor tolerance"),
        (r("10k 5%"), "Resistor tolerance"),
        (r("10k 1/4W"), "more than one number"),
        (r("10k 22k"), "more than one number"),
        (r("10k (brown)"), "unknown unit"),
        (r("about 10k"), "does not start with a number"),
        (r("R1=10k"), "does not start with a number"),
        (r("10 22"), "one value"),
        (r("10nF"), "unknown unit"),
        (r("-10k"), "negative"),
        (r("0"), "zero"),
        (r("0.5"), "outside the limits"),
        (r("200M"), "outside the limits"),
        (r("1e999"), "could not be read as one value"),
        (c("100"), "has no unit"),
        (c("104"), "means 100 nF: write 100nF"),
        (c("475"), "means 4.7 µF: write 4.7uF"),
        (c("0.1"), "has no unit"),
        (c("10 mF"), "write 10uF"),
        (c("10MFD"), "write 10000uF"),
        (c("10uF 25V"), "more than one number"),
        (c("100nF ±10%"), "Capacitor tolerance"),
        (c("0.5 pF"), "outside the limits"),
        (c("1F"), "outside the limits"),
        (c("0 nF"), "zero"),
        (c("10k"), "unknown unit"),
        (fails(design("", "1 mhz", "60%", "10n")), "1 MHz for megahertz or 0.001 Hz"),
        (fails(design("", "1m", "60%", "10n")), "two meanings"),
        (fails(design("", "120 rpm", "60%", "10n")), "write 2 Hz"),
        (fails(design("", "1 kHz", "0.6", "10n")), "0.6% or 60%"),
        (fails(design("", "1 kHz", "0.05", "10n")), "Write 5%."),
        (fails(design("", "100 mhz", "60%", "10n")), "Write 0.1 Hz for millihertz. 100 MHz is above the limit"),
        (c("100 mF"), "write 100uF). Millifarads would be above the limit"),
        (fails(design("", "1 kHz", "60/40", "10n")), "one percentage"),
        (fails(design("", "1 kHz", "100%", "10n")), "0.1% to 99.9%"),
        (fails(design("", "2 MHz", "60%", "10p")), "1 MHz"),
        (fails(pulse("5m", "10uF")), "5 ms for milliseconds or 5 min"),
        (fails(pulse("1 min 30 s", "10uF")), "90 s"),
        (fails(pulse("1:30", "10uF")), "one time"),
        (fails(pulse("1 kHz", "10uF")), "is a frequency"),
        (fails(Input { c_tolerance: "-20/+80%", ..input("monostable", "10k", "", "1u") }), "two values"),
        (fails(Input { c_tolerance: "±0.1", ..input("monostable", "10k", "", "1u") }), "0.1% or 10%"),
        (fails(Input { c_tolerance: "60%", ..input("monostable", "10k", "", "1u") }), "0% to 50%"),
        (fails(Input { c_tolerance: "K", ..input("monostable", "10k", "", "1u") }), "such as 5%"),
        (fails(Input { e_series: "E96", ..pulse("1s", "1u") }), "E12 or E24"),
        (fails(input("bistable", "1k", "1k", "1u")), "monostable"),
    ] {
        assert!(error.contains(text), "{text}: {error}");
    }
}

#[test]
fn words_for_an_empty_field() {
    let s = solve(Input { r1: "solve", r2: "Solve ", pulse_width: "none", r_tolerance: "none", ..design("", "1 kHz", "60%", "10n") });
    assert!(s.standard.is_some() && s.spread.is_none());
    assert!(fails(input("", "1k", "?", "1u")).contains("R2 is missing"));
    assert!(solve(Input { c_tolerance: "10%", ..input("", "1k", "1k", "1u") }).report().contains("duty cycle unchanged"));
}

#[test]
fn fields_that_do_not_fit() {
    for (i, text) in [
        (Input::default(), "Enter R1 and R2"),
        (input("", "1k", "", "1u"), "R2 is missing"),
        (input("", "", "1k", "1u"), "R1 is missing"),
        (input("", "1k", "10k", ""), "C is missing"),
        (design("", "1 kHz", "", "10n"), "duty cycle is missing"),
        (design("", "", "60%", "10n"), "frequency is missing"),
        (design("", "1 kHz", "60%", ""), "C is missing"),
        (Input { r1: "1k", ..design("", "1 kHz", "60%", "10n") }, "Enter either"),
        (Input { pulse_width: "1 s", ..input("", "1k", "1k", "1u") }, "for the mode monostable"),
        (input("monostable", "1k", "1k", "1u"), "only one resistor"),
        (input("monostable", "", "", "1u"), "Enter R1"),
        (design("monostable", "1 kHz", "", "1u"), "one pulse"),
        (Input { r1: "1k", ..pulse("1 s", "1u") }, "Enter either R1"),
    ] {
        let error = fails(i);
        assert!(error.contains(text), "{text}: {error}");
    }
}

/// The standard circuit cannot reach 50%; the diode circuit can.
#[test]
fn half_duty_needs_the_diode() {
    for duty in ["50%", "49.9%", "10%"] {
        assert!(fails(design("astable", "1 kHz", duty, "10n")).contains("astable_diode"), "{duty}");
        assert!(solve(design("astable_diode", "1 kHz", duty, "10n")).notes.iter().any(|n| n.contains("approximate")));
    }
    let s = solve(design("astable_diode", "1 kHz", "50%", "10n"));
    // 1 ÷ (2 × 1000 × ln 2 × 1e-8) = 72134.75 Ω
    near(s.parts.r1, 72_134.752, 1e-8);
    near(s.parts.r2, 72_134.752, 1e-8);
    // R1 of 1 Ω and R2 of 100 MΩ: 50.0000005%, which must not be shown as 50%.
    let t = solve(input("", "1 ohm", "100M", "1u"));
    assert!(t.report().contains("Duty cycle: just above 50%"), "{}", t.report());
    assert!(solve(input("", "100M", "1 ohm", "1u")).report().contains("just below 100%"));
    assert!(solve(input("astable_diode", "10k", "10k", "1u")).report().contains("Duty cycle: 50% "));
}

#[test]
fn warnings_at_the_datasheet_limits() {
    let has = |i: Input, text: &str| solve(i).notes.iter().any(|n| n.contains(text));
    assert!(has(input("", "999", "10k", "1u"), "R1 = 999 Ω is below 1 kΩ"));
    assert!(has(input("", "500 ohm", "10k", "1u"), "10 mA at a 5 V supply and 30 mA"));
    assert!(has(input("", "10k", "999 ohm", "1u"), "R2 = 999 Ω"));
    assert!(solve(input("", "1k", "1k", "1u")).notes.is_empty());
    assert!(has(input("", "2M", "1.5M", "1u"), "too large for a 5 V supply"));
    assert!(!has(input("", "2M", "1.4M", "1u"), "too large"));
    assert!(has(input("monostable", "11M", "", "1u"), "even at 15 V"));
    assert!(has(input("monostable", "10k", "", "999p"), "below 1 nF"));
    assert!(!has(input("monostable", "10k", "", "1n"), "below 1 nF"));
    assert!(has(input("monostable", "10k", "", "220u"), "above 100 µF"));
    assert!(!has(input("monostable", "10k", "", "100u"), "above 100 µF"));
    assert!(has(input("", "1k", "1k", "1n"), "above 100 kHz"));
    assert!(has(input("monostable", "9k", "", "1n"), "shorter than 10 µs"));
    assert!(!has(input("monostable", "9.2k", "", "1n"), "shorter than 10 µs"));
    assert!(has(design("", "1 kHz", "51%", "1u"), "smaller capacitor"));
}

/// Every refusal for the capacitor says which way to go, and going there works.
#[test]
fn unsuitable_capacitor() {
    assert!(fails(design("", "100 kHz", "60%", "100u")).contains("smaller capacitor"));
    assert!(calculate(&design("", "100 kHz", "60%", "1n")).is_ok());
    assert!(fails(pulse("1 h", "100p")).contains("larger capacitor"));
    assert!(calculate(&pulse("1 h", "1000u")).is_ok());
}

#[test]
fn text_of_the_result() {
    assert_eq!(
        solve(input("astable", "8.2k", "68k", "10n")).report(),
        "Frequency: 1.00048 kHz\nDuty cycle: 52.8433% (time high ÷ period)\nPeriod: 999.518 µs\nTime high: 528.178 µs\nTime low: 471.34 µs\n\n\
         Circuit: astable, R1 = 8.2 kΩ, R2 = 68 kΩ, C = 10 nF (0.01 µF)\n\
         Calculation: f = 1 ÷ (ln 2 × (R1 + 2 × R2) × C) = 1 ÷ (0.693147 × (8.2 kΩ + 2 × 68 kΩ) × 10 nF) = 1.00048 kHz\n\
         Datasheet constant: 998.613 Hz with the rounded 1.44 of the datasheets (0.19% lower)"
    );
    // Rounding must not give 1000 Hz or 1000 nF.
    assert_eq!(show::hertz(999.999_9), "1 kHz");
    assert_eq!(show::farads(1e-6), "1 µF");
    assert_eq!(show::farads_twice(0.1 / 1e6), "100 nF (0.1 µF)");
    assert_eq!(show::farads_twice(10.0 / 1e6), "10 µF (10,000 nF)");
    assert_eq!(show::farads_twice(0.01), "10,000 µF (10,000,000 nF)");
    assert_eq!(show::seconds(7200.0), "7,200 s (2 h)");
    assert_eq!(show::ohms(4.7 * 1e3, show::ECHO), "4.7 kΩ");
}

#[test]
fn strange_text_does_not_panic() {
    let long = "9".repeat(5000);
    let words = ["µ", "Ω", "é4k7", "4é7", "😀", "４７", "4k7é", "k", "R", "1e", "1e+", "e5", "10^", "x10^3", "2x10^", "±", "%", "--5", "+", ".", ",", "1..2", "\u{200b}", "1\t2", "1\n2", "NaN", "inf", "1e-400", "1e400", "000", "000000000000000000001k", "1k1k", &long];
    for w in words {
        for mode in MODES {
            for i in [input(mode, w, w, w), design(mode, w, w, w), pulse(w, w), Input { r_tolerance: w, c_tolerance: w, e_series: w, ..input(w, "1k", "1k", "1u") }, input(mode, w, "1k", "1u"), input("monostable", "1k", "", w), pulse(w, "1u"), design(mode, w, "60%", "1u"), design(mode, "1k", w, "1u")] {
                if let Ok(s) = calculate(&i) {
                    assert!(!s.report().contains("NaN") && !s.report().contains("inf"), "{}", s.report());
                }
            }
        }
    }
}

#[test]
fn a_comma_that_can_be_a_slip() {
    let e = fails(input("monostable", "2000,000 ohm", "", "100n"));
    assert!(e.contains("2000.000") && e.contains("2000000"), "{e}");
    assert_eq!(solve(input("monostable", "1234,5", "", "100n")).parts.r1, 1234.5);
}
