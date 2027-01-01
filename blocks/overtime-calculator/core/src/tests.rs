use super::*;

fn run(hours: &str, rules: &str) -> Week {
    with(Input { hours, rules, ..Input::default() })
}

fn with(input: Input) -> Week {
    calculate(&input, &PARAMETERS).unwrap_or_else(|e| panic!("{}: {e}", input.hours))
}

fn error(input: Input) -> String {
    match calculate(&input, &PARAMETERS) {
        Ok(w) => panic!("{} gave {}", input.hours, w.summary),
        Err(e) => e,
    }
}

fn split(w: &Week) -> [f64; 3] {
    [w.regular_hours, w.overtime_hours, w.double_time_hours]
}

const CA: &str = "california";
const US: &str = "us-federal";

// ---- Known answers from outside this code ----

/// DLSE opinion letter 2000.01.19, "No Pyramiding of Overtime Hours",
/// https://www.dir.ca.gov/dlse/opinions/2000-01-19.pdf
#[test]
fn dlse_opinion_letter_2000_01_19() {
    // "10 hours per day, five days ... 10 hours of overtime"
    assert_eq!(split(&run("10, 10, 10, 10, 10", CA)), [40.0, 10.0, 0.0]);
    // "9 hours Monday through Thursday, and 4 hours on Friday ... a total of 4 hours due"
    assert_eq!(split(&run("Mon-Thu 9, Fri 4", CA)), [36.0, 4.0, 0.0]);
    // "6 days in a workweek, a total of 7 hours each day ... 2 hours of overtime, on a weekly basis"
    assert_eq!(split(&run("7 7 7 7 7 7", CA)), [40.0, 2.0, 0.0]);
}

/// DLSE Enforcement Policies and Interpretations Manual, 48.1.2.1: 8 hours and an extra shift of 8
/// hours in one workday; the extra shift is 4 hours at time and a half and 4 at double time.
#[test]
fn dlse_manual_48_1_2_1() {
    assert_eq!(split(&run("Tue 16, Wed 8", CA)), [16.0, 4.0, 4.0]);
}

/// California DIR overtime FAQ, question 7: five days of 8 hours and a paid sick day.
/// "You worked only 40 hours", so no overtime.
#[test]
fn dir_faq_paid_sick_day() {
    assert_eq!(split(&run("Mon-Thu 8, Fri 0, Sat 8", CA)), [40.0, 0.0, 0.0]);
}

/// Legal Aid at Work, "Overtime in California", table for seven long days at $15.00: days 1 to 5
/// first 8 / next 4 / remainder, day 6 first 12 at 1.5, day 7 first 8 at 1.5, remainder at 2.
/// https://legalaidatwork.org/factsheet/overtime-in-california/
#[test]
fn legal_aid_at_work_table() {
    let w = with(Input { hours: "14, 14, 14, 14, 14, 14, 14", rules: CA, rate: "$15.00", ..Input::default() });
    let days: Vec<[f64; 3]> = w.days.iter().map(|d| [d.regular_hours, d.overtime_hours, d.double_time_hours]).collect();
    assert_eq!(days, [[8.0, 4.0, 2.0], [8.0, 4.0, 2.0], [8.0, 4.0, 2.0], [8.0, 4.0, 2.0], [8.0, 4.0, 2.0], [0.0, 12.0, 2.0], [0.0, 8.0, 6.0]]);
    // 40 h x 15 + 40 h x 22.50 + 18 h x 30
    let p = w.pay.unwrap();
    assert_eq!((p.regular_pay, p.overtime_pay, p.double_time_pay, p.total_pay), (600.0, 900.0, 540.0, 2040.0));
}

/// The same page: Alicia works 5 hours a day from the first Wednesday to the second Tuesday, with
/// workweeks from Monday to Sunday. No overtime, because no workweek has seven days of work.
#[test]
fn legal_aid_at_work_alicia() {
    assert_eq!(split(&run("Mon 0, Tue 0, Wed-Sun 5", CA)), [25.0, 0.0, 0.0]);
    assert_eq!(split(&run("Mon 5, Tue 5", CA)), [10.0, 0.0, 0.0]);
}

/// Jibble, California overtime calculation: 10 hours on the seventh day at $20 is $240 + $80.
/// https://www.jibble.io/labor-laws/us-state-labor-laws/california/overtime-calculation
#[test]
fn jibble_seventh_day() {
    let p = with(Input { hours: "5, 5, 5, 5, 5, 5, 10", rules: CA, rate: "$20", ..Input::default() }).pay.unwrap();
    assert_eq!((p.overtime_pay, p.double_time_pay), (240.0, 80.0));
}

/// Clockify, California overtime law: 9 hours on 5 days at $30 is $1,425; 13 hours on one day is
/// $180 at time and a half and $60 at double time. https://clockify.me/california-overtime-law
#[test]
fn clockify_examples() {
    let pay = |hours| with(Input { hours, rules: CA, rate: "30", ..Input::default() }).pay.unwrap();
    assert_eq!(pay("9, 9, 9, 9, 9").total_pay, 1425.0);
    assert_eq!((pay("13").overtime_pay, pay("13").double_time_pay), (180.0, 60.0));
}

/// 29 CFR 778.110(a): 46 hours at $12 is $588. (b): at $13 it is $637.
#[test]
fn cfr_778_110() {
    let pay = |rate| with(Input { hours: "46", rules: US, rate, ..Input::default() }).pay.unwrap().total_pay;
    assert_eq!((pay("$12"), pay("$13")), (588.0, 637.0));
    assert_eq!(split(&run("46", US)), [40.0, 6.0, 0.0]);
}

/// 29 CFR 778.602(b): limits of 12 hours a day and 56 a week, $5.20. With daily and weekly
/// overtime the greater number counts, not the sum: 12 hours and $384.80. Without Saturday 5
/// hours and $325.
#[test]
fn cfr_778_602() {
    let week = |hours| with(Input { hours, rules: "custom", rate: "5.20", daily_overtime_after: "12", weekly_overtime_after: "56", ..Input::default() });
    let w = week("14, 9, 10, 15, 12, 8, 0");
    assert_eq!((split(&w), w.pay.unwrap().total_pay), ([56.0, 12.0, 0.0], 384.8));
    let w = week("14, 9, 10, 15, 12, 0, 0");
    assert_eq!((split(&w), w.pay.unwrap().total_pay), ([55.0, 5.0, 0.0], 325.0));
}

/// DOL fact sheet 23: "Averaging of hours over two or more weeks is not permitted."
#[test]
fn two_weeks_are_not_averaged() {
    for hours in ["45, 35", "8,8,8,8,8,0,0,10,10,10,10,10,0,0", "Mon-Fri 8, Mon-Fri 9"] {
        assert!(error(Input { hours, rules: US, ..Input::default() }).contains("may not be averaged"), "{hours}");
    }
}

// ---- Properties ----

/// No hour is counted twice, and daily and weekly limits together give the greater of both
/// excesses (29 CFR 778.602(a)).
#[test]
fn every_hour_has_one_rate() {
    let mut seed: u64 = 7;
    let mut next = |n: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) % n
    };
    for _ in 0..20_000 {
        let days: Vec<i64> = (0..7).map(|_| if next(5) == 0 { 0 } else { next(24 * 60 + 1) as i64 * HOUR / 60 }).collect();
        let (daily, weekly) = ((1 + next(24)) as i64 * HOUR, (1 + next(100)) as i64 * HOUR);
        let rules = Rules { daily: Some(daily), daily_double: None, weekly: Some(weekly), seventh_day: false, overtime: 0, double: 0 };
        let s = split_week(&days, &rules);
        assert!(s.iter().zip(&days).all(|(s, d)| s.total() == *d && s.regular >= 0 && s.overtime >= 0 && s.double >= 0));
        let overtime: i64 = s.iter().map(|s| s.overtime).sum();
        let by_day: i64 = days.iter().map(|d| (d - daily).max(0)).sum();
        assert_eq!(overtime, by_day.max(days.iter().sum::<i64>() - weekly).max(0));
    }
}

// ---- Input with two readings ----

fn listed(hours: &str) -> Vec<f64> {
    run(hours, US).days.iter().map(|d| d.worked_hours).collect()
}

fn refused(hours: &str, message: &str) {
    let e = error(Input { hours, rules: US, ..Input::default() });
    assert!(e.contains(message), "{hours}: {e}");
}

#[test]
fn point_or_colon() {
    refused("7.30, 8", "Write 7:30 for 7 hours 30 minutes, or 7.30h for decimal hours (7:18)");
    refused("8.45", "Write 8:45");
    refused("7,30; 8", "is not clear");
    assert_eq!(listed("7:30 7.5 7h30 7h 30m 450min 7.5h"), [7.5; 6]);
    assert_eq!(listed("7.30h"), [7.3]);
    // .75 cannot be minutes, so the whole list has decimals.
    let w = run("7.30, 8.75", US);
    assert_eq!(w.total_hours, 16.05);
    assert!(w.notes[0].contains("7.30 was read as decimal hours, 7:18, like 8.75"), "{:?}", w.notes);
    for (hours, text) in [("7.50", "7.50 was read as decimal hours, 7:30"), ("7.25", "7:15"), ("7.3", "7:18, not as 7:30")] {
        let w = run(hours, US);
        assert!(w.notes[0].contains(text), "{:?}", w.notes);
    }
    for clear in ["7.5", "7:30", "8.0", "8.00", "7.75", "7.333"] {
        assert!(run(clear, US).notes.is_empty(), "{clear}");
    }
    refused("7:5", "Write 7:05 or 7:50");
    refused("7:75", "more than 59 minutes");
    refused("7h5", "is not clear");
}

#[test]
fn separator_or_decimal_comma() {
    assert_eq!(listed("8,8,8,8,8"), [8.0; 5]);
    assert_eq!(listed("8:30,7.5"), [8.5, 7.5]);
    refused("7,5", "For 2 days put a space after each comma: 7, 5. For decimal hours write points: 7.5.");
    refused("7,5,8,5,8,5", "7.5, 8.5, 8.5");
    refused("7,5, 8, 8", "some have a space after them");
    refused("7,5 8 8", "some have a space");
    let w = run("7,5; 8; 8", US);
    assert_eq!(w.total_hours, 23.5);
    assert!(w.notes[0].contains("7,5 was read as 7.5, with a decimal comma"));
    assert_eq!(listed("Mon 7,5, Tue 8"), [7.5, 8.0]);
    assert_eq!(listed("7,5\n8\n"), [7.5, 8.0]);
}

#[test]
fn one_value() {
    assert!(run("46", US).days.is_empty());
    assert!(run("20 per week", US).days.is_empty());
    assert_eq!(listed("20"), [20.0]);
    assert!(error(Input { hours: "46", rules: CA, ..Input::default() }).contains("daily limit"));
    refused("169", "168 hours of a week");
    refused("730", "write 7:30");
    let e = error(Input { hours: "8, 8, 8", scheduled: "8", rules: US, ..Input::default() });
    assert!(e.contains("each day or for the whole week"), "{e}");
    let e = error(Input { hours: "46", scheduled: "8", rules: US, ..Input::default() });
    assert!(e.contains("each day or for the whole week"), "{e}");
}

#[test]
fn days_and_gaps() {
    refused("8,, 8", "empty entry");
    refused("8\t\t8", "empty entry");
    refused("8\n\n8", "empty entry");
    refused(", 8", "empty entry");
    assert_eq!(listed("\n 8,\r\n8\n\n"), [8.0, 8.0]);
    refused("9-5", "not start and end times");
    refused("9:00-17:30", "not start and end times");
    refused("9am to 5pm", "not start and end times");
    refused("-8", "cannot be negative");
    refused("8, -, 8", "0 for a day without work");
    refused("T 8", "can be two days");
    refused("Mon 8, 8", "Name every day or none");
    refused("Mon 4, Mon 4", "two values for Monday");
    refused("Mon 8, Tue holiday", "Paid leave does not count");
    refused("4+4", "Add up the shifts");
    refused("Mon 46 per week", "not both");
    refused("8, 8 per week", "not both");
    refused("Mon", "no hours after its name");
    refused("8½", "is not understood");
    refused("24:01, 8", "24 hours of a day");
    assert_eq!(listed("24"), [24.0]);
    assert_eq!(listed("Fri-Mon 8"), [8.0; 4]);
    assert_eq!(listed("Mon: 8, Wed = 7:30 h, Tue off"), [8.0, 0.0, 7.5]);
    assert_eq!(listed("Monday 8 hours 15 minutes\nTues. 7 hrs"), [8.25, 7.0]);
    assert!(run("17:30, 8", US).notes[0].contains("not a time of day"));
    // A part-timer's week of 16 hours would get double time as one day, so the reading is said.
    let is_said = |hours, rules| run(hours, rules).notes.iter().any(|n| n.contains("ONE day of 16:00 hours"));
    assert!(is_said("16", CA));
    assert!(!is_said("Mon 16", CA) && !is_said("16, 8", CA) && !is_said("16", US));
    assert!(run("8", CA).notes.is_empty());
}

/// Which day is the seventh depends on the start of the workweek.
#[test]
fn seventh_day() {
    let hours = "Mon 10, Tue-Sat 5, Sun 4";
    let w = run(hours, CA);
    assert_eq!(split(&w), [33.0, 6.0, 0.0]);
    assert!(w.notes[0].contains("Sunday was paid as the seventh") && w.notes[0].contains("Monday as the first day"), "{:?}", w.notes);
    let w = with(Input { hours: "Mon 5, Tue-Fri 5, Sat 10, Sun 4", rules: CA, workweek_start: "sunday", ..Input::default() });
    assert_eq!((split(&w), w.days[0].day.as_str()), ([29.0, 8.0, 2.0], "Sunday"));
    assert!(w.notes[0].contains("Saturday, the last day"), "{:?}", w.notes);
    // The seventh day is also paid at 1.5 after six short days (DLSE manual, 48.3.1).
    assert_eq!(split(&run("4, 4, 4, 4, 4, 4, 4", CA)), [24.0, 4.0, 0.0]);
    assert_eq!(split(&run("4, 4, 4, 4, 4, 4, 4", US)), [28.0, 0.0, 0.0]);
}

// ---- Schedule ----

fn plan<'a>(hours: &'a str, scheduled: &'a str) -> Input<'a> {
    Input { hours, scheduled, rules: US, ..Input::default() }
}

#[test]
fn schedule_and_balance() {
    let s = with(Input { opening_balance: "-1:30", ..plan("9, 6, 8, 8, 8", "8, 8, 8, 8, 8") }).schedule.unwrap();
    assert_eq!((s.over_schedule_hours, s.undertime_hours, s.difference_hours, s.flex_balance_hours), (1.0, 2.0, -1.0, -2.5));
    let s = with(plan("9, 6, 8, 8, 8", "40")).schedule.unwrap();
    assert_eq!((s.over_schedule_hours, s.undertime_hours, s.compared), (0.0, 1.0, "whole week"));
    // Work on a day without a schedule, and no work on a day with one.
    let s = with(plan("Mon-Thu 8, Sat 5", "Mon-Fri 8")).schedule.unwrap();
    assert_eq!((s.over_schedule_hours, s.undertime_hours), (5.0, 8.0));
    // Overtime that is paid cannot be taken as time off too.
    let w = with(plan("Mon-Fri 9", "Mon-Fri 8"));
    let s = w.schedule.unwrap();
    assert_eq!((s.flex_balance_hours, s.flex_balance_without_overtime_hours), (5.0, 0.0));
    assert!(w.notes[0].contains("without them the balance is 0:00"));
    // Only one list with the names of days.
    assert_eq!(with(plan("9, 8, 8, 8, 8", "Mon-Fri 8")).days[0].day, "Monday");
    assert_eq!(with(plan("Tue 9, Thu 8", "8, 8")).schedule.unwrap().difference_hours, 1.0);
    assert!(error(plan("Tue 9, Wed 8", "8, 8, 8, 8, 8")).contains("Name the days in both"));
    let w = with(Input { workweek_start: "Monday", ..plan("Tue 9, Wed 8", "8, 8, 8, 8, 8") });
    assert_eq!(w.schedule.unwrap().undertime_hours, 24.0);
    assert!(error(Input { opening_balance: "3", ..plan("8", "") }).contains("needs scheduled"));
    assert_eq!(with(Input { opening_balance: "10000", ..plan("8", "8") }).schedule.unwrap().flex_balance_hours, 10000.0);
    assert!(error(Input { opening_balance: "-10000:01", ..plan("8", "8") }).contains("-10000 to 10000"));
}

#[test]
fn unpaid_breaks() {
    let run = |hours, unpaid_break_minutes| Input { hours, unpaid_break_minutes, rules: CA, ..Input::default() };
    let w = with(run("8:30, 8:30, 0, 8:30", "30"));
    assert_eq!(split(&w), [24.0, 0.0, 0.0]);
    assert!(w.notes[0].contains("30 minutes of unpaid break"));
    assert_eq!(with(run("8:30", "0:30")).total_hours, 8.0);
    assert!(with(run("8:30", "15")).notes.iter().any(|n| n.contains("20 minutes or less")));
    for pause in ["0.5", "241", "-5", "x", "99999999999999999999"] {
        assert!(error(run("8:30", pause)).contains("whole minutes from 0 to 240"), "{pause}");
    }
    assert_eq!(with(run("8", "240")).total_hours, 4.0);
    assert!(error(run("0:30", "30")).contains("as long as a day"));
    assert!(error(Input { rules: US, ..run("46", "30") }).contains("each day"));
}

#[test]
fn custom() {
    let base = Input { hours: "13, 8", rules: "custom", ..Input::default() };
    assert!(error(base).contains("at least one limit"));
    let w = with(Input { daily_double_time_after: "10", ..base });
    assert_eq!(split(&w), [18.0, 0.0, 3.0]);
    let w = with(Input { daily_overtime_after: "7:30", daily_double_time_after: "12", weekly_overtime_after: "15 per week", overtime_rate: "125%", double_time_rate: "1.75x", rate: "€10", ..base });
    assert_eq!(split(&w), [15.0, 5.0, 1.0]);
    assert_eq!((w.pay.as_ref().unwrap().total_pay, w.overtime_rate), (230.0, 1.25));
    assert!(w.rules_applied.contains("1.25 times the rate over 7:30 in a day"), "{}", w.rules_applied);
    for (input, message) in [
        (Input { daily_overtime_after: "8", daily_double_time_after: "8", ..base }, "must be more than"),
        (Input { daily_overtime_after: "25", ..base }, "at most 24 hours"),
        (Input { weekly_overtime_after: "0", ..base }, "above 0"),
        (Input { weekly_overtime_after: "37.30", ..base }, "Write 37:30"),
        (Input { weekly_overtime_after: "40", overtime_rate: "0.5", ..base }, "outside 1 to 10"),
        (Input { weekly_overtime_after: "40", overtime_rate: "50%", ..base }, "outside 1 to 10"),
        (Input { weekly_overtime_after: "40", overtime_rate: "150", ..base }, "150%"),
        (Input { daily_double_time_after: "10", double_time_rate: "1.2", ..base }, "must not be below"),
        (Input { rules: "texas", ..base }, "must be us-federal, california or custom"),
        (Input { workweek_start: "someday", ..base }, "workweek_start must be"),
    ] {
        assert!(error(input).contains(message), "{message}: {}", error(input));
    }
    assert!(with(Input { rules: US, daily_overtime_after: "8", ..base }).notes[0].contains("only for custom rules: daily_overtime_after"));
}

#[test]
fn rates() {
    let pay = |rate| with(Input { hours: "46", rules: US, rate, ..Input::default() });
    for rate in ["$12", "12.00", "12 $", "$12/hr", "12 per hour", "12€/h"] {
        assert_eq!(pay(rate).pay.unwrap().total_pay, 588.0, "{rate}");
    }
    assert_eq!(pay("12,50").pay.unwrap().rate, 12.5);
    assert!(pay("12,50").notes[0].contains("12.50"));
    assert_eq!(pay("1,500.50").pay.unwrap().rate, 1500.5);
    assert_eq!(pay("10000").summary, "46:00 worked: 40:00 regular, 6:00 overtime. Pay: 490,000.00.");
    for (rate, message) in [("1,500", "Write 1500 or 1.500"), ("0", "above 0"), ("-5", "negative"), ("10001", "at most 10000"), ("52000 a year", "pay per hour"), ("1.2.3", "not clear"), ("ñ12", "not understood"), ("$", "not clear"), ("1,50,00", "not clear"), ("0.0000001", "decimals")] {
        let e = error(Input { hours: "46", rules: US, rate, ..Input::default() });
        assert!(e.contains(message), "{rate}: {e}");
    }
    // Half a cent goes up: 1 minute at 62.70 is 1.045.
    let w = with(Input { hours: "0:01", rules: US, rate: "62.70", ..Input::default() });
    assert_eq!(w.pay.unwrap().total_pay, 1.05);
}

#[test]
fn bad_text_does_not_panic() {
    let long = "8".repeat(1000);
    let accents = "é".repeat(1000);
    for text in ["", " ", "é", "８", "8h h", "::", "...", "8 / 8", "8 a", "8 per", "Mon-", "Mon-Tue", "🙂", "1:2:3:4", "8:", "h", &long, &accents, "99999999999999999999", "9999999999h99m", "8:99999999999", "per week", "Mon 8 per week"] {
        for rules in RULES {
            let i = Input { hours: text, rules, weekly_overtime_after: text, rate: text, scheduled: text, opening_balance: text, unpaid_break_minutes: text, overtime_rate: text, ..Input::default() };
            assert!(calculate(&i, &PARAMETERS).is_err(), "{text}");
            for i in [Input { hours: "8", rate: text, ..i }, Input { hours: "8", rate: "", scheduled: text, ..i }, Input { hours: "8", rate: "", scheduled: "8", ..i }, Input { hours: "8", rate: "", scheduled: "", opening_balance: "", ..i }] {
                let _ = calculate(&i, &PARAMETERS);
            }
        }
    }
    let at_limit = "8".to_string() + &" ".repeat(999);
    assert_eq!(listed(&at_limit), [8.0]);
    refused(&(at_limit + " "), "at most 1000 characters");
}

/// Hours are exact, so no 7.999999 appears.
#[test]
fn no_floating_point_noise() {
    assert_eq!(run("7:20, 7:20, 7:20", US).total_hours, 22.0);
    assert_eq!(run("0.1 0.1 0.1 0.1h 0.1h 0.1h 0.1h", US).total_hours, 0.7);
    assert_eq!(run("7.3333333333, 7.6666666667", US).summary, "15:00 worked: 15:00 regular, 0:00 overtime.");
    assert_eq!(run("8:00:30", US).days[0].worked_hours, 8.0083);
}

#[test]
fn report() {
    let w = with(Input { hours: "Mon 10, Tue 13, Wed 8, Thu 8, Fri 7:30", scheduled: "Mon-Fri 8", rules: CA, rate: "$20", ..Input::default() });
    println!("{}", w.report());
    assert!(w.report().contains("Overtime x 1.5    6:00 (6 h)               $180.00"));
}
