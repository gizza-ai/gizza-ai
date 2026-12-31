use super::*;

fn last(current: &str, final_weight: &str, target: &str) -> Result<Grade, String> {
    calculate(&Input { current, final_weight, target, ..Default::default() })
}
fn need(current: &str, weight: &str, target: &str) -> f64 {
    last(current, weight, target).unwrap_or_else(|e| panic!("{current} {weight} {target}: {e}")).needed.unwrap()
}
fn list(categories: &str, target: &str) -> Result<Grade, String> {
    calculate(&Input { categories, target, ..Default::default() })
}
fn grade(categories: &str) -> f64 {
    list(categories, "").unwrap_or_else(|e| panic!("{categories}: {e}")).current_grade.unwrap()
}
#[track_caller]
fn rejects(result: Result<Grade, String>, message: &str) {
    let e = result.map(|g| g.text).unwrap_err();
    assert!(e.contains(message), "{e}");
}
fn has_note(g: &Grade, note: &str) -> bool {
    g.notes.iter().any(|n| n.contains(note))
}

// ---- Expected values from outside this code ----

// rogerhub.com/final-grade-calculator: the page's own calc_final(), run in Node on
// 2026-12-31. It rounds to the nearest hundredth, this tool rounds up, so that the
// score really reaches the target. The first row is also in the brief, worked by hand.
#[test]
fn rogerhub_needed_on_the_final() {
    for (current, target, weight, rogerhub, up) in [
        ("88", "90", "25", 96.0, 96.0),
        ("69", "71", "20", 79.0, 79.0),
        ("93", "93", "20", 93.0, 93.0),
        ("70", "60", "50", 50.0, 50.0),
        ("89.5", "90", "15", 92.83, 92.84),
        ("72.4", "80", "35", 94.11, 94.12),
        ("50", "80", "10", 350.0, 350.0),
        ("65", "50", "70", 43.57, 43.58),
        ("101.5", "95", "30", 79.83, 79.84),
        ("95", "60", "10", -255.0, -255.0),
        ("83.33", "85", "33.3", 88.35, 88.35),
        ("91", "89.5", "20", 83.5, 83.5),
    ] {
        let needed = need(current, weight, target);
        assert_eq!(needed, up, "{current} {target} {weight}");
        assert!((needed - rogerhub).abs() < 0.0101, "{current} {target} {weight}");
    }
}

// The same page's calc_overall() (grade before, score on the final, weight) and
// calc_points() (a final of 100 points in a course of 500 is 20%).
#[test]
fn rogerhub_overall_grade_and_points() {
    for (score, overall) in [(0, 66.0), (100, 91.0), (96, 90.0)] {
        assert_eq!(grade(&format!("Before, 88, 75; Final, {score}, 25")), overall);
    }
    assert_eq!(grade("Before, 72.4, 65; Final, 81.3, 35"), 75.515); // shown there as 75.52
    let g = last("88", "25", "").unwrap();
    assert_eq!((g.worst_possible, g.best_possible), (66.0, 91.0));
    assert_eq!(last("80", "100/500", "80").unwrap().ungraded_weight_percent, 20.0);
}

// omnicalculator.com/other/final-grade, text example: 65% so far, the final counts
// 70%, 50 to pass. 19.5 points are collected and 43.6 are needed.
#[test]
fn omni_example() {
    let g = last("65%", "0.7", "50").unwrap();
    assert_eq!(g.worst_possible, 19.5);
    assert_eq!(g.needed, Some(43.58));
    assert!(g.calculation[0].ends_with("≈ 43.5714"), "{:?}", g.calculation);
}

// miniwebtool.com weighted grade calculator, text example: 85.9.
// rapidtables.com weighted average example: 90 at 20%, 75 at 30%, 82 at 50% is 81.5.
#[test]
fn published_weighted_grades() {
    assert_eq!(grade("Homework, 88, 20%\nQuizzes, 92, 15%\nMidterm, 78, 25%\nFinal Exam, 85, 30%\nParticipation, 95, 10%"), 85.9);
    assert_eq!(grade("90, 20%; 75, 30%; 82, 50%"), 81.5);
}

// Python 3 fractions.Fraction: s = F("87.3")*20 + F("91.25")*15 + F(41,48)*100*25, then
// s/60, s/100, s/100 + 40 and (8500 - s)/40.
#[test]
fn python_fractions() {
    let g = list("HW, 87.3, 20\nLab, 91.25, 15\nMidterm, 41/48, 25\nFinal, -, 40", "85").unwrap();
    assert_eq!((g.current_grade, g.worst_possible, g.best_possible), (Some(87.5028), 52.5017, 92.5017));
    assert_eq!(g.needed, Some(81.25)); // 81.24583...
}

// By hand: 180/200 and 85/100 are 265 of 300 points; 90% of 400 is 360, so 95 more.
#[test]
fn points_course_by_hand() {
    for g in [
        list("HW 180/200; Midterm 85/100; Final -/100", "90").unwrap(),
        calculate(&Input { categories: "HW 180/200; Midterm 85/100", target: "90", weights_total: "400", ..Default::default() }).unwrap(),
    ] {
        assert_eq!((g.current_grade, g.needed, g.needed_points), (Some(88.3333), Some(95.0), Some(95.0)));
        assert_eq!((g.worst_possible, g.best_possible), (66.25, 91.25));
        assert!(has_note(&g, "counts by its points possible"));
    }
    // 96% of 80 points is 76.8.
    let g = calculate(&Input { current: "88", final_weight: "25", target: "90", final_points: "80", ..Default::default() }).unwrap();
    assert_eq!(g.needed_points, Some(76.8));
    assert!(g.text.contains("76.8 of 80 points, so 77 if only whole points are given"));
}

// ---- Behaviour ----

#[test]
fn status_and_message() {
    let g = last("50", "10", "80").unwrap();
    assert_eq!(g.status, Some(Status::NotReachable));
    assert_eq!(g.text, "You would need 350% on the final to finish with 80%. That is more than 100%, so it is not reachable without extra credit. With 100% you finish with 55%.");
    let g = last("95", "10", "60").unwrap();
    assert_eq!(g.status, Some(Status::AlreadyReached));
    assert_eq!(g.text, "You already have your target of 60%. Even with 0% on the final you finish with 85.5%.");
    assert_eq!(last("0", "50", "50").unwrap().status, Some(Status::Reachable)); // exactly 100
    assert_eq!(last("80", "50", "40").unwrap().status, Some(Status::AlreadyReached)); // exactly 0
    let all = "HW, 90, 40; Exam, 80, 60";
    let g = list(all, "85").unwrap();
    assert_eq!((g.status, g.needed, g.what_if.len()), (Some(Status::Missed), None, 0));
    assert!(g.text.ends_with("the target of 85% is missed by 1 percentage point."), "{}", g.text);
    assert_eq!(list(all, "84").unwrap().status, Some(Status::Reached));
    assert_eq!(list(all, "").unwrap().status, None);
}

#[test]
fn nothing_graded_and_everything_graded() {
    let g = list("Homework, -, 50; Exam, -, 50", "85").unwrap();
    assert_eq!((g.current_grade, g.worst_possible, g.best_possible, g.needed), (None, 0.0, 100.0, Some(85.0)));
    assert!(g.text.contains("an average of at least 85%"));
    assert_eq!(last("88", "100", "90").unwrap().needed, Some(90.0));
}

// 0.1 + 0.2 style noise, and a grade that only almost reaches the target.
#[test]
fn no_rounding_noise() {
    assert_eq!(need("70.1", "0.3", "70.1"), 70.1);
    let g = list("A, 89.996, 100%", "90").unwrap();
    assert_eq!(g.status, Some(Status::Missed));
    assert!(g.text.starts_with("Your course grade is 89.996%."), "{}", g.text);
    assert!(g.report().contains("Current grade: 89.996%"));
    let g = calculate(&Input { current: "4.333", final_weight: "50", target: "4.333", max_grade: "4.333", ..Default::default() }).unwrap();
    assert_eq!((g.needed, g.status), (Some(4.333), Some(Status::Reachable)));
}

// 49.65 × 0.8001 + 100 × 0.1999 = 59.714965: rounded once, not by way of 59.715.
#[test]
fn page_rounds_once() {
    let g = last("49.65", "19.99", "95").unwrap();
    assert!(g.text.contains("you finish with 59.71%"));
    assert!(g.report().contains("Best still possible: 59.71%") && g.report().contains("100% → 59.71%"), "{}", g.report());
}

#[test]
fn list_wins_over_current_grade() {
    let g = calculate(&Input { current: "50", final_weight: "20", categories: "HW, 90, 40; Exam, 80, 60", ..Default::default() }).unwrap();
    assert_eq!(g.current_grade, Some(84.0));
    assert!(has_note(&g, "were ignored"));
}

#[test]
fn weights_that_do_not_add_up() {
    let g = list("Homework, 92, 20; Midterm, 78, 30", "85").unwrap();
    assert_eq!((g.current_grade, g.needed, g.ungraded_weight_percent), (Some(83.6), Some(86.4), 50.0));
    assert!(has_note(&g, "add up to 50%, not 100%. The other 50% was treated as not graded yet"));
    let g = list("A, 90, 33.3; B, 80, 33.3; C, 70, 33.3", "").unwrap();
    assert_eq!((g.current_grade, g.ungraded_weight_percent), (Some(80.0), 0.0));
    assert!(has_note(&g, "close enough"));
    rejects(list("HW, 90, 60; Exam, 80, 50", ""), "add up to 110%, more than 100%. Correct them. If they are points or shares, set weights_total to 110.");
    rejects(list("HW, 90, 60%; Exam, 80, 50%", ""), "If one is extra credit");
    rejects(list("HW, 90, 0", ""), "All weights are 0");
    let total = |categories, weights_total| calculate(&Input { categories, weights_total, ..Default::default() });
    assert_eq!(total("HW, 90, 200; Exam, 80, 300", "500").unwrap().current_grade, Some(84.0));
    assert_eq!(total("A, 90, 3; B, 80, 4; C, 70, 3", "10").unwrap().current_grade, Some(80.0));
    rejects(total("HW, 90, 20%; Exam, 80, 30%", "50"), "without a % sign");
    rejects(total("HW, 45/50; Exam, 80/100", "120"), "add up to 150, more than weights_total (120)");
}

#[test]
fn other_scales() {
    let on = |current, target, max_grade| calculate(&Input { current, final_weight: "40", target, max_grade, ..Default::default() });
    // 0.6 × 7.5 + 0.4 × 8.75 = 8, by hand.
    let g = on("7.5", "8", "10").unwrap();
    assert_eq!((g.needed, g.best_possible), (Some(8.75), 8.5));
    assert!(g.text.contains("at least 8.75 on the final to finish with 8 (highest grade: 10)"));
    let g = on("45/50", "9", "10").unwrap();
    assert_eq!(g.needed, Some(9.0));
    assert!(has_note(&g, "45/50 is 9 of 10"));
    assert_eq!(on("0.5", "80", "100").unwrap().current_grade, Some(0.5));
    rejects(on("25", "9", "10"), "more than twice the highest grade, 10");
    rejects(on("7", "9", "0"), "max_grade must be a number from 1 to 1000");
    rejects(on("7", "9", "1001"), "max_grade must be a number from 1 to 1000");
}

// ---- Input that can be read in two ways ----

#[test]
fn ambiguous_numbers() {
    // 0.25 is 25% or 0.25%
    assert!(has_note(&last("88", "0.25", "90").unwrap(), "0.25 was read as 25%"));
    let g = last("88", "0.25%", "90").unwrap();
    assert_eq!(g.ungraded_weight_percent, 0.25);
    assert!(has_note(&g, "less than 1%"));
    // 1 is 1% or everything
    rejects(last("88", "1", "90"), "1 can be 1% or the whole grade");
    // parts of 1, or percent
    let g = last("0.88", "0.25", "0.9").unwrap();
    assert_eq!(g.needed, Some(96.0));
    assert!(has_note(&g, "0.88 is 88%"));
    rejects(last("0.9", "20", "90"), "0.9 can be 0.9% or 90%");
    rejects(last("1", "20", "1"), "1% or 100%");
    // a percentage, or a scale up to 10
    rejects(last("7.5", "40", "8"), "Set max_grade");
    assert!(has_note(&last("7.5", "40", "80").unwrap(), "7.5 was read as 7.5%"));
    assert_eq!(need("7.5%", "40", "8%"), 8.75);
    // points, or a percentage
    rejects(last("352", "20", "90"), "Write points with the points possible, like 45/50");
    rejects(last("352 points", "20", "90"), "needs the points possible too");
    rejects(last("50/20", "20", "90"), "Write the points earned first");
    // a decimal comma, or thousands
    let g = last("87,5", "20", "87,5").unwrap();
    assert_eq!(g.needed, Some(87.5));
    assert!(has_note(&g, "\"87,5\" was read as 87.5"));
    rejects(last("87,125", "20", "90"), "could be 87125 or 87.125");
    let g = last("950/1,000", "20", "95").unwrap();
    assert_eq!(g.needed, Some(95.0));
    assert!(has_note(&g, "\"1,000\" was read as 1000"));
    // letters
    rejects(last("88", "20", "A-"), "\"A-\" is a letter grade");
    rejects(list("HW, B+, 30", ""), "\"B+\" is a letter grade");
}

#[test]
fn ambiguous_lines() {
    // "Exam 1" without a weight, or the score 1
    rejects(list("Exam 1 90", ""), "can be read in two ways: a category called \"Exam 1\"");
    rejects(list("Exam 1, 90", ""), "can be read in two ways");
    rejects(list("Category Score Weight\nExam 1 90", ""), "can be read in two ways");
    assert_eq!(grade("Exam 1 90 30\nExam 2 80 70"), 83.0);
    // a dash before the score, or no score
    rejects(list("Homework - 92%", ""), "92% is the score, or the weight of something not graded yet");
    // score and weight, or a decimal comma
    let g = list("Homework 87,30", "").unwrap();
    assert_eq!((g.current_grade, g.graded_weight_percent), (Some(87.0), 30.0));
    assert!(has_note(&g, "read as the score 87 and the weight 30"));
    assert_eq!(grade("Homework,87,30\nExam,90,70"), 89.1);
    rejects(list("Homework, 87,5", ""), "is the comma without a space a decimal comma?");
    let g = list("Homework, 87,5, 30\nExam, 90, 70", "").unwrap();
    assert_eq!(g.current_grade, Some(89.25));
    assert!(has_note(&g, "\"87,5\" was read as 87.5"));
    // which number is the weight
    rejects(list("Homework, 30, 92; Exam, 70, 80", ""), "The first numbers add up to 100, as weights do");
    rejects(list("Homework, 30%, 92", ""), "The first numbers look like weights");
    rejects(list("HW, 30, 45/50; Exam, 70, 80/100", ""), "Points like 45/50 come second");
    rejects(list("HW, 30, -; Exam, -, 70", ""), "not in the same order in every line");
    let g = list("Homework, 30, 92; Final, 70, -", "").unwrap();
    assert_eq!((g.current_grade, g.graded_weight_percent), (Some(92.0), 30.0));
    assert!(has_note(&g, "the weight, then the score"));
    assert_eq!(grade("Name, Weight, Score\nHomework, 30, 92\nExam, 70, 80"), 83.6);
    // percent or shares
    rejects(list("A, 90, 1; B, 80, 2; C, 70, 2", ""), "set weights_total to 5");
    rejects(list("A, 90, 1; B, 80, 1", ""), "equal shares");
    rejects(list("A, 90, 0.4; B, 80, 30", ""), "0.4% or 40%");
    assert!(has_note(&list("A, 90, 0.4; B, 80, 0.6", "").unwrap(), "parts of 1"));
    // zero, or not graded
    rejects(list("HW, missing, 40", ""), "Write 0 if it counts as zero, - if it is not graded yet");
    rejects(list("HW, 90, 40; Total, 90, 100", ""), "looks like a line with the total");
}

#[test]
fn ways_to_write_the_list() {
    for text in [
        "Homework, 92, 20%\nMidterm, 78, 30%\nFinal, -, 50%",
        "Homework,92,20\r\nMidterm,78,30\r\nFinal,,50",
        "Homework 92 20; Midterm 78 30; Final not graded yet 50",
        "Homework (20%): 92\nMidterm (30%): 78\nFinal (50%): -",
        "- Homework: 92, 20%\n- Midterm: 78, 30%\n- Final: n/a, 50%",
        "Category\tScore\tWeight\nHomework\t92\t20\nMidterm\t78\t30\nFinal\t\t50",
        "| Name | Weight | Score |\n|---|---|---|\n| Homework | 20 | 92 |\n| Midterm | 30 | 78 |\n| Final | 50 | - |",
        "Name,Score,Max,Weight\nHomework,46,50,20\nMidterm,39,50,30\nFinal,,80,50",
        "Homework 46/50 20\\nMidterm, 39 out of 50, 30\\nFinal, TBD, 50",
    ] {
        let g = list(text, "85").unwrap_or_else(|e| panic!("{text}: {e}"));
        // By hand: 92 × 0.2 + 78 × 0.3 = 41.8, and (85 − 41.8) ÷ 0.5 = 86.4.
        assert_eq!((g.needed, g.worst_possible, g.best_possible), (Some(86.4), 41.8, 91.8), "{text}");
        assert_eq!(g.categories.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Homework", "Midterm", "Final"], "{text}");
    }
    let g = list("\"Essay, final\", 90, 30%; Прáctica 😀, 80, 70%", "").unwrap();
    assert_eq!((g.categories[0].name.as_str(), g.categories[1].name.as_str()), ("Essay, final", "Прáctica 😀"));
}

#[test]
fn unusable_input() {
    rejects(last("", "25", "90"), "Enter the current grade");
    rejects(last("88", "", "90"), "Enter how much the final counts");
    rejects(last("-5", "25", "90"), "is negative");
    rejects(last("88", "0", "90"), "cannot change your grade");
    rejects(last("88", "120", "90"), "more than 100% of the grade");
    rejects(last("88", "-10", "90"), "is negative");
    rejects(last("88", "25", "88 90"), "not a number I can read");
    rejects(last("1e2", "25", "90"), "not a number I can read");
    rejects(last("٨٨", "25", "90"), "not a number I can read");
    rejects(last("45/0", "25", "90"), "0 possible points");
    rejects(last(&"9".repeat(5000), "25", "90"), "too long");
    for (text, message) in [
        ("HW, 90", "needs both a score and a weight"),
        ("HW, 45, 50, 10", "has 3 numbers"),
        ("HW 90 30 Quiz 70 10", "too many numbers"),
        ("HW 90 30%, Quiz 70 70%", "Put each category on its own line or a semicolon between them"),
        ("[[\"HW\", 90, 30]]", "not JSON"),
        ("HW;90;30", "A semicolon ends a category"),
        ("HW, 90, -20", "is negative"),
        ("Name, Score, Weight", "only a header line"),
        ("Name, Colour, Weight\nHW, 90, 30", "column \"Colour\""),
        ("é😀\u{301}\u{202e} (ß%) \"", "needs both"),
    ] {
        rejects(list(text, ""), message);
    }
    let points = |categories, final_points| calculate(&Input { categories, final_points, target: "80", ..Default::default() });
    rejects(points("HW, 92, 20; Lab, -, 20", "50"), "there are 2");
    rejects(points("HW, 92, 20; Final, -/60, 80", "50"), "has 60 points possible");
}

#[test]
fn limits() {
    let rows = |n: usize| vec!["HW, 90, 0.5%"; n].join("\n");
    assert_eq!(grade(&rows(MAX_ROWS)), 90.0);
    rejects(list(&rows(MAX_ROWS + 1), ""), "more than the limit of 200");
    rejects(list(&"é".repeat(MAX_CHARS + 1), ""), "longer than 20000 characters");
    // Rejected, but only after reading all of it.
    rejects(list(&"a ".repeat(MAX_CHARS / 2), ""), "needs both a score and a weight");
    rejects(list(&"(".repeat(MAX_CHARS), ""), "needs both a score and a weight");
}

/// The longest numbers that are accepted, in the most rows, each with its own denominator.
fn long_fractions(row: impl Fn(String, String, String) -> String) -> String {
    let long = |n: u64| format!("{}.{:09}", n / 1_000_000_000, n % 1_000_000_000);
    let e = |n: u32| 10u64.pow(n);
    (0..MAX_ROWS as u64).map(|i| row(long(8 * e(17) + 1 + i * (e(15) + 2)), long(e(18) - 1 - 2 * i), format!("0.4{i:08}%"))).collect()
}

// These took 12 seconds in the CLI. Expected values: Python 3 fractions.Fraction, with
// s = sum of got/max × 100 × weight: s/graded, s/100, s/100 + left and (9000 − s)/left.
#[test]
fn slowest_fractions() {
    for text in [
        long_fractions(|got, max, weight| format!("Q,{got}/{max},{weight}\n")),
        format!("Name,Score,Max,Weight\n{}", long_fractions(|got, max, weight| format!("Q,{got},{max},{weight}\n"))),
    ] {
        let g = list(&text, "90").unwrap();
        assert_eq!((g.graded_weight_percent, g.current_grade), (80.0, Some(89.95)));
        assert_eq!((g.worst_possible, g.best_possible, g.needed), (71.96, 91.96, Some(90.2)));
    }
    // Without weights: 100 × sum of points earned / sum of points possible.
    assert_eq!(grade(&long_fractions(|got, max, _| format!("Q {got}/{max}\n"))), 89.95);
}

// Compared with the slow way on the same computer, so that a slow computer does not matter.
#[test]
fn faster_than_adding_one_by_one() {
    let start = std::time::Instant::now();
    list(&long_fractions(|got, max, weight| format!("Q,{got}/{max},{weight}\n")), "90").unwrap();
    let whole = start.elapsed();
    let terms: Vec<Q> = long_fractions(|got, max, weight| format!("{got}/{max} {weight}\n"))
        .lines()
        .map(|l| l.split(' ').map(|v| value(v, "", &mut Vec::new()).unwrap().q).product())
        .collect();
    let start = std::time::Instant::now();
    let one_by_one = terms.iter().fold(Q::zero(), |a, b| a + b);
    let slow = start.elapsed();
    assert!(whole < slow, "{whole:?}, adding one by one {slow:?}");
    assert_eq!(sum(&terms), one_by_one);
}

// A name may be as long as the whole text. By hand: 90 × 100% = 90, the target.
#[test]
fn slowest_names() {
    for (start, unit, end) in [("x 1", "/ 1", ", 90, 100%"), ("x 1", " %", ", 90, 100%"), ("x ", "(1)", ", 90, 100%"), ("", "a ", "90 100%")] {
        let text = format!("{start}{}{end}", unit.repeat((MAX_CHARS - start.len() - end.len()) / unit.len()));
        let g = list(&text, "90").unwrap_or_else(|e| panic!("{unit}: {e}"));
        assert_eq!((g.current_grade, g.status), (Some(90.0), Some(Status::Reached)), "{unit}");
    }
}

// Expected values: Python 3 decimal, quantize with ROUND_HALF_UP and ROUND_CEILING.
#[test]
fn rounding() {
    let q = |n: i32, d: u32| Q::new(n.into(), d.into());
    for (n, d, places, nearest, up) in [
        (557, 6, 2, "92.83", "92.84"),
        (1, 8, 2, "0.13", "0.13"),
        (-1, 8, 2, "-0.13", "-0.12"),
        (-1, 1000, 2, "0", "0"),
        (1, 1000, 2, "0", "0.01"),
        (199, 2, 0, "100", "100"),
        (-255, 1, 2, "-255", "-255"),
        (0, 7, 2, "0", "0"),
    ] {
        assert_eq!((decimal(&q(n, d), places, Round::Nearest).as_str(), decimal(&q(n, d), places, Round::Up).as_str()), (nearest, up), "{n}/{d}");
    }
    assert!(exact(&q(-1, 8), 3) && !exact(&q(-1, 8), 2) && exact(&q(0, 7), 0));
}
