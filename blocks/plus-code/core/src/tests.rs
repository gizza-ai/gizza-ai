//! OLC below is the Open Location Code project of Google, https://github.com/google/open-location-code
//! (2026-12-31): test_data/*.csv, copied to core/testdata; the specification,
//! Documentation/Specification/specification.md; and the reference implementation in Python,
//! python/openlocationcode/openlocationcode.py.
use super::*;

const LAT_UNIT: i128 = DEG / 25_000_000;
const LON_UNIT: i128 = DEG / 8_192_000;

fn calc(location: &str, reference: &str, digits: &str) -> Result<PlusCode, String> {
    convert(&Input { location, reference, digits })
}

fn ok(location: &str) -> PlusCode {
    calc(location, "", "").unwrap_or_else(|e| panic!("{location}: {e}"))
}

fn ticks(text: &str) -> i128 {
    match text.strip_prefix('-') {
        Some(rest) => -parse::number(rest, 0),
        None => parse::number(text, 0),
    }
}

fn rows(csv: &str) -> impl Iterator<Item = Vec<&str>> {
    csv.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| l.trim().split(',').collect())
}

fn code(text: &str) -> Code {
    Code::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

/// OLC test_data/encoding.csv: every row, with the integers of the reference method.
#[test]
fn official_encoding_data() {
    let mut count = 0;
    for r in rows(include_str!("../testdata/encoding.csv")) {
        let (lat, lon) = (ticks(r[0]), ticks(r[1]));
        let y = (lat + 90 * DEG).clamp(0, 180 * DEG - 1) / LAT_UNIT;
        let x = (lon + 180 * DEG).rem_euclid(360 * DEG) / LON_UNIT;
        assert_eq!((y.to_string(), x.to_string()), (r[2].into(), r[3].into()), "{r:?}");
        let digits: usize = r[4].parse().unwrap();
        assert_eq!(olc::encode(lat, lon, digits.min(olc::MAX_DIGITS)), r[5], "{r:?}");
        // The same through the tool, which refuses what is not on the globe.
        if lat.abs() <= 90 * DEG && lon.abs() <= 180 * DEG && digits <= olc::MAX_DIGITS {
            assert_eq!(calc(&format!("{}, {}", r[0], r[1]), "", r[4]).unwrap().plus_code, r[5], "{r:?}");
        }
        count += 1;
    }
    assert_eq!(count, 302);
}

/// OLC test_data/decoding.csv: every row, SW and NE corner.
#[test]
fn official_decoding_data() {
    let mut count = 0;
    for r in rows(include_str!("../testdata/decoding.csv")) {
        let p = ok(r[0]);
        assert_eq!(p.digits.to_string(), r[1], "{r:?}");
        for (found, expected) in [(p.south_west.latitude, r[2]), (p.south_west.longitude, r[3]), (p.north_east.latitude, r[4]), (p.north_east.longitude, r[5])] {
            let expected: f64 = expected.parse().unwrap();
            assert!((found - expected).abs() < 2e-10, "{r:?}: {found} {expected}");
        }
        count += 1;
    }
    assert_eq!(count, 420);
}

/// OLC test_data/validityTests.csv: every row.
#[test]
fn official_validity_data() {
    let mut count = 0;
    for r in rows(include_str!("../testdata/validityTests.csv")) {
        let c = Code::parse(r[0]);
        assert_eq!(c.is_ok().to_string(), r[1], "{r:?}");
        assert_eq!(c.as_ref().is_ok_and(|c| !c.is_full()).to_string(), r[2], "{r:?}");
        assert_eq!(c.is_ok_and(|c| c.is_full()).to_string(), r[3], "{r:?}");
        count += 1;
    }
    assert_eq!(count, 25);
}

/// OLC test_data/shortCodeTests.csv: every row. R: recover, S: shorten, B: both. The shortest
/// short code is the one of the reference implementation; none means the full code.
#[test]
fn official_short_code_data() {
    let mut count = 0;
    for r in rows(include_str!("../testdata/shortCodeTests.csv")) {
        let (lat, lon) = (ticks(r[1]), ticks(r[2]));
        if r[4] != "S" {
            assert_eq!(code(r[3]).recover(lat, lon).text(), r[0], "{r:?}");
        }
        if r[4] != "R" {
            let short = code(r[0]).shorten(lat, lon);
            assert_eq!(short.last().map_or(r[0].to_string(), |c| c.text()), r[3], "{r:?}");
        }
        count += 1;
    }
    assert_eq!(count, 19);
}

/// OLC specification, section Short Codes: 8FVC9G8F+6W has the center 47.365562,8.524813, and
/// what it can be shortened to from four places. (The row with VC9G8F+6W needs the limit 0.5; the
/// reference implementation and this tool shorten up to 0.3 of a cell.)
#[test]
fn specification_short_codes() {
    let p = ok("8FVC9G8F+6W");
    assert_eq!((p.center.latitude, p.center.longitude), (47.3655625, 8.5248125));
    for (reference, codes) in [("47.373313,8.537562", vec!["9G8F+6W", "8F+6W"]), ("47.339563,8.556687", vec!["9G8F+6W"]), ("38.800562,-9.064937", vec![])] {
        let p = calc("8FVC9G8F+6W", reference, "").unwrap();
        assert_eq!(p.short_codes.iter().map(|s| s.code.as_str()).collect::<Vec<_>>(), codes, "{reference}");
        assert_eq!(p.notes.is_empty(), !codes.is_empty());
    }
    for (short, reference) in [("8F+6W", "47.373313,8.537562"), ("9G8F+6W", "47.339563,8.556687"), ("VC9G8F+6W", "47.985187,8.440688")] {
        let p = calc(short, reference, "").unwrap();
        assert_eq!((p.action, p.plus_code.as_str()), ("recovered", "8FVC9G8F+6W"), "{short}");
        assert!(p.notes[0].contains("nearest to the reference point"));
    }
}

/// OLC specification, section Code precision: 2226 km, 111.321 km, 5566 m, 278 m, 13.9 m,
/// 2.8 x 3.5 m, 56 x 87 cm, 11 x 22 cm, 2 x 5 cm, 4 x 14 mm, at the equator.
#[test]
fn specification_cell_sizes() {
    let expected = [
        ("2", 2_226_000.0, 2_226_000.0), ("4", 111_321.0, 111_321.0), ("6", 5566.0, 5566.0), ("8", 278.0, 278.0), ("10", 13.9, 13.9),
        ("11", 2.8, 3.5), ("12", 0.56, 0.87), ("13", 0.11, 0.22), ("14", 0.02, 0.05), ("15", 0.004, 0.014),
    ];
    for (digits, height, width) in expected {
        // The center of the largest cell is at 10° north, so its width is compared elsewhere.
        let p = calc("0, 0", "", digits).unwrap();
        assert!((p.height_m / height - 1.0).abs() < 0.13, "{digits}: {}", p.height_m);
        if digits != "2" {
            assert!((p.width_m / width - 1.0).abs() < 0.13, "{digits}: {}", p.width_m);
        }
    }
    // At 60° north a degree of longitude is half as long: cos 60° = 0.5.
    let p = calc("60, 10", "", "15").unwrap();
    assert!((p.width_m - 0.0136 / 2.0).abs() < 0.0001, "{}", p.width_m);
}

/// Output of the reference implementation in Python, run on 2026-12-31 for the places that
/// competitors use as samples, for poles and the 180° meridian, and for points on cell edges:
/// encode(lat, lon, digits).
#[test]
fn python_reference_codes() {
    for (location, digits, expected) in PYTHON {
        assert_eq!(calc(location, "", digits).unwrap().plus_code, *expected, "{location} {digits}");
    }
}

const PYTHON: &[(&str, &str, &str)] = &[
    ("47.365590, 8.524997", "10", "8FVC9G8F+6X"),
    ("37.421908, -122.084681", "10", "849VCWC8+Q4"),
    ("40.689247, -74.044502", "11", "87G7MXQ4+M5X"),
    ("48.858370, 2.294481", "10", "8FW4V75V+8Q"),
    ("-33.856784, 151.215297", "12", "4RRH46V8+74MP"),
    ("90, 0", "10", "CFX2X2X2+X2"),
    ("-90, 0", "10", "2F222222+22"),
    ("0, 180", "10", "62G22222+22"),
    ("0, -180", "15", "62G22222+2222222"),
    ("0, 0", "10", "6FG22222+22"),
    ("51.5075, -0.127778", "10", "9C3XGV5C+2V"),
    ("1.2345678, -1.2345678", "15", "6CHW6QM8+R5FQFV2"),
    ("20.05, 0.05", "8", "7FG23322+"),
    ("-0.000125, -0.000125", "10", "6CFXXXXX+XX"),
    ("35.6, 3.05", "6", "8F75J300+"),
    ("52, 13", "2", "9F000000+"),
    ("40.733334, 73.983334", "4", "8JGM0000+"),
    ("64.147200, -21.942600", "14", "99PW43W4+VXJ525"),
    ("-54.801900, -68.303000", "13", "37QH5MXW+6RR22"),
];

/// Exactly on an edge in degrees, minutes and seconds: 9" is 0.0025°, the edge of a cell of 8
/// digits, so the latitude digit before the last goes up by one. The Python reference
/// gives 6FG22232+ for 0.0025, 0 too, and 6FF20000+ for -0.5, 0.5.
#[test]
fn edges_in_minutes_and_seconds() {
    assert_eq!(calc("0°0'9\"N 0°0'0\"E", "", "8").unwrap().plus_code, "6FG22232+");
    assert_eq!(calc("0°0'8.99999999\"N 0°0'0\"E", "", "8").unwrap().plus_code, "6FG22222+");
    for n in 1..400 {
        // The same point as 9" n times, as decimal degrees and as minutes and seconds.
        let (d, m, s) = (n * 9 / 3600, n * 9 / 60 % 60, n * 9 % 60);
        for (sign, lat) in [("N 0 E", format!("{}", n as f64 * 0.0025)), ("S 0 E", format!("{}", n as f64 * -0.0025))] {
            let lat = format!("{:.4}", lat.parse::<f64>().unwrap());
            let dms = calc(&format!("{d}°{m}'{s}\"{sign}"), "", "8").unwrap();
            assert_eq!(dms.plus_code, calc(&format!("{lat}, 0"), "", "8").unwrap().plus_code, "{lat}");
        }
    }
    // The 25th decimal still decides on which side of the edge a point is.
    assert_eq!(calc("-0.0000000000000000000000001, 0", "", "4").unwrap().plus_code, "6FF20000+");
    assert_eq!(calc("0.9999999999999999999999999, 0", "", "4").unwrap().plus_code, "6FG20000+");
}

#[test]
fn poles_and_180_degrees() {
    let p = ok("90, 1");
    assert_eq!((p.north_east.latitude, p.location.unwrap().latitude), (90.0, 90.0));
    assert!(p.notes[0].contains("North Pole"));
    assert_eq!(ok("0, 180").plus_code, ok("0, -180").plus_code);
    let p = ok("0, 270");
    assert_eq!((p.plus_code.as_str(), p.location.unwrap().longitude), (ok("0, -90").plus_code.as_str(), -90.0));
    assert!(p.notes[0].contains("around the globe, so as -90"));
    // Short codes across the 180° meridian, in both directions.
    for (place, near) in [("10.01, -179.99", "10, 179.99"), ("10.01, 179.99", "10, -179.99"), ("10.01, 179.99", "10, 180")] {
        let full = calc(place, near, "").unwrap();
        assert_eq!(calc(&full.short_codes[0].code, near, "").unwrap().plus_code, full.plus_code, "{place}");
    }
}

#[test]
fn report_text() {
    assert_eq!(
        calc("47.3656, 8.5248", "47.4, 8.6", "").unwrap().report(),
        "Plus Code: 8FVC9G8F+6W\nCenter: 47.3655625, 8.5248125\nShort code: 9G8F+6W (works within 0.5°, about 55.7 km, of the place)\n\nSouth-west corner: 47.3655, 8.52475\nNorth-east corner: 47.365625, 8.524875\nCell size: about 13.9 m north-south, 9.42 m east-west (10 digits)\n\nCoordinates read as: 47.3656° N, 8.5248° E\nReference point: 47.4° N, 8.6° E\nMap: https://plus.codes/8FVC9G8F+6W"
    );
    assert!(ok("8FVC9G8F+6W").report().starts_with("Center: 47.3655625, 8.5248125\nPlus Code: 8FVC9G8F+6W\n\n"));
}

#[test]
fn ways_to_write_a_code() {
    for text in ["8FVC9G8F+6W", "8fvc9g8f+6w", " 8FVC9G8F+6W ", "8FVC9G8F%2B6W", "8FVC9G8F＋6W", "https://plus.codes/8FVC9G8F+6W", "https://plus.codes/8FVC9G8F%2B6W/", "\"8FVC9G8F+6W\"", "“8FVC9G8F+6W”", "(8FVC9G8F+6W)", "8FVC9G8F+6W."] {
        let p = ok(text);
        assert_eq!((p.action, p.plus_code.as_str(), p.notes.len()), ("decoded", "8FVC9G8F+6W", 0), "{text}");
    }
    let p = ok("8FVC9G8F+6W Zürich, Schweiz");
    assert!(p.notes[0].contains("\"Zürich Schweiz\" next to the code was ignored"), "{:?}", p.notes);
    // Where the code is does not matter, and the reference may be a full code.
    assert_eq!(calc("Zürich 9G8F+6W", "8FVC9G00+", "").unwrap().plus_code, "8FVC9G8F+6W");
    assert_eq!(calc("8FVC9G8F+6W", "8FVC9G00+", "").unwrap().short_codes[0].code, "9G8F+6W");
    // Digits after the 15th.
    let p = ok("849VGJQF+VX7QR3JW");
    assert_eq!((p.plus_code.as_str(), p.digits), ("849VGJQF+VX7QR3J", 15));
    assert!(p.notes[0].contains("at most 15 digits"));
}

/// A person could mean these in two ways: an error that says how to write it, or a note that says
/// which reading was used.
#[test]
fn input_with_two_readings() {
    for (location, reference, message) in [
        // Which of the many places? The town is not looked up.
        ("9G8F+6W", "", "within 0.5° (about 55.7 km)"),
        ("9G8F+6W Zürich", "", "Place names are not looked up"),
        ("8F+6W", "", "within 0.025°"),
        ("9G8F+6W", "8F+6W", "must be coordinates or a full Plus Code"),
        ("9G8F+6W", "Zürich", "reference: \"Zürich\" is not a pair of coordinates"),
        // A short code, or two numbers.
        ("52+23", "", "put a comma between latitude and longitude"),
        ("51+10", "", "put a comma between latitude and longitude"),
        ("51.5+0.12", "", "sign or a separator"),
        ("+52", "", "short Plus Code"),
        // One code with a space, or a code and something else.
        ("8FVC9G8F + 6W", "", "space next to the plus sign"),
        ("8FVC9G8F +6W", "", "write 8FVC9G8F+6W"),
        ("8FVC9G8F+ 6W", "", "write 8FVC9G8F+6W"),
        // Full code without the sign, or a short code.
        ("8FVC9G8F6W", "", "write 8FVC9G8F+6W"),
        // The letter O or the padding, 1 or I.
        ("8FVCOOOO+", "", "contains 'O'"),
        ("8FVC9G80+6W", "", "0 is only used to fill up"),
        ("8FVC9G8F+I1", "", "contains 'I'"),
        // Longitude first, decimal commas, one number.
        ("-122.4194, 37.7749", "", "longitude is first"),
        ("[151.2093, -33.8688]", "", "longitude is first"),
        ("51,5074,-0,1278", "", "has 4 coordinates"),
        ("48,8566", "", "Use a dot for decimals"),
        ("52,5 13", "", "more than one way"),
        ("48.85 N, 2.35 O", "", "west in French"),
        ("51.5 N, 0.12", "", "only one number"),
        ("51 30 27s, 0 7 40w", "", "seconds or south"),
        ("8FVC9G8F+6W 8FVC9G8F+6X", "", "2 Plus Codes"),
        // Which one to convert, or a reference point?
        ("9G8F+6W 47.4, 8.6", "", "in reference"),
        ("47.4, 8.6 8FVC9G8F+6W", "", "Enter one of them"),
    ] {
        let error = calc(location, reference, "").unwrap_err();
        assert!(error.contains(message), "{location}: {error}");
    }
    for (location, reference, digits, expected, note) in [
        // A + that a link turned into a space.
        ("8FVC9G8F 6W", "", "", "8FVC9G8F+6W", "was read as 8FVC9G8F+6W"),
        ("9G8F 6W Zürich", "47.4, 8.6", "", "8FVC9G8F+6W", "was read as 9G8F+6W"),
        ("22222222+22", "", "", "22222222+22", "not as two numbers"),
        ("9G8F+6W, 8000 Zürich", "47.4, 8.6", "", "8FVC9G8F+6W", "\"8000 Zürich\" next to the code was ignored"),
        ("8FVC9G8F+6W", "", "12", "8FVC9G8F+6W", "keeps its length"),
        ("52,13", "", "4", "9F4M0000+", "latitude 52 and longitude 13"),
        ("52 13", "", "4", "9F4M0000+", "latitude 52 and longitude 13"),
        ("52,5 13,4", "", "4", "9F4M0000+", "decimal commas"),
        ("40 44, 73 59", "", "4", "8JGM0000+", "not as several points"),
        ("[52.5, 13.4]", "", "4", "9F4M0000+", "GeoJSON"),
    ] {
        let p = calc(location, reference, digits).unwrap_or_else(|e| panic!("{location}: {e}"));
        assert_eq!(p.plus_code.len(), expected.len());
        assert!(p.notes.iter().any(|n| n.contains(note)), "{location}: {:?}", p.notes);
        assert!(p.plus_code == expected, "{location}: {} {expected}", p.plus_code);
    }
    // Signs before both numbers, or in front of a letter: coordinates.
    assert_eq!(ok("+52 +23").plus_code, ok("52, 23").plus_code);
    assert!(calc("45, +6W", "", "").unwrap_err().contains("direction"));
    // With a reference point, 52+23 can only be a code.
    assert_eq!(calc("52+23", "47.37, 8.54", "").unwrap().action, "recovered");
    // Both orders are possible here. The result shows the letters.
    assert!(ok("-0.1278, 51.5074").report().contains("read as: 0.1278° S, 51.5074° E"));
}

#[test]
fn accepted_coordinates() {
    for text in ["51°30'27\"N 0°7'40\"W", "51 30 27 N, 0 7 40 W", "N51°30'27\" W0°7'40\"", "0°7'40\"W, 51°30'27\"N", "51°30.45'N 0°7.66668'W", "(51.5075, -0.127778)", "51.5075 -0.127778", "51.5075;-0.127778", "51.5075, \u{2212}0.127778", "+51.5075 -0.127778", "lat: 51.5075, lon: -0.127778", "51.5075N0.127778W", "51,5075 -0,127778"] {
        let p = ok(text);
        // Python reference: encode(51.5075, -0.127778).
        assert_eq!(p.plus_code, "9C3XGV5C+2V", "{text}");
    }
    assert_eq!(ok("-0, -0").location, Some(Coordinates { latitude: 0.0, longitude: 0.0 }));
    assert!(!ok("-0, -0").report().contains("-0°"));
}

#[test]
fn errors_and_limits() {
    for (location, reference, digits, message) in [
        ("", "", "", "location is empty"),
        (" \n", "47, 8", "", "location is empty"),
        ("London", "", "", "not looked up"),
        ("é😀", "", "", "not a pair of coordinates"),
        ("9É8F+6W", "", "", "contains 'É'"),
        ("+", "", "", "no digits"),
        ("8FVC9G8F+6", "", "", "only one character after"),
        ("8FVC9G8+6W", "", "", "7 characters before"),
        ("8FVC9G8F+6+W", "", "", "more than one +"),
        ("FFVC9G8F+6W", "", "", "North Pole"),
        ("8WVC9G8F+6W", "", "", "east of 180°"),
        ("91, 0", "", "", "outside -90 to 90"),
        ("90.00000000000000000000001, 0", "", "", "outside -90 to 90"),
        ("0, 360.1", "", "", "outside -180 to 180"),
        ("999999999999999999999999999999999999999999999, 0", "", "", "outside"),
        ("47, 8", "91, 0", "", "reference: the latitude"),
        ("47, 8", "", "9", "digits must be one of"),
        ("47, 8", "", "16", "digits must be one of"),
        ("47, 8", "", "-1", "digits must be one of"),
    ] {
        let error = calc(location, reference, digits).unwrap_err();
        assert!(error.contains(message), "{location}: {error}");
    }
    let long = |n: usize| format!("47.5, 8.5{}", "0".repeat(n - 9));
    assert!(calc(&long(MAX_CHARS), &long(MAX_CHARS), "").is_ok());
    assert!(calc(&long(MAX_CHARS + 1), "", "").unwrap_err().contains("at most 200 characters"));
    assert!(calc("47, 8", &"é".repeat(300_000), "").unwrap_err().contains("reference is too long"));
    assert!(calc(&format!("8FVC9G8F+{}", "2".repeat(191)), "", "").is_ok());
}

/// Nothing panics: a seventh of all texts of 5 of these pieces, as location and as reference.
#[test]
fn no_panics() {
    const PIECES: [&str; 18] = ["52", "0.12", ",", " ", "-", "+", "W", "8F", "°", "'", "\"", "%2B", "é", "[", ".", "0000", "＋", "9G8F"];
    const THREADS: usize = 4;
    std::thread::scope(|scope| {
        for start in 0..THREADS {
            scope.spawn(move || {
                for n in (start * 7..PIECES.len().pow(5)).step_by(THREADS * 7) {
                    let mut rest = n;
                    let mut text = String::new();
                    for _ in 0..5 {
                        text += PIECES[rest % PIECES.len()];
                        rest /= PIECES.len();
                    }
                    let _ = calc(&text, if n % 3 == 0 { "" } else { "89.99, 179.99" }, "");
                    if n % 5 == 0 {
                        let _ = calc("9G8F+6W", &text, "");
                    }
                }
            });
        }
    });
}
