//! Expected values come from the named sources, not from this code.
use super::*;

const NONE: Input = Input { wire: "", metal: "", temperature: "", system: "", length: "", current: "", voltage: "", max_drop: "" };

fn wire(wire: &str) -> Result<Output, String> {
    calculate(&Input { wire, ..NONE })
}

fn ok(text: &str) -> Output {
    wire(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

/// Within this many units of the last printed digit.
fn printed(value: f64, text: &str, units: f64, what: &str) {
    let text = text.replace(',', "");
    let decimals = text.split_once('.').map_or(0, |(_, d)| d.len());
    let expected: f64 = text.parse().unwrap();
    let step = 10f64.powi(-(decimals as i32));
    // A tenth more, because the values here have five digits themselves.
    assert!((value - expected).abs() <= step * (units + 0.1), "{what}: {value}, printed {text}");
}

fn close(value: f64, expected: f64, relative: f64, what: &str) {
    assert!((value / expected - 1.0).abs() <= relative, "{what}: {value}, expected {expected}");
}

/// Wikipedia, "American wire gauge", table of AWG wire sizes (read 2027-01-01). Gauge as n,
/// diameter in inches and mm, kcmil, mm², copper at 20 °C in Ω/km and Ω per 1000 ft. Its
/// resistances come from rounded diameters, so one unit of the last digit is allowed.
const WIKIPEDIA: [(i32, &str, &str, &str, &str, &str, &str); 44] = [
    (-3, "0.4600", "11.684", "212", "107", "0.1608", "0.04901"),
    (-2, "0.4096", "10.405", "168", "85.0", "0.2028", "0.06180"),
    (-1, "0.3648", "9.266", "133", "67.4", "0.2557", "0.07793"),
    (0, "0.3249", "8.251", "106", "53.5", "0.3224", "0.09827"),
    (1, "0.2893", "7.348", "83.7", "42.4", "0.4066", "0.1239"),
    (2, "0.2576", "6.544", "66.4", "33.6", "0.5127", "0.1563"),
    (3, "0.2294", "5.827", "52.6", "26.7", "0.6465", "0.1970"),
    (4, "0.2043", "5.189", "41.7", "21.2", "0.8152", "0.2485"),
    (5, "0.1819", "4.621", "33.1", "16.8", "1.028", "0.3133"),
    (6, "0.1620", "4.115", "26.3", "13.3", "1.296", "0.3951"),
    (7, "0.1443", "3.665", "20.8", "10.5", "1.634", "0.4982"),
    (8, "0.1285", "3.264", "16.5", "8.37", "2.061", "0.6282"),
    (9, "0.1144", "2.906", "13.1", "6.63", "2.599", "0.7921"),
    (10, "0.1019", "2.588", "10.4", "5.26", "3.277", "0.9989"),
    (11, "0.0907", "2.305", "8.23", "4.17", "4.132", "1.260"),
    (12, "0.0808", "2.053", "6.53", "3.31", "5.211", "1.588"),
    (13, "0.0720", "1.828", "5.18", "2.62", "6.571", "2.003"),
    (14, "0.0641", "1.628", "4.11", "2.08", "8.286", "2.525"),
    (15, "0.0571", "1.450", "3.26", "1.65", "10.45", "3.184"),
    (16, "0.0508", "1.291", "2.58", "1.31", "13.17", "4.016"),
    (17, "0.0453", "1.150", "2.05", "1.04", "16.61", "5.064"),
    (18, "0.0403", "1.024", "1.62", "0.823", "20.95", "6.385"),
    (19, "0.0359", "0.912", "1.29", "0.653", "26.42", "8.051"),
    (20, "0.0320", "0.812", "1.02", "0.518", "33.31", "10.15"),
    (21, "0.0285", "0.723", "0.810", "0.410", "42.00", "12.80"),
    (22, "0.0253", "0.644", "0.642", "0.326", "52.96", "16.14"),
    (23, "0.0226", "0.573", "0.509", "0.258", "66.79", "20.36"),
    (24, "0.0201", "0.511", "0.404", "0.205", "84.22", "25.67"),
    (25, "0.0179", "0.455", "0.320", "0.162", "106.2", "32.37"),
    (26, "0.0159", "0.405", "0.254", "0.129", "133.9", "40.81"),
    (27, "0.0142", "0.361", "0.202", "0.102", "168.9", "51.47"),
    (28, "0.0126", "0.321", "0.160", "0.0810", "212.9", "64.90"),
    (29, "0.0113", "0.286", "0.127", "0.0642", "268.5", "81.84"),
    (30, "0.0100", "0.255", "0.101", "0.0509", "338.6", "103.2"),
    (31, "0.00893", "0.227", "0.0797", "0.0404", "426.9", "130.1"),
    (32, "0.00795", "0.202", "0.0632", "0.0320", "538.3", "164.1"),
    (33, "0.00708", "0.180", "0.0501", "0.0254", "678.8", "206.9"),
    (34, "0.00630", "0.160", "0.0398", "0.0201", "856.0", "260.9"),
    (35, "0.00561", "0.143", "0.0315", "0.0160", "1079", "329.0"),
    (36, "0.00500", "0.127", "0.0250", "0.0127", "1361", "414.8"),
    (37, "0.00445", "0.113", "0.0198", "0.0100", "1716", "523.1"),
    (38, "0.00397", "0.101", "0.0157", "0.00797", "2164", "659.6"),
    (39, "0.00353", "0.0897", "0.0125", "0.00632", "2729", "831.8"),
    (40, "0.00314", "0.0799", "0.00989", "0.00501", "3441", "1049"),
];

#[test]
fn all_gauges_match_the_table_in_wikipedia() {
    for (n, inch, mm, kcmil, mm2, km, kft) in WIKIPEDIA {
        let name = if n > 0 { n.to_string() } else { "0".repeat((1 - n) as usize) };
        let o = ok(&name);
        for (value, text, units) in [
            (o.diameter_in, inch, 0.5),
            (o.diameter_mm, mm, 0.5),
            (o.area_kcmil, kcmil, 0.5),
            (o.area_mm2, mm2, 0.5),
            (o.ohm_per_km, km, 1.0),
            (o.ohm_per_1000_ft, kft, 1.0),
        ] {
            printed(value, text, units, &format!("gauge {name}"));
        }
    }
}

/// RapidTables, "AWG to mm conversion chart" (read 2027-01-01): mm, mm², kcmil.
const RAPIDTABLES: [(&str, &str, &str, &str); 44] = [
    ("0000", "11.6840", "107.2193", "211.6"),
    ("000", "10.4049", "85.0288", "167.8"),
    ("00", "9.2658", "67.4309", "133.1"),
    ("0", "8.2515", "53.4751", "105.5"),
    ("1", "7.3481", "42.4077", "83.69"),
    ("2", "6.5437", "33.6308", "66.37"),
    ("3", "5.8273", "26.6705", "52.63"),
    ("4", "5.1894", "21.1506", "41.74"),
    ("5", "4.6213", "16.7732", "33.1"),
    ("6", "4.1154", "13.3018", "26.25"),
    ("7", "3.6649", "10.5488", "20.82"),
    ("8", "3.2636", "8.3656", "16.51"),
    ("9", "2.9064", "6.6342", "13.09"),
    ("10", "2.5882", "5.2612", "10.38"),
    ("11", "2.3048", "4.1723", "8.234"),
    ("12", "2.0525", "3.3088", "6.53"),
    ("13", "1.8278", "2.6240", "5.178"),
    ("14", "1.6277", "2.0809", "4.107"),
    ("15", "1.4495", "1.6502", "3.257"),
    ("16", "1.2908", "1.3087", "2.583"),
    ("17", "1.1495", "1.0378", "2.048"),
    ("18", "1.0237", "0.8230", "1.624"),
    ("19", "0.9116", "0.6527", "1.288"),
    ("20", "0.8118", "0.5176", "1.022"),
    ("21", "0.7229", "0.4105", "0.8101"),
    ("22", "0.6438", "0.3255", "0.6424"),
    ("23", "0.5733", "0.2582", "0.5095"),
    ("24", "0.5106", "0.2047", "0.404"),
    ("25", "0.4547", "0.1624", "0.3204"),
    ("26", "0.4049", "0.1288", "0.2541"),
    ("27", "0.3606", "0.1021", "0.2015"),
    ("28", "0.3211", "0.0810", "0.1598"),
    ("29", "0.2859", "0.0642", "0.1267"),
    ("30", "0.2546", "0.0509", "0.1005"),
    ("31", "0.2268", "0.0404", "0.0797"),
    ("32", "0.2019", "0.0320", "0.06321"),
    ("33", "0.1798", "0.0254", "0.05013"),
    ("34", "0.1601", "0.0201", "0.03975"),
    ("35", "0.1426", "0.0160", "0.03152"),
    ("36", "0.1270", "0.0127", "0.025"),
    ("37", "0.1131", "0.0100", "0.01983"),
    ("38", "0.1007", "0.0080", "0.01572"),
    ("39", "0.0897", "0.0063", "0.01247"),
    ("40", "0.0799", "0.0050", "0.009888")
,
];

#[test]
fn all_gauges_match_the_chart_of_rapidtables() {
    for (name, mm, mm2, kcmil) in RAPIDTABLES {
        // This chart has more digits than the output, so the values before rounding.
        let Ok(Wire::Gauge(n)) = parse::wire(name, &mut Vec::new()) else { panic!("{name}") };
        let area = Standard::Awg(n).area();
        printed(gauge_diameter_mm(n), mm, 0.5, name);
        printed(area, mm2, 0.5, name);
        printed(area / area_of_kcmil(1.0), kcmil, 0.5, name);
    }
}

/// ASTM B258 fixes gauge 36 at 0.005 in and 0000 at 0.46 in; 0.46 in is 460² circular mils.
#[test]
fn the_two_defined_gauges_are_exact() {
    let o = ok("4/0");
    assert_eq!((o.diameter_in, o.circular_mils, o.diameter_mm), (0.46, 211_600.0, 11.684));
    let o = ok("36");
    assert_eq!((o.diameter_in, o.circular_mils, o.diameter_mm), (0.005, 25.0, 0.127));
    // IACS: 1 m of 1 mm² has 1/58 Ω at 20 °C, 17.241 Ω/km.
    assert_eq!(ok("1 mm²").ohm_per_km, 17.241);
}

/// NEC chapter 9, table 8, at 75 °C, as reproduced on zing2.app (read 2027-01-01): solid
/// uncoated copper and aluminium in Ω per 1000 ft. The code's coefficients differ slightly
/// (0.00323 and 0.00330 at 75 °C), which is less than the last digit.
#[test]
fn resistance_at_75_degrees_matches_the_nec() {
    for (wire, copper, aluminium) in
        [("18", "7.77", "12.8"), ("16", "4.89", "8.05"), ("14", "3.07", "5.06"), ("12", "1.93", "3.18"), ("10", "1.21", "2.00"), ("8", "0.764", "1.26")]
    {
        for (metal, expected) in [("copper", copper), ("aluminium", aluminium)] {
            for temperature in ["75", "167 °F"] {
                let o = calculate(&Input { wire, metal, temperature, ..NONE }).unwrap();
                // AWG 8 is listed with 0.764; from the formula it is 0.7640.
                printed(o.ohm_per_1000_ft, expected, 1.0, &format!("{wire} {metal}"));
            }
        }
    }
    // The same table for stranded copper: 2% longer strands.
    for (wire, expected) in [("4/0", 0.0608), ("250 kcmil", 0.0515), ("500 kcmil", 0.0258), ("1000 MCM", 0.0129), ("2000 kcmil", 0.00643)] {
        let o = calculate(&Input { wire, temperature: "75 °C", ..NONE }).unwrap();
        close(o.ohm_per_1000_ft * 1.02, expected, 0.003, wire);
    }
}

/// RapidTables, "mm² to AWG chart": calculated and nearest gauge.
#[test]
fn nearest_gauge_of_metric_sizes() {
    for (mm2, calculated, nearest) in [
        ("0.5", 20.15, "AWG 20"), ("0.75", 18.40, "AWG 18"), ("1", 17.16, "AWG 17"), ("1.5", 15.41, "AWG 15"), ("2.5", 13.21, "AWG 13"), ("4", 11.18, "AWG 11"),
        ("6", 9.43, "AWG 9"), ("10", 7.23, "AWG 7"), ("16", 5.20, "AWG 5"), ("25", 3.28, "AWG 3"), ("35", 1.83, "AWG 2"), ("50", 0.29, "AWG 1/0"),
        ("70", -1.16, "AWG 2/0"), ("95", -2.48, "AWG 3/0"),
    ] {
        let o = ok(&format!("{mm2} mm2"));
        let g = o.gauges.unwrap();
        assert_eq!((g.calculated_gauge, g.nearest.size.as_str()), (Some(calculated), nearest), "{mm2} mm²");
        assert_eq!(o.nearest_metric_difference_percent, Some(0.0));
    }
    // By hand: 120 mm² is 236.8 kcmil, nearer to 250 than to 211.6.
    let g = ok("120 mm²").gauges.unwrap();
    assert_eq!((g.calculated_gauge, g.nearest.size.as_str()), (None, "250 kcmil"));
    assert_eq!((g.next_thicker.unwrap().size.as_str(), g.next_thinner.unwrap().size.as_str()), ("250 kcmil", "AWG 4/0"));
}

/// Nexans, "Classification of conductors according to IEC 60228", Feb. 2021: nominal sizes, and
/// the highest resistance of plain copper for class 1 (2 from 500 mm²) and class 5.
#[test]
fn metric_series_and_the_note_about_its_resistance() {
    let rows = [
        (0.5, 36.0, 39.0), (0.75, 24.5, 26.0), (1.0, 18.1, 19.5), (1.5, 12.1, 13.3), (2.5, 7.41, 7.98), (4.0, 4.61, 4.95), (6.0, 3.08, 3.30), (10.0, 1.83, 1.91),
        (16.0, 1.15, 1.21), (25.0, 0.727, 0.780), (35.0, 0.524, 0.554), (50.0, 0.387, 0.386), (70.0, 0.268, 0.272), (95.0, 0.193, 0.206), (120.0, 0.153, 0.161),
        (150.0, 0.124, 0.129), (185.0, 0.101, 0.106), (240.0, 0.0775, 0.0801), (300.0, 0.0620, 0.0641), (400.0, 0.0465, 0.0486), (500.0, 0.0366, 0.0384),
        (630.0, 0.0283, 0.0287), (800.0, 0.0221, 0.0221), (1000.0, 0.0176, 0.0176),
    ];
    assert_eq!(rows.map(|r| r.0), METRIC);
    for (mm2, solid, flexible) in rows {
        let o = ok(&format!("{mm2} mm²"));
        for limit in [solid, flexible] {
            assert!((1.0..1.165).contains(&(limit / o.ohm_per_km)), "{mm2}: {}", limit / o.ohm_per_km);
        }
        assert!(o.notes[0].contains("about 16%"));
    }
}

fn load<'a>(wire: &'a str, system: &'a str, length: &'a str, current: &'a str, voltage: &'a str) -> Input<'a> {
    Input { wire, system, length, current, voltage, ..NONE }
}

/// RapidTables, voltage drop page: longest run of copper at 20 °C for 3% at 120 V, in whole
/// feet, calculated there with 1.72e-8 Ω·m (0.24% less than here).
#[test]
fn longest_run_matches_a_published_table() {
    for (wire, amps, feet) in [("14", "5", 142.0), ("14", "15", 47.0), ("12", "5", 227.0), ("12", "20", 56.0), ("10", "5", 361.0), ("10", "30", 60.0), ("8", "5", 574.0), ("6", "10", 456.0), ("2", "5", 2309.0), ("1/0", "5", 3672.0), ("1/0", "50", 367.0)] {
        let r = calculate(&load(wire, "single-phase", "100 ft", amps, "120 V")).unwrap().run.unwrap();
        let found = r.longest_one_way_length_m.unwrap() / 0.3048;
        assert!((found - feet).abs() <= 0.6 + feet * 0.0035, "{wire} {amps} A: {found}, printed {feet}");
        // That length really fits, and a little more does not.
        for (factor, fits) in [(1.0, true), (1.002, false)] {
            let m = format!("{} m", r.longest_one_way_length_m.unwrap() * factor);
            assert_eq!(calculate(&load(wire, "single-phase", &m, amps, "120 V")).unwrap().run.unwrap().within_allowed_drop, Some(fits));
        }
    }
    // The three-phase example there: 4 mm², 50 m, 20 A, 400 V, with 4.3 Ω/km: 7.45 V, 1.86%.
    let r = calculate(&load("4 mm²", "three-phase", "50 m", "20 A", "400 V")).unwrap().run.unwrap();
    close(r.voltage_drop_v.unwrap(), 7.45, 0.003, "volts");
    close(r.voltage_drop_percent.unwrap(), 1.86, 0.004, "percent");
}

/// Reference: a separate script with Python's decimal module (40 digits), from the formulas and
/// constants in the task: drop = 2IRL or √3IRL, loss = 2I²RL or 3I²RL.
#[test]
fn runs_match_a_reference_script() {
    for (input, metal, temperature, drop, percent, power, longest, smallest) in [
        (load("12", "single-phase", "100 ft", "15 A", "120 V"), "", "", 4.7647, 3.971, 71.47, 23.02, ("AWG 10", 2.497)),
        (load("2.5 mm²", "single-phase", "20 m", "16 A", "230 V"), "", "70 °C", 5.281, 2.296, 84.496, 26.13, ("AWG 14", 2.759)),
        (load("1/0", "three-phase", "250 ft", "100 A", "480 V"), "aluminium", "75 °C", 8.522, 1.775, 1476.1, 128.7, ("AWG 2", 2.823)),
        (load("250 kcmil", "three-phase", "100 m", "200 A", "400 V"), "", "75 °C", 5.7338, 1.433, 1986.2, 209.2, ("AWG 2/0", 2.693)),
        (load("10", "dc", "20 ft", "15 A", "12 V"), "", "", 0.5993, 4.994, 8.9896, 3.661, ("AWG 7", 2.491)),
    ] {
        let o = calculate(&Input { metal, temperature, ..input }).unwrap();
        let r = o.run.unwrap();
        for (value, expected) in [(r.voltage_drop_v, drop), (r.voltage_drop_percent, percent), (r.power_lost_w, power)] {
            close(value.unwrap(), expected, 5e-5, &o.size);
        }
        assert_eq!(r.longest_one_way_length_m, Some(longest), "{}", o.size);
        let s = r.smallest_size.unwrap();
        assert_eq!(s.size, smallest.0);
        close(s.drop_percent, smallest.1, 5e-5, "smallest");
        assert_eq!(r.within_allowed_drop, Some(percent <= 3.0));
        assert_eq!(r.next_even_gauge.map(|d| d.size), (smallest.0 == "AWG 7").then(|| "AWG 6".to_string()));
        // Looking for the wire gives the same one.
        let found = calculate(&Input { wire: "find", metal, temperature, ..input }).unwrap();
        assert_eq!(found.size, smallest.0);
        assert!(found.result.starts_with(&format!("Smallest wire for a drop of at most 3%: {}.", smallest.0)));
    }
}

#[test]
fn ways_to_write_a_wire() {
    for (text, size) in [
        ("12", "AWG 12"), (" 12 AWG", "AWG 12"), ("AWG12", "AWG 12"), ("awg-12", "AWG 12"), ("#12", "AWG 12"), ("No. 12", "AWG 12"), ("№ 12", "AWG 12"), ("12 gauge wire", "AWG 12"),
        ("12-gauge", "AWG 12"), ("12 ga.", "AWG 12"), ("12 AWG solid", "AWG 12"), ("size 12", "AWG 12"), ("0", "AWG 1/0"), ("1/0", "AWG 1/0"), ("00", "AWG 2/0"), ("000", "AWG 3/0"),
        ("-2", "AWG 3/0"), ("−3", "AWG 4/0"), ("AWG -3", "AWG 4/0"), ("0000", "AWG 4/0"), ("4/0 AWG", "AWG 4/0"), ("AWG 4 / 0", "AWG 4/0"), ("1", "AWG 1"), ("40", "AWG 40"),
        ("250 kcmil", "250 kcmil"), ("250 MCM", "250 kcmil"), ("1,000,000 circ. mils", "1000 kcmil"),
        ("2.05 mm", "2.05 mm diameter"), ("2,05mm", "2.05 mm diameter"), ("0.081\"", "0.081 in diameter"), ("1/4 in", "0.25 in diameter"), ("81 mil", "81 mil diameter"), ("127 µm", "127 µm diameter"),
        ("2.5 mm²", "2.5 mm²"), ("2.5 mm2", "2.5 mm²"), ("2.5 mm^2", "2.5 mm²"), ("2.5 sq. mm", "2.5 mm²"), ("2.5㎟", "2.5 mm²"), ("2.5 square millimetres", "2.5 mm²"), ("6530 cmil", "6,530 circular mils"), ("3e0 mm", "3 mm diameter"),
    ] {
        assert_eq!(ok(text).size, size, "{text}");
    }
    // By hand: 1/4 in is 250 mil, so 62,500 circular mils; 81² = 6561.
    assert_eq!(ok("1/4 in").circular_mils, 62_500.0);
    assert_eq!(ok("81 mil").circular_mils, 6561.0);
    assert_eq!(ok("127 µm").gauges.unwrap().nearest, Near { size: "AWG 36".into(), diameter_mm: 0.127, area_mm2: 0.012668, area_difference_percent: 0.0 });
}

/// What could mean two things is refused, and the message says how to write it.
#[test]
fn ambiguous_input_is_refused() {
    for (text, advice) in [
        ("2.5", "2.5 mm² for an area, 2.5 mm for a diameter"),
        ("1.0", "has no unit"),
        ("12/2", "12/2 is two conductors of gauge 12"),
        ("7/30", "strand count"),
        ("AWG-3", "gauge 3 or gauge -3"),
        ("01", "1, 1/0 or 00"),
        ("6530 CM", "centimetres or circular mils"),
        ("50", "50 mm²"),
        ("250", "250 kcmil"),
        ("500", "500 mm² or 500 kcmil"),
        ("50 mm", "write 50 mm²"),
        ("12,14", "gauges are whole numbers"),
        ("12 or 14", "one wire only"),
        ("12-14", "one wire at a time"),
        ("3 x 2.5 mm²", "one conductor"),
        ("3G2.5", "one conductor"),
        ("12 SWG", "not American Wire Gauge"),
        ("12 copper", "metal"),
        ("2 mm stranded", "gaps"),
        ("-12", "Write 12 for AWG 12"),
        ("-4", "only negative ones"),
        ("5/0", "250 kcmil"),
        ("00000", "250 kcmil"),
        ("0/0", "1/0"),
        ("41", "from 40 (thin)"),
        ("12.5 AWG", "gauges are whole numbers"),
        ("0 mm", "more than 0"),
        ("-2 mm", "more than 0"),
        ("0.05 mm", "0.0754 mm"),
        ("2001 kcmil", "2000 kcmil"),
        ("1/0 in", "1/4 in"),
        ("é", "could not be read"),
        ("12é", "not known here"),
        ("²", "could not be read"),
        ("1e999 mm", "could not be read"),
        ("1e399 mm", "too large"),
        ("1e200 mm", "too thick"),
    ] {
        let e = wire(text).err().unwrap_or_else(|| panic!("{text} was accepted"));
        assert!(e.starts_with("wire: ") && e.contains(advice), "{text}: {e}");
    }
    for field in 0..8 {
        let long = "é".repeat(50_000);
        let mut i = Input { wire: "12", ..NONE };
        *[&mut i.wire, &mut i.metal, &mut i.temperature, &mut i.system, &mut i.length, &mut i.current, &mut i.voltage, &mut i.max_drop][field] = &long;
        let e = calculate(&i).unwrap_err();
        assert!(e.chars().count() < 300, "{e}");
    }
}

#[test]
fn a_chosen_reading_is_named() {
    for (text, note) in [
        ("-3", "gauge 4/0"),
        ("2.5 mm", "read as the diameter"),
        ("81 mil", "thousandth of an inch"),
        ("2.05 mm", "without insulation"),
        ("1,500 kcmil", "was read as 1500"),
        ("12 stranded", "larger overall diameter"),
    ] {
        assert!(ok(text).notes.iter().any(|n| n.contains(note)), "{text}: {:?}", ok(text).notes);
    }
    assert!(ok("12").notes.is_empty());
}

#[test]
fn run_values_with_two_readings() {
    let base = Input { temperature: "20", max_drop: "3", ..load("12", "single-phase", "30 m", "15", "120") };
    assert!(calculate(&base).unwrap().notes.is_empty());
    let cases: &[(Input, Result<&str, &str>)] = &[
        (Input { length: "30", ..base }, Err("Write 30 m or 30 ft")),
        (Input { length: "60 m round trip", ..base }, Err("which is half of it")),
        (Input { length: "30 m one way", ..base }, Ok("")),
        (Input { length: "100'", ..base }, Ok("")),
        (Input { length: "1,500 ft", ..base }, Ok("was read as 1500")),
        (Input { length: "5 ft 6 in", ..base }, Err("one length with one unit")),
        (Input { length: "0 m", ..base }, Err("outside the limits")),
        (Input { length: "-5 m", ..base }, Err("outside the limits")),
        (Input { current: "20 MA", ..base }, Err("capital M")),
        (Input { current: "1.5 kW", ..base }, Err("is a power")),
        (Input { current: "2000 mAh", ..base }, Err("battery")),
        (Input { current: "0", ..base }, Err("more than 0")),
        (Input { voltage: "120/240 V", ..base }, Err("two values")),
        (Input { voltage: "12 VDC", ..base }, Err("is DC, but system is single-phase")),
        (Input { voltage: "230 VAC", system: "dc", ..base }, Err("is AC, but system is dc")),
        (Input { voltage: "12-24 V", ..base }, Err("one number")),
        (Input { voltage: "230 V", system: "three-phase", ..base }, Ok("between a line and neutral, enter 398 V")),
        (Input { system: "ac", ..base }, Err("single-phase or three-phase")),
        (Input { max_drop: "0.03", ..base }, Err("0.03% or 3%")),
        (Input { max_drop: "0.5 %", ..base }, Ok("")),
        (Input { max_drop: "0.5 V", ..base }, Err("percentage of the supply")),
        (Input { max_drop: "0%", ..base }, Err("from 0.01% to 50%")),
        (Input { temperature: "167", ..base }, Ok("write 167 °F")),
        (Input { temperature: "68", ..base }, Ok("write 68 °F")),
        (Input { temperature: "293 K", ..base }, Err("Subtract 273.15")),
        (Input { temperature: "201", ..base }, Err("-50 to 200")),
        (Input { temperature: "-50 °C", ..base }, Ok("")),
        (Input { metal: "Aluminum", ..base }, Ok("")),
        (Input { metal: "silver", ..base }, Err("copper or aluminium")),
    ];
    for (input, expected) in cases {
        let found = calculate(input);
        match (found, expected) {
            (Ok(o), Ok("")) => assert!(o.notes.is_empty(), "{:?}", o.notes),
            (Ok(o), Ok(note)) => assert!(o.notes.iter().any(|n| n.contains(note)), "{note}: {:?}", o.notes),
            (Err(e), Err(text)) => assert!(e.contains(text), "{text}: {e}"),
            (found, _) => panic!("{expected:?}: {found:?}"),
        }
    }
}

/// The way back is counted in two-wire systems only.
#[test]
fn one_way_and_there_and_back() {
    let r = |system| calculate(&load("12", system, "1 km", "1 A", "")).unwrap().run.unwrap();
    assert_eq!((r("dc").resistance_ohm, r("single-phase").voltage_drop_v, r("three-phase").resistance_ohm), (10.421, Some(10.421), 5.2107));
    assert!(r("dc").length_used.contains("2 ×") && r("three-phase").length_used.contains("one way"));
}

#[test]
fn incomplete_runs() {
    let notes = |i: Input| calculate(&i).unwrap().notes.join(" ");
    assert!(notes(load("12", "", "", "15", "")).contains("length is empty"));
    assert!(notes(load("12", "", "30 m", "", "")).contains("current is empty"));
    assert!(notes(load("12", "", "30 m", "15", "")).contains("voltage is empty"));
    let e = calculate(&load("", "", "30 m", "", "12")).unwrap_err();
    assert!(e.contains("also needs: current."), "{e}");
    let e = calculate(&load("find", "", "300 km", "100", "12")).unwrap_err();
    assert!(e.contains("No wire up to 2000 kcmil"), "{e}");
    // More than the supply: no voltage is left.
    let o = calculate(&load("40", "", "1 km", "10", "12")).unwrap();
    assert!(o.run.as_ref().unwrap().voltage_at_load_v.is_none() && o.notes.join(" ").contains("cannot flow"));
}

/// A limit that is met exactly counts as met, without floating-point noise.
#[test]
fn a_drop_equal_to_the_limit() {
    // 17.241 Ω/km, 1 km there and back, 1 A: 34.482 V, which is 3% of 1149.4 V.
    let r = calculate(&load("1 mm²", "", "1 km", "1", "1149.4")).unwrap().run.unwrap();
    assert_eq!((r.voltage_drop_percent, r.within_allowed_drop), (Some(3.0), Some(true)));
    let o = calculate(&load("1 mm²", "", "1 km", "1", "1149.39")).unwrap();
    assert_eq!(o.run.as_ref().unwrap().within_allowed_drop, Some(false));
    assert!(o.report().contains("slightly more than 3% of"), "{}", o.report());
}

#[test]
fn every_size_reports_cleanly() {
    for s in Standard::all() {
        for system in ["dc", "single-phase", "three-phase"] {
            for current in ["1 µA", "15 A", "100 kA"] {
                let text = calculate(&load(&s.name(), system, "1 cm", current, "230")).unwrap().report();
                assert!(!text.contains("NaN") && !text.contains("inf") && !text.contains("-0") && !text.contains("0000000"), "{text}");
            }
        }
    }
}

/// The chart on the page is what the tool calculates.
#[test]
fn the_chart_on_the_page_is_right() {
    let page = include_str!("../../page/content.md");
    let rows: Vec<Vec<&str>> = page.lines().filter(|l| l.starts_with("| AWG ")).map(|l| l.trim_matches('|').split('|').map(str::trim).collect()).collect();
    assert!(rows.len() >= 20);
    for row in rows {
        let o = ok(row[0]);
        let digits = report::digits;
        let metric = o.nearest_metric_mm2.map_or("-".to_string(), |m| m.to_string());
        let expected = [o.size.clone(), digits(o.diameter_mm, 5), digits(o.diameter_in, 5), digits(o.area_mm2, 5), digits(o.ohm_per_km, 5), digits(o.ohm_per_1000_ft, 5), metric];
        assert_eq!(row, expected);
    }
}

/// Random pieces in every field: an answer or a message, never a panic.
#[test]
fn odd_text_does_not_panic() {
    let pieces = ["1", "0", "12", "4/0", "2.5", "-", "−", "/", ".", ",", "e", "E+", " ", "\u{a0}", "'", "\"", "mm²", "㎟", "kcmil", "awg", "#", "no", "ga", "ft", "m", "°", "F", "é", "ß", "İ", "🙂", "%", "V", "A", "x", "stranded", "wire", "\u{200b}"];
    let mut seed = 1u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as usize
    };
    for _ in 0..10_000 {
        let texts: Vec<String> = (0..5).map(|_| (0..next() % 5).map(|_| pieces[next() % pieces.len()]).collect()).collect();
        for i in [
            Input { wire: &texts[0], ..NONE },
            load("12", "", &texts[1], "15", "120"),
            load("12", "", "1 m", &texts[2], "120"),
            load("12", "", "1 m", "15", &texts[3]),
            Input { temperature: &texts[4], max_drop: &texts[1], ..load("find", "", "1 m", "15", "120") },
        ] {
            if let Ok(o) = calculate(&i) {
                assert!(!o.report().contains("NaN"));
            }
        }
    }
}

#[test]
fn a_capital_m_in_mm_is_mega() {
    for text in ["30 Mm", "30Mm"] {
        assert!(parse::length(text, &mut Vec::new()).unwrap_err().contains("mega"), "{text}");
    }
    assert!(parse::length("30 M", &mut Vec::new()).is_ok());
    assert!(parse::length("30 MM", &mut Vec::new()).is_ok());
}

#[test]
fn a_comma_that_can_be_a_slip() {
    let e = parse::length("2000,000 ft", &mut Vec::new()).unwrap_err();
    assert!(e.contains("2000.000") && e.contains("2000000"), "{e}");
    assert!(wire("2000,000 kcmil").unwrap_err().contains("2000000"));
    assert!(parse::length("1234,5 ft", &mut Vec::new()).is_ok() && parse::length("1,500 ft", &mut Vec::new()).is_ok());
}
