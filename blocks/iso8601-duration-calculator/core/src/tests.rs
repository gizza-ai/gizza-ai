use super::*;

fn one(text: &str) -> Reading {
    let mut o = calculate(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    o.results.remove(0).result.unwrap()
}

fn iso(text: &str) -> String {
    one(text).length.iso
}

fn seconds(text: &str) -> f64 {
    one(text).length.total_seconds.unwrap_or_else(|| panic!("{text} has no seconds"))
}

fn error(text: &str) -> String {
    calculate(text).err().unwrap_or_else(|| panic!("{text:?} was accepted"))
}

fn notes(text: &str) -> String {
    let o = calculate(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    o.results[0].notes.iter().chain(&o.notes).cloned().collect::<Vec<_>>().join("\n")
}

/// Values given with the order for this tool, from ISO 8601-1:2019.
#[test]
fn sure_values() {
    for (text, secs, normal) in [
        ("PT1H30M", 5400.0, "PT1H30M"),
        ("P1DT12H", 129_600.0, "P1DT12H"),
        ("PT36H", 129_600.0, "P1DT12H"),
        ("P2W", 1_209_600.0, "P2W"),
        ("PT0.5H", 1800.0, "PT30M"),
        ("PT0,5H", 1800.0, "PT30M"),
        ("90061", 90_061.0, "P1DT1H1M1S"),
        ("90,061 s", 90_061.0, "P1DT1H1M1S"),
        ("PT0S", 0.0, "PT0S"),
        ("P0D", 0.0, "PT0S"),
    ] {
        assert_eq!((seconds(text), iso(text).as_str()), (secs, normal), "{text}");
    }
}

/// The examples of java.time.Duration.parse (Java 8 documentation) with their results in seconds:
/// 20.345 s, 15 minutes, 10 hours, 2 days, 2 days 3 hours 4 minutes.
/// From the Temporal.Duration documentation (TC39): PT0.0021S is 2.1 ms, 130 minutes is PT2H10M.
#[test]
fn documented_examples() {
    for (text, secs) in [("PT20.345S", 20.345), ("PT15M", 900.0), ("PT10H", 36_000.0), ("P2D", 172_800.0), ("P2DT3H4M", 183_840.0), ("PT0.0021S", 0.0021), ("-PT6H3M", -21_780.0)] {
        assert_eq!(seconds(text), secs, "{text}");
    }
    assert_eq!(iso("PT130M"), "PT2H10M");
    // Wikipedia, ISO 8601, "Durations": the two forms of one duration.
    assert_eq!(iso("P0003-06-04T12:30:05"), "P3Y6M4DT12H30M5S");
    assert_eq!(one("P3Y6M4DT12H30M5S").words, "3 years, 6 months, 4 days, 12 hours, 30 minutes, 5 seconds");
    assert_eq!(iso("P0001-02-03T04:05:06"), "P1Y2M3DT4H5M6S");
}

/// 300 random durations, normalised and totalled by Temporal.Duration.round in V8 (Node 20).
/// Temporal turns weeks into days; here whole weeks alone stay weeks.
#[test]
fn temporal_cases() {
    let cases = include_str!("temporal_cases.txt");
    assert_eq!(cases.lines().count(), 300);
    for line in cases.lines() {
        let [text, normal, total]: [&str; 3] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let got = one(text);
        assert_eq!(amount::show(got.length.span.seconds), total, "{text}");
        if got.length.iso.ends_with('W') {
            assert!(text.ends_with('W'), "{text}");
        } else {
            assert_eq!(got.length.iso, normal, "{text}");
        }
    }
}

/// The fewest and most days of n months, by adding them to six days of each month of 400 years
/// with Python's datetime and calendar. Wikipedia: P1M is 28 to 31 days, P2M can be 59 or 62.
#[test]
fn month_ranges() {
    for line in include_str!("range_cases.txt").lines() {
        let n: Vec<i128> = line.split('\t').map(|v| v.parse().unwrap()).collect();
        assert_eq!(duration::days_in(n[0] as u128), (n[1], n[2]), "{} months", n[0]);
    }
    let l = one("P1M").length;
    assert_eq!((l.total_seconds, l.clock, l.shortest.as_deref(), l.longest.as_deref()), (None, None, Some("P28D"), Some("P31D")));
    let l = one("P1M2DT27H").length;
    assert_eq!((l.iso.as_str(), l.shortest.as_deref(), l.longest.as_deref()), ("P1M3DT3H", Some("P31DT3H"), Some("P34DT3H")));
    assert!(calculate("P1M2DT27H").unwrap().text.contains("Length: 31 to 34 days, plus 3 hours"));
    assert!(calculate("-P1Y").unwrap().text.contains("Length: minus 365 to 366 days"));
    assert!(calculate("P400Y").unwrap().text.contains("Length: 146,097 days\n"));
    assert_eq!((iso("P14M"), iso("P0.5Y"), iso("P1.5Y")), ("P1Y2M".into(), "P6M".into(), "P1Y6M".into()));
    let half = one("P0.5M").length;
    assert_eq!((half.iso.as_str(), half.shortest), ("P0.5M", None));
}

#[test]
fn text_of_a_result() {
    assert_eq!(
        calculate("PT36H").unwrap().text,
        "PT36H\nNormalised: P1DT12H\nIn words: 36 hours = 1 day, 12 hours\nTotal seconds: 129,600\nd:hh:mm:ss: 1:12:00:00\n\n\
         Note: A day is counted as 24 hours here. On the day when clocks change it has 23 or 25 hours, and then P1D added to a local time is not the same as PT24H."
    );
    assert_eq!(calculate("1h 30m").unwrap().text, "1h 30m\nISO 8601: PT1H30M\nIn words: 1 hour, 30 minutes\nTotal seconds: 5,400\nd:hh:mm:ss: 0:01:30:00");
}

#[test]
fn plain_text() {
    for (text, want) in [
        ("90 min", "PT1H30M"),
        ("1:30:00", "PT1H30M"),
        ("1h30m", "PT1H30M"),
        ("1H 30M", "PT1H30M"),
        ("1 hour, 30 minutes", "PT1H30M"),
        ("1 hour and 30 minutes", "PT1H30M"),
        ("1.5 hours", "PT1H30M"),
        ("1,5 h", "PT1H30M"),
        ("2 weeks", "P2W"),
        ("1 week 2 days", "P9D"),
        ("1 year 6 months", "P1Y6M"),
        ("3 mo", "P3M"),
        ("250 ms", "PT0.25S"),
        ("1 s 500 ms", "PT1.5S"),
        ("36:00:00", "P1DT12H"),
        ("1:12:00:00", "P1DT12H"),
        ("0:00:01.5", "PT1.5S"),
        // Python: str(timedelta(days=1, seconds=7384))
        ("1 day, 2:03:04", "P1DT2H3M4S"),
        ("-90 min", "-PT1H30M"),
        ("\u{2212}90 min", "-PT1H30M"),
        ("0 min", "PT0S"),
        ("-0 min", "PT0S"),
        ("3m 5s", "PT3M5S"),
    ] {
        assert_eq!(iso(text), want, "{text}");
    }
}

/// Inputs that a person can mean in two ways: refused.
#[test]
fn two_meanings_refused() {
    for (text, says) in [
        ("1:30", "1:30:00 for 1 h 30 min, or 1m 30s"),
        ("5M", "minutes or months"),
        ("1y 3m", "minutes or months"),
        ("3m 2d", "minutes or months"),
        ("P5M3S", "PT5M3S if the M is minutes, or P5MT3S if it is months"),
        ("2000,000 s", "decimal mark or a thousands separator"),
        ("1 500", "no unit"),
        ("1 500 s", "no unit"),
        ("5, 10", "no unit"),
        ("- 90 min", "list mark"),
        ("-1 day, 23:00:00", "as Python writes it"),
        ("PT1 5M", "no spaces"),
        ("90 min 30 min", "the same unit twice"),
    ] {
        assert!(error(text).contains(says), "{text}: {}", error(text));
    }
}

/// Inputs that a person can mean in two ways: read, with a note that names the other one.
#[test]
fn two_meanings_noted() {
    for (text, want, says) in [
        ("P5M", "P5M", "M before the T is months: P5M is 5 months. 5 minutes are PT5M."),
        ("P1M", "P1M", "1 minute is PT1M."),
        ("5m", "PT5M", "For months write 5 mo or P5M."),
        ("90", "PT1M30S", "was read as seconds. If it is minutes, write PT90M."),
        ("PT1,500S", "PT1.5S", "For 1500, write it without a comma."),
        ("1,500 s", "PT25M", "If you mean 1.5,"),
        ("1.500 s", "PT1.5S", "If you mean 1500,"),
        ("1.30 h", "PT1H18M", "so .30 is 18 minutes. For 1 h and 30 min write 1h 30m."),
        ("1:02:03:04", "P1DT2H3M4S", "days:hours:minutes:seconds"),
        ("-1h 30m", "-PT1H30M", "for the whole duration"),
        ("about 5 min", "PT5M", "was left out"),
        ("-90", "-PT1M30S", "write -PT90M."),
    ] {
        assert_eq!(iso(text), want, "{text}");
        assert!(notes(text).contains(says), "{text}: {}", notes(text));
    }
    assert_eq!(notes("PT1H30M"), "");
    assert_eq!(notes("PT0,500S"), "");
    assert_eq!(notes("PT20.345S"), "");
}

#[test]
fn extensions_and_wrapping() {
    assert_eq!(iso("P1W2D"), "P9D");
    assert!(notes("P1W2D").contains("Weeks together with other parts"));
    assert!(notes("-PT1H").contains("A minus in front is an extension"));
    assert!(notes("+PT1H").contains("A plus in front"));
    assert!(notes("pt1h30m").contains("capitals"));
    for text in ["pt1h30m", "\"PT1H30M\"", "\"PT1H30M\",", "PT1H30M.", "Duration: PT1H30M", "duration:\"PT1H30M\"", " \u{feff}PT1H30M ", "\u{201c}PT1H30M\u{201d}"] {
        assert_eq!(iso(text), "PT1H30M", "{text}");
    }
    assert!(iso("P0001-12-30T24:60:60").starts_with("P2Y31DT1H1M"));
}

/// Every suggestion that is a rewritten input must be right.
#[test]
fn errors_help() {
    for (text, says) in [
        ("P", "PT0S or P0D"),
        ("PT", "PT0S"),
        ("P1DT", "ends in T"),
        ("P1H", "Write PT1H."),
        ("P1H30M", "Write PT1H30M."),
        ("P1D2H30M", "Write P1DT2H30M."),
        ("P1D30M5S", "Write P1DT30M5S."),
        ("P5M3H", "Write P5MT3H."),
        ("P1D5M", "as in P1DT5M"),
        ("P1D2M3H", "Write for example"),
        ("P30S", "Write PT30S."),
        ("p1h", "Write PT1H."),
        ("PT1D", "Write P1D."),
        ("PT1D2H", "Write P1DT2H."),
        ("PT5M1D", "Write for example P1DT2H30M."),
        ("PT1.5H30M", "before its last part"),
        ("PT30M1H", "wrong order"),
        ("PT1H1H", "twice"),
        ("PT1H30", "has no letter behind it"),
        ("PTH", "no number in front"),
        ("PT.5H", "on both sides"),
        ("PT5.H", "on both sides"),
        ("PT1.500,5S", "without separators"),
        ("P-6H3M", "in front"),
        ("PT1H 30M", "Write PT1H30M."),
        ("PT1H PT30M", "one per line"),
        ("PT1H,PT30M", "one per line"),
        ("P1DT2HT3M", "more than one T"),
        ("P0001-13-01T00:00:00", "cannot be more than 12"),
        ("P0001-01-01T25:00:00", "cannot be more than 24"),
        ("P0001-02-03", "P0001-02-03T04:05:06"),
        ("PT1:30:00", "P1Y2M3DT4H5M6S"),
        ("P1DT2X", "\"X\""),
        ("2024-01-01/P1D", "date-add-subtract"),
        ("R5/PT1H", "interval"),
        ("2024-01-01T10:00:00", "date"),
        ("1h30", "no unit"),
        ("5 fortnights", "\"fortnights\""),
        ("1:30:75", "up to 59"),
        ("1:5:3", "two digits"),
        ("1 day 25:00:00", "more than 23 hours"),
        ("30 min 1h", "larger unit behind"),
        ("1.5 months 3 days", "no fixed length"),
        ("1 hour (60 min)", "could not be read"),
        ("1-2 hours", "could not be read"),
        ("1/2 hour", "such as 1.5 h"),
        ("1 1/2 h", "such as 1.5 h"),
        ("2024-01-01/2024-02-01", "date-diff"),
        ("1 hour and", "could not be read"),
        ("PT12345678901S", "10 digits"),
        ("PT1.1234567890123456789S", "17 after"),
        ("hello", "could not be read"),
        ("½ h", "could not be read"),
        ("Pé", "\"é\""),
        ("五分", "could not be read"),
        ("", "Enter a duration"),
        ("duration", "could not be read"),
    ] {
        assert!(error(text).contains(says), "{text}: {}", error(text));
    }
}

#[test]
fn several_lines() {
    // pandas: Timedelta("PT36H") + Timedelta("PT1H30M") + Timedelta("PT90S") = 1 day 13:31:30
    let o = calculate("Duration\nPT36H\n\n1h 30m\r\n90\n").unwrap();
    assert_eq!(o.sum.as_ref().unwrap().iso, "P1DT13H31M30S");
    assert_eq!((o.results.len(), o.errors, o.results[1].line), (3, 0, 4));
    assert!(o.notes[0].contains("heading"));
    let o = calculate("PT1H\nP1H\n-PT15M").unwrap();
    assert!(o.sum.is_none() && o.errors == 1 && o.results[1].error.as_ref().unwrap().contains("PT1H"));
    assert!(o.text.contains("so there is no sum"));
    assert_eq!(calculate("PT1H\n-PT15M").unwrap().sum.unwrap().iso, "PT45M");
    assert_eq!(calculate("P2W\n1 week").unwrap().sum.unwrap().iso, "P3W");
    assert_eq!(calculate("P2W\nP1D").unwrap().sum.unwrap().iso, "P15D");
    assert_eq!(calculate("P1M\nP11M\nPT24H").unwrap().sum.unwrap().iso, "P1Y1D");
    assert_eq!(calculate("PT1H\n-PT1H").unwrap().sum.unwrap().iso, "PT0S");
    for text in ["P1M\n-P1D", "P0.5M\nP1D"] {
        let o = calculate(text).unwrap();
        assert!(o.sum.is_none() && o.text.contains("There is no sum"), "{text}");
    }
    assert!(error("P1H\nP\nx").starts_with("No line could be read.\nLine 1: "));
}

#[test]
fn limits() {
    assert!(error(&"PT1H\n".repeat(MAX_LINES + 1)).contains("501 durations"));
    assert!(error(&"1".repeat(MAX_TEXT + 1)).contains("longer than 50000"));
    assert!(error(&"1".repeat(MAX_LINE + 1)).contains("longer than 200"));
    // The largest sum does not overflow.
    let n = "9".repeat(MAX_WHOLE);
    let line = format!("P{n}W{n}DT{n}H{n}M{n}.{}S\n", "9".repeat(MAX_DECIMALS));
    let o = calculate(&line.repeat(MAX_LINES)).unwrap();
    assert!(o.sum.unwrap().total_seconds.unwrap() > 3e18);
    calculate(&format!("P{n}Y{n}M{n}D\n").repeat(MAX_LINES)).unwrap();
    assert_eq!(iso("PT0.30000000000000004S"), "PT0.30000000000000004S");
}

/// 58770 h = 2448 d 18 h
#[test]
fn clock_without_separators() {
    let r = calculate("PT58770H").unwrap();
    assert!(format!("{r:?}").contains("2448:18:00:00"), "{r:?}");
}
