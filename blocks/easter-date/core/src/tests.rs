use super::*;
use calendar::{gregorian_to_jdn, jdn_to_gregorian, jdn_to_julian, julian_to_jdn, orthodox_easter, weekday, western_easter};

/// python-dateutil 4.0.0, easter() with EASTER_WESTERN, EASTER_ORTHODOX and EASTER_JULIAN:
/// "year western orthodox orthodox-in-the-Julian-calendar", every year from 1583 to 4099.
const DATEUTIL: &str = include_str!("dateutil_easter.txt");

fn one(year: &str) -> YearResult {
    calculate(year, "both", "all").unwrap().years.remove(0)
}
fn iso(d: Date) -> String {
    serde_json::to_value(d).unwrap().as_str().unwrap().to_string()
}
fn west(y: &YearResult, day: &str) -> String {
    iso(y.western.as_ref().unwrap()[day])
}
fn east(y: &YearResult, day: &str) -> String {
    iso(y.orthodox.as_ref().unwrap()[day])
}
fn julian(y: &YearResult, day: &str) -> String {
    iso(y.orthodox_in_julian_calendar.as_ref().unwrap()[day])
}
fn list(input: &str) -> Vec<i64> {
    parse::years(input).unwrap_or_else(|e| panic!("{input}: {e}")).list
}
fn fails(input: &str, part: &str) {
    let e = calculate(input, "", "").expect_err(input);
    assert!(e.contains(part), "{input}: {e}");
}

#[test]
fn every_year_as_in_dateutil() {
    let mut count = 0;
    for line in DATEUTIL.lines() {
        let f: Vec<&str> = line.split(' ').collect();
        let y: i64 = f[0].parse().unwrap();
        let text = |d: Date| {
            assert_eq!(d.year, y);
            format!("{}/{}", d.month, d.day)
        };
        let (w, o) = (western_easter(y), orthodox_easter(y));
        assert_eq!(text(jdn_to_gregorian(w)), f[1], "western {y}");
        assert_eq!(text(jdn_to_gregorian(o)), f[2], "orthodox {y}");
        assert_eq!(text(jdn_to_julian(o)), f[3], "julian {y}");
        // So "weeks later" is true, and the weekdays of DAYS are too.
        assert!(o >= w && (o - w) % 7 == 0, "{y}");
        for d in DAYS {
            assert_eq!(weekday(w + d.days_from_easter), d.weekday);
            assert_eq!(weekday(o + d.days_from_easter), d.weekday);
        }
        count += 1;
    }
    assert_eq!(count, LAST_YEAR - FIRST_YEAR + 1);
}

/// Meeus, Astronomical Algorithms, chapter 7: 1957 October 4.81 is JD 2436116.31, 2000 January
/// 1.5 is JD 2451545.0. The day after 4 October 1582 (Julian) was 15 October 1582 (Gregorian).
#[test]
fn day_numbers() {
    let d = |year, month, day| Date { year, month, day };
    assert_eq!(gregorian_to_jdn(d(1957, 10, 4)), 2_436_116);
    assert_eq!(gregorian_to_jdn(d(2000, 1, 1)), 2_451_545);
    assert_eq!(julian_to_jdn(d(1582, 10, 4)) + 1, gregorian_to_jdn(d(1582, 10, 15)));
    // 1900 had a 29 February in the Julian calendar only; 13 March 1900 was that day.
    assert_eq!(jdn_to_julian(gregorian_to_jdn(d(1900, 3, 13))), d(1900, 2, 29));
    assert_eq!(jdn_to_gregorian(gregorian_to_jdn(d(2000, 2, 29))), d(2000, 2, 29));
    assert_eq!(weekday(2_451_545), "Saturday");
}

/// The dates of 2027 given in the backlog; the others are Python: date(2027, 3, 28) + timedelta(n).
#[test]
fn days_of_2027() {
    let y = one("2027");
    for (day, date) in [
        ("ash_wednesday", "2027-02-10"),
        ("palm_sunday", "2027-03-21"),
        ("good_friday", "2027-03-26"),
        ("easter_sunday", "2027-03-28"),
        ("easter_monday", "2027-03-29"),
        ("ascension", "2027-05-06"),
        ("pentecost", "2027-05-16"),
        ("whit_monday", "2027-05-17"),
        ("corpus_christi", "2027-05-27"),
    ] {
        assert_eq!(west(&y, day), date, "{day}");
    }
    assert!(!y.western.as_ref().unwrap().contains_key("clean_monday"));
    // Counted with Python: date(2027, 5, 2) + timedelta(n).
    for (day, date, old) in [
        ("clean_monday", "2027-03-15", "2027-03-02"),
        ("good_friday", "2027-04-30", "2027-04-17"),
        ("easter_sunday", "2027-05-02", "2027-04-19"),
        ("ascension", "2027-06-10", "2027-05-28"),
        ("pentecost", "2027-06-20", "2027-06-07"),
    ] {
        assert_eq!((east(&y, day), julian(&y, day)), (date.to_string(), old.to_string()), "{day}");
    }
    assert_eq!(y.orthodox_weeks_later, 5);
}

/// Known dates given in the backlog (2008, 2025, 2028, 2038), and 2024 from python-dateutil.
#[test]
fn known_years() {
    for (year, w, o) in [
        ("2008", "2008-03-23", "2008-04-27"),
        ("2024", "2024-03-31", "2024-05-05"),
        ("2025", "2025-04-20", "2025-04-20"),
        ("2028", "2028-04-16", "2028-04-16"),
        ("2038", "2038-04-25", "2038-04-25"),
    ] {
        let y = one(year);
        assert_eq!((west(&y, "easter_sunday"), east(&y, "easter_sunday")), (w.to_string(), o.to_string()));
    }
    // Ash Wednesday on a leap day: 29 February 2096 (Easter is 15 April 2096 in dateutil).
    assert_eq!(west(&one("2096"), "ash_wednesday"), "2096-02-29");
    // 14 February in 2018 and 2024: widely reported, as Ash Wednesday fell on Valentine's Day.
    assert_eq!(west(&one("2018"), "ash_wednesday"), "2018-02-14");
    assert_eq!(west(&one("2024"), "ash_wednesday"), "2024-02-14");
}

/// The Julian leap day is between two days of one list: the difference is not constant.
#[test]
fn difference_changes_within_1900() {
    let y = one("1900");
    // dateutil: Orthodox Easter 22 April 1900, 9 April Julian (13 days). 48 days before, it was 12.
    assert_eq!((east(&y, "clean_monday"), julian(&y, "clean_monday")), ("1900-03-05".into(), "1900-02-21".into()));
    assert_eq!((east(&y, "easter_sunday"), julian(&y, "easter_sunday")), ("1900-04-22".into(), "1900-04-09".into()));
}

#[test]
fn accepted_forms() {
    for s in [
        "2027", " 2027 ", "2027.", "2027?", "\"2027\"", "“2027”", "'2027'.", "Year: 2027", "year 2027", "Years:2027", "Easter 2027", "2027 Easter",
        "easter in 2027", "in 2027", "When is Easter in 2027?", "Easter Sunday 2027", "2027 Easter Sunday", "Date of Easter 2027", "the year 2027", "AD 2027", "2027 CE", "\u{a0}2027", "2027,",
    ] {
        assert_eq!(list(s), [2027], "{s}");
    }
    for s in [
        "2025-2030", "2025 - 2030", "2025–2030", "2025 — 2030", "2025 to 2030", "2025to2030", "2025 TO 2030", "from 2025 to 2030",
        "2025 through 2030", "2025..2030", "Years: 2025 to 2030", "Easter 2025-2030", "2030-2025", "2025, 2026, 2027-2030",
    ] {
        assert_eq!(list(s), [2025, 2026, 2027, 2028, 2029, 2030], "{s}");
    }
    for s in ["2030, 2025", "2030,2025", "2030;2025", "2030\n2025\n", "2030\r\n2025", "2030 and 2025", "2030, and 2025", "2030 & 2025", "\"2030, 2025\"", "2030, , 2025, 2030"] {
        assert_eq!(list(s), [2030, 2025], "{s}");
    }
}

/// Input that a person could mean in two ways. See the notes of this tool.
#[test]
fn two_meanings_are_refused() {
    fails("27", "2027 or 1927");
    fails("'27", "2027 or 1927");
    fails("2025-30", "both years of a range with four digits");
    fails("2027-03", "Of a date, enter only the year");
    fails("2,027", "if you mean the year 2027");
    fails("2 027", "if you mean the year 2027");
    fails("2025 2030", "2025 to 2026");
    fails("2025/2026", "2025 to 2026");
    fails("2027-03-28", "Of a date, enter only the year");
    fails("28.03.2027", "Of a date, enter only the year");
    fails("28 March 2027", "Of a date, enter only the year");
    fails("October 2027", "Of a date, enter only the year");
    fails("2020s", "such as 2020 to 2029");
    fails("between 2025 and 2030", "2025 to 2030");
    fails("Orthodox Easter 2027", "setting church");
    fails("Good Friday 2027", "setting day");
    fails("Easter Monday 2027", "setting day");
    fails("next year", "no clock");
}

#[test]
fn wrong_input() {
    fails("", "Enter a year");
    fails(" , ;\n", "Enter a year");
    for s in ["1582", "800", "0800", "44 BC", "1500-1600"] {
        fails(s, "15 October 1582");
    }
    for s in ["4100", "5787", "20270", "99999999999999999999999", "4000 to 4100"] {
        fails(s, "after 4099");
    }
    fails("-2027", "cannot be negative");
    fails("2027.0", "is not a year");
    for s in ["Zoë 😀", "２０２７", "2O27", "İ2027", "2025 to", "to 2030", "2025-", "2025-2026-2027", "20 27 3", "\u{0}", "\"", "'", "é and 2027", "0", "7", "02027", "0x7EB", "2027 and"] {
        assert!(calculate(s, "", "").is_err(), "{s}");
    }
    // One wrong entry fails the whole list, and the error names it.
    fails("2025, 2026, 202, 2028", "\"202\"");
    fails("2025, 2026, x2027", "\"x2027\"");
    // A heading line is not a year.
    fails("Year\n2025\n2026", "\"Year\"");
    assert!(calculate("2027", "greek", "").unwrap_err().contains("both, western or orthodox"));
    assert!(calculate("2027", "", "trinity").unwrap_err().contains("corpus_christi"));
}

#[test]
fn limits() {
    assert_eq!(list("1583-2082").len(), MAX_YEARS);
    fails("1583-2083", "more than 500 years");
    fails("1583-4099", "1900 to 2399");
    assert_eq!(list("1900 to 2399").len(), MAX_YEARS);
    assert_eq!(list("1583-1832; 3850-4099").len(), MAX_YEARS);
    assert!(calculate(&" ".repeat(MAX_CHARS + 1), "", "").unwrap_err().contains("20000 characters"));
    assert_eq!(list(&"2027,".repeat(MAX_CHARS / 5)), [2027]);
}

#[test]
fn church_and_day() {
    let o = calculate("2027", "Western", "Good Friday").unwrap();
    assert_eq!(o.report(), "Western Good Friday 2027: Friday 26 March 2027.");
    assert!(o.years[0].orthodox.is_none());
    let o = calculate("2027", "both", "pentecost").unwrap();
    assert_eq!(
        o.text,
        "Western Pentecost 2027: Sunday 16 May 2027. Orthodox Pentecost 2027: Sunday 20 June 2027 (7 June in the Julian calendar). Orthodox Easter is 5 weeks later than Western Easter."
    );
    let o = calculate("2027", "orthodox", "ash_wednesday").unwrap();
    assert!(o.text.starts_with("Ash Wednesday 2027 counted from Orthodox Easter: Wednesday 17 March 2027"), "{}", o.text);
    assert!(o.notes[0].contains("generally do not keep") && o.notes[0].contains("Clean Monday"));
    let o = calculate("2027", "both", "clean_monday").unwrap();
    assert!(o.years[0].western.is_none() && o.church == Church::Orthodox && o.notes[0].contains("Orthodox church only"));
    assert!(calculate("2027", "western", "clean_monday").unwrap_err().contains("ash_wednesday"));
    assert!(!calculate("2027", "western", "all").unwrap().report().contains("Clean Monday"));
}

#[test]
fn text_of_one_year() {
    let text = calculate("2027", "", "").unwrap().report();
    assert!(text.starts_with(
        "Western Easter 2027: Sunday 28 March 2027.\nOrthodox Easter 2027: Sunday 2 May 2027 (19 April in the Julian calendar).\nOrthodox Easter is 5 weeks later than Western Easter.\n\nWestern 2027    Gregorian\nAsh Wednesday   Wed 10 Feb\n"
    ), "{text}");
    assert!(text.contains("\nCorpus Christi*  Thu 1 Jul   18 Jun\n"), "{text}");
    assert!(text.contains("\n\nNotes\n* Ash Wednesday and Corpus Christi are"), "{text}");
    assert!(calculate("2025", "", "").unwrap().text.ends_with("are on the same day."));
}

#[test]
fn text_of_a_range() {
    let text = calculate("2027-2025", "", "easter_sunday").unwrap().report();
    assert_eq!(
        text,
        "Western and Orthodox Easter, 2025 to 2027 (3 years).\nWestern and Orthodox Easter are on the same day in 1 of them: 2025.\n\n\
         Year  Western     Orthodox    (Julian)  Later by\n\
         2025  Sun 20 Apr  Sun 20 Apr  7 Apr     same day\n\
         2026  Sun 5 Apr   Sun 12 Apr  30 Mar    1 week\n\
         2027  Sun 28 Mar  Sun 2 May   19 Apr    5 weeks\n\n\
         Notes\nThe later year came first in \"2027-2025\". The list begins with the earlier year."
    );
    let text = calculate("2027, 2030", "western", "").unwrap().report();
    assert!(text.contains("Western church, all days\nYear  Ash Wed  Palm Sun"), "{text}");
    assert!(!text.contains("Orthodox"), "{text}");
}

#[test]
fn notes_on_old_years() {
    let has = |y: &str, church: &str, part: &str| calculate(y, church, "").unwrap().notes.iter().any(|n| n.contains(part));
    assert!(has("1752", "western", "Britain") && !has("1753", "western", "Britain") && !has("1752", "orthodox", "Britain"));
    assert!(has("1922", "orthodox", "Russia") && !has("1923", "orthodox", "Russia") && !has("1900", "western", "Russia"));
    assert!(has("2027, 2027", "", "listed once: 2027"));
}

#[test]
fn errors_name_the_problem() {
    assert!(parse::years("to 2027").unwrap_err().contains("first year is missing"));
    assert!(parse::years("-2027").unwrap_err().contains("negative"));
    assert!(parse::years("02027").unwrap_err().contains("starts with a zero. Write the year with four digits, such as 2027"));
}
