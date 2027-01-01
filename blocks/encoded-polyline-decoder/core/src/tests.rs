use super::*;

const GOOGLE: &str = "_p~iF~ps|U_ulLnnqC_mqNvxq`@";

fn run(input: &str) -> Result<Outcome, String> {
    calculate(&Input { input, ..Default::default() })
}
fn p6(input: &str) -> Result<Outcome, String> {
    calculate(&Input { input, precision: "6", ..Default::default() })
}
fn lon_first(input: &str) -> Result<Outcome, String> {
    calculate(&Input { input, order: "lon_lat", ..Default::default() })
}
fn escaped(input: &str, escaped: &str) -> Result<Outcome, String> {
    calculate(&Input { input, escaped, ..Default::default() })
}
fn formatted(input: &str, format: &str) -> Outcome {
    calculate(&Input { input, format, ..Default::default() }).unwrap()
}
fn output(input: &str) -> String {
    run(input).unwrap_or_else(|e| panic!("{input}: {e}")).output
}
#[track_caller]
fn fails(r: Result<Outcome, String>, part: &str) {
    let e = r.expect_err("should fail");
    assert!(e.contains(part), "{e}");
}
#[track_caller]
fn noted(r: &Outcome, part: &str) {
    assert!(r.notes.iter().any(|n| n.contains(part)), "{:?}", r.notes);
}

// ---- Known answers from outside this code ----

/// Google, Encoded Polyline Algorithm Format: the worked example.
#[test]
fn google_example_both_ways() {
    let r = run(GOOGLE).unwrap();
    assert_eq!(r.output, "38.5, -120.2\n40.7, -120.95\n43.252, -126.453");
    assert_eq!((r.action, r.point_count, r.notes.len()), ("decode", 3, 0));
    let r = run("38.5, -120.2\n40.7, -120.95\n43.252, -126.453").unwrap();
    assert_eq!((r.output.as_str(), r.action, r.notes.len()), (GOOGLE, "encode", 0));
}

/// Google's table on the same page: each row as its own polyline.
#[test]
fn google_first_point() {
    assert_eq!(output("38.5,-120.2"), "_p~iF~ps|U");
    assert_eq!(output("_p~iF~ps|U"), "38.5, -120.2");
}

/// Google, same page: -179.9832104 is encoded as `~oia@. The latitude 0 is "?".
#[test]
fn google_single_value() {
    assert_eq!(output("0, -179.9832104"), "?`~oia@");
    assert_eq!(output("?`~oia@"), "0, -179.98321");
}

/// Python polyline 2.0.5: encode(points, 6), and decode(GOOGLE, 6).
#[test]
fn precision_6() {
    let six = "_izlhA~rlgdF_{geC~ywl@_kwzCn`{nI";
    assert_eq!(p6("38.5 -120.2\n40.7 -120.95\n43.252 -126.453").unwrap().output, six);
    assert_eq!(p6(six).unwrap().output, "38.5, -120.2\n40.7, -120.95\n43.252, -126.453");
    assert_eq!(p6(GOOGLE).unwrap().output, "3.85, -12.02\n4.07, -12.095\n4.3252, -12.6453");
}

/// Python polyline 2.0.5. Halves are rounded away from zero, and differences are taken
/// after rounding.
#[test]
fn rounding_and_limits_of_the_globe() {
    assert_eq!(output("0.000005,-0.000005\n-1.5,0.000025\n-90,180\n90,-180"), "A@`~cHG~cd{Oyfsia@_gsia@~ngtcA");
    assert_eq!(output("0.000015,-0.000015\n0.000025,-0.000025\n-0.000035,0.000045"), "CBA@JO");
}

/// Python haversine 2.9.0 with its radius of 6371.0088 km.
#[test]
fn length_matches_reference() {
    assert_eq!(run(GOOGLE).unwrap().length_m, 788906.96);
    let r = run("-33.8688,151.2093\n-36.8485,174.7633").unwrap();
    assert_eq!((r.output.as_str(), r.length_m), ("~~umEca|y[b~dQokwnC", 2155901.30));
    // Across the 180° meridian
    assert_eq!(run("10,179\n11,-179").unwrap().length_m, 245311.56);
}

// ---- Result ----

#[test]
fn text_and_box() {
    let r = run(GOOGLE).unwrap();
    assert_eq!(r.text, "Decoded 3 points with precision 5, from 38.5, -120.2 to 43.252, -126.453, 788.907 km long (latitude, longitude).");
    assert_eq!(r.bounding_box, Bounds { south: 38.5, west: -126.453, north: 43.252, east: -120.2 });
    assert_eq!((r.start, r.end), (Point { lat: 38.5, lon: -120.2 }, Point { lat: 43.252, lon: -126.453 }));
}

#[test]
fn formats() {
    assert_eq!(formatted(GOOGLE, "csv").output, "latitude,longitude\n38.5,-120.2\n40.7,-120.95\n43.252,-126.453");
    let geojson = formatted(GOOGLE, "geojson").output;
    assert_eq!(geojson, r#"{"type":"LineString","coordinates":[[-120.2,38.5],[-120.95,40.7],[-126.453,43.252]]}"#);
    let gpx = formatted(GOOGLE, "gpx").output;
    assert!(gpx.contains("<trkpt lat=\"43.252\" lon=\"-126.453\"/>") && gpx.ends_with("</gpx>"), "{gpx}");
    // What comes out can go in again.
    assert_eq!(output(&geojson), GOOGLE);
    assert_eq!(output(&formatted(GOOGLE, "csv").output), GOOGLE);
    // GPX 1.1: longitudes are below 180.
    assert!(formatted(&output("0,180\n1,179"), "gpx").output.contains("lat=\"0\" lon=\"-180\""));
    let one = formatted("_p~iF~ps|U", "geojson");
    assert_eq!(one.output, r#"{"type":"Point","coordinates":[-120.2,38.5]}"#);
    noted(&one, "single point");
}

#[test]
fn box_across_the_180_meridian() {
    let b = |s| run(s).unwrap().bounding_box;
    assert_eq!(b("10,179\n11,-179"), Bounds { south: 10.0, west: 179.0, north: 11.0, east: -179.0 });
    assert_eq!(b("10,-179\n11,179"), Bounds { south: 10.0, west: 179.0, north: 11.0, east: -179.0 });
    assert_eq!(b("0,180\n0,-179"), Bounds { south: 0.0, west: -180.0, north: 0.0, east: -179.0 });
    assert_eq!(b("0,-180\n0,179"), Bounds { south: 0.0, west: 179.0, north: 0.0, east: 180.0 });
    assert_eq!(b("0,170\n0,180"), Bounds { south: 0.0, west: 170.0, north: 0.0, east: 180.0 });
    assert_eq!(b("0,0\n0,120\n0,-120\n0,0"), Bounds { south: 0.0, west: -180.0, north: 0.0, east: 180.0 });
}

#[test]
fn small_values_and_zero() {
    assert_eq!(output("0,0"), "??");
    assert_eq!(output("-0,-0.000001"), "??");
    assert_eq!(output("??"), "0, 0");
    let r = run("0,0\n0,0.00001").unwrap();
    assert!(r.text.contains("1.11 m long") && r.length_m == 1.11, "{}", r.text);
    assert_eq!(output("1e-05, 0"), "A?");
}

// ---- Backslashes ----

/// Encoded with Python polyline 2.0.5: one backslash, so only one reading has complete points.
#[test]
fn doubled_backslash_is_found() {
    let right = "52.5, 13.4\n52.49985, 13.4\n52.49985, 13.4002";
    assert_eq!(run(r"_|l_I_expA\??g@").unwrap().notes.len(), 0);
    assert_eq!(output(r"_|l_I_expA\??g@"), right);
    let r = run(r"_|l_I_expA\\??g@").unwrap();
    assert_eq!(r.output, right);
    noted(&r, "read as one");
    assert_eq!(escaped(r"_|l_I_expA\\??g@", "yes").unwrap().output, right);
    fails(escaped(r"_|l_I_expA\\??g@", "no"), "without a longitude");
    fails(escaped(r"_|l_I_expA\??g@", "yes"), "single backslash");
    assert_eq!(output("\"_|l_I_expA\\\\??g@\","), right);
}

#[test]
fn ambiguous_backslashes_that_both_decode() {
    // Two in a row can be 2 values or 1: both readings are valid, and the result says so.
    let r = run(r"_|l_I_expA\\\\").unwrap();
    assert_eq!(r.output, "52.5, 13.4\n52.49985, 13.39985");
    noted(&r, "would be 3 points from 52.5, 13.4 to 52.4997, 13.3997. If that is right, set escaped to no.");
    assert_eq!(escaped(r"_|l_I_expA\\\\", "no").unwrap().point_count, 3);
    // The other way round, the encoder warns.
    let e = run("52.5,13.4\n52.49985,13.39985\n52.4997,13.3997").unwrap();
    assert_eq!(e.output, r"_|l_I_expA\\\\");
    assert_eq!(e.escaped_output.as_deref(), Some(r"_|l_I_expA\\\\\\\\"));
    noted(&e, "set escaped to no");
}

// ---- Precision ----

#[test]
fn wrong_precision() {
    fails(run("_izlhA~rlgdF_{geC~ywl@_kwzCn`{nI"), "Set precision to 6: the first point is then 38.5, -120.2");
    noted(&p6(GOOGLE).unwrap(), "With precision 5, it would start at 38.5, -120.2");
    fails(calculate(&Input { input: GOOGLE, precision: "7", ..Default::default() }), "5 (Google) or 6");
}

/// Encoded with Python polyline 2.0.5 from (10, 179), (11, 181).
#[test]
fn longitude_past_180() {
    let r = run("_c`|@_}oca@_ibE_seK").unwrap();
    assert_eq!(r.output, "10, 179\n11, -179");
    noted(&r, "past the 180° meridian (point 2)");
}

// ---- Input with two meanings ----

#[test]
fn ambiguous_order() {
    fails(run("-120.2, 38.5"), "set order to lon_lat");
    assert_eq!(lon_first("-120.2, 38.5").unwrap().output, "_p~iF~ps|U");
    fails(lon_first("38.5, -120.2"), "set order to lat_lon");
    // Brackets could come from GeoJSON or from code.
    let r = run("[[38.5, -20.2], [40.7, -20.95]]").unwrap();
    assert_eq!(r.start.lat, 38.5);
    noted(&r, "GeoJSON have the longitude first");
    assert_eq!(lon_first("[[-120.2,38.5],[-120.95,40.7]]").unwrap().start.lat, 38.5);
}

#[test]
fn ambiguous_commas() {
    let r = run("38,5;-120,2").unwrap();
    assert_eq!(r.output, "_p~iF~ps|U");
    noted(&r, "decimal commas");
    noted(&run("51,5").unwrap(), "latitude 51, longitude 5. If a comma was meant as a decimal comma");
    fails(run("38,5, -120,2"), "4 values");
    fails(run("38,5\n-120,2"), "decimal comma");
    fails(run("38,5 -120,2"), "3 values");
    // Three digits after the mark are decimals too: a coordinate has no thousands.
    assert_eq!(run("51,507;-0,128").unwrap().start, Point { lat: 51.507, lon: -0.128 });
    assert_eq!(run("51.507, -0.128").unwrap().notes.len(), 0);
}

#[test]
fn ambiguous_lines_and_pairs() {
    fails(run("_p~iF~ps|U\n_ulLnnqC"), "each line is a separate polyline");
    // KML and OSRM write lon,lat pairs on one line.
    fails(run("38.5,-120.2 40.7,-120.95"), "values");
    fails(run("38.5,-120.2;40.7,-120.95"), "more than one number");
    fails(run("38.5,-120.2,1500"), "add a heading line");
    // Google Static Maps
    assert_eq!(output("38.5,-120.2|40.7,-120.95|43.252,-126.453"), GOOGLE);
    // HERE
    fails(run("BFoz5xJ67i1B1B7PzIhaxL7Y"), "HERE");
}

#[test]
fn ambiguous_backticks() {
    // A polyline can start with a backtick, but cannot end with one.
    assert_eq!(p6("`~oia@?").unwrap().output, "-17.998321, 0");
    let r = run("`_p~iF~ps|U_ulLnnqC_mqNvxq`@`").unwrap();
    assert_eq!(r.output.lines().count(), 3);
    noted(&r, "quotes");
    fails(run(r"`_p~iF~ps|U_ulLnnqC_mqNvxq\`@`"), "escaped backtick");
}

// ---- Forms of coordinates ----

#[test]
fn forms_of_points() {
    for text in [
        "(38.5, -120.2), (40.7, -120.95), (43.252, -126.453)",
        "(38.5,-120.2)\n(40.7,-120.95)\n(43.252,-126.453)",
        "[(38.5, -120.2), (40.7, -120.95), (43.252, -126.453)]",
        "[[38.5,-120.2],[40.7,-120.95],[43.252,-126.453]]",
        "38.5\t-120.2\r\n40.7\t-120.95\r\n\r\n43.252\t-126.453\r\n",
        "38.5, -120.2,\n40.7, -120.95,\n43.252, -126.453",
        "38.5 N, 120.2 W\n40.7 N, 120.95 W\n43.252 N, 126.453 W",
        "N38.5° W120.2°\nN40.7° W120.95°\nN43.252° W126.453°",
        "38.5° N 120.2° W\n120.95W 40.7N\n43.252n 126.453w",
        "\u{feff}38.5,\u{2212}120.2\n40.7,\u{2212}120.95\n43.252,\u{2212}126.453",
        "lat,lon\n38.5,-120.2\n40.7,-120.95\n43.252,-126.453",
        "Longitude;Latitude\n-120,2;38,5\n-120,95;40,7\n-126,453;43,252",
        "name,lat,lon,ele\n\"Camp, old\",38.5,-120.2,12\nB,40.7,-120.95,\nC,43.252,-126.453,3",
        "lat lon\n38.5 -120.2\n40.7 -120.95\n43.252 -126.453",
        "stop 1,lat,lon\nA,38.5,-120.2\nB,40.7,-120.95\nC,43.252,-126.453",
        "| id | lat | lon |\n|---|:--|---|\n| 1 | 38.5 | -120.2 |\n| 2 | 40.7 | -120.95 |\n| 3 | 43.252 | -126.453 |",
        "Lat/Lon\n38.5, -120.2\n40.7, -120.95\n43.252, -126.453",
        "My route\n38.5, -120.2\n40.7, -120.95\n43.252, -126.453",
        r#"[{"lat":38.5,"lng":-120.2},{"lat":40.7,"lng":-120.95},{"lat":43.252,"lng":-126.453}]"#,
        r#"[{"latitude":38.5,"longitude":"-120.2"},{"latitude":40.7,"longitude":-120.95},{"latitude":43.252,"longitude":-126.453}]"#,
        r#"{"type":"Feature","properties":{},"geometry":{"type":"LineString","coordinates":[[-120.2,38.5,9],[-120.95,40.7,9],[-126.453,43.252,9]]}}"#,
    ] {
        assert_eq!(output(text), GOOGLE, "{text}");
    }
    noted(&run("My route\n1.5,2.5").unwrap(), "\"My route\", has no numbers");
    noted(&run("name,lat,lon\nA,1.5,2.5").unwrap(), "other columns were left out");
}

#[test]
fn geojson() {
    let line = r#"{"type":"Feature","geometry":{"type":"LineString","coordinates":[[1,2],[3,4]]}}"#;
    let point = r#"{"type":"Feature","geometry":{"type":"Point","coordinates":[1,2]}}"#;
    let all = |parts: &[&str]| format!(r#"{{"type":"FeatureCollection","features":[{}]}}"#, parts.join(","));
    noted(&run(&all(&[line, point])).unwrap(), "1 other geometry was left out");
    fails(run(&all(&[line, line])), "2 lines");
    fails(run(&all(&[point])), "no GeoJSON LineString");
    fails(run(r#"{"type":"LineString","coordinates":[[38.5,-120.2],[40.7,-120.95]]}"#), "GeoJSON has the longitude first");
    noted(&run(r#"{"type":"LineString","coordinates":[[1,2,300],[3,4]]}"#).unwrap(), "Elevations");
    fails(run(r#"{"type":"LineString","coordinates":[[1,2],[3]]}"#), "point 2");
    fails(run(r#"{"type":"LineString","coordinates":[]}"#), "no points");
    fails(run(r#"{"overview_polyline":{"points":"_p~iF~ps|U"}}"#), "the text between its quotes");
    fails(run(r#"{"type":"LineString","coordinates":[[1,2"#), "cannot be read");
}

// ---- Mistakes ----

#[test]
fn damaged_polylines() {
    fails(run("_p~iF~ps|U_ulLnnq"), "in the middle of a value, after 1 complete point,");
    fails(run("_p~iF~ps|U_ulL"), "without a longitude");
    fails(run("_p~iF~ps|U ulL"), "character 11 is a space");
    fails(run("_p~iFé~ps"), "character 6 is 'é'");
    fails(run("_p~iF~ps|U😀"), "character 11");
    fails(run("\"points\": \"_p~iF~ps|U\""), "between the quotes");
    fails(run("~~~~~~~~~~~~~~"), "too long for a coordinate");
    fails(run("\"\""), "nothing between");
    fails(run(" \n"), "input is empty");
    fails(run("%zz"), "%7C");
    fails(run("%é"), "%7C");
    fails(p6("_izlhA~rlgdF~kwzC~kwzC~~kwzC?~~kwzC?"), "damaged");
}

#[test]
fn web_address_forms() {
    let r = run("enc:_p~iF~ps%7CU_ulLnnqC_mqNvxq%60%40").unwrap();
    assert_eq!(r.output.lines().last(), Some("43.252, -126.453"));
    assert_eq!(r.notes.len(), 2);
}

#[test]
fn wrong_coordinates() {
    fails(run("38.5"), "only one value");
    fails(run("about 38.5, -120.2"), "is not a coordinate");
    fails(run("38.5, -120.2 (camp)"), "is not a coordinate");
    fails(run("38.5,-120.2\n4o.7,-120.95"), "line 2: \"4o.7\"");
    fails(run("38.5,-120.2\n40.7,-120.95\nend of route"), "line 3");
    fails(run("lat: 38.5, lon: -120.2"), "is not a coordinate");
    fails(run("38°30'N, 120°12'W"), "decimal degrees");
    fails(run("-38.5 S, 120.2 W"), "both a sign and a letter");
    fails(run("lat 38.5 lon -120.2"), "4 values");
    fails(run("[{'lat': 38.5, 'lng': -120.2}]"), "with double quotes");
    fails(run("{lat: 38.5, lng: -120.2}"), "with double quotes");
    fails(run("38.5 N, 120.2"), "only one value has a letter");
    fails(run("38.5 N, 120.2 N"), "same direction");
    fails(run("38.5, 239.8"), "Write it as -120.2.");
    fails(run("3850000, -12020000"), "not degrees");
    fails(run("lat,lon\n38.5,-120.2,7"), "2 columns and this line has 3");
    fails(run("lat,lat2,lat,lon\n1,2,3,4"), "more than one");
    fails(run("(38.5, -120.2), (40.7, -120.95"), "closing bracket");
    fails(run("(38.5, -120.2), x (40.7, -120.95)"), "outside the brackets");
    fails(run("LINESTRING(-120.2 38.5, -120.95 40.7)"), "is not a coordinate");
    fails(run("é1é, 2"), "is not a coordinate");
    fails(run("1,,2"), "3 values");
    fails(run("1.5,"), "only one value");
}

#[test]
fn unused_settings_are_named() {
    let r = calculate(&Input { input: "1.5,2.5", format: "gpx", ..Default::default() }).unwrap();
    noted(&r, "format was not used");
    noted(&lon_first(GOOGLE).unwrap(), "order was not used");
    fails(calculate(&Input { input: GOOGLE, format: "kml", ..Default::default() }), "lines, csv, geojson, gpx");
}

#[test]
fn limits() {
    let n = MAX_POINTS;
    assert_eq!(run(&"?".repeat(2 * n)).unwrap().point_count, n);
    fails(run(&"?".repeat(2 * n + 2)), "more than 100000 points");
    assert_eq!(run(&"1.5,2\n".repeat(n)).unwrap().point_count, n);
    fails(run(&"1.5,2\n".repeat(n + 1)), "more than 100000 points");
    fails(run(&"(1.5,2)".repeat(n + 1)), "more than 100000 points");
    fails(run(&"?".repeat(MAX_BYTES + 1)), "too long");
}
