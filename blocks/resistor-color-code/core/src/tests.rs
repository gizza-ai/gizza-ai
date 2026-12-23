use super::*;

fn bands(text: &str) -> Result<Report, String> {
    run(&Input { bands: text.into(), ..Default::default() })
}

fn value(text: &str) -> Result<Report, String> {
    run(&Input { value: text.into(), ..Default::default() })
}

/// value, band_count, tolerance, tempco
fn value_with(v: &str, count: &str, tolerance: &str, tempco: &str) -> Result<Report, String> {
    run(&Input {
        value: v.into(),
        band_count: count.into(),
        tolerance: tolerance.into(),
        tempco: tempco.into(),
        ..Default::default()
    })
}

fn has(result: Result<Report, String>, part: &str) {
    let e = result.unwrap_err();
    assert!(e.contains(part), "{e}");
}

/// Worked examples published by others.
#[test]
fn published_examples() {
    for (colors, expected) in [
        // Wikipedia, "Electronic color code": photo captions and text examples.
        ("red red blue brown brown", "2.26 kΩ ±1%"),
        ("red violet green gold", "2.7 MΩ ±5%"),
        ("green blue black black brown", "560 Ω ±1%"),
        ("red red orange gold", "22 kΩ ±5%"),
        ("yellow violet brown gold", "470 Ω ±5%"),
        ("blue grey black gold", "68 Ω ±5%"),
        ("red red black red brown", "22 kΩ ±1%"),
        ("black", "0 Ω"),
        // TE Connectivity, "Resistor color codes". The first has 3 bands.
        ("brown black gold", "1 Ω ±20%"),
        ("brown green red gold", "1.5 kΩ ±5%"),
        ("red violet black orange silver", "270 kΩ ±10%"),
        // Omni Calculator, "Resistor color code".
        ("green red red gold", "5.2 kΩ ±5%"),
        ("green red blue red gold", "52.6 kΩ ±5%"),
        ("brown black black brown gold", "1 kΩ ±5%"),
        // calculator.net, "Resistor calculator".
        ("green red blue gold", "52 MΩ ±5%"),
        // Exercism problem-specifications, resistor-color-expert. Its two grey
        // examples are left out: they use the older meaning, ±0.05%.
        ("orange orange black red", "33 Ω ±2%"),
        ("blue grey brown violet", "680 Ω ±0.1%"),
        ("red black red green", "2 kΩ ±0.5%"),
        ("orange orange yellow black brown", "334 Ω ±1%"),
        ("red green yellow yellow brown", "2.54 MΩ ±1%"),
        ("brown red orange green blue", "12.3 MΩ ±0.25%"),
        ("brown black brown yellow violet", "1.01 MΩ ±0.1%"),
    ] {
        assert_eq!(bands(colors).unwrap().headline(), expected, "{colors}");
    }
}

#[test]
fn published_ranges() {
    for (colors, low, high) in [
        // TE Connectivity: 270K silver is between 243K and 297K.
        ("red violet black orange silver", "243 kΩ", "297 kΩ"),
        ("brown black gold", "0.8 Ω", "1.2 Ω"),
        // resistorcolorcodecalc.com
        ("violet green yellow gold", "712.5 kΩ", "787.5 kΩ"),
        // calculator.net
        ("green red blue gold", "49.4 MΩ", "54.6 MΩ"),
        // Omni Calculator
        ("green red red gold", "4.94 kΩ", "5.46 kΩ"),
        ("green red blue red gold", "49.97 kΩ", "55.23 kΩ"),
    ] {
        let (l, h) = bands(colors).unwrap().range().unwrap();
        assert_eq!((l.pretty().as_str(), h.pretty().as_str()), (low, high), "{colors}");
    }
}

/// Rows of the IEC 60062:2016 table in Wikipedia, "Electronic color code".
#[test]
fn standard_table() {
    let table = [
        ("black", Some(0), 0, None, Some(250)),
        ("brown", Some(1), 1, Some("1"), Some(100)),
        ("red", Some(2), 2, Some("2"), Some(50)),
        ("orange", Some(3), 3, Some("0.05"), Some(15)),
        ("yellow", Some(4), 4, Some("0.02"), Some(25)),
        ("green", Some(5), 5, Some("0.5"), Some(20)),
        ("blue", Some(6), 6, Some("0.25"), Some(10)),
        ("violet", Some(7), 7, Some("0.1"), Some(5)),
        ("grey", Some(8), 8, Some("0.01"), Some(1)),
        ("white", Some(9), 9, None, None),
        ("gold", None, -1, Some("5"), None),
        ("silver", None, -2, Some("10"), None),
        ("pink", None, -3, None, None),
    ];
    assert_eq!(table.len(), COLORS.len());
    for (name, digit, power, tolerance, tempco) in table {
        let c = named(name).unwrap();
        assert_eq!((c.digit, c.power, c.tempco), (digit, Some(power), tempco), "{name}");
        assert_eq!(c.tolerance.map(percent).as_deref(), tolerance, "{name}");
    }
}

#[test]
fn published_encodings() {
    for (v, count, tolerance, expected) in [
        // Omni Calculator: 220 Ω with 4 bands, 10 kΩ with 4 and 5 bands.
        ("220", "4", "5", "red, red, brown, gold"),
        ("10k", "4", "10", "brown, black, orange, silver"),
        ("10k", "5", "2", "brown, black, black, red, red"),
        // TE Connectivity: 1K5 ±5%, 1R0 with 3 bands, 270K ±10% with 5.
        ("1K5", "auto", "auto", "brown, green, red, gold"),
        ("1R0", "3", "auto", "brown, black, gold"),
        ("270K", "5", "10", "red, violet, black, orange, silver"),
        // Wikipedia: 2.26 kΩ and 560 Ω, both ±1%, and the zero-ohm link.
        ("2.26 kΩ", "auto", "1", "red, red, blue, brown, brown"),
        ("560 ohms", "auto", "1", "green, blue, black, black, brown"),
        ("0", "auto", "auto", "black"),
    ] {
        assert_eq!(value_with(v, count, tolerance, "").unwrap().band_names(), expected, "{v}");
    }
}

#[test]
fn temperature_coefficient() {
    // Omni Calculator: 50 Ω at 50 ppm/°C rises by 0.0625 Ω over 25 °C, so 0.0025 Ω per °C.
    let r = value_with("50", "6", "1", "50").unwrap();
    assert_eq!(r.band_names(), "green, black, black, gold, brown, red");
    assert!(r.text().contains("Temperature coefficient: 50 ppm/K, up to 0.0025 Ω per °C"), "{}", r.text());
    let r = bands("orange red brown brown green red").unwrap();
    assert_eq!(r.headline(), "3.21 kΩ ±0.5%, 50 ppm/K");
    assert!(value_with("50", "", "", "50").unwrap().text().contains("assumed: a tolerance of ±1%."));
    has(value_with("50", "5", "", "50"), "Only a 6-band resistor");
}

/// Wikipedia, "E series of preferred numbers": the calculated E48, E96 and E192
/// values match the official ones, except that 9.20 is official and not 9.19.
#[test]
fn preferred_values() {
    let mut calculated = Ohms::new(1, 0);
    for n in 0..192 {
        let v = match n {
            185 => 920,
            _ => (100.0 * 10f64.powf(f64::from(n) / 192.0)).round() as u128,
        };
        let v = Ohms::new(v, 0);
        assert!(series::containing(v).contains(&"E192"), "{v:?}");
        assert!(n == 0 || v > calculated);
        calculated = v;
    }
    // The comparison table in the same article.
    assert_eq!(series::containing(Ohms::new(47, 2)), ["E3", "E6", "E12", "E24", "E192"]);
    assert_eq!(series::containing(Ohms::new(82, -2)), ["E12", "E24"]);
    assert_eq!(series::containing(Ohms::new(75, 0)), ["E24", "E48", "E96", "E192"]);
    let around = |s: Series, m, e| {
        let (a, b) = s.around(Ohms::new(m, e));
        (a.pretty(), b.pretty())
    };
    assert_eq!(around(Series::E96, 47, 2), ("4.64 kΩ".into(), "4.75 kΩ".into()));
    assert_eq!(around(Series::E24, 97, 0), ("91 Ω".into(), "100 Ω".into()));
    assert_eq!(around(Series::E192, 99999, -5), ("0.988 Ω".into(), "1 Ω".into()));
    assert_eq!(around(Series::E192, 100001, -5), ("1 Ω".into(), "1.01 Ω".into()));
}

#[test]
fn ways_to_write_colors() {
    for text in ["Yellow, VIOLET, red, gold", "ye-vt-rd-gd", "yellow/purple/red/gold", "[\"yellow\",\"violet\",\"red\",\"gold\"]", "  yellow\nviolet\tred;gold "] {
        assert_eq!(bands(text).unwrap().band_names(), "yellow, violet, red, gold", "{text}");
    }
    assert_eq!(bands("red red orange none").unwrap().headline(), "22 kΩ ±20%");
    assert_eq!(bands("gray red black gold").unwrap().headline(), "82 Ω ±5%");
}

#[test]
fn bad_bands() {
    has(bands("yellow violét red gold"), "\"violét\" is not a band color. Use black, brown");
    has(bands("beige yellow violet red gold"), "Leave out the color of the resistor body");
    has(bands("yellow violet"), "Found 2 bands");
    has(bands("red"), "Found 1 band,");
    has(bands("red red red red red red red"), "Found 7 bands");
    has(bands(", ,"), "Found 0 bands");
    has(bands("yellow violet red white"), "Band 4 of 4 is the tolerance, which cannot be white. Possible colors: brown, red, orange");
    has(bands("red none red gold"), "\"none\" is not a band color");
    has(bands("gold red violet yellow"), "Read from the other end, yellow, violet, red, gold is 4.7 kΩ ±5%.");
    has(bands(&"é".repeat(201)), "201 characters long; the limit is 200");
    has(run(&Input { bands: "red red red".into(), band_count: "4".into(), ..Default::default() }), "band_count is 4, but bands has 3");
    has(run(&Input { bands: "red red red gold".into(), tolerance: "5".into(), ..Default::default() }), "leave these at auto");
    let both = |value: &str| run(&Input { bands: "red red red gold".into(), value: value.into(), ..Default::default() });
    has(both("22k"), "do not match: red, red, red, gold is 2.2 kΩ ±5%, not 22 kΩ. To read the bands, leave out value.");
    has(both("2,2k"), "a comma can be");
    assert_eq!(both("2k2").unwrap().notes, ["The bands match the given value."]);
    has(run(&Input::default()), "Give bands to read a resistor");
}

fn notes(text: &str) -> String {
    bands(text).unwrap().notes.join("\n")
}

/// Cases with two sensible readings say so instead of choosing silently.
#[test]
fn ambiguous_bands_have_notes() {
    assert!(notes("brown black black red brown").contains("Read from the other end, these bands mean 120 Ω ±1%."));
    // 112 is in no series; 1.02 is an E96 value.
    assert!(notes("brown brown red black brown").contains("mean 1.02 kΩ ±1%, which is a standard value while this one is not."));
    assert!(notes("brown red black red red").contains("Read from the other end"));
    assert!(notes("yellow violet red gold").is_empty());
    assert!(notes("red red red").is_empty(), "the same in both directions");
    assert!(notes("yellow violet black yellow").contains("in place of gold (±5%)"));
    assert!(notes("green brown orange grey").contains("±0.05%"));
    assert!(notes("red violet orange gold brown").contains("27 kΩ ±5%, 100 ppm/K"));
    assert!(notes("black grey black gold").contains("not normally black"));
    assert_eq!(bands("black black black gold").unwrap().ohms.mant, 0);
}

#[test]
fn ways_to_write_values() {
    for (text, plain) in [
        ("4700", "4700"), ("4.7k", "4700"), ("4k7", "4700"), ("4K7Ω", "4700"), ("4.7 kilohms", "4700"), ("4.70 KOhm", "4700"),
        ("0.47", "0.47"), (".47", "0.47"), ("R47", "0.47"), ("0R47", "0.47"), ("47R", "47"), ("47.", "47"),
        ("1M", "1000000"), ("1M5", "1500000"), ("2.2 megohm", "2200000"), ("10 MΩ", "10000000"), ("1G", "1000000000"),
        ("10 milliohms", "0.01"), ("47 \u{2126}", "47"), ("000220.0", "220"),
    ] {
        assert_eq!(number::parse(text).unwrap().plain(), plain, "{text}");
    }
}

#[test]
fn bad_values() {
    for (text, part) in [
        ("-5", "cannot be negative"), ("−5", "cannot be negative"), ("4,7k", "decimal point or a thousands separator"),
        ("1,000", "thousands separator"), ("1 000", "remove the space"), ("10m", "small m"), ("10 mΩ", "small m"), ("4e7", "E could be"),
        ("10k 5%", "tolerance field"), ("4.7k7", "not both"), ("1.2.3", "more than one"), ("k", "there is no number"), ("Ω", "there is no number"),
        ("ten", "not a known unit"), ("47é", "\"é\" is not a known unit"), ("4k7J", "not a known unit"), ("٤٧", "not a known unit"), ("47 µΩ", "not a known unit"),
    ] {
        has(value(text), part);
    }
    has(value(&"9".repeat(31)), "31 characters long; the limit is 30");
    has(value(&"9".repeat(30)), "needs 30 digits");
    has(value(&format!("0.{}1", "0".repeat(27))), "outside the range of 4 bands: 0.01 Ω to 99 GΩ");
}

#[test]
fn limits_of_the_bands() {
    assert_eq!(value("0.01").unwrap().band_names(), "brown, black, pink, gold");
    assert_eq!(value("99G").unwrap().band_names(), "white, white, white, gold");
    assert_eq!(value("999G").unwrap().band_names(), "white, white, white, white, brown");
    has(value("0.009"), "0.009 Ω is outside the range of 4 bands");
    has(value("1000G"), "1000 GΩ is outside the range");
    has(value_with("0.05", "5", "", ""), "5 bands: 0.1 Ω to 999 GΩ. 4 bands go down to 0.01 Ω.");
    has(value_with("4.53k", "4", "", ""), "5 bands would show it exactly. The nearest E24 values are 4.3 kΩ and 4.7 kΩ.");
    has(value("4532"), "needs 4 digits, but 5 bands show only 3. The nearest E192 values are 4.53 kΩ and 4.59 kΩ.");
    has(value_with("4.7k", "3", "5", ""), "3 bands always mean ±20%");
    has(value_with("4.7k", "4", "20", ""), "Use 3 bands");
    has(value_with("4.7k", "", "3", ""), "tolerance \"3\" does not exist in the color code. Use auto or one of 0.01, 0.02");
    has(value_with("4.7k", "", "", "é"), "tempco \"é\"");
    has(value_with("4.7k", "7", "", ""), "Use auto or one of 3, 4, 5, 6");
    assert_eq!(value_with("4.7k", "auto", "±0.5%", "").unwrap().band_names(), "yellow, violet, black, brown, green");
}

#[test]
fn full_text() {
    assert_eq!(
        value("4k7").unwrap().text(),
        "4.7 kΩ ±5%\nBands (4): yellow, violet, red, gold\nResistance: 4700 ohms\nRange: 4.465 kΩ to 4.935 kΩ\nStandard value: yes, in E3, E6, E12, E24, E192\n\n1. yellow: 4 (digit)\n2. violet: 7 (digit)\n3. red: ×100 (multiplier)\n4. gold: ±5% (tolerance)\n\nNote: Not given, so assumed: a tolerance of ±5%."
    );
    assert!(bands("red violet orange black brown").unwrap().text().contains("Standard value: no. Nearest in E96: 267 Ω and 274 Ω"));
    assert!(bands("white white white white silver").unwrap().text().contains("Range: 899.1 GΩ to 1098.9 GΩ"));
}

#[test]
fn multiplier_labels() {
    let labels: Vec<_> = COLORS.iter().filter_map(|c| Role::Multiplier.meaning(c)).collect();
    assert_eq!(labels.join(" "), "×1 ×10 ×100 ×1k ×10k ×100k ×1M ×10M ×100M ×1G ×0.1 ×0.01 ×0.001");
}

#[test]
fn picture_shows_every_band() {
    for text in ["black", "red red orange", "yellow violet red gold", "red red blue brown brown", "white white white white silver grey"] {
        let r = bands(text).unwrap();
        let svg = r.svg();
        assert_eq!(svg.matches("height=\"98\"").count(), r.colors.len());
        assert!(r.colors.iter().all(|c| svg.contains(c.css)));
    }
}
