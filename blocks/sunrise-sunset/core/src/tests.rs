use super::*;

/// 2026-12-25 18:30 UTC
const NOW: i64 = 1_798_223_400;

fn try_sun(latitude: &str, longitude: &str, date: &str, time_zone: &str) -> Result<Sun, String> {
    calculate(&Input { latitude, longitude, date, time_zone, days: None }, Some(NOW))
}

fn sun(latitude: &str, longitude: &str, date: &str, time_zone: &str) -> Sun {
    try_sun(latitude, longitude, date, time_zone).unwrap_or_else(|e| panic!("{latitude} {longitude} {date} {time_zone}: {e}"))
}

fn error(latitude: &str, longitude: &str, date: &str, time_zone: &str) -> String {
    try_sun(latitude, longitude, date, time_zone).expect_err(&format!("{latitude} {longitude} {date} {time_zone}"))
}

fn minutes(clock: &str) -> i64 {
    let (h, m) = clock.split_at(2);
    h.parse::<i64>().unwrap() * 60 + m.trim_start_matches(':').parse::<i64>().unwrap()
}

/// `found` is on `date`, within a minute of the time "0720" or "07:20". Sources differ by a
/// minute where the seconds are close to 30. Without digits, there must be no time.
fn check(found: &Option<String>, date: &str, expected: &str, what: &str) {
    if !expected.contains(|c: char| c.is_ascii_digit()) {
        assert_eq!(*found, None, "{date} {what}");
        return;
    }
    let found = found.as_deref().unwrap_or_else(|| panic!("{date} {what}: no time, expected {expected}"));
    let (day, time) = found.split_once('T').unwrap();
    assert_eq!(day, date, "{what}");
    let off = minutes(time.get(..5).unwrap()) - minutes(expected);
    assert!(off.abs() <= 1, "{date} {what}: {found}, expected {expected}");
}

/// The first of each month: sunrise and sunset, then begin and end of civil, nautical and
/// astronomical twilight. ---- the Sun is down all day, **** up all day, //// no such time.
/// Source: US Naval Observatory, https://aa.usno.navy.mil/data/RS_OneYear, read 2026-12-25.
const NEW_YORK: &str = "\
    01 0720 1640 0649 1710 0615 1745 0542 1818
    02 0706 1714 0637 1743 0604 1815 0532 1848
    03 0630 1747 0602 1815 0531 1847 0459 1918
    04 0540 1821 0512 1849 0439 1921 0406 1955
    05 0455 1852 0425 1922 0349 1959 0310 2038
    06 0427 1921 0354 1954 0313 2035 0226 2123
    07 0429 1931 0355 2004 0313 2047 0223 2136
    08 0453 1911 0422 1942 0344 2020 0302 2101
    09 0523 1828 0455 1856 0421 1930 0346 2004
    10 0553 1738 0525 1805 0454 1837 0422 1909
    11 0627 1652 0558 1721 0526 1753 0454 1825
    12 0701 1629 0630 1700 0556 1734 0523 1807";
/// The same for 69.65 N, 18.96 E. September is left out: the table has only one of the two
/// times of nautical twilight for it.
const TROMSO: &str = "\
    01 ---- ---- 0927 1409 0746 1549 0629 1707
    02 0924 1433 0801 1555 0645 1712 0535 1822
    03 0710 1644 0609 1746 0500 1855 0347 2009
    04 0449 1850 0344 1955 0211 2131 //// ////
    05 0221 2106 //// //// //// //// //// ////
    06 **** **** //// //// //// //// //// ////
    07 **** **** //// //// //// //// //// ////
    08 0121 2213 //// //// //// //// //// ////
    10 0559 1707 0459 1806 0347 1918 0222 2041
    11 0810 1444 0658 1556 0545 1709 0436 1818
    12 ---- ---- 0849 1416 0716 1549 0601 1705";

#[test]
fn naval_observatory_year_tables() {
    for (lat, lon, zone, table) in [("40.71", "-74.01", "-05:00", NEW_YORK), ("69.65", "18.96", "+01:00", TROMSO)] {
        for line in table.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let date = format!("2026-{}-01", words[0]);
            let s = sun(lat, lon, &date, zone);
            let twilights = [&s.civil_twilight, &s.nautical_twilight, &s.astronomical_twilight];
            check(&s.sunrise, &date, words[1], "sunrise");
            check(&s.sunset, &date, words[2], "sunset");
            for (i, t) in twilights.into_iter().enumerate() {
                check(&t.dawn, &date, words[3 + 2 * i], "dawn");
                check(&t.dusk, &date, words[4 + 2 * i], "dusk");
                assert_eq!(t.status, if words[3 + 2 * i] == "////" { "all_night" } else { "normal" }, "{date}");
            }
            let status = match words[1] {
                "----" => "down_all_day",
                "****" => "up_all_day",
                _ => "rises_and_sets",
            };
            assert_eq!(s.sun_status, status, "{date}");
        }
    }
}

/// Begin civil twilight, sunrise, upper transit, sunset, end civil twilight.
/// Source: US Naval Observatory, https://aa.usno.navy.mil/api/rstt/oneday, read 2026-12-25.
#[test]
fn naval_observatory_single_days() {
    for (lat, lon, date, zone, times) in [
        ("51.5", "-0.13", "2026-06-21", "+01:00", "03:55 04:43 13:02 21:21 22:09"),
        ("-33.87", "151.21", "2024-02-29", "+11:00", "06:17 06:42 13:08 19:33 19:58"),
        ("0", "0", "2026-03-20", "+00:00", "05:44 06:04 12:07 18:11 18:31"),
        ("40.71", "-74.01", "1850-07-04", "-05:00", "03:56 04:30 12:00 19:30 20:03"),
        ("35.68", "139.69", "2100-12-31", "+09:00", "06:22 06:50 11:44 16:37 17:06"),
        ("-54.8", "-68.3", "2026-12-21", "-03:00", "03:54 04:51 13:31 22:11 23:09"),
        ("1.87", "-157.4", "2026-06-21", "+14:00", "06:02 06:24 12:31 18:38 19:01"),
        ("27.7", "85.32", "2026-06-21", "+05:45", "04:42 05:09 12:05 19:02 19:29"),
        // Tromsø: "Object continuously below the Horizon", with civil twilight.
        ("69.65", "18.96", "2026-12-21", "+01:00", "09:31 - 11:42 - 13:53"),
    ] {
        let s = sun(lat, lon, date, zone);
        let t: Vec<&str> = times.split(' ').collect();
        let found = [&s.civil_twilight.dawn, &s.sunrise, &Some(s.solar_noon.clone()), &s.sunset, &s.civil_twilight.dusk];
        for (i, found) in found.into_iter().enumerate() {
            check(found, date, t[i], &format!("{lat} {lon} number {i}"));
        }
        assert!(!s.notes.iter().any(|n| n.contains("away from the solar time")), "{:?}", s.notes);
    }
}

/// Source: the example response in the documentation of https://sunrise-sunset.org/api, read
/// 2026-12-25: Málaga, sunrise 08:29:18, sunset 18:25:09, solar noon 13:26:44, 35,751 s of day.
#[test]
fn published_example_malaga() {
    let s = sun("36.7202", "-4.4203", "2026-01-15", "Europe/Madrid");
    assert_eq!(s.sunrise.as_deref(), Some("2026-01-15T08:29+01:00"));
    assert_eq!(s.sunset.as_deref(), Some("2026-01-15T18:25+01:00"));
    assert_eq!(s.solar_noon, "2026-01-15T13:27+01:00");
    assert_eq!((s.day_length.as_str(), s.day_length_minutes), ("09:56", 596));
}

/// Azimuth of sunrise and sunset, and altitude at solar noon with refraction.
/// Source: main.js of the NOAA Solar Calculator, https://gml.noaa.gov/grad/solcalc/, run in Node.
#[test]
fn noaa_directions() {
    for (lat, lon, date, zone, rise, set, noon) in [
        ("51.5", "-0.13", "2026-06-21", "+01:00", 48.906, 311.093, 61.947),
        ("-33.87", "151.21", "2026-12-21", "+11:00", 119.260, 240.736, 79.568),
        ("-0.18", "-78.47", "2026-03-20", "-05:00", 90.057, 270.142, 89.772),
        ("64.15", "-21.94", "2026-02-01", "+00:00", 129.944, 230.297, 8.954),
    ] {
        let s = sun(lat, lon, date, zone);
        assert_eq!(s.sunrise_azimuth_degrees, Some(f64::round(rise)), "{lat}");
        assert_eq!(s.sunset_azimuth_degrees, Some(f64::round(set)), "{lat}");
        assert_eq!(s.solar_noon_altitude_degrees, round(noon, 1), "{lat}");
    }
    assert_eq!(sun("69.65", "18.96", "2026-12-21", "+01:00").solar_noon_altitude_degrees, -3.0);
}

/// Clock changes: 2026-03-29 in London (01:00 UTC) and the skipped date in Samoa are facts of
/// the IANA time zone database.
#[test]
fn clock_changes_and_skipped_dates() {
    let s = sun("51.5", "-0.13", "2026-03-28", "Europe/London");
    assert!(s.sunrise.unwrap().ends_with("+00:00"));
    let s = sun("51.5", "-0.13", "2026-03-29", "Europe/London");
    assert!(s.sunrise.unwrap().ends_with("+01:00"));
    assert!(error("-13.83", "-171.77", "2011-12-30", "Pacific/Apia").contains("skipped"));
    let i = Input { latitude: "-13.83", longitude: "-171.77", date: "2011-12-29", time_zone: "Pacific/Apia", days: Some(3.0) };
    let s = calculate(&i, None).unwrap();
    let dates: Vec<&str> = s.table.iter().map(|r| r.date.as_str()).collect();
    assert_eq!(dates, ["2011-12-29", "2011-12-31"]);
    assert!(s.notes.iter().any(|n| n.contains("2011-12-30 did not exist")));
}

/// Reykjavik in June: USNO has sunset at 00:04 and sunrise at 02:55.
#[test]
fn times_on_another_date() {
    let s = sun("64.15", "-21.94", "2026-06-21", "UTC");
    assert_eq!(s.sunrise.as_deref(), Some("2026-06-21T02:55+00:00"));
    assert_eq!(s.sunset.as_deref(), Some("2026-06-22T00:04+00:00"));
    assert_eq!(s.day_length, "21:09");
    assert!(s.report().contains("Sunset: 00:04 (Mon 2026-06-22)"), "{}", s.report());
    let s = sun("-33.87", "151.21", "2026-06-21", "");
    assert_eq!((s.sunrise.unwrap().as_str(), s.sunset.unwrap().as_str()), ("2026-06-20T21:00+00:00", "2026-06-21T06:54+00:00"));
}

/// USNO, Tromsø 2026: the last sunset is on 17 May and the first on 25 July; the last rise of
/// the year is on 27 November and the first one on 15 January.
#[test]
fn start_and_end_of_polar_day_and_night() {
    let status = |date| sun("69.65", "18.96", date, "+01:00").sun_status;
    for (date, expected) in [
        ("2026-05-17", "rises_and_sets"), ("2026-05-18", "rises_only"), ("2026-05-19", "up_all_day"),
        ("2026-07-24", "up_all_day"), ("2026-07-25", "sets_only"), ("2026-07-26", "rises_and_sets"),
        ("2026-11-27", "rises_and_sets"), ("2026-11-28", "down_all_day"),
        ("2026-01-14", "down_all_day"), ("2026-01-15", "rises_and_sets"),
    ] {
        assert_eq!(status(date), expected, "{date}");
    }
    let day = sun("69.65", "18.96", "2026-06-21", "+01:00");
    assert_eq!((day.day_length.as_str(), day.day_length_minutes), ("24:00", 1440));
    assert!(day.report().starts_with("The Sun is up all day (midnight sun)"));
    let night = sun("69.65", "18.96", "2026-12-21", "+01:00");
    assert_eq!((night.day_length.as_str(), night.sunrise, night.sunset), ("00:00", None, None));
    // The South Pole and the North Pole in June.
    assert_eq!(sun("-90", "0", "2026-06-21", "UTC").sun_status, "down_all_day");
    assert_eq!(sun("-90", "0", "2026-06-21", "UTC").astronomical_twilight.status, "none");
    let pole = sun("90", "0", "2026-06-21", "UTC");
    assert_eq!(pole.sun_status, "up_all_day");
    assert!(pole.notes.iter().any(|n| n.contains("close to a pole")));
    // Close to the change, the time is uncertain.
    assert!(sun("69.65", "18.96", "2026-07-25", "+01:00").notes.iter().any(|n| n.contains("flat angle")));
}

#[test]
fn table_of_a_year() {
    let input = Input { latitude: "40.71", longitude: "-74.01", date: "2024-01-01", time_zone: "-5", days: Some(366.0) };
    let s = calculate(&input, None).unwrap();
    assert_eq!(s.table.len(), 366);
    assert_eq!((s.table[59].date.as_str(), s.table[365].date.as_str()), ("2024-02-29", "2024-12-31"));
    assert!(s.report().contains("\nThu 2024-02-29  "));
    for days in [0.0, -1.0, 1.5, 367.0, 1e300, f64::NAN, f64::INFINITY] {
        assert!(calculate(&Input { days: Some(days), ..input }, None).unwrap_err().contains("from 1 to 366"), "{days}");
    }
    assert!(sun("40.71", "-74.01", "2026-01-01", "-5").table.is_empty());
}

/// What could be meant in two ways is an error, or a note says how it was read.
#[test]
fn input_with_two_readings() {
    let refused = |lat, lon, date, zone, text: &str| {
        let e = error(lat, lon, date, zone);
        assert!(e.contains(text), "{lat} {lon} {date} {zone}: {e}");
    };
    let noted = |lat, lon, date, zone, text: &str| {
        let s = sun(lat, lon, date, zone);
        assert!(s.notes.iter().any(|n| n.contains(text)), "{lat} {lon} {date} {zone}: {:?}", s.notes);
        s
    };
    let (lat, lon, day) = ("51.5", "-0.13", "2026-06-21");
    refused(lat, lon, "03/04/2026", "UTC", "2026-03-04 (month first) or 2026-04-03 (day first)");
    refused(lat, lon, "01-02-03", "UTC", "no year with four digits");
    refused(lat, lon, "2026-06-21 05:00", "UTC", "Enter only the date");
    refused(lat, lon, "Monday 2026-06-21", "UTC", "is a Sunday");
    refused(lat, lon, day, "EST", "abbreviation");
    refused(lat, lon, day, "5", "sign is missing");
    refused(lat, lon, day, "Paris", "Europe/Paris");
    refused("51.5, -0.13", "-0.13", day, "UTC", "more than one number");
    refused("1,234.5", "0", day, "UTC", "more than one number");
    refused("51.30.27", "0", day, "UTC", "more than one dot");
    refused("-33.87 S", "151", day, "UTC", "both a sign and a direction");
    refused("51 30 27s", "0", day, "UTC", "seconds or south");
    refused("51.5 30", "0", day, "UTC", "several ways");
    refused("51", "2.35 O", day, "UTC", "west in French");
    refused("51", "7E1", day, "UTC", "power of ten");
    refused("0.13 W", "51.5 N", day, "UTC", "swapped");
    refused("151.21", "-33.87", day, "UTC", "swapped");
    assert_eq!(noted("51,5074", lon, day, "UTC", "decimal comma").latitude, 51.5074);
    assert_eq!(noted("51 30", lon, day, "UTC", "degrees and minutes").latitude, 51.5);
    assert_eq!(noted("40.71", "285.99", day, "-4", "from 0 to 360").longitude, -74.01);
    noted(lat, lon, day, "", "all times are in UTC");
    noted(lat, lon, "20260621", "UTC", "read as year, month and day: 2026-06-21");
    noted("40.71", "-74.01", day, "Etc/GMT+5", "sign is reversed");
    // New York without the minus sign
    noted("40.71", "74.01", day, "America/New_York", "9 hours away from the solar time");
}

#[test]
fn accepted_forms() {
    for (text, value) in [
        ("51.5", 51.5), ("+51.5", 51.5), ("51.5 N", 51.5), ("N 51.5", 51.5), ("51.5°", 51.5), ("51°30'N", 51.5),
        ("51° 30′ 0″ S", -51.5), ("51°30'00\"S", -51.5), ("51°30''", f64::NAN), ("51:30:00", 51.5), ("−51.5", -51.5),
        ("５１.５", 51.5), ("-0°30'", -0.5), (".5", 0.5), ("0", 0.0), ("-0", 0.0), ("90", 90.0), ("51 south", -51.0),
    ] {
        match try_sun(text, "0", "2026-03-20", "UTC") {
            Ok(s) => assert!(s.latitude == value && !s.latitude.is_sign_negative() | (value < 0.0), "{text}: {}", s.latitude),
            Err(e) => assert!(value.is_nan(), "{text}: {e}"),
        }
    }
    assert_eq!(sun("0", "0.1278W", "2026-03-20", "UTC").longitude, -0.1278);
    assert_eq!(sun("0", "-180", "2026-03-20", "-12").longitude, -180.0);
    for (word, date) in [("today", "2026-12-25"), ("NOW", "2026-12-25"), ("tomorrow", "2026-12-26"), ("yesterday", "2026-12-24")] {
        assert_eq!(sun("0", "0", word, "UTC").date, date);
    }
    // 18:30 UTC is the next day in Auckland.
    assert_eq!(sun("-36.85", "174.76", "today", "Pacific/Auckland").date, "2026-12-26");
    for date in ["21 June 2026", "June 21, 2026", "21/6/2026", "2026/06/21", "Sun 21 Jun 2026"] {
        assert_eq!(sun("0", "0", date, "UTC").date, "2026-06-21", "{date}");
    }
}

#[test]
fn errors() {
    assert!(error("", "0", "2026-06-21", "").contains("Enter the latitude"));
    assert!(error("0", " ", "2026-06-21", "").contains("Enter the longitude"));
    assert!(error("0", "0", "", "").contains("Enter a date"));
    assert!(error("London", "0", "2026-06-21", "").contains("Place names are not looked up"));
    assert!(error("90.0001", "0", "2026-06-21", "").contains("from -90 to 90"));
    assert!(error("0", "-180.1", "2026-06-21", "").contains("from -180 to 180"));
    assert!(error("51°60'", "0", "2026-06-21", "").contains("60 or more"));
    assert!(error("0", "0", "2026-02-29", "").contains("1 to 28"));
    assert!(error("0", "0", "2026-04-31", "").contains("1 to 30"));
    assert!(error("0", "0", "1599-12-31", "").contains("1600 to 2600"));
    assert!(error("0", "0", "2601-01-01", "").contains("1600 to 2600"));
    assert!(error("0", "0", "2026-06-21", "+15:00").contains("-14:00 to +14:00"));
    for text in ["é", "51é", "é51", "°", "'", "\"", "-", "51°°", "😀", "1 2 3 4", "N", "N51S", "\u{0}", "nan", "inf", "1e400", "..", "5-1", "°51", "51,", ",51", "5٣"] {
        error(text, "0", "2026-06-21", "UTC");
        error("0", text, "2026-06-21", "UTC");
        error("0", "0", text, "UTC");
        error("0", "0", "2026-06-21", text);
    }
    let long = "9".repeat(100_000);
    assert!(error(&long, "0", "2026-06-21", "").contains("longer than 100 characters"));
    assert!(error("0", "0", &long, "").contains("longer than 100 characters"));
    assert!(error(&long[..100], "0", "2026-06-21", "").contains("from -90 to 90"));
}

/// No date or place gives NaN, a panic, or a day outside 0 to 24 hours.
#[test]
fn every_place_has_an_answer() {
    for lat in (-90..=90).step_by(3) {
        for lon in ["-180", "-179.99", "0", "97.3", "180"] {
            for date in ["1600-01-01", "2026-03-20", "2026-06-21", "2600-12-31"] {
                let s = sun(&lat.to_string(), lon, date, "UTC");
                assert!((0..=1440).contains(&s.day_length_minutes) && s.solar_noon_altitude_degrees.is_finite(), "{lat} {lon} {date}");
                assert_eq!(s.sun_status == "down_all_day", s.day_length_minutes == 0, "{lat} {lon} {date}");
                assert!(!s.report().contains("NaN"));
            }
        }
    }
}

/// The worked example on the page is what the tool returns.
#[test]
fn page_example() {
    let page = include_str!("../../page/content.md");
    let example = page.split("```").nth(1).unwrap().trim();
    assert_eq!(sun("51.5074", "-0.1278", "2026-06-21", "Europe/London").report(), example);
}

#[test]
fn zone_names_without_a_slash() {
    assert!(sun("35.68", "139.69", "2026-06-21", "Japan").sunrise.is_some_and(|t| t.ends_with("+09:00")));
    error("0", "0", "2026-06-21", "EST");
    error("0", "0", "2026-06-21", "Factory");
}

#[test]
fn the_table_ends_with_the_last_year() {
    let go = |date, days| calculate(&Input { latitude: "0", longitude: "0", date, days: Some(days), ..Default::default() }, None);
    assert_eq!(go("2600-12-30", 2.0).unwrap().table.len(), 2);
    assert!(go("2600-12-30", 3.0).unwrap_err().contains("Enter fewer days"));
}
