//! Expected values come from the sources named at each test, not from this code.
use super::*;

/// 2026-12-25 12:00:00 UTC, a Friday (`date -u -d @1798200000`, GNU coreutils).
const NOW: i64 = 1_798_200_000;

fn at(datetime: &str, timezone: &str) -> Stamp {
    convert(datetime, timezone, "", NOW).unwrap_or_else(|e| panic!("{datetime} / {timezone}: {e}"))
}

fn unix(datetime: &str, timezone: &str) -> i64 {
    at(datetime, timezone).unix
}

fn error(datetime: &str, timezone: &str) -> String {
    match convert(datetime, timezone, "", NOW) {
        Err(e) => e,
        Ok(s) => panic!("{datetime} / {timezone} gave {} with {:?}", s.utc, s.notes),
    }
}

fn has(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "{part:?} is not in {text:?}");
    }
}

fn noted(s: &Stamp, part: &str) {
    assert!(s.notes.iter().any(|n| n.contains(part)), "{part:?} is not in {:?}", s.notes);
}

/// Table "Timestamp Styles" in Discord's developer documentation, for <t:1618953630>, whose
/// examples show 16:20:30, so UTC-5. "4 years ago" fits a reader in 2025.
#[test]
fn styles_as_in_the_discord_documentation() {
    let june_2025 = 1_750_000_000;
    let s = convert("1618953630", "America/Chicago", "", june_2025).unwrap();
    let table = [
        ("t", "16:20", "Short Time"),
        ("T", "16:20:30", "Medium Time"),
        ("d", "20/04/2021", "Short Date"),
        ("D", "April 20, 2021", "Long Date"),
        ("f", "April 20, 2021 at 16:20", "Long Date, Short Time"),
        ("F", "Tuesday, April 20, 2021 at 16:20", "Full Date, Short Time"),
        ("s", "20/04/2021, 16:20", "Short Date, Short Time"),
        ("S", "20/04/2021, 16:20:30", "Short Date, Medium Time"),
        ("R", "4 years ago", "Relative Time"),
    ];
    assert_eq!(s.codes.len(), table.len());
    for (style, example, name) in table {
        let c = s.codes.iter().find(|c| c.style == style).unwrap();
        assert_eq!((c.example.as_str(), c.name.to_lowercase()), (example, name.to_lowercase()));
        assert_eq!(c.code, format!("<t:1618953630:{style}>"));
        assert_eq!(convert("1618953630", "", style, NOW).unwrap().code, c.code);
    }
}

/// RFC 3339, section 5.8, with the seconds from `date -u -d ... +%s` (GNU coreutils).
#[test]
fn rfc_3339_examples() {
    let s = at("1985-04-12T23:20:50.52Z", "");
    assert_eq!((s.unix, s.utc.as_str()), (482196050, "1985-04-12T23:20:50Z"));
    noted(&s, "fraction");
    let s = at("1996-12-19T16:39:57-08:00", "");
    assert_eq!((s.unix, s.utc.as_str()), (851042397, "1996-12-20T00:39:57Z"));
    assert_eq!(s.local, "1996-12-19T16:39:57-08:00");
    assert_eq!(unix("1937-01-01T12:00:27.87+00:20", ""), -1041337173);
    has(&error("1990-12-31T23:59:60Z", ""), &["leap second"]);
}

/// Well-known moments: Wikipedia, "Unix time" (sections on notable events and the year 2038).
#[test]
fn notable_unix_times() {
    for (n, utc) in [
        ("1000000000", "2001-09-09T01:46:40Z"),
        ("1234567890", "2009-02-13T23:31:30Z"),
        ("2147483647", "2038-01-19T03:14:07Z"),
        ("-2147483648", "1901-12-13T20:45:52Z"),
        ("<t:0>", "1970-01-01T00:00:00Z"),
        ("<t:-1:R>", "1969-12-31T23:59:59Z"),
    ] {
        assert_eq!(at(n, "").utc, utc, "{n}");
    }
}

/// Python 3.13 zoneinfo: datetime(..., tzinfo=ZoneInfo(zone)).timestamp()
#[test]
fn zones_as_in_python() {
    for (datetime, zone, expected) in [
        ("2027-07-01 20:00", "Europe/London", 1814468400),
        ("2027-03-10 14:00", "Asia/Kolkata", 1804667400),
        ("2027-03-10 14:00", "Asia/Kathmandu", 1804666500),
        ("2027-01-15 09:00", "Australia/Lord_Howe", 1799964000),
        ("2027-03-14 03:30", "America/New_York", 1805009400),
        ("2028-02-29 23:59:59", "Europe/Paris", 1835477999),
        ("2027-12-31 23:30", "America/St_Johns", 1830308400),
        ("1800-01-01 00:00", "America/New_York", -5364644638),
        ("1950-07-01 12:00", "Asia/Tokyo", -615506400),
        ("2027-06-01 12:45", "Pacific/Chatham", 1811808000),
        ("9000-07-04 12:00", "America/New_York", 221861347200),
    ] {
        assert_eq!(unix(datetime, zone), expected, "{datetime} {zone}");
    }
    assert_eq!(at("1800-01-01 00:00", "America/New_York").local, "1800-01-01T00:00:00-04:56:02");
}

/// `date -u -d '2027-03-10 14:00' +%s` (GNU coreutils) is 1804687200.
#[test]
fn ways_to_write_the_same_moment() {
    for text in [
        "2027-03-10 14:00", "2027-3-10 14:00:00", "2027/03/10 14:00", "2027.03.10 14:00", "2027-03-10T14:00", "20270310T140000Z",
        "20270310T1400", "2027-03-10, 2 PM", "2027-03-10 2:00pm", "2027-03-10 2 p.m.", "10 March 2027 14:00", "10 Mar 2027, 2:00 PM",
        "March 10, 2027 at 2:00 PM", "Mar. 10th, 2027 2pm", "the 10th of March 2027 at 14:00", "10-Mar-2027 14:00", "2pm March 10 2027",
        "Wed, 10 Mar 2027 14:00:00 GMT", "Wednesday 10 March 2027 14:00 UTC", "2027-03-10 14:00 utc+0", "2027-03-10 15:00+01:00",
        "2027-03-10 19:30 +0530", "2027-03-10 09:00 UTC-5", "2027-03-10 09:00 UTC -5", "2027-03-10 09:00 America/New_York",
        "Wed Mar 10 2027 15:00:00 GMT+0100 (Central European Standard Time)", "  `2027-03-10 14:00`  ",
        "2027\u{2011}03\u{2011}10\u{a0}14:00", "2027-03-10 09:00\u{2212}05:00", "\u{200e}2027-03-10 2:00\u{202f}PM", "2027-03-10\n14:00",
        "unix 1804687200", "@1804687200", "epoch: 1804687200", "1804687200000", "<t:1804687200:d>", "14:00 UTC on 10 March 2027",
    ] {
        assert_eq!(unix(text, ""), 1804687200, "{text}");
    }
    for zone in ["UTC+2", "+02:00", "gmt+0200", "+2", "Africa/Johannesburg", "africa/johannesburg"] {
        assert_eq!(unix("2027-03-10 16:00", zone), 1804687200, "{zone}");
    }
    assert_eq!(unix("2027-03-10 09:00", "America/New York"), 1804687200);
}

/// US Energy Policy Act of 2005: clocks change at 2 a.m. on the second Sunday of March and the
/// first Sunday of November. Seconds from Python zoneinfo with fold=0 and fold=1.
#[test]
fn clock_changes() {
    let e = error("2027-03-14 02:30", "America/New_York");
    has(&e, &["does not exist", "2027-03-14 01:30:00 or 2027-03-14 03:30:00"]);
    let s = at("2026-11-01 01:30", "America/New_York");
    assert_eq!(s.unix, 1793511000);
    noted(&s, "UTC-04:00); the second one (UTC-05:00) is <t:1793514600>");
    assert_eq!(unix("2026-11-01 01:30 UTC-05:00", "America/New_York"), 1793514600);
}

/// Berlin moves from UTC+1 to UTC+2 on 2027-03-28. Python zoneinfo gives 1806152400 for 14:00
/// on the 27th and 1806235200 for 14:00 on the 28th: 23 hours.
#[test]
fn lengths_of_time() {
    let from = |text, now| convert(text, "Europe/Berlin", "", now).unwrap();
    let s = from("in 1 day", 1806152400);
    assert_eq!(s.unix, 1806235200);
    noted(&s, "by the calendar");
    assert_eq!(from("in 24 hours", 1806152400).unix, 1806152400 + 86400);
    assert_eq!(from("tomorrow 14:00", 1806152400).unix, 1806235200);
    assert_eq!(from("1 day ago", 1806235200).unix, 1806152400);
    for (text, seconds) in [
        ("now", 0), ("in 2 hours", 7200), ("+1h30m", 5400), ("+1h 30m", 5400), ("in 1 hour and 30 minutes", 5400), ("in an hour", 3600),
        ("90 min ago", -5400), ("-2h", -7200), ("2 hours from now", 7200), ("now + 2 hours", 7200), ("now-45s", -45), ("in 2 weeks", 1209600),
        ("3 days, 4 hours ago", -273600), ("in 0 seconds", 0),
    ] {
        assert_eq!(unix(text, ""), NOW + seconds, "{text}");
    }
    has(&error("in 1 month", ""), &["no fixed length"]);
    has(&error("in 1.5 hours", ""), &["1h 30m"]);
    has(&error("in 999999999999 weeks", ""), &["outside the years"]);
    has(&error("in 99999999999999999999 s", ""), &["too large"]);
}

#[test]
fn today_follows_the_time_zone() {
    // NOW is already 2026-12-26 01:00 in Auckland (UTC+13 in summer), and still the 25th in Honolulu.
    assert_eq!(at("today 08:00", "Pacific/Auckland").local, "2026-12-26T08:00:00+13:00");
    assert_eq!(at("tomorrow at 8 PM", "Pacific/Honolulu").local, "2026-12-26T20:00:00-10:00");
    assert_eq!(at("yesterday 23:59", "").utc, "2026-12-24T23:59:00Z");
    assert_eq!(at("tonight 8pm", "").utc, "2026-12-25T20:00:00Z");
}

/// 1798155540 is 2026-12-24 23:39 UTC, 2026-12-25 08:39 in Tokyo and 13:39 on Kiritimati (GNU date
/// with TZ). Expected seconds: `date -u -d '2026-12-26 14:00+09:00' +%s` and so on.
#[test]
fn today_follows_the_zone_in_the_text() {
    let from = |text, zone| convert(text, zone, "", 1_798_155_540).unwrap();
    for (text, zone, unix, note) in [
        ("tomorrow 14:00 Asia/Tokyo", "", 1798261200, "In Asia/Tokyo it is 2026-12-25 now, so \"tomorrow\" was read as 2026-12-26."),
        ("tomorrow 14:00 Asia/Tokyo", "America/Chicago", 1798261200, "2026-12-26"),
        ("14:00 +09:00 tomorrow", "", 1798261200, "In UTC+09:00 it is 2026-12-25"),
        ("today 14:00 Pacific/Kiritimati", "", 1798156800, "\"today\" was read as 2026-12-25"),
        ("yesterday 14:00 Pacific/Kiritimati", "", 1798156800 - 86400, "\"yesterday\" was read as 2026-12-24"),
    ] {
        let s = from(text, zone);
        assert_eq!(s.unix, unix, "{text} / {zone}");
        noted(&s, note);
    }
    assert_eq!(from("today 14:00", "Pacific/Kiritimati").unix, 1798156800);
    // 1798160400 is 2026-12-25 01:00 UTC and still 2026-12-24 in New York and Los Angeles.
    let s = convert("today 20:00 America/New_York", "", "", 1_798_160_400).unwrap();
    assert_eq!(s.unix, 1798160400);
    // The same day in both zones: nothing to explain.
    assert!(!from("today 14:00 Europe/London", "UTC").notes.iter().any(|n| n.contains("was read as 2026")));
    // The dates in errors too. In Tokyo it is Friday the 25th, so the next Friday is a week later.
    let e = |text| convert(text, "", "", 1_798_155_540).unwrap_err();
    has(&e("friday 8pm Asia/Tokyo"), &["2027-01-01 or 2027-01-08"]);
    has(&e("friday 8pm"), &["2026-12-25 or 2027-01-01"]);
    has(&e("14:00 Asia/Tokyo"), &["2026-12-25 14:00"]);
    has(&e("tomorrow 2027-03-10 14:00"), &["more than one date"]);
    has(&e("today tomorrow 14:00"), &["more than one date"]);
}

// ---- Input that a person could mean in two ways. Listed in the design notes. ----

#[test]
fn ambiguous_day_and_month_order() {
    has(&error("03/04/2027 14:00", ""), &["2027-03-04 (month first)", "2027-04-03 (day first)"]);
    has(&error("3.4.2027", ""), &["could be"]);
    let s = at("31/01/2027", "");
    assert_eq!(s.utc, "2027-01-31T00:00:00Z");
    noted(&s, "the only possible order");
    assert_eq!(at("05/05/2027 10:00", "").utc, "2027-05-05T10:00:00Z");
    for text in ["10/03/27", "10-3-27 14:00", "10 March 27", "March 10 '27"] {
        error(text, "");
    }
}

#[test]
fn ambiguous_numbers() {
    has(&error("20270310", ""), &["2027-03-10", "unix 20270310"]);
    has(&error("202703101400", ""), &["2027-03-10 14:00", "unix 202703101"]);
    has(&error("20270310140000", ""), &["2027-03-10 14:00"]);
    has(&error("2027", ""), &["unix 2027"]);
    has(&error("0", ""), &["unix 0"]);
    has(&error("-1", ""), &["unix -1"]);
    has(&error("1,618,953,630", ""), &["1618953630"]);
    has(&error("1.618.953.630", ""), &["1618953630"]);
    noted(&at("1618953630000", ""), "milliseconds");
    noted(&at("1618953630500", ""), "fraction");
    noted(&at("2027031014", ""), "not as a date");
    assert!(at("1618953630", "").notes.is_empty());
    assert_eq!(unix("1618953630.9", ""), 1618953630);
    assert_eq!(unix("unix -0.5", ""), -1);
    assert_eq!(unix("-1618953630500", ""), -1618953631);
    has(&error("1618953630000000", ""), &["microseconds"]);
    has(&error("99999999999999999999999999", ""), &["too large"]);
}

/// 1618953630 seconds before 1970 is in 1918 (`date -u -d @-1618953630`), the past.
#[test]
fn messages_have_the_sign_of_the_number() {
    let s = at("-1618953630000", "");
    assert_eq!(s.utc, "1918-09-13T02:39:30Z");
    noted(&s, "-1618953630000 was read as milliseconds, because in seconds it would be far in the past");
    noted(&at("1618953630000", ""), "far in the future");
    has(&error("-1618953630000000", ""), &["too far in the past"]);
    has(&error("1618953630000000", ""), &["too far in the future"]);
}

/// ISO 8601 and RFC 3339 have two digits for minutes and seconds.
#[test]
fn malformed_times_are_not_a_second_time() {
    for (text, message) in [
        ("2027-03-10 14:00:5", "the seconds in \"14:00:5\" need two digits, as in 14:00:05."),
        ("2027-03-10T14:00:5Z", "as in 14:00:05."),
        ("2027-03-10 2:00:5 pm", "as in 2:00:05."),
        ("2027-03-10 14:00:005", "the seconds in \"14:00:005\" need two digits"),
        ("2027-03-10 14:5", "the minutes in \"14:5\" need two digits, as in 14:05."),
        ("2027-03-10 14:00+5:3", "is not a UTC offset"),
        ("2027-03-10 14:00 UTC+5:3", "is not a UTC offset"),
        ("2027-03-10 14:00:05:30", "cannot read"),
        ("2027-03-10 14:00 15:00", "more than one time"),
        ("2027-03-10T14:00 2027-03-11T15:00", "more than one time"),
    ] {
        has(&error(text, ""), &[message]);
    }
    // `date -u -d '2027-03-10 14:00:05' +%s` (GNU coreutils)
    assert_eq!(unix("2027-03-10 14:00:05", ""), 1804687205);
}

#[test]
fn ambiguous_time_of_day() {
    noted(&at("2027-03-10 8:00", ""), "add PM or write 20:00");
    assert!(at("2027-03-10 08:00", "UTC").notes.is_empty());
    noted(&at("2027-03-10 12 AM", ""), "00:00, the start of the day");
    noted(&at("2027-03-10 12:30 pm", ""), "12:30, just after noon");
    noted(&at("2027-03-10", ""), "00:00 at the start of the day");
    has(&error("2027-03-10 midnight", ""), &["start or the end"]);
    has(&error("2027-03-10 24:00", ""), &["next day"]);
    has(&error("tomorrow at 8", ""), &["2026-12-26 08:00 or 20:00"]);
    has(&error("tonight 1:00", ""), &["evening or after midnight"]);
    has(&error("tonight", "Asia/Tokyo"), &["tonight needs a time"]);
    has(&error("2027-03-10 14:00 PM", ""), &["mixes"]);
    has(&error("2027-03-10 0:30 am", ""), &["mixes"]);
}

#[test]
fn ambiguous_zones() {
    for text in ["2027-03-10 14:00 EST", "2027-03-10 14:00 CST", "2027-07-10 2pm IST", "2027-07-10 2pm BST"] {
        has(&error(text, ""), &["abbreviation", "Write "]);
    }
    has(&error("2027-03-10 14:00", "est"), &["timezone: ", "America/New_York"]);
    has(&error("2027-03-10 14:00", "Berlin"), &["Did you mean Europe/Berlin?"]);
    has(&error("2027-03-10 14:00", "Mars/Base"), &["not a time zone name"]);
    has(&error("2027-03-10 14:00 Europe/Berln", ""), &["not a time zone name"]);
    // The IANA file "etcetera": Etc/GMT+5 is 5 hours behind.
    let s = at("2027-03-10 09:00", "Etc/GMT+5");
    assert_eq!(s.unix, 1804687200);
    noted(&s, "opposite sign");
    noted(&at("2027-03-10 14:00", ""), "read as UTC");
    let s = at("2027-03-10 14:00Z", "Asia/Tokyo");
    assert_eq!((s.unix, s.local.as_str()), (1804687200, "2027-03-10T23:00:00+09:00"));
    noted(&s, "not in Asia/Tokyo");
}

#[test]
fn ambiguous_days_of_the_week() {
    has(&error("next Friday 8pm", ""), &["2027-01-01 or 2027-01-08"]);
    has(&error("friday", ""), &["2027-01-01"]);
    has(&error("Tuesday 10 March 2027", ""), &["Wednesday", "not a Tuesday"]);
}

#[test]
fn ambiguous_ranges_and_units() {
    assert!(at("2027-03-10 14:00-05:00", "").notes.is_empty());
    assert!(at("2027-03-10T10:00-11:00", "").notes.is_empty());
    // A start and an end, as in the description of the parameter, although offsets reach -12:00.
    for text in [
        "2027-03-10 09:00-12:00", "2027-03-10 9:00-11:00", "2027-03-10 10:00 -11:00", "2027-03-10 09:00-1130", "2027-03-10 9:00-11",
        "09:00-12:00 on 10 March 2027", "9:00-11:00, 10 March 2027", "2027-03-10 9am-11:00", "2027-03-10 9:00-5:00", "2027-03-10 2pm-4",
        "2027-03-10 2:00 PM-4:00", "2027-03-10 noon-1:00", "2027-03-10 02:00\u{2013}05:00",
    ] {
        has(&error(text, ""), &["could be a start and an end", " UTC-"]);
    }
    has(&error("2027-03-10 9:00-11:00", ""), &["write 9:00 UTC-11:00 after the date."]);
    for text in ["2027-03-10 14:00 - 15:00", "2027-03-10 14:00 to 15:00", "2027-03-10 2pm-4pm"] {
        has(&error(text, ""), &["more than one time"]);
    }
    // `date -u -d ... +%s` (GNU coreutils), with the offset -11:00 or -04:00.
    for text in ["2027-03-10 9:00 UTC-11:00", "2027-03-10T09:00-11:00", "2027-03-10 09:00:00-11:00"] {
        assert_eq!(unix(text, ""), 1804708800, "{text}");
    }
    assert_eq!(unix("2027-03-10 14:00-04:00", ""), 1804701600);
    assert_eq!(unix("2027-03-10 14:00 -4", ""), 1804701600);
    let s = at("2027-03-10 2:00 PM -04:00", "");
    assert_eq!(s.unix, 1804701600);
    noted(&s, "not as an end time");
    for text in ["2027-03-10 14:00-15:00", "2027-03-10 14:00 to 15:00", "2027-03-10 2pm - 4pm", "2027-03-10 14:00 2027-03-11 15:00", "2027-03-10 2027-03-11"] {
        error(text, "");
    }
    has(&error("2 hours", ""), &["in 2 hours", "2 hours ago"]);
    noted(&at("in 5m", ""), "minutes, not months");
    has(&error("<t:1618953630000:R>", ""), &["<t:1618953630:R>"]);
}

#[test]
fn existing_codes() {
    let s = convert("<t:1618953630:R>", "Asia/Tokyo", "D", NOW).unwrap();
    assert_eq!((s.code.as_str(), s.local.as_str()), ("<t:1618953630:D>", "2021-04-21T06:20:30+09:00"));
    noted(&s, "style R (relative time)");
    noted(&at("<t:1618953630>", ""), "style f");
    has(&error("<t:1618953630:x>", ""), &["not a Discord style"]);
    for text in ["<t:1618953630:R> <t:1618953630:F>", "<t:abc:R>", "<t::R>", "<t:1:R", "see <t:1618953630:R>", "<t:99999999999999999999>", "<t:-:R>"] {
        error(text, "");
    }
}

#[test]
fn dates_that_do_not_exist_or_are_not_complete() {
    has(&error("2027-02-29", ""), &["28 days"]);
    assert_eq!(at("2028-02-29", "").utc, "2028-02-29T00:00:00Z");
    // A year divisible by 100 and not by 400 is no leap year.
    has(&error("2100-02-29 10:00", ""), &["28 days"]);
    has(&error("31 April 2027", ""), &["30 days"]);
    has(&error("2027-13-01", ""), &["no month 13"]);
    has(&error("2027-00-10", ""), &["no month 0"]);
    has(&error("10 March 8pm", ""), &["no year"]);
    has(&error("March 2027", ""), &["no day"]);
    has(&error("20:00", ""), &["no date"]);
    has(&error("2027-03-10 25:00", ""), &["Hours go to 23"]);
    has(&error("2027-03-10 UTC", ""), &["no time of day"]);
    has(&error("", ""), &["enter a date"]);
    for text in ["2027-03-10 14:0", "2027-03-10 14.30", "2027-03-10 1400", "hello", "2027-W10-3", "10 mars 2027", "+5", "in", "ago", "-", ":", "T", "@", "10 März 2027 14:00"] {
        error(text, "");
    }
}

/// 1600-01-01 and 9998-12-31 23:59:59 UTC: Python datetime, minus datetime(1970, 1, 1).
#[test]
fn limits() {
    assert_eq!(unix("1600-01-01 00:00", ""), -11676096000);
    assert_eq!(unix("9998-12-31 23:59:59", ""), 253370764799);
    assert_eq!(at("<t:253370764799>", "+14:00").local, "9999-01-01T13:59:59+14:00");
    assert_eq!(at("<t:-11676096000>", "-12:00").local, "1599-12-31T12:00:00-12:00");
    for text in ["<t:253370764800>", "<t:-11676096001>", "1599-12-31", "9999-01-01", "9998-12-31 23:59-01:00", "1600-01-01 00:00+01:00"] {
        has(&error(text, ""), &["1600 to 9998"]);
    }
    let long = "é".repeat(MAX_CHARS + 1);
    has(&error(&long, ""), &["200 characters"]);
    has(&error("now", &long), &["200 characters"]);
    error(&"é".repeat(MAX_CHARS), "");
}

/// The table of the page has what the tool gives, and no age of a fixed date, which would go out
/// of date. The examples are those of `styles_as_in_the_discord_documentation`.
#[test]
fn table_of_the_page() {
    let page = include_str!("../../page/content.md");
    let s = at("1618953630", "America/Chicago");
    for c in &s.codes {
        let start = format!("| `{}` | ", c.code);
        let shows = page.lines().find_map(|l| l.strip_prefix(&start)).unwrap().trim_end_matches(" |");
        if c.style == "R" {
            has(shows, &["the time from now"]);
        } else {
            assert_eq!(shows, c.example);
        }
    }
    assert!(!page.contains("years ago"));
}

/// The page and the parameter descriptions name the bundled time zone release.
#[test]
fn time_zone_release() {
    let texts = [include_str!("../../page/content.md"), include_str!("../../src/lib.rs")];
    assert!(texts.iter().all(|text| text.contains(&format!("release {}", jiff_tzdb::VERSION))));
}

/// No input may panic: every piece of awkward text around every other.
#[test]
fn hostile_text() {
    let pieces = [
        "2027-03-10", "14:00", "é", "😀", "+", "-", ":", "<t:", ">", "in ", " ago", "9999999999999999", "İ", "ß", "am", "pm", "T", "Z", "utc", "/", ".", ",", " ", "(", ")",
        "\u{0}", "\u{202e}", "march", "1h", "noon", "+05:30", "٣",
    ];
    for a in pieces {
        for b in pieces {
            for c in pieces {
                let _ = convert(&format!("{a}{b}{c}"), "", "", NOW);
            }
            let _ = convert("now", &format!("{a}{b}"), "", NOW);
        }
    }
}
