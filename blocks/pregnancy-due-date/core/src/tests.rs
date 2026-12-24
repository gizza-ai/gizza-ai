use super::*;

fn day(iso: &str) -> Day {
    parse("test", iso).unwrap().0
}

fn run(date: &str, method: &str, cycle_length: &str, as_of: &str) -> Result<Estimate, String> {
    calculate(&Input { date, method, cycle_length, as_of }, day("2026-12-24"))
}

fn ok(date: &str, method: &str, cycle: &str, as_of: &str) -> Estimate {
    run(date, method, cycle, as_of).unwrap()
}

fn due(date: &str, method: &str) -> String {
    ok(date, method, "", "").due_date.iso()
}

fn err(date: &str, method: &str, cycle: &str, as_of: &str, parts: &[&str]) {
    let e = run(date, method, cycle, as_of).unwrap_err();
    for part in parts {
        assert!(e.contains(part), "{date} {cycle} {as_of}: {e}");
    }
}

// ---- Known answers ----

/// ajdesigner.com/pregnancy-due-date, worked examples.
#[test]
fn published_last_period_and_conception() {
    let e = ok("2026-01-01", "last_period", "28", "");
    assert_eq!((e.due_date.iso(), e.conception.iso()), ("2026-10-08".into(), "2026-01-15".into()));
    let e = ok("2026-06-15", "conception", "", "");
    assert_eq!((e.due_date.iso(), e.counted_from.iso()), ("2027-03-08".into(), "2026-06-01".into()));
    // 280 days, where Naegele's rule gives December 8.
    assert_eq!(due("2026-03-01", ""), "2026-12-06");
}

/// Wikipedia, "Estimated date of delivery": 12 February 2021 is exactly 280 days after 8 May 2020.
#[test]
fn published_wikipedia() {
    assert_eq!(due("2020-05-08", ""), "2021-02-12");
    assert_eq!(ok("2020-05-08", "", "", "").due_date.weekday(), "Friday");
}

/// ACOG Committee Opinion 700: 261 days after the transfer of a day-5 embryo, 263 for day 3.
/// The dates for these day counts, and 260 for day 6, are from Python's datetime.
#[test]
fn published_ivf() {
    for (method, date) in [("ivf_day5", "2026-11-17"), ("ivf_day3", "2026-11-19"), ("ivf_day6", "2026-11-16")] {
        assert_eq!(due("2026-03-01", method), date);
        assert_eq!(day(date).0 - day("2026-03-01").0, match method { "ivf_day5" => 261, "ivf_day3" => 263, _ => 260 });
    }
    assert_eq!(ok("2026-03-01", "ivf_day5", "", "").conception.iso(), "2026-02-24");
}

/// ACOG Committee Opinion 700: first trimester up to 13 6/7, second 14 0/7 to 27 6/7,
/// third from 28 0/7 weeks.
#[test]
fn published_trimester_bounds() {
    // Last period 2026-01-01; the dates of 14 and 28 weeks are from Python's datetime.
    for (as_of, weeks, trimester) in [
        ("2026-01-01", (0, 0), 1),
        ("2026-04-08", (13, 6), 1),
        ("2026-04-09", (14, 0), 2),
        ("2026-07-15", (27, 6), 2),
        ("2026-07-16", (28, 0), 3),
        ("2026-10-08", (40, 0), 3),
    ] {
        let e = ok("2026-01-01", "", "", as_of);
        let days = e.age_days.unwrap();
        assert_eq!(((days / 7, days % 7), e.trimester), (weeks, Some(trimester)), "{as_of}");
    }
}

/// ACOG Committee Opinion 579: early term from 37 0/7, full term from 39 0/7, postterm from
/// 42 0/7 weeks. Dates from Python's datetime: date(2026, 1, 1) + timedelta(259, 273, 294).
#[test]
fn published_term_bounds() {
    let e = ok("2026-01-01", "", "", "");
    assert_eq!([e.early_term.iso(), e.full_term.iso(), e.postterm.iso()], ["2026-09-17", "2026-10-01", "2026-10-22"]);
}

/// Python: date.fromisoformat(d) + timedelta(n) for n = 280, 14, 98, 196, 273, and strftime("%A").
#[test]
fn python_reference_table() {
    for row in [
        "1999-06-01 2000-03-07 1999-06-15 1999-09-07 1999-12-14 2000-02-29 Tuesday",
        "2010-09-09 2011-06-16 2010-09-23 2010-12-16 2011-03-24 2011-06-09 Thursday",
        "2023-05-24 2024-02-28 2023-06-07 2023-08-30 2023-12-06 2024-02-21 Wednesday",
        "2023-05-25 2024-02-29 2023-06-08 2023-08-31 2023-12-07 2024-02-22 Thursday",
        "2023-05-26 2024-03-01 2023-06-09 2023-09-01 2023-12-08 2024-02-23 Friday",
        "2024-02-29 2024-12-05 2024-03-14 2024-06-06 2024-09-12 2024-11-28 Thursday",
        "2025-12-31 2026-10-07 2026-01-14 2026-04-08 2026-07-15 2026-09-30 Wednesday",
        "2026-01-31 2026-11-07 2026-02-14 2026-05-09 2026-08-15 2026-10-31 Saturday",
        "2099-06-01 2100-03-08 2099-06-15 2099-09-07 2099-12-14 2100-03-01 Monday",
        "1900-01-01 1900-10-08 1900-01-15 1900-04-09 1900-07-16 1900-10-01 Monday",
        "2200-12-31 2201-10-07 2201-01-14 2201-04-08 2201-07-15 2201-09-30 Wednesday",
    ] {
        let c: Vec<&str> = row.split(' ').collect();
        let e = ok(c[0], "", "", "");
        let got = [e.due_date, e.conception, e.second_trimester, e.third_trimester, e.full_term].map(Day::iso);
        assert_eq!(got.each_ref().map(|s| s.as_str()), c[1..6], "{row}");
        assert_eq!(e.due_date.weekday(), c[6]);
    }
    // date(2024, 2, 29) + timedelta(266); date(2024, 11, 21) - timedelta(280)
    assert_eq!(due("2024-02-29", "conception"), "2024-11-21");
    assert_eq!(ok("2024-11-21", "due_date", "", "").counted_from.iso(), "2024-02-15");
}

/// ajdesigner.com: "for a 32-day cycle, add 4 days", so 8 October 2026 becomes 12 October.
#[test]
fn cycle_length_moves_the_due_date() {
    let e = ok("2026-01-01", "last_period", "32", "2026-02-01");
    assert_eq!(e.due_date.iso(), "2026-10-12");
    // 31 days since the period, less 4.
    assert_eq!(e.age_days, Some(27));
    assert!(e.notes[0].contains("4 days later") && e.notes[0].contains("2026-10-08 and 4 weeks 3 days"), "{:?}", e.notes);
    assert!(ok("2026-01-01", "", "27", "").notes[0].contains("1 day earlier"));
}

// ---- Inputs that can be meant in two ways ----

#[test]
fn day_and_month_order() {
    err("03/04/2026", "", "", "", &["2026-03-04 (4 March 2026) or 2026-04-03 (3 April 2026)"]);
    err("3.4.2026", "", "", "", &["2026-03-04", "2026-04-03"]);
    err("2026-01-01", "", "", "05-06-2026", &["as_of", "2026-05-06", "2026-06-05"]);
    for (text, iso) in [("16/09/2026", "2026-09-16"), ("09/16/2026", "2026-09-16"), ("04/04/2026", "2026-04-04")] {
        let e = ok(text, "", "", "");
        assert_eq!(e.date.iso(), iso);
        assert!(e.notes[0].contains(iso), "{:?}", e.notes);
    }
}

#[test]
fn short_or_missing_years() {
    err("16/09/26", "", "", "", &["four digits"]);
    err("16 Sep 26", "", "", "", &["four digits"]);
    err("26-09-16", "", "", "", &["four digits"]);
    err("16 September", "", "", "", &["year is missing"]);
    err("September 2026", "", "", "", &["day is missing"]);
    err("0026-09-16", "", "", "", &["from 1900 to 2200"]);
}

#[test]
fn times_can_be_another_day_elsewhere() {
    err("2026-09-16T23:30:00Z", "", "", "", &["only the date", "time zone"]);
    err("2026-01-01", "", "", "2026-09-16 00:00", &["as_of", "only the date"]);
}

#[test]
fn eight_digits() {
    assert_eq!(ok("20260916", "", "", "").date.iso(), "2026-09-16");
    err("16092026", "", "", "", &["cannot be read"]);
    err("20122026", "", "", "", &["cannot be read"]);
}

/// 5 is the length of the bleeding, not of the cycle.
#[test]
fn cycle_or_bleeding() {
    err("2026-01-01", "", "5", "", &["not the days of bleeding", "from 20 to 45"]);
}

#[test]
fn dates_after_the_day_of_the_calculation() {
    for method in ["last_period", "conception", "ivf_day5"] {
        let e = ok("2026-12-25", method, "", "");
        assert_eq!((e.age_days, e.trimester), (None, None), "{method}");
        assert!(e.notes[0].contains("after 2026-12-24"), "{:?}", e.notes);
        assert!(ok("2026-12-24", method, "", "").age_days.is_some());
    }
    // More than 280 days ahead.
    let e = ok("2027-10-01", "due_date", "", "");
    assert_eq!(e.age_days, None);
    assert!(e.notes[0].contains("no gestational age yet"));
    // A long cycle moves the start of the count past as_of.
    let e = ok("2026-12-20", "", "40", "");
    assert_eq!(e.age_days, None);
    assert!(e.notes[1].contains("count starts on 2027-01-01"), "{:?}", e.notes);
}

#[test]
fn last_years_date() {
    // 44 weeks are 308 days: 2026-01-01 + 307 is 2026-11-04 (Python).
    let e = ok("2026-01-01", "", "", "2026-11-04");
    assert_eq!((e.age_days, e.trimester, e.days_until_due), (Some(307), Some(3), -27));
    assert!(e.notes[0].contains("postterm"));
    let e = ok("2026-01-01", "", "", "2026-11-05");
    assert_eq!((e.age_days, e.trimester), (None, None));
    assert!(e.notes[0].contains("check the year"));
    // 41 weeks 6 days is not postterm.
    assert!(ok("2026-01-01", "", "", "2026-10-21").notes.is_empty());
    assert!(!ok("2026-01-01", "", "", "2026-10-22").notes.is_empty());
}

/// "14 weeks" can mean 14 complete weeks or the 14th week.
#[test]
fn completed_weeks_or_current_week() {
    let text = ok("2026-09-16", "", "", "").report(day("2026-12-24"));
    assert!(text.contains("Gestational age: 14 weeks 1 day (in week 15)"), "{text}");
}

// ---- Other input ----

#[test]
fn accepted_forms() {
    for text in [
        "2026-9-16", "2026/09/16", "2026.09.16", " 2026 09 16 ", "16 Sep 2026", "16 Sept. 2026", "September 16, 2026",
        "16th september 2026", "16-Sep-2026", "2026 Sep 16", "SEP 16 2026",
    ] {
        let e = ok(text, "", "", "TODAY");
        assert_eq!((e.date.iso().as_str(), e.notes.len()), ("2026-09-16", 0), "{text}");
    }
}

#[test]
fn dates_that_do_not_exist() {
    for text in ["2026-02-29", "2100-02-29", "2026-04-31", "29/02/2026", "31 April 2026", "2026-13-01", "2026-20-03", "2026-00-10", "0 May 2026"] {
        err(text, "", "", "", &["does not exist"]);
    }
    assert_eq!(ok("2000-02-29", "", "", "").date.iso(), "2000-02-29");
}

#[test]
fn unreadable_text() {
    for text in [
        "é😀", "x", "-1", "46281", "1,500", "2026--09-16", "-16 Sep 2026", "2026-09-16-", "2026/09-16", "2026-09", "16 Mai 2026",
        "٢٠٢٦-٠٩-١٦", "2026-09-16, 2026-09-17", "16 Sep Sep 2026", "ma 1 2026", "1 2 March 2026", "yesterday", "2201-01",
    ] {
        assert!(run(text, "", "", "").is_err(), "{text}");
    }
    err("", "", "", "", &["date is empty", "2026-09-16"]);
    err(&"é".repeat(200_000), "", "", "", &["longer than 40"]);
    assert!(run(&"é".repeat(200_000), "", "", "").unwrap_err().len() < 400);
    err("2201-01-01", "", "", "", &["from 1900 to 2200"]);
    err("1899-12-31", "", "", "", &["from 1900 to 2200"]);
    err("2026-01-01", "lmp", "", "", &["last_period", "ivf_day5"]);
    for cycle in ["19", "46", "0", "-28", "28.5", "1,500", "é", "99999999999999999999"] {
        err("2026-01-01", "", cycle, "", &["from 20 to 45"]);
    }
    assert!(run("2026-01-01", "", "20", "").is_ok() && run("2026-01-01", "", "45", "").is_ok());
}

#[test]
fn unused_cycle_length_is_named() {
    let e = ok("2026-06-15", "conception", "35", "");
    assert_eq!((e.due_date.iso().as_str(), e.cycle_length), ("2027-03-08", None));
    assert!(e.notes[0].contains("not used"));
}

#[test]
fn report_text() {
    let today = day("2026-12-24");
    assert_eq!(
        ok("2026-09-16", "", "", "").report(today),
        "Due date: Wednesday, 23 June 2027\n\nOn Thursday, 24 December 2026 (today):\n\
         Gestational age: 14 weeks 1 day (in week 15)\nTrimester: second\n181 days until the due date\n\n\
         Weeks are counted from: 16 September 2026\nConception (estimated): 30 September 2026\n\
         Second trimester starts (14 weeks): 23 December 2026\nThird trimester starts (28 weeks): 31 March 2027\n\
         Early term starts (37 weeks): 2 June 2027\nFull term starts (39 weeks): 16 June 2027\n\
         Postterm starts (42 weeks): 7 July 2027"
    );
    assert!(ok("2026-12-23", "due_date", "", "").report(today).contains("1 day after the due date"));
    assert!(ok("2026-12-24", "due_date", "", "2026-12-24").report(today).contains("This is the due date"));
    assert!(ok("2026-06-15", "conception", "", "2026-07-01").report(today).contains("1 July 2026 (not today)"));
}
