use super::*;

fn wake(time: &str) -> Input<'_> {
    Input { wake_time: time, ..Default::default() }
}

fn bed(time: &str) -> Input<'_> {
    Input { bedtime: time, ..Default::default() }
}

/// Cycles and time of every choice.
fn times(input: Input) -> Vec<(i32, String)> {
    calculate(&input).unwrap_or_else(|e| panic!("{input:?}: {e}")).choices.iter().map(|c| (c.cycles, clock_24(c.time))).collect()
}

fn list(items: [(i32, &str); 4]) -> Vec<(i32, String)> {
    items.map(|(n, t)| (n, t.to_string())).to_vec()
}

/// The time that was read, and the notes as one text.
fn given(input: Input) -> (String, String) {
    let a = calculate(&input).unwrap_or_else(|e| panic!("{input:?}: {e}"));
    (clock_24(a.time), a.notes.join("\n"))
}

fn error(input: Input) -> String {
    match calculate(&input) {
        Err(e) => e,
        Ok(a) => panic!("{input:?} was accepted: {}", a.summary),
    }
}

// The order for this tool: wake at 06:30, in bed by 21:15 (6 cycles, 9 h), 22:45 (5, 7.5 h), 00:15 (4, 6 h)
#[test]
fn wake_at_half_past_six() {
    assert_eq!(times(wake("06:30")), list([(6, "21:15"), (5, "22:45"), (4, "00:15"), (3, "01:45")]));
    let a = calculate(&wake("06:30")).unwrap();
    assert_eq!(a.choices.iter().map(|c| (c.minutes_asleep, c.enough, c.day_shift, c.day)).collect::<Vec<_>>(), [
        (540, true, -1, "the evening before"),
        (450, true, -1, "the evening before"),
        (360, false, 0, "the same day, after midnight"),
        (270, false, 0, "the same day, after midnight"),
    ]);
    assert!(a.notes.is_empty());
}

// The order for this tool: in bed at 23:00, wake at 05:15 (4), 06:45 (5), 08:15 (6)
#[test]
fn bed_at_eleven() {
    assert_eq!(times(bed("23:00")), list([(3, "03:45"), (4, "05:15"), (5, "06:45"), (6, "08:15")]));
    assert!(calculate(&bed("23:00")).unwrap().choices.iter().all(|c| c.day == "the next day"));
}

// python_cases.txt: 300 random cases, text and results made by a separate script with Python
// datetime and timedelta (strftime %H:%M and %I:%M %p)
#[test]
fn python_datetime() {
    let mut count = 0;
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split('|').collect();
        let input = Input { cycle_length: f[2], fall_asleep: f[3], ..if f[0] == "wake" { wake(f[1]) } else { bed(f[1]) } };
        let mut a = calculate(&input).unwrap_or_else(|e| panic!("{line}: {e}"));
        a.choices.sort_by_key(|c| c.cycles);
        for (c, expected) in a.choices.iter().zip(&f[4..]) {
            let twelve = clock_12(c.time);
            let twelve = if twelve.len() == 7 { format!("0{twelve}") } else { twelve };
            assert_eq!(format!("{}/{twelve}/{}/{:.2}", clock_24(c.time), c.day_shift, f64::from(c.minutes_asleep) / 60.0), **expected, "{line}");
        }
        count += a.choices.len();
    }
    assert_eq!(count, 1200);
}

// 12 AM is midnight: the order for this tool, and Python strptime("%I:%M %p")
#[test]
fn twelve_o_clock() {
    for (text, time) in [("12:00 AM", "00:00"), ("12 am", "00:00"), ("12:30 AM", "00:30"), ("12:00 PM", "12:00"), ("12:30pm", "12:30"), ("midnight", "00:00"), ("12 noon", "12:00"), ("24:00", "00:00")] {
        assert_eq!(given(wake(text)), (time.into(), String::new()), "{text}");
        assert_eq!(given(bed(text)), (time.into(), String::new()), "{text}");
    }
    assert_eq!((clock_12(0), clock_12(30), clock_12(720), clock_12(1439)), ("12:00 AM".into(), "12:30 AM".into(), "12:00 PM".into(), "11:59 PM".into()));
}

// Expected times: Python datetime, as in the first test of each kind
#[test]
fn days() {
    let day = |input: Input, cycles: i32| {
        let a = calculate(&input).unwrap();
        let c = a.choices.iter().find(|c| c.cycles == cycles).unwrap().clone();
        (clock_24(c.time), c.day_shift, c.day)
    };
    // 06:15 - 6 h 15 min is exactly midnight, which starts the day of waking up
    assert_eq!(day(wake("06:15"), 4), ("00:00".into(), 0, "midnight, as that day starts"));
    assert_eq!(day(wake("06:14"), 4), ("23:59".into(), -1, "the evening before"));
    assert_eq!(day(wake("2 AM"), 6), ("16:45".into(), -1, "the day before"));
    assert_eq!(day(wake("3 PM"), 6), ("05:45".into(), 0, "the same day"));
    // A bedtime after midnight: waking up is on the same date
    assert_eq!(day(bed("00:30"), 5), ("08:15".into(), 0, "the same day"));
    assert_eq!(day(bed("17:45"), 4), ("00:00".into(), 1, "the next day"));
    assert_eq!(day(bed("17:44"), 4), ("23:59".into(), 0, "the same day"));
}

#[test]
fn forms_of_a_time() {
    for text in ["6:30 AM", "06:30", "06:30:00", "6.30am", "6:30 a.m.", "6:30\u{202f}AM", " 6:30 a. m. ", "0630", "630am", "06h30", "\u{200e}06:30\u{200e}"] {
        assert_eq!(given(wake(text)), ("06:30".into(), String::new()), "{text}");
    }
    for text in ["18h30", "18 h 30", "1830", "18:30", "6:30 PM", "06:30 PM", "6 : 30 PM", "1830h", "1830 hrs", "18:30 h"] {
        assert_eq!(given(wake(text)), ("18:30".into(), String::new()), "{text}");
    }
    assert_eq!(given(bed("23")).0, "23:00");
    assert_eq!(given(bed("23h")).0, "23:00");
    assert_eq!(given(bed("11pm")).0, "23:00");
}

// Two meanings 1: morning or evening, for waking up
#[test]
fn waking_up_without_am_or_pm() {
    for text in ["6:30", "630", "6h30"] {
        let (time, note) = given(wake(text));
        assert_eq!(time, "06:30");
        assert_eq!(note, format!("\"{text}\" has no AM or PM. It was read as a time in the morning, 06:30 (6:30 AM). If you mean 6:30 PM, write it with PM."));
    }
    assert_eq!(given(wake("7")).0, "07:00");
}

// Two meanings 2: a bedtime of 11:00 is in the evening, 1:30 in the night, and 5:30 is not clear
#[test]
fn bedtime_without_am_or_pm() {
    let (time, note) = given(bed("11:00"));
    assert_eq!((time.as_str(), note.as_str()), ("23:00", "\"11:00\" has no AM or PM. It was read as a time in the evening, 23:00 (11:00 PM). If you mean 11:00 AM, write it with AM."));
    assert_eq!(given(bed("7:00")).0, "19:00");
    let (time, note) = given(bed("1:30"));
    assert!(time == "01:30" && note.contains("in the night") && note.ends_with("If you mean 1:30 PM, write it with PM."), "{note}");
    assert_eq!(given(bed("4:59")).0, "04:59");
    for text in ["5:00", "5:30", "6:59", "630"] {
        assert!(error(bed(text)).contains("can be in the morning or in the evening"), "{text}");
    }
    assert_eq!(error(bed("5:30")), "bedtime: \"5:30\" can be in the morning or in the evening. Write 5:30 AM for the morning or 5:30 PM for the evening.");
    // With a zero in front it is the 24-hour form
    let (time, note) = given(bed("09:30"));
    assert!(time == "09:30" && note.contains("write 21:30 or 9:30 PM"), "{note}");
}

// Two meanings 3: 12:30 is after midnight or after noon
#[test]
fn half_past_twelve() {
    for input in [wake("12:30"), bed("12:30"), wake("1230"), bed("12h30")] {
        assert!(error(input).ends_with("can be at night or in the middle of the day. Write 00:30 for the night or 12:30 PM for the day."));
    }
    assert!(error(bed("12")).ends_with("Write 00:00 for the night or 12:00 PM for the day."));
}

// Two meanings 4: 6.30 is a time or 6.3 hours; 6.5 is refused
#[test]
fn points() {
    let (time, note) = given(wake("6.30"));
    assert!(time == "06:30" && note.contains("The point in \"6.30\" was read as the mark between hours and minutes.") && note.contains("has no AM or PM"), "{note}");
    let (time, note) = given(bed("22.45"));
    assert!(time == "22:45" && note.contains("point") && !note.contains("AM or PM"), "{note}");
    for text in ["6.5", "6.3", "6,30", "22.5"] {
        assert!(error(wake(text)).contains("is not one time of day"), "{text}");
    }
}

// Two meanings 5 and 6: a length of 1.5 is in hours; 1.30 is 1.3 hours or 1 h 30 min
#[test]
fn lengths() {
    let run = |cycle_length| calculate(&Input { cycle_length, ..wake("06:30") }).map(|a| (a.cycle, a.notes.join(" ")));
    for text in ["90", "90 min", "90min", "90 minutes", "1 h 30 min", "1h30", "1:30", "01:30", "1 hr 30", "90.0", ""] {
        assert_eq!(run(text), Ok((90, String::new())), "{text}");
    }
    for text in ["1.5", "1,5", "1.5 h", "1.5 hours"] {
        assert_eq!(run(text), Ok((90, format!("\"{text}\" was read as 1.5 hours, which is 90 minutes."))));
    }
    assert_eq!(run("2"), Ok((120, "\"2\" was read as 2 hours, which is 120 minutes.".into())));
    assert_eq!(run("2 h"), Ok((120, String::new())));
    assert_eq!(run("1.333 h").unwrap_err(), "cycle_length: \"1.333 h\" is not a whole number of minutes. Write whole minutes, such as 80 min.");
    assert!(run("92.5").unwrap_err().contains("whole number of minutes"));
    for (text, minutes) in [("69", "69"), ("121", "121"), ("1", "60"), ("0", "0"), ("-90", "-90"), ("1,500", "1500"), ("69.9", "69.9")] {
        assert_eq!(run(text).unwrap_err(), format!("cycle_length: \"{text}\" is {minutes} minutes. Use 70 to 120 minutes, such as 90 min."));
    }
    for text in ["90 min 0 s", "about 90", "90 or 100", "90 100", "80-90", "90 min 30", "1 h 75", "1/2", "90%", "٩٠", "½ h", "1.5 h 10 min", "1:5", "90 min (average)", "NaN", "inf", "9e1"] {
        assert!(run(text).unwrap_err().contains("is not one length of time"), "{text}");
    }
}

#[test]
fn falling_asleep() {
    let run = |fall_asleep| calculate(&Input { fall_asleep, ..bed("23:00") }).map(|a| a.fall_asleep);
    for (text, minutes) in [("0", 0), ("", 15), ("20", 20), ("1", 1), ("2", 2), ("60 min", 60), ("1 h", 60), ("0.25 h", 15), ("0:20", 20)] {
        assert_eq!(run(text), Ok(minutes), "{text}");
    }
    for text in ["61", "-1", "2 h", "1.5 h"] {
        assert!(run(text).unwrap_err().contains("Use 0 to 60 minutes"), "{text}");
    }
    assert!(run("0.5").unwrap_err().contains("not a whole number"));
}

#[test]
fn refused() {
    assert!(error(wake("")).contains("Give the time to wake up"));
    assert!(error(Input { bedtime: "23:00", ..wake("06:30") }).contains("Give one of them"));
    assert!(error(bed("now")).contains("no clock"));
    for text in ["6:30 7:00", "22:00-06:00", "6 30", "at 6:30", "6:30 tomorrow", "6:30 AM PM", "6:30 UTC+2", "6:30 XYZ", "6:30 EST PST", "EST", "630 hrs", "18.30 h", "06h30m", "Wake up: 6:30 AM", "6:30 AM tomorrow", "6:30 h AM", "-6:30", "6:3", "6:30:60", "6:30:5", "6:30:00:00", "2027-01-02T06:30", "half past six", "6:30 (weekdays)", "６：３０", "é", "日本語", "6:30 é", "é30", "6h3", "6 hours", ":", ".", "6:", "6:30 .", "030", "12345", "6O0", "1/2", "00006:30"] {
        for input in [wake(text), bed(text)] {
            assert!(error(input).contains("is not one time of day"), "{text}");
        }
    }
    assert!(error(wake("6:60 am")).contains("60 minutes"));
    assert!(error(wake("25:00")).contains("the hour 25"));
    assert!(error(wake("24:30")).contains("the hour 24"));
    assert!(error(wake("25 pm")).contains("from 1 to 12"));
    assert_eq!(error(wake("18:30 AM")), "wake_time: \"18:30 AM\" contradicts itself: 18:30 is 6:30 PM.");
    assert!(error(bed("0:30 PM")).contains("00:30 is 12:30 AM"));
    for long in ["9".repeat(41), "é".repeat(50_000), format!("6:30{}AM", " ".repeat(50))] {
        assert!(error(wake(&long)).contains("longer than 40 characters"));
        assert!(error(Input { cycle_length: &long, ..wake("7 am") }).contains("longer than 40 characters"));
    }
}

/// Every time of the day means itself in both forms, except 10:00 to 12:59 without AM or PM.
#[test]
fn every_minute() {
    for t in 0..DAY {
        for text in [clock_12(t), if (600..780).contains(&t) { clock_12(t).to_lowercase() } else { clock_24(t) }] {
            assert_eq!(calculate(&wake(&text)).unwrap().time, t, "{text}");
            assert_eq!(calculate(&bed(&text)).unwrap().time, t, "{text}");
        }
    }
}

#[test]
fn report() {
    let a = calculate(&wake("6:30")).unwrap().report();
    assert!(a.starts_with("To wake up at 06:30 (6:30 AM), be in bed by 21:15 (9:15 PM) or 22:45 (10:45 PM) for 7 hours of sleep or more.\n\nBe in bed by:\n21:15 (9:15 PM), the evening before: 6 cycles, 9 h asleep ✓\n22:45 (10:45 PM), the evening before: 5 cycles, 7 h 30 min asleep ✓\n00:15 (12:15 AM), the same day, after midnight: 4 cycles, 6 h asleep\n"), "{a}");
    assert!(a.ends_with(ABOUT));
    // 6 cycles of 70 minutes are exactly 7 hours
    let a = calculate(&Input { cycle_length: "70", ..bed("23:00") }).unwrap();
    assert_eq!(a.summary, "If you go to bed at 23:00 (11:00 PM), wake up at 06:15 (6:15 AM) for 7 hours of sleep or more.");
    let a = calculate(&Input { cycle_length: "120", ..bed("23:00") }).unwrap();
    assert!(a.summary.contains("wake up at 07:15 (7:15 AM), 09:15 (9:15 AM) or 11:15 (11:15 AM) for"), "{}", a.summary);
}

// Review: the time of a clock is not clear without AM or PM. The button on the page and the
// descriptions give it with AM or PM. 14:50 to 19:20 and 17:15 to 21:45 are from the review.
#[test]
fn current_time() {
    for (text, expected) in [
        ("10:05 AM", [(3, "14:50"), (4, "16:20"), (5, "17:50"), (6, "19:20")]),
        ("12:30 PM", [(3, "17:15"), (4, "18:45"), (5, "20:15"), (6, "21:45")]),
    ] {
        assert_eq!(times(bed(text)), list(expected));
        assert!(calculate(&bed(text)).unwrap().notes.is_empty());
    }
    assert!(error(bed("now")).ends_with("Write the current time with AM or PM, such as 11:10 PM."));
}

// Review: 1.30 h is mostly meant as 1 h 30 min, which is 90 minutes; 1.3 x 60 = 78
#[test]
fn hours_with_two_decimals() {
    let cycle = |cycle_length| calculate(&Input { cycle_length, ..wake("7 am") }).map(|a| (a.cycle, a.notes.join(" ")));
    for text in ["1.30", "1,30", "1.30 h", "1,30 h", "1.30h", "1.30 hours"] {
        assert_eq!(cycle(text).unwrap_err(), format!("cycle_length: \"{text}\" can be 1.3 hours, which is 78 minutes, or 1 h 30 min, which is 90 minutes. Write 78 min or 90 min."));
    }
    // 1.33 x 60 = 79.8 is rounded in the advice, and 1.10 x 60 = 66 is too short, so one advice is left
    assert!(cycle("1.33 h").unwrap_err().ends_with("can be 1.33 hours, which is 79.8 minutes, or 1 h 33 min, which is 93 minutes. Write 80 min or 93 min."));
    assert!(cycle("1.10 h").unwrap_err().ends_with("Write 70 min."));
    // There are no 60 or 75 minutes on a clock, so one reading is left: 1.6 x 60 = 96, 1.75 x 60 = 105
    for (text, hours, minutes) in [("1.60", "1.6", 96), ("1.60 h", "1.6", 96), ("1.75 h", "1.75", 105)] {
        assert_eq!(cycle(text), Ok((minutes, format!("\"{text}\" was read as {hours} hours, which is {minutes} minutes."))));
    }
    let fall = |fall_asleep| calculate(&Input { fall_asleep, ..wake("7 am") }).map(|a| (a.fall_asleep, a.notes.join(" ")));
    assert!(fall("0.30 h").unwrap_err().ends_with("can be 0.3 hours, which is 18 minutes, or 0 h 30 min, which is 30 minutes. Write 18 min or 30 min."));
    assert_eq!(fall("0.25 h"), Ok((15, "\"0.25 h\" was read as 0.25 hours, which is 15 minutes.".into())));
    assert_eq!(fall("0.50 h").unwrap().0, 30);
    assert!(fall("1.30 h").unwrap_err().ends_with("is 78 minutes. Use 0 to 60 minutes, such as 15 min."));
}

// Review: a fraction without a unit is mostly meant in hours. A quarter of an hour is 15 minutes.
#[test]
fn falling_asleep_in_hours_without_a_unit() {
    let run = |fall_asleep: &str| calculate(&Input { fall_asleep, ..wake("7 am") }).map(|a| a.fall_asleep);
    for (text, advice) in [("0.25", "0.25 h or 15 min"), ("0,25", "0.25 h or 15 min"), ("0.5", "0.5 h or 30 min"), ("0.2", "0.2 h or 12 min"), ("0.75", "0.75 h or 45 min")] {
        assert_eq!(run(text).unwrap_err(), format!("fall_asleep: \"{text}\" has no unit, so it is in minutes, and it is not a whole number of minutes. If you mean hours, write {advice}."));
        // The advice works, and both forms mean the same.
        let (hours, minutes) = advice.split_once(" or ").unwrap();
        assert_eq!(run(hours).unwrap(), run(minutes).unwrap());
    }
    // 0.333 x 60 = 19.98 and 1.5 x 60 = 90
    assert!(run("0.333").unwrap_err().ends_with("If you mean hours, write whole minutes, such as 20 min."));
    assert!(run("0.15").unwrap_err().ends_with("Write 9 min or 15 min."));
    assert!(run("1.5").unwrap_err().ends_with("If you mean hours, it is 90 minutes, and the most is 60. Write whole minutes, such as 15 min."));
    assert!(run("7.5").unwrap_err().ends_with("Write whole minutes, such as 8 min."));
}

// Review: forms that people paste. 5400 / 60 = 90. "0630 hrs" is 06:30 (US military time).
#[test]
fn pasted_forms() {
    let zone = |z: &str| format!("The time zone {z} was not used: the results are in the same time zone as the time you gave.");
    for (text, time, note) in [
        ("6:30 AM EST", "06:30", zone("EST")),
        ("6:30 a.m. est", "06:30", zone("EST")),
        ("18:30CEST", "18:30", zone("CEST")),
        ("18:30 hrs IST", "18:30", zone("IST")),
        ("noon GMT", "12:00", zone("GMT")),
        ("0630 hrs", "06:30", String::new()),
        ("0630 hours", "06:30", String::new()),
        ("1230 hrs", "12:30", String::new()),
        ("6 : 30 AM", "06:30", String::new()),
        ("18:30 Uhr", "18:30", String::new()),
        ("06:30:45", "06:30", "The seconds in \"06:30:45\" were left out.".into()),
        ("6:30:45 PM", "18:30", "The seconds in \"6:30:45 PM\" were left out.".into()),
    ] {
        assert_eq!(given(wake(text)), (time.into(), note), "{text}");
    }
    // Without AM or PM these are as unclear as the time alone.
    assert!(given(wake("6:30 Uhr")).1.contains("has no AM or PM"));
    assert!(given(wake("6:30 EST")).1.contains("has no AM or PM"));
    assert!(error(bed("12:30 Uhr")).contains("at night or in the middle of the day"));
    // hrs is the 24-hour form, so 10:30 is not in the evening.
    let (time, note) = given(bed("1030 hrs"));
    assert!(time == "10:30" && note.ends_with("is in the morning in 24-hour form. If you go to bed in the evening, write 22:30 or 10:30 PM."), "{note}");
    let (time, note) = given(bed("12:30 hrs"));
    assert!(time == "12:30" && note.ends_with("is in the middle of the day in 24-hour form. If you go to bed at night, write 00:30 or 12:30 AM."), "{note}");
    let cycle = |cycle_length| calculate(&Input { cycle_length, ..wake("7 am") }).map(|a| (a.cycle, a.notes.len()));
    for text in ["5400 s", "5400s", "5400 sec", "5400 seconds"] {
        assert_eq!(cycle(text), Ok((90, 0)), "{text}");
    }
    assert!(cycle("90 s").unwrap_err().ends_with("is 1.5 minutes. Use 70 to 120 minutes, such as 90 min."));
    assert!(cycle("5430 s").unwrap_err().contains("not a whole number of minutes"));
}

// Review: a reading that could hide a typing slip gets a note. Python strftime: 19:00 is 07:00 PM.
#[test]
fn notes_for_unusual_times() {
    for (text, time, note) in [
        ("0", "00:00", "\"0\" is only an hour. It was read as 00:00 (12:00 AM) in 24-hour form."),
        ("19", "19:00", "\"19\" is only an hour. It was read as 19:00 (7:00 PM) in 24-hour form."),
        ("07", "07:00", "\"07\" is only an hour. It was read as 07:00 (7:00 AM) in 24-hour form."),
        ("18:30 PM", "18:30", "\"18:30 PM\" has an hour in 24-hour form and PM. It was read as 18:30 (6:30 PM)."),
        ("0 am", "00:00", "\"0 am\" has an hour in 24-hour form and AM. It was read as 00:00 (12:00 AM)."),
        ("123", "01:23", "\"123\" has no AM or PM. It was read as a time in the morning, 01:23 (1:23 AM). If you mean 1:23 PM, write it with PM."),
    ] {
        assert_eq!(given(wake(text)), (time.into(), note.into()), "{text}");
    }
    assert!(given(bed("23")).1.contains("is only an hour"));
}
