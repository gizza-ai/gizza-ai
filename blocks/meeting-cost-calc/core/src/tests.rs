use super::*;

/// "field=value" pairs.
fn with(fields: &[(&str, &str)]) -> Result<Estimate, String> {
    let mut input = Input::default();
    for (name, value) in fields {
        *match *name {
            "attendees" => &mut input.attendees,
            "rate" => &mut input.rate,
            "duration" => &mut input.duration,
            "others" => &mut input.other_attendees,
            "overhead" => &mut input.overhead,
            "prep_time" => &mut input.prep_time,
            "extra_costs" => &mut input.extra_costs,
            "frequency" => &mut input.frequency,
            "meetings_per_year" => &mut input.meetings_per_year,
            "hours_per_year" => &mut input.hours_per_year,
            _ => panic!("{name}"),
        } = value;
    }
    calculate(&input)
}

/// 8 people at $60 per hour for one hour, with one field changed.
fn base(field: &str, value: &str) -> Result<Estimate, String> {
    let mut fields = vec![("attendees", "8"), ("rate", "$60/hour"), ("duration", "1 h")];
    fields.retain(|(name, _)| *name != field);
    fields.push((field, value));
    with(&fields)
}

fn yearly(e: &Estimate) -> f64 {
    e.per_year.as_ref().unwrap().cost
}

/// hrstacks.com/meeting-cost-calculator, table: $80,000, factor 1.4, 2,080 hours, no
/// preparation. It prints $28,000, $28,000, $77,538 and $2,800 a year.
#[test]
fn published_hrstacks() {
    for (people, duration, frequency, expected) in [("8", "15 min", "every_workday", 28000.0), ("10", "1 h", "weekly", 28000.0), ("120", "1 h", "monthly", 77538.0), ("2", "30 min", "weekly", 2800.0)] {
        let r = with(&[("attendees", people), ("rate", "$80,000/year"), ("duration", duration), ("frequency", frequency), ("overhead", "1.4x")]).unwrap();
        assert_eq!(yearly(&r).round(), expected);
    }
}

/// calculate.co.nz/meeting-cost-calculator.php: 8 people, $95,000, 15% on-costs, weekly:
/// $420 and 8 attendee hours per meeting, $21,850 a year; $10,925 for 30 minutes; $5,463
/// less with two people fewer.
#[test]
fn published_calculate_co_nz() {
    let run = |people: &str, duration: &str| with(&[("attendees", people), ("rate", "$95,000/year"), ("duration", duration), ("frequency", "weekly"), ("overhead", "15%")]).unwrap();
    let r = run("8", "60 min");
    assert_eq!((r.cost_per_meeting.round(), r.person_hours, yearly(&r), r.groups[0].hourly_cost_per_person), (420.0, 8.0, 21850.0, 52.52));
    assert_eq!(yearly(&run("8", "30 min")), 10925.0);
    assert_eq!((21850.0 - yearly(&run("6", "60 min"))).round(), 5463.0);
}

/// fellow.ai, how to calculate meeting costs: $200,000, $100,000 and $50,000 with 52 weeks
/// of 40 hours: "around $168" for one hour, the director costs $96.15 per hour. With $5 for
/// the room it prints $173 per meeting and, from the rounded $173, $8,996 for 52 meetings.
#[test]
fn published_fellow() {
    let r = with(&[("attendees", "1"), ("rate", "$200,000/year"), ("others", "Manager: 1 x $100,000/year\nAssociate: 1 x $50,000/year"), ("duration", "1 h"), ("extra_costs", "$5"), ("frequency", "weekly")]).unwrap();
    assert_eq!((r.breakdown.meeting_time.round(), r.groups[0].hourly_cost_per_person, r.cost_per_meeting.round()), (168.0, 96.15, 173.0));
    assert!((yearly(&r) - 8996.0).abs() < 52.0 * 0.5);
}

/// reclaim.ai/meeting-cost-calculator: 1,920 hours a year: 8 people at $100,000 cost $52 per
/// hour each (it prints 8 x $52 = $416, before rounding it is 416.67) and $21,000 to $22,000
/// a year. The FAQ, with 2,080 hours: 6 people at $120,000 cost $58 each, about $350.
#[test]
fn published_reclaim() {
    let r = with(&[("attendees", "8"), ("rate", "$100k/year"), ("duration", "1 h"), ("hours_per_year", "1,920"), ("frequency", "weekly")]).unwrap();
    assert_eq!((r.groups[0].hourly_cost_per_person.round(), r.cost_per_meeting.floor()), (52.0, 416.0));
    assert!((21000.0..22000.0).contains(&yearly(&r)));
    let r = with(&[("attendees", "6"), ("rate", "$120,000/year"), ("duration", "1 h")]).unwrap();
    assert_eq!((r.groups[0].hourly_cost_per_person.round(), (r.cost_per_meeting / 10.0).round() * 10.0), (58.0, 350.0));
}

/// US OPM fact sheet, 2,087-hour divisor: $89,033 a year is $42.66 per hour.
#[test]
fn published_opm() {
    let r = with(&[("attendees", "1"), ("rate", "$89,033/year"), ("duration", "60 min"), ("hours_per_year", "2087")]).unwrap();
    assert_eq!(r.cost_per_meeting, 42.66);
}

/// Computed with Python 3 fractions.Fraction, rounded half up (see the notes of this tool).
#[test]
fn exact_reference() {
    for (others, hours_per_year, duration, prep_time, overhead, extra_costs, frequency, cost, per_year, per_minute) in [
        ("20 x 102/hour; 17 x 796.04/day; 6 x 223/hour; 13 x 1563.81/day", "1800", "45 min", "5 min", "32.5%", "150", "weekly", 8553.57, 444785.4, 168.07),
        ("1 x 1973/day; 16 x 262160/year; 32 x 275953.31/year; 1 x 74084.31/year", "1920", "20 min", "0 min", "30%", "150", "weekly", 3213.28, 167090.37, 153.16),
        ("20 x 119223.05/year; 32 x 1868/day", "1950", "50 min", "0 min", "15%", "0", "quarterly", 8332.52, 33330.07, 166.65),
        ("29 x 35986.61/year; 36 x 227624.14/year; 14 x 2810.71/week", "1800", "25 min", "35 min", "42.86%", "150", "once", 9105.95, 9105.95, 149.27),
        ("11 x 1132.25/week; 20 x 256243.21/year; 26 x 78045/year; 8 x 341/day", "2087", "50 min", "35 min", "0%", "150", "every_workday", 5928.91, 1541515.53, 67.99),
        ("22 x 31.31/hour; 26 x 3125/week; 16 x 38962/year; 21 x 222783/year", "1800", "60 min", "10 min", "15%", "19.99", "quarterly", 8045.18, 32180.71, 114.65),
        ("30 x 1311.55/day; 12 x 77588/year; 13 x 11691/month; 26 x 32/hour", "1950", "90 min", "0 min", "42.86%", "19.99", "once", 15369.71, 15369.71, 170.55),
        ("8 x 321/day; 29 x 159556.84/year", "2087", "60 min", "10 min", "30%", "19.99", "monthly", 3869.49, 46433.83, 54.99),
        ("2 x 255/hour", "1950", "75 min", "0 min", "42.86%", "150", "quarterly", 1060.73, 4242.93, 12.14),
        ("26 x 233.50/hour", "1920", "20 min", "0 min", "15%", "150", "every_workday", 2477.22, 644076.33, 116.36),
        ("40 x 4143.89/week", "1920", "90 min", "0 min", "30%", "0", "monthly", 8753.97, 105047.61, 97.27),
        ("11 x 9107.46/month", "1800", "25 min", "35 min", "0%", "150", "every_2_weeks", 817.88, 21264.89, 11.13),
    ] {
        let r = with(&[("attendees", "1"), ("rate", "0"), ("others", others), ("hours_per_year", hours_per_year), ("duration", duration), ("prep_time", prep_time), ("overhead", overhead), ("extra_costs", extra_costs), ("frequency", frequency)]).unwrap();
        assert_eq!((r.cost_per_meeting, r.per_year.as_ref().map_or(r.cost_per_meeting, |y| y.cost), r.cost_per_minute), (cost, per_year, per_minute), "{others}");
    }
}

/// Each needs a decision by the person who wrote it, so it is refused with both readings.
#[test]
fn ambiguous_input_is_refused() {
    for (field, value, message) in [
        ("rate", "120000", "per hour, day, month or year"),
        ("rate", "$120k", "such as $120k/year"),
        ("rate", "$1.500/hour", "could be 1500 or 1.500"),
        ("rate", "KWD 1,500/month", "could be 1500 or 1.500"),
        ("rate", "$120/year", "Write $120k/year"),
        ("rate", "5000/m", "per month or per minute"),
        ("duration", "1", "could be minutes or hours"),
        ("duration", "1.5", "could be minutes or hours"),
        ("duration", "30:00", "minutes and seconds"),
        ("duration", "1.500 min", "could be 1500 or 1.500"),
        ("prep_time", "10", "Write 10 min or 10 h"),
        ("overhead", "0.3", "could be 0.3% or 30%"),
        ("overhead", "1.4", "could be 1.4% or 40%"),
        ("overhead", "1", "could be 1% or 100%"),
        ("extra_costs", "€1.500", "could be 1500 or 1.500"),
        ("extra_costs", "$20 per person", "not one fixed amount"),
        ("others", "60 x 2", "the other way round"),
        ("others", "2 x $120, 3 x $80", "more than one group"),
        ("others", "2 x €120", "different currencies, $ and €"),
        ("hours_per_year", "40", "enter 2080"),
        ("hours_per_year", "37.5", "enter 1950"),
        ("frequency", "bi-weekly", "twice a week"),
    ] {
        let error = base(field, value).unwrap_err();
        assert!(error.contains(message), "{field} {value}: {error}");
    }
}

/// One reading is far more likely; it is used and named.
#[test]
fn chosen_reading_is_noted() {
    for (field, value, cost, note) in [
        ("duration", "90", 720.0, "90 was read as minutes"),
        ("duration", "1:30", 720.0, "read as 1 h 30 min"),
        ("duration", "1.30 h", 624.0, "78 min. For 1 h 30 min write 1:30"),
        ("duration", "1,5 h", 720.0, "read as 1.5, with a decimal comma"),
        ("rate", "$7,5/hour", 60.0, "read as 7.5, with a decimal comma"),
        ("rate", "$1,500/hour", 12000.0, "read as 1500, with a thousands separator"),
        ("rate", "¥3,000/hour", 24000.0, "read as 3000"),
        ("rate", "€60.000/year", 230.77, "read as 60000, with a thousands separator"),
        ("rate", "$800/day", 800.0, "divided by 8 hours"),
        ("rate", "$104000/year", 400.0, "2,080 paid hours were assumed"),
        ("rate", "$60000/hour", 480000.0, "unusual pay"),
        ("others", "2 x $120", 720.0, "8 + 2 = 10"),
        ("overhead", "1.3x", 624.0, "read as 30% on top"),
        ("overhead", "130%", 1104.0, "enter 30%"),
        ("extra_costs", "$1,500", 1980.0, "read as 1500"),
        ("attendees", "1.500", 90000.0, "read as 1500"),
        ("hours_per_year", "1800", 480.0, "was not used"),
        ("frequency", "weekly", 480.0, "no holidays"),
    ] {
        let r = base(field, value).unwrap_or_else(|e| panic!("{field} {value}: {e}"));
        assert_eq!(r.cost_per_meeting, cost, "{field} {value}");
        assert!(r.notes.iter().any(|n| n.contains(note)), "{field} {value}: {:?}", r.notes);
    }
    let r = with(&[("attendees", "8"), ("rate", "60"), ("duration", "1 h"), ("frequency", "weekly"), ("meetings_per_year", "46")]).unwrap();
    assert_eq!((yearly(&r), r.notes.as_slice()), (22080.0, ["meetings_per_year was used instead of frequency.".to_string()].as_slice()));
}

#[test]
fn one_reading_needs_no_note() {
    for (field, value, cost) in [
        ("rate", "60", 480.0),
        ("rate", "$60", 480.0),
        ("rate", "60 €/h", 480.0),
        ("rate", "EUR 60 per hour", 480.0),
        ("rate", "$60 USD an hour", 480.0),
        ("rate", "$60 per person per hour", 480.0),
        ("rate", "$60/person/hour", 480.0),
        ("rate", "60 euros hourly", 480.0),
        ("rate", "1.234,50 €/h", 9876.0),
        ("rate", "¥3000/hour", 24000.0),
        ("rate", "Rs.500/h", 4000.0),
        ("rate", "0", 0.0),
        ("duration", "1 hour", 480.0),
        ("duration", "an hour", 480.0),
        ("duration", "1h30", 720.0),
        ("duration", "1h30m", 720.0),
        ("duration", "1 hr. 30 mins.", 720.0),
        ("duration", "1 hour and 30 minutes", 720.0),
        ("duration", "1 H, 30 Min", 720.0),
        ("duration", "1.25 h", 600.0),
        ("duration", "100 h", 48000.0),
        ("attendees", "8 people", 480.0),
        ("attendees", "1,500", 90000.0),
        ("prep_time", "0", 480.0),
        ("overhead", "0", 480.0),
        ("overhead", "+30 %", 624.0),
        ("overhead", "1.4%", 486.72),
        ("extra_costs", "$1,500.00", 1980.0),
        ("frequency", "monthly", 480.0),
    ] {
        let r = base(field, value).unwrap_or_else(|e| panic!("{field} {value}: {e}"));
        assert_eq!(r.cost_per_meeting, cost, "{field} {value}");
        assert!(r.notes.is_empty(), "{field} {value}: {:?}", r.notes);
    }
    // 12 lakh rupees a year: 1200000 / 2080 = 576.92.
    assert_eq!(with(&[("attendees", "1"), ("rate", "₹12,00,000 per annum"), ("duration", "1 h")]).unwrap().cost_per_meeting, 576.92);
}

#[test]
fn groups_are_read() {
    for (line, label, people, rate) in [
        ("2 x $120/hour", None, 2, "$120.00 per hour"),
        ("2x$120", None, 2, "$120.00 per hour"),
        ("2 × 120", None, 2, "120.00 per hour"),
        ("3 engineers at $80/hour", Some("engineers"), 3, "$80.00 per hour"),
        ("3 UX designers @ $80", Some("UX designers"), 3, "$80.00 per hour"),
        ("1 attorney x $300", Some("attorney"), 1, "$300.00 per hour"),
        ("CEO: 1 x $250,000/year", Some("CEO"), 1, "$250,000.00 per year"),
        ("Führungskräfte: 2 × 95 €/h", Some("Führungskräfte"), 2, "€95.00 per hour"),
        ("経理: 2 x ¥3,000/hour", Some("経理"), 2, "¥3,000 per hour"),
        ("5 x 0.75", None, 5, "0.75 per hour"),
        ("1,200 people x $20/hour", None, 1200, "$20.00 per hour"),
    ] {
        let r = with(&[("attendees", "1"), ("rate", "0"), ("others", line), ("duration", "1 h")]).unwrap_or_else(|e| panic!("{line}: {e}"));
        let g = &r.groups[1];
        assert_eq!((g.label.as_deref(), g.people, g.rate.as_str()), (label, people, rate), "{line}");
    }
    assert_eq!(with(&[("attendees", "1"), ("rate", "0"), ("others", "2 x $120; 3 x $80\n\n1 x $60"), ("duration", "1 h")]).unwrap().cost_per_meeting, 540.0);
    for line in ["$120 x 2", "engineers x 3", "2 $120", "CEO: $250,000/year", "x", "2 x", "2.5 x $60", "0 x $60", "-2 x $60", "2 x-ray techs at $50"] {
        assert!(with(&[("attendees", "1"), ("rate", "0"), ("others", line), ("duration", "1 h")]).is_err(), "{line}");
    }
    let error = with(&[("attendees", "1"), ("rate", "0"), ("others", "2 x $120\n3 x eighty"), ("duration", "1 h")]).unwrap_err();
    assert!(error.contains("group 2"), "{error}");
}

#[test]
fn wrong_input_says_what_to_do() {
    for (field, value, message) in [
        ("attendees", "0", "whole number from 1 to 100000"),
        ("attendees", "-3", "negative"),
        ("attendees", "8.5", "whole number"),
        ("attendees", "5-8", "range"),
        ("attendees", "100001", "from 1 to 100000"),
        ("attendees", "5 engineers, 2 managers", "other_attendees"),
        ("attendees", "５", "whole number"),
        ("rate", "-60", "negative"),
        ("rate", "$60-80/hour", "range"),
        ("rate", "$60/minute", "Multiply it by 60"),
        ("rate", "60 h", "length of time"),
        ("rate", "60 XXX", "not a currency"),
        ("rate", "$6e1", "without exponents"),
        ("rate", "sixty", "such as $60/hour"),
        ("rate", "$99999999999/year", "from 0 to 10000000000"),
        ("duration", "0 min", "from 1 min to 100 h"),
        ("duration", "101 h", "from 1 min to 100 h"),
        ("duration", "-30 min", "negative"),
        ("duration", "9:00-10:30", "time of day"),
        ("duration", "9:30 am", "time of day"),
        ("duration", "30-45 min", "range"),
        ("duration", "2 days", "working hours"),
        ("duration", "1h,30m", "such as 45 min"),
        ("duration", "1:75", "such as 45 min"),
        ("duration", "½ h", "such as 45 min"),
        ("overhead", "-10%", "negative"),
        ("overhead", "301%", "to 300%"),
        ("overhead", "0.9x", "1 or more"),
        ("meetings_per_year", "0", "from 1 to 10000"),
        ("hours_per_year", "499", "from 500 to 4000"),
        ("frequency", "sometimes", "Use one of: once"),
    ] {
        let error = base(field, value).unwrap_err();
        assert!(error.contains(message), "{field} {value}: {error}");
    }
    let error = with(&[("attendees", "100000"), ("rate", "10000000000/hour"), ("duration", "1 h")]).unwrap_err();
    assert!(error.contains("over 1,000,000,000,000"), "{error}");
    assert!(with(&[("attendees", "100000"), ("rate", "1"), ("others", "1 x 1"), ("duration", "1 h")]).unwrap_err().contains("add up to 100,001"));
}

/// Nothing panics, whatever is typed; the size limits hold.
#[test]
fn odd_and_long_input() {
    let long = "9".repeat(5000);
    let odd = ["", " ", "é", "日本語", "💰60", "60💰", "0x10", ":", "1:", ":1", ".", ",", "-", "x", "1 x", "k", "/", "1/", "1'000'000", "\u{a0}60\u{a0}", "¥", "at 5", "1 at ", "NaN", "inf", "\0", "1..2", "1,,2", "1:2:3", "ß: 1 × ß", "1h1h", "1İ", "İ:1 x İ", long.as_str()];
    for field in ["attendees", "rate", "duration", "others", "overhead", "prep_time", "extra_costs", "frequency", "meetings_per_year", "hours_per_year"] {
        for value in odd {
            let _ = base(field, value).map(|e| e.report());
        }
        assert!(base(field, &long).unwrap_err().contains("too long"), "{field}");
    }
    let lines = |n: usize| vec!["1 x 1"; n].join("\n");
    assert_eq!(with(&[("attendees", "1"), ("rate", "0"), ("others", &lines(200)), ("duration", "1 h")]).unwrap().cost_per_meeting, 200.0);
    assert!(with(&[("attendees", "1"), ("rate", "0"), ("others", &lines(201)), ("duration", "1 h")]).unwrap_err().contains("more than 200 groups"));
    assert!(with(&[("attendees", "1"), ("rate", "0"), ("others", &("1 x 1".to_string() + &"\n".repeat(20_000))), ("duration", "1 h")]).unwrap_err().contains("20000 bytes"));
}

#[test]
fn money_is_shown_without_noise() {
    // 1 person at 1.005 for one hour, and thirds.
    assert_eq!(with(&[("attendees", "1"), ("rate", "$1.0050"), ("duration", "1 h")]).unwrap().cost_per_meeting, 1.01);
    let r = with(&[("attendees", "3"), ("rate", "0.1"), ("duration", "1 h")]).unwrap();
    assert_eq!((r.cost_per_meeting, r.breakdown.meeting_time), (0.3, 0.3));
    // The largest total, to the cent: 99,999 people for 100 h at 99999.99 is 999,989,900,001.
    let r = with(&[("attendees", "99999"), ("rate", "99999.99/hour"), ("duration", "100 h")]).unwrap();
    assert!(r.report().starts_with("Cost per meeting: 999,989,900,001.00\n"), "{}", r.report());
    let r = with(&[("attendees", "2"), ("rate", "5,000,000 JPY/year"), ("duration", "1 h")]).unwrap();
    assert_eq!(r.summary, "A meeting of 1 h with 2 people costs JPY 4,808.");
}

#[test]
fn page_report() {
    let r = with(&[("attendees", "5"), ("rate", "$60/hour"), ("duration", "45 min"), ("others", "Managers: 2 x $104,000/year"), ("overhead", "30"), ("prep_time", "15 min"), ("extra_costs", "$20"), ("frequency", "weekly"), ("hours_per_year", "2080")]).unwrap();
    // By hand: 5 x 60 + 2 x 50 = 400 per hour; 300 + 100 = 400, 30% is 120, plus 20 = 540.
    assert_eq!(
        r.report(),
        "Cost per meeting: $540.00\nCost per year: $28,080.00 for 52 meetings\nCost per minute: $8.67\nAverage per person: $77.14\nWorking time: 7 person-hours, 364 per year\n\n\
         How the $540.00 is made up:\n- Time in the meeting: $300.00 for 45 min\n- Preparation: $100.00 for 15 min per person\n- Overhead: $120.00 (30% on top of pay)\n- Extra costs: $20.00\n\n\
         Attendees, with preparation and overhead:\n- 5 people at $60.00 per hour: $390.00\n- 2 x Managers at $104,000.00 per year ($50.00 per hour): $130.00\n\n\
         Notes:\n- other_attendees were added to attendees: 5 + 2 = 7.\n- 52 meetings per year leaves out no holidays or vacation. If some are skipped, set meetings_per_year."
    );
    assert_eq!(r.summary, "A meeting of 45 min with 7 people costs $540.00 including 15 min of preparation per person, 30% overhead, $20.00 of extra costs, or $28,080.00 per year for 52 meetings.");
}

#[test]
fn unknown_words_after_the_amount_are_named() {
    for (rate, word) in [("$120,000 salary", "salary"), ("$3,000 biweekly", "biweekly")] {
        let e = base("rate", rate).unwrap_err();
        assert!(e.contains(&format!("\"{word}\" after the amount was not understood")), "{e}");
        assert!(e.contains("/month or /year"), "{e}");
    }
    assert!(!base("extra_costs", "$150 room").unwrap_err().contains("/month"));
}

#[test]
fn unusual_pay_is_not_repeated() {
    let note = |rate: &str| base("rate", rate).unwrap().notes.join(" ");
    assert!(note("$0.50/hour").contains("$0.50 per hour is unusual pay"), "{}", note("$0.50/hour"));
    assert!(note("$60000/day").contains("per day is $7,500.00 per hour, which is unusual pay"), "{}", note("$60000/day"));
}
