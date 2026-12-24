use super::*;

fn options(number: &str, calendar: &str, order: &str) -> Options {
    Options::new(number, calendar, order).unwrap()
}

fn with(input: &str, o: Options) -> Result<Conversion, String> {
    convert(input, o, None).map(|mut r| r.remove(0))
}

fn one(input: &str) -> Conversion {
    with(input, options("", "", "")).unwrap_or_else(|e| panic!("{input}: {e}"))
}

fn err(input: &str) -> String {
    with(input, options("", "", "")).expect_err(input)
}

fn noted(c: &Conversion, text: &str) -> bool {
    c.notes.iter().chain(&c.noon_note).any(|n| n.contains(text))
}

// ---- Published values ----

// Source: J. Meeus, Astronomical Algorithms, chapter 7, examples 7.a and 7.b and the
// table on p. 62, as reproduced in the tests of github.com/soniakeys/meeus (v3/julian).
#[test]
fn meeus_dates_to_jd() {
    for (date, jd) in [
        ("1957 October 4.81", 2436116.31),
        ("333 January 27.5", 1842713.0),
        ("2000 January 1.5", 2451545.0),
        ("1999 January 1.0", 2451179.5),
        ("1987 January 27.0", 2446822.5),
        ("1987 June 19.5", 2446966.0),
        ("1988 January 27.0", 2447187.5),
        ("1988 June 19.5", 2447332.0),
        ("1900 January 1.0", 2415020.5),
        ("1600 January 1.0", 2305447.5),
        ("1600 December 31.0", 2305812.5),
        ("837 April 10.3", 2026871.8),
        ("-123 December 31.0", 1676496.5),
        ("-122 January 1.0", 1676497.5),
        ("-1000 July 12.5", 1356001.0),
        ("-1000 February 29.0", 1355866.5),
        ("-1001 August 17.9", 1355671.4),
        ("-4712 January 1.5", 0.0),
    ] {
        assert_eq!(one(date).jd, jd, "{date}");
    }
}

// Same source, example 7.c and the exercise after it (28.63 May -584 is 15:07:12), and
// examples 7.e to 7.g for the weekday and the day of the year.
#[test]
fn meeus_jd_to_dates() {
    for (jd, date, time) in [
        ("2436116.31", "1957-10-04", "19:26:24"),
        ("1842713", "0333-01-27", "12:00:00"),
        ("1507900.13", "-0584-05-28", "15:07:12"),
    ] {
        let c = one(jd);
        assert_eq!((c.date.as_str(), c.time.as_str()), (date, time), "{jd}");
    }
    assert_eq!(one("2434923.5").weekday, "Wednesday");
    assert_eq!(one("1978-11-14").day_of_year, 318);
    assert_eq!(one("1988-04-22").day_of_year, 113);
}

// Source: US Naval Observatory, "Converting Between Julian Dates and Gregorian Calendar
// Dates" (aa.usno.navy.mil/faq/JD_formula) and "Julian Date Converter" (/data/JulianDate).
#[test]
fn usno() {
    for (date, jd) in [
        ("1978-01-01", 2443509.5),
        ("1978-07-21 15:00", 2443711.125),
        ("1877-08-11 7:30", 2406842.8125),
        ("1582-10-04", 2299159.5),
        ("1582-10-15", 2299160.5),
    ] {
        assert_eq!(one(date).jd, jd, "{date}");
    }
    assert_eq!(one("1970-01-01").jdn, 2440588);
    assert_eq!(one("1582-10-04").weekday, "Thursday");
    assert_eq!(one("1582-10-15").weekday, "Friday");
}

// Source: answers of the NASA/JPL JD Date/Time Converter API (ssd-api.jpl.nasa.gov/jd_cal.api),
// retrieved 2026-12-24.
#[test]
fn jpl() {
    for (jd, date, time, weekday, day_of_year) in [
        ("JD 2451545.02135422", "2000-01-01", "12:30:45.005", "Saturday", 1),
        ("JD 0", "-4712-01-01", "12:00:00", "Monday", 1),
        ("JD -0.5", "-4712-01-01", "00:00:00", "Monday", 1),
        ("2299160", "1582-10-04", "12:00:00", "Thursday", 277),
        ("2299161", "1582-10-15", "12:00:00", "Friday", 278),
        ("1355866.5", "-1000-02-29", "00:00:00", "Wednesday", 60),
    ] {
        let c = one(jd);
        assert_eq!((c.date.as_str(), c.time.as_str(), c.weekday, c.day_of_year), (date, time, weekday, day_of_year), "{jd}");
    }
}

// Source: US Naval Observatory, "Julian Date Converter" (MJD = JD - 2400000.5); Wikipedia,
// "Julian day" (0 is 1858-11-17 00:00); ERFA, constant ERFA_DJM00 in erfam.h (51544.5 at J2000.0).
#[test]
fn modified_julian_date() {
    let c = one("MJD 0");
    assert_eq!((c.jd, c.date.as_str(), c.time.as_str()), (2400000.5, "1858-11-17", "00:00:00"));
    assert_eq!(one("2000-01-01 12:00").mjd, 51544.5);
    assert_eq!(with("51544.5", options("mjd", "", "")).unwrap().jd, 2451545.0);
}

// Source: eraCal2jd in ERFA 2.0.1 (compiled and run), proleptic Gregorian, and jcal2jd
// in jdcal 1.4.1, proleptic Julian. 80,000 more values were compared in the same way.
#[test]
fn erfa_and_jdcal() {
    let gregorian = options("", "gregorian", "");
    let julian = options("", "julian", "");
    for (date, jd) in REFERENCE_GREGORIAN {
        assert_eq!(with(date, gregorian).unwrap().jd, jd, "{date}");
    }
    for (date, jd) in REFERENCE_JULIAN {
        assert_eq!(with(date, julian).unwrap().jd, jd, "{date}");
    }
}

const REFERENCE_GREGORIAN: [(&str, f64); 6] = [
    ("-4713-11-24", -0.5),
    ("-0001-02-28", 1720752.5),
    ("0000-02-29", 1721118.5),
    ("1500-02-28", 2268981.5),
    ("1582-10-10", 2299155.5),
    ("9999-12-31", 5373483.5),
];
const REFERENCE_JULIAN: [(&str, f64); 5] = [
    ("-4712-02-29", 58.5),
    ("0000-12-31", 1721422.5),
    ("0900-02-29", 2049841.5),
    ("1582-10-10", 2299165.5),
    ("1900-02-29", 2415091.5),
];

// Source: Python's datetime.toordinal() + 1721424.5, run for these dates.
#[test]
fn month_ends_and_leap_days() {
    for (date, jd) in [("1900-02-28", 2415078.5), ("1900-03-01", 2415079.5), ("2000-02-29", 2451603.5), ("2024-02-29", 2460369.5), ("2100-03-01", 2488128.5)] {
        assert_eq!(one(date).jd, jd, "{date}");
    }
    for (date, days) in [("1900-02-29", 28), ("2023-02-29", 28), ("2024-02-30", 29), ("2024-04-31", 30), ("1900-01-32", 31)] {
        assert!(err(date).contains(&format!("has only {days} days")), "{date}");
    }
}

// ---- Input that can be read in two ways ----

#[test]
fn small_numbers_are_jd_or_mjd() {
    let e = err("60310");
    assert!(e.contains("-4547-02-13 12:00 UT") && e.contains("2024-01-01 00:00 UT") && e.contains("MJD 60310"), "{e}");
    for n in ["0", "-0.5", "2024", "999999.9", "24060"] {
        assert!(err(n).contains("number_type"), "{n}");
    }
    assert!(err("2024").contains("2024-01-31"));
    assert!(err("24060").contains("2024-060") && !err("60310").contains("2060"));
    assert_eq!(one("1000000").jd, 1e6);
    assert_eq!(with("0", options("jd", "", "")).unwrap().date, "-4712-01-01");
    // The label in the text wins over the setting.
    assert_eq!(with("MJD 0", options("jd", "", "")).unwrap().date, "1858-11-17");
    let c = with("2451545", options("mjd", "", "")).unwrap();
    assert!(noted(&c, "enter JD 2451545"));
}

#[test]
fn ordinal_dates() {
    let c = one("2024060");
    assert_eq!(c.date, "0829-07-29");
    assert!(noted(&c, "enter 2024-060"));
    assert!(!noted(&one("2024367"), "2024-367") && !noted(&one("2460060"), "enter"));
    let c = one("2024-060");
    assert!(c.date == "2024-02-29" && noted(&c, "day 60 of the year 2024"));
    assert_eq!(one("2023-365").date, "2023-12-31");
    assert!(err("2023-366").contains("days 1 to 365"));
    // 1582 had 355 days.
    assert_eq!(one("1582-278").date, "1582-10-15");
    assert_eq!(one("1582-355").date, "1582-12-31");
    assert!(err("1582-356").contains("days 1 to 355"));
}

#[test]
fn day_and_month_order() {
    let e = err("03/04/2024");
    assert!(e.contains("2024-03-04 or 2024-04-03") && e.contains("date_order"));
    assert_eq!(with("03/04/2024", options("", "", "mdy")).unwrap().date, "2024-03-04");
    assert_eq!(with("03/04/2024", options("", "", "dmy")).unwrap().date, "2024-04-03");
    for d in ["31/1/2024", "1/31/2024", "31.01.2024", "31. 1. 2024"] {
        assert_eq!(one(d).date, "2024-01-31", "{d}");
    }
    // Not 4.10 October.
    assert_eq!(with("4.10.1957", options("", "", "dmy")).unwrap().date, "1957-10-04");
}

#[test]
fn julian_or_gregorian_calendar() {
    let c = one("1066-10-14");
    assert_eq!((c.calendar, c.gregorian_date.as_str()), ("julian", "1066-10-20"));
    assert!(noted(&c, "set the calendar to gregorian"));
    assert_eq!(with("1066-10-14", options("", "gregorian", "")).unwrap().julian_calendar_date, "1066-10-08");
    assert!(err("1582-10-10").contains("1582-10-20") && err("1582-10-05").contains("left out") && err("1582-10-14").contains("left out"));
    assert_eq!(with("1582-10-05", options("", "julian", "")).unwrap().gregorian_date, "1582-10-15");
    assert!(err("1700-02-29").contains("set the calendar to julian"));
    assert_eq!(with("1700-02-29", options("", "julian", "")).unwrap().gregorian_date, "1700-03-11");
}

#[test]
fn years_before_christ() {
    // 44 BC is -43: there is no year 0 BC, but the numbering has a year 0.
    for d in ["44 BC March 15", "15 March 44 BC", "March 15, 44 B.C.", "44BC-Mar-15", "BC 44 March 15", "0044-03-15 BC", "44-03-15 BCE", "3/15/44 BC", "-43-03-15", "15 March -43", "\u{2212}0043-03-15"] {
        let c = one(d);
        assert_eq!(c.date, "-0043-03-15", "{d}");
        assert!(noted(&c, "Year -43 is 44 BC"), "{d}");
    }
    for d in ["AD 12 March 15", "15 March AD 12", "March 15 AD 12", "15 March 12 CE", "0012-03-15"] {
        assert_eq!(one(d).date, "0012-03-15", "{d}");
    }
    assert_eq!(one("1 BC Jan 1").date, "0000-01-01");
    assert!(noted(&one("0000-01-01"), "is 1 BC"));
    assert!(err("0 BC Jan 1").contains("no year 0"));
    assert!(err("-43-03-15 BC").contains("minus sign and an era"));
    assert!(err("-0000-01-01").contains("without a minus sign"));
    assert!(err("10/12/30 BC").contains("not clear which number"));
}

#[test]
fn short_years() {
    for d in ["4 Oct 57", "57-10-04", "4/10/57", "Oct 4", "2024-01", "Oct 2024"] {
        assert!(err(d).contains("not a full date"), "{d}");
    }
    assert_eq!(one("333-01-27").date, "0333-01-27");
}

#[test]
fn midnight_or_noon() {
    let c = one("2026-12-24");
    assert_eq!((c.jd, c.jdn), (2461398.5, 2461399));
    assert!(noted(&c, "No time was entered") && noted(&c, "At noon, the JD is 2461399"));
    let c = one("2026-12-24 11:59:59");
    assert!(c.jdn == 2461399 && noted(&c, "day 2461398 is still in progress"));
    assert_eq!(one("2026-12-24 12:00").noon_note, None);
    assert_eq!(one("2000-01-01 12:00 AM").time, "00:00:00");
    assert_eq!(one("2000-01-01 12:30 pm").time, "12:30:00");
}

#[test]
fn separators_in_numbers() {
    for n in ["2,451,545.5", "2 451 545.5", "2'451'545.5", "2\u{2019}451\u{2019}545.5", "JD 2,451,545.5"] {
        let c = one(n);
        assert!(c.jd == 2451545.5 && noted(&c, "single number 2451545.5"), "{n}");
    }
    for n in ["60,310", "2451545,5", "2.451.545", "2,451545", "2451545, 2451546", "MJD 60,310", "JD"] {
        assert!(err(n).contains("not a single plain number"), "{n}: {}", err(n));
    }
    assert!(err("2.451545e6").contains("scientific"));
    assert!(err("2451545 2451546").contains("semicolons"));
    assert!(err("20240131").contains("enter 2024-01-31"));
    assert!(err("1700000000").contains("Unix"));
}

// ---- Everything else ----

#[test]
fn time_zones() {
    for t in ["2026-12-24 12:00-05:00", "2026-12-24T12:00:00 -0500", "2026-12-24 12:00 UTC-5", "24 Dec 2026 12:00 PM -5"] {
        let c = one(t);
        assert_eq!((c.date.as_str(), c.time.as_str()), ("2026-12-24", "17:00:00"), "{t}");
        assert!(noted(&c, "Converted from 12:00:00 at UTC-05:00"), "{t}");
    }
    assert_eq!(one("2024-03-01 01:00+05:30").date, "2024-02-29");
    for t in ["2000-01-01 12:00Z", "2000-01-01 12:00 UTC", "2000-01-01T12:00:00.000+00:00", "2000-01-01 12:00 GMT"] {
        assert!(one(t).jd == 2451545.0 && one(t).notes.is_empty(), "{t}");
    }
    assert_eq!(one("2000-01-01 UTC").jd, 2451544.5);
    assert!(err("2000-01-01 12:00 EST").contains("UTC offset"));
    assert!(err("2000-01-01 12:00+15:00").contains("-14:00 to +14:00"));
    assert!(err("2000-01-01-05:00").contains("needs a time"));
    // An offset can move a date over the change of calendar.
    assert_eq!(one("1582-10-15 00:00+01:00").date, "1582-10-04");
}

#[test]
fn bad_times() {
    for t in ["2000-01-01 25:00", "2000-01-01 12:60", "2000-01-01 1:2", "2000-01-01 12:00:", "2000-01-01 12:00:00:00"] {
        assert!(err(t).contains("time that cannot be read"), "{t}");
    }
    assert!(err("2000-01-01 13:00 PM").contains("1 to 12"));
    assert!(err("2000-01-01 24:00").contains("next day"));
    assert!(err("2016-12-31 23:59:60").contains("leap second"));
    assert!(err("12:00").contains("no date"));
    assert!(err("1957 October 4.81 12:00").contains("only one"));
}

#[test]
fn weekdays_are_checked() {
    assert_eq!(one("Sat, 1 January 2000").jdn, 2451545);
    assert!(err("Mon 1 Jan 2000").contains("is a Saturday, not a Monday"));
}

#[test]
fn rounding_and_display() {
    assert_eq!(one("2000-01-01 00:00:01").jd.to_string(), "2451544.50001157");
    assert_eq!(one("2000-01-01 08:00").jd.to_string(), "2451544.83333333");
    assert_eq!(one("JD 2451544.83333333").time, "08:00:00");
    assert_eq!(one("2451545.123456789").jd.to_string(), "2451545.12345679");
    assert_eq!(one("2000-01-01 23:59:59.9999").time, "23:59:59.999");
    assert_eq!(one("2451545.4999999999").date, "2000-01-02");
    let c = one("2456293.520833");
    assert!(c.time == "00:29:59.971" && noted(&c, "2013-01-01 00:30:00 UT"));
    assert_eq!(one("JD -0.0").jd.to_string(), "0");
    // Every millisecond of a time survives the 8 decimals.
    for ms in (0..DAY_MS).step_by(9_973) {
        assert_eq!(ms_of(jd_of(LAST_DAY * DAY_MS + ms)), LAST_DAY * DAY_MS + ms);
        assert_eq!(ms_of(jd_of(FIRST_DAY * DAY_MS + ms)), FIRST_DAY * DAY_MS + ms);
    }
}

// Source for the first day: JPL, JD -1931076.5 is -9999-01-01. For the last: ERFA, 5373483.5.
#[test]
fn range_ends() {
    assert_eq!(one("-1931076.5").date, "-9999-01-01");
    assert_eq!(one("-9999-01-01").jd, -1931076.5);
    assert_eq!(one("10000 BC Jan 1").jd, -1931076.5);
    assert_eq!(one("9999-12-31").jd, 5373483.5);
    assert_eq!(one("5373484.49").date, "9999-12-31");
    for v in ["-1931076.51", "5373484.5", "9999-12-31 23:00-05:00", "99999999999999999999999", "JD -99999999"] {
        assert!(err(v).contains("out of range"), "{v}");
    }
    assert!(err("10001 BC Jan 1").contains("9999") && err("12000-01-01").contains("9999"));
}

#[test]
fn lists_and_limits() {
    let o = options("", "", "");
    let r = convert("2451545\r\n\n2000-01-02; MJD 0\t2000-01-01 12:00", o, None).unwrap();
    assert_eq!(
        report(&r),
        "JD 2451545 = 2000-01-01 12:00:00 UT\n2000-01-02 00:00:00 UT = JD 2451545.5\nMJD 0 = 1858-11-17 00:00:00 UT\n2000-01-01 12:00:00 UT = JD 2451545\n\nDates without a time are for 00:00 UT, the start of the day."
    );
    assert!(convert("2451545\nnope", o, None).unwrap_err().starts_with("Value 2: "));
    assert_eq!(convert(&"2451545\n".repeat(MAX_VALUES), o, None).unwrap().len(), MAX_VALUES);
    assert!(convert(&"2451545\n".repeat(MAX_VALUES + 1), o, None).unwrap_err().contains("501 values"));
    assert!(convert(&"9".repeat(MAX_CHARS), o, None).unwrap_err().contains("out of range"));
    assert!(convert(&"é".repeat(MAX_CHARS + 1), o, None).unwrap_err().contains("50000 characters"));
    for blank in ["", " \n;\t", "\u{FEFF}"] {
        assert!(convert(blank, o, None).unwrap_err().starts_with("Enter a date"));
    }
}

#[test]
fn now() {
    // 946728000 is 2000-01-01 12:00 UTC (Python datetime).
    let r = convert("Now", options("", "", ""), Some(946_728_000_999)).unwrap();
    assert!(r[0].jd == 2451545.0 && noted(&r[0], "current time"));
    assert!(err("now").contains("not available"));
}

#[test]
fn hostile_text() {
    for v in [
        "é😀", "JDé", "éJD", "MJ", "२४५१५४५", "2000年1月1日", "-", ".", "+", "--1", "2000--01-01", "2000-01-01-", "/1/2/2000", ":", "1:", "é:00",
        "2000-01-01 12:00é", "Janvier 1 2000", "Jan Feb 2000", "1 BC AD 2000", "1.2.3.4.5", "2000-01-01 2000-01-02", "Jan", "JD 2000-01-01",
        "2000-99999999999999999999-01", "2000-01-0.5.5", "BC", "1 2 3 BC", "T12:00", "2000-01-01T", "\u{202e}2451545",
    ] {
        assert!(!err(v).is_empty(), "{v}");
    }
    assert_eq!(one("２４５１５４５").jd, 2451545.0);
}

#[test]
fn bad_options() {
    assert!(Options::new("jdn", "", "").unwrap_err().contains("auto, jd or mjd"));
    assert!(Options::new("", "mayan", "").unwrap_err().contains("historical"));
    assert!(Options::new("", "", "ymd").unwrap_err().contains("mdy"));
}
