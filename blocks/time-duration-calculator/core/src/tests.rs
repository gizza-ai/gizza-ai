use super::*;

fn ask(text: &str, mode: Mode, format: Format) -> Result<Answer, String> {
    calculate(text, mode, format)
}

/// The first line of the report without "Result: ", with automatic detection
fn auto(text: &str) -> String {
    first_line(ask(text, Mode::Auto, Format::HoursMinutes))
}

fn first_line(a: Result<Answer, String>) -> String {
    match a {
        Ok(a) => a.report().lines().next().unwrap().trim_start_matches("Result: ").to_string(),
        Err(e) => e,
    }
}

/// `h:mm:ss` of a duration, or the error
fn time(text: &str) -> String {
    match ask(text, Mode::Auto, Format::HoursMinutes) {
        Ok(Answer { outcome: Outcome::Duration { seconds, .. }, .. }) => hms(&seconds),
        Ok(a) => format!("clock: {}", first_line(Ok(a))),
        Err(e) => e,
    }
}

fn notes(text: &str) -> String {
    ask(text, Mode::Auto, Format::HoursMinutes).unwrap_or_else(|e| panic!("{text}: {e}")).notes.join("\n")
}

fn fails(text: &str, part: &str) {
    match ask(text, Mode::Auto, Format::HoursMinutes) {
        Ok(a) => panic!("{text:?} gave {}", a.report()),
        Err(e) => assert!(e.starts_with("expression: ") && e.contains(part), "{text:?}: {e}"),
    }
}

// The values of the order for this tool
#[test]
fn order_values() {
    let a = ask("7:45 + 8:30 + 6:50", Mode::Auto, Format::HoursMinutes).unwrap().report();
    assert!(a.starts_with("Result: 23:05:00 (23 h 5 min)\n\nDecimal hours: 23.0833\nTotal minutes: 1385\nTotal seconds: 83100\n"), "{a}");
    assert_eq!(time("1:23:45 − 0:45:50"), "0:37:55");
    assert_eq!(time("1:23:45 - 0:45:50"), "0:37:55");
    assert_eq!(auto("9:15 PM to 6:40 AM"), "9:25:00 (9 h 25 min)");
    assert_eq!(auto("22:30 + 3 h 45 min"), "02:15 (2:15 AM), the next day");
    assert_eq!(time("2:30 × 3"), "7:30:00");
    assert_eq!(time("1:30 + 2:45"), "4:15:00");
}

// Examples printed on calculator.net/time-duration-calculator.html (13:57, 9:22, 9:58) and
// omnicalculator.com/everyday-life/time-duration (8:13 am)
#[test]
fn published_examples() {
    assert_eq!(time("13:57 - 9:22"), "4:35:00");
    assert_eq!(time("9:22 to 13:57"), "4:35:00");
    assert_eq!(time("9:58-13:57"), "3:59:00");
    assert_eq!(time("8:13 am to 4:55 pm"), "8:42:00");
    assert_eq!(time("8:13 am - 4:07 pm"), "7:54:00");
    assert_eq!(time("4:07 pm to 8:13 am"), "16:06:00");
    assert_eq!(time("0:30 to 12:30 am"), "0:00:00");
}

// 300 cases that a separate script made and calculated with datetime and timedelta
#[test]
fn python_datetime() {
    let mut n = 0;
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split('|').collect();
        let text = f[0].replace("\\n", "\n");
        let a = ask(&text, Mode::read(f[1]).unwrap(), Format::read(f[2]).unwrap()).unwrap_or_else(|e| panic!("{line}: {e}"));
        let got = match a.outcome {
            Outcome::Duration { seconds, .. } => decimal(&(seconds * int(1000)), 0),
            Outcome::Clock { time, days, .. } => format!("{:02}:{:02}:{:02}{days:+}", time / 3_600_000, time / 60_000 % 60, time / 1000 % 60),
        };
        assert_eq!(got, f[3], "{line}");
        n += 1;
    }
    assert_eq!(n, 300);
}

#[test]
fn exact_fractions() {
    assert_eq!(time("1:00 ÷ 3 × 3"), "1:00:00");
    assert!(!notes("1:00 ÷ 3 × 3").contains("rounded"));
    assert_eq!(time("0.1 h + 0.2 h"), "0:18:00");
    assert_eq!(time("1:00 ÷ 7"), "0:08:34.286");
    assert!(notes("1:00 ÷ 7").contains("rounded to 0.001 s"));
    assert_eq!(time("0:00:01.5 + 0.25 s"), "0:00:01.75");
}

// Two meanings 1: h:mm or mm:ss
#[test]
fn hours_or_minutes() {
    assert!(notes("1:30").contains("read as hours and minutes (h:mm)"));
    let a = ask("1:30 + 2:45", Mode::Auto, Format::MinutesSeconds).unwrap();
    assert!(a.report().starts_with("Result: 0:04:15 (4 min 15 s)"));
    assert!(a.notes[0].contains("minutes and seconds (mm:ss)"));
    // Three parts and clock times do not depend on it.
    for (text, want) in [("1:00:30", "1:00:30"), ("9:00 to 17:30", "8:30:00"), ("90:15", "1:30:15"), ("1:30.5", "0:01:30.5"), ("7:30-5:15", "0:02:15"), ("2:00 h + 1:00", "2:01:00")] {
        assert!(first_line(ask(text, Mode::Auto, Format::MinutesSeconds)).starts_with(want), "{text}");
    }
    assert!(first_line(ask("22:30 + 1:30", Mode::Clock, Format::MinutesSeconds)).starts_with("22:31:30 (10:31:30 PM), the same day"));
    fails("1:30.5", "choose mm:ss");
    fails("1:30 min", "mixes two forms");
    assert_eq!(time("1:30 h"), "1:30:00");
}

// Two meanings 2: 1.30 is 1.3 hours
#[test]
fn decimal_hours() {
    assert_eq!(time("1.30"), "1:18:00");
    assert!(notes("1.30").contains("1 h 18 min, not 1:30. For 1 h 30 min, write 1:30"));
    assert!(notes("1.30 h").contains("not 1:30"));
    assert!(notes("7.75").contains("7.75 was read as decimal hours: 7 h 45 min."));
    assert_eq!(notes("1.5 h"), "");
    assert_eq!(time("7.5, 8.25, .5"), "16:15:00");
    assert!(notes("1.500 h").contains("1500"));
    for text in ["8", "90 + 30", "7.5, 8", "9 to 5", "9-5pm"] {
        assert!(ask(text, Mode::Auto, Format::HoursMinutes).is_err(), "{text}");
    }
}

// Two meanings 3: a hyphen is a range or a subtraction
#[test]
fn hyphens() {
    for (text, want) in [
        ("9:00-17:30", "8:30:00"), ("9:00 - 17:30", "8:30:00"), ("9:00–17:30", "8:30:00"), ("9:00 – 17:30", "8:30:00"),
        ("9:00-17:30 - 0:30", "8:00:00"), ("9:00-17:30 − 0:30", "8:00:00"), ("9:00 - 17:30 - 0:30", "8:00:00"), ("9:00 to 17:30 - 30 min", "8:00:00"),
        ("9:00-12:00, 13:00-17:15", "7:15:00"), ("9:00 - 12:00 + 13:00 - 17:00", "7:00:00"), ("8:00 - 11:30\n13:00 - 17:00", "7:30:00"), ("8:00 - 11:30 + 11:45 - 15:00", "6:45:00"),
        ("9:00-17:30 × 5", "42:30:00"), ("3 × 9:00-10:00", "3:00:00"), ("1:00 + 9:00-17:30", "9:30:00"),
        ("18:00-24:00", "6:00:00"), ("0:00 to 24:00", "24:00:00"), ("0630-1945", "13:15:00"), ("7h45-16h30", "8:45:00"),
        ("0:30 - 1:45", "-1:15:00"), ("0:30 − 1:45", "-1:15:00"), ("9:00 − 17:30", "-8:30:00"), ("17:30 - 9:00", "8:30:00"), ("40:00-38:30", "1:30:00"), ("24:00-1:30", "22:30:00"),
        ("7:45+8:30-9:00", "7:15:00"), ("20:00 + 3:00 - 13:30", "9:30:00"), ("-1:30", "-1:30:00"), ("-1:30-0:45", "-2:15:00"), ("-1:30 - 2:45", "-4:15:00"), ("2 h-45 min", "1:15:00"),
        ("7:45, 8:30, -0:30", "15:45:00"), ("9:00-17:30, -0:30", "8:00:00"), ("-1:30 to 2:45", "-1:15:00"),
    ] {
        assert_eq!(time(text), want, "{text}");
    }
    for text in ["9:00-17:30", "9:00 - 17:30", "0:30 - 1:45", "9:00 − 17:30", "17:30 - 9:00"] {
        let n = notes(text);
        assert!(n.contains("was read as the time from") || n.contains("If they are clock times, write"), "{text}: {n}");
    }
    for text in ["22:00-06:00", "1:30-0:45", "10:00-2:00", "9:15 PM - 1:30", "-1:30-2:45", "9:00 to 17:30\n22:00 - 6:00"] {
        fails(text, "can ");
    }
    fails("9:00-12:00-17:00", "follows a range");
    fails("17:30-25:00", "25:00 is not a clock time");
    fails("9 PM − 6 AM", "Write \"9 PM to 6 AM\" (9:00:00) if 6 AM is on the next day, or \"6 AM to 9 PM\" (15:00:00)");
    let minus = |t| first_line(ask(t, Mode::Durations, Format::HoursMinutes));
    assert_eq!(minus("9:00-17:30"), "-8:30:00 (-8 h 30 min)");
    assert!(minus("9:00 to 17:30").contains("Choose the mode between or auto"));
    let between = |t| first_line(ask(t, Mode::Between, Format::HoursMinutes));
    assert!(between("22:00 - 06:00").starts_with("8:00:00"));
    assert!(between("9:00 - 17:30 - 0:30").starts_with("8:00:00"));
    assert!(between("9:00\n17:30").contains("needs a start and an end"));
    assert!(between("2 h + 3 h").contains("needs a start and an end"));
    assert!(between("9:00 to 17:30\n-0:30").starts_with("8:00:00"));
    assert!(between("9:00 - 17:30 + 0:30 - 0:15").contains("can be a range or a subtraction here"));
}

/// The texts between quotation marks after "write"
fn advice(message: &str) -> Vec<String> {
    let parts = message.split("rite ").skip(1).flat_map(|p| match p.contains('"') {
        true => p.split('"').skip(1).step_by(2).collect::<Vec<_>>(),
        false => p.split([',', '.']).next().unwrap().split(" or ").collect(),
    });
    parts.filter(|t| t.contains(|c: char| c.is_ascii_digit())).map(String::from).collect()
}

#[test]
fn advice_works() {
    for text in ["22:00-06:00", "1:30-0:45", "10:00-2:00", "9:00-9:00", "9:15 PM - 1:30", "-1:30-2:45", "9:00 to 5:00", "12:30 to 1:15", "9 PM − 6 AM", "90", "-2 h, 15 min",
        "5:30 PM - 9:00 AM", "5pm-9am", "1730 - 0900", "1000-0200", "5:30 PM − 9:00 AM", "9 AM − 5 PM", "18:00 - midnight", "9 to 5", "9 to 17", "9-5pm", "9pm-11", "9.00 to 17.30", "1:00 to 5:00 PM", "1130 - 1 AM", "9:00\t17:30", "9 AM\t5 PM", "PT1H30M", "1'30\"", "3:1O", "Mon-Fri 9:00-17:30", "Mon 9:00 to Tue 9:00"] {
        let e = ask(text, Mode::Auto, Format::HoursMinutes).unwrap_err();
        let found = advice(&e);
        assert!(!found.is_empty(), "{e}");
        for a in found {
            assert!(!time(&a).starts_with("expression"), "{text}: {a}: {}", time(&a));
        }
    }
    for text in ["10:00 - 2:00", "17:30 - 9:00", "0:30 - 1:45", "12:00 - 24:00", "5:30 PM − 9:00", "1.005 min", "1.500"] {
        for a in advice(&notes(text)) {
            assert!(!time(&a).starts_with("expression"), "{text}: {a}: {}", time(&a));
        }
    }
    let e = time("10:00-2:00");
    assert!(e.contains("\"10:00 to 14:00\" (4:00:00) or \"10:00 AM to 2:00 AM\" (16:00:00)") && e.contains("\"10:00 - 2 h\" (8:00:00)"), "{e}");
}

// Two meanings 4: a value at the start can be a clock time
#[test]
fn clock_or_duration() {
    assert_eq!(auto("9:15 PM + 1:30"), "22:45 (10:45 PM), the same day");
    assert_eq!(auto("1:00 AM - 90 min"), "23:30 (11:30 PM), the day before");
    assert_eq!(auto("1945 + 2 h"), "21:45 (9:45 PM), the same day");
    assert!(notes("1945 + 2 h").contains("1945 was read as the clock time 19:45."));
    assert_eq!(auto("noon + 60 h"), "00:00 (12:00 AM), 3 days later");
    assert_eq!(auto("22:30 + 3h45"), "02:15 (2:15 AM), the next day");
    assert!(notes("22:30 + 3 h 45 min").contains("As a duration, the result is 26:15:00"));
    assert_eq!(time("22:30 + 3:45"), "26:15:00");
    assert!(notes("22:30 + 3:45").contains("the answer is 02:15 the next day"));
    assert!(notes("9:00 + 20 h").contains("the answer is 05:00 the next day"));
    assert_eq!(time("14h30 + 12h15"), "26:45:00");
    let clock = |t| first_line(ask(t, Mode::Clock, Format::HoursMinutes));
    assert_eq!(clock("1:30 - 2:45"), "22:45 (10:45 PM), the day before");
    assert_eq!(clock("0:30 − 49:00"), "23:30 (11:30 PM), 3 days earlier");
    assert_eq!(clock("22:30 + 1:15 × 3"), "02:15 (2:15 AM), the next day");
    for (text, part) in [("27:15 + 1:00", "0:00 to 23:59"), ("24:00 + 1:00", "only be the end"), ("9:00", "only one clock time"), ("9:00 × 2", "cannot be multiplied"), ("9:00\n1:00", "on one line"), ("-9:00 + 1:00", "sign in front")] {
        assert!(clock(text).contains(part), "{text}: {}", clock(text));
    }
}

// Two meanings 5: am and pm, or the half of the day missing
#[test]
fn clock_times() {
    for (text, want) in [
        ("12 AM to 12 PM", "12:00:00"), ("12:30 am to 1 am", "0:30:00"), ("midnight to noon", "12:00:00"), ("12 noon to 5pm", "5:00:00"), ("7.45pm to 9 p.m.", "1:15:00"),
        ("9 A.M. until 5 P.M.", "8:00:00"), ("9:15:30 PM to 9:16 PM", "0:00:30"), ("0900 to 1730", "8:30:00"), ("7h45 to 12h30", "4:45:00"), ("9 am-5 pm", "8:00:00"), ("9am-5pm, 9am-4pm", "15:00:00"),
        ("22:00 to 6:00", "8:00:00"), ("9:00 to 11:00", "2:00:00"), ("9:00 to 9:00", "0:00:00"), ("13:30 to 5 PM", "3:30:00"),
    ] {
        assert_eq!(time(text), want, "{text}");
    }
    assert!(notes("9:00 to 9:00").contains("it is 24 hours"));
    fails("9:00 to 5:00", "\"9:00 to 17:00\"");
    fails("9:00 to 5 pm", "has no am or pm");
    fails("noon to 5:30", "has no am or pm");
    for text in ["13:00 PM to 2 PM", "0:30 am to 2 am", "7.5pm to 9pm", "745pm to 9pm"] {
        fails(text, "Write the hour as 1 to 12");
    }
    fails("25:00 to 26:00", "0:00 to 23:59");
    fails("24:00 to 6:00", "Write 0:00");
    fails("9:00 to 17.30", "\"17.30\" is not a clear clock time. Write \"9:00 to 17:30\" (8:30:00)");
    fails("9:00 to 2 h", "is a duration");
    fails("9 PM", "is a clock time, not a duration");
    fails("9 PM, 6 AM", "is a clock time");
}

// Two meanings 6: commas and dots
#[test]
fn commas() {
    assert_eq!(time("7:45,8:30;6:50"), "23:05:00");
    assert_eq!(time("7:45, 8:30,"), "16:15:00");
    for text in ["1,5 h", "1,30", "1 h 30,5 min", "1,500 min", "2:30 × 1,5"] {
        fails(text, "can be a decimal comma");
    }
    fails("1,500 min", "1500 for thousands");
    fails("10:00 + 2 hours, 15 minutes", "more than one way");
    fails("2 h, 15 min × 3", "more than one way");
    fails("-2 h, 15 min", "can subtract one value or both");
    assert_eq!(time("2 h, 15 min"), "2:15:00");
    fails("7:45,,8:30", "between two commas");
}

#[test]
fn other_forms() {
    for (text, want) in [
        ("2h 15m", "2:15:00"), ("2H15M", "2:15:00"), ("2 hrs 15 mins 10 secs", "2:15:10"), ("2h15", "2:15:00"), ("2 h 15", "2:15:00"), ("1 d 2 h", "26:00:00"), ("1 h 90 min", "2:30:00"), ("90 min.", "1:30:00"), ("1 day, 2:30:00", "26:30:00"),
        ("2:30x3", "7:30:00"), ("2hx3", "6:00:00"), ("3 x 2:30", "7:30:00"), ("2:30*1.5", "3:45:00"), ("7:30 / 3", "2:30:00"), ("1:30 + 2:00 × 3", "7:30:00"), ("1:00 × 0", "0:00:00"),
        ("27:15", "27:15:00"), ("7:45\r\n\n8:30\n", "16:15:00"), ("7:45\u{a0}+\u{a0}8:30", "16:15:00"), ("7:45\n+ 8:30\n- 0:15", "16:00:00"), ("100:00 h", "100:00:00"),
    ] {
        assert_eq!(time(text), want, "{text}");
    }
    assert!(notes("1:30 + 2:00 × 3").contains("before + and −"));
    assert!(auto("27:15").contains("27 h 15 min = 1 day 3 h 15 min"));
    assert!(notes("1945 h").contains("write 19:45"));
}

#[test]
fn typing_errors_are_named() {
    fails("7:45\n8:3O\n6:50", "line 2: ");
    fails("7:45, 8:3, 6:50", "\"8:3\" needs two digits");
    for (text, part) in [
        ("", "nothing to calculate"), (" \n ", "nothing to calculate"), ("1:75", "more than 59"), ("1:2:30:00", "too many parts"), (":30", "0:30"), ("1:30:", "colon without digits"),
        ("7:45 8:30", "stand next to each other"), ("Hours\n7:45", "line 1: there is no number in front of \"hours\""), ("about 5 h", "\"about\""), ("5 h (net)", "brackets"), ("7:45 work", "\"work\""),
        ("2h 15m 30", "has no unit"), ("7h5", "has no unit"), ("7h75", "more than 59"), ("15 min 2 h", "from large to small"), ("1.5 h 30 min", "only the last number"), ("500 ms", "\"ms\""), ("2 months", "\"months\""),
        ("1:30 +", "missing after"), ("+", "missing after"), ("1:30 + + 2:00", "before or after"), ("× 3", "nothing comes before"), ("1:30 + -0:30", "before or after"), ("2:30 × 1:30", "both times"), ("3 / 2:30", "cannot be divided by the time"),
        ("2 × 3", "no time to multiply"), ("1/2 h", "cannot be divided by the time"), ("2:30 ÷ 0", "division by zero"), ("(1:30 + 2:00) × 2", "brackets"), ("1:30 = + 2:00", "leave out"), ("1½ h", "cannot be used"), ("１:30", "cannot be used"), ("Zeit 1:30", "\"zeit\""), ("Total: 1:30", "\"Total:\" is a label"), ("2024-01-15 9:00", "next to each other"), ("0630 h + 1 h", "Write it as 06:30"),
        ("- 7:45\n- 8:30", "list mark"), ("* 7:45", "list marks"), ("1_000 min", "cannot be used"), ("0x10", "no time to multiply"), ("PT1H30M", "Write 1 h 30 min"), ("1e3 s", "\"e\""), ("9:00 to 12:00 to 17:00", "two clock times only"),
    ] {
        fails(text, part);
    }
}

#[test]
fn limits() {
    assert!(ask(&"1".repeat(MAX_CHARS + 1), Mode::Auto, Format::HoursMinutes).unwrap_err().contains("longer than"));
    assert_eq!(time(&vec!["1:00"; MAX_VALUES].join("\n")), "1000:00:00");
    fails(&vec!["1:00"; MAX_VALUES + 1].join("\n"), "more than 1000 values");
    fails(&format!("1:00{}", " × 1".repeat(MAX_FACTORS + 1)), "more than 50 signs");
    fails(&format!("1:00{}", " × 999999999".repeat(MAX_FACTORS)), "too large");
    fails("999999999999999 h", "too large");
    fails("999999999:00", "too large");
    fails("9999999999999999 s", "too many digits");
    fails(&"é".repeat(5000), "is too long");
    fails(&"1:".repeat(5000), "is too long");
    assert_eq!(time("277777777:46:40"), "277777777:46:40");
}

// Review 1: "-" between two certain clock times, the later one first. The lengths are those
// that omnicalculator.com (16:06 and 7:54) and calculator.net (4:35) print for these times.
#[test]
fn review_earlier_end() {
    for (text, day_later, difference) in [
        ("4:07 pm - 8:13 am", "16:06:00", "7:54:00"), ("4:07pm-8:13am", "16:06:00", "7:54:00"), ("4:07 pm – 8:13 am", "16:06:00", "7:54:00"), ("4:07 pm − 8:13 am", "16:06:00", "7:54:00"),
        ("1607 - 0813", "16:06:00", "7:54:00"), ("1607-0813", "16:06:00", "7:54:00"), ("16:07 - 0813", "16:06:00", "7:54:00"), ("16:07 - 8:13 am", "16:06:00", "7:54:00"),
        ("1:57 PM - 9:22 AM", "19:25:00", "4:35:00"), ("1357 - 0922", "19:25:00", "4:35:00"),
        ("2 h + 4:07 pm - 8:13 am", "16:06:00", "7:54:00"), ("9 am-5 pm\n4:07 pm-8:13 am", "16:06:00", "7:54:00"),
        // The report of the reviewer: 17:30 - 9:00 is 8 h 30 min
        ("5:30 PM - 9:00 AM", "15:30:00", "8:30:00"), ("5pm-9am", "16:00:00", "8:00:00"), ("1500 - 1000", "19:00:00", "5:00:00"), ("4:15pm - 2:30pm", "22:15:00", "1:45:00"),
    ] {
        fails(text, "can be a range or a subtraction");
        fails(text, &format!("({day_later})"));
        fails(text, &format!("({difference})"));
    }
    // The mode between was chosen, so it is a range, and a note gives the other one.
    for text in ["4:07 pm - 8:13 am", "1607 - 0813", "16:07 - 8:13", "16:07-8:13", "1607 - 8:13"] {
        let a = ask(text, Mode::Between, Format::HoursMinutes).unwrap();
        assert!(a.report().starts_with("Result: 16:06:00") && a.notes[0].contains("the next day") && a.notes[0].contains("(7:54:00)"), "{text}: {:?}", a.notes);
    }
    // Here only one of the two can be certain to be a clock time.
    assert_eq!(auto("4:07 pm − 8:13"), "07:54 (7:54 AM), the same day");
    assert!(notes("4:07 pm − 8:13").contains("write \"8:13 AM to 4:07 pm\" (7:54:00)"));
    assert!(notes("9:00 - 12:30 + 16:07 - 8:13").contains("8:13 was subtracted from 16:07"));
    assert_eq!(time("8:13 am-4:07 pm"), "7:54:00");
    assert_eq!(time("4:07 pm to 8:13 am"), "16:06:00");
}

// 243 cases, made and calculated by a separate script with datetime and timedelta.
// "=" is a duration, "@" a clock time with the days, "?" a refusal that names both lengths.
#[test]
fn review_python_datetime() {
    let mut n = 0;
    for line in include_str!("python_review_cases.txt").lines() {
        let f: Vec<&str> = line.split('|').collect();
        let a = ask(f[0], Mode::read(f[1]).unwrap(), Format::HoursMinutes);
        if let Some(lengths) = f[2].strip_prefix('?') {
            let e = a.map(|a| a.report()).unwrap_err();
            assert!(lengths.split(',').all(|l| e.contains(&format!("({l})"))), "{line}: {e}");
        } else {
            let got = match a.unwrap_or_else(|e| panic!("{line}: {e}")).outcome {
                Outcome::Duration { seconds, .. } => format!("={}", hms(&seconds)),
                Outcome::Clock { time, days, .. } => format!("@{}{days:+}", clock(time)),
            };
            assert_eq!(got, f[2], "{line}");
        }
        n += 1;
    }
    assert_eq!(n, 243);
}

// Review 2: common forms. A day has 86,400 s (NIST SP 811, table 6), so a week has 168 h.
#[test]
fn review_common_forms() {
    for (text, want) in [
        ("1 hour 30 minutes and 15 seconds", "1:30:15"), ("2 hours and 90 minutes", "3:30:00"), ("1 h and 30 min + 15 min", "1:45:00"), ("1 week", "168:00:00"), ("1 week 2 days", "216:00:00"), ("1w2d", "216:00:00"), ("2 wks", "336:00:00"),
        ("1:30 + 2:45 =", "4:15:00"), ("7:45\n8:30\n6:50=\n", "23:05:00"),
        ("Mon 9:00-17:30", "8:30:00"), ("Mon\t9:00 to 17:30\nTue.\t9:00 to 17:00", "16:30:00"), ("Monday: 7:45\nTHURS, 8:30\nsun 6:50", "23:05:00"), ("Fri noon to 5 pm", "5:00:00"),
    ] {
        assert_eq!(time(text), want, "{text}");
    }
    assert!(notes("1 week").contains("a week as 7 days, not as working time"));
    assert!(notes("Mon 9:00-17:30").contains("Day names at the start of a line were not used"));
    for (text, part) in [
        ("1:30 and 2:45", "\"and\" can only join"), ("1 h and 30", "\"and\" can only join"), ("1 h and 9 PM", "\"and\" can only join"), ("and 1 h", "\"and\" can only join"), ("1 h and 2 h", "from large to small"),
        ("9 to 5", "\"09:00 to 17:00\" (8:00:00) or \"9:00 AM to 5:00 AM\" (20:00:00)"), ("9 to 17", "\"09:00 to 17:00\" (8:00:00)"), ("9.00 to 17.30", "\"09:00 to 17:30\" (8:30:00)"),
        ("9-5pm", "\"9:00 AM to 5pm\" (8:00:00) or \"9:00 PM to 5pm\" (20:00:00)"), ("1:00 to 5:00 PM", "\"1:00 PM to 5:00 PM\" (4:00:00)"), ("9pm-11", "\"9pm to 11:00 PM\" (2:00:00)"), ("24 to 6", "not a clear clock time"),
        ("9:00\t17:30", "Write \"9:00 to 17:30\" for the time between them, or \"9:00 + 17:30\" to add them"), ("9 AM\t5 PM", "Write \"9 AM to 5 PM\""), ("1'30\"", "Write 1 min 30 s"), ("1:30 + 2:45 (lunch)", "\"(lunch)\" is a remark in brackets"),
        ("Mon-Fri 9:00-17:30", "× 5"), ("Mon, Tue 9:00-17:30", "day name"), ("Mon Tue 9:00", "day name"), ("Mon", "day name"), ("Mon -0:30", "day name"), ("Mon 9:00 to Tue 9:00", "day name \"tue\""), ("9:00-17:30 Mon", "day name"), ("Money 9:00", "\"money\" is not a unit"),
        ("1:30 =\n2:45 =", "line 1: leave out the \"=\""), ("1:30 + 2:45 = 4:15", "what follows it"), ("=1:30 + 2:45", "at the start"), ("=", "nothing to calculate"), ("1:30 + =", "missing after"),
    ] {
        fails(text, part);
    }
}

// Review 3: the error names the letter or the label.
#[test]
fn review_clear_errors() {
    for (text, part) in [
        ("1:30, 2:45, 3:1O", "\"3:1O\" has the letter O where the digit 0 should be. Write 3:10"), ("8:3O", "Write 8:30"), ("1O:30", "Write 10:30"), ("O:30", "Write 0:30"), ("1o min", "Write 10"), ("1Oh", "Write 10"), ("8:3Opm", "Write 8:30"),
        ("l:30", "the letter l where the digit 1 should be. Write 1:30"), ("7:4I", "Write 7:41"), ("7:4r5", "letters after the number"), ("7:4a", "letters after the number"),
        ("total: 1:30 + 2:45", "\"total:\" is a label. Leave it out"), ("7:45, work: 8:30", "\"work:\" is a label"), ("Week 1: 7:45", "\"Week 1:\" is a label"), ("1:30: 5", "colon without digits"),
        ("2h 15m work", "\"work\" is not a unit"),
    ] {
        fails(text, part);
    }
    assert_eq!(notes("1.005 min"), "The point in 1.005 min was read as a decimal point. If it separates thousands, write 1005 min.");
    assert_eq!(time("1.005 min"), "0:01:00.3");
    assert!(notes("1.500").contains("write 1500 h."));
    assert!(notes("1:00 × 1.500").contains("write 1500."));
    assert_eq!(time("noon to 12:30 PM"), "0:30:00");
}

// Review 4: the order of a sum does not matter, and commas do not if all readings are equal.
#[test]
fn review_same_restrictions() {
    for (text, want) in [
        ("2 h + 9 PM", "23:00 (11:00 PM), the same day"), ("6:00 + 1:30 PM", "19:30 (7:30 PM), the same day"), ("-2 h + 9 PM", "19:00 (7:00 PM), the same day"), ("3 h 45 min + 10:30 PM", "02:15 (2:15 AM), the next day"),
        ("1:15 × 3 + 10:30 PM", "02:15 (2:15 AM), the next day"), ("90 min + noon - 30 min", "13:00 (1:00 PM), the same day"),
    ] {
        assert_eq!(auto(text), want, "{text}");
        assert_eq!(first_line(ask(text, Mode::Clock, Format::HoursMinutes)), want, "{text}");
    }
    let a = ask("2 h + 9 PM", Mode::Auto, Format::HoursMinutes).unwrap();
    assert!(a.report().contains("How it was read:\n2 h: 2 h\n+ 9 PM: clock time 21:00 (9:00 PM)"), "{}", a.report());
    for (text, part) in [("2 h - 9 PM", "is a clock time"), ("2 h + 9 PM × 2", "is a clock time"), ("2 h + 9 PM + 6 AM", "is a clock time"), ("2 h\n9 PM", "on one line"), ("7:45 + 0830", "no unit"), ("2 h + 9 PM - 1:30", "can be a range")] {
        fails(text, part);
    }
    for (list, lines) in [("9am to 5pm, 6pm to 8pm - 15 min", "9:45:00"), ("9am to 5pm - 30 min, 6pm to 8pm", "9:30:00"), ("9am to 5pm - 30 min, -15 min", "7:15:00"), ("7:45, 8:30 - 0:30", "15:45:00")] {
        assert_eq!(time(list), lines, "{list}");
        assert_eq!(time(&list.replace(", ", "\n")), lines, "{list}");
    }
    for text in ["9am to 5pm - 30 min, 15 min", "9am to 5pm, 6pm to 8pm × 3", "7:45 - 0:30, 0:15", "10:00 - 2 hours, 15 minutes"] {
        fails(text, "more than one way");
    }
}

/// 9:00 to 17:30 is 8:30. As decimal hours 9.00 - 17.30 would be -8:18.
#[test]
fn points_in_clock_times() {
    for text in ["9.00-17.30", "9.00 - 17.30", "09.15-10.45"] {
        let e = calculate(text, Mode::Auto, Format::HoursMinutes).unwrap_err();
        assert!(e.contains("decimal hours") && e.contains(" to "), "{text}: {e}");
    }
    assert!(calculate("9.00-17.30", Mode::Auto, Format::HoursMinutes).unwrap_err().contains("\"09:00 to 17:30\" (8:30:00)"));
    assert!(calculate("8.25 - 4.50", Mode::Auto, Format::HoursMinutes).is_ok());
    assert!(calculate("4.50 - 8.75", Mode::Auto, Format::HoursMinutes).is_ok());
    assert!(calculate("9.00-17.30", Mode::Durations, Format::HoursMinutes).is_ok());
}
