use super::*;

fn run(text: &str) -> Analysis {
    calculate(text, "rows", 95.0).unwrap_or_else(|e| panic!("{text:?}: {e}"))
}

fn error(text: &str) -> String {
    match calculate(text, "rows", 95.0) {
        Ok(r) => panic!("{text:?} was accepted:\n{}", r.report),
        Err(e) => e,
    }
}

fn close(got: f64, want: f64) {
    assert!((got - want).abs() <= 1e-9 * want.abs(), "{got} is not {want}");
}

/// Checks value, low and high.
fn check(m: &Measure, want: [f64; 3]) {
    close(m.value.unwrap(), want[0]);
    close(m.low.unwrap(), want[1]);
    close(m.high.unwrap(), want[2]);
}

/// Counts of both groups as (events, total).
fn counts(r: &Analysis) -> [(u64, u64); 2] {
    [(r.groups[0].events, r.groups[0].total), (r.groups[1].events, r.groups[1].total)]
}

const USUAL: [(u64, u64); 2] = [(20, 100), (10, 100)];

// ---- Known answers. SciPy 1.18.1: fisher_exact, chi2_contingency, contingency.relative_risk;
// statsmodels 0.15.0: Table2x2.oddsratio_confint and riskratio_confint.

const REF_OR: [f64; 2] = [0.9942948922815061, 5.091547828817267];
const REF_ZERO: [f64; 3] = [0.8091139576924131, 325.8820768751197, 0.04214559386973179];

/// SciPy and statsmodels for [[20, 80], [10, 90]].
#[test]
fn reference_20_of_100_against_10_of_100() {
    let r = run("20/100\n10/100");
    check(&r.odds_ratio, [2.25, REF_OR[0], REF_OR[1]]);
    check(&r.relative_risk, [2.0, 0.9865632067317821, 4.054479198804628]);
    close(r.fisher_p_value, 0.07342758972137636);
    let (chi, yates) = (r.chi_square.unwrap(), r.chi_square_yates.unwrap());
    close(chi.statistic, 3.9215686274509807);
    close(chi.p_value, 0.04767038065616147);
    close(yates.statistic, 3.1764705882352944);
    close(yates.p_value, 0.07470593331213068);
    // Wald by hand: 0.1 ± 1.959963984540054 × 0.05.
    check(&r.risk_difference, [0.1, 0.0020018007729973, 0.1979981992270027]);
    assert_eq!((r.number_needed.value, r.number_needed.rounded_up), (Some(10.0), Some(10)));
    close(r.number_needed.low.unwrap(), 1.0 / 0.1979981992270027);
    assert!(r.agreement.contains("At 0.05 the results DISAGREE"), "{}", r.agreement);
    assert!(r.agreement.contains("shown by: the chi-square p, the interval of the risk difference. Not by: Fisher's p, "));
}

/// SciPy: relative_risk(20, 100, 10, 100).confidence_interval(0.9).
#[test]
fn reference_confidence_90() {
    let r = calculate("20/100\n10/100", "rows", 90.0).unwrap();
    check(&r.relative_risk, [2.0, 1.105266819352837, 3.6190356300952793]);
    assert!(r.agreement.starts_with("At 0.1 the results agree: all of them show"), "{}", r.agreement);
}

/// Physicians' Health Study, aspirin and heart attacks (New England Journal of Medicine 1989),
/// the example in A. Agresti, Categorical Data Analysis: placebo 189 of 11,034, aspirin 104 of
/// 11,037, relative risk 1.82, odds ratio 1.83, difference 0.008. The ends of the intervals of
/// both ratios were calculated with SciPy relative_risk and statsmodels Table2x2.
#[test]
fn published_physicians_health_study() {
    let r = run("Placebo: 189/11034\nAspirin: 104/11037");
    for (m, want) in [(&r.relative_risk, ["1.82", "1.43", "2.31"]), (&r.odds_ratio, ["1.83", "1.44", "2.33"])] {
        assert_eq!([m.value, m.low, m.high].map(|v| format!("{:.2}", v.unwrap())), want);
    }
    let d = &r.risk_difference;
    assert_eq!([d.value, d.low, d.high].map(|v| format!("{:.3}", v.unwrap())), ["0.008", "0.005", "0.011"]);
}

/// Fisher's tea tasting experiment (The Design of Experiments, 1935; R: fisher.test(TeaTasting)
/// has p = 0.4857 two-sided): 34/70 by hand.
#[test]
fn published_tea_tasting() {
    let r = run("3 1\n1 3");
    close(r.fisher_p_value, 34.0 / 70.0);
    close(r.odds_ratio.value.unwrap(), 9.0);
}

/// 5, 10 / 0, 15 by hand: 5.5 × 15.5 ÷ (10.5 × 0.5) = 16.238; interval from statsmodels
/// Table2x2 of the same table with 0.5 added. Fisher from SciPy.
#[test]
fn reference_zero_cell() {
    let r = run("5 10\n0 15");
    check(&r.odds_ratio, [85.25 / 5.25, REF_ZERO[0], REF_ZERO[1]]);
    assert!(r.odds_ratio.corrected && r.relative_risk.corrected);
    close(r.fisher_p_value, REF_ZERO[2]);
    assert!(r.report.contains("Odds ratio: 16.24 (") && r.report.contains("with 0.5 added to each cell because of a zero (Haldane-Anscombe correction); without it: infinite"));
    // No event-free group, no correction of the relative risk.
    let r = run("10 0\n5 5");
    assert!(r.odds_ratio.corrected && !r.relative_risk.corrected && r.relative_risk.value == Some(2.0));
}

/// Large counts: the same table with 40-digit log-gamma (mpmath).
#[test]
fn reference_fisher_large() {
    for (t, p) in [
        ("500020000 499980000\n500000000 500000000", 0.371117288592577),
        ("1000000000 3\n999999999 9", 0.145996092541504),
        ("123456 98765432\n123999 98765111", 0.275606467878936),
        ("300 999999700\n240 999999760", 0.0110504702541936),
    ] {
        let got = run(t).fisher_p_value;
        assert!((got / p - 1.0).abs() < 1e-11, "{t}: {got}");
    }
    assert!(run("1000000000 1\n1 1000000000").report.contains("Fisher's exact test: p is below 1e-300"));
}

/// SciPy norm.isf and chi2.isf. Printed tables have 1.960, 2.576, 3.841 and 10.828.
#[test]
fn reference_critical_values() {
    for (confidence, z) in [(50.0, 0.674489750196082), (90.0, 1.644853626951473), (95.0, 1.959963984540054), (99.0, 2.575829303548901), (99.9, 3.290526731491926)] {
        close(stats::z_for(confidence), z);
    }
    assert!((stats::chi_square_p(3.841458820694124) - 0.05).abs() < 1e-14);
    assert!((stats::chi_square_p(10.827566170662733) / 0.001 - 1.0).abs() < 1e-12);
}

// ---- Direction

#[test]
fn swapped_groups_give_the_inverse() {
    let (r, s) = (run("A 20 80\nB 10 90"), run("B 10 90\nA 20 80"));
    close(s.odds_ratio.value.unwrap(), 1.0 / r.odds_ratio.value.unwrap());
    close(s.relative_risk.low.unwrap(), 1.0 / r.relative_risk.high.unwrap());
    assert!(r.report.contains("Relative risk = risk in group 1 (A) ÷ risk in group 2 (B)."));
    assert!(s.report.contains("Relative risk = risk in group 1 (B) ÷ risk in group 2 (A)."));
    assert!(r.report.contains("Number needed to harm, or to treat if the event is wanted: 10 (5.051 to 499.6). That is one event more for every 10 people in group 1 (A)"));
    assert!(s.report.contains("Number needed to treat, or to harm if the event is wanted: 10 (5.051 to 499.6). That is one event fewer"));
    assert!(run("Control 10/100\nTreated 20/100").notes[0].contains("\"Control\" comes first, so it is group 1"));
}

#[test]
fn number_needed_is_not_estimable() {
    for (t, reason) in [("15/100\n10/100", "includes 0"), ("10/100\n10/100", "risks are equal")] {
        let r = run(t);
        assert!(r.number_needed.value.is_none() && r.number_needed.low.is_none());
        assert!(r.report.contains("Number needed to treat or harm: not estimable, ") && r.report.contains(reason));
    }
    // 1 / 0.15 = 6.67 is rounded up.
    assert_eq!(run("30/100\n15/100").number_needed.rounded_up, Some(7));
}

#[test]
fn nobody_or_everybody() {
    let r = run("0/50\n0/70");
    assert!(r.odds_ratio.value.is_none() && r.relative_risk.value.is_none() && r.chi_square.is_none());
    assert_eq!((r.risk_difference.value, r.risk_difference.low, r.fisher_p_value), (Some(0.0), None, 1.0));
    let r = run("5/5\n7/7");
    assert_eq!((r.odds_ratio.value, r.relative_risk.value, r.relative_risk.low), (None, Some(1.0), None));
    let r = run("10/10\n0/15");
    assert_eq!((r.risk_difference.value, r.risk_difference.low, r.number_needed.value), (Some(1.0), None, Some(1.0)));
}

// ---- Accepted forms

#[test]
fn forms() {
    for t in [
        "20/100\n10/100", "Treated 20/100\nControl 10/100", "Treated: 20 of 100\nControl: 10 out of 100", "20 / 100; 10 / 100", "20/100, 10/100", "20/100 10/100",
        "Treated 20/100, Control 10/100", "20/100 vs 10/100", "20 80\n10 90", "Treated,20,80\nControl,10,90", "Treated\t20\t80\nControl\t10\t90\n", "A;20;80\r\nB;10;90",
        "| | Died | Survived |\n|---|:--:|---|\n| A | 20 | 80 |\n| B | 10 | 90 |", "[[20, 80], [10, 90]]", "group,events,total\nA,20,100\nB,10,100", "group,total,events\nA,100,20\nB,100,10",
        "A 20 80 100\nB 10 90 100\nTotal 30 170 200", "20 80 100\n10 90 100\n30 170 200", "total,events,no events\n100,20,80\n100,10,90", "Group 1 20 80\nGroup 2 10 90", "Dose 50: 20 80\nDose 10: 10 90",
        "\u{feff}20\u{a0}80\n10\u{a0}90", "20.0\t80.0\n10.0\t90.0", "Group,n/N\nA,20/100\nB,10/100", "Yes No\n20 80\n10 90",
    ] {
        assert_eq!(counts(&run(t)), USUAL, "{t:?}");
    }
    let r = run("治療: 20/100\n対照: 10/100");
    assert_eq!((r.groups[0].name.as_str(), r.groups[1].name.as_str()), ("治療", "対照"));
    assert!(run("\"Drug A, high\",20,80\n\"Drug A, low\",10,90").report.contains("Group 1 (Drug A, high): 20 events"));
}

#[test]
fn groups_in_columns() {
    for t in [",Treated,Control\nEvent,20,10\nNo event,80,90", "Treated Control\n20 10\n80 90", ",Treated,Control,Total\nDied,20,10,30\nSurvived,80,90,170\nTotal,100,100,200", ",A,B\nEvents,20,10\nTotal,100,100"] {
        assert_eq!(counts(&calculate(t, "columns", 95.0).unwrap()), USUAL, "{t}");
        assert!(error(t).contains("Set groups_in to \"columns\""), "{t}");
    }
    for (t, message) in [("Treated 20 80\nControl 10 90", "Set groups_in to \"rows\""), ("20/100\n10/100", "Set groups_in to \"rows\""), ("20 10\n100 100", "Is it the total of each group")] {
        assert!(calculate(t, "columns", 95.0).unwrap_err().contains(message), "{t}");
    }
}

// ---- Input with two readings; the numbers are those in the notes of this tool.

#[test]
fn two_readings() {
    // 1. Events of total, or events and non-events: the result says which.
    assert!(run("20/80\n10/80").report.starts_with("Table, read as events/total:\n- Group 1: 20 events, 60 non-events, total 80"));
    assert!(run("20 80\n10 90").report.starts_with("Table, read as events and non-events. If the second number is the total of a group, write 20/80:"));
    // 2. The same second number looks like a total.
    let e = error("20 100\n10 100");
    assert!(e.contains("For totals write 20/100 and 10/100"), "{e}");
    assert_eq!(counts(&run("events, no events\n20 100\n10 100")), [(20, 120), (10, 110)]);
    // 3. A third number: a total, or something else.
    assert!(run("20 80 100\n10 90 100").read_as.contains("The third number is the sum of the other two, so it was read as the total"));
    assert!(error("A 20 80 101\nB 10 90 100").contains("20 + 80 is not 101"));
    assert!(error("20 0 20\n30 0 30").contains("not clear which number is the total"));
    // 4. 1,500 as one number or two.
    let r = run("Treated 1,500 8,500\nControl 1,200 8,800");
    assert_eq!(counts(&r), [(1500, 10000), (1200, 10000)]);
    assert!(r.notes[0].contains("\"1,500\" as 1500"));
    for t in ["1,500\n2,300", "Treated 1,500\nControl 1,200", "Group 1, 1,500\nGroup 2, 1,200"] {
        assert!(error(t).contains("one large number or two counts"), "{t}");
    }
    assert!(error("20,180 200\n10,190 200").contains("\"20180 200\" or \"20 180 200\""));
    // 5. 1.500 as 1500 or 1.5.
    assert!(error("1.500 8.500\n1.200 8.800").contains("can mean 1500 or a number with decimals"));
    // 6. A number in a name.
    assert!(error("Group 1 20 21\nGroup 2 10 12").contains("more than one way"));
    assert!(error("Group 1,500/9000\nGroup 2,500/9000").contains("is not clear"));
    assert!(error("Dose 50 20 80\nDose 10 10 90").contains("put a colon after the name"));
    // 7. Four numbers on one line: by group or by outcome.
    assert!(error("20 80 10 90").contains("There are four counts"));
    // 8. Events second.
    assert!(error("Survived,Died\n80,20\n90,10").contains("\"Survived\" comes first"));
    // 9. Cases and controls: only the odds ratio has a meaning.
    assert!(run(",Cases,Controls\nExposed,20,80\nUnexposed,10,90").notes[0].contains("only the odds ratio has a meaning"));
}

#[test]
fn refused() {
    for (t, message) in [
        ("", "The table is empty"), ("   \n", "The table is empty"), ("---|---", "no counts"), ("20 80", "only one line"), ("20%\n10%", "Percentages cannot be used"), ("0.2 0.8\n0.1 0.9", "not a whole count"),
        ("-5 80\n10 90", "negative"), ("120/100\n10/100", "more events than people"), ("0/0\n10/100", "Group 1 has nobody"), ("20 80\n10 90\n5 95", "three groups"), ("A 20 80 100\nB 10 90 100\nTotal 30 170 201", "not the sum"),
        ("Treated 2O 80\nControl 10 90", "\"2O\" is not a count"), ("Treated 20 8O\nA 20 80\nB 10 90", "\"8O\" is not a count"), ("2O,80,100\n1O,90,100", "does not have two counts"), ("about 20 80\n10 90", "does not have two counts"),
        ("20 80 patients\n10 90", "does not have two counts"), ("Treated 20/100 patients\nA 20/100\nB 10/100", "Remove \"patients\""), ("20/100\n10 90", "same way"), ("Died/Survived\n20/100\n10/100", "always means 20 events of 100"),
        ("group,events,percent\nA,20,100\nB,10,100", "Percentages and rates"), ("1000000001 1\n1 1", "at most 1,000,000,000"), ("1e3 5\n10 90", "\"1e3\" is not a count"), ("20:80\n10:90", "does not have two counts"), ("[20, 80, 10, 90]", "must look like [[20, 80], [10, 90]]"),
        ("1/2 20/100\n10/100", "is not clear"), ("1 500 8 500\n1 200 8 800", "1500, not 1,500 or 1 500"), ("a=20 b=80\na=10 b=90", "does not have two counts"),
    ] {
        let e = error(t);
        assert!(e.contains(message), "{t:?}: {e}");
    }
    assert!(error(&"é".repeat(MAX_CHARS + 1)).contains("longer than 2000 characters"));
    for (confidence, message) in [(0.95, "Write 95 for 95%"), (5.0, "from 50 to 99.99"), (100.0, "from 50 to 99.99"), (f64::NAN, "from 50 to 99.99")] {
        assert!(calculate("20/100\n10/100", "rows", confidence).unwrap_err().contains(message));
    }
    assert!(calculate("20/100\n10/100", "left", 95.0).unwrap_err().contains("Use rows or columns"));
}

/// What an error advises must work.
#[test]
fn advice_works() {
    for t in ["Treated: 20, 180\nControl: 10, 190", "Treated: 1500 8500\nControl: 1200 8800", "events, no events\n80, 20\n90, 10", "Treated: 20/100\nControl: 10/100", "events, no events, total\n20 0 20\n30 0 30", "total, events, no events\n100 20 80\n100 10 90", "Group 1: 20 21\nGroup 2: 10 12"] {
        run(t);
    }
    calculate("Events: 20 10\nTotal: 100 100", "columns", 95.0).unwrap();
    calculate("Events: 20 10\nNo events: 100 100", "columns", 95.0).unwrap();
}

/// A rounded number must not lie on the other side of the limit.
#[test]
fn rounding_keeps_the_side() {
    assert_eq!((show(0.99996, 1.0), show(1.00001, 1.0), show(1.0, 1.0)), ("0.99996".into(), "1.00001".into(), "1".into()));
    assert_eq!((show(0.0499996, 0.05), show(0.1 + 0.2, 1.0), show(35450.123, 1.0)), ("0.0499996".into(), "0.3".into(), "35,450".into()));
    assert_eq!((show(3.0592e-7, 0.05), show(-0.1, 0.0)), ("3.059e-7".into(), "-0.1".into()));
}

// ---- Names of lines and columns. The expected risks are the reviewer's: 20/100 against 10/100
// gives OR 2.25, RR 2.0; 20/100 against 10/120 gives OR (20 × 110) ÷ (80 × 10) = 2.75, RR 2.4.

/// Outcomes in the lines and groups in the columns, which is one of the two standard layouts
/// (CDC Epi Info and MedCalc put the exposure in different places).
#[test]
fn transposed_tables() {
    for (a, b) in [
        ("Infected", "Not infected"), ("Infected", "Uninfected"), ("Disease", "No disease"), ("Positive", "Negative"), ("Sick", "Healthy"), ("Relapse", "No relapse"), ("Relapsed", "Relapse-free"),
        ("Cancer", "No cancer"), ("Responders", "Non-responders"), ("Yes", "No"), ("Cured", "Not cured"), ("Stroke", "No stroke"), ("Deaths", "Survivors"), ("Number of events", "No events"),
        ("Improved", "Worse"), ("Pregnant", "Not pregnant"), ("Hospitalised", "Not hospitalised"), ("Success", "Failure"), ("Died", "Lived"), ("Relapsed", "Did not relapse"), ("Wins", "Losses"), ("Infected (n)", "Not infected (n)"), ("Present", "Absent"),
    ] {
        for columns in [",Vaccine,No vaccine", ",Drug A,Drug B", ",Exposed,Unexposed", ",Treatment group,Control group", "Vaccine,Placebo", ",Smokers,Non-smokers"] {
            let t = format!("{columns}\n{a},20,10\n{b},80,90");
            assert!(error(&t).contains("Set groups_in to \"columns\""), "{t}: {}", error(&t));
            let r = calculate(&t, "columns", 95.0).unwrap_or_else(|e| panic!("{t}: {e}"));
            assert_eq!(counts(&r), USUAL, "{t}");
            assert_eq!((r.relative_risk.value, r.number_needed.value), (Some(2.0), Some(10.0)));
            close(r.odds_ratio.value.unwrap(), 2.25);
        }
        // The same names without column names, as the whole first line says nothing.
        error(&format!("{a},20,10\n{b},80,90"));
        // With the total in place of the non-events.
        let t = format!(",Vaccine,No vaccine\n{a},20,10\nTotal,100,100");
        assert!(error(&t).contains("Set groups_in to \"columns\""), "{t}");
        assert_eq!(counts(&calculate(&t, "columns", 95.0).unwrap()), USUAL, "{t}");
        // The right way round.
        assert_eq!(counts(&run(&format!("Group,{a},{b}\nVaccine,20,80\nNo vaccine,10,90"))), USUAL, "{a}");
        assert!(error(&format!("Group,{b},{a}\nVaccine,80,20\nNo vaccine,90,10")).contains("comes first"), "{b}");
    }
    // Groups without other names.
    for t in ["Drug A, Drug B\n20,10\n80,90", "Men, Women\n20,10\n80,90", "Patients, Controls\n20,10\n80,90", "Vaccine No vaccine\n20 10\n80 90"] {
        assert!(error(t).contains("Set groups_in to \"columns\""), "{t}: {}", error(t));
        assert_eq!(counts(&calculate(t, "columns", 95.0).unwrap()), USUAL, "{t}");
    }
    // A name that is in no list: an exposure or an outcome.
    for t in ["Brand X, Brand Y\n20,10\n80,90", "Zoster 20 10\nNo zoster 80 90", ",A,B\nZoster,20,10\nNo zoster,80,90", "Coffee, No coffee\n20,10\n80,90", "Group,Yes,No\nInfected,20,80\nNot infected,10,90", "Group,Cancer,No cancer\nInfected,20,80\nNot infected,10,90"] {
        assert!(error(t).contains("not clear which names are groups") || error(t).contains("Set groups_in to \"columns\""), "{t}: {}", error(t));
    }
    // The other names settle it, and the advice in the error works.
    for t in [
        "Group,Events,No events\nZoster,20,80\nNo zoster,10,90", "Group,Events,Total\nInfected,20,100\nNot infected,10,100", "Group,Died,Survived\nInfected,20,80\nNot infected,10,90", "Zoster: 20/100\nNo zoster: 10/100",
        "Smoker,Cancer,No cancer\nYes,20,80\nNo,10,90", "Test,Disease,No disease\nPositive,20,80\nNegative,10,90", "Group,Zoster,No zoster\nA,20,80\nB,10,90", "High risk 20 80\nLow risk 10 90", "Infected group 20 80\nControl group 10 90",
        "Patients 20 80\nControls 10 90", "Cases 20 80\nControls 10 90",
    ] {
        assert_eq!(counts(&run(t)), USUAL, "{t}");
    }
    assert_eq!(counts(&calculate(",Coffee,No coffee\nZoster,20,10\nNo zoster,80,90", "columns", 95.0).unwrap()), USUAL);
    // No list is complete: unknown names of lines get a note, known groups do not.
    assert!(run("Butter 20 80\nMargarine 10 90").notes[0].contains("were read as the two groups. If they are the two outcomes"));
    assert!(run("Treated 20 80\nUntreated 10 90").notes.is_empty() && run("Butter: 20/100\nMargarine: 10/100").notes.is_empty());
    // Columns are set, but the names show rows.
    for t in ["Group,Infected,Not infected\nVaccine,20,80\nNo vaccine,10,90", "Infected,Not infected\n20,80\n10,90"] {
        assert!(calculate(t, "columns", 95.0).unwrap_err().contains("Set groups_in to \"rows\""), "{t}");
    }
    // Fractions say what is what, but their lines must be groups.
    assert!(error("Event: 20/100\nNo event: 80/90").contains("not two groups"));
    assert!(error("Died: 20/30\nSurvived: 80/170").contains("not two groups"));
    assert!(run("Infected: 20/30\nNot infected: 80/170").notes[0].contains("were read as the two groups"));
    assert!(!run("Group,Deaths/Total\nInfected,20/30\nNot infected,80/170").report.contains("were read as the two groups"));
}

/// Physicians' Health Study as printed the other way round: relative risk 1.82 and odds ratio
/// 1.83 in Agresti (see above), while the lines as groups would give 1.27.
#[test]
fn published_transposed() {
    let t = ",Placebo,Aspirin\nHeart attack,189,104\nNo heart attack,10845,10933";
    assert!(error(t).contains("Set groups_in to \"columns\""));
    let r = calculate(t, "columns", 95.0).unwrap();
    assert_eq!([r.relative_risk.value, r.odds_ratio.value].map(|v| format!("{:.2}", v.unwrap())), ["1.82", "1.83"]);
}

#[test]
fn headings_for_the_total() {
    for total in [
        "Total", "Total N", "N", "n", "N total", "Number of patients", "No. of patients", "No. patients", "No of patients", "At risk", "Number at risk", "Patients at risk", "Denominator", "Patients (n)", "Number", "Total patients", "Total number",
        "Group size", "Group total", "Sample size (n)", "Participants", "Randomised", "Number randomized", "Enrolled", "All", "All patients", "Population", "Overall", "Total (N)", "TOTAL", "Number treated", "Persons", "Tested", "Row total", "Visitors", "Trials",
    ] {
        for events in ["Events", "Deaths", "Number of events", "No. of deaths", "Total events", "Events (n)", "Patients with event", "Cases", "Infected"] {
            let t = format!("Group, {events}, {total}\nA, 20, 100\nB, 10, 120");
            let r = run(&t);
            assert_eq!(counts(&r), [(20, 100), (10, 120)], "{t}");
            close(r.odds_ratio.value.unwrap(), 2.75);
            close(r.relative_risk.value.unwrap(), 2.4);
            assert_eq!(counts(&run(&format!("Group, {total}, {events}\nA, 100, 20\nB, 120, 10"))), [(20, 100), (10, 120)], "{t}");
        }
        // Equal totals, the same in columns, and with the non-events.
        close(run(&format!("Group, Events, {total}\nA, 20, 100\nB, 10, 100")).odds_ratio.value.unwrap(), 2.25);
        assert_eq!(counts(&calculate(&format!(",A,B\nEvents,20,10\n{total},100,120"), "columns", 95.0).unwrap()), [(20, 100), (10, 120)], "{total}");
        assert_eq!(counts(&run(&format!("Group, Events, No events, {total}\nA, 20, 80, 100\nB, 10, 90, 100"))), USUAL, "{total}");
    }
    // Words like "total" and "number" do not make a total of something else.
    for t in ["Group, Total events, Total non-events\nA,20,80\nB,10,90", "Group, Number of cases, Number of non-cases\nA,20,80\nB,10,90", "Group, Number infected, Number not infected\nA,20,80\nB,10,90", "Group, Patients with event, Patients without event\nA,20,80\nB,10,90"] {
        assert_eq!(counts(&run(t)), USUAL, "{t}");
    }
}

#[test]
fn yes_and_no_letters() {
    for t in ["Group, Y, N\nA, 20, 80\nB, 10, 90", "Group, y, n\nA, 20, 80\nB, 10, 90", "Group, N, Y\nA, 80, 20\nB, 90, 10", "Group, Yes, N\nA, 20, 80\nB, 10, 90", "Y N\n20 80\n10 90"] {
        assert!(error(t).contains("N can mean \"no\" or the total number. Write \"yes, no\" or \"events, total\""), "{t}: {}", error(t));
    }
    assert!(error("Group, Y/N\nA, 20/100\nB, 10/100").contains("does not fit"));
    for t in ["Group, P, N\nA, 20, 80\nB, 10, 90", "Group, D, N\nA, 20, 80\nB, 10, 90"] {
        error(t);
    }
    // What the error advises.
    let r = run("Group, Yes, No\nA, 20, 80\nB, 10, 90");
    assert_eq!((r.odds_ratio.value, r.relative_risk.value), (Some(2.25), Some(2.0)));
    assert_eq!(counts(&run("Group, events, total\nA, 20, 80\nB, 10, 90")), [(20, 80), (10, 90)]);
    assert_eq!(counts(&run("Smoker, Died, Survived\nY, 20, 80\nN, 10, 90")), USUAL);
}

#[test]
fn unknown_headings() {
    assert!(error("Group, Absent, Present\nA, 80, 20\nB, 90, 10").contains("\"Absent\" comes first"));
    // Enrolled is the total: 20/100 against 10/100.
    assert_eq!(counts(&run("Group, Enrolled, Relapsed\nA,100,20\nB,100,10")), USUAL);
    for heading in ["Mean, SD", "Events, Person-years", "Events, Person-years at risk", "Deaths, Years", "Mean age, Events", "Event rate, Total", "Events, Risk", "Median, IQR", "Events, Rate"] {
        let e = error(&format!("Group, {heading}\nA, 20, 80\nB, 10, 90"));
        assert!(e.contains("is not a count of people"), "{heading}: {e}");
    }
    for heading in ["Foo, Bar", "Events, Foo", "Foo, No bar", "Stroke, No cancer", "Events, Controls", "Deaths, Cases", "Died, Recovered", "Count, Other", "Event, No", "Yes, Negative"] {
        let e = error(&format!("Group, {heading}\nA, 20, 80\nB, 10, 90"));
        assert!(e.contains("not clear which names"), "{heading}: {e}");
    }
    assert!(error("My study results\n20 80\n10 90").contains("If the first line is only a title, remove it"));
    // An unknown name next to a total can only be the event, and a note says so.
    let r = run("Group, Zoster, Total\nA, 20, 100\nB, 10, 100");
    assert_eq!(counts(&r), USUAL);
    assert!(r.notes[0].contains("\"Zoster\" was read as the number of events, because \"Total\" is the total"));
    assert!(error("Group, Survived, Total\nA, 80, 100\nB, 90, 100").contains("number of people without the event"));
}

#[test]
fn percentages_in_brackets() {
    for t in ["Treated: 20/100 (20%)\nControl: 10/100 (10%)", "20/100 (20.0 %)\n10/100 (10,0%)", "20 of 100 (20%); 10 of 100 (10%)", "A,20/100 (20%)\nB,10/100 (10%)", "A\t20/100 (20％)\nB\t10/100", "20/100 (20%), 10/100 (10%)"] {
        let r = run(t);
        assert_eq!(counts(&r), USUAL, "{t}");
        assert!(r.notes[0].contains("percentages in brackets"), "{t}");
    }
    // 189/11034 = 1.7129%, 104/11037 = 0.9423% (Physicians' Health Study: 1.7% and 0.9%).
    run("Placebo: 189/11,034 (1.7%)\nAspirin: 104/11,037 (0.9%)");
    assert!(error("20/100 (25%)\n10/100 (10%)").contains("25% is not 20/100"));
    for t in ["20 (20%) 100 (100%)\n10 (8%) 120 (100%)", "20 (20%)\n10 (10%)", "20/100 20%\n10/100 10%", "20/100 (95% CI)\n10/100", "20/100 (20%) 5\n10/100 (10%) 5", "20/0 (5%)\n10/100", "(20%)\n10/100", "20/100 (20%"] {
        error(t);
    }
}

#[test]
fn errors_name_the_problem() {
    // Full-width digits are the same digits (Unicode NFKC).
    let r = run("Treated: ２０/１００\nControl： １０／１００");
    assert_eq!((counts(&r), r.groups[1].name.as_str()), (USUAL, "Control"));
    assert!(error("Treated: ٢٠/١٠٠\nControl: 10/100").contains("digit of another script"));
    assert_eq!(counts(&run("Phase Ⅱ: 20/100\nCO²: 10/100")), USUAL);
    for groups_in in ["ROWS", "Rows", " rows "] {
        assert_eq!(counts(&calculate("20/100\n10/100", groups_in, 95.0).unwrap()), USUAL);
    }
    assert!(error("Here is my data:\n20/100\n10/100").contains("has no counts and is not a heading"));
    // Four counts: both ways are possible, and both ways in the error work.
    for t in ["20 80 10 90", "a=20 b=80 c=10 d=90", "a = 20, b = 80, c = 10, d = 90", "a=20\nb=80\nc=10\nd=90", "A: 20; B: 80; C: 10; D: 90"] {
        assert!(error(t).contains("write \"20 80; 10 90\"") && error(t).contains("write \"20 10; 80 90\""), "{t}: {}", error(t));
    }
    assert_eq!((counts(&run("20 80; 10 90")), counts(&run("20 10; 80 90"))), (USUAL, [(20, 30), (80, 170)]));
    for (t, message) in [
        ("Treated: 20/100 (p<0.05)\nControl: 10/100", "Remove \"(p<0.05)\""), ("Treated: 20/100 # from study 2\nControl: 10/100", "Remove \"# from study 2\""), ("20/100 treated\n10/100 control", "such as \"treated: 20/100\""),
        ("Treated = 20/100\nControl = 10/100", "Write \"Treated: 20/100\""), ("Treated - 20/100\nControl - 10/100", "Write \"Treated: 20/100\""),
    ] {
        assert!(error(t).contains(message), "{t}: {}", error(t));
    }
}
