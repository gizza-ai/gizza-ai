use super::*;

fn calc(from: &str, to: &str, unit: &str, radius_km: f64) -> Result<Route, String> {
    calculate(&Input { from, to, unit, radius_km })
}

fn ok(from: &str, to: &str) -> Route {
    calc(from, to, "", EARTH_KM).unwrap_or_else(|e| panic!("{from} | {to}: {e}"))
}

/// The point that `text` is read as, and the notes.
fn read(text: &str) -> Result<([f64; 2], String), String> {
    calc(text, "1.5, 1.5", "", EARTH_KM).map(|r| ([round(r.from.lat, 6), round(r.from.lon, 6)], r.notes.join(" ")))
}

fn near(found: f64, expected: f64, tolerance: f64) -> bool {
    (found - expected).abs() <= tolerance
}

/// https://scikit-learn.org/stable/modules/generated/sklearn.metrics.pairwise.haversine_distances.html
/// (2026-12-24): Ezeiza to Charles de Gaulle is 11099.54035582 km with a radius of 6371 km.
#[test]
fn scikit_learn_example() {
    assert_eq!(calc("-34.83333, -58.5166646", "49.0083899664, 2.53844117956", "km", 6371.0).unwrap().distance, 11099.54);
}

/// https://github.com/mapado/haversine, README (2026-12-24), which uses 6371.0088 km: Lyon to Paris
/// is 392.2172595594006 km, 243.71250609539814 mi and 211.78037755311516 nmi; Lyon to New York is
/// 6163.43638211 km.
#[test]
fn mapado_haversine_examples() {
    let lyon = "45.7597, 4.8422";
    let r = ok(lyon, "48.8567, 2.3508");
    assert_eq!((r.km, r.miles, r.nautical_miles), (392.217, 243.713, 211.78));
    assert_eq!(ok(lyon, "40.7033962, -74.2351462").km, 6163.436);
}

/// https://rosettacode.org/wiki/Haversine_formula (2026-12-24): Nashville to Los Angeles is
/// 2886.44444283798 km with a radius of 6371 km and 2887.25995060711 km with 6372.8 km.
#[test]
fn rosetta_code_task() {
    let (bna, lax) = ("36.12, -86.67", "33.94, -118.40");
    assert_eq!(calc(bna, lax, "km", 6371.0).unwrap().distance, 2886.444);
    assert_eq!(calc(bna, lax, "km", 6372.8).unwrap().distance, 2887.26);
}

/// Ed Williams, Aviation Formulary, worked examples (https://edwilliams.org/avform147.htm,
/// 2026-12-24): LAX to JFK is 0.623585 radians or 2144 nm, and the initial course is 66 degrees.
/// There a nautical mile is one minute of arc, which is a radius of 6366.707 km.
#[test]
fn aviation_formulary_lax_jfk() {
    let r = calc("33°57'N 118°24'W", "40°38'N 73°47'W", "nmi", 1.852 * 60.0 * 180.0 / PI).unwrap();
    assert_eq!(r.distance.round(), 2144.0);
    assert!(near(r.distance / 60.0 * PI / 180.0, 0.623585, 1e-6), "{}", r.distance);
    assert_eq!(r.initial_bearing.unwrap().round(), 66.0);
}

/// https://www.movable-type.co.uk/scripts/latlong.html (2026-12-24): from 35°N 45°E to 35°N 135°E
/// the heading goes from 60° to 120°, and the midpoint is around 45°N 90°E. The page also gives
/// 40°44'55"N as 40.7486 and 73 59 11W as -73.9864.
#[test]
fn movable_type_page() {
    let r = ok("35°N, 45°E", "35°N, 135°E");
    assert_eq!((r.initial_bearing.unwrap().round(), r.final_bearing.unwrap().round()), (60.0, 120.0));
    let m = r.midpoint.unwrap();
    assert_eq!((m.lat.round(), m.lon), (45.0, 90.0));
    let (p, _) = read("40°44′55″N, 73 59 11W").unwrap();
    assert_eq!(p.map(|x| round(x, 4)), [40.7486, -73.9864]);
}

/// https://best-calculators.com/math-conversion/great-circle-calculator/ (2026-12-24): New York to
/// London is 5570 km, initial bearing 51.2°, midpoint 52.37, -41.29.
#[test]
fn best_calculators_example() {
    let r = ok("40.7128, -74.0060", "51.5074, -0.1278");
    assert_eq!((r.km.round(), round(r.initial_bearing.unwrap(), 1)), (5570.0, 51.2));
    let m = r.midpoint.unwrap();
    assert_eq!((round(m.lat, 2), round(m.lon, 2)), (52.37, -41.29));
}

/// Output of the npm package geodesy 2.4.0 (Movable Type), latlon-spherical.js, radius 6371 km,
/// for random points, the last 8 at most some 100 m to 1 km apart:
/// [lat, lon, lat, lon], [km, initial bearing, final bearing, midpoint lat, midpoint lon].
#[test]
fn geodesy_package_reference() {
    let rows: [([f64; 4], [f64; 5]); 24] = [
        ([12.9277, 32.412, 33.9454, -158.209], [14683.166214863, 11.882464, 166.000393, 74.235100, 76.238336]),
        ([-29.3276, -136.4216, 1.2808, -146.1004], [3555.682119053, 341.494895, 343.931904, -14.071355, -141.592543]),
        ([25.3891, -131.0883, -0.6323, -13.055], [12834.452734876, 77.756543, 118.003035, 23.016560, -67.244256]),
        ([-87.5124, -80.8021, -60.6522, -82.7975], [2986.899850881, 357.835520, 359.808363, -74.082985, -82.635192]),
        ([-88.5148, 63.0784, -20.6909, 16.9289], [7592.840141713, 313.433519, 358.847180, -54.822355, 18.051967]),
        ([62.1626, 94.4005, 34.5042, -94.5161], [9236.390592367, 7.392846, 175.818781, 75.695398, -105.799459]),
        ([73.796, 178.099, -44.6806, 26.2745], [16481.954435077, 320.388296, 194.491068, 28.010814, 42.093790]),
        ([-62.4575, 72.2647, -43.4849, -102.8059], [8226.605821112, 183.719015, 357.630811, -80.348346, -94.274120]),
        ([70.9381, -128.0585, 80.2667, -115.1684], [1090.622336242, 12.790956, 25.320640, 75.680804, -123.669606]),
        ([42.3016, -74.9482, -7.0777, 51.6363], [13494.391836934, 68.933672, 135.934533, 34.151280, 4.520039]),
        ([-54.3851, -21.5106, -43.9122, -63.2461], [3194.840212958, 273.953940, 306.252306, -51.038272, -44.692008]),
        ([50.9836, 164.1818, 1.7329, -69.6733], [12269.703962885, 59.412998, 147.166840, 44.966577, -108.654071]),
        ([40.2555, -91.4214, -19.9117, -71.0369], [7015.682210783, 158.453773, 162.656701, 10.329741, -80.158587]),
        ([-78.7968, -154.613, -50.2057, 66.6832], [5412.836105709, 214.223554, 350.169747, -73.733170, 81.231916]),
        ([31.8788, -145.1286, -88.1964, -33.5336], [13624.395783926, 178.010925, 69.465111, -29.355271, -143.127553]),
        ([80.301, -41.9263, -67.5427, 138.3353], [18596.409211914, 359.547502, 180.199565, 16.077926, 138.541703]),
        ([61.097, -84.5224, 61.10235, -84.52175], [0.595917482, 3.360102, 3.360671, 61.099675, -84.522075]),
        ([19.07, -140.793, 19.07214, -140.7851], [0.863654219, 74.005488, 74.008069, 19.071070, -140.789050]),
        ([22.3226, 112.6148, 22.32763, 112.62394], [1.093935225, 59.248937, 59.252409, 22.325115, 112.619370]),
        ([-81.0244, -154.2831, -81.01843, -154.27324], [0.685531078, 14.458594, 14.448855, -81.021415, -154.278168]),
        ([83.6669, 57.9652, 83.66826, 57.96429], [0.151636377, 355.779591, 355.778687, 83.667580, 57.964745]),
        ([36.9102, 140.1337, 36.9118, 140.13079], [0.313990355, 304.515442, 304.513694, 36.911000, 140.132245]),
        ([-53.0873, 41.9974, -53.07952, 41.99086], [0.969117504, 333.207351, 333.212580, -53.083410, 41.994130]),
        ([-58.7324, 7.7421, -58.73523, 7.73245], [0.639674308, 240.527677, 240.535925, -58.733815, 7.737275]),
    ];
    for (p, [km, initial, last, lat, lon]) in rows {
        let r = calc(&format!("{}, {}", p[0], p[1]), &format!("{}, {}", p[2], p[3]), "km", 6371.0).unwrap();
        let m = r.midpoint.unwrap();
        assert!(near(r.km, km, 0.00051), "{p:?}: {} km", r.km);
        assert!(near(r.initial_bearing.unwrap(), initial, 0.0051), "{p:?}: {:?}", r.initial_bearing);
        assert!(near(r.final_bearing.unwrap(), last, 0.0051), "{p:?}: {:?}", r.final_bearing);
        assert!(near(m.lat, lat, 1.1e-6) && near(m.lon, lon, 1.1e-6), "{p:?}: {m:?}");
    }
}

/// geodesy 2.4.0, latlon-nvector-spherical.js, which uses vectors instead of the haversine formula.
/// Nearly opposite points, where 1 - a would lose digits: km, initial bearing, final bearing.
#[test]
fn nearly_opposite_points() {
    for (from, to, km, initial, last) in [
        ("10, 20", "-10, -159.999", 20014.977290394716, 269.9999131759446, 269.99991317587774),
        ("0, 0", "0.001, 179.999", 20014.92954264725, 44.99999999612748, 134.9999999951459),
        ("51.5074, -0.1278", "-51.5073, 179.8721", 20015.073698601103, 31.898761313842403, 148.10131695495835),
    ] {
        let r = calc(from, to, "km", 6371.0).unwrap();
        assert!(near(r.km, km, 0.00051), "{from}: {}", r.km);
        assert!(near(r.initial_bearing.unwrap(), initial, 0.0051) && near(r.final_bearing.unwrap(), last, 0.0051), "{from}: {r:?}");
    }
}

/// Opposite points: https://www.dcode.fr/haversine-distance (2026-12-24) gives 20015 km. Pole to
/// equator is a quarter of the circumference, R × π ÷ 2 = 10007.557 km.
#[test]
fn opposite_points_same_points_and_poles() {
    for (from, to) in [("0, 0", "0, 180"), ("51.5, -0.12", "-51.5, 179.88"), ("90, 0", "-90, 77")] {
        let r = ok(from, to);
        assert_eq!(r.km.round(), 20015.0, "{from}");
        assert!(r.initial_bearing.is_none() && r.final_bearing.is_none() && r.midpoint.is_none());
        assert!(r.notes[0].contains("exactly opposite"));
    }
    for (from, to) in [("51.5, -0.12", "51.5 N, 0.12 W"), ("90, 0", "90, 50"), ("10, 180", "10, -180"), ("0, 0", "-0, -0")] {
        let r = ok(from, to);
        assert_eq!((r.km, r.initial_bearing), (0.0, None), "{from}");
        assert!(r.notes[0].contains("the same") && r.summary().starts_with("0 km, initial bearing none"));
    }
    // Aviation Formulary: from the North Pole the course is south, from the South Pole north.
    for (from, to, bearings) in [("90, 0", "0, 50", (180.0, 180.0)), ("-90, 10", "0, 50", (0.0, 0.0)), ("0, 50", "90, 123", (0.0, 0.0)), ("0, 50", "-90, 0", (180.0, 180.0))] {
        let r = ok(from, to);
        assert_eq!(r.km, 10007.557, "{from}");
        assert_eq!((r.initial_bearing.unwrap(), r.final_bearing.unwrap()), bearings, "{from} {to}");
        assert!(r.notes[0].contains("Pole"));
    }
    // Over the North Pole: 0.2° of arc. The midpoint is the pole.
    let r = ok("89.9, 0", "89.9, 180");
    assert_eq!((r.km, r.initial_bearing, r.final_bearing), (22.239, Some(0.0), Some(180.0)));
    assert_eq!(r.midpoint, Some(Point { lat: 90.0, lon: 0.0 }));
}

/// 1° of arc is R × π ÷ 180 = 111.195 km, by hand, also over the 180° meridian.
#[test]
fn directions_and_date_line() {
    for (from, to, b, name) in [("0, 0", "1, 0", 0.0, "N"), ("0, 0", "0, 1", 90.0, "E"), ("0, 0", "-1, 0", 180.0, "S"), ("0, 0", "0, -1", 270.0, "W"), ("0, 179.5", "0, -179.5", 90.0, "E"), ("0, -179.5", "0, 179.5", 270.0, "W")] {
        let r = ok(from, to);
        assert_eq!((r.km, r.initial_bearing.unwrap(), r.final_bearing.unwrap()), (111.195, b, b), "{from}");
        assert_eq!(compass(b), name);
    }
    assert_eq!(ok("0, 179.5", "0, -179.5").midpoint, Some(Point { lat: 0.0, lon: 180.0 }));
    // Almost north from the west side: 0, never 360.
    assert_eq!(ok("0, 0", "50, -0.000001").initial_bearing, Some(0.0));
    assert_eq!((compass(11.24), compass(11.26), compass(348.74), compass(348.76), compass(359.99)), ("N", "NNE", "NNW", "N", "N"));
}

/// A mile is 1609.344 m, a nautical mile 1852 m and a foot 0.3048 m, all by definition.
#[test]
fn units_and_radius() {
    // A radius of 180 / π × 1.609344 km makes 1° exactly 1 mile.
    let radius = 180.0 / PI * 1.609344;
    for (unit, expected) in [("km", 1.609), ("mi", 1.0), ("nmi", 0.868976), ("m", 1609.344), ("ft", 5280.0), ("", 1.609), (" mi ", 1.0)] {
        assert_eq!(calc("0, 0", "0, 1", unit, radius).unwrap().distance, expected, "{unit}");
    }
    for unit in ["miles", "KM", "é", "zzz"] {
        assert!(calc("0, 0", "0, 1", unit, EARTH_KM).unwrap_err().contains("Use km, mi (miles)"), "{unit}");
    }
    for r in [0.999, 100_000.1, 0.0, -6371.0, f64::NAN, f64::INFINITY] {
        assert!(calc("0, 0", "0, 1", "km", r).unwrap_err().contains("from 1 to 100000"), "{r}");
    }
    assert!(calc("0, 0", "0, 1", "km", 1.0).is_ok() && calc("0, 0", "0, 1", "km", 100_000.0).is_ok());
    assert_eq!((radius_of(""), radius_of(" 3389.5 ")), (Ok(EARTH_KM), Ok(3389.5)));
    // 6,371 could be 6371 or 6.371.
    assert!(radius_of("6,371").is_err() && radius_of("é").is_err());
}

fn radius_of(s: &str) -> Result<f64, String> {
    super::radius(s)
}

/// The numbers are those of the geodesy package for this route with a radius of 6371.0088 km:
/// 108.329702° at the end and 52.368440, -41.290307 in the middle.
#[test]
fn report_text() {
    assert_eq!(
        calc("40.7128, -74.0060", "51.5074, -0.1278", "mi", EARTH_KM).unwrap().report(),
        "Distance: 3461.18 miles\nInitial bearing: 51.21° (NE)\nFinal bearing: 108.33° (ESE)\n\nAlso: 5570.23 km, 3007.684 nautical miles\nMidpoint: 52.36844° N, 41.290307° W\n\nFrom: 40.7128° N, 74.006° W\nTo: 51.5074° N, 0.1278° W"
    );
    let r = ok("0, 0", "0.0000001, 0");
    assert_eq!(r.summary(), "0.0000111195 km, initial bearing 0° (N)");
}

#[test]
fn accepted_formats() {
    let london = [51.5075, -0.127778];
    for text in [
        "51°30'27\"N 0°7'40\"W", "51°30′27″ N, 0°7′40″ W", "51º30’27”N 0º7’40”W", "51 30 27 N, 0 7 40 W", "51 30 27 N 0 7 40 W", "51:30:27N 0:07:40W", "N51°30'27\" W0°7'40\"", "N 51 30 27, W 0 7 40", "0°7'40\"W, 51°30'27\"N",
        "51°30'27\" -0°7'40\"", "51° 30' 27'' north; 0° 7' 40'' west", "51°30.45'N 0°7.66668'W", "(51.5075, -0.127778)", "51.5075 -0.127778", "51.5075\t-0.127778", "51.5075\n-0.127778", "51.5075, \u{2212}0.127778", "+51.5075 -0.127778", "51.5075;-0.127778", "51.5075° N\u{a0}0.127778° W", "51.5075n 0.127778w",
        "lat: 51.5075, lon: -0.127778", "lat=51.5075 lng=-0.127778", "Longitude -0.127778 Latitude 51.5075", "51.5075°, -0.127778°", "51.5075° -0.127778°", "51.5075N0.127778W", " 51.5075 , -.127778 ",
    ] {
        assert_eq!(read(text), Ok((london, String::new())), "{text}");
    }
    assert_eq!(read("0°30'S 0°30'W").unwrap().0, [-0.5, -0.5]);
    // The sign of -0 counts.
    assert_eq!(read("-0°30' -0°30'").unwrap().0, [-0.5, -0.5]);
    assert_eq!(read("90, 180").unwrap().0, [90.0, 180.0]);
}

/// Text that a person could mean in two ways, and does not tell which: an error that names both
/// or says how to write it.
#[test]
fn ambiguous_input_is_rejected() {
    for (text, message) in [
        // 51.5074, -0.1278 with decimal commas, or several numbers.
        ("51,5074,-0,1278", "has 4 coordinates"),
        ("40,44,55", "has 3 coordinates"),
        ("1,234.5, 7", "has 3 coordinates"),
        // 52.5 and 13, or 52 and 5°13'.
        ("52,5 13", "more than one way"),
        // 48.8566 without the longitude, or 48 and 8566.
        ("48,8566", "Use a dot for decimals"),
        // The order of GeoJSON.
        ("-122.4194, 37.7749", "longitude is first"),
        ("[151.2093, -33.8688]", "longitude is first"),
        // West in French, east in German.
        ("48.85 N, 2.35 O", "west in French"),
        // A forgotten W, or a point in the east.
        ("51.5 N, 0.12", "only one number"),
        ("51.5, 0.12 W", "only one number"),
        ("51.5 N, -0.12 W", "both a sign and a letter"),
        // 27 seconds, or south.
        ("51 30 27s, 0 7 40w", "seconds or south"),
        // East, or a power of ten.
        ("7E1, 45", "East or a power of ten"),
        ("1e-5, 0", "East or a power of ten"),
        // A sign, or something between the numbers.
        ("51.5 - 0.12", "sign or a separator"),
        ("51.5-0.12", "sign or a separator"),
        ("40-44-55 N, 73-59-11 W", "sign or a separator"),
        // 40°44'55" and 13, or 40°44' and 55°13'.
        ("40 44 55 13", "only one coordinate"),
        ("51° 30", "only one coordinate"),
        ("40.44.55 N, 73.59.11 W", "one dot"),
    ] {
        let error = read(text).unwrap_err();
        assert!(error.starts_with("from: ") && error.contains(message), "{text}: {error}");
    }
}

/// Text that is read the usual way, and the result says so.
#[test]
fn chosen_reading_is_noted() {
    for (text, expected, note) in [
        ("51,5074 -0,1278", [51.5074, -0.1278], "read as decimal commas"),
        ("51,5074, -0,1278", [51.5074, -0.1278], "read as decimal commas"),
        ("51,5074; -0,1278", [51.5074, -0.1278], "read as decimal commas"),
        ("51,5074 N, 0,1278 W", [51.5074, -0.1278], "read as decimal commas"),
        // One number, 52.13, or two.
        ("52,13", [52.0, 13.0], "latitude 52 and longitude 13"),
        // 52°13', or two numbers.
        ("52 13", [52.0, 13.0], "latitude 52 and longitude 13"),
        // Two points, or one with minutes.
        ("40 44, 73 59", [40.733333, 73.983333], "not as several points"),
        ("40 44 55, -73 59 11", [40.748611, -73.986389], "not as several points"),
        ("40:44:55, -73:59:11", [40.748611, -73.986389], "not as several points"),
        // GeoJSON order, or not.
        ("[51.5, -0.12]", [51.5, -0.12], "GeoJSON"),
        ("40.7128, 285.994", [40.7128, -74.006], "0 to 360"),
        ("10, 360", [10.0, 0.0], "0 to 360"),
    ] {
        let (point, notes) = read(text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(point, expected, "{text}");
        assert!(notes.contains(note), "{text}: {notes}");
    }
    // Both orders are possible here. The result shows the letters.
    assert!(ok("-0.1278, 51.5074", "0.5, 1").report().contains("From: 0.1278° S, 51.5074° E"));
    // Usual text has no notes.
    assert_eq!(read("52, 13").unwrap().1, "");
}

#[test]
fn other_errors() {
    for (text, message) in [
        ("", "is empty"),
        (" \n", "is empty"),
        ("London", "not looked up"),
        ("https://www.google.com/maps/@51.5,-0.12,15z", "not looked up"),
        ("é, 😀", "not looked up"),
        ("😀", "not part of a coordinate"),
        ("51.5", "only one coordinate"),
        ("40 44 55 N", "only one coordinate"),
        ("51.5 N, 48.8 N", "two latitudes"),
        ("51.5 W, 48.8 E", "two longitudes"),
        ("91, 0", "outside -90 to 90"),
        ("90.0001 N, 0 E", "outside -90 to 90"),
        ("0, -180.0001", "outside -180 to 180"),
        ("0, 360.1", "outside -180 to 180"),
        ("0 N, 200 E", "outside -180 to 180"),
        ("40 60 0 N, 73 0 0 W", "60 or more"),
        ("40.5 30 N, 73 W", "decimals before the last part"),
        ("40' 30 N, 73 W", "wrong order"),
        ("40d44m55s N, 73d59m11s W", "uses letters"),
        ("N, W", "without a number"),
        ("lat 51.5 E, lon 0.12 N", "do not match"),
        ("51.5, -0.12, 48.8, 2.3", "other point in its own field"),
        ("'", "without a number before it"),
    ] {
        let error = read(text).unwrap_err();
        assert!(error.starts_with("from") && error.contains(message), "{text}: {error}");
    }
    assert!(ok("1, 1", "2.5, 2").notes.is_empty());
    assert!(calc("1, 1", "x", "", EARTH_KM).unwrap_err().starts_with("to: "));
    // The cap, in characters.
    let long = |n: usize| format!("51.5, -0.12{}", "0".repeat(n - 11));
    assert!(read(&long(MAX_CHARS)).is_ok());
    assert!(read(&long(MAX_CHARS + 1)).unwrap_err().contains("at most 200 characters"));
    assert!(read(&"é".repeat(300_000)).unwrap_err().contains("at most 200 characters"));
}

/// Nothing panics: every text of 5 of these pieces.
#[test]
fn no_panics() {
    const PIECES: [&str; 18] = ["51", "0.12", ",", " ", "-", "N", "w", "s", "°", "'", "\"", ";", "lat", "é", "[", ".", "e", ":"];
    const THREADS: usize = 4;
    std::thread::scope(|scope| {
        for start in 0..THREADS {
            scope.spawn(move || {
                for n in (start..PIECES.len().pow(5)).step_by(THREADS) {
                    let mut rest = n;
                    let mut text = String::new();
                    for _ in 0..5 {
                        text += PIECES[rest % PIECES.len()];
                        rest /= PIECES.len();
                    }
                    let _ = parse::point("from", &text, &mut Vec::new());
                }
            });
        }
    });
}
