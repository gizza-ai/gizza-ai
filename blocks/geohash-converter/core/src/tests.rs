use crate::{convert, Converted, Coordinates, Input, Outcome, MAX_BYTES, MAX_PLACES, MAX_RELATED};

fn run(locations: &str, precision: &str, order: &str, related: &str) -> Result<Outcome, String> {
    convert(&Input { locations, precision, order, related })
}

fn one(locations: &str, precision: &str) -> Converted {
    let mut o = run(locations, precision, "", "all").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(o.count, 1, "{locations}");
    o.results.remove(0).converted.expect(locations)
}

fn hash(locations: &str, precision: &str) -> String {
    one(locations, precision).geohash
}

fn error(locations: &str) -> String {
    run(locations, "", "", "").expect_err(locations)
}

/// The coordinates as read, and the notes on them.
fn reading(locations: &str) -> ((f64, f64), String) {
    let o = run(locations, "", "", "none").unwrap_or_else(|e| panic!("{e}"));
    let p = o.results[0].converted.as_ref().and_then(|c| c.location).expect(locations);
    ((p.latitude, p.longitude), o.results[0].notes.join(" "))
}

fn at(latitude: f64, longitude: f64) -> Coordinates {
    Coordinates { latitude, longitude }
}

/// Wikipedia, "Geohash": 57.64911, 10.40744 is u4pruydqqvj; ezs42 is 42.605, -5.603 with an
/// error of 0.022 in both.
#[test]
fn published_examples() {
    assert_eq!(hash("57.64911, 10.40744", "11"), "u4pruydqqvj");
    let c = one("ezs42", "");
    assert_eq!(c.center, at(42.605, -5.603));
    assert_eq!((c.latitude_error, c.longitude_error), (0.02197265625, 0.02197265625));
    assert_eq!(c.action, "decoded");
}

/// movable-type.co.uk/scripts/geohash.html: the cells around Pomerol (ezzz), the cell dr5.ru6.j6v
/// for 40.74879, -73.98547. dcode.fr/geohash-coordinates: dc0de is 6.08642578125, -55.39306640625.
#[test]
fn published_on_other_sites() {
    let n = one("ezzz", "").neighbors.unwrap();
    let mut all: Vec<String> = [n.n, n.ne, n.e, n.se, n.s, n.sw, n.w, n.nw].into_iter().flatten().collect();
    all.sort();
    assert_eq!(all, ["ezzw", "ezzx", "ezzy", "gbp8", "gbpb", "spbn", "spbp", "u000"]);
    assert_eq!(hash("40.74879, -73.98547", "9"), "dr5ru6j6v");
    assert_eq!(one("dc0de", "").center, at(6.086, -55.393));
}

/// geohash.encode of python-geohash 0.9.2, run for this test. pygeohash 3.6.0 gives the same.
#[test]
fn encodes_like_python_geohash() {
    for (place, precision, expected) in [
        ("37.77, -122.42", "8", "9q8yy7b6"),
        ("37.77, -122.42", "12", "9q8yy7b6pnrf"),
        ("-33.8688, 151.2093", "12", "r3gx2f77bn44"),
        ("48.85837, 2.294481", "12", "u09tunqu9k31"),
        ("0, 0", "12", "s00000000000"),
        ("-0.000000001, -0.000000001", "12", "7zzzzzzzzzzz"),
        ("45, -45", "5", "g0000"),
        ("-90, -180", "5", "00000"),
        ("-90, 0", "5", "h0000"),
        ("90, 0", "8", "upbpbpbp"),
        ("0, 180", "5", "80000"),
        ("90, 180", "12", "bpbpbpbpbpbp"),
    ] {
        assert_eq!(hash(place, precision), expected, "{place}");
    }
}

/// geohash.bbox of python-geohash 0.9.2, run for this test. Beyond 10 decimals the corners are
/// rounded up.
#[test]
fn decodes_like_python_geohash() {
    for (text, south, west, north, east) in [
        ("ezs42", 42.5830078125, -5.625, 42.626953125, -5.5810546875),
        ("s", 0.0, 0.0, 45.0, 45.0),
        ("7", -45.0, -45.0, 0.0, 0.0),
        ("00", -90.0, -180.0, -84.375, -168.75),
        ("dr5rsj", 40.7208251953125, -74.00390625, 40.726318359375, -73.992919921875),
        ("9q8yyk8y", 37.77477264404297, -122.41962432861328, 37.77494430541992, -122.41928100585938),
        ("u4pruydqqvj8", 57.649109959602356, 10.407439693808556, 57.64911012724042, 10.407440029084682),
    ] {
        let c = one(text, "");
        for (mine, reference) in [(c.south_west.latitude, south), (c.south_west.longitude, west), (c.north_east.latitude, north), (c.north_east.longitude, east)] {
            assert!((0.0..1.01e-10).contains(&(mine - reference + 1e-13)), "{text}: {mine} {reference}");
        }
    }
}

/// geohash.neighbors of python-geohash 0.9.2; the directions are from pygeohash's get_adjacent.
#[test]
fn neighbors_like_the_libraries() {
    let n = one("u4pruydqqvj", "").neighbors.unwrap();
    let text = [n.n, n.ne, n.e, n.se, n.s, n.sw, n.w, n.nw].map(|x| x.unwrap_or_default()).join(" ");
    assert_eq!(text, "u4pruydqqvm u4pruydqqvq u4pruydqqvn u4pruydqquy u4pruydqquv u4pruydqquu u4pruydqqvh u4pruydqqvk");
    // Across 180°, and none below the south pole.
    let n = one("00", "").neighbors.unwrap();
    assert_eq!([&n.n, &n.ne, &n.e, &n.w, &n.nw].map(|x| x.as_deref().unwrap()), ["01", "03", "02", "pb", "pc"]);
    assert_eq!((n.s, n.se, n.sw), (None, None, None));
    let n = one("8", "").neighbors.unwrap();
    assert_eq!((n.w.as_deref(), n.nw.as_deref(), n.sw.as_deref()), (Some("x"), Some("z"), Some("r")));
}

/// The distance from the equator to a pole on WGS84 is 10001.966 km, and a degree of longitude at
/// the equator is 111.3195 km, at 60° 55.800 km (Wikipedia, "Meridian arc" and "Longitude").
#[test]
fn sizes_in_meters() {
    let quarter = crate::cell::north_south(0.0, 90.0);
    assert!((quarter - 10_001_966.0).abs() < 50.0, "{quarter}");
    assert!((crate::cell::east_west(0.0, 1.0) - 111_319.5).abs() < 0.1);
    assert!((crate::cell::east_west(60.0, 1.0) - 55_800.0).abs() < 1.0);
    // The table on movable-type.co.uk: 4.89 x 4.89 km at 5 and 37.2 x 18.6 mm at 12 characters,
    // at the equator. North-south is a little less there, as the earth is flattened.
    let c = one("s0000", "");
    assert_eq!((c.width_m, c.height_m), (4890.0, 4860.0));
    let c = one("s00000000000", "");
    assert_eq!((c.width_m, c.height_m), (0.0373, 0.0185));
}

/// An edge belongs to the cell north and east of it, also with many decimals.
#[test]
fn edges() {
    assert_eq!(hash("42.5830078125, -5.625", "5"), "ezs42");
    // python-geohash: the neighbors south (ezs40) and west (ezefr) of ezs42.
    assert_eq!(hash("42.58300781249999999999999, -5.625", "5"), "ezs40");
    assert_eq!(hash("42.5830078125, -5.6250000000000000000000000001", "5"), "ezefr");
    for text in ["u4pruydqqvj8", "7zzzzzzzzzzz", "00", "bpbpb", "ezs42"] {
        let c = one(text, "");
        let corner = format!("{:.10}, {:.10}", c.south_west.latitude, c.south_west.longitude);
        assert_eq!(hash(&corner, &text.len().to_string()), text);
        let center = format!("{}, {}", c.center.latitude, c.center.longitude);
        assert_eq!(hash(&center, &text.len().to_string()), text);
    }
}

#[test]
fn parent_and_children() {
    let c = one("EZS42", "");
    assert_eq!((c.geohash.as_str(), c.parent.as_deref()), ("ezs42", Some("ezs4")));
    let children = c.children.unwrap();
    assert_eq!((children.len(), children[0].as_str(), children[10].as_str(), children[31].as_str()), (32, "ezs420", "ezs42b", "ezs42z"));
    assert_eq!(one("s", "").parent, None);
}

#[test]
fn ways_to_write_coordinates() {
    for text in [
        "57.64911, 10.40744", "57.64911 10.40744", "57.64911\t10.40744", "57.64911; 10.40744", "(57.64911, 10.40744)", "+57.64911 +10.40744", "57.64911° 10.40744°",
        "N57.64911 E10.40744", "57.64911N,10.40744E", "10.40744 E, 57.64911 N", "lat: 57.64911, lon: 10.40744", "{\"lng\": 10.40744, \"lat\": 57.64911}", "geo:57.64911,10.40744;u=35",
        "latitude,longitude\n57.64911,10.40744", "5.764911e1, 1.040744e+1",
    ] {
        assert_eq!(reading(text), ((57.64911, 10.40744), String::new()), "{text}");
    }
    for text in ["33°51'24\"S 151°12'54\"E", "33° 51′ 24″ S, 151° 12′ 54″ E", "33:51:24 S 151:12:54 E", "-33°51'24\", 151°12'54\"", "33°51.4' S 151°12.9' E"] {
        assert_eq!(reading(text).0, (-33.856666666667, 151.215), "{text}");
    }
    assert_eq!(reading("\u{2212}0, -0.0").0, (0.0, 0.0));
    let o = run("10.40744, 57.64911\n57.64911 N 10.40744 E\ngeo:57.64911,10.40744", "", "lon_lat", "").unwrap();
    assert!(o.results.iter().all(|r| r.converted.as_ref().unwrap().geohash == "u4pruydqq"));
    let o = run("lon,lat\n10.40744,57.64911", "", "", "").unwrap();
    assert_eq!((o.order, o.results[0].line, o.results[0].converted.as_ref().unwrap().geohash.as_str()), ("lon_lat", 2, "u4pruydqq"));
    assert!(o.notes[0].contains("header"));
}

/// Input that a person could mean in two ways: read with a note, or refused with advice.
#[test]
fn input_with_two_readings() {
    for (text, place, note) in [
        ("52,13", (52.0, 13.0), "not as one number"),
        ("52 13", (52.0, 13.0), "or as geohashes"),
        ("51N 0W", (51.0, 0.0), "not as geohashes"),
        ("57,64911 10,40744", (57.64911, 10.40744), "decimal commas"),
        ("48,8566;2,3522", (48.8566, 2.3522), "decimal commas"),
        ("40 45, 73 30", (40.75, 73.5), "degrees, minutes and seconds"),
        ("[10.40744, 57.64911]", (10.40744, 57.64911), "GeoJSON"),
        ("57.6, 190", (57.6, -170.0), "around the globe, as -170"),
        ("57.6, 180", (57.6, 180.0), "same line as -180"),
        ("90, 10", (90.0, 10.0), "pole"),
    ] {
        let (found, notes) = reading(text);
        assert_eq!(found, place, "{text}");
        assert!(notes.contains(note), "{text}: {notes}");
    }
    for (text, geohash, note) in [("57", "57", "not as a latitude"), ("51n", "51n", "not as a latitude"), ("Denver", "denver", "not as a name"), ("bern", "bern", "not as a name")] {
        let o = run(text, "", "", "").unwrap();
        assert_eq!(o.results[0].converted.as_ref().unwrap().geohash, geohash);
        assert!(o.results[0].notes[0].contains(note), "{text}");
    }
    for (text, advice) in [
        ("-122.42, 37.77", "set order to lon_lat"),
        ("9e1, 1e2", "two geohashes, or two numbers"),
        ("51.5E1 2", "latitude is outside"),
        ("52,5 13", "not clear which numbers belong together"),
        ("57,64911,10,40744", "too many commas"),
        ("1,500", "no thousands separators"),
        ("37.77-122.42", "sign or a separator"),
        ("57.6 - 10.4", "sign or a separator"),
        ("57.6 N, 10.4", "only one number has a direction"),
        ("10.4 O, 57.6 N", "Write W or E"),
        ("33 51 24 s 151 12 54 e", "seconds or south"),
        ("57.6", "only one number"),
        ("-10.4 W, 57.6 N", "both a sign and a letter"),
        ("10.4 N, 57.6 N", "same axis"),
        ("lat 57.6", "use both labels"),
        ("57°70' 10°10'", "below 60"),
        ("57.6,10.4,120", "too many commas"),
        ("57.6 N, 190 E", "longitude is outside"),
    ] {
        assert!(error(text).contains(advice), "{text}: {}", error(text));
    }
}

#[test]
fn bad_geohashes() {
    for letter in ["a", "i", "l", "o"] {
        assert!(error(&format!("dr5{letter}")).contains(&format!("'{letter}' is not in the geohash alphabet")));
    }
    assert!(error("u4pruydqqvj8x").contains("at most 12 characters here, and this has 13"));
    assert!(error("New York").contains("in York, 'o'"));
    assert!(error("Zürich").contains("not looked up"));
    assert!(error("dr5-ru6").contains("only digits and letters"));
    for text in ["°", "é", "日本, 語", "geo:", "GEO", "geoé", "geohash.org/", "{}", "'", "\"", "-", ".", "1.2.3, 4", ".e5", "1e999999, 2", "5e-400, 1e-400", "\u{feff}x\u{200b}"] {
        // No panic. A few of these are refused and a few are geohashes.
        let _ = run(text, "", "", "");
    }
}

#[test]
fn lists() {
    let o = run("57.64911, 10.40744\n\n  ezs42 9q8yy \ndr5l\n[\"u4pru\", 'S']\r\n51.5,-0.12; 48.8,2.3", "5", "", "").unwrap();
    let found: Vec<(usize, &str)> = o.results.iter().map(|r| (r.line, r.converted.as_ref().map_or("", |c| c.geohash.as_str()))).collect();
    assert_eq!(found, [(1, "u4pru"), (3, "ezs42"), (3, "9q8yy"), (4, ""), (5, "u4pru"), (5, "s"), (6, "gcpuv"), (6, "u09ts")]);
    assert_eq!((o.count, o.error_count), (8, 1));
    assert!(o.results.iter().all(|r| r.converted.as_ref().map_or(true, |c| c.neighbors.is_none() && c.children.is_none())));
    assert!(error("57.64911\n10.40744").starts_with("None of the 2 places could be read. The first is line 1, \"57.64911\": that is only one number"));
    let o = run("ezs42\nu4pru", "", "", "neighbors").unwrap();
    assert!(o.results.iter().all(|r| r.converted.as_ref().is_some_and(|c| c.neighbors.is_some() && c.children.is_none())));
}

#[test]
fn notes_for_the_whole_list() {
    let o = run("ezzz", "", "", "").unwrap();
    assert!(o.notes[0].contains("ezzz and its neighbor gbpb"), "{:?}", o.notes);
    assert!(run("ezs42", "", "", "").unwrap().notes.is_empty());
    assert!(run("ezs42", "5", "", "").unwrap().notes[0].contains("precision only applies"));
    assert!(run("ezs42\n57.6, 10.4", "5", "", "").unwrap().notes.is_empty());
}

#[test]
fn limits_and_options() {
    let list = |n: usize| "u4pruydqqvj\n".repeat(n);
    assert_eq!(run(&list(MAX_PLACES), "", "", "").unwrap().count, MAX_PLACES);
    assert!(error(&list(MAX_PLACES + 1)).contains("more than 5000 places"));
    assert!(error(&"b ".repeat(200_000)).contains("more than 5000 places"));
    assert!(error(&"b;".repeat(200_000)).contains("more than 5000 places"));
    assert_eq!(run(&list(MAX_RELATED), "", "", "all").unwrap().count, MAX_RELATED);
    assert!(run(&list(MAX_RELATED + 1), "", "", "neighbors").unwrap_err().contains("at most 500"));
    assert!(error(&"x".repeat(MAX_BYTES + 1)).contains("at most 500000 bytes"));
    assert!(error(&format!("57.6, 10.{}", "4".repeat(300))).contains("at most 200 characters"));
    assert!(error(" \n ").contains("locations is empty"));
    for (precision, order, related, name) in [("0", "", "", "precision"), ("13", "", "", "precision"), ("", "xy", "", "order"), ("", "", "yes", "related")] {
        assert!(run("0, 0", precision, order, related).unwrap_err().starts_with(&format!("{name} must be one of")));
    }
}

#[test]
fn report_for_one_and_for_many() {
    let text = run("57.64911, 10.40744", "11", "", "").unwrap().report();
    assert!(text.starts_with("Geohash: u4pruydqqvj\nCoordinates read as: 57.64911° N, 10.40744° E\n\nCell (latitude, longitude)\nCenter: 57.6491106, 10.4074397\n"), "{text}");
    assert!(!text.contains("00000000001"), "{text}");
    let text = run("57.64911, 10.40744\n52 13\n52 13\ndr5l", "5", "", "").unwrap().report();
    assert!(text.contains("\n\"57.64911, 10.40744\",u4pru,57.634,10.393,57.6123046875,10.37109375,57.65625,10.4150390625\n"), "{text}");
    assert!(text.contains("Lines 2, 3: Read as latitude 52"), "{text}");
    assert!(text.contains("Line 4, \"dr5l\": 'l' is not"), "{text}");
}

/// The notation of PROJ and GDAL; the same place as with the signs.
#[test]
fn degrees_with_the_letters_d_m_s() {
    let want = hash("57°38'57\"N 10°24'27\"E", "");
    for text in ["57d38m57s N 10d24m27s E", "57d38m57sN 10d24m27sE", "57d38m57sN, 10d24m27sE", "57D38M57SN 10D24M27SE", "10d24m27sE 57d38m57sN"] {
        assert_eq!(hash(text, ""), want, "{text}");
    }
    assert_eq!(hash("57d38m57.0sN 10d24m27.0sE", ""), want);
    assert_eq!(hash("57d38mN 10d24mE", ""), hash("57°38'N 10°24'E", ""));
    // On its own it stays a geohash, with a note.
    let o = run("57d38m57s", "", "", "").unwrap();
    assert!(format!("{o:?}").contains("not as degrees, minutes and seconds"));
}

#[test]
fn x_and_y_above_a_table() {
    let (xy, lon) = (run("x,y\n10.4,57.6", "", "", "").unwrap(), run("lon,lat\n10.4,57.6", "", "", "").unwrap());
    assert_eq!(format!("{:?}", xy.results), format!("{:?}", lon.results));
    assert_eq!(run("y,x\n57.6,10.4", "", "", "").unwrap().results.len(), 1);
    assert_eq!(run("x,y", "", "", "").unwrap().results.len(), 2);
}
