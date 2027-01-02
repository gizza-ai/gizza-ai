use crate::*;

fn run(matches: &str, per_innings: u32) -> Answer {
    calculate(matches, f64::from(per_innings)).unwrap_or_else(|e| panic!("{matches}: {}", e.message()))
}
fn value(matches: &str, per_innings: u32) -> String {
    signed(nrr(run(matches, per_innings).total))
}
fn error(matches: &str) -> String {
    match calculate(matches, 50.0) {
        Ok(a) => panic!("{matches} was accepted: {}", a.report()),
        Err(e) => e.message(),
    }
}

// ---- expected values from outside this code ----

/// Wikipedia, "Net run rate", worked examples for a 50-over match. The page rounds to 2 decimals;
/// the third decimal is from the task and checked with Python's fractions.
#[test]
fn wikipedia_examples() {
    assert_eq!(value("287/6 in 50, 243/8 in 50", 50), "+0.880");
    let two = run("287/6 in 50, 243/8 in 50\n265/8 in 50, 267/5 in 47.2", 50);
    assert_eq!(two.total.map(|s| decimals(s.rate())), ["5.520", "5.240"]);
    assert_eq!(signed(nrr(two.total)), "+0.280");
    // All out: 127/50 − 128/30.833 (page: −1.61)
    assert_eq!(value("127 all out in 25.1, 128/3 in 30.5", 50), "-1.611");
    // Revised target 150 off 44 overs: 149/44 − 150/26.333 (page: −2.31)
    assert_eq!(value("149 in 44/44, 150/4 in 26.2/44", 50), "-2.310");
    // Champions Trophy 2013 (page: 1.05)
    assert_eq!(value("139/9 in 36.3, 138 all out", 50), "+1.048");
}

/// Wikipedia, same page: South Africa at the 1999 World Cup, 1016/238.333 − 851/250 = 0.859
#[test]
fn south_africa_1999() {
    let text = "v India: 254/6 in 47.2, 253/5 in 50
v Sri Lanka: 199/9 in 50, 110 all out in 35.2
v England: 225/7 in 50, 103 all out in 41
v Kenya: 153/3 in 41, 152 all out in 44.3
v Zimbabwe: 185 all out in 47.2, 233/6 in 50";
    let a = run(text, 50);
    assert_eq!(a.total, [Sum { runs: 1016, balls: 1430 }, Sum { runs: 851, balls: 1500 }]);
    assert_eq!(a.total.map(|s| decimals(s.rate())), ["4.263", "3.404"]);
    assert_eq!(signed(nrr(a.total)), "+0.859");
    assert!(a.notes.len() == 1 && a.notes[0].contains("chase that reached its target, which counts over the overs faced: Match 1, v India (254/6 in 47.2); Match 4, v Kenya (153/3 in 41). If"), "{:?}", a.notes);
    let t = run("Total: 1016 in 238.2 v 851 in 250", 50);
    assert_eq!(t.headline(), "Net run rate (from totals): +0.859");
}

/// Wikipedia, same page: 1999 World Cup, New Zealand 817/196.167 − 877/244.333 (0.58) and
/// West Indies 723/201 − 746/240.667 (0.50)
#[test]
fn group_b_1999_totals() {
    assert_eq!(value("Total: 817 in 196.1, 877 in 244.2", 50), "+0.575");
    assert_eq!(value("Total: 723 in 201, 746 in 240.4", 50), "+0.497");
}

/// omnicalculator.com/sports/nrr: 251/50 − 230/50 = 0.42, 251/50 − 254/46.5 = −0.442, and with
/// 60 overs a side 183/60 − 140/60 = 0.717. miniwebtool.com: 360/40 − 300/39 = 1.308
#[test]
fn examples_of_other_calculators() {
    assert_eq!(value("251/8 in 50, 230/10 in 42", 50), "+0.420");
    assert_eq!(value("251/8 in 50, 254/9 in 46.3", 50), "-0.442");
    assert_eq!(value("183 all out in 54.4, 140 all out in 52", 60), "+0.717");
    assert_eq!(value("Total: 360 in 40, 300 in 39.0", 50), "+1.308");
    assert_eq!(value("180 in 20, 150 in 20", 20), "+1.500");
}

/// Wikipedia: the match figures of the two sides add up to zero, and a tie gives zero.
#[test]
fn other_side_and_tie() {
    assert_eq!(value("128/3 in 30.5, 127 all out in 25.1", 50), "+1.611");
    assert_eq!(value("200 all out in 48.1, 200/8 in 50", 50), "0.000");
}

// ---- forms ----

#[test]
fn forms_mean_the_same() {
    for text in [
        "287/6 in 50, 243 all out in 47.2",
        "287/6 (50 ov) v 243/10 (47.2 ov)",
        "287-6 (50) vs 243 ao (47.2)",
        "287–6 off 50 overs; 10/243 off 47.2 overs",
        "6/287 (50.0/50 ov) against 243 all out (47.2/50 ov)",
        "287 for 6 from 50, v all out for 243 in 47.2",
        "287/6, 50, 243ao, 47.2",
        "287/6\t50\t243 (all out)\t47.2",
        "287 runs in 50 of 50, 243 in 47.2 all out",
        "287 in 50, 243 (all out) (47.2)",
        "Runs,Overs,Runs,Overs\n287,50,243 all out,47.2",
        "287/6 , 50 v 243/10 , 47.2",
        "  \"287/6 in 50, 243/10 in 47.2\".  ",
        "Matches: 287/6 IN 50, 243 ALL OUT",
        "Runs for, Overs for, Runs against, Overs against\n287, 50, 243 all out, 47.2",
        "Match 1 v Türkiye U19: 287/6(50), 243 a/o",
    ] {
        let a = run(text, 50);
        assert_eq!(a.total, [Sum { runs: 287, balls: 300 }, Sum { runs: 243, balls: 300 }], "{text}");
        assert!(a.notes.is_empty(), "{text}: {:?}", a.notes);
    }
}

#[test]
fn report_text() {
    let a = run("v Kenya: 153/3 in 41, 152 all out in 44.3\nno result\n265/8 in 50, 267/5 in 47.2", 50);
    assert_eq!(
        a.report(),
        "Net run rate (2 matches): +0.289

Your team  418 runs in 91 = 4.593
Opponents  419 runs in 97.2 = 4.305

Match 1, v Kenya: +0.692
  Your team  153/3 in 41 = 3.732
  Opponent   152 all out in 44.3, counts as 50 = 3.040

Match 3: -0.341
  Your team  265/8 in 50 = 5.300
  Opponent   267/5 in 47.2 = 5.641

Note: Taken as a chase that reached its target, which counts over the overs faced: Match 1, v Kenya (153/3 in 41); Match 3 (267/5 in 47.2). If rain shortened the match, add the overs a side after a slash, such as \"149 in 44/44\".
Note: 1 match without a result left out.
Note: The net run rate comes from the exact run rates, so its last digit differs from the difference of the rounded ones."
    );
}

/// The full overs of an all-out side are those of the match.
#[test]
fn overs_a_side() {
    assert_eq!(run("127 all out in 15, 128/2 in 12", 20).total[0].balls, 120);
    let a = run("127 all out in 25.1/42, 128/3 in 30.5", 50);
    assert_eq!(a.total, [Sum { runs: 127, balls: 252 }, Sum { runs: 128, balls: 185 }]);
    assert!(a.notes[0].starts_with("Shortened: Match 1 (42 overs a side)"), "{:?}", a.notes);
    // Decided by DLS after 30.2 overs (ICC 16.10.2): 150/30.333 − 140/30.333 = 10/30.333 = 0.3297
    let advice = "140 in 30.2/30.2, 150/3 in 30.2/30.2";
    assert!(error("v India: abandoned").contains(advice));
    assert_eq!(value(advice, 50), "-0.330");
    assert!(error("287/6 in 50/50, 244/4 in 40/42").contains("different overs, 50 and 42"));
    assert!(error("287/6 in 50, 244/4 in 40/42").contains("revised target minus 1"));
    assert!(error("287/6 in 50/60, 244/4 in 40").contains("more than the 50"));
}

// ---- inputs with two meanings ----

#[test]
fn ambiguous_runs_and_wickets() {
    assert_eq!(run("6/287 in 50, 8/243 in 50", 50).innings_text(), ["287/6", "243/8"]);
    for text in ["3/8 in 2, 9 in 1", "10/10 in 20, 11 in 1", "0/0 in 1, 4 in 1", "8-3 in 2, 9 in 1"] {
        assert!(error(text).contains("both numbers are 10 or less"), "{text}");
    }
    assert!(error("287/243 in 50, 1 in 1").contains("more than 10 wickets"));
}

#[test]
fn ambiguous_overs() {
    for text in ["47.6", "47.9"] {
        assert!(error(&format!("287/6 in {text}, 243/8 in 50")).contains("0 to 5"), "{text}");
    }
    for text in ["47.33", "47.20", "47.333"] {
        assert!(error(&format!("287/6 in {text}, 243/8 in 50")).contains("more than one digit"), "{text}");
    }
    // 47.5 is 47 overs and 5 balls, and the result says so.
    let a = run("267/5 in 47.5, 265/8 in 50", 50);
    assert_eq!(a.total[0].balls, 287);
    assert!(a.notes[1].contains("read as 47 overs and 5 balls"), "{:?}", a.notes);
}

/// 2024 Men's T20 World Cup, Group A. Scores: Wikipedia, which writes an all-out side without wickets,
/// "119 (19 overs)". Published net run rates of India: +1.455 after two matches (Sportskeeda)
/// and 1.137 in the final table; 97/12.333 − 96/20 = 3.065 is calculated. India batted first against Pakistan, was all out and won by 6 runs.
#[test]
fn all_out_side_that_won_by_six_runs() {
    let ireland = "v Ireland: 97/2 (12.2 ov), 96 all out (16 ov)";
    let pakistan = "v Pakistan: 119 all out (19 ov), 113/7 (20 ov)";
    let usa = "v United States: 111/3 (18.2 ov), 110/8 (20 ov)";
    assert_eq!(value(ireland, 20), "+3.065");
    assert_eq!(value(&format!("{ireland}\n{pakistan}"), 20), "+1.455");
    assert_eq!(value(&format!("{ireland}\n{pakistan}\n{usa}\nv Canada: no result"), 20), "+1.137");
    assert!(calculate(&pakistan.replace(" all out", ""), 20.0).unwrap_err().message().contains("whether the side was all out"));
}

/// A total without wickets is all out on a scorecard, but people also leave the wickets of a chase out.
/// ICC playing conditions 16.10.2: 176/20 − 172/20 = 0.2, 243/50 − 245/50 = −0.04, and Wikipedia's 0.88.
#[test]
fn total_without_wickets_short_of_the_overs() {
    for (text, per_innings, all_out, expected) in [
        ("176 (19.4 ov), 172/8 (20 ov)", 20, "176 all out (19.4 ov), 172/8 (20 ov)", "+0.200"),
        ("243/9 in 50, 245 (47.2 ov)", 50, "243/9 in 50, 245 all out (47.2 ov)", "-0.040"),
        ("287/6 (50 ov), 243 (47.2 ov)", 50, "287/6 (50 ov), 243 all out (47.2 ov)", "+0.880"),
        ("287-6 (50 overs) v 243 (47.2 overs)", 50, "287-6 (50 overs) v 243-10 (47.2 overs)", "+0.880"),
        ("127 in 25.1, 128/3 in 30.5", 50, "127 all out in 25.1, 128/3 in 30.5", "-1.611"),
        ("149 in 44/44, 150 in 26.2/44", 50, "149 in 44/44, 150 not all out in 26.2/44", "-2.310"),
    ] {
        let e = calculate(text, f64::from(per_innings)).unwrap_err().message();
        assert!(e.contains("does not say whether the side was all out") && e.contains("287/6 in 50, 243 all out in 47.2"), "{text}: {e}");
        assert_eq!(value(all_out, per_innings), expected, "{all_out}");
    }
    // The ball count does not matter when the overs are full.
    assert_eq!(value("180 in 20, 150 in 20", 20), "+1.500");
}

/// Laws of Cricket 16.6: the match ends when the target is reached, so a chase wins by 6 runs at most.
#[test]
fn innings_that_cannot_have_ended() {
    for text in ["287/6 in 50, 243/8 in 47.2", "180/3 in 45, 150/8 in 50", "250/5 in 47, 243/8 in 50", "200/5 in 48, 200/8 in 50", "149/5 in 44, 150/4 in 26.2"] {
        let e = error(text);
        assert!(e.starts_with("Match 1: ") && e.contains("the innings was not finished"), "{text}: {e}");
    }
    // 250/45 − 247/50 = 5.5556 − 4.94. Right for a chase; the note names it for the case of rain.
    let a = run("250/5 in 45, 247/9 in 50", 50);
    assert_eq!(signed(nrr(a.total)), "+0.616");
    assert!(a.notes.len() == 1 && a.notes[0].contains("Match 1 (250/5 in 45). If rain shortened the match"), "{:?}", a.notes);
    assert_eq!(value("249/5 in 47, 243/8 in 50", 50), value("249 not all out in 47, 243/8 in 50", 50));
    // With the overs a side given there is nothing to ask.
    assert!(run("250/5 in 45/50, 247/9 in 50", 50).notes.is_empty());
    assert!(run("250/5 in 45/45, 251/9 in 44/45", 50).notes.iter().all(|n| n.starts_with("Shortened")));
    // The way out for scores of 10 or less
    assert_eq!(value("8 not all out in 2.3, 7 all out in 9", 20), "+2.850");
    assert!(error("8 not all out, 7 in 50").contains("has no overs"));
}

/// The columns are runs, overs, runs, overs, as documented; 120/20 − 60/20 = 3.
#[test]
fn four_bare_columns() {
    assert_eq!(value("120, 20, 60, 20", 20), "+3.000");
    assert_eq!(value("Runs for, Overs for, Runs against, Overs against\n120, 20, 60, 20", 20), "+3.000");
    // Another order does not fit the overs, or leaves an innings that is not finished.
    for text in ["45, 50, 46, 12", "45, 30, 50, 50", "50, 45, 12, 46.1", "287, 243, 50, 50", "50, 287, 50, 243"] {
        error(text);
    }
    assert!(error("287 v 243, 50, 50").contains("four columns"));
    assert!(error("overs for, runs for, overs against, runs against\n50, 45, 12, 46").contains("not a known heading"));
}

#[test]
fn errors_name_the_problem() {
    for (text, problem) in [
        ("287 in 50, 243 in 50, 100 in 20, 90 in 20", "a second match needs its own line"),
        ("287 in 50 v 243 in 50, 100 in 20 v 90 in 20", "Put each match on its own line"),
        ("287/6 in 50, 243/8 in 50, 1 in 50", "Put each match on its own line"),
        ("287/6 in 50, 243/8 in 50 D/L", "without a remark after it"),
        ("287/6 in 50, 243/8 in 50 (DLS)", "without a remark after it"),
        ("in 50, 243 in 50", ": a score is missing"),
        ("287 in , 243 in 50", ": a number of overs is missing"),
        ("Us, Them\n287/6 in 50, 243/8 in 50", "Remove it, and put your team first"),
        ("IND 287/6 (50 ov) beat AUS 243 (47.2 ov)", "Team names and other words cannot be in the line"),
        ("IND 287/6 (50 ov), AUS 243/8 (50 ov)", "without team names"),
        ("Total: 287 in 50, 243 in 50\nTotal: 265 in 50, 267 in 47.2", "must be the only line"),
    ] {
        let e = error(text);
        assert!(e.contains(problem), "{text}: {e}");
    }
}

#[test]
fn ambiguous_team_total_and_result() {
    // Which side is "India"?
    assert!(error("India: 254/6 in 47.2, 253/5 in 50").contains("before the colon"));
    assert!(error("India 254/6 in 47.2, South Africa 253/5 in 50").contains("not a score"));
    assert!(error("v India (DLS): 254/6 in 47.2, 253/5 in 50").contains("only the name"));
    assert!(error("v India rain: 254/6 in 47.2, 253/5 in 50").contains("only the name"));
    assert!(error("287/6 in 50, 243/8 in 50\nTotal: 287 in 50, 243 in 50").contains("count twice"));
    assert!(error("Total: 287/6 in 50, 243 all out").contains("no wickets"));
    assert!(error("120/2 in 18, no result").contains("Write only"));
    assert!(error("v India: abandoned").contains("DLS"));
    assert!(error("NR\nv India: no result").contains("No match has a result"));
    // "1,016" is not 1 and 16.
    assert!(error("1,016 in 50, 851 in 50").contains("thousands"));
    assert!(error("287/6 in 47,2, 243/8 in 50").contains("47.2"));
    assert!(error("1016 in 50, 851 in 50").contains("Total:"));
}

// ---- limits and bad input ----

#[test]
fn refused() {
    for text in [
        "287/6 in 50", "1/2 all out", "287/6 50, 243/8 50", "287/6, 243/8", "-287 in 50, 243 in 50", "287.5 in 50, 243 in 50", "287/6 in -5, 243 in 50",
        "287/6 in 0, 243 in 50", "0 all out in 0.0, 1 in 0.1", "287/6 in 52, 243 in 50", "0287 in 50, 243 in 50", "287/6 in 50 for, 243 in 50 against",
        "287/6d in 50, 243 in 50", "287/6 in 50, 243/8 in 50, 265 in 50, 267 in 47.2", "v", "v v", ":", "é", "287/6 in 50, 243/8 in ५०", "all out, 1 in 1",
        "287/6 in 50 v India 243/8 in 50", "287/6 in 300 balls, 243/8 in 50", "()", "(50), (50)", "in in in, in", "287/6/5 in 50, 1 in 1", "265 in 50.., 1 in 1",
    ] {
        let e = error(text);
        assert!(e.starts_with("Line 1") || e.starts_with("Match 1"), "{text}: {e}");
    }
    assert!(error("287/6 in 50, 243/8 in 50\n265/8 in 50, 267/5 in 47.7").starts_with("Line 2"));
    for (text, overs) in [("", 50.0), (" \n\u{a0}", 50.0), ("287 in 50, 243 in 50", 0.0), ("287 in 50, 243 in 50", f64::NAN)] {
        assert!(matches!(calculate(text, overs), Err(Problem::Missing(_))), "{text} {overs}");
    }
    for overs in [-1.0, 20.5, 66.0, 100.0, 1e300] {
        assert!(calculate("1 all out, 1 all out", overs).unwrap_err().message().contains("whole number from 1 to 65"), "{overs}");
    }
}

#[test]
fn limits() {
    let line = "287/6 in 50, 243/8 in 50\n";
    assert_eq!(run(&line.repeat(MAX_MATCHES), 50).matches.len(), MAX_MATCHES);
    assert!(error(&line.repeat(MAX_MATCHES + 1)).contains("more than 100 matches"));
    assert!(error(&"é".repeat(MAX_CHARS + 1)).contains("longer than 10000"));
    assert!(error(&"é".repeat(MAX_LINE + 1)).contains("longer than 200"));
    assert!(error(&format!("v {}: 1 in 1, 2 in 1", "é".repeat(41))).contains("longer than 40"));
    assert_eq!(value("Total: 99999 in 10000, 0 in 0.1", 50), "+10.000");
    assert!(error("Total: 1 in 10000.1, 0 in 1").contains("at most"));
}

#[test]
fn zero_and_tiny() {
    assert_eq!(value("0 all out in 9, 1 not all out in 0.1", 50), "-6.000");
    let a = run("Total: 50000 in 10000, 49998 in 9999.3", 50);
    assert_eq!(signed(nrr(a.total)), "0.000");
    assert!(a.notes.iter().any(|n| n.contains("slightly below")), "{:?}", a.notes);
}

impl Answer {
    fn innings_text(&self) -> [String; 2] {
        self.matches[0].innings.each_ref().map(score)
    }
}
