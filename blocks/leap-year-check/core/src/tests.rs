use super::*;

fn run(years: &str) -> Outcome {
    calculate(years, "").unwrap_or_else(|e| panic!("{years:?}: {e}"))
}
fn julian(years: &str) -> Outcome {
    calculate(years, "julian").unwrap()
}
fn error(years: &str) -> String {
    match calculate(years, "") {
        Ok(o) => panic!("{years:?} was accepted: {}", o.text),
        Err(e) => e,
    }
}
fn leaps(o: &Outcome) -> Vec<bool> {
    o.years.iter().map(|y| y.leap).collect()
}
fn numbers(years: &str) -> Vec<i64> {
    run(years).years.iter().map(|y| y.year).collect()
}
/// From, to, number of leap years.
fn range(years: &str) -> (i64, i64, i64) {
    let o = run(years);
    assert_eq!(o.ranges.len(), 1, "{years}");
    (o.ranges[0].from, o.ranges[0].to, o.ranges[0].leap_count)
}
fn noted(years: &str, text: &str) {
    let notes = run(years).notes;
    assert!(notes.iter().any(|n| n.contains(text)), "{years:?}: {notes:?}");
}

// ---- Values from outside this code ----

/// U.S. Naval Observatory, aa.usno.navy.mil/faq/leap_years: "the years 1700, 1800, 1900 and
/// 2100 are not leap years, but 1600, 2000, and 2400 are leap years".
#[test]
fn usno_century_years() {
    assert_eq!(leaps(&run("1700, 1800, 1900, 2100")), [false; 4]);
    assert_eq!(leaps(&run("1600, 2000, 2400")), [true; 3]);
    // Same page: "97 leap days would be introduced every 400 years".
    assert_eq!(range("1601 to 2000").2, 97);
    assert_eq!(range("-399 to 0").2, 97);
}

/// timeanddate.com/date/leapyear.html: 2000 and 2400 are leap years; 1800, 1900, 2100, 2200,
/// 2300 and 2500 are not. The last leap day before 2027 was in 2024, the next is in 2028.
#[test]
fn timeanddate_years() {
    assert_eq!(leaps(&run("2000 2400 1800 1900 2100 2200 2300 2500")), [true, true, false, false, false, false, false, false]);
    let y = &run("2027").years[0];
    assert_eq!((y.leap, y.days, y.previous_leap_year, y.next_leap_year), (false, 365, 2024, 2028));
}

/// Python 3.13, calendar.leapdays(from, to + 1). Its second argument is not included.
#[test]
fn python_leapdays() {
    for (years, count) in [
        ("1900 to 2000", 25),
        ("2000 to 2050", 13),
        ("1 BC to AD 9999", 2425),
        ("1583 to 2024", 108),
        ("1600 to 1999", 97),
        ("1901 to 2099", 49),
        ("-99999 to 99999", 48_499),
    ] {
        assert_eq!(range(years).2, count, "{years}");
    }
}

/// miniwebtool.com/leap-years-list: 13 of the 51 years from 2000 to 2050, and this list up to 2060.
#[test]
fn published_list() {
    let o = run("2000 to 2060");
    assert_eq!(o.ranges[0].leap_years, [2000, 2004, 2008, 2012, 2016, 2020, 2024, 2028, 2032, 2036, 2040, 2044, 2048, 2052, 2056, 2060]);
    assert_eq!((run("2000 to 2050").ranges[0].leap_count, run("2000 to 2050").ranges[0].years), (13, 51));
}

/// NASA, eclipse.gsfc.nasa.gov/SEhelp/calendar.html: year 0 is 1 BCE, year -100 is 101 BCE,
/// "all Julian years divisible by 4" are leap years.
#[test]
fn nasa_year_numbers() {
    assert_eq!(numbers("1 BCE; 101 BCE"), [0, -100]);
    assert_eq!(run("0").years[0].name, "1 BC");
    assert_eq!(leaps(&julian("-100, 0, 1500, 1700, 1900, 1901")), [true, true, true, true, true, false]);
    // Wikipedia, "Julian calendar": 1 BC is a leap year, also in the proleptic Gregorian calendar.
    assert!(run("1 BC").years[0].leap && julian("1 BC").years[0].leap);
}

/// 400 Gregorian years are 146,097 days and 400 Julian years 146,100: Explanatory Supplement to
/// the Astronomical Almanac; 365.2425 and 365.25 days per year on the USNO page.
#[test]
fn days_of_400_years() {
    assert_eq!(run("2001 to 2400").ranges[0].days, 146_097);
    assert_eq!(julian("2001 to 2400").ranges[0].days, 146_100);
}

// ---- Rules and nearest years ----

#[test]
fn each_rule() {
    let rule = |o: Outcome| o.years[0].rule;
    assert_eq!(rule(run("2023")), "not_divisible_by_4");
    assert_eq!(rule(run("2024")), "divisible_by_4");
    assert_eq!(rule(run("1900")), "divisible_by_100");
    assert_eq!(rule(run("2000")), "divisible_by_400");
    assert_eq!(rule(julian("1900")), "divisible_by_4");
    assert_eq!(run("2023").years[0].reason, "2023 is not divisible by 4: 4 × 505 = 2020, remainder 3.");
    assert_eq!(run("5 BC").years[0].reason, "5 BC is year -4 when counted with a year 0, and -4 is divisible by 4 and not by 100.");
}

#[test]
fn nearest_over_a_century() {
    let near = |o: Outcome| (o.years[0].previous_leap_year, o.years[0].next_leap_year);
    // 8 years apart around 1900 and 2100.
    assert_eq!(near(run("1900")), (1896, 1904));
    assert_eq!(near(run("1896")), (1892, 1904));
    assert_eq!(near(run("2104")), (2096, 2108));
    assert_eq!(near(julian("1896")), (1892, 1900));
    assert_eq!(near(run("AD 1")), (0, 4));
    assert_eq!(near(run("99999")), (99_996, 100_000));
    assert_eq!(near(run("-99999")), (-100_000, -99_996));
}

#[test]
fn count_matches_list() {
    for (from, to) in [(-450, 450), (1, 1), (4, 4), (1890, 1910), (-5, -3), (2021, 2023)] {
        for calendar in ["gregorian", "julian"] {
            let o = calculate(&format!("{from:+05} to {to:+05}"), calendar).unwrap();
            assert_eq!(o.ranges[0].leap_years.len() as i64, o.ranges[0].leap_count, "{from} {to}");
        }
    }
}

// ---- Input ----

#[test]
fn forms_of_a_year() {
    for (input, year) in [
        ("2024", 2024), (" 2024? ", 2024), ("Is 2024 a leap year?", 2024), ("year 2024", 2024), ("0024", 24), ("02024", 2024), ("AD 33", 33),
        ("33 CE", 33), ("44 BC", -43), ("44BC", -43), ("BC 44", -43), ("44 B.C.", -43), ("44 b.c.e.", -43), ("-43", -43), ("\u{2212}43", -43),
        ("+33", 33), ("800", 800), ("10000", 10_000), ("2024\u{a0}", 2024), ("0000", 0),
    ] {
        assert_eq!(numbers(input), [year], "{input:?}");
    }
}

#[test]
fn lists() {
    for input in ["1900, 2000, 2100", "1900,2000,2100", "1900\n2000\r\n2100\n", "1900;2000;2100", "1900 2000 2100", "1900\t2000\t2100", "1900, 2000 and 2100", "1900, 2000, and 2100", "1900 and 2000 and 2100"] {
        assert_eq!(numbers(input), [1900, 2000, 2100], "{input:?}");
    }
    let o = run("2020, 1999-2001; 44 BC to AD 14");
    assert_eq!((o.years.len(), o.ranges.len()), (1, 2));
}

#[test]
fn forms_of_a_range() {
    for input in ["2000-2050", "2000 - 2050", "2000–2050", "2000 to 2050", "from 2000 to 2050", "between 2000 and 2050", "2000..2050", "2000 through 2050", "2050 to 2000"] {
        assert_eq!(range(input), (2000, 2050, 13), "{input:?}");
    }
    assert_eq!(range("-10 to -5"), (-10, -5, 1));
    assert_eq!(range("-10--5"), (-10, -5, 1));
    assert_eq!(range("0 to 4"), (0, 4, 2));
    assert_eq!(range("44 BC to 14 AD").0, -43);
    assert_eq!(run("44 BC to AD 14").ranges[0].years, 58); // 44 + 14: there is no year 0.
    noted("44 BC to AD 14", "no year 0 between them");
    noted("2050-2000", "The later year came first in \"2050-2000\"");
}

#[test]
fn dates() {
    for input in [
        "2024-02-29", "2024/02/29", "29/02/2024", "2/29/2024", "29.02.2024", "20240229", "29 Feb 2024", "February 29, 2024", "Feb 29th, 2024", "29-Feb-2024",
        "Feb 2024", "02/2024", "2024-02-29T23:30:00-05:00", "2024-02-29 12:00", "31/12/2024", "Sept. 30, 2024",
    ] {
        assert_eq!(numbers(input), [2024], "{input:?}");
        noted(input, "Only the year of a date is used");
    }
    assert_eq!(numbers("Feb 29, 2024, 2028"), [2024, 2028]);
    assert_eq!(numbers("May 1, 2023, June 2, 2024"), [2023, 2024]);
    // The question is about the year, so this is answered.
    noted("2023-02-29", "29 February does not exist in 2023");
    noted("29/02/1900", "29 February does not exist in 1900");
    assert!(!julian("29/02/1900").notes.iter().any(|n| n.contains("does not exist")));
    noted("2020-03-01 to 2024-02-01", "counts whole years");
    for input in ["2024-02-30", "2024-13-01", "2024-00-10", "31/04/2024", "20241340", "April 31, 2024", "13/2024", "0 Feb 2024"] {
        assert!(error(input).contains("not a date"), "{input}: {}", error(input));
    }
}

/// Each of these could mean two things. Listed in the build notes.
#[test]
fn input_with_two_readings() {
    // Errors that show both readings.
    for (input, text) in [
        ("24", "such as 1924 or 2024, or AD 24"),
        ("'96", "such as 1996 or 2096"),
        ("00", "such as 1900 or 2000"),
        ("2000 to 50", "the century is missing"),
        ("2000-50", "such as 2000 to 2050"),
        ("1998-02", "such as 1998 to 2002. If it is a month, write only the year, 1998"),
        ("1,900", "the year 1900 or the two entries 1 and 900"),
        ("100,200,300", "the two entries 100 and 200"),
        ("2 024", "one number or several years"),
        ("100 200", "one number or several years"),
        ("2024-060", "day 60 of 2024 or a range"),
        ("100 to 44 BC", "100 could be BC or AD"),
        ("100-44 BC", "100 could be BC or AD"),
        ("100 BC to 200", "200 could be BC or AD"),
        ("3000 to 2000 BC", "3000 could be BC or AD"),
        ("between 1200 and 1100 BC", "1200 could be BC or AD"),
        ("-10-5", "\"-10 to 5\" or \"-10 to -5\""),
        ("- 2024", "remove the mark"),
        ("2000 -2050", "2000 to 2050 for a range, or 2000, -2050 for two years"),
        ("1999/2000", "1999, 2000 for two years, or 1999 to 2000"),
        ("1999/00", "a month or two years"),
        ("1900s", "1900 to 1909 or 1901 to 2000"),
        ("20th century", "as a range"),
        ("29/02/24", "only two digits"),
        ("29-Feb-24", "four digits is missing"),
        ("-44 BC", "not both"),
        ("1445 AH", "only the Gregorian and the Julian"),
        ("202402", "at most 5 digits"),
    ] {
        assert!(error(input).contains(text), "{input}: {}", error(input));
    }
    // Read in one way, with a note.
    noted("-4", "-4 is 5 BC");
    noted("0", "0 is 1 BC");
    noted("300, 200 BC", "read as AD: \"300\"");
    noted("1200 and 1100 BC", "read as AD: \"1200\"");
    assert!(!run("300 BC, 200 BC, 2024").notes.iter().any(|n| n.contains("read as AD")));
    noted("1500", "By the Julian rule, 1500 would be a leap year");
    noted("2024-02-29", "Only the year");
    // "and" makes a list, "between ... and" a range.
    assert_eq!(numbers("2000 and 2050"), [2000, 2050]);
    assert_eq!(range("between 2000 and 2050"), (2000, 2050, 13));
}

#[test]
fn not_a_year() {
    for input in ["", "  ", ",;,\n", "Year", "2024.0", "2024.5", "2e3", "0 BC", "AD 0", "MMXXIV", "２０２４", "é😀", "-", "--", "to", "2000 to", " - 2000", "2000-2010-2020", "100000", "999999999999999999999999", "012", "Feb 29", "today", "between 2000", "2024-02-29-", "bc", "😀-😀", "ß to İ"] {
        assert!(!error(input).is_empty());
    }
    assert!(error("Foo BAR").contains("\"Foo BAR\" is not a year"), "{}", error("Foo BAR"));
    assert!(error("0 BC").contains("no year 0"));
    assert!(calculate("2024", "hebrew").unwrap_err().contains("gregorian or julian"));
}

// ---- History ----

#[test]
fn history_notes() {
    noted("1400", "proleptic");
    noted("1404", "The Julian rule gives the same answer");
    noted("1700", "in Britain and its colonies (until 1752)");
    noted("1900", "in Russia (until 1918)");
    noted("1752", "355 days in Britain");
    noted("1582", "355 days");
    noted("45 BC", "irregular until about AD 8");
    assert!(run("2024, 1996, 1583").notes.is_empty());
    // Python: leapdays(1000, 1983) is 238. 1000, 1100, 1300, 1400 and 1500 are leap years only
    // by the Julian rule: 238 + 5.
    assert_eq!(range("1000 to 1982").2, 238);
    noted("1000 to 1982", "has 243 leap years");
    let o = julian("1900");
    assert!(o.notes[1].contains("In the Gregorian calendar, which is in general use today, 1900 is not a leap year."), "{:?}", o.notes);
}

// ---- Limits ----

#[test]
fn limits() {
    let list = |n: usize| vec!["2024"; n].join("\n");
    assert_eq!(run(&list(MAX_ITEMS)).years.len(), MAX_ITEMS);
    assert!(error(&list(MAX_ITEMS + 1)).contains("more than 500 entries"));
    assert!(error(&vec!["2024"; 501].join(" and ")).contains("more than 500 entries"));
    assert_eq!(run(&format!("2024{}", " ".repeat(MAX_CHARS - 4))).years.len(), 1);
    assert!(error(&" ".repeat(MAX_CHARS + 1)).contains("longer than 20000"));
    let o = run("-99999 to 99999, 2000 to 2010");
    assert_eq!((o.ranges[0].leap_years.len(), o.ranges[0].truncated), (MAX_LISTED, true));
    assert_eq!((o.ranges[1].leap_years.len(), o.ranges[1].leap_count, o.ranges[1].truncated), (0, 3, true));
    assert!(error("-100000").contains("at most 5 digits"));
}

#[test]
fn report_text() {
    assert_eq!(
        run("1900").report(),
        "No, 1900 is not a leap year: it has 365 days.\n\nWhy\n1900 is divisible by 100 but not by 400. Such century years are not leap years, although they are divisible by 4.\n\nNearest leap years\nPrevious: 1896\nNext: 1904\n\nCalendar\nGregorian: every year divisible by 4, except those divisible by 100 but not by 400.\n\nNotes\n1900 was a leap year where the Julian calendar was still in use, such as in Russia (until 1918)."
    );
    let text = run("1896 to 1904").report();
    assert!(text.starts_with("1896 to 1904 has 2 leap years in 9 years (first and last year included).\n\n1896 to 1904\nLeap years: 2 of 9 years\n1896, 1904\nDivisible by 4, but not leap years: 1900\nBefore the range: 1892. After it: 1908\nDays in all: 3287"), "{text}");
    assert_eq!(run("1900, 2000, 2100, 2024").text, "2 of 4 years are leap years: 2000 and 2024.");
    assert_eq!(run("2024, 1752").text, "Both years are leap years: 2024 and 1752.");
    assert_eq!(run("300, 200 BC").text, "Neither AD 300 nor 200 BC is a leap year.");
    assert_eq!(run("2021, 2022, 2023").text, "None of the 3 years is a leap year.");
    assert_eq!(run("2021 to 2023").text, "2021 to 2023 has no leap years in 3 years (first and last year included).");
}
