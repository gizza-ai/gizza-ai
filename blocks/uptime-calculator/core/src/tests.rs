use super::*;

fn run(mode: &str, value: &str, period: &str) -> Result<Answer, String> {
    calculate(mode, value, period, "", "")
}
fn down(value: &str) -> Result<Answer, String> {
    run("availability-to-downtime", value, "")
}
fn up(value: &str) -> Result<Answer, String> {
    run("downtime-to-availability", value, "")
}
fn times(a: &Answer) -> Vec<&str> {
    a.rows.iter().map(|r| r.downtime.as_str()).collect()
}
fn note(a: &Answer, text: &str) -> bool {
    a.notes.iter().any(|n| n.contains(text))
}

// The values given in the order for this tool.
#[test]
fn ordered_values() {
    let a = down("99.9%").unwrap();
    assert_eq!(times(&a), ["1 min 26.4 s", "10 min 4.8 s", "43 min 12 s", "8 h 45 min 36 s"]);
    assert_eq!(a.summary, "99.9% availability allows 43 min 12 s of downtime in a month of 30 days");
    assert!(a.notes.is_empty());
    let a = calculate("", "99.9%", "year", "", "365.25").unwrap();
    assert_eq!(a.chosen.downtime, "8 h 45 min 57.6 s");
    assert_eq!(times(&down("99.99%").unwrap())[2..], ["4 min 19.2 s", "52 min 33.6 s"]);
    assert_eq!(times(&down("99.95%").unwrap())[2], "21 min 36 s");
    assert_eq!(times(&down("99.999%").unwrap())[3], "5 min 15.36 s");
    let a = up("4 hours").unwrap();
    assert_eq!((a.availability_percent.as_str(), a.unavailability_percent.as_str()), ("99.444444", "0.555556"));
    assert_eq!(a.summary, "4 h of downtime in a month of 30 days is 99.444444% availability");
    assert_eq!(run("series", "99.9%; 99.95%", "").unwrap().availability_percent, "99.85005");
    assert_eq!(run("parallel", "99%; 99%", "").unwrap().availability_percent, "99.99");
}

// Google, Site Reliability Engineering, appendix A, table 1-1 (365 days, 30 days, quarter of
// 90 days): year in hours, quarter in hours, month in minutes, week in minutes, day in seconds.
#[test]
fn google_sre_table() {
    for (value, year, quarter, month, week, day) in [
        ("90%", 876.0, 216.0, 4320.0, 1008.0, 8640.0),
        ("95%", 438.0, 108.0, 2160.0, 504.0, 4320.0),
        ("99%", 87.6, 21.6, 432.0, 100.8, 864.0),
        ("99.5%", 43.8, 10.8, 216.0, 50.4, 432.0),
        ("99.9%", 8.76, 2.16, 43.2, 10.08, 86.4),
        ("99.95%", 4.38, 1.08, 21.6, 5.04, 43.2),
        ("99.99%", 0.876, 0.216, 4.32, 1.008, 8.64),
    ] {
        let a = run("", value, "90 days").unwrap();
        let s: Vec<f64> = a.rows.iter().map(|r| r.downtime_seconds).collect();
        for (got, want) in s.iter().zip([quarter * 3600.0, day, week * 60.0, month * 60.0, year * 3600.0]) {
            assert!((got - want).abs() < 1e-6, "{value}: {got} {want}");
        }
    }
}

// AWS Well-Architected, Reliability Pillar, "Availability": hard dependencies (99.99% three
// times is 99.97%), redundant components (99.9% twice is 99.9999%) and the table per year.
#[test]
fn aws_reliability_pillar() {
    let a = run("series", "99.99%; 99.99%; 99.99%", "").unwrap();
    assert_eq!(a.availability_percent, "99.9700029999");
    let a = run("parallel", "99.9%; 99.9%", "").unwrap();
    assert_eq!((a.availability_percent.as_str(), a.calculation.as_str()), ("99.9999", "100% − 0.1% × 0.1% = 99.9999%"));
    for (value, text) in [("99%", "3 d 15 h"), ("99.9%", "8 h 45 min"), ("99.95%", "4 h 22 min"), ("99.99%", "52 min"), ("99.999%", "5 min")] {
        assert!(run("", value, "year").unwrap().chosen.downtime.starts_with(text));
    }
}

// zap-hosting.com uptime calculator, table with a month of 30.4375 and a year of 365.25 days
#[test]
fn average_month() {
    for (value, month, year) in [
        ("99%", "7 h 18 min 18 s", "3 d 15 h 39 min 36 s"),
        ("99.5%", "3 h 39 min 9 s", "1 d 19 h 49 min 48 s"),
        ("99.9%", "43 min 49.8 s", "8 h 45 min 57.6 s"),
        ("99.99%", "4 min 22.98 s", "52 min 35.76 s"),
    ] {
        let a = calculate("", value, "", "30.4375", "365.25").unwrap();
        assert_eq!(times(&a)[2..], [month, year]);
    }
}

// Wikipedia, High availability: n nines allow 8.64 × 10^(4 − n) seconds a day; 99.95% is
// "three and a half nines", and 3.3 nines on the logarithmic scale.
#[test]
fn nines() {
    for (text, percent, day) in [
        ("one nine", "90", 8640.0),
        ("two nines", "99", 864.0),
        ("three nines", "99.9", 86.4),
        ("4 nines", "99.99", 8.64),
        ("five 9s", "99.999", 0.864),
        ("5 9's", "99.999", 0.864),
        ("SIX NINES", "99.9999", 0.0864),
        ("nine nines", "99.9999999", 0.0000864),
        ("12 nines", "99.9999999999", 0.0000000864),
    ] {
        let a = down(text).unwrap();
        assert_eq!((a.availability_percent.as_str(), a.rows[0].downtime_seconds), (percent, day), "{text}");
        assert!(note(&a, &format!("is read as {percent}%.")));
    }
    for text in ["four and a half nines", "four-and-a-half nines", "4.5 nines"] {
        let a = down(text).unwrap();
        assert_eq!(a.availability_percent, "99.995");
        assert!(note(&a, "it is 4.3 nines"));
    }
    assert!(note(&down("three and a half nines").unwrap(), "99.95%, the usual meaning"));
    for text in ["0 nines", "13 nines", "0.5 nines", "3.3 nines", "-3 nines", "99.9 nines", "half nines", "nines", "about three nines", "three nines five", "nine fives", "nine"] {
        assert!(down(text).is_err(), "{text}");
    }
}

// 150 random cases from a separate Python script with 400 decimal digits
#[test]
fn python_reference() {
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split('|').collect();
        let a = calculate(f[0], f[1], f[2], f[3], f[4]).unwrap();
        // Equal, or the start of the exact digits
        let trimmed = f[5].trim_end_matches('0').trim_end_matches('.');
        let shown = a.availability_percent.as_str();
        assert!(trimmed == shown || (shown.parse::<f64>().unwrap() <= f[5].parse::<f64>().unwrap() && f[5].starts_with(shown) && note(&a, "rounded down")), "{line}: {shown}");
        let want: f64 = f[6].parse().unwrap();
        let got = a.chosen.downtime_seconds;
        assert!(got <= want + 1e-9 && want - got <= (want * 0.001).min(0.001) + 1e-12, "{line}: {got}");
    }
}

// Inputs with two meanings
#[test]
fn fraction_or_percentage() {
    for text in ["0.999", "0,999", ".999"] {
        let a = down(text).unwrap();
        assert_eq!(a.availability_percent, "99.9");
        assert!(note(&a, "fraction: 0.999 = 99.9%"), "{text}");
    }
    assert!(note(&down("99.9").unwrap(), "above 1 is read as a percentage: 99.9%"));
    let a = down("1").unwrap();
    assert!(a.availability_percent == "100" && note(&a, "fraction: 1 = 100%"));
    let a = down("1%").unwrap();
    assert!(a.availability_percent == "1" && note(&a, "If you mean the fraction 1, leave out"));
    let a = down("0.999%").unwrap();
    assert!(a.availability_percent == "0.999" && note(&a, "If you mean the fraction 0.999"));
    assert_eq!(down("1.5").unwrap().availability_percent, "1.5");
}

#[test]
fn commas() {
    for text in ["99,9 %", "99,9", "99.9\u{a0}%", "99.9％", "99.9 percent", "99.9 %\n"] {
        assert_eq!(down(text).unwrap().availability_percent, "99.9", "{text}");
    }
    // Not ninety-nine thousand
    assert_eq!(down("99,999%").unwrap().availability_percent, "99.999");
    let list = |t: &str| run("series", t, "").map(|a| a.components);
    for text in ["99.9,99.95", "99.9%,99.95%", "99.9, 99.95", "99,9; 99,95", "99,9, 99,95", "99.9\n99.95\n", "99.9%\r\n99.95%", "99.9\t99.95", "99.9;99.95;", "0.999, 99.95"] {
        assert_eq!(list(text).unwrap(), ["99.9", "99.95"], "{text}");
    }
    assert!(note(&run("series", "99,9; 99,95", "").unwrap(), "\"99,9\" is one availability"));
    for (text, error) in [
        ("99,95", "there is one (99.95%)"),
        ("99,95; 99.9", "can be one number or two"),
        ("99,99,99", "more than one way"),
        ("99.9 99.95", "more than one number"),
        ("99.9% 99.95%", "more than one number"),
        ("99.9%;;99.95%", "empty entry"),
        ("99.9% × 99.95%", "more than one number"),
    ] {
        let e = list(text).unwrap_err();
        assert!(e.contains(error), "{text}: {e}");
    }
}

#[test]
fn counts() {
    for text in ["2 x 99%", "2x99%", "99% x 2", "99%×2", "2*99%", "2 x two nines", "99% x2"] {
        assert_eq!(run("parallel", text, "").unwrap().components, ["99", "99"], "{text}");
    }
    assert_eq!(run("series", "six nines; 2 x 99,9%", "").unwrap().components, ["99.9999", "99.9", "99.9"]);
    for (text, error) in [("2 x 99", "needs a % sign"), ("99 x 2", "needs a % sign"), ("0 x 99%; 99%", "count of 0"), ("2 x 99% x 2", "more than one number"), ("21 x 99%", "more than 20"), ("99999999999999999999999 x 99%", "too large")] {
        let e = run("parallel", text, "").unwrap_err();
        assert!(e.contains(error), "{text}: {e}");
    }
    assert!(down("2 x 99%").unwrap_err().contains("series or parallel"));
}

#[test]
fn clock_times() {
    let a = up("1:30").unwrap();
    assert!(a.summary.starts_with("1 h 30 min of downtime") && note(&a, "For minutes and seconds, write 1m30s"));
    let a = up("0:43:12").unwrap();
    assert!(a.availability_percent == "99.9" && a.notes.is_empty());
    for text in ["1:5", "1:60", "1:30:99", ":30", "1:30 h", "1:2:3:4", "-1:30"] {
        assert!(up(text).is_err(), "{text}");
    }
}

#[test]
fn downtimes() {
    for (text, shown) in [
        ("43m12s", "43 min 12 s"),
        ("43 m 12 s", "43 min 12 s"),
        ("4h", "4 h"),
        ("90 min", "1 h 30 min"),
        ("1,5 h", "1 h 30 min"),
        ("0,125 h", "7 min 30 s"),
        ("1 hour and 30 minutes", "1 h 30 min"),
        ("2 hours, 5 minutes", "2 h 5 min"),
        ("1 week 2 days", "9 d"),
        ("500 ms", "0.5 s"),
        ("0", "0 s"),
        ("0 min", "0 s"),
        ("1H 30MIN", "1 h 30 min"),
    ] {
        assert_eq!(up(text).unwrap().chosen.downtime, shown, "{text}");
    }
    // One thousand five hundred or one and a half
    assert!(note(&up("1,500 s").unwrap(), "read as 1500"));
    assert!(note(&up("1.500 h").unwrap(), "read as 1.500"));
    for (text, error) in [
        ("90", "has no unit"),
        ("1h30", "has no unit"),
        ("1 500 s", "has no unit"),
        ("43M", "minutes or months"),
        ("2000,000 s", "could not be read as one number"),
        ("4 h 240 min", "the same time twice"),
        ("1.5 h 30 min", "the same time twice"),
        ("2h 3h", "add up separate outages"),
        ("30 min 2 h", "the largest first"),
        ("about 4 h", "without other words"),
        ("4 h (net)", "without other words"),
        ("4 hours of downtime", "without other words"),
        ("4 hrz", "not a unit"),
        ("1 month", "in days"),
        ("-4h", "below 0"),
        ("99.9%", "availability-to-downtime"),
        ("31 days", "longer than the period"),
        ("", "enter a downtime"),
        ("４h", "not a time"),
    ] {
        let e = up(text).unwrap_err();
        assert!(e.contains(error), "{text}: {e}");
    }
}

#[test]
fn availability_errors() {
    for (text, error) in [
        ("100.1%", "above 100"),
        ("-1%", "below 0"),
        ("−0.5", "below 0"),
        ("", "enter an availability"),
        (",", "empty entry"),
        ("4h", "downtime-to-availability"),
        ("43m12s", "downtime-to-availability"),
        ("1:30", "downtime-to-availability"),
        ("99.9% uptime", "without names"),
        ("Web: 99.9%", "without names"),
        ("~99.9%", "without names"),
        ("1/2", "not an availability"),
        ("9.99e1", "not an availability"),
        ("99.9; 99.95", "more than one availability"),
        ("99.9 (99.95)", "not an availability"),
        ("99.9999999999999%", "too many decimals"),
        ("é", "not an availability"),
    ] {
        let e = down(text).unwrap_err();
        assert!(e.starts_with("value: ") && e.contains(error), "{text}: {e}");
    }
    assert!(down(&"9".repeat(5001)).unwrap_err().contains("longer than 5000"));
    assert!(run("sla", "99.9%", "").unwrap_err().starts_with("mode: "));
}

#[test]
fn limits_of_the_range() {
    let a = down("100%").unwrap();
    assert_eq!((times(&a), a.unavailability_percent.as_str()), (vec!["0 s"; 4], "0"));
    assert_eq!(times(&down("0%").unwrap()), ["1 d", "7 d", "30 d", "365 d"]);
    assert_eq!(up("30 days").unwrap().availability_percent, "0");
    assert_eq!(up("0 s").unwrap().availability_percent, "100");
    assert_eq!(run("parallel", "0%; 100%", "").unwrap().availability_percent, "100");
}

// One second too much must not look like 99.9%
#[test]
fn never_rounded_up() {
    let a = up("43m12.001s").unwrap();
    assert_eq!((a.availability_percent.as_str(), a.unavailability_percent.as_str()), ("99.899999", "0.100001"));
    let a = run("parallel", "20 x 99.9999999999%", "").unwrap();
    assert!(a.availability_percent.starts_with("99.9999") && a.chosen.downtime == "under 0.000000001 s");
    assert!(a.chosen.downtime_seconds > 0.0 && a.chosen.downtime_seconds < 1e-200);
    assert_eq!(run("series", "100 x 0.000000000001%", "").unwrap().availability_percent, "0");
}

#[test]
fn periods() {
    for (text, name) in [("day", "day"), ("Month", "month"), ("1 year", "year"), ("90 days", "90 days"), ("90d", "90 days"), ("24 h", "24 hours"), ("12 hours", "12 h"), ("2 weeks", "14 days")] {
        assert_eq!(run("", "99.9%", text).unwrap().chosen.period, name, "{text}");
    }
    assert_eq!(run("", "99.9%", "30 days").unwrap().rows.len(), 4);
    assert_eq!(run("", "99.9%", "90 days").unwrap().rows[0].downtime, "2 h 9 min 36 s");
    for (text, error) in [("3m", "minutes or months"), ("3M", "minutes or months"), ("3 months", "in days"), ("quarter", "in days"), ("30", "no unit"), ("0 days", "out of range"), ("11 years", "in days"), ("3661 days", "out of range"), ("1:30", "could not be read"), ("february", "not a time")] {
        let e = run("", "99.9%", text).unwrap_err();
        assert!(e.starts_with("period: ") && e.contains(error), "{text}: {e}");
    }
    for bad in ["27", "32", "abc", "30 days", "30.1234567", "-30", "1e1"] {
        assert!(calculate("", "99.9%", "", bad, "").unwrap_err().starts_with("month_days: "), "{bad}");
    }
    for bad in ["364", "367", "36525"] {
        assert!(calculate("", "99.9%", "", "", bad).unwrap_err().starts_with("year_days: "), "{bad}");
    }
    assert_eq!(calculate("", "99.9%", "", "31", "").unwrap().chosen.downtime, "44 min 38.4 s");
    assert_eq!(calculate("", "99.9%", "", "28,0", "366").unwrap().chosen.length, "28 days");
}

#[test]
fn report() {
    assert_eq!(
        run("parallel", "99.9%; 99%", "").unwrap().report(),
        "2 components in parallel have 99.999% availability: 25.92 s of downtime in a month of 30 days\n\n\
        Downtime at this availability:\nPer day (24 hours): 0.864 s\nPer week (7 days): 6.048 s\nPer month (30 days): 25.92 s\nPer year (365 days): 5 min 15.36 s\n\n\
        Availability: 99.999%\nUnavailability: 0.001%\nComponents: 99.9%, 99%\nCalculation: 100% − 0.1% × 1% = 99.999%\n\n\
        Notes:\n- In parallel, one working component is enough. This assumes that they fail independently and that switching over takes no time; a shared cause of failure makes the real figure lower."
    );
    assert!(up("4h").unwrap().report().contains("Calculation: 100% − 14,400 s ÷ 2,592,000 s = 99.444444% (rounded down)\n"));
    assert!(down("99.9%").unwrap().report().ends_with("Calculation: (100% − 99.9%) × 2,592,000 s = 2,592 s"));
}

// 0.1% of 3600 s
#[test]
fn hour_as_a_word() {
    for text in ["hour", "Hour", "hourly", "1 hour"] {
        assert!(run("", "99.9%", text).unwrap().report().contains("3.6"), "{text}: {}", run("", "99.9%", text).unwrap().report());
    }
}
