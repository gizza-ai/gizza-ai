use crate::*;

fn ex(e: &str) -> Explanation {
    explain(e, "").unwrap_or_else(|err| panic!("{e}: {err}"))
}
fn desc(e: &str) -> String {
    ex(e).description
}
fn err(e: &str) -> String {
    explain(e, "").expect_err(e)
}
fn warned(e: &str, text: &str) {
    let w = ex(e).warnings;
    assert!(w.iter().any(|w| w.contains(text)), "{e}: {text:?} not in {w:?}");
}

/// Source: get_list() of cronie's src/entry.c (github.com/cronie-crond/cronie), compiled
/// and run on these lines on 2026-12-31. The last column is its DOM_STAR/DOW_STAR rule
/// from src/cron.c. "" stands for every value. The same program and this parser also
/// agreed on 200,000 random expressions, 63,770 of them refused by both.
#[test]
fn values_match_cronie() {
    let rows = [
        ("*/7 * */7 * *", ["0,7,14,21,28,35,42,49,56", "", "1,8,15,22,29", "", ""], "both"),
        ("0 0 */2 * MON", ["0", "0", "1,3,5,7,9,11,13,15,17,19,21,23,25,27,29,31", "", "1"], "both"),
        ("0 0 13 * FRI", ["0", "0", "13", "", "5"], "either"),
        ("0 0 * * SAT-SUN", ["0", "0", "", "", "0,6"], "both"),
        ("0 0 * * 5-7", ["0", "0", "", "", "0,5,6"], "both"),
        ("0 0 * * */2", ["0", "0", "", "", "0,2,4,6"], "both"),
        ("1-10/3,40 0-23/5 1 jan-mar/2 1", ["1,4,7,10,40", "0,5,10,15,20", "1", "1,3", "1"], "either"),
        ("*/90 * * * *", ["0", "", "", "", ""], "both"),
        ("0-59/7 */5 * */5 */3", ["0,7,14,21,28,35,42,49,56", "0,5,10,15,20", "", "1,6,11", "0,3,6"], "both"),
        ("23 0-20/2 * * *", ["23", "0,2,4,6,8,10,12,14,16,18,20", "", "", ""], "both"),
        ("0 0 1-7 * 1", ["0", "0", "1,2,3,4,5,6,7", "", "1"], "either"),
    ];
    for (e, values, rule) in rows {
        let x = ex(e);
        for (f, want) in x.fields.iter().zip(values) {
            let got = f.values.iter().map(u8::to_string).collect::<Vec<_>>().join(",");
            assert!(if want.is_empty() { f.every_value } else { got == want }, "{e} {}: {got}", f.name);
        }
        let star = x.fields[2].written.starts_with('*') || x.fields[4].written.starts_with('*');
        assert_eq!(star, rule == "both", "{e}");
    }
    // cronie refuses these too.
    for e in ["0 0 * * FRI-MON", "0 0 * 0 *", "*/0 * * * *", "60 * * * *", "0 24 * * *", "0 0 32 * *", "0 0 * * 8", "1-234/5678 * * * *"] {
        err(e);
    }
}

/// Source: cronstrue 3 with use24HourTimeFormat, run on 2026-12-31. Its wording is
/// quoted where it is exact.
#[test]
fn wording_matches_cronstrue() {
    assert_eq!(desc("* * * * *"), "Every minute");
    assert_eq!(desc("*/15 * * * *"), "Every 15 minutes");
    assert_eq!(desc("*/30 * * * * *"), "Every 30 seconds");
    assert_eq!(desc("0 9 * * MON-FRI"), "At 09:00, Monday through Friday");
    assert_eq!(desc("0 22 * * 1-5"), "At 22:00, Monday through Friday");
    assert_eq!(desc("0 0 1 * *"), "At 00:00, on day 1 of the month");
    assert_eq!(desc("15 14 1 * *"), "At 14:15, on day 1 of the month");
}

/// Source: the example crontab and the text of crontab(5): "run at 5 after 4 every
/// sunday", "at 4:30 am on the 1st and 15th of each month, plus every Friday",
/// "*/23 in hours field means to execute the job on the hour 0 and the hour 23".
#[test]
fn crontab_man_page_examples() {
    assert_eq!(desc("5 4 * * sun"), "At 04:05, every Sunday");
    assert_eq!(desc("30 4 1,15 * 5"), "At 04:30, on days 1 and 15 of the month, plus every Friday");
    assert_eq!(ex("0 */23 * * *").fields[1].values, [0, 23]);
    assert_eq!(ex("*/35 * * * *").fields[0].values, [0, 35]);
    assert_eq!(desc("5 0 * * *"), "At 00:05, every day");
    let x = ex("23 0-23/2 * * *");
    assert_eq!(x.description, "Every 2 hours from 00:23 through 22:23, every day");
}

/// Source: crontab.guru/cron-bug.html: "0 12 */2 * 0,6" runs only if the day is odd and
/// also a weekend; the fix for either one is "0 12 1-31/2 * 0,6".
#[test]
fn cron_bug_page() {
    let x = ex("0 12 */2 * 0,6");
    assert_eq!(x.day_rule, DayRule::Both);
    assert!(x.description.ends_with("but only if that day is a Saturday or Sunday"), "{}", x.description);
    warned("0 12 */2 * 0,6", "write 1-31/2 in the day of month field");
    assert_eq!(ex("0 12 1-31/2 * 0,6").day_rule, DayRule::Either);
}

/// Source: the shortcut table of crontab(5).
#[test]
fn shortcuts() {
    for (s, fields, d) in [
        ("@yearly", "0 0 1 1 *", "At 00:00, on day 1 of the month, in January"),
        ("@annually", "0 0 1 1 *", "At 00:00, on day 1 of the month, in January"),
        ("@monthly", "0 0 1 * *", "At 00:00, on day 1 of the month"),
        ("@weekly", "0 0 * * 0", "At 00:00, every Sunday"),
        ("@daily", "0 0 * * *", "At 00:00, every day"),
        ("@midnight", "0 0 * * *", "At 00:00, every day"),
        ("@hourly", "0 * * * *", "Every hour, on the hour"),
    ] {
        let x = ex(s);
        assert_eq!((x.expression.as_str(), x.description.as_str()), (fields, d));
        assert!(x.warnings.is_empty());
    }
    assert!(err("@reboot").contains("once when cron starts"));
    assert!(err("@every 5m").contains("interval"));
    assert!(err("@fortnightly").contains("Unknown shortcut"));
}

#[test]
fn hours_and_minutes() {
    for (e, d) in [
        ("5 * * * *", "At 5 minutes past every hour"),
        ("1 * * * *", "At 1 minute past every hour"),
        ("10-20 * * * *", "Every minute from minute 10 through 20 of every hour"),
        ("*/7 * * * *", "Every 7 minutes from minute 0 through 56 of every hour"),
        ("0 9-17 * * *", "Every hour from 09:00 through 17:00, every day"),
        ("* 9-17 * * *", "Every minute from 09:00 through 17:59, every day"),
        ("*/15 8-10,14-16 * * *", "Every 15 minutes from 08:00 through 10:45 and 14:00 through 16:45, every day"),
        ("0,30 9,17 * * *", "At 09:00, 09:30, 17:00 and 17:30, every day"),
        ("5,7,20 9-17 * * *", "At minutes 5, 7 and 20 of every hour, from 09:05 through 17:20, every day"),
        ("5,7,20 1,4,5 * * *", "At minutes 5, 7 and 20 past 01:00, 04:00 and 05:00, every day"),
        ("*/10 */2 * * *", "Every 10 minutes of every 2nd hour, from 00:00 through 22:50, every day"),
        ("15 30 9 * * *", "At 09:30:15, every day"),
        ("*/10 0 9 * * *", "Every 10 seconds during these minutes: at 09:00, every day"),
        ("*/10 * 9-17 * * *", "Every 10 seconds from 09:00:00 through 17:59:50, every day"),
        ("5,9 * * * * *", "At seconds 5 and 9 of every minute"),
        ("30 */15 * * * *", "At second 30 of these minutes: every 15 minutes"),
        ("0 0 1 6-8 *", "At 00:00, on day 1 of the month, from June through August"),
        ("* * * 6 *", "Every minute, every day, in June"),
    ] {
        assert_eq!(desc(e), d, "{e}");
    }
    // The spelling does not matter, only the values.
    assert_eq!(desc("0,15,30,45 * * * *"), desc("*/15 * * * *"));
    let h12 = |e| explain(e, "12h").unwrap().description;
    assert_eq!(h12("0 0,12 * * *"), "At 12:00 AM and 12:00 PM, every day");
    assert_eq!(h12("* 9-17 * * *"), "Every minute from 9:00 AM through 5:59 PM, every day");
    assert!(explain("* * * * *", "am").unwrap_err().contains("24h or 12h"));
}

/// Inputs a person could mean in two ways: the result says which reading was used, or
/// the error says how to fix it.
#[test]
fn ambiguous_input() {
    // Friday the 13th, or every 13th and every Friday?
    warned("0 0 13 * FRI", "either one, not only on days that match both");
    // Every 7 days?
    warned("0 0 */7 * *", "is not every 7 days");
    // Every 90 minutes?
    warned("*/90 * * * *", "does not mean every 90 minutes");
    warned("*/7 * * * *", "from minute 56 to the next minute 0 is 4 minutes, not 7");
    // Minute 5 only, or from minute 5 on?
    warned("5/15 * * * *", "read as 5-59/15");
    assert_eq!(ex("5/15 * * * *").fields[0].values, [5, 20, 35, 50]);
    // Once at 05:00, or all of that hour?
    warned("* 5 * * *", "60 times");
    // Seconds first, a year last, or a command?
    warned("0 0 12 * * 1", "read as second, minute, hour");
    warned("0 0 12 * * 1", "1 = Monday");
    assert!(err("0 12 1 1 * 2025").contains("looks like a year"));
    assert!(err("0 5 * * 1 2 file").contains("start of a command"));
    warned("0 5 * * 1 /usr/bin/backup.sh", "ignored as the command");
    warned("0 5 * * 1 # weekly", "ignored as the command");
    // A list with spaces moves every later field.
    for e in ["0, 15 * * * *", "0 9 * * 1 - 5", "0 9 * * MON, WED", "0 9 * * 1 -5"] {
        assert!(err(e).contains("without spaces"), "{e}");
    }
    assert!(err("0 9 * * MON FRI").contains("With 6 fields"));
    // A range over the end of the week or day.
    warned("0 0 * * FRI-SUN", "read as 5-7");
    assert_eq!(ex("0 0 * * FRI-SUN").fields[4].names, ["Sunday", "Friday", "Saturday"]);
    assert!(err("0 22-6 * * *").contains("write 22-23,0-6."));
    assert!(err("0 22-6/2 * * *").contains("write 22,0,2,4,6."));
    assert!(err("0 0 * * FRI-MON").contains("write 5-6,0-1."));
    assert!(err("0 0 * * 7-2").contains("write 0-2."));
    // A day field that covers every day but is not *.
    warned("0 0 1 * 0-6", "has no effect");
    assert_eq!(desc("0 0 1 * 0-6"), "At 00:00, every day");
}

#[test]
fn month_ends() {
    let never = ex("0 0 30 2 *");
    assert!(never.never_runs && never.description.ends_with("so it never runs)"));
    warned("0 0 30 2 *", "no day 30 in February, so this schedule never runs");
    assert!(ex("0 0 31 4,6,9,11 *").never_runs);
    assert!(!ex("0 0 30 2 MON").never_runs);
    warned("0 0 30 2 MON", "only the day of week counts");
    assert!(ex("0 0 30 2 */2").never_runs);
    assert!(!ex("0 0 29 2 *").never_runs);
    warned("0 0 29 2 *", "leap years");
    warned("0 0 31 * *", "no day 31 in February, April, June, September or November");
    assert!(ex("0 0 28 * *").warnings.is_empty());
    assert!(ex("0 0 31 1,3 *").warnings.is_empty());
}

#[test]
fn zero_and_seven_are_sunday() {
    for e in ["0 0 * * 0", "0 0 * * 7", "0 0 * * SUN", "0 0 * * 0,7", "0 0 * * */7"] {
        assert_eq!(desc(e), "At 00:00, every Sunday", "{e}");
    }
    assert!(ex("0 0 * * 7").notes[0].contains("same as 0"));
    assert!(!ex("0 0 * * 0").notes[0].contains("same as 0"));
    assert_eq!(desc("0 0 * * 1-7"), "At 00:00, every day");
}

#[test]
fn other_dialects_are_named() {
    for (e, name) in [
        ("0 0 12 * * ?", "Quartz"),
        ("0 10 * * ? *", "AWS EventBridge"),
        ("0 0 12 * * ? 2025", "Quartz"),
        ("cron(0 10 * * ? *)", "AWS EventBridge"),
        ("0 0 L * *", "last day"),
        ("0 0 LW * *", "Quartz"),
        ("0 0 15W * *", "nearest"),
        ("0 0 * * 5#2", "second Friday"),
        ("0 0 * * FRIL", "Quartz"),
        ("0 0 * * 5L", "Quartz"),
        ("H H * * *", "Jenkins"),
        ("H/15 * * * *", "Jenkins"),
        ("0~10 * * * *", "random"),
        ("CRON_TZ=UTC 0 5 * * *", "Remove"),
    ] {
        assert!(err(e).contains(name), "{e}: {}", err(e));
    }
    // L and W in names are fine.
    assert_eq!(desc("0 0 1 JUL WED"), "At 00:00, on day 1 of the month, plus every Wednesday, in July");
}

#[test]
fn odd_text() {
    for e in ["", "   ", "\u{a0}"] {
        assert!(err(e).contains("Enter a cron expression"));
    }
    assert!(err("* * * *").contains("this has 4"));
    assert!(err("* * * * *\n0 0 * * *").contains("one cron expression"));
    assert!(err("# 0 5 * * *").contains("comment"));
    assert!(err("\\* * * * *").contains("backslash"));
    assert!(err("0 9 * * 1–5").contains("long dash"));
    assert!(err("0 9 * * Monday").contains("as MON"));
    assert!(err("0 9 * Sept *").contains("as SEP"));
    assert!(err("0 9 MON * *").contains("weekday name"));
    for e in ["0 0 ７ * *", "0 0 * é *", "0 0 * * 日曜日", "👍 * * * *", "ßß * * * *", "1.5 * * * *", "9:00 * * * *", "-5 * * * *", "+5 * * * *", "1,,2 * * * *", "1-2-3 * * * *", "*5 * * * *", "*/1/2 * * * *", "1-/2 * * * *", "99999999999999999999 * * * *", "*/99999999999 * * * *"] {
        assert!(!err(e).is_empty());
    }
    for e in ["\"0 5 * * *\"", "'0 5 * * *'", "`0 5 * * *`", "“0 5 * * *”", "  0\t5 * * * ", "00 05 * * *"] {
        assert_eq!(desc(e), "At 05:00, every day", "{e}");
    }
    assert_eq!(ex("0 5 * * * /bin/é").expression, "0 5 * * *");
}

#[test]
fn size_cap() {
    let fits = format!("{} * * * *", vec!["1"; 496].join(",") + ",");
    assert_eq!(fits.chars().count(), MAX_CHARS);
    assert!(!err(&fits).contains("too long"));
    let command = format!("0 5 * * * {}", "é".repeat(MAX_CHARS - 10));
    assert_eq!(desc(&command), "At 05:00, every day");
    assert!(err(&format!("{command}é")).contains("too long: at most 1000 characters"));
}

#[test]
fn repeated_items_do_not_repeat_warnings() {
    assert_eq!(ex(&format!("{}5/15 * * * *", "5/15,".repeat(100))).warnings.len(), 1);
    let w = ex("1/7,2/7,3/7,4/7,5/7,6/7 * * * *").warnings;
    assert_eq!(w.len(), 5);
    assert!(w[4].contains("more list items"));
}

/// `cron-next-runs` answers the same question with dates. Every run it lists has to match
/// the values and day rule here, with no matching minute in between.
#[test]
fn agrees_with_cron_next_runs() {
    const START: i64 = 1_577_836_800; // 2020-01-01T00:00:00Z, a Wednesday
    let runs = |e: &str| -> Vec<String> {
        let json = gizza_ai_cron_next_runs_core::next_runs(e, START, 30, "json").unwrap_or_else(|x| panic!("{e}: {x}"));
        json.lines().filter_map(|l| Some(l.trim().strip_prefix("\"iso\": \"")?.get(..16)?.to_string())).collect()
    };
    let expected = |e: &str| -> Vec<String> {
        let x = ex(e);
        let v = |i: usize| &x.fields[i].values;
        let mut out = Vec::new();
        for day in 0..366 * 9 {
            // 2020 to 2028: leap years every four years, so plain counting is enough.
            let (mut year, mut left) = (2020, day);
            let len = |y: i32| if y % 4 == 0 { 366 } else { 365 };
            while left >= len(year) {
                left -= len(year);
                year += 1;
            }
            let mut month = 1u8;
            loop {
                let days = if month == 2 && year % 4 != 0 { 28 } else { i32::from(crate::parse::month_length(month)) };
                if left < days {
                    break;
                }
                left -= days;
                month += 1;
            }
            let (dom, dow) = (v(2).contains(&(left as u8 + 1)), v(4).contains(&(((day + 3) % 7) as u8)));
            let runs_today = match x.day_rule {
                DayRule::EveryDay => true,
                DayRule::DayOfMonth => dom,
                DayRule::DayOfWeek => dow,
                DayRule::Either => dom || dow,
                DayRule::Both => dom && dow,
            };
            if !runs_today || !v(3).contains(&month) {
                continue;
            }
            for h in v(1) {
                for m in v(0) {
                    if (day, *h, *m) != (0, 0, 0) {
                        out.push(format!("{year}-{month:02}-{:02}T{h:02}:{m:02}", left + 1));
                    }
                    if out.len() == 30 {
                        return out;
                    }
                }
            }
        }
        out
    };
    for e in [
        "*/15 * * * *", "0 9 * * MON-FRI", "0 0 13 * FRI", "0 0 */7 * *", "5/15 * * * *", "0 0 * * 7", "0 0 * * 0", "0 0 29 2 1",
        "0 0 1-7 * 1", "0 22 31 * *", "0 0 * * */2", "0 0 1 * 0-6", "*/7 */5 * */5 *", "@weekly", "@yearly", "@hourly", "1-10/3,40 3 1 jan-mar/2 1", "0 0 * * 1/2",
    ] {
        let want = runs(e);
        let got = expected(e);
        assert!(want.len() > 1, "{e}");
        assert_eq!(got[..want.len()], want[..], "{e}");
    }
    // Known difference: cron-next-runs treats */2 as an ordinary set day field, so it needs
    // only one of the two to match. cronie and crontab.guru need both; the warning says so.
    assert_ne!(expected("0 0 */2 * MON"), runs("0 0 */2 * MON"));
    warned("0 0 */2 * MON", "the cron-next-runs tool");
}

#[test]
fn page_report() {
    assert_eq!(
        report(&ex("*/15 9-17 * * MON-FRI")),
        "Every 15 minutes from 09:00 through 17:45, Monday through Friday

minute        */15     0, 15, 30, 45
hour          9-17     9, 10, 11, 12, 13, 14, 15, 16, 17
day of month  *        every value, 1-31
month         *        every value, 1-12 or JAN-DEC
day of week   MON-FRI  Monday, Tuesday, Wednesday, Thursday, Friday

Notes:
- Times are in the time zone of the server or service that runs the job. On days when the clocks change, a time can be skipped or happen twice.
- To list the next run times, use the cron-next-runs tool."
    );
}
