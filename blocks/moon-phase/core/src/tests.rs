use super::*;

fn try_input(input: Input) -> Result<Moon, String> {
    // 2026-12-25 18:30 UTC
    calculate(&input, Some(1_798_223_400))
}

fn moon(date: &str, time_zone: &str) -> Moon {
    try_input(Input { date, time_zone, ..Default::default() }).unwrap_or_else(|e| panic!("{date} {time_zone}: {e}"))
}

fn error(date: &str) -> String {
    try_input(Input { date, ..Default::default() }).expect_err(date)
}

fn unix(date: &str, time: &str) -> i64 {
    let date: civil::Date = date.parse().unwrap();
    let time: civil::Time = format!("{time}:00").parse().unwrap();
    local_unix(date.to_datetime(time))
}

/// Year, its first phase (0 New Moon, 1 First Quarter, 2 Full Moon, 3 Last Quarter), and every
/// phase of that year in Universal Time.
/// Source: US Naval Observatory, https://aa.usno.navy.mil/api/moon/phases/year, read 2026-12-25.
#[rustfmt::skip]
const USNO: [(i16, i64, &str); 5] = [
    (1700, 2, "\
        01-05T10:30 01-12T03:34 01-20T04:20 01-28T05:13 02-03T21:05 02-10T18:59 02-18T23:33 02-26T16:37 \
        03-05T07:38 03-12T12:29 03-20T16:47 03-28T00:42 04-03T18:14 04-11T07:07 04-19T06:51 04-26T06:41 \
        05-03T05:11 05-11T01:45 05-18T17:45 05-25T11:53 06-01T16:58 06-09T19:10 06-17T02:16 06-23T17:35 \
        07-01T06:08 07-09T10:23 07-16T09:34 07-23T00:58 07-30T20:57 08-07T23:04 08-14T16:47 08-21T11:05 \
        08-29T13:02 09-06T09:26 09-13T00:47 09-20T00:46 09-28T05:28 10-05T18:09 10-12T10:15 10-19T18:20 \
        10-27T21:13 11-04T02:00 11-10T21:44 11-18T15:03 11-26T11:43 12-03T09:49 12-10T11:44 12-18T13:00 \
        12-26T00:54"),
    (1999, 2, "\
        01-02T02:50 01-09T14:22 01-17T15:46 01-24T19:15 01-31T16:07 02-08T11:58 02-16T06:39 02-23T02:43 \
        03-02T06:58 03-10T08:40 03-17T18:48 03-24T10:18 03-31T22:49 04-09T02:51 04-16T04:22 04-22T19:02 \
        04-30T14:55 05-08T17:29 05-15T12:05 05-22T05:34 05-30T06:40 06-07T04:20 06-13T19:03 06-20T18:13 \
        06-28T21:37 07-06T11:57 07-13T02:24 07-20T09:00 07-28T11:25 08-04T17:27 08-11T11:09 08-19T01:47 \
        08-26T23:48 09-02T22:17 09-09T22:02 09-17T20:06 09-25T10:51 10-02T04:02 10-09T11:34 10-17T15:00 \
        10-24T21:02 10-31T12:04 11-08T03:53 11-16T09:03 11-23T07:04 11-29T23:19 12-07T22:32 12-16T00:50 \
        12-22T17:31 12-29T14:04"),
    (2024, 3, "\
        01-04T03:30 01-11T11:57 01-18T03:52 01-25T17:54 02-02T23:18 02-09T22:59 02-16T15:01 02-24T12:30 \
        03-03T15:23 03-10T09:00 03-17T04:11 03-25T07:00 04-02T03:15 04-08T18:21 04-15T19:13 04-23T23:49 \
        05-01T11:27 05-08T03:22 05-15T11:48 05-23T13:53 05-30T17:13 06-06T12:38 06-14T05:18 06-22T01:08 \
        06-28T21:53 07-05T22:57 07-13T22:49 07-21T10:17 07-28T02:51 08-04T11:13 08-12T15:19 08-19T18:26 \
        08-26T09:26 09-03T01:55 09-11T06:05 09-18T02:34 09-24T18:50 10-02T18:49 10-10T18:55 10-17T11:26 \
        10-24T08:03 11-01T12:47 11-09T05:55 11-15T21:28 11-23T01:28 12-01T06:21 12-08T15:26 12-15T09:02 \
        12-22T22:18 12-30T22:27"),
    (2026, 2, "\
        01-03T10:03 01-10T15:48 01-18T19:52 01-26T04:47 02-01T22:09 02-09T12:43 02-17T12:01 02-24T12:27 \
        03-03T11:38 03-11T09:38 03-19T01:23 03-25T19:18 04-02T02:12 04-10T04:51 04-17T11:52 04-24T02:32 \
        05-01T17:23 05-09T21:10 05-16T20:01 05-23T11:11 05-31T08:45 06-08T10:00 06-15T02:54 06-21T21:55 \
        06-29T23:56 07-07T19:29 07-14T09:43 07-21T11:05 07-29T14:36 08-06T02:21 08-12T17:37 08-20T02:46 \
        08-28T04:18 09-04T07:51 09-11T03:27 09-18T20:44 09-26T16:49 10-03T13:25 10-10T15:50 10-18T16:12 \
        10-26T04:12 11-01T20:28 11-09T07:02 11-17T11:48 11-24T14:53 12-01T06:08 12-09T00:52 12-17T05:42 \
        12-24T01:28 12-30T18:59"),
    (2100, 3, "\
        01-03T13:05 01-10T12:57 01-18T12:35 01-26T02:51 02-01T21:17 02-09T04:56 02-17T09:23 02-24T14:53 \
        03-03T06:12 03-10T22:30 03-19T03:00 03-26T01:06 04-01T16:37 04-09T16:18 04-17T16:43 04-24T09:45 \
        05-01T05:03 05-09T08:55 05-17T02:43 05-23T17:27 05-30T19:36 06-07T23:33 06-15T09:42 06-22T01:13 \
        06-29T11:53 07-07T12:08 07-14T14:44 07-21T10:14 07-29T05:10 08-05T23:03 08-12T19:11 08-19T21:31 \
        08-27T22:38 09-04T08:51 09-11T00:37 09-18T11:33 09-26T15:35 10-03T18:04 10-10T08:34 10-18T04:07 \
        10-26T07:20 11-02T03:16 11-08T20:17 11-16T22:20 11-24T21:14 12-01T13:02 12-08T12:11 12-16T17:01 \
        12-24T08:47 12-30T23:58"),
];

#[test]
fn usno_phase_tables() {
    for (year, first, table) in USNO {
        let table: Vec<&str> = table.split_whitespace().collect();
        let start = format!("{year}-01-01");
        let r = try_input(Input { date: &start, count: Some(table.len() as f64), ..Default::default() }).unwrap();
        assert_eq!(r.upcoming.len(), table.len());
        for (i, (ours, usno)) in r.upcoming.iter().zip(table).enumerate() {
            assert_eq!(ours.phase, PHASES[(first as usize + i) % 4], "{year} {usno}");
            let (day, time) = usno.split_once('T').unwrap();
            let minutes = (ours.unix - unix(&format!("{year}-{day}"), time)) / 60;
            assert!(minutes.abs() <= 1, "{year}-{usno}: {ours:?}");
        }
    }
}

/// Meeus, Astronomical Algorithms, examples 49.a and 49.b: the New Moon of February 1977 and
/// the first Last Quarter of 2044, in Terrestrial Time.
#[test]
fn meeus_phase_examples() {
    assert!((astro::phase_jde(-283 * 4) - 2_443_192.651_18).abs() < 1e-5);
    assert!((astro::phase_jde(544 * 4 + 3) - 2_467_636.491_86).abs() < 1e-5);
}

/// Meeus, examples 47.a and 48.a: the Moon on 1992 April 12, 0h Terrestrial Time.
#[test]
fn meeus_moon_example() {
    let (longitude, latitude, distance) = astro::moon(2_448_724.5);
    assert!((longitude - 133.162_655).abs() < 1e-6, "{longitude}");
    assert!((latitude + 3.229_126).abs() < 1e-6, "{latitude}");
    assert!((distance - 368_409.7).abs() < 0.05, "{distance}");
    assert!((astro::look(2_448_724.5).lit - 0.6786).abs() < 1e-4);
}

/// Lit fraction and distance from JPL's DE440 ephemeris, computed with Skyfield 1.55.
#[test]
fn jpl_illumination_and_distance() {
    for (date, time, lit, km) in [
        // The first Moon landing.
        ("1969-07-20", "20:17", 32.98, 389_506.0),
        ("1815-06-18", "12:00", 89.46, 387_965.0),
        ("2024-02-29", "12:00", 79.44, 400_580.0),
        ("2026-01-03", "12:00", 99.86, 362_527.0),
        ("2026-03-07", "12:00", 83.98, 398_774.0),
        ("2100-01-01", "00:00", 77.46, 371_678.0),
    ] {
        let r = try_input(Input { date, time, ..Default::default() }).unwrap();
        assert!((r.illumination_percent - lit).abs() <= 0.07, "{date}: {}", r.illumination_percent);
        assert!((r.distance_km as f64 - km).abs() <= 110.0, "{date}: {}", r.distance_km);
    }
}

/// Phase names and whole percentages of the US Naval Observatory's daily data for a date in
/// Universal Time (https://aa.usno.navy.mil/api/rstt/oneday, read 2026-12-25). That service
/// names the day of a New or Full Moon after it, as this tool does, but not that of a quarter.
#[test]
fn usno_daily_data() {
    for (date, name, percent) in [
        ("1969-07-20", "Waxing Crescent", 30.0),
        ("1999-12-31", "Waning Crescent", 32.0),
        ("2024-02-29", "Waning Gibbous", 79.0),
        ("2026-01-03", "Full Moon", 100.0),
        ("2026-03-07", "Waning Gibbous", 84.0),
        ("2026-07-20", "Waxing Crescent", 41.0),
        ("2026-11-13", "Waxing Crescent", 16.0),
        ("2099-12-31", "Waning Gibbous", 82.0),
    ] {
        let r = moon(date, "UTC");
        assert_eq!(r.phase, name, "{date}");
        assert!((r.illumination_percent - percent).abs() <= 0.55, "{date}: {}", r.illumination_percent);
    }
}

/// The date of a phase depends on the time zone. New Moon 2024-08-04 11:13 and Full Moon
/// 2026-02-01 22:09 UT (US Naval Observatory).
#[test]
fn date_follows_the_time_zone() {
    let r = moon("2026-02-01", "+05:30");
    assert_eq!((r.next_full_moon.date.as_str(), r.next_full_moon.time.as_str()), ("2026-02-02", "03:39"));
    assert_eq!((r.next_full_moon.utc.as_str(), r.next_full_moon.weekday), ("2026-02-01T22:09Z", "Monday"));
    assert_eq!((r.phase, r.exact_phase_on_date), ("Waxing Gibbous", None));
    assert_eq!(moon("2026-02-02", "Asia/Kolkata").phase, "Full Moon");
    assert_eq!(moon("2026-02-01", "UTC").phase, "Full Moon");
    assert_eq!(moon("2024-08-04", "Pacific/Auckland").exact_phase_on_date.unwrap().time, "23:13");
    assert_eq!(moon("2024-08-05", "+14:00").phase, "New Moon");
}

/// The offset is the one in force at each phase: US clocks went forward on 2026-03-08.
/// Dates from the USNO table above.
#[test]
fn offsets_change_with_daylight_saving_time() {
    let r = moon("2026-03-01", "America/New_York");
    let list: Vec<_> = r.upcoming.iter().map(|e| (e.phase, e.date.as_str(), e.utc_offset.as_str())).collect();
    assert_eq!(
        list,
        [
            ("Full Moon", "2026-03-03", "-05:00"),
            ("Last Quarter", "2026-03-11", "-04:00"),
            // 01:23 UT on the 19th is still the 18th in New York.
            ("New Moon", "2026-03-18", "-04:00"),
            ("First Quarter", "2026-03-25", "-04:00"),
        ]
    );
}

#[test]
fn next_counts_the_whole_date_unless_a_time_is_given() {
    let next = |time| try_input(Input { date: "2026-01-03", time, time_zone: "UTC", ..Default::default() }).unwrap();
    assert_eq!(next("").next_full_moon.date, "2026-01-03");
    assert_eq!(next("10:00").next_full_moon.date, "2026-01-03");
    let after = next("10:05");
    assert_eq!(after.next_full_moon.utc, "2026-02-01T22:09Z");
    // Still the day of the Full Moon, and past its peak.
    assert_eq!((after.phase, after.waxing), ("Full Moon", false));
    assert_eq!(after.exact_phase_on_date.unwrap().time, "10:03");
    assert!(next("10:00").waxing);
    // The exact time of a phase gives the one after it.
    assert_eq!(next("10:03").next_full_moon.date, "2026-02-01");
}

#[test]
fn list_and_count() {
    let list = |list, count| {
        let r = try_input(Input { date: "2026-01-01", list, count, ..Default::default() })?;
        Ok::<_, String>(r.upcoming.iter().map(|e| format!("{} {}", e.phase, e.date)).collect::<Vec<_>>())
    };
    assert_eq!(
        list("", None).unwrap(),
        ["Full Moon 2026-01-03", "Last Quarter 2026-01-10", "New Moon 2026-01-18", "First Quarter 2026-01-26"]
    );
    // 2026 has 13 Full Moons, two of them in May (USNO table above).
    let full = list("full", Some(13.0)).unwrap();
    assert_eq!((full[4].as_str(), full[5].as_str()), ("Full Moon 2026-05-01", "Full Moon 2026-05-31"));
    assert_eq!(full[12], "Full Moon 2026-12-24");
    assert_eq!(list("new", Some(1.0)).unwrap(), ["New Moon 2026-01-18"]);
    assert_eq!(list("first_quarter", Some(1.0)).unwrap(), ["First Quarter 2026-01-26"]);
    assert_eq!(list("last_quarter", Some(1.0)).unwrap(), ["Last Quarter 2026-01-10"]);
    assert_eq!(list("all", Some(100.0)).unwrap().len(), 100);
    for bad in [0.0, -1.0, 101.0, 2.5, f64::NAN, 1e300] {
        assert!(list("all", Some(bad)).unwrap_err().contains("from 1 to 100"), "{bad}");
    }
    assert!(list("Full Moon", None).unwrap_err().contains("first_quarter"));
}

#[test]
fn accepted_dates() {
    for date in [
        "2026-01-03", "2026/1/3", "2026.01.03", "20260103", "3 Jan 2026", "3 January 2026", "January 3, 2026",
        "Jan 3rd 2026", "3rd of January 2026", "Saturday, 3 January 2026", "Sat 3 Jan. 2026", "2026 Jan 3",
        "3-Jan-2026", "3Jan2026", " 2026-01-03\n", "２０２６-０１-０３", "2026\u{2013}01\u{2013}03",
    ] {
        assert_eq!(moon(date, "UTC").date, "2026-01-03", "{date}");
    }
    for date in [
        "2026-01-03 22:30", "2026-01-03T22:30", "2026-01-03T22:30:00", "2026-01-03t22:30:15Z",
        "2026-01-03T22:30:00.000Z", "Jan 3, 2026 10:30 PM", "3 January 2026 at 10:30pm", "2026-01-04T00:30+02:00",
        "2026-01-03 17:30 -0500", "2026-01-03 17:30 UTC-5",
    ] {
        assert_eq!(moon(date, "UTC").utc, "2026-01-03T22:30Z", "{date}");
    }
    assert_eq!(moon("3 January 2026 10 pm", "UTC").time, "22:00");
    assert_eq!(moon("2026-01-03 12 am", "UTC").time, "00:00");
    assert_eq!(moon("2026-01-03 12:15 a.m.", "UTC").time, "00:15");
    assert_eq!(moon("13/1/2026", "UTC").date, "2026-01-13");
    assert_eq!(moon("1/13/2026", "UTC").date, "2026-01-13");
    assert_eq!(moon("2/2/2026", "UTC").date, "2026-02-02");
}

/// Input that a person could mean in two ways. Each is refused, or the result says how it was read.
#[test]
fn input_with_two_readings() {
    // 1. Month first or day first.
    let e = error("03/04/2026");
    assert!(e.contains("2026-03-04 (month first)") && e.contains("2026-04-03 (day first)"), "{e}");
    assert!(error("3.4.2026").contains("could be 2026-03-04"));
    // 2. Which number is the year, and which century.
    assert!(error("01-02-03").contains("no year with four digits"));
    assert!(error("3 Jan 26").contains("no year with four digits"));
    // 3. A date without a time zone.
    assert!(moon("2026-01-03", "").notes.iter().any(|n| n.contains("UTC is used")));
    assert!(!moon("2026-01-03", "UTC").notes.iter().any(|n| n.contains("UTC is used")));
    // 4. A date without a time.
    assert!(moon("2026-01-03", "UTC").notes[0].contains("12:00 (noon)"));
    // 5. Zone abbreviations: IST is India, Israel or Ireland; EST in summer is often EDT.
    for name in ["IST", "CST", "EST", "PST", "cet"] {
        let e = Zone::parse(name, &mut vec![]).err().unwrap();
        assert!(e.contains("abbreviation") && e.contains("-05:00"), "{e}");
    }
    // 6. An offset without a sign.
    assert!(Zone::parse("5", &mut vec![]).err().unwrap().contains("sign is missing"));
    assert!(Zone::parse("05:30", &mut vec![]).err().unwrap().contains("sign is missing"));
    // 7. Etc/GMT+5 is UTC-5, but GMT+5 is UTC+5.
    let r = moon("2026-01-03", "Etc/GMT+5");
    assert_eq!(r.utc_offset, "-05:00");
    assert!(r.notes.iter().any(|n| n.contains("sign is reversed")));
    assert_eq!(moon("2026-01-03", "GMT+5").time_zone, "UTC+05:00");
    // 8. An hour that came twice, and one that did not exist.
    let r = moon("2026-11-01 01:30", "America/New_York");
    assert_eq!(r.utc, "2026-11-01T05:30Z");
    assert!(r.notes.iter().any(|n| n.contains("came twice")));
    let e = try_input(Input { date: "2026-03-08 02:30", time_zone: "America/New_York", ..Default::default() });
    assert!(e.unwrap_err().contains("did not exist"));
    // 9. An offset in the time and another time zone.
    let r = moon("2026-01-03 22:00-05:00", "Asia/Tokyo");
    assert_eq!((r.date.as_str(), r.time.as_str()), ("2026-01-04", "12:00"));
    assert!(r.notes.iter().any(|n| n.contains("Converted from 2026-01-03 22:00 UTC-05:00 to 2026-01-04 12:00")));
    // Without another zone, the results are in the offset that was written.
    assert_eq!(moon("2026-01-03 22:00-05:00", "").next_full_moon.utc_offset, "-05:00");
    // 10. A number that could be a date, a Julian Date or a timestamp.
    assert!(moon("20260103", "UTC").notes[0].contains("read as year, month and day"));
    for n in ["2461044", "1767441600", "2026", "03042026"] {
        assert!(error(n).contains("not a full date"), "{n}");
    }
    // 11. A weekday that does not match. 12. A time given twice.
    assert!(error("Friday 3 January 2026").contains("2026-01-03 is a Saturday, not a Friday"));
    let twice = Input { date: "2026-01-03 10:00", time: "11:00", ..Default::default() };
    assert!(try_input(twice).unwrap_err().contains("only once"));
}

#[test]
fn refused_input() {
    for (date, message) in [
        ("", "Enter a date"),
        ("  ", "Enter a date"),
        ("2026-02-29", "February 2026 has the days 1 to 28, not 29"),
        ("2026-04-31", "days 1 to 30"),
        ("2026-13-01", "no month 13"),
        ("2026-00-10", "no month 0"),
        ("2026-01-00", "days 1 to 31, not 0"),
        ("1599-12-31", "from 1600 to 2600"),
        ("2601-01-01", "from 1600 to 2600"),
        ("Jan 2026", "not a full date"),
        ("2026-01", "not a full date"),
        ("-2026-01-03", "cannot be read"),
        ("2026-01-03-04", "cannot be read"),
        ("2026-01/03", "cannot be read"),
        ("22:30", "no date before the time"),
        ("2026-01-03 25:00", "cannot be read"),
        ("2026-01-03 10:75", "cannot be read"),
        ("2026-01-03 24:00", "00:00 of the next day"),
        ("2026-01-03 13:00 pm", "from 1 to 12"),
        ("2026-01-03 10:00 EST", "not a UTC offset"),
        ("2026-01-03, 2026-01-04", "cannot be read"),
        ("é😀 İß", "cannot be read"),
        ("é:😀", "cannot be read"),
        ("3 janvier 2026 😀", "cannot be read"),
        ("now 10:00", "already has a time"),
    ] {
        let e = error(date);
        assert!(e.contains(message), "{date}: {e}");
    }
    assert!(error(&"9".repeat(100_000)).contains("longer than 100"));
    for time in ["é", "10", "2230", "10:5", ":", "1:2:3:4", "am", "99:00", "10:00:61", "-1:00", "10:30:00."] {
        assert!(try_input(Input { date: "2026-01-03", time, ..Default::default() }).is_err(), "{time}");
    }
    for zone in ["é", "+", "+15:00", "Mars/Base", "+5.5", "/", "a/é", "New York"] {
        assert!(try_input(Input { date: "2026-01-03", time_zone: zone, ..Default::default() }).is_err(), "{zone}");
    }
    let e = try_input(Input { date: "2026-01-03", time_zone: "new york", ..Default::default() }).unwrap_err();
    assert!(e.contains("Did you mean America/New_York?"), "{e}");
    assert_eq!(moon("2026-01-03", "america/new york").time_zone, "America/New_York");
}

#[test]
fn clock_words() {
    let r = moon("now", "America/New_York");
    assert_eq!((r.date.as_str(), r.time.as_str(), r.utc.as_str()), ("2026-12-25", "13:30", "2026-12-25T18:30Z"));
    // DE440 with Skyfield 1.55: 95.55%.
    assert!((r.illumination_percent - 95.55).abs() <= 0.06);
    // In Tokyo it is already the 26th.
    assert_eq!(moon("today", "Asia/Tokyo").date, "2026-12-26");
    assert_eq!(moon("Tomorrow", "UTC").date, "2026-12-26");
    assert_eq!(moon("yesterday", "UTC").date, "2026-12-24");
    assert_eq!(moon("today 10pm", "UTC").time, "22:00");
    let no_clock = calculate(&Input { date: "now", ..Default::default() }, None);
    assert!(no_clock.unwrap_err().contains("not available"));
}

/// Samoa skipped 2011-12-30, and clocks in Beirut went forward at midnight on 2024-03-31.
#[test]
fn dates_without_a_midnight() {
    let samoa = |date| try_input(Input { date, time_zone: "Pacific/Apia", ..Default::default() });
    assert!(samoa("2011-12-30").unwrap_err().contains("did not exist"));
    assert_eq!(samoa("2011-12-29").unwrap().date, "2011-12-29");
    assert_eq!(moon("2024-03-31", "Asia/Beirut").date, "2024-03-31");
}

/// Every day from the first to the last: names follow the cycle, and the numbers fit them.
#[test]
fn whole_range_is_consistent() {
    for (year, step) in [(1600, 1), (2024, 1), (2600, 1), (1600, 997)] {
        let mut date = civil::Date::constant(year, 1, 1);
        while date.year() <= MAX_YEAR && (step > 1 || date.year() == year) {
            let r = moon(&date.to_string(), "UTC");
            assert!((0.0..=100.0).contains(&r.illumination_percent) && (0.0..30.0).contains(&r.age_days), "{r:?}");
            assert!((356_000..=407_000).contains(&r.distance_km), "{r:?}");
            assert!((0.0..360.0).contains(&r.moon_sun_angle_degrees));
            match r.phase {
                "New Moon" => assert!(r.illumination_percent < 2.5, "{r:?}"),
                "Full Moon" => assert!(r.illumination_percent > 97.5, "{r:?}"),
                "Waxing Crescent" => assert!(r.waxing && r.illumination_percent < 50.5, "{r:?}"),
                "Waxing Gibbous" => assert!(r.waxing && r.illumination_percent > 49.5, "{r:?}"),
                "Waning Gibbous" => assert!(!r.waxing && r.illumination_percent > 49.5, "{r:?}"),
                "Waning Crescent" => assert!(!r.waxing && r.illumination_percent < 50.5, "{r:?}"),
                _ => assert!((43.0..57.0).contains(&r.illumination_percent), "{r:?}"),
            }
            let Ok(next) = date.checked_add(step.days()) else { break };
            date = next;
        }
    }
    assert!(moon("1700-01-01", "UTC").notes.iter().any(|n| n.contains("Gregorian")));
    assert!(moon("2300-01-01", "UTC").notes.iter().any(|n| n.contains("several minutes")));
}

#[test]
fn near_midnight_there_is_a_warning() {
    let r = moon("2026-01-03", "-10:03");
    assert_eq!(r.exact_phase_on_date.unwrap().time, "00:00");
    assert!(r.notes.iter().any(|n| n.contains("Full Moon at 2026-01-03 00:00")));
}

/// Checked against DE440 with Skyfield 1.55: percentages and distance agree, times to a minute
/// (it has the First Quarter at 23:47:23).
#[test]
fn report_text() {
    assert_eq!(
        moon("2026-01-03", "America/New_York").report(),
        "Full Moon, 99.8% illuminated

For: Saturday 2026-01-03, 12:00 UTC-05:00
Exact time of the Full Moon on this date: 05:03 UTC-05:00
Trend: waning (less is lit each day)
Age: 14.6 days since the New Moon of 2025-12-19
Distance: about 363,100 km

Next New Moon: Sunday 2026-01-18, 14:52 UTC-05:00
Next Full Moon: Saturday 2026-01-03, 05:03 UTC-05:00

Next 4 phases:
Full Moon      Sat 2026-01-03 05:03 UTC-05:00
Last Quarter   Sat 2026-01-10 10:48 UTC-05:00
New Moon       Sun 2026-01-18 14:52 UTC-05:00
First Quarter  Sun 2026-01-25 23:48 UTC-05:00

Dates and times are in the time zone America/New_York.
Note: No time was entered, so illumination, age and distance are for 12:00 (noon). The illumination is 99.8% at the start of this date and 99.0% at the end."
    );
}

#[test]
fn zone_names_without_a_slash() {
    assert_eq!(moon("2026-01-03", "japan").time_zone, moon("2026-01-03", "Japan").time_zone);
    for bad in ["EST", "Factory", "Paris", "Tokio"] {
        let r = calculate(&Input { date: "2026-01-03", time_zone: bad, ..Default::default() }, None);
        assert!(r.is_err(), "{bad}");
    }
}
