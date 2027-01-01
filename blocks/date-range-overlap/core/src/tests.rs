use super::*;

fn with(ranges: &str, end: &str, date_order: &str) -> Result<Outcome, String> {
    calculate(&Input { ranges, end, date_order })
}
fn go(ranges: &str) -> Outcome {
    with(ranges, "", "").unwrap_or_else(|e| panic!("{ranges}: {e}"))
}
fn err(ranges: &str) -> String {
    with(ranges, "", "").err().unwrap_or_else(|| panic!("{ranges}: should be refused"))
}
fn err_end(ranges: &str, end: &str) -> String {
    with(ranges, end, "").err().unwrap_or_else(|| panic!("{ranges}: should be refused"))
}
/// Start, end and days of the part that all ranges share.
fn shared(o: &Outcome) -> Option<(&str, &str, i64)> {
    o.shared_by_all.as_ref().map(|w| (w.start.as_str(), w.end.as_str(), w.days.expect("whole dates")))
}
fn noted(o: &Outcome, text: &str) -> bool {
    o.notes.iter().any(|n| n.contains(text))
}

// ---- Expected values from elsewhere ----

/// The spreadsheet formula =MAX(MIN(end1,end2)-MAX(start1,start2)+1,0), worked examples.
#[test]
fn published_spreadsheet_examples() {
    // exceljet.net, "Calculate date overlap in days": 1 May to 1 July 2024 against June 2024
    // is 45473-45444+1 = 30 days.
    assert_eq!(shared(&go("2024-05-01 to 2024-07-01; 2024-06-01 to 2024-06-30")), Some(("2024-06-01", "2024-06-30", 30)));
    // extendoffice.com, "Calculate overlapping days": 43832-43831+1 = 2 days.
    let o = with("1/1/2020 to 6/20/2020; 8/16/2019 to 1/2/2020", "", "month_first").unwrap();
    assert_eq!(shared(&o), Some(("2020-01-01", "2020-01-02", 2)));
}

/// Worked examples on the pages of other checkers.
#[test]
fn published_examples_of_other_tools() {
    // tooosall.uk, "Date Range Overlap": 5 days, 2026-02-01 to 2026-02-05.
    assert_eq!(shared(&go("2026-01-10 to 2026-02-05\n2026-02-01 to 2026-03-01")), Some(("2026-02-01", "2026-02-05", 5)));
    // elysiatools.com, "Date Overlap Checker": only A and B, 2024-02-15 through 2024-03-31.
    // It gives 45 elapsed days; with both end days that is 46.
    let list = "Project A, 2024-01-01, 2024-03-31\nProject B, 2024-02-15, 2024-05-30\nProject C, 2024-06-01, 2024-08-31";
    for (end, days, last) in [("included", 46, "2024-03-31"), ("excluded", 45, "2024-03-31")] {
        let o = with(list, end, "").unwrap();
        assert_eq!((o.overlapping_pair_count, o.pair_count), (1, 3));
        let p = &o.overlapping_pairs[0];
        assert_eq!((p.a.as_str(), p.b.as_str(), p.window.start.as_str(), p.window.end.as_str(), p.window.days), ("Project A", "Project B", "2024-02-15", last, Some(days)));
    }
}

/// PostgreSQL manual, 9.9 Date/Time Functions, the OVERLAPS examples: start <= time < end.
#[test]
fn postgresql_overlaps_examples() {
    let overlap = |ranges: &str| with(ranges, "excluded", "").unwrap().overlap;
    assert!(overlap("2001-02-16 to 2001-12-21; 2001-10-30 to 2002-10-30"));
    // 100 days after 2001-02-16 is 2001-05-27.
    assert!(!overlap("2001-02-16 to 2001-05-27; 2001-10-30 to 2002-10-30"));
    assert!(!overlap("2001-10-29 to 2001-10-30; 2001-10-30 to 2001-10-31"));
}

/// Allen's thirteen relations, in the order and with the meaning of Table 1 on
/// ics.uci.edu/~alspaugh/cls/shr/allen.html ("a precedes b" ... "a is preceded by b").
/// The range b is always 10:00 to 12:00.
#[test]
fn allens_thirteen_relations() {
    for (a, name) in [
        ("08:00 to 2026-01-05 09:00", "before"),
        ("08:00 to 2026-01-05 10:00", "meets"),
        ("09:00 to 2026-01-05 11:00", "overlaps"),
        ("09:00 to 2026-01-05 12:00", "finished_by"),
        ("09:00 to 2026-01-05 13:00", "contains"),
        ("10:00 to 2026-01-05 11:00", "starts"),
        ("10:00 to 2026-01-05 12:00", "equals"),
        ("10:00 to 2026-01-05 13:00", "started_by"),
        ("10:30 to 2026-01-05 11:30", "during"),
        ("11:00 to 2026-01-05 12:00", "finishes"),
        ("11:00 to 2026-01-05 13:00", "overlapped_by"),
        ("12:00 to 2026-01-05 13:00", "met_by"),
        ("13:00 to 2026-01-05 14:00", "after"),
    ] {
        let o = go(&format!("2026-01-05 {a}\n2026-01-05 10:00 to 2026-01-05 12:00"));
        assert_eq!(o.relation, Some(name), "{a}");
        assert_eq!(o.overlap, !["before", "meets", "met_by", "after"].contains(&name), "{a}");
    }
    // Whole dates with the end day counted: the 5th is over when the 6th starts.
    assert_eq!(go("2026-01-01 to 2026-01-05; 2026-01-06 to 2026-01-09").relation, Some("meets"));
    assert_eq!(go("2026-01-01 to 2026-01-05; 2026-01-05 to 2026-01-09").relation, Some("overlaps"));
}

/// Luxon 3.7.2, run here: Interval.intersection and its length in seconds.
#[test]
fn luxon_instants() {
    for (a, b, start, end, length) in [
        ("2024-02-26T22:00+01:00/2024-03-01T06:00+01:00", "2024-02-29T00:00Z/2024-03-02T00:00Z", "2024-02-29T01:00:00+01:00", "2024-03-01T06:00:00+01:00", 104_400),
        ("2023-02-28T20:00-05:00/2023-03-01T04:00-05:00", "2023-03-01T00:30Z/2023-03-01T01:30Z", "2023-02-28T20:00:00-05:00", "2023-02-28T20:30:00-05:00", 1800),
        ("2026-01-01T00:00+14:00/2026-01-01T12:00+14:00", "2025-12-31T00:00-12:00/2025-12-31T12:00-12:00", "2026-01-01T02:00:00+14:00", "2026-01-01T12:00:00+14:00", 36_000),
        ("2026-06-30T23:45+05:45/2026-07-01T01:15+05:45", "2026-06-30T19:00Z/2026-06-30T21:00Z", "2026-07-01T00:45:00+05:45", "2026-07-01T01:15:00+05:45", 1800),
        ("1900-02-28T12:00Z/1900-03-01T12:00Z", "1900-03-01T00:00Z/1900-03-02T00:00Z", "1900-03-01T00:00:00Z", "1900-03-01T12:00:00Z", 43_200),
    ] {
        let w = go(&format!("{a}\n{b}")).shared_by_all.expect(a);
        assert_eq!((w.start.as_str(), w.end.as_str(), w.seconds), (start, end, Some(Number::Whole(length))));
    }
    // 12:00 at -03:30 is 15:30 UTC, so these only touch.
    let o = go("2026-03-31T10:00-03:30/2026-03-31T12:00-03:30; 2026-03-31T15:30Z/2026-03-31T17:00Z");
    assert_eq!((o.overlap, o.relation, o.gaps.len()), (false, Some("meets"), 0));
}

/// Luxon 3.7.2, run here, with one day added to the ends.
#[test]
fn luxon_whole_dates() {
    assert_eq!(shared(&go("2024-02-28 to 2024-02-29; 2024-02-29 to 2024-03-05")), Some(("2024-02-29", "2024-02-29", 1)));
    let o = go("2023-12-20 to 2024-03-01; 2024-02-01 to 2025-01-01");
    assert_eq!(shared(&o), Some(("2024-02-01", "2024-03-01", 30)));
    assert_eq!((o.ranges[0].window.days, o.ranges[1].window.days), (Some(73), Some(336)));
    let o = go("2026-01-01 to 2026-01-31; 2026-02-02 to 2026-02-03");
    assert_eq!((shared(&o), o.gaps.len(), o.gaps[0].start.as_str(), o.gaps[0].end.as_str(), o.gaps[0].days), (None, 1, "2026-02-01", "2026-02-01", Some(1)));
    // 2023 has no 29 February.
    let o = go("2023-02-27 to 2023-02-28; 2023-03-01 to 2023-03-02");
    assert_eq!((o.overlap, o.gaps.len(), o.merged.len(), o.covered.days), (false, 0, 1, Some(4)));
}

// ---- The rules for ends ----

#[test]
fn touching_ranges() {
    let days = "2026-01-01 to 2026-01-05\n2026-01-05 to 2026-01-09";
    for (end, overlap, a_days) in [("auto", true, 5), ("included", true, 5), ("excluded", false, 4)] {
        let o = with(days, end, "").unwrap();
        assert_eq!((o.overlap, o.ranges[0].window.days), (overlap, Some(a_days)), "{end}");
        assert!(noted(&o, "This depends on how the end is read"), "{end}");
    }
    let times = "A, 2026-01-05 09:00, 2026-01-05 10:00\nB, 2026-01-05 10:00, 2026-01-05 11:00";
    for (end, overlap) in [("auto", false), ("excluded", false), ("included", true)] {
        let o = with(times, end, "").unwrap();
        assert_eq!((o.overlap, o.relation), (overlap, Some("meets")), "{end}");
        assert!(noted(&o, "This depends on how the end is read"), "{end}");
        assert!(o.gaps.is_empty());
    }
    let o = with(times, "included", "").unwrap();
    assert_eq!(o.text, "A and B touch: they share only the moment 2026-01-05 10:00.");
    assert!(go("2026-01-01 to 2026-01-05; 2026-01-03 to 2026-01-09").notes.is_empty());
}

#[test]
fn empty_and_backward_ranges() {
    assert!(err("2026-01-05 to 2026-01-04; 2026-01-01 to 2026-01-09").contains("end is before the start"));
    assert!(err_end("2026-01-05 to 2026-01-04; 2026-01-01 to 2026-01-09", "excluded").contains("end is before the start"));
    assert!(err("2026-01-05T10:00Z to 2026-01-05T10:30+01:00; 2026-01-01T00:00Z to 2026-01-09T00:00Z").contains("end is before the start"));
    assert_eq!(go("2026-01-05 to 2026-01-05; 2026-01-01 to 2026-01-09").ranges[0].window.days, Some(1));
    assert!(err_end("2026-01-05 to 2026-01-05; 2026-01-01 to 2026-01-09", "excluded").contains("covers nothing"));
    let moment = "2026-01-05 10:00 to 2026-01-05 10:00; 2026-01-05 09:00 to 2026-01-05 10:00";
    assert!(err(moment).contains("covers nothing"));
    assert!(with(moment, "included", "").unwrap().overlap);
}

/// A whole date reaches to midnight at its end, so a time on the last day lies inside.
#[test]
fn dates_and_times_mixed() {
    let list = "Leave, 2026-01-01, 2026-01-05\nMeeting, 2026-01-05 09:00, 2026-01-05 10:30";
    let o = go(list);
    assert_eq!((o.overlap, o.relation), (true, Some("contains")));
    assert_eq!(o.shared_by_all.as_ref().unwrap().seconds, Some(Number::Whole(5400)));
    assert!(noted(&o, "with end set to excluded, Leave and Meeting would not overlap"));
    assert!(!with(list, "excluded", "").unwrap().overlap);
    // One range with a time at the start and a whole day at the end.
    let o = go("2026-01-05 12:00 to 2026-01-06; 2026-01-06 to 2026-01-07");
    let w = o.shared_by_all.unwrap();
    assert_eq!((w.start.as_str(), w.end.as_str(), w.days), ("2026-01-06", "2026-01-06", Some(1)));
    assert_eq!(o.ranges[0].window.end, "2026-01-07T00:00:00");
    // Whole dates next to times with one offset are days at that offset.
    let o = go("2026-01-05 to 2026-01-05; 2026-01-05T23:00-08:00 to 2026-01-06T01:00-08:00");
    assert_eq!(o.shared_by_all.as_ref().unwrap().length, "1 hour");
    assert!(noted(&o, "-08:00"));
    assert!(err("2026-01-05 to 2026-01-05; 2026-01-05T23:00-08:00 to 2026-01-06T01:00Z").contains("whole date has no UTC offset"));
}

// ---- Lists ----

#[test]
fn lists() {
    let o = go("A, 2026-01-01, 2026-01-10\nB, 2026-01-05, 2026-01-08\nC, 2026-01-08, 2026-01-12\nD, 2026-01-13, 2026-01-14\nE, 2026-01-20, 2026-01-21");
    let pairs: Vec<_> = o.overlapping_pairs.iter().map(|p| (p.a.as_str(), p.b.as_str(), p.relation, p.window.days.unwrap())).collect();
    assert_eq!(pairs, [("A", "B", "contains", 4), ("A", "C", "overlaps", 3), ("B", "C", "overlaps", 1)]);
    assert_eq!((o.pair_count, o.relation, shared(&o)), (10, None, None));
    // D starts the day after C ends, so they are joined.
    let merged: Vec<_> = o.merged.iter().map(|w| (w.start.as_str(), w.end.as_str())).collect();
    assert_eq!(merged, [("2026-01-01", "2026-01-14"), ("2026-01-20", "2026-01-21")]);
    assert_eq!((o.gaps[0].start.as_str(), o.gaps[0].end.as_str(), o.gaps[0].days, o.covered.days), ("2026-01-15", "2026-01-19", Some(5), Some(16)));
    let o = go("2026-01-01 to 2026-01-10; 2026-01-05 to 2026-01-08; 2026-01-08 to 2026-01-12");
    assert_eq!(o.text, "3 of 3 pairs overlap. All 3 ranges share 2026-01-08 (1 day).");
    assert_eq!(go("2026-01-01 to 2026-01-02; 2026-01-04 to 2026-01-05; 2026-01-07 to 2026-01-08").text, "None of the 3 ranges overlap.");
}

#[test]
fn names_of_ranges() {
    let names = |ranges: &str| go(ranges).ranges.into_iter().map(|r| r.name).collect::<Vec<_>>();
    assert_eq!(names("Zoë 😀, 2026-01-01, 2026-01-02\n2026-01-01/2026-01-02"), ["Zoë 😀", "Range 2"]);
    assert_eq!(names("Ben, 2026-01-01, 2026-01-02\nBen, 2026-01-03, 2026-01-04"), ["Ben (no. 1)", "Ben (no. 2)"]);
    assert_eq!(names("Name\tStart\tEnd\nA (x)\t2026-01-01\t2026-01-02\n\"B, C\",\"2026-01-03\",\"2026-01-04\""), ["A (x)", "B, C"]);
    assert_eq!(names("2026-01-01 to 2026-01-02, Anna\n2026-01-01 to 2026-01-02 (Ben)"), ["Anna", "Ben"]);
    assert_eq!(names("A: 2026-01-01 to 2026-01-05, B: 2026-01-03 to 2026-01-08"), ["A", "B"]);
    assert_eq!(names("| A | 2026-01-01 | 2026-01-05 |\n|---|---|---|\n- B 2026-01-03 2026-01-08"), ["A", "B"]);
    assert_eq!(names("Q1 2026, 2026-01-01, 2026-03-31; May 5, 2026-05-05, 2026-05-06"), ["Q1 2026", "May 5"]);
    assert_eq!(names("1. 2026-01-01 to 2026-01-05\n2. 2026-01-03 to 2026-01-08"), ["Range 1", "Range 2"]);
    assert_eq!(names("Do 2026-01-01 to 2026-01-10 and 2026-01-05 to 2026-01-15 overlap?"), ["Range 1", "Range 2"]);
}

// ---- Input ----

#[test]
fn ways_to_write_dates() {
    let start = |text: &str| go(&format!("{text} to 2026-12-31\n2026-01-01 to 2026-12-31")).ranges[0].window.start.clone();
    for text in [
        "2026-01-05", "2026-1-5", "2026/01/05", "2026.01.05", "20260105", "5 Jan 2026", "5-Jan-2026", "05 January 2026", "Jan 5, 2026",
        "January 5th, 2026", "5th of January 2026", "Mon 5 Jan 2026", "Monday, January 5, 2026", "２０２６-０１-０５", "2026\u{2011}01\u{2011}05",
    ] {
        assert_eq!(start(text), "2026-01-05", "{text}");
    }
    assert_eq!(start("25/12/2026"), "2026-12-25");
    assert_eq!(start("12/25/2026"), "2026-12-25");
    assert_eq!(start("04/04/2026"), "2026-04-04");
    assert!(err("2026-02-29 to 2026-03-01; 2026-01-01 to 2026-01-02").contains("days 1 to 28"));
    assert!(err("2026-04-31 to 2026-05-01; 2026-01-01 to 2026-01-02").contains("days 1 to 30"));
    assert!(err("2026-13-01 to 2026-05-01; 2026-01-01 to 2026-01-02").contains("no month 13"));
    assert!(err("1500-01-01 to 2026-05-01; 2026-01-01 to 2026-01-02").contains("1583 to 9999"));
    assert!(err("Tue 5 Jan 2026 to 2026-05-01; 2026-01-01 to 2026-01-02").contains("is a Monday"));
    assert!(err("2026-01 to 2026-03; 2026-01-01 to 2026-01-02").contains("no complete date"));
    assert!(err("2026-01-01 to today; 2026-01-01 to 2026-01-02").contains("actual date"));
}

#[test]
fn ways_to_write_times() {
    let start = |text: &str| go(&format!("{text} to 2026-12-31T00:00\n2026-01-01 to 2026-12-31")).ranges[0].window.start.clone();
    for (text, iso) in [
        ("2026-01-05 09:30", "2026-01-05T09:30:00"),
        ("2026-01-05T0930", "2026-01-05T09:30:00"),
        ("2026-01-05, 09:30:15", "2026-01-05T09:30:15"),
        ("2026-01-05T09:30:00.250", "2026-01-05T09:30:00.25"),
        ("2026-01-05T24:00", "2026-01-06T00:00:00"),
    ] {
        assert_eq!(start(text), iso, "{text}");
    }
    // 12 am is midnight and 12 pm is noon.
    let o = go("2026-01-05 12am to 12 p.m.; 2026-01-05 11:30 AM to 2026-01-05 1:00 pm");
    assert_eq!((o.ranges[0].window.length.as_str(), o.shared_by_all.unwrap().length.as_str()), ("12 hours", "30 minutes"));
    // Offsets in every form, also right before the slash of an ISO interval.
    for text in ["2026-01-05T09:00-05:00/2026-01-05T10:00-05:00", "2026-01-05 09:00-0500/2026-01-05 10:00-0500", "20260105T140000Z/20260105T150000Z", "2026-01-05 14:00 UTC to 2026-01-05 16:00 UTC+01:00"] {
        let o = go(&format!("{text}\n2026-01-05T14:30Z/2026-01-05T18:00Z"));
        assert_eq!(o.shared_by_all.unwrap().seconds, Some(Number::Whole(1800)), "{text}");
    }
    let bad = |text: &str| err(&format!("{text} to 2026-01-09 10:00; 2026-01-01 to 2026-01-02"));
    assert!(bad("2026-01-05 25:00").contains("no such time"));
    assert!(bad("2026-01-05 13pm").contains("from 1 to 12"));
    assert!(bad("2026-06-30T23:59:60Z").contains("leap second"));
    assert!(bad("2026-01-05T09:00+15:00").contains("+14:00"));
    assert!(bad("2026-01-05 9:5").contains("two digits"));
    assert!(bad("2026-01-05T09:00:00.1234567891").contains("9 decimals"));
}

/// Input that a person could mean in two ways: an error that says what to write, or a note.
#[test]
fn input_with_two_readings() {
    let other = "2026-01-01 to 2026-12-31";
    let e = |text: &str| err(&format!("{text}; {other}"));
    // 1. Day or month first.
    let m = e("03/04/2026 to 05/04/2026");
    assert!(m.contains("2026-04-03 (day first) or 2026-03-04 (month first)") && m.contains("date_order"));
    let o = go(&format!("03.04.2026 to 05.04.2026; {other}"));
    assert_eq!(o.ranges[0].window.start, "2026-04-03");
    assert!(noted(&o, "read day first"));
    for (order, start) in [("day_first", "2026-04-03"), ("month_first", "2026-03-04")] {
        for text in ["03/04/2026 to 05/05/2026", "03.04.2026 to 05.05.2026", "03-04-2026 to 05-05-2026"] {
            assert_eq!(with(&format!("{text}; {other}"), "", order).unwrap().ranges[0].window.start, start);
        }
    }
    assert!(with("12/25/2026 to 12/26/2026; 2026-01-01 to 2026-01-02", "", "day_first").unwrap_err().contains("no month 25"));
    // 2. A year of two digits.
    assert!(e("01/02/26 to 05/02/26").contains("two digits"));
    assert!(e("5-Jan-26 to 9-Jan-26").contains("two digits"));
    // 3. Until 12:00, or twelve hours behind UTC.
    assert!(e("2026-01-05 09:00-12:00").contains("put \" to \" before the end time"));
    assert!(e("2026-01-05 09:00-13:00").contains("put \" to \" before it"));
    assert!(e("2026-01-05 09:00-05").contains("UTC offset or an end time"));
    let o = go("2026-01-05 09:00-05:00 to 2026-01-05 10:00-05:00; 2026-01-05 09:30-05:00 to 2026-01-05 11:00-05:00");
    assert!(noted(&o, "was read as a UTC offset"));
    assert_eq!(go(&format!("2026-01-05 09:00–12:00; {other}")).ranges[0].window.length, "3 hours");
    // 4. Morning or afternoon.
    assert!(e("2026-01-05 2:00 to 4:00 pm").contains("no am or pm"));
    assert!(noted(&go(&format!("2026-01-05 2:00 to 4:00; {other}")), "2:00 is at night"));
    assert!(!noted(&go(&format!("2026-01-05 9:00 to 17:00; {other}")), "at night"));
    // 5. An end time on the next day, or a mistake.
    assert!(e("2026-01-05 22:00 to 02:00").contains("next day"));
    assert!(noted(&go(&format!("2026-01-05 20:00 to 22:00; {other}")), "on the day of the start"));
    // 6. Two days, or a range.
    assert!(e("2026-01-05 and 2026-01-07").contains("two separate days"));
    assert!(!go(&format!("between 2026-01-05 and 2026-01-07; {other}")).text.is_empty());
    assert!(e("2026-01-05").contains("write its date twice"));
    // 7. Which dates belong together.
    assert!(err("2026-01-01, 2026-01-10, 2026-01-05, 2026-01-15").contains("which belong together"));
    assert!(e("2026-01-01 to 2026-01-10 to 2026-01-15").contains("one range per line"));
    // 8. Midnight as the end: with or without that day.
    assert!(noted(&go("2026-01-01 00:00 to 2026-01-05 00:00; 2026-01-05 00:00 to 2026-01-06 00:00"), "the last day of each range is not covered"));
    assert!(noted(&go("2026-01-01 08:00 to 2026-01-01 23:59; 2026-01-02 00:00 to 2026-01-02 09:00"), "24:00"));
    // 9. Abbreviations of time zones: EST is used in America and Australia.
    assert!(e("2026-01-05 09:00 EST to 2026-01-05 10:00 EST").contains("UTC offset"));
    assert!(e("2026-01-05 09:00 to 2026-01-05 10:00 EST").contains("UTC offset"));
    // 10. Times with and without an offset.
    assert!(err("2026-01-05T09:00Z to 2026-01-05T10:00Z; 2026-01-05 09:00 to 2026-01-05 10:00").contains("no UTC offset"));
    // 11. Brackets and words for the rule about ends.
    assert!(e("[2026-01-05,2026-01-07)").contains("set end to"));
    assert!(e("2026-01-05 to 2026-01-07 inclusive").contains("set end to"));
    // 12. Columns in the other order.
    assert!(err("Name, End, Start\nA, 2026-01-05, 2026-01-01").contains("start of each range first"));
}

#[test]
fn bad_input() {
    for text in ["", " \n ", "2026-01-01 to 2026-01-02", "hello", "é", "\u{301}", "😀;;", "-", "T", "9", "2026-01-01T", "Jan", "1/", "::", "\0"] {
        assert!(with(text, "", "").is_err(), "{text:?}");
    }
    assert!(err("2026-01-01 to 2026-01-02").contains("There is only one"));
    assert!(err("Anna, 2026-01-01, 2026-01-05, 1,500 EUR; 2026-01-01 to 2026-01-02").contains("1,500 EUR"));
    assert!(err_end("2026-01-01 to 2026-01-02; 2026-01-01 to 2026-01-02", "yes").contains("auto, included, excluded"));
    assert!(with("2026-01-01 to 2026-01-02; 2026-01-01 to 2026-01-02", " Excluded ", "Day first").is_ok());
}

#[test]
fn limits() {
    let list = |n: usize| (0..n).map(|i| format!("R{i}, 2026-01-01, 2026-01-05")).collect::<Vec<_>>().join("\n");
    let o = go(&list(MAX_RANGES));
    assert_eq!((o.pair_count, o.overlapping_pair_count, o.overlapping_pairs.len()), (19_900, 19_900, MAX_PAIRS));
    assert!(noted(&o, "first 500 of 19900"));
    assert!(err(&list(MAX_RANGES + 1)).contains("more than 200"));
    let pad = |n: usize| format!("2026-01-01 to 2026-01-05;2026-01-01 to 2026-01-05{}", " ".repeat(n));
    let len = pad(0).chars().count();
    assert!(with(&pad(MAX_CHARS - len), "", "").is_ok());
    assert!(err(&pad(MAX_CHARS - len + 1)).contains("longer than 50000"));
    let name = |n: usize| format!("{}, 2026-01-01, 2026-01-05; 2026-01-01 to 2026-01-05", "é".repeat(n));
    assert!(with(&name(MAX_NAME_CHARS), "", "").is_ok());
    assert!(err(&name(MAX_NAME_CHARS + 1)).contains("longer than 100"));
    // The last possible day.
    assert_eq!(shared(&go("9999-12-31 to 9999-12-31; 9999-12-01 to 9999-12-31")), Some(("9999-12-31", "9999-12-31", 1)));
}

#[test]
fn lengths_without_noise() {
    let o = go("2026-01-05T09:00:00.1 to 2026-01-05T09:00:00.4; 2026-01-05T09:00 to 2026-01-06T10:01:01");
    assert_eq!((o.ranges[0].window.length.as_str(), o.ranges[0].window.seconds.clone()), ("0.3 seconds", Some(Number::Part(0.3))));
    assert_eq!(o.ranges[1].window.length, "1 day 1 hour 1 minute 1 second");
}

#[test]
fn report_for_the_page() {
    assert_eq!(
        go("Anna, 2026-01-05, 2026-01-10\nBen, 2026-01-14, 2026-01-20").report(),
        "No, Anna and Ben do not overlap. The gap between them is 3 days: 2026-01-11 to 2026-01-13.\n\n\
         Relation\nAnna ends before Ben starts. (Allen's interval relation: before)\n\n\
         Ranges\nAnna: 2026-01-05 to 2026-01-10 (6 days)\nBen: 2026-01-14 to 2026-01-20 (7 days)\n\n\
         Merged, 13 days in total\n2026-01-05 to 2026-01-10 (6 days)\n2026-01-14 to 2026-01-20 (7 days)\n\n\
         Gaps\n2026-01-11 to 2026-01-13 (3 days)\n\n\
         How it was read\nWhole dates: the end day is included, so 5 to 7 January is 3 days."
    );
}
