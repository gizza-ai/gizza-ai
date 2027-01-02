use super::*;

fn run(temperature: &str, humidity: &str, dew_point: &str, wind: &str) -> Result<Output, String> {
    calculate(&Input { temperature, humidity, dew_point, wind })
}

fn ok(temperature: &str, humidity: &str, dew_point: &str, wind: &str) -> Output {
    run(temperature, humidity, dew_point, wind).unwrap_or_else(|e| panic!("{temperature} {humidity} {dew_point} {wind}: {e}"))
}

fn err(temperature: &str, humidity: &str, dew_point: &str, wind: &str) -> String {
    match run(temperature, humidity, dew_point, wind) {
        Ok(o) => panic!("{temperature} {humidity} {dew_point} {wind}: {}", o.report()),
        Err(e) => e,
    }
}

fn why(index: &Index) -> &str {
    match index {
        Index::NotDefined(w) | Index::NotCalculated(w) => w,
        Index::Defined(r) => panic!("defined: {}", r.text),
    }
}

fn f(index: &Index) -> f64 {
    index.reading().unwrap_or_else(|| panic!("{}", why(index))).f
}

fn c(index: &Index) -> f64 {
    index.reading().unwrap_or_else(|| panic!("{}", why(index))).c
}

// ---- Known answers from outside this code ----

/// The NWS heat index chart, weather.gov/images/safety/heatindexchart-650.jpg: humidity,
/// then the heat index at 80, 82, 84 ... °F. Whole degrees; the chart has no adjustment
/// for humidity above 85%, so those rows are in `nws_adjustments`.
const NWS_CHART: &str = "40 80 81 83 85 88 91 94 97 101 105 109 114 119 124 130 136
45 80 82 84 87 89 93 96 100 104 109 114 119 124 130 137
50 81 83 85 88 91 95 99 103 108 113 118 124 131 137
55 81 84 86 89 93 97 101 106 112 117 124 130 137
60 82 84 88 91 95 100 105 110 116 123 129 137
65 82 85 89 93 98 103 108 114 121 128 136
70 83 86 90 95 100 105 112 119 126 134
75 84 88 92 97 103 109 116 124 132
80 84 89 94 100 106 113 121 129
85 85 90 96 102 110 117 126 135";

#[test]
fn nws_heat_index_chart() {
    for line in NWS_CHART.lines() {
        let row: Vec<f64> = line.split_whitespace().map(|n| n.parse().unwrap()).collect();
        for (i, expected) in row[1..].iter().enumerate() {
            let t = 80 + 2 * i;
            let got = f(&ok(&format!("{t} F"), &format!("{}%", row[0]), "", "").heat_index);
            // The chart rounds down at 90 °F with 45% (92.5) and 70% (105.9).
            assert!((got - expected).abs() <= 0.95, "{t} °F {}%: {got}, chart {expected}", row[0]);
        }
    }
}

/// Reference values of the NWS algorithm (wpc.ncep.noaa.gov/html/heatindex_equation.shtml)
/// in the task description, and the same algorithm run separately in Python. 96 °F with
/// 65% is also the example on weather.gov/safety/heat-index (121), 100 °F with 15% (96)
/// and 55% (124) are the examples on weather.gov/ama/heatindex.
#[test]
fn nws_adjustments() {
    for (t, rh, expected) in [
        (90.0, 70.0, 105.92),
        (96.0, 65.0, 121.03),
        (86.0, 90.0, 105.39),
        (100.0, 15.0, 95.85),
        (100.0, 55.0, 123.64),
        (122.0, 5.0, 111.38),
        (130.0, 10.0, 127.58),
        (45.0, 50.0, 41.55),
        (82.0, 95.0, 93.97),
    ] {
        let got = formulas::heat_index_f(t, rh);
        assert!((got - expected).abs() < 0.006, "{t} {rh}: {got}");
    }
}

/// Canada's wind chill chart, canada.ca "Wind chill index": wind in km/h, then the wind
/// chill at 0, -5, -10 ... -50 °C.
const ECCC_CHART: &str = "10 -3 -9 -15 -21 -27 -33 -39 -45 -51 -57 -63
20 -5 -12 -18 -24 -30 -37 -43 -49 -56 -62 -68
30 -6 -13 -20 -26 -33 -39 -45 -52 -59 -65 -72
40 -7 -14 -21 -27 -34 -41 -48 -54 -61 -68 -74
50 -8 -15 -22 -29 -35 -42 -49 -56 -63 -69 -76
60 -9 -16 -23 -30 -36 -43 -50 -57 -64 -71 -78";

#[test]
fn canadian_wind_chill_chart() {
    for line in ECCC_CHART.lines() {
        let row: Vec<f64> = line.split_whitespace().map(|n| n.parse().unwrap()).collect();
        for (i, expected) in row[1..].iter().enumerate() {
            let t = -5 * i as i32;
            let got = c(&ok(&format!("{t} °C"), "", "", &format!("{} km/h", row[0])).wind_chill);
            // The chart has -45 for -30 °C with 30 km/h; the published formula gives -45.6.
            let allowed = if (t, row[0]) == (-30, 30.0) { 0.65 } else { 0.55 };
            assert!((got - expected).abs() <= allowed, "{t} °C {} km/h: {got}, chart {expected}", row[0]);
        }
    }
}

/// NWS: 0 °F with 15 mph is -19 on the wind chill chart. The decimals are from the task
/// description (0 °F: -19.4; -20 °C with 30 km/h: -32.6).
#[test]
fn wind_chill_values() {
    let o = ok("0 F", "", "", "15 mph");
    assert_eq!((f(&o.wind_chill), o.summary.as_str()), (-19.4, "Wind chill -19.4 °F (-28.6 °C)"));
    let o = ok("-20 C", "", "", "30 km/h");
    assert_eq!((c(&o.wind_chill), o.summary.as_str()), (-32.6, "Wind chill -32.6 °C (-26.6 °F)"));
    // ECCC glossary, second equation: -10 + (-1.59 - 1.345) / 5 × 3 = -11.761
    let o = ok("-10 °C", "", "", "3 km/h");
    assert_eq!(c(&o.wind_chill), -11.8);
    assert!(o.wind_chill.reading().unwrap().formula.contains("below 5 km/h"));
}

/// Canada's humidex table, canada.ca "Warm season weather hazards": °C, the first humidity,
/// then the humidex for 5% less each time. It was made with rounded dew points, so it can
/// differ by 1 to 2. Rows stop where the humidex is less than 1 above the temperature.
const HUMIDEX_TABLE: &str = "21 100 29 29 28 27 27 26 26 24 24 23 23
25 60 30 29 28 27 27
30 100 48 47 46 44 43 42 41 40 38 37 36 35 34 33 31
33 100 55 54 52 51 50 48 47 46 44 43 42 40 38 37 36 34
40 55 57 54 52 51 49 47 44";

#[test]
fn canadian_humidex_table() {
    for line in HUMIDEX_TABLE.lines() {
        let row: Vec<f64> = line.split_whitespace().map(|n| n.parse().unwrap()).collect();
        for (i, expected) in row[2..].iter().enumerate() {
            let rh = row[1] - 5.0 * i as f64;
            let got = c(&ok(&format!("{} °C", row[0]), &format!("{rh}%"), "", "").humidex);
            assert!((got - expected).abs() <= 1.6, "{} °C {rh}%: {got}, table {expected}", row[0]);
        }
    }
}

/// 30 °C with a dew point of 15 °C is 34, and with 25 °C it is 42: the usual published
/// example (en.wikipedia.org/wiki/Humidex, after Environment Canada).
#[test]
fn humidex_values() {
    let o = ok("30 °C", "", "15 °C", "");
    assert_eq!((c(&o.humidex), f(&o.humidex)), (34.0, 93.2));
    assert_eq!(c(&ok("30 °C", "", "25 °C", "").humidex).round(), 42.0);
}

/// 25 °C with 60%: 16.70 °C (task description, Alduchov and Eskridge 1996). The NWS and
/// other tables have 62 °F for it.
#[test]
fn dew_point_values() {
    assert!((formulas::dew_point_c(25.0, 60.0) - 16.70).abs() < 0.005);
    let o = ok("25 C", "60", "", "");
    assert_eq!((c(&o.dew_point), f(&o.dew_point)), (16.7, 62.1));
    assert_eq!(c(&ok("25 C", "100%", "", "").dew_point), 25.0);
    // The definition: dew point equal to the air temperature is 100%.
    assert_eq!(ok("86 F", "", "30 C", "").relative_humidity, Some(100.0));
}

// ---- Ranges ----

#[test]
fn not_defined_outside_the_ranges() {
    // Wind chill: 50 °F or below, above 3 mph, below 110 mph
    assert!(why(&ok("50.1 F", "", "", "10 mph").wind_chill).contains("50 °F"));
    assert!(ok("50 F", "", "", "10 mph").wind_chill.reading().is_some());
    assert!(ok("10 C", "", "", "10 mph").wind_chill.reading().is_some());
    assert!(why(&ok("20 F", "", "", "3 mph").wind_chill).contains("above 3 mph"));
    assert!(ok("20 F", "", "", "3.1 mph").wind_chill.reading().is_some());
    assert!(why(&ok("5 C", "", "", "4 km/h").wind_chill).contains("above 3 mph"));
    assert!(why(&ok("-5 C", "", "", "0").wind_chill).contains("no wind"));
    assert!(why(&ok("-5 C", "", "", "110 mph").wind_chill).contains("below 110 mph"));
    assert!(why(&ok("-51 C", "", "", "10 mph").wind_chill).contains("-50 °C"));
    // Heat index: above 40 °F, at most 137
    assert!(why(&ok("40 F", "50%", "", "").heat_index).contains("above 40 °F"));
    let o = ok("45 F", "50%", "", "");
    assert_eq!(f(&o.heat_index), 41.6);
    assert!(o.notes[0].contains("below 80 °F"));
    assert!(why(&ok("110 F", "60%", "", "").heat_index).contains("Extreme Danger"));
    assert!(ok("120 F", "10%", "", "").notes[0].contains("extrapolation"));
    // Humidex: 20 °C or above, at least 1 above the air temperature
    assert!(why(&ok("19.9 C", "90%", "", "").humidex).contains("20 °C"));
    assert!(ok("68 F", "90%", "", "").humidex.reading().is_some());
    assert!(why(&ok("30 C", "10%", "", "").humidex).contains("too dry"));
    assert!(why(&ok("45 C", "", "40 C", "").humidex).contains("above 58"));
    // Dew point: -40 to 50 °C
    assert!(why(&ok("55 C", "10%", "", "").dew_point).contains("-40 to 50 °C"));
    assert!(why(&ok("-41 C", "50%", "", "").dew_point).contains("-40 to 50 °C"));
    assert!(why(&ok("20 C", "0.1%", "", "").dew_point).contains("below -40 °C"));
    assert!(why(&ok("20 C", "0%", "", "").dew_point).contains("0% humidity"));
    assert!(why(&ok("55 C", "", "10 C", "").heat_index).contains("cannot be calculated"));
    // A missing input is another thing than an index that is not defined.
    let o = ok("90 F", "70%", "", "");
    assert!(matches!(o.wind_chill, Index::NotDefined(_)), "wind would not help at 90 °F");
    assert!(matches!(ok("40 F", "70%", "", "").wind_chill, Index::NotCalculated(_)));
    assert!(matches!(ok("70 F", "", "", "5 mph").heat_index, Index::NotCalculated(_)));
    assert_eq!(ok("70 F", "", "", "5 mph").summary, "No feels-like index from these values alone. At 70 °F (21.1 °C), also give the humidity or the dew point");
    assert!(ok("90 F", "", "", "").summary.ends_with("also give the humidity or the dew point"));
    assert!(ok("20 F", "", "", "").summary.ends_with("also give the wind speed"));
    assert!(ok("39 F", "50%", "", "").summary.ends_with("also give the wind speed"));
    assert_eq!(ok("-4 F", "50%", "", "2 mph").summary, "No feels-like index is defined for these values");
}

/// Edges: NWS chart and weather.gov/ama/heatindex; the canada.ca tables use whole numbers.
#[test]
fn categories() {
    let heat = |t: &str, rh: &str| ok(t, rh, "", "").heat_index.reading().unwrap().category;
    assert_eq!(heat("80 F", "45%"), Some("Caution"));
    assert_eq!(heat("90 F", "60%"), Some("Extreme Caution"));
    assert_eq!(heat("90 F", "70%"), Some("Danger"));
    assert_eq!(heat("96 F", "70%"), Some("Extreme Danger"));
    assert_eq!(heat("70 F", "50%"), None);
    let cold = |t: &str, w: &str| ok(t, "", "", w).wind_chill.reading().unwrap().category;
    assert_eq!(cold("0 C", "10 km/h"), Some("Low risk"));
    assert_eq!(cold("-10 C", "10 km/h"), Some("Moderate risk"));
    assert_eq!(cold("-20 C", "20 km/h"), Some("High risk"));
    assert_eq!(cold("-30 C", "20 km/h"), Some("Very high risk"));
    assert_eq!(cold("-35 C", "30 km/h"), Some("Severe risk"));
    assert_eq!(cold("-40 C", "30 km/h"), Some("Extreme risk"));
    assert_eq!(cold("10 C", "10 km/h"), None);
    let humid = |t: &str, d: &str| ok(t, "", d, "").humidex.reading().unwrap().category.unwrap();
    assert_eq!(humid("25 C", "15 C"), "Little discomfort");
    assert_eq!(humid("30 C", "15 C"), "Some discomfort");
    assert_eq!(humid("30 C", "25 C"), "Great discomfort; avoid exertion");
    assert_eq!(humid("35 C", "27 C"), "Dangerous; possible heat stroke");
}

// ---- Input that can be meant in two ways ----

#[test]
fn ambiguous_input() {
    // 1. 30 can be °C or °F, also with a degree sign only
    for t in ["30", "30°", "30 degrees", "30 deg"] {
        let e = err(t, "50%", "", "");
        assert!(e.contains("30 °C for Celsius or 30 °F"), "{e}");
    }
    // Only units that would be accepted are advised.
    assert!(err("90", "50%", "", "").ends_with("has no unit. Write 90 °F if it is Fahrenheit."));
    assert!(err("300", "50%", "", "").contains("300 K"));
    assert!(err("999", "50%", "", "").contains("outside the limits"));
    assert!(err("30 C", "", "15", "").contains("dew_point: 15 has no unit"));
    // 2. 0.7 and 1 can be a fraction or percent
    assert!(err("30 C", "0.7", "", "").contains("0.7% or 70%"));
    assert!(err("30 C", "1", "", "").contains("1% or 100%"));
    assert_eq!(ok("30 C", "0.7%", "", "").relative_humidity, Some(0.7));
    assert_eq!(ok("30 C", "1.5", "", "").relative_humidity, Some(1.5));
    // 3. 15 can be mph, km/h, m/s or knots
    assert!(err("0 C", "", "", "15").contains("15 mph, 15 km/h"));
    // 4. m/h: miles or metres
    assert!(err("0 C", "", "", "15 m/h").contains("miles or metres"));
    // 5. Two values, which may be the same or not
    assert!(err("90 F (32 C)", "50%", "", "").contains("more than one number"));
    assert!(err("90/32 F", "50%", "", "").contains("more than one number"));
    assert!(err("90 F, 70%", "", "", "").contains("more than one number"));
    // 6. A range is not a minus
    for t in ["20-25 C", "20 – 25 C", "20..25 C"] {
        assert!(err(t, "50%", "", "").contains("range"), "{t}");
    }
    // 7. A comma for decimals or for thousands
    assert_eq!(c(&ok("25,0 C", "60,0%", "", "").dew_point), 16.7);
    assert!(err("25,500 C", "50%", "", "").contains("If the number is 25.5, write it like that"));
    assert!(ok("25.500 C", "50%", "", "").inputs[0].read_as.starts_with("25.5 °C"));
    // 8. A value in the wrong field
    assert!(err("30 C", "18 C", "", "").contains("put it in dew_point"));
    assert!(err("30 C", "", "60%", "").contains("Put it in humidity"));
    assert!(err("30 C", "15 mph", "", "").contains("Put it in wind"));
    assert!(err("60%", "", "", "").contains("Put it in humidity"));
    // 9. Both, which can contradict each other (30 °C with a dew point of 15 °C is 40%)
    assert!(err("30 C", "60%", "15 C", "").contains("means 40.2% humidity, not 60%"));
    let both = ok("90 °F", "70%", "79 °F", "15 mph");
    assert_eq!((f(&both.heat_index), f(&both.dew_point)), (105.9, 78.9));
    assert!(both.notes[0].contains("calculated from the humidity"));
    assert!(err("55 C", "10%", "15 C", "").contains("cannot be compared"));
    assert!(err("30 C", "60%", "15 C", "").contains("Leave one of them empty"));
    // 10. Beaufort
    assert!(err("0 C", "", "", "4 Bft").contains("range of speeds"));
}

#[test]
fn notations() {
    for t in ["90F", "90 F", "90 f", "90°F", "90 ° F", "90ºF", "90˚F", "90 ℉", "90 deg F", "90 deg. F", "90 degrees Fahrenheit", "+90 F", " 90\u{a0}°F\n", "90.0 F", "\u{feff}90 F"] {
        assert_eq!(ok(t, "70%", "", "").summary, "Heat index 105.9 °F (41.1 °C), humidex 45.8 (114.4 on the °F scale)", "{t}");
    }
    for h in ["70", "70%", "70 %", "70 % RH", "70%RH", "70 percent", "70 rh", "70％"] {
        assert_eq!(f(&ok("90 F", h, "", "").heat_index), 105.9, "{h}");
    }
    for t in ["-20C", "−20 °C", "–20 C", "- 20 celsius", "253.15 K"] {
        assert_eq!(c(&ok(t, "", "", "30 km/h").wind_chill), -32.6, "{t}");
    }
    for w in ["30 km/h", "30km/h", "30 kmh", "30 KPH", "30 km / h", "30 kilometres per hour", "18.64113577 mph", "8.3333333 m/s", "16.19870410 kt", "27.34033 ft/s"] {
        assert_eq!(c(&ok("-20 C", "", "", w).wind_chill), -32.6, "{w}");
    }
    assert!(ok("90 F", "70", "", "15 M.P.H.").inputs[2].read_as.starts_with("15 mph"));
}

#[test]
fn errors_say_what_to_do() {
    for (t, h, d, w, expected) in [
        ("", "70%", "", "", "temperature is empty"),
        ("about 90 F", "70%", "", "", "does not start with a number"),
        ("temperature,humidity\n90 F,70%", "", "", "", "does not start with a number"),
        ("90 F today", "70%", "", "", "is not a unit"),
        ("90 X", "70%", "", "", "is not a unit"),
        ("9 0 F", "70%", "", "", "could not be read"),
        ("90 F\n91 F", "70%", "", "", "more than one number"),
        ("200 F", "70%", "", "", "-130 to 140 °F"),
        ("-91 C", "", "", "10 mph", "-90 to 60 °C"),
        ("90 F", "101%", "", "", "0 to 100 percent"),
        ("90 F", "-5%", "", "", "0 to 100 percent"),
        ("90 F", "", "91 F", "", "above the air temperature"),
        ("90 F", "", "33 C", "", "above the air temperature"),
        ("0 F", "", "", "-5 mph", "without a sign"),
        ("0 F", "", "", "SW 15 mph", "does not start with a number"),
        ("0 F", "", "", "15 G 25 kt", "more than one number"),
        ("0 F", "", "", "400 mph", "500 km/h"),
        ("é90 F", "70%", "", "", "does not start with a number"),
        ("90 °é", "70%", "", "", "is not a unit"),
        ("½ F", "70%", "", "", "could not be read"),
        ("9e999 F", "70%", "", "", "more than one number"),
    ] {
        let e = err(t, h, d, w);
        assert!(e.contains(expected), "{t} {h} {d} {w}: {e}");
    }
    for long in ["9".repeat(100_000), "é".repeat(50_000), " F".repeat(50_000)] {
        assert!(err(&long, "70%", "", "").chars().count() < 250);
    }
}

#[test]
fn zero_and_noise() {
    let o = ok("0 C", "50%", "", "10 km/h");
    assert_eq!(o.inputs[0].read_as, "0 °C (32.0 °F)");
    assert!(!o.report().contains("-0.0"), "{}", o.report());
    assert_eq!(ok("-0 F", "50%", "", "").inputs[0].read_as, "0 °F (-17.8 °C)");
    assert_eq!(ok("300 K", "50%", "", "").inputs[0].read_as, "300 K (26.9 °C, 80.3 °F)");
    assert_eq!(ok("0.1 C", "0.3%", "", "").inputs[1].read_as, "0.3%");
}

/// Every accepted temperature, humidity and wind gives finite numbers or a reason.
#[test]
fn whole_range() {
    for t in -90..=60 {
        for rh in (0..=100).step_by(4) {
            let o = ok(&format!("{t} C"), &format!("{rh}%"), "", &format!("{} km/h", rh * 5));
            for i in [&o.heat_index, &o.humidex, &o.wind_chill, &o.dew_point] {
                if let Some(r) = i.reading() {
                    assert!(r.f.is_finite() && r.c.is_finite(), "{t} {rh}");
                }
            }
            if let Some(r) = o.dew_point.reading() {
                assert!(r.c <= f64::from(t));
            }
            if let Some(r) = o.wind_chill.reading() {
                assert!(r.c <= f64::from(t), "{t} °C {} km/h: {}", rh * 5, r.c);
            }
        }
    }
}
