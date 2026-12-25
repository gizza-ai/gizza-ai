use super::*;

fn today() -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(2026, 12, 25)
}

fn go(input: Input) -> Result<Count, String> {
    calculate(&input, today())
}

/// Both dates counted, Saturday and Sunday off.
fn span<'a>(start_date: &'a str, end_date: &'a str, holidays: &'a str) -> Input<'a> {
    Input { start_date, end_date, holidays, ..Input::default() }
}

fn days(start: &str, end: &str, holidays: &str) -> i64 {
    go(span(start, end, holidays)).unwrap().business_days
}

/// The dates a holiday list is read as.
fn list(holidays: &str) -> Vec<String> {
    let c = go(span("2026-01-01", "2026-12-31", holidays)).unwrap();
    let mut all = [c.holidays_on_working_days, c.holidays_on_days_off, c.holidays_outside_range].concat();
    all.sort();
    all
}

fn list_error(holidays: &str) -> String {
    go(span("2026-01-01", "2026-12-31", holidays)).unwrap_err()
}

fn custom(custom_weekend: &str) -> Result<Count, String> {
    go(Input { custom_weekend, ..span("2026-01-05", "2026-01-11", "") })
}

fn noted(c: &Count, text: &str) -> bool {
    c.notes.iter().any(|n| n.contains(text))
}

// ---- Known answers ----

/// The example table on Microsoft's NETWORKDAYS page (support.microsoft.com, "NETWORKDAYS
/// function"): 110, 109 and 107.
#[test]
fn excel_networkdays_examples() {
    assert_eq!(days("2012-10-01", "2013-03-01", ""), 110);
    assert_eq!(days("2012-10-01", "2013-03-01", "2012-11-22"), 109);
    assert_eq!(days("2012-10-01", "2013-03-01", "2012-11-22, 2012-12-04, 2013-01-21"), 107);
}

/// The examples on Microsoft's NETWORKDAYS.INTL page: 22, -21, and 22 for a Friday and Saturday
/// weekend with a holiday list in the notation of a formula.
#[test]
fn excel_networkdays_intl_examples() {
    assert_eq!(days("2006-01-01", "2006-01-31", ""), 22);
    assert_eq!(days("2006-02-28", "2006-01-31", ""), -21);
    let gulf = Input { weekend_days: "fri-sat", ..span("2006-01-01", "2006-02-01", r#"{"2006/1/2","2006/1/16"}"#) };
    assert_eq!(go(gulf).unwrap().business_days, 22);
}

/// The last example there has the weekend "0010001" (Wednesday and Sunday). The page says 22,
/// but 32 days less 5 Wednesdays, 5 Sundays and 2 holidays are 20, which is also what
/// numpy.busday_count 2.5.5 gives (weekmask 1101110).
#[test]
fn excel_weekend_pattern() {
    let i = Input { custom_weekend: "0010001", ..span("2006-01-01", "2006-02-01", "2006-01-02, 2006-01-16") };
    let c = go(i).unwrap();
    assert_eq!((c.business_days, c.weekend_days_excluded, c.holidays_excluded), (20, 10, 2));
    assert_eq!(c.days_off, ["Wednesday", "Sunday"]);
}

/// The examples in the numpy.busday_count manual: 21 weekdays in January 2011, 260 weekdays in
/// 2011 and 53 Saturdays in 2011. NumPy leaves out the end date.
#[test]
fn numpy_manual_examples() {
    let numpy = |start_date, end_date, custom_weekend| {
        go(Input { start_date, end_date, custom_weekend, include_dates: "start_only", ..Input::default() }).unwrap().business_days
    };
    assert_eq!(numpy("2011-01-01", "2011-02-01", ""), 21);
    assert_eq!(numpy("2011-01-01", "2012-01-01", ""), 260);
    assert_eq!(numpy("2011-01-01", "2012-01-01", "Mon to Fri, Sun"), 53);
}

/// Published by omnicalculator.com for May 2021 (21, and 26 with only Sundays off) and for the
/// whole of 2021 (261).
#[test]
fn omni_examples() {
    assert_eq!(days("2021-05-01", "2021-05-31", ""), 21);
    assert_eq!(days("2021-01-01", "2021-12-31", ""), 261);
    let six_days = Input { weekend_days: "sun-only", ..span("2021-05-01", "2021-05-31", "") };
    assert_eq!(go(six_days).unwrap().business_days, 26);
}

/// Shown by workingdays.us: from 25 to 31 December 2026 there are 7 days, 4 working days,
/// 2 weekend days and 1 public holiday.
#[test]
fn workingdays_us_example() {
    let c = go(span("2026-12-25", "2026-12-31", "2026-12-25")).unwrap();
    assert_eq!((c.calendar_days, c.business_days, c.weekend_days_excluded, c.holidays_excluded), (7, 4, 2, 1));
}

/// Made with numpy.busday_count 2.5.5 from random dates; the ends were moved by a day where they
/// are not counted.
#[test]
fn numpy_reference_table() {
    for (start_date, end_date, include_dates, weekend_days, custom_weekend, holidays, expected) in NUMPY {
        let i = Input { start_date, end_date, include_dates, weekend_days, custom_weekend, holidays };
        assert_eq!(go(i).unwrap().business_days, expected, "{i:?}");
    }
}

#[rustfmt::skip]
const NUMPY: [(&str, &str, &str, &str, &str, &str, i64); 24] = [
    ("2022-03-02", "2022-04-12", "neither", "sun-only", "", "2022-04-02, 2022-02-23, 2022-04-18, 2022-04-02", 33),
    ("2012-02-14", "2012-02-02", "neither", "fri-sat", "", "", -7),
    ("2026-08-14", "2026-07-20", "both", "sat-sun", "0100011", "2026-07-18", -16),
    ("2001-11-12", "2001-09-13", "both", "fri-sat", "", "2001-09-24, 2001-10-10", -41),
    ("9366-12-11", "9366-12-31", "both", "none", "", "9366-12-25, 9366-12-20, 9366-12-02", 19),
    ("3256-03-08", "3256-02-10", "both", "fri-only", "", "3256-01-31, 3256-03-09, 3256-03-14, 3256-03-16, 3256-02-21, 3256-02-04, 3256-02-19, 3256-02-22, 3256-02-19", -21),
    ("2033-03-04", "2033-03-04", "both", "sat-sun", "", "2033-03-05, 2033-03-06, 2033-02-22, 2033-03-11, 2033-03-07, 2033-03-05, 2033-03-06, 2033-03-12, 2033-02-22, 2033-03-08, 2033-02-23", 1),
    ("2007-08-19", "2007-07-05", "both", "sat-sun", "Thu, Fri, Sat, Sun", "2007-08-09, 2007-07-27, 2007-08-23, 2007-07-08, 2007-08-11, 2007-08-01, 2007-06-29, 2007-08-19", -17),
    ("5495-12-07", "5495-12-12", "neither", "fri-sat", "", "5495-12-05, 5495-12-19, 5495-12-14, 5495-11-29, 5495-12-06", 4),
    ("1997-01-06", "1997-01-26", "both", "sat-sun", "Mon, Tue, Wed, Sat", "1996-12-30, 1997-01-01", 9),
    ("2026-06-01", "2026-04-06", "both", "sat-sun", "Wed, Thu, Sat", "2026-05-19, 2026-04-14, 2026-04-03, 2026-03-31, 2026-05-29, 2026-05-08, 2026-04-22, 2026-05-19", -29),
    ("2001-11-29", "2001-12-19", "end_only", "sun-only", "", "2001-11-28, 2001-11-22, 2001-12-15, 2001-12-07, 2001-11-28", 15),
    ("2005-03-10", "2005-03-16", "end_only", "sat-sun", "Thu, Fri, Sun", "2005-03-08, 2005-03-09, 2005-03-15, 2005-03-12, 2005-03-04, 2005-03-03, 2005-03-12", 2),
    ("2006-02-04", "2006-02-24", "end_only", "sat-sun", "1110100", "2006-02-26, 2006-03-01, 2006-02-26, 2006-02-17, 2006-02-26", 8),
    ("2021-11-29", "2021-12-27", "neither", "sat-sun", "1000011", "2022-01-03, 2021-12-31, 2021-12-06, 2021-12-20, 2021-12-05, 2022-01-02, 2022-01-03, 2021-12-07", 15),
    ("2006-01-10", "2006-01-24", "both", "thu-fri", "", "2006-01-17, 2006-01-29, 2006-01-18, 2006-02-01, 2006-01-22", 8),
    ("2026-08-24", "2026-08-08", "both", "sat-sun", "Thu, Fri, Sun", "2026-08-19, 2026-08-31, 2026-08-07, 2026-08-31, 2026-08-08, 2026-08-19", -8),
    ("2032-10-25", "2032-10-01", "both", "sat-sun", "Mon, Wed, Thu, Fri, Sun", "2032-10-28, 2032-10-24, 2032-11-02, 2032-10-17, 2032-10-10, 2032-10-30, 2032-10-26, 2032-10-31, 2032-10-08", -7),
    ("3420-08-23", "3420-09-07", "end_only", "sat-sun", "1110100", "3420-08-24, 3420-08-15, 3420-09-12, 3420-08-27, 3420-08-23, 3420-08-16, 3420-08-21, 3420-08-20, 3420-09-02, 3420-08-24", 4),
    ("2027-04-11", "2027-04-10", "start_only", "fri-only", "", "2027-04-18, 2027-04-18", -1),
    ("2023-07-22", "2023-05-23", "start_only", "thu-fri", "", "2023-05-27, 2023-07-22, 2023-06-29, 2023-05-17, 2023-07-22, 2023-07-30", -40),
    ("7470-01-18", "7470-01-01", "neither", "thu-fri", "", "7470-01-17, 7470-01-17", -11),
    ("2023-02-22", "2023-02-21", "both", "sun-only", "", "2023-02-26, 2023-02-17, 2023-02-15, 2023-03-02, 2023-02-13, 2023-02-22, 2023-03-04, 2023-02-11, 2023-02-23, 2023-02-26", -1),
    ("2038-05-24", "2038-04-12", "start_only", "sat-sun", "Tue, Fri, Sat, Sun", "2038-04-29, 2038-06-03, 2038-04-16, 2038-05-03, 2038-04-20, 2038-05-02", -16),
];

/// Leap days and month ends. Numbers from numpy.busday_count 2.5.5.
#[test]
fn leap_days_and_long_ranges() {
    assert_eq!(days("2024-02-26", "2024-03-01", ""), 5);
    assert_eq!(days("2023-02-27", "2023-03-01", ""), 3);
    // 1900 was not a leap year, although Excel has a 29 February 1900.
    assert_eq!(days("1900-02-26", "1900-03-02", ""), 5);
    assert_eq!(days("2024-02-29", "2024-02-29", "2024-02-29"), 0);
    assert_eq!(days("1600-01-01", "9999-12-31", ""), 2_191_455);
    assert!(go(span("2023-02-29", "2023-03-01", "")).unwrap_err().contains("February 2023 has the days 1 to 28"));
}

/// The breakdown always adds up, against counting day by day.
#[test]
fn breakdown_adds_up() {
    let start = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
    let list = "2026-11-26, 2026-12-25, 2026-12-26, 2026-11-26, 2027-01-01";
    for a in 0..20u64 {
        for b in 0..70u64 {
            for include in INCLUDE {
                let (s, e) = (start + chrono::Days::new(a), start + chrono::Days::new(b));
                let (s_text, e_text) = (s.to_string(), e.to_string());
                let c = go(Input { include_dates: include, ..span(&s_text, &e_text, list) }).unwrap();
                assert_eq!(c.calendar_days, c.weekend_days_excluded + c.holidays_excluded + c.business_days.abs());
                let counted = start.iter_days().take(70).filter(|d| {
                    let ends = (*d != s || matches!(include, "both" | "start_only")) && (*d != e || matches!(include, "both" | "end_only"));
                    *d >= s.min(e) && *d <= s.max(e) && ends && d.weekday().num_days_from_monday() < 5 && !list.contains(&d.to_string())
                });
                assert_eq!(c.business_days, counted.count() as i64 * if e < s { -1 } else { 1 }, "{s} {e} {include}");
            }
        }
    }
}

// ---- Traps ----

/// 26 December 2026 is a Saturday.
#[test]
fn holiday_on_a_weekend_is_not_subtracted_twice() {
    let c = go(span("2026-12-01", "2026-12-31", "2026-12-25, 2026-12-26, 2026-12-25, 2027-01-01")).unwrap();
    assert_eq!((c.business_days, c.holidays_excluded), (22, 1));
    assert_eq!(c.holidays_on_working_days, ["2026-12-25"]);
    assert_eq!(c.holidays_on_days_off, ["2026-12-26"]);
    assert_eq!(c.holidays_outside_range, ["2027-01-01"]);
    assert!(noted(&c, "not subtracted again") && noted(&c, "outside the counted dates") && noted(&c, "(1 left out)"));
}

#[test]
fn holidays_come_only_from_the_list() {
    let c = go(span("2026-12-25", "2026-12-25", "")).unwrap();
    assert_eq!(c.business_days, 1);
    assert!(noted(&c, "public holidays count as business days"));
}

/// Monday to Friday.
#[test]
fn which_ends_count() {
    let count = |a, b, include_dates| go(Input { include_dates, ..span(a, b, "") }).unwrap();
    for (include, n, words) in [
        ("both", 5, "counting both dates"),
        ("start_only", 4, "counting the start date but not the end date"),
        ("end_only", 4, "counting the end date but not the start date"),
        ("neither", 3, "counting neither of these dates"),
    ] {
        let c = count("2026-01-05", "2026-01-09", include);
        assert_eq!(c.business_days, n);
        assert!(c.summary.contains(words), "{}", c.summary);
        assert_eq!(count("2026-01-09", "2026-01-05", include).business_days, -n);
        // Friday to Monday: the uncounted end decides which day is left.
        assert_eq!(count("2026-01-09", "2026-01-12", include).business_days, [2, 1, 1, 0][INCLUDE.iter().position(|i| *i == include).unwrap()]);
        let same = count("2026-01-05", "2026-01-05", include);
        assert_eq!((same.business_days, noted(&same, "same day")), if include == "both" { (1, false) } else { (0, true) });
    }
    // A holiday on an end that is not counted has no effect.
    let c = go(Input { include_dates: "start_only", ..span("2026-01-05", "2026-01-09", "2026-01-09") }).unwrap();
    assert_eq!((c.business_days, c.holidays_outside_range.len()), (4, 1));
    assert!(go(Input { include_dates: "yes", ..span("2026-01-05", "2026-01-09", "") }).unwrap_err().contains("both, start_only"));
}

#[test]
fn summary_and_report() {
    let c = go(span("2026-12-18", "2027-01-15", "2026-12-25, 2026-12-26, 2027-01-01")).unwrap();
    // 19: numpy.busday_count 2.5.5.
    let expected = "\
19 business days
from Friday, 18 December 2026 to Friday, 15 January 2027, counting both dates.

Calendar days: 29
Weekend days (Saturday, Sunday): -8
Holidays: -2
Business days: 19

Holidays subtracted: 2026-12-25, 2027-01-01
Holidays on a day off: 2026-12-26

Note: 1 holiday is on a weekly day off anyway and not subtracted again. If another day is off instead, add its date to the list.";
    assert_eq!(c.report(), expected);
    assert!(go(span("2026-01-05", "2026-01-05", "")).unwrap().summary.starts_with("1 business day from"));
    assert!(go(span("2026-01-05", "2026-01-02", "")).unwrap().report().starts_with("-2 business days\n"));
    let many: Vec<String> = (1..=31).map(|d| format!("2026-01-{d:02}")).chain(["2026-02-02".into(), "2026-02-03".into()]).collect();
    let c = go(Input { weekend_days: "none", ..span("2026-01-01", "2026-12-31", &many.join(",")) }).unwrap();
    assert!(c.report().contains("2026-01-30 and 3 more"));
    assert_eq!(c.holidays_on_working_days.len(), 33);
}

// ---- Input with two readings; listed in the notes of this tool ----

#[test]
fn input_with_two_readings() {
    let start = |s: &str| go(span(s, "2026-12-31", "")).map(|c| c.start_date);
    // 1. March or April.
    let e = start("03/04/2026").unwrap_err();
    assert!(e.contains("2026-03-04 (month first) or 2026-04-03 (day first)"), "{e}");
    assert!(list_error("25/12/2026, 03-04-2026").contains("date 2: \"03-04-2026\" could be"));
    // Only one reading is a date.
    assert_eq!(start("25/12/2026").unwrap(), "2026-12-25");
    assert_eq!(start("12/25/2026").unwrap(), "2026-12-25");
    assert_eq!(start("05/05/2026").unwrap(), "2026-05-05");
    // 2. Dots: day first, with a note.
    let c = go(span("03.10.2026", "2026-12-31", "")).unwrap();
    assert!(c.start_date == "2026-10-03" && noted(&c, "day.month.year: 03.10.2026 is 2026-10-03"));
    // 3. A year of two digits.
    for s in ["01/02/03", "12/25/26", "25.12.26", "5 Jan 26", "26-01-05"] {
        assert!(start(s).unwrap_err().contains("no year with four digits"), "{s}");
    }
    // 4. No year: this year, or every year?
    assert!(list_error("Dec 25").contains("not a full date"));
    // 5. The comma of a date, or between two dates.
    assert_eq!(list("July 3, 2026, December 25, 2026"), ["2026-07-03", "2026-12-25"]);
    assert_eq!(list("Friday, July 3, 2026; 25 December, 2026"), ["2026-07-03", "2026-12-25"]);
    // 6. Two holidays, or every day between them?
    for s in ["2026-12-24 - 2026-12-31", "2026-12-24 to 2026-12-31", "2026-12-24 2026-12-31", "2026-12-24..2026-12-31", "24-26 December 2026"] {
        assert!(list_error(s).contains("without names, ranges or countries"), "{s}");
    }
    // 7. A pair of days, or all days between them?
    let e = custom("wed-sun").unwrap_err();
    assert!(e.contains("Wednesday and Sunday only, or all days from Wednesday to Sunday"), "{e}");
    assert_eq!(custom("wed to sun").unwrap().days_off.len(), 5);
    assert_eq!(custom("fri-sat").unwrap().days_off, ["Friday", "Saturday"]);
    // 8. The days off, or the days worked?
    let c = custom("Mon to Fri").unwrap();
    assert!(c.business_days == 2 && noted(&c, "days off, not the days worked. Only Saturday, Sunday count"));
    assert!(noted(&custom("1111100").unwrap(), "1 is a day off. Days off: Monday, Tuesday, Wednesday, Thursday, Friday."));
    // 9. Excel's weekend number 1 is Saturday and Sunday, 7 is Friday and Saturday, 11 is Sunday.
    for s in ["1", "7", "11", "0011", "0000012"] {
        assert!(custom(s).unwrap_err().contains("only a number"), "{s}");
    }
    // 10. One letter for a day.
    for s in ["S", "T, T", "MWF"] {
        assert!(custom(s).unwrap_err().contains("not a day of the week"), "{s}");
    }
    // 11. A weekday that does not match the date. 5 January 2026 is a Monday.
    assert!(start("Tuesday 5 January 2026").unwrap_err().contains("is a Monday, not a Tuesday"));
    // 12. A time near midnight could move the date to another zone.
    let c = go(span("2026-01-05T23:30:00-05:00", "2026-01-09T00:00:00.000Z", "")).unwrap();
    assert!(c.business_days == 5 && noted(&c, "without converting time zones"));
    // 13. Serial numbers of spreadsheets and timestamps.
    for s in ["46027", "1767571200"] {
        assert!(start(s).unwrap_err().contains("only a number"), "{s}");
    }
    // 14. A preset and other days at once.
    let c = go(Input { weekend_days: "fri-sat", custom_weekend: "Mon", ..span("2026-01-05", "2026-01-11", "") }).unwrap();
    assert!(c.business_days == 6 && noted(&c, "custom_weekend replaces weekend_days (fri-sat). Days off: Monday."));
}

// ---- Reading dates and days ----

#[test]
fn date_forms() {
    for s in [
        "2026-01-05", "2026-1-5", "20260105", "2026/01/05", "2026.01.05", "5 January 2026", "5 Jan 2026", "January 5, 2026", "Jan. 5, 2026",
        "5th of January 2026", "Monday, 5 January 2026", "Mon Jan 5 2026", "5-Jan-2026", "2026 Jan 5", "  2026-01-05\n", "2026–01–05", "２０２６-01-05",
        "\u{FEFF}2026-01-05", "5\u{A0}January\u{A0}2026", "2026-01-05 17:00", "2026-01-05T17:00:00+02:00", "2026-01-05 5:00 PM",
    ] {
        assert_eq!(go(span(s, "2026-01-05", "")).map(|c| c.start_date), Ok("2026-01-05".into()), "{s}");
        // Newlines separate holidays; everything else is read the same way there.
        assert_eq!(list(s), ["2026-01-05"], "{s}");
    }
}

#[test]
fn bad_dates() {
    for (s, text) in [
        ("", "Enter start_date"),
        ("  ", "Enter start_date"),
        ("2026-13-01", "no month 13"),
        ("2026-00-10", "no month 0"),
        ("2026-04-31", "April 2026 has the days 1 to 30, not 31"),
        ("20260431", "April 2026 has the days 1 to 30, not 31"),
        ("2026-01-00", "not 0"),
        ("1582-12-31", "from 1583 to 9999"),
        ("0000-01-01", "from 1583 to 9999"),
        ("12026-01-05", "from 1583 to 9999"),
        ("99999999999999999999-01-05", "from 1583 to 9999"),
        ("-2026-01-05", "cannot be read"),
        ("2026-01/05", "cannot be read"),
        ("2026", "not a full date"),
        ("Jan 2026", "not a full date"),
        ("2026-01", "not a full date"),
        ("5 März 2026", "cannot be read"),
        ("٢٠٢٦-٠١-٠٥", "cannot be read"),
        ("2026年1月5日", "cannot be read"),
        ("next monday", "cannot be read"),
        ("2026-01-05 25:00", "without a time"),
        ("2026-01-05 10:75", "without a time"),
        ("10:30", "without a time"),
        ("é😀\u{301}", "cannot be read"),
        ("1,500", "not a full date"),
    ] {
        let e = go(span(s, "2026-01-05", "")).unwrap_err();
        assert!(e.contains(text), "{s}: {e}");
    }
    assert!(go(span("2026-01-05", "", "")).unwrap_err().contains("Enter end_date"));
    assert!(go(span("2026-01-05", "x", "")).unwrap_err().starts_with("end_date: "));
}

#[test]
fn relative_dates() {
    let c = go(span("yesterday", "Tomorrow", "")).unwrap();
    assert_eq!((c.start_date.as_str(), c.end_date.as_str()), ("2026-12-24", "2026-12-26"));
    assert!(noted(&c, "tomorrow is 2026-12-26"));
    assert_eq!(go(span("today", "today", "")).unwrap().start_date, "2026-12-25");
    assert!(go(span("today", "now", "")).is_err());
    // Dots mean day first, always.
    assert!(go(span("1.13.2026", "2026-01-30", "")).unwrap_err().contains("no month 13"));
    assert_eq!(go(span("13.1.2026", "2026-01-30", "")).unwrap().start_date, "2026-01-13");
    assert!(calculate(&span("today", "2026-01-05", ""), None).unwrap_err().contains("not available"));
}

#[test]
fn holiday_lists() {
    let two = ["2026-07-03", "2026-12-25"];
    for s in [
        "2026-07-03,2026-12-25", "2026-07-03;2026-12-25", "2026-07-03\n2026-12-25\n", "2026-07-03\r\n\r\n2026-12-25", "2026-07-03\t2026-12-25",
        "2026-07-03, ,2026-12-25,", r#"["2026-07-03", "2026-12-25"]"#, "20261225, 3 July 2026", "2026-12-25T00:00:00Z, 2026-07-03",
    ] {
        assert_eq!(list(s), two, "{s:?}");
    }
    for s in ["Christmas", "US", "2026-12-25 Christmas Day", "2026-02-30", "today", "none"] {
        assert!(list_error(s).starts_with("holidays, date 1: "), "{s}");
    }
    assert!(list_error("2026-07-03, 2026-12-25, x").starts_with("holidays, date 3: "));
}

#[test]
fn days_off() {
    for (s, expected) in [
        ("Sun", &["Sunday"][..]),
        ("sundays", &["Sunday"]),
        ("Sun-only", &["Sunday"]),
        ("sun-only, fri", &["Friday", "Sunday"]),
        ("Sa Su", &["Saturday", "Sunday"]),
        ("Weds, thurs & Tues", &["Tuesday", "Wednesday", "Thursday"]),
        ("Saturday and Sunday", &["Saturday", "Sunday"]),
        ("sun/mon", &["Monday", "Sunday"]),
        ("fri-sat-sun", &["Friday", "Saturday", "Sunday"]),
        ("Sat through Mon", &["Monday", "Saturday", "Sunday"]),
        ("0000011", &["Saturday", "Sunday"]),
        ("0000000", &[]),
        ("None", &[]),
    ] {
        assert_eq!(custom(s).map(|c| c.days_off), Ok(expected.to_vec()), "{s}");
    }
    for s in ["sat-", "-sat", "to sat", "sat to", "weekend", "every other fri", "Samstag", "é", ",", "sat 3"] {
        assert!(custom(s).unwrap_err().contains("List the days off by name"), "{s}");
    }
    let c = custom("1111111").unwrap();
    assert!(c.business_days == 0 && noted(&c, "no business days"));
    for (weekend_days, expected) in WEEKENDS.into_iter().zip([5, 5, 5, 6, 6, 7]) {
        assert_eq!(go(Input { weekend_days, ..span("2026-01-05", "2026-01-11", "") }).unwrap().business_days, expected);
    }
    assert!(go(Input { weekend_days: "mon", ..span("2026-01-05", "2026-01-11", "") }).unwrap_err().contains("use custom_weekend"));
}

#[test]
fn size_limits() {
    let date = "2026-12-25,";
    assert_eq!(days("2026-12-25", "2026-12-25", &date.repeat(MAX_HOLIDAYS)), 0);
    assert!(list_error(&date.repeat(MAX_HOLIDAYS + 1)).contains("more than 1000 dates"));
    let pad = |n: usize| format!("{}2026-12-25", " ".repeat(n - 10));
    assert_eq!(list(&pad(MAX_HOLIDAY_CHARS)), ["2026-12-25"]);
    assert!(list_error(&pad(MAX_HOLIDAY_CHARS + 1)).contains("longer than 50000 characters"));
    let long = "é".repeat(MAX_CHARS + 1);
    assert!(go(span(&long, "2026-01-05", "")).unwrap_err().contains("longer than 100"));
    assert!(custom(&long).unwrap_err().contains("longer than 100"));
    assert!(go(Input { weekend_days: &long, ..span("2026-01-05", "2026-01-05", "") }).unwrap_err().contains("longer than 100"));
    assert!(go(Input { include_dates: &long, ..span("2026-01-05", "2026-01-05", "") }).unwrap_err().len() < 200);
}

#[test]
fn errors_and_notes_name_the_real_problem() {
    let e = go(span("2026-01-01", "2026-12-31", "Saturday, July 3, 2026")).unwrap_err();
    assert!(e.contains("is a Friday, not a Saturday"), "{e}");
    let e = go(span("2026-01-01", "10000-01-01", "")).unwrap_err();
    assert!(e.contains("from 1583 to 9999"), "{e}");
    let e = go(span("99999999999/1/2026", "2026-01-01", "")).unwrap_err();
    assert!(!e.contains("4294967295"), "{e}");
    let r = go(span("2026-01-11", "2026-01-10", "")).unwrap();
    assert!(r.business_days == 0 && !r.notes.iter().any(|n| n.contains("negative")));
    let r = go(span("today", "today", "")).unwrap();
    assert_eq!(r.notes.iter().filter(|n| n.starts_with("today is")).count(), 1);
}
