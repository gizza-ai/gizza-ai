use super::*;

fn test(prior: &str, sens: &str, spec: &str) -> Input<'static> {
    let own = |s: &str| -> &'static str { Box::leak(s.to_string().into_boxed_str()) };
    Input { prior: own(prior), sensitivity: own(sens), specificity: own(spec), ..Default::default() }
}

fn both(i: &Input) -> (f64, f64) {
    match calculate(i).unwrap_or_else(|e| panic!("{e}")).details {
        Details::Test { posterior_if_positive, posterior_if_negative, .. } => (posterior_if_positive.unwrap(), posterior_if_negative.unwrap()),
        d => panic!("{d:?}"),
    }
}

fn posterior(prior: &str, lr: &str) -> f64 {
    match calculate(&Input { prior, likelihood_ratio: lr, ..Default::default() }).unwrap_or_else(|e| panic!("{lr}: {e}")).details {
        Details::Odds { posterior, .. } => posterior,
        d => panic!("{d:?}"),
    }
}

fn list(text: &str) -> Result<(Vec<f64>, f64, Vec<String>), String> {
    let a = calculate(&Input { hypotheses: text, ..Default::default() })?;
    match a.details {
        Details::Hypotheses { hypotheses, probability_of_evidence, .. } => Ok((hypotheses.iter().map(|h| h.posterior).collect(), probability_of_evidence, a.notes)),
        d => panic!("{d:?}"),
    }
}

fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} is not {b}");
}

/// yudkowsky.net/rational/bayes, the mammography problem: 1%, 80%, 9.6% give 7.8% after a
/// positive and 0.22% after a negative result; of 10,000 women the groups are 80, 20, 950, 8950.
#[test]
fn mammography() {
    let i = Input { prior: "1%", sensitivity: "80%", false_positive_rate: "9.6%", ..Default::default() };
    let (pos, neg) = both(&i);
    near(pos, 0.078, 0.0005);
    near(neg, 0.0022, 0.00005);
    let a = calculate(&i).unwrap();
    match &a.details {
        Details::Test { natural_frequencies: f, .. } => assert_eq!((f.people, f.true_positives, f.false_negatives, f.false_positives, f.true_negatives), (10000.0, 80.0, 20.0, 950.0, 8950.0)),
        d => panic!("{d:?}"),
    }
    assert_eq!(
        a.report(),
        "After a positive test: 7.764% (about 1 in 13)\nAfter a negative test: 0.223% (about 1 in 448)\n\nRead as: prior 1%, sensitivity 80%, specificity 90.4% (false positive rate 9.6%)\n\n10,000 people\n├─ 100 have the condition (1%)\n│  ├─ 80 test positive (80%)\n│  └─ 20 test negative (20%)\n└─ 9,900 do not (99%)\n   ├─ 950 test positive (9.6%)\n   └─ 8,950 test negative (90.4%)\n\nOf the 1,030 who test positive, 80 have the condition.\nOf the 8,970 who test negative, 20 have the condition.\n\nLikelihood ratio of a positive result: 8.333\nLikelihood ratio of a negative result: 0.2212"
    );
}

/// Wikipedia, "Bayes' theorem", revision 1157496542 (2023): cannabis test, 45/235 = 19%, 50/240 = 21%,
/// 45/92 = 49%. The current revision (oldid 1381079899): 0.3%, 99%, 99% give 23%.
#[test]
fn drug_test() {
    near(both(&test("5%", "90%", "80%")).0, 45.0 / 235.0, 1e-11);
    near(both(&test("5%", "100%", "80%")).0, 0.21, 0.005);
    near(both(&test("5%", "90%", "95%")).0, 0.49, 0.005);
    near(both(&test("0.3%", "0.99", "0.99")).0, 0.23, 0.005);
}

/// gigacalculator.com, Bayes' theorem calculator, worked examples.
#[test]
fn gigacalculator() {
    let (pos, neg) = both(&test("3.51%", "91.8%", "83.2%"));
    near(pos, 0.1658, 0.00005);
    near(neg, 0.003572, 0.0000005);
    near(both(&test("0.089%", "92%", "94%")).0, 0.0135, 0.00005);
    near(both(&test("0.351%", "92%", "94%")).0, 0.0512, 0.00005);
    near(both(&test("30%", "99.5%", "99%")).0, 0.9771, 0.00005);
    near(both(&test("30%", "99.5%", "80%")).0, 0.6807, 0.00005);
}

/// Wikipedia, "Base rate fallacy": 1 in 1000 drunk drivers, 100% detected, 5% false alarms: 1.9627%.
/// "Likelihood ratios in diagnostic testing": LR+ 7.4 and LR- 0.37 for 67% and 91%.
#[test]
fn wikipedia_screening() {
    near(both(&Input { prior: "1 in 1000", sensitivity: "100%", false_positive_rate: "5%", ..Default::default() }).0, 0.019627, 5e-7);
    match calculate(&test("1.48%", "67%", "91%")).unwrap().details {
        Details::Test { likelihood_ratio_positive, likelihood_ratio_negative, posterior_if_positive, .. } => {
            near(likelihood_ratio_positive.unwrap(), 7.4, 0.05);
            near(likelihood_ratio_negative.unwrap(), 0.37, 0.01);
            near(posterior_if_positive.unwrap(), 0.10, 0.005);
        }
        d => panic!("{d:?}"),
    }
}

/// Computed with Python 3 fractions.Fraction from random inputs: after a positive, after a negative.
#[test]
fn exact_fractions() {
    for (a, b, c, pos, neg) in [
        ("88.66%", "53.91%", "41.95%", 0.87894568899487, 0.8957239070730534),
        ("39.12%", "31.21%", "81.78%", 0.5239685639941621, 0.35086362787227965),
        ("21.56%", "88.61%", "26.56%", 0.24904384856486425, 0.10544236790141141),
        ("37.84%", "70.83%", "79.36%", 0.6762752909928912, 0.182843708326503),
        ("33.59%", "57.83%", "6.06%", 0.2374397069643169, 0.7787471118400114),
        ("83.18%", "75.54%", "10.18%", 0.8061668399752554, 0.9223742892861508),
        ("84.36%", "0.06%", "11.41%", 0.003639843602357873, 0.979272354554982),
    ] {
        let r = both(&test(a, b, c));
        near(r.0, pos, 1e-11);
        near(r.1, neg, 1e-11);
    }
    let (p, e, _) = list("a, 12%, 1/1000\nb, 23%, 47%\nc, 30%, 2/7\nd, 35%, 90%").unwrap();
    for (x, y) in p.iter().zip([0.00023578682625317892, 0.21240463264973866, 0.1684191616094135, 0.6189404189145946]) {
        near(*x, y, 1e-11);
    }
    near(e, 0.5089342857142857, 1e-11);
}

/// medcalc.org: 20% and LR 9.5 give about 70%. Wikipedia, "Likelihood ratios": 40% and LR 2 give 57%.
/// BMJ 2004;329:168: LR 20.43 at odds 0.11 gives 69%.
#[test]
fn likelihood_ratios() {
    near(posterior("20%", "9.5"), 0.70, 0.005);
    near(posterior("40%", "2.0"), 0.57, 0.005);
    near(posterior("10%", "20.43"), 0.69, 0.005);
    // Three tests in a row, exact fractions as above.
    near(posterior("1%", "25:3; 18:1; 7:2"), 0.8413461538461539, 1e-11);
}

/// Wikipedia, "Bayes' theorem": defective items of three machines (revision 1157496542), 5/24 and 2.4%;
/// three kinds of coins (oldid 1381079899), 0.62 and 32%.
/// Allen Downey, Bite Size Bayes, notebook 4: five bowls (0, 0.1, 0.2, 0.3, 0.4) and M&Ms (0.740741).
#[test]
fn several_hypotheses() {
    let (p, e, _) = list("A, 20%, 5%\nB, 30%, 3%\nC, 50%, 1%").unwrap();
    near(p[2], 5.0 / 24.0, 1e-11);
    near(e, 0.024, 1e-12);
    let (p, e, _) = list("fair\t2/5\t0.5\nbiased\t2/5\t0.6\nvery biased\t1/5\t0.9").unwrap();
    near(p[0], 0.32, 0.005);
    near(e, 0.62, 1e-12);
    let (p, _, notes) = list("Bowl 0, 1/5, 0\nBowl 1, 1/5, 0.25\nBowl 2, 1/5, 0.5\nBowl 3, 1/5, 0.75\nBowl 4, 1/5, 1").unwrap();
    for (n, x) in p.iter().enumerate() {
        near(*x, n as f64 / 10.0, 1e-11);
    }
    assert!(notes[0].contains("1 was read as 100%"), "{notes:?}");
    near(list("1994, 0.5, 0.04; 1996, 0.5, 0.014").unwrap().0[0], 0.740741, 5e-7);
}

/// 0.8, 80% and 4/5 are the same; expected values as in `drug_test` and `mammography`.
#[test]
fn ways_to_write_a_probability() {
    for prior in ["5%", "5 %", "0.05", ".05", "5e-2", "1/20", "1 in 20", "1 out of 20", "50 per 1,000", "50‰", "5 percent", "5 per cent", "5％", "odds 1:19", "1:19 odds", "odds of 1 to 19", "19:1 against", "1:19 in favour", "0,05", "5,0%", "\u{a0}5\u{202f}%"] {
        near(both(&test(prior, "90%", "80%")).0, 45.0 / 235.0, 1e-11);
    }
}

fn error(i: &Input) -> String {
    match calculate(i) {
        Err(e) => e,
        Ok(a) => panic!("no error: {}", a.report()),
    }
}

#[test]
fn ambiguous_input_is_rejected() {
    for (prior, message) in [
        ("5", "has no percent sign. Write 5%"),
        ("1", "can mean 1% or 100%"),
        ("1.0", "can mean 1% or 100%"),
        ("1:4", "Write \"1 in 4\" for 1 out of every 4, or \"odds 1:4\""),
        ("1 to 4", "can mean two things"),
        ("1,234%", "could be 1234 or 1.234"),
        ("1 in 1.000", "could be 1000 or 1.000"),
        ("5-10%", "looks like a range"),
        ("5–10%", "looks like a range"),
        ("<1%", "not one exact value"),
        ("odds 4", "Write odds as two numbers"),
        ("1.000,5%", "not a clear number"),
    ] {
        let e = error(&test(prior, "80%", "90%"));
        assert!(e.contains(message), "{prior}: {e}");
    }
    for (lr, message) in [("1,500", "could be 1500 or 1.500"), ("50%", "is a percentage")] {
        let e = error(&Input { prior: "5%", likelihood_ratio: lr, ..Default::default() });
        assert!(e.contains(message), "{lr}: {e}");
    }
    for (text, message) in [
        ("A, 0.5, 5%\nB, 50%, 1%", "some priors have a percent sign and this one does not"),
        ("A, 50%, 5%\nB, 50%, 0.5", "Hypothesis 2, likelihood: some likelihoods"),
        ("A, 50%, 1\nB, 50%, 0", "Hypothesis 1, likelihood: \"1\" can mean 1% or 100%"),
        ("A, 0,5, 0,1\nB, 0,5, 0,2", "decimal commas"),
        ("A, 40%, 5%\nB, 50%, 1%", "add up to 90%, not 100%"),
        ("A, 60%, 5%\nB, 50%, 1%", "add up to 110%"),
        ("A, 20, 5\nB, 80, 1", "has no percent sign. Write 20%"),
    ] {
        let e = list(text).unwrap_err();
        assert!(e.contains(message), "{text}: {e}");
    }
}

#[test]
fn none_is_empty() {
    let i = Input { likelihood_ratio: "none", hypotheses: "None", results: " none ", ..test("5%", "90%", "80%") };
    near(both(&i).0, 45.0 / 235.0, 1e-11);
}

#[test]
fn chosen_reading_is_noted() {
    let notes = |i: &Input| calculate(i).unwrap().notes.join(" ");
    assert!(notes(&test("0.5", "80%", "90%")).contains("read as 50%. If you meant 0.5%"));
    assert!(!notes(&test("0.5", "0.8", "0.9")).contains("percent"));
    assert!(notes(&test("2,5%", "80%", "90%")).contains("\"2,5\" was read as 2.5"));
    assert!(notes(&test("1 in 1,000", "80%", "90%")).contains("\"1,000\" was read as 1000"));
    assert!(notes(&test("odds 4:1", "80%", "90%")).contains("odds in favour, 80%"));
    assert!(!notes(&test("4:1 against", "80%", "90%")).contains("odds"));
    // Specificity typed as the false positive rate, and the other way round.
    assert!(notes(&test("1%", "80%", "9.6%")).contains("swapped"));
    assert!(notes(&Input { prior: "1%", sensitivity: "99%", false_positive_rate: "95%", ..Default::default() }).contains("swapped"));
    let (_, _, n) = list("A; 0,5; 0,1\nB; 0,5; 0,2").unwrap();
    assert!(n[0].contains("decimal comma"), "{n:?}");
}

#[test]
fn priors_are_scaled_only_on_request() {
    let text = "A, 40%, 5%\nB, 50%, 1%";
    let a = calculate(&Input { hypotheses: text, normalize: true, ..Default::default() }).unwrap();
    assert!(a.notes[0].contains("added up to 90%"), "{:?}", a.notes);
    match a.details {
        // By hand: 40 x 5 against 50 x 1.
        Details::Hypotheses { hypotheses, .. } => near(hypotheses[0].posterior, 0.8, 1e-11),
        d => panic!("{d:?}"),
    }
    // Rounded thirds are accepted, with a note.
    let (p, _, notes) = list("A, 33.3%, 50%\nB, 33.3%, 0%\nC, 33.3%, 100%").unwrap();
    near(p[2], 2.0 / 3.0, 1e-11);
    assert!(notes[0].contains("99.9%"));
}

/// Exact fractions as above: + + - + from 1%, 80%, 9.6%.
#[test]
fn results_in_a_row() {
    let i = Input { prior: "1%", sensitivity: "80%", false_positive_rate: "9.6%", results: "++-+", ..Default::default() };
    let a = calculate(&i).unwrap();
    assert!(a.answer.starts_with("After 3 positive and 1 negative: 56.39%"), "{}", a.answer);
    assert!(a.notes[0].contains("independent"));
    match a.details {
        Details::Test { steps, .. } => {
            for (s, x) in steps.iter().zip([0.07763975155279502, 0.41226912928759896, 0.134341575815937, 0.56393772539463]) {
                near(s.posterior, x, 1e-11);
            }
            assert_eq!(steps.len(), 4);
        }
        d => panic!("{d:?}"),
    }
    assert!(calculate(&Input { results: "Positive, neg − +", ..i }).unwrap().answer.starts_with("After 2 positive and 2 negative"));
    assert!(calculate(&Input { results: "+", ..i }).unwrap().notes.is_empty());
    for (r, m) in [("+/-", "cannot be read"), ("2", "Write + or -"), ("±", "cannot be read"), (",", "has no result"), ("+++++++++++++++++++++", "21 results. At most 20")] {
        let e = error(&Input { results: r, ..i });
        assert!(e.contains(m), "{r}: {e}");
    }
}

#[test]
fn zero_and_certain() {
    // A perfect test.
    assert_eq!(both(&test("1%", "100%", "100%")), (1.0, 0.0));
    let e = error(&Input { results: "+-", ..test("1%", "100%", "100%") });
    assert!(e.contains("result 2 cannot be negative"), "{e}");
    // Nobody tests positive.
    let a = calculate(&test("1%", "0%", "100%")).unwrap();
    assert!(a.answer.contains("not defined, because no one tests positive"), "{}", a.answer);
    for (prior, x) in [("0", 0.0), ("0%", 0.0), ("100%", 1.0)] {
        assert_eq!(both(&test(prior, "80%", "90%")), (x, x));
        assert!(calculate(&test(prior, "80%", "90%")).unwrap().notes[0].contains("already certain"));
    }
    assert_eq!(posterior("50%", "0"), 0.0);
    assert!(error(&Input { prior: "100%", likelihood_ratio: "0", ..Default::default() }).contains("contradicts"));
    assert!(list("A, 50%, 0%\nB, 50%, 0%").unwrap_err().contains("impossible under every"));
    assert!(list("A, 0%, 5%\nB, 0%, 5%").unwrap_err().contains("All priors are 0"));
}

#[test]
fn limits_and_errors() {
    for (i, m) in [
        (Input::default(), "Nothing to calculate"),
        (Input { prior: "1%", ..Default::default() }, "Only prior is given"),
        (Input { prior: "1%", sensitivity: "80%", ..Default::default() }, "specificity or false_positive_rate is missing"),
        (Input { prior: "1%", specificity: "80%", ..Default::default() }, "sensitivity is missing"),
        (Input { sensitivity: "80%", specificity: "80%", ..Default::default() }, "prior is missing"),
        (Input { likelihood_ratio: "8", ..Default::default() }, "prior is missing"),
        (Input { likelihood_ratio: "8", ..test("1%", "80%", "90%") }, "cannot be combined with sensitivity, specificity"),
        (Input { hypotheses: "A, 1, 1", prior: "1%", ..Default::default() }, "cannot be combined with prior"),
        (Input { false_positive_rate: "20%", ..test("1%", "80%", "90%") }, "do not fit together"),
        (test("101%", "80%", "90%"), "above 100%"),
        (test("-5%", "80%", "90%"), "cannot be negative"),
        (test("5/3", "80%", "90%"), "above 1"),
        (test("1/0", "80%", "90%"), "divides by 0"),
        (test("5%", "odds 1:4", "90%"), "Write a probability here"),
        (test("5%", "high", "90%"), "not a number"),
        (test("NaN", "80%", "90%"), "not a number"),
        (test("inf", "80%", "90%"), "not a number"),
        (test("1e-10", "80%", "90%"), "too small"),
        (test("99.99999999%", "80%", "90%"), "too close to 100%"),
        (test(&"9".repeat(101), "80%", "90%"), "At most 100 characters"),
        (test("é😀\u{301}\u{202e}%", "80%", "90%"), "not a number"),
    ] {
        let e = error(&i);
        assert!(e.contains(m), "{m}: {e}");
    }
    assert!(calculate(&Input { false_positive_rate: "10%", ..test("1%", "80%", "90%") }).is_ok());
    for (p, x) in [("0.0000001%", 1e-9), ("99.9999999%", 1.0 - 1e-9)] {
        near(both(&test(p, "50%", "50%")).0, x, 1e-15);
    }
    for (lr, m) in [("1e10", "out of range"), ("1e-10", "out of range"), ("5/0", "divides by 0"), ("-2", "cannot be negative"), (";", "has no number"), ("2;2;2;2;2;2;2;2;2;2;2;2;2;2;2;2;2;2;2;2;2", "more than 20")] {
        let e = error(&Input { prior: "1%", likelihood_ratio: lr, ..Default::default() });
        assert!(e.contains(m), "{lr}: {e}");
    }
    let long = "Ä".repeat(MAX_NAME_CHARS + 1);
    for (text, m) in [
        ("A, 50%, 5%".to_string(), "At least 2"),
        ("A, 50%\nB, 50%, 5%".into(), "has 2 parts, not 3"),
        ("A, 50%, 5%\nA, 50%, 1%".into(), "used twice"),
        (", 50%, 5%\nB, 50%, 1%".into(), "Hypothesis 1 has no name"),
        ("A, 50%, \nB, 50%, 1%".into(), "Hypothesis 1, likelihood is missing"),
        (format!("{long}, 50%, 5%\nB, 50%, 1%"), "At most 60 characters"),
        ((0..51).map(|n| format!("H{n}, 1/51, 5%\n")).collect(), "more than 50"),
        ("a".repeat(MAX_TABLE_CHARS + 1), "At most 10000 characters"),
    ] {
        let e = list(&text).unwrap_err();
        assert!(e.contains(m), "{m}: {e}");
    }
    assert_eq!(list(&(0..50).map(|n| format!("Ω{n}, 1/50, 1e-100\n")).collect::<String>()).unwrap().0.len(), 50);
    // A header and a table with bars.
    assert!(list("name, prior, likelihood\nA, 50%, 5%\nB, 50%, 1%").is_ok());
    assert!(list("| A | 50% | 5% |\n| B | 50% | 1% |").is_ok());
}

/// The people in the tree must add up, and each group must be a whole number from 0.
#[test]
fn tree_adds_up() {
    let values = ["0%", "0.0000001%", "0.05%", "1/3", "12.345%", "50%", "2/3", "99.95%", "99.9999999%", "100%"];
    for p in values {
        for s in values {
            for c in values {
                let a = calculate(&test(p, s, c)).unwrap();
                assert!(!a.report().contains("NaN") && !a.report().contains("inf"), "{}", a.report());
                match a.details {
                    Details::Test { natural_frequencies: f, .. } => {
                        let groups = [f.true_positives, f.false_negatives, f.false_positives, f.true_negatives];
                        assert_eq!(groups.iter().sum::<f64>(), f.people);
                        assert!(groups.iter().all(|g| *g >= 0.0 && g.fract() == 0.0), "{p} {s} {c} {groups:?}");
                    }
                    d => panic!("{d:?}"),
                }
            }
        }
    }
}

#[test]
fn shown_numbers() {
    let p = |p: f64, q: f64| result_percent(Prob { p, q });
    assert_eq!((p(0.3, 0.7).as_str(), p(0.1 + 0.2, 0.7).as_str(), p(0.5, 0.5).as_str()), ("30%", "30%", "50%"));
    assert_eq!((p(0.99977700, 0.000223).as_str(), p(1.0, 1e-20).as_str(), p(1e-20, 1.0).as_str()), ("99.9777%", "more than 99.9999999999%", "1.00e-18%"));
    assert_eq!((one_in(Prob { p: 1.0 / 1234567.0, q: 1.0 }).as_str(), one_in(Prob { p: 0.4, q: 0.6 }).as_str(), one_in(Prob { p: 0.6, q: 0.4 }).as_str()), (" (about 1 in 1,235,000)", " (about 1 in 2.5)", ""));
    assert_eq!((count(1234567.0).as_str(), count(999.6).as_str(), ratio(1234.5).as_str(), ratio(0.22123).as_str()), ("1,234,567", "1,000", "1234", "0.2212"));
}
