use super::*;

fn run(input: &str, system: &str, order: &str) -> Result<Vec<Conversion>, String> {
    convert(input, Options::new(system, order)?)
}

fn one(input: &str, system: &str) -> Conversion {
    run(input, system, "").unwrap_or_else(|e| panic!("{input}: {e}")).remove(0)
}

/// Date and time of a serial number.
fn date(input: &str, system: &str) -> String {
    let c = one(input, system);
    [c.date, c.time].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

fn serial(input: &str, system: &str) -> f64 {
    one(input, system).serial
}

fn error(input: &str, system: &str) -> String {
    run(input, system, "").expect_err(input)
}

// ---- Known answers ----

/// Source: Microsoft Support, "DATEVALUE function" (examples table) and
/// "DATE function" (January 1, 1900 is 1, January 1, 2008 is 39448).
#[test]
fn microsoft_datevalue_examples() {
    for (text, n) in [
        ("1/1/1900", 1.0),
        ("1/1/2008", 39448.0),
        ("8/22/2011", 40777.0),
        ("22-MAY-2011", 40685.0),
        ("2011/02/23", 40597.0),
        ("2011-11-03", 40850.0),
    ] {
        assert_eq!(serial(text, "excel-1900"), n, "{text}");
    }
    assert_eq!(date("39448", "excel-1900"), "2008-01-01");
    assert_eq!(date("40777", "excel-1900"), "2011-08-22");
}

/// Source: Microsoft Support, "Date systems in Excel": July 5, 2011 is 40729
/// in the 1900 system and 39267 in the 1904 system, a difference of 1,462.
#[test]
fn microsoft_date_systems() {
    assert_eq!(serial("July 5, 2011", "excel-1900"), 40729.0);
    assert_eq!(serial("July 5, 2011", "excel-1904"), 39267.0);
    assert_eq!(date("40729", "excel-1900"), "2011-07-05");
    assert_eq!(date("39267", "excel-1904"), "2011-07-05");
}

/// Source: Google Sheets API reference, DateTimeRenderOption: January 1st 1900
/// at noon is 2.5, February 1st 1900 at 3pm is 33.625.
#[test]
fn google_sheets_api_examples() {
    assert_eq!(serial("1900-01-01 12:00", "google-sheets"), 2.5);
    assert_eq!(serial("Feb 1, 1900 3:00 PM", "google-sheets"), 33.625);
    assert_eq!(date("2.5", "google-sheets"), "1900-01-01 12:00:00");
    assert_eq!(date("33.625", "google-sheets"), "1900-02-01 15:00:00");
}

/// Source: Microsoft Support, "TIMEVALUE function": 2:24 AM is 0.10, 12:00 PM
/// is 0.5 and 6:35 AM is 0.2743 (rounded). Its 0.99988426 for 23:59:59 is a
/// typo for 0.99998843 (86399 / 86400), so it is not used here.
#[test]
fn microsoft_timevalue_examples() {
    assert_eq!(serial("2:24 AM", "excel-1900"), 0.1);
    assert_eq!(serial("12:00 PM", "excel-1900"), 0.5);
    assert_eq!(format!("{:.4}", serial("6:35 AM", "excel-1900")), "0.2743");
}

/// Source: output of SheetJS SSF 0.11.2, format "yyyy-mm-dd hh:mm:ss",
/// 1900 date system.
#[test]
fn sheetjs_1900() {
    for (n, expected) in [
        ("1", "1900-01-01"),
        ("31", "1900-01-31"),
        ("59", "1900-02-28"),
        ("61", "1900-03-01"),
        ("366", "1900-12-31"),
        ("1462", "1904-01-01"),
        ("25569", "1970-01-01"),
        ("36584", "2000-02-28"),
        ("36585", "2000-02-29"),
        ("45292.5", "2024-01-01 12:00:00"),
        ("45292.520833333336", "2024-01-01 12:30:00"),
        ("45351", "2024-02-29"),
        ("45352", "2024-03-01"),
        ("45657", "2024-12-31"),
        ("73110", "2100-03-01"),
        ("2958465", "9999-12-31"),
    ] {
        assert_eq!(date(n, "excel-1900"), expected);
        assert_eq!(serial(expected, "excel-1900"), (n.parse::<f64>().unwrap() * 1e10).round() / 1e10, "{expected}");
    }
}

/// Source: output of SheetJS SSF 0.11.2 with date1904: true.
#[test]
fn sheetjs_1904() {
    for (n, expected) in [
        ("0", "1904-01-01"),
        ("1", "1904-01-02"),
        ("59", "1904-02-29"),
        ("60", "1904-03-01"),
        ("43830.5", "2024-01-01 12:00:00"),
        ("2957003", "9999-12-31"),
    ] {
        assert_eq!(date(n, "excel-1904"), expected);
        assert_eq!(serial(expected, "excel-1904"), n.parse::<f64>().unwrap());
    }
}

/// Source: Python 3.13 datetime, (date - date(1899, 12, 30)).days and strftime("%A").
#[test]
fn python_day_counts_and_weekdays() {
    for (text, n, weekday) in [
        ("1582-10-15", -115_858.0, "Friday"),
        ("1899-12-29", -1.0, "Friday"),
        ("1900-01-01", 2.0, "Monday"),
        ("1900-02-28", 60.0, "Wednesday"),
        ("1900-03-01", 61.0, "Thursday"),
        ("1970-01-01", 25_569.0, "Thursday"),
        ("9999-12-31", 2_958_465.0, "Friday"),
    ] {
        let c = one(text, "google-sheets");
        assert_eq!((c.serial, c.weekday), (n, Some(weekday)), "{text}");
        assert_eq!(date(&n.to_string(), "google-sheets"), text);
    }
}

/// Sources: Microsoft Learn, "Excel incorrectly assumes that the year 1900 is
/// a leap year" (WEEKDAY is wrong before March 1, 1900); SheetJS SSF 0.11.2
/// shows 60 as 1900-02-29 and gives Sunday for 1.
#[test]
fn leap_year_bug() {
    let c = one("60", "excel-1900");
    assert_eq!((c.date, c.time, c.weekday), (None, None, None));
    assert!(c.note.unwrap().contains("Excel shows 60 as 1900-02-29"));
    assert_eq!(serial("1900-02-29", "excel-1900"), 60.0);
    assert_eq!(serial("29 Feb 1900 12:00", "excel-1900"), 60.5);
    for system in ["excel-1904", "google-sheets"] {
        assert!(error("1900-02-29", system).contains("February 1900 has only 28 days"));
    }
    let c = one("1", "excel-1900");
    assert_eq!(c.weekday, Some("Monday"));
    let note = c.note.unwrap();
    assert!(note.contains("(Sunday here)") && note.contains("this date is 2."), "{note}");
    assert_eq!(one("61", "excel-1900").note, None);
    assert_eq!(one("60", "google-sheets").date.as_deref(), Some("1900-02-28"));
}

// ---- Behaviour ----

/// Every day in every system, against a calendar that is advanced day by day.
#[test]
fn every_day() {
    let (mut y, mut m, mut d) = (1582, 10, 15);
    for day in FIRST_GREGORIAN_DAY..=LAST_DAY {
        assert_eq!(calendar::civil(day), (y, m, d));
        assert_eq!(day_number(y, m, d), day);
        d += 1;
        if d > calendar::days_in_month(y, m) {
            (d, m) = (1, m + 1);
        }
        if m > 12 {
            (m, y) = (1, y + 1);
        }
    }
    assert_eq!((y, m, d), (10_000, 1, 1));
}

#[test]
fn zero_and_times() {
    let c = one("0", "excel-1900");
    assert_eq!((c.date, c.time.as_deref()), (None, Some("00:00:00")));
    assert_eq!(date("-0", "excel-1900"), "00:00:00");
    assert_eq!(serial("-0.0", "excel-1900").to_string(), "0");
    assert_eq!(date(".75", "excel-1900"), "18:00:00");
    assert_eq!(date("0", "google-sheets"), "1899-12-30");
    assert!(one("0.5", "google-sheets").note.unwrap().contains("time of day"));
    let c = one("12:00", "excel-1904");
    assert_eq!((c.serial, c.date, c.time.as_deref()), (0.5, None, Some("12:00:00")));
    assert_eq!(serial("12:00 am", "excel-1900"), 0.0);
    assert_eq!(date("2024-01-01 00:00", "excel-1900"), "2024-01-01 00:00:00");
}

#[test]
fn fractions_are_free_of_noise() {
    assert_eq!(serial("2024-01-01 12:30", "excel-1900").to_string(), "45292.5208333333");
    assert_eq!(serial("2024-01-01 02:24", "excel-1900").to_string(), "45292.1");
    // 81367 / 86400 = 0.94174768518..., which an f64 of this size rounds down.
    assert_eq!(serial("8605-07-13 22:36:07", "excel-1900").to_string(), "2449146.94174769");
    assert_eq!(serial("00:00:00.001", "excel-1900").to_string(), "0.000000011574074");
    // Nearest millisecond, with the whole second in a note.
    let c = one("45292.52083", "excel-1900");
    assert_eq!(c.time.as_deref(), Some("12:29:59.712"));
    assert!(c.note.unwrap().contains("this is 2024-01-01 12:30:00."));
    // Rounding carries into the next day.
    assert_eq!(date("45291.99999999999", "excel-1900"), "2024-01-01");
    assert!(one("45291.999999", "excel-1900").note.unwrap().contains("this is 2024-01-01 00:00:00."));
    assert!(error("2958465.99999999999", "excel-1900").contains("outside the range"));
    assert_eq!(one("2958465.999999", "excel-1900").note, None);
    assert_eq!(serial("2024-01-01T12:00:00.0009", "excel-1900"), 45292.5);
    // Any whole second survives, whatever the day.
    for s in (0..86_400).step_by(7) {
        let t = clock(s * 1000);
        let n = serial(&format!("9999-12-31 {t}"), "excel-1900");
        assert_eq!(date(&n.to_string(), "excel-1900"), if s == 0 { "9999-12-31".into() } else { format!("9999-12-31 {t}") });
    }
}

#[test]
fn date_formats() {
    for text in [
        "2024-01-31", "2024/1/31", "2024.01.31", "1/31/2024", "31/1/2024", "31.01.2024", "31-01-2024", "31 Jan 2024",
        "31-jan-2024", "January 31, 2024", "Jan. 31st, 2024", "2024-Jan-31", "Wednesday, January 31, 2024", "Wed 31 Jan 2024",
        "２０２４－０１－３１", "\u{feff}2024\u{2011}01\u{2011}31 ",
    ] {
        assert_eq!(serial(text, "excel-1900"), 45322.0, "{text}");
    }
    for text in ["2024-01-31T18:00", "2024-01-31 18:00:00", "1/31/2024 6:00 PM", "31 Jan 2024, 6:00pm", "2024-01-31 6:00\u{202f}p.m."] {
        assert_eq!(serial(text, "excel-1900"), 45322.75, "{text}");
    }
}

#[test]
fn day_and_month_order() {
    let serial = |text, order| run(text, "", order).map(|r| r[0].serial);
    let e = serial("03/04/2024", "").unwrap_err();
    assert!(e.contains("could be 2024-03-04 or 2024-04-03") && e.contains("date_order"), "{e}");
    assert!(serial("3.4.2024", "auto").is_err());
    assert_eq!(serial("03/04/2024", "mdy"), Ok(45355.0));
    assert_eq!(serial("03/04/2024", "dmy"), Ok(45385.0));
    assert_eq!(serial("4/4/2024", ""), Ok(45386.0));
    assert!(serial("31/01/2024", "mdy").unwrap_err().contains("there is no month 31"));
    assert_eq!(serial("2024-03-04", "dmy"), Ok(45355.0));
}

#[test]
fn errors_say_what_to_do() {
    for (input, system, part) in [
        ("", "", "Enter a serial number"),
        ("45,292", "", "without thousands separators"),
        ("45 292", "", "without thousands separators"),
        ("45292, 45293", "", "separate them with semicolons"),
        ("45292,5", "", "a dot for decimals"),
        ("4.5E4", "", "scientific notation"),
        ("-1", "", "google-sheets"),
        ("-1", "excel-1904", "google-sheets"),
        ("-1.25", "google-sheets", "Enter a whole number"),
        ("-115859", "google-sheets", "-115858 to 2958465"),
        ("2958466", "", "0 to 2958465"),
        ("2957004", "excel-1904", "0 to 2957003"),
        ("20240131", "", "enter 2024-01-31"),
        ("20241331", "", "outside the range"),
        ("1704067200", "", "Unix timestamp"),
        ("99999999999999999999999999", "", "outside the range"),
        ("1899-12-31", "", "before 1900-01-01"),
        ("1903-12-31", "excel-1904", "before 1904-01-01"),
        ("1582-10-14", "google-sheets", "before 1582-10-15"),
        ("0000-01-01", "google-sheets", "before 1582-10-15"),
        ("1850-06-01 10:00", "google-sheets", "without a time"),
        ("2023-02-29", "", "February 2023 has only 28 days"),
        ("2100-02-29", "", "February 2100 has only 28 days"),
        ("2024-04-31", "", "April 2024 has only 30 days"),
        ("2024-13-01", "", "no month 13"),
        ("2024-01-00", "", "January 2024"),
        ("1/2/24", "", "four digits"),
        ("31 Jan", "", "four digits"),
        ("Jan 2024", "", "Enter the day"),
        ("2024-01-01T10:00:00Z", "", "UTC offset"),
        ("2024-01-01T10:00:00+02:00", "", "UTC offset"),
        ("2024-01-01 10:00 UTC", "", "UTC offset"),
        ("2024-01-01 24:00", "", "outside 00:00:00"),
        ("2024-01-01 13:00 PM", "", "2:30 PM"),
        ("2024-01-01 1:2", "", "2:30 PM"),
        ("Monday, January 31, 2024", "", "is a Wednesday"),
        ("31 März 2024", "", "must be in English"),
        ("inf", "", "not a serial number"),
        ("日本語😀", "", "not a serial number"),
        ("é:é", "", "2:30 PM"),
        ("45292; hello", "", "Value 2: \"hello\""),
        (".", "", "not a serial number"),
    ] {
        let e = error(input, system);
        assert!(e.contains(part), "{input}: {e}");
    }
    assert!(Options::new("1900", "").unwrap_err().contains("excel-1900"));
    assert!(Options::new("", "ymd").unwrap_err().contains("mdy"));
}

#[test]
fn doubtful_readings_get_a_note() {
    let note = |s| one(s, "excel-1900").note.unwrap_or_default();
    assert!(note("2024").contains("not as a year"));
    assert!(note("45.292").contains("enter 45292"));
    assert_eq!(note("45292.125"), "");
    assert_eq!(note("45292"), "");
}

#[test]
fn limits() {
    let list = "45292\n".repeat(MAX_VALUES);
    assert_eq!(run(&list, "", "").unwrap().len(), MAX_VALUES);
    assert!(run(&(list + "1"), "", "").unwrap_err().contains("at most 2000"));
    let long = |n: usize| format!("0.{}", "5".repeat(n - 2));
    assert_eq!(date(&long(MAX_CHARS), "excel-1900"), "13:20:00");
    assert!(error(&long(MAX_CHARS + 1), "").contains("longer than 100000"));
    assert!(error(&"é".repeat(MAX_CHARS), "").len() < 400);
    assert!(error(&"\u{301}:".repeat(MAX_CHARS / 2), "").len() < 400);
}

#[test]
fn reports() {
    let show = |input, system| {
        let options = Options::new(system, "").unwrap();
        report(&convert(input, options).unwrap(), options)
    };
    assert_eq!(show("45292.5", ""), "2024-01-01 12:00:00\n\nWeekday: Monday\nDate system: Excel 1900");
    assert_eq!(show("1/31/2024", ""), "45322\n\nRead as: 2024-01-31\nWeekday: Wednesday\nDate system: Excel 1900");
    assert_eq!(show("12:00", "excel-1904"), "0.5\n\nRead as: 12:00\nDate system: Excel 1904");
    assert!(show("60", "").starts_with("not a real date\n"));
    assert_eq!(
        show("45292; 31 Jan 2024; 6:00", "google-sheets"),
        "45292 = 2024-01-01\n2024-01-31 = 45322\n6:00 = 0.25"
    );
    assert!(show("60;61", "").starts_with("60 = not a real date\n  Note: Excel"));
}
