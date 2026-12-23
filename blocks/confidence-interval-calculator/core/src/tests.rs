use super::*;

fn mean(n: f64, mean: f64, sd: f64) -> Input {
    Input { n: Some(n), mean: Some(mean), sd: Some(sd), ..Default::default() }
}
fn raw(data: &str) -> Input {
    Input { data: data.into(), ..Default::default() }
}
fn count(x: f64, n: f64, method: &str) -> Input {
    Input { successes: Some(x), n: Some(n), proportion_method: method.into(), ..Default::default() }
}
fn percent(p: f64, n: f64) -> Input {
    Input { percent: Some(p), n: Some(n), ..Default::default() }
}
fn limits(i: &Input) -> (f64, f64) {
    let r = calculate(i).unwrap();
    (r.lower.unwrap(), r.upper.unwrap())
}
fn error(i: &Input) -> String {
    calculate(i).unwrap_err()
}
#[track_caller]
fn close(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "got {got}, want {want}");
}
#[track_caller]
fn both(got: (f64, f64), want: (f64, f64), tol: f64) {
    close(got.0, want.0, tol);
    close(got.1, want.1, tol);
}

// ---- Known answers. "scipy" = scipy 1.18.1 and "statsmodels" = 0.15.0, run 2026-12-22.

/// NIST/SEMATECH e-Handbook 1.3.5.2 (ZARR13.DAT): 95% limits 9.258242 and 9.264679.
#[test]
fn nist_mean_example() {
    let r = calculate(&mean(195.0, 9.261460, 0.022789)).unwrap();
    both((r.lower.unwrap(), r.upper.unwrap()), (9.258242, 9.264679), 1e-6);
    close(r.critical_value.unwrap(), 1.9723, 5e-5);
    assert!(report(&r).starts_with("95% confidence interval for the mean: 9.258241 to 9.264679\n"));
}

/// NIST/SEMATECH e-Handbook 7.2.4.1: one-sided 95% limit 0.09577 for 26 of 200.
#[test]
fn nist_one_sided_proportion() {
    let i = Input { side: "lower".into(), ..percent(13.0, 200.0) };
    let (lo, hi) = limits(&i);
    close(lo, 0.09577, 5e-6);
    assert_eq!(hi, 1.0);
}

/// NIST/SEMATECH e-Handbook 7.2.4.1: exact 90% limits 0.071354 and 0.401029 for 4 of 20.
#[test]
fn nist_exact_proportion() {
    let i = Input { confidence: Some(90.0), ..count(4.0, 20.0, "clopper-pearson") };
    both(limits(&i), (0.071354, 0.401029), 1.1e-6);
}

/// NIST StRD univariate set NumAcc4: certified mean 10000000.2 and sd 0.1 (n = 1001).
#[test]
fn nist_strd_large_offset() {
    let data = format!("10000000.2{}", " 10000000.1 10000000.3".repeat(500));
    let r = calculate(&raw(&data)).unwrap();
    close(r.estimate, 10000000.2, 1e-8);
    close(r.sd.unwrap(), 0.1, 1e-8);
    assert_eq!(r.n, 1001.0);
}

/// scipy: stats.t.isf(tail, df) and stats.norm.isf(tail).
#[test]
fn critical_values() {
    for (tail, df, want) in [
        (0.25, 1.0, 1.0),
        (0.25, 9999.0, 0.674514286937346),
        (0.1, 2.0, 1.8856180831641272),
        (0.025, 1.0, 12.706204736174694),
        (0.025, 5.0, 2.5705818356363146),
        (0.025, 9999.0, 1.960201263621357),
        (0.025, 10001.0, 1.960201216164641),
        (0.025, 999_999_999.0, 1.9599639869123249),
        (0.005, 30.0, 2.7499956535672254),
        (5e-7, 1.0, 636619.7723487513),
        (5e-7, 194.0, 5.053267889520686),
        (5e-7, 10001.0, 4.894688311160741),
    ] {
        close(t_critical(tail, df) / want, 1.0, 2e-9);
    }
    for (tail, want) in [
        (0.25, 0.6744897501960817),
        (0.025, 1.959963984540054),
        (0.005, 2.5758293035489004),
        (5e-7, 4.8916384756929325),
    ] {
        close(z_critical(tail), want, 1e-9);
    }
}

/// scipy: ttest_1samp(d, 0).confidence_interval(), and norm.interval for the z case.
#[test]
fn raw_data_mean() {
    let d = "12.1, 14.3, 11.8, 13.5, 12.9, 15.2, 13.1, 12.4, 14.0, 13.7";
    both(limits(&raw(d)), (12.5459476124006, 14.054052387599402), 1e-9);
    both(limits(&Input { confidence: Some(99.0), ..raw(d) }), (12.21672148613596, 14.383278513864042), 1e-9);
    both(limits(&Input { population_sd: Some(1.2), ..raw(d) }), (12.556245961234527, 14.043754038765474), 1e-9);
    let lower = calculate(&Input { side: "lower".into(), ..raw(d) }).unwrap();
    close(lower.lower.unwrap(), 12.688962355781255, 1e-9);
    assert_eq!(lower.upper, None);
    let upper = calculate(&Input { side: "upper".into(), ..raw(d) }).unwrap();
    close(upper.upper.unwrap(), 13.911037644218746, 1e-9);
    assert_eq!(upper.lower, None);
}

/// scipy binomtest().proportion_ci (wilson, wilsoncc, exact) and statsmodels
/// proportion_confint (agresti_coull, jeffreys, normal). The first four rows are
/// the examples of Newcombe (1998), Table I.
#[test]
fn proportion_methods() {
    #[rustfmt::skip]
    let cases = [
        (81.0, 263.0, [(0.2552885198782742, 0.3662095769828), (0.25350868229518514, 0.3681762010430035), (0.2527367455852712, 0.3676219226013514), (0.25522066518999675, 0.3662774316710775), (0.2545219349910236, 0.36564749917408246), (0.2521901262131072, 0.36377945553594226)]),
        (15.0, 148.0, [(0.06238639953073629, 0.16048724172330803), (0.059778208428498125, 0.16444977936483698), (0.05784401008344857, 0.161650490349479), (0.06138597492879727, 0.16148766632524705), (0.060448517009296425, 0.15764314347874112), (0.05273000640879395, 0.14997269629390875)]),
        (0.0, 20.0, [(0.0, 0.16112515805281935), (0.0, 0.20045334501348705), (0.0, 0.1684334709830853), (0.0, 0.18980956054248888), (0.0, 0.11663898290487543), (0.0, 0.0)]),
        (1.0, 29.0, [(0.006113214292762667, 0.17175521879320282), (0.001802640213279666, 0.19628175100975953), (0.0008726468835799228, 0.17764429548872282), (0.0, 0.18628650856170612), (0.003746173649057073, 0.15007768600223176), (0.0, 0.10089224323967215)]),
        (29.0, 29.0, [(0.8830302015002592, 1.0), (0.8543835244204265, 1.0), (0.8805551309304973, 1.0), (0.8612600471911468, 1.0), (0.9177135170761761, 1.0), (1.0, 1.0)]),
        (45.0, 100.0, [(0.35614537979511984, 0.5475539700255787), (0.3514281102533568, 0.5524573687701151), (0.35032022923967204, 0.552719811226064), (0.35612816826203986, 0.5475711815586587), (0.35507694189433125, 0.5477710079599647), (0.3524930229100606, 0.5475069770899395)]),
        (1.0, 1.0, [(0.20654931437723745, 1.0), (0.05462075552885204, 1.0), (0.025, 1.0), (0.167499485479413, 1.0), (0.14674631630957513, 1.0), (1.0, 1.0)]),
    ];
    // Jeffreys at 0 of n and n of n: statsmodels gives 2.4e-5 and 0.99998; this tool uses
    // 0 and 1, as Brown, Cai & DasGupta (2001) define the interval.
    for (x, n, want) in cases {
        let r = calculate(&count(x, n, "")).unwrap();
        for ((m, l), w) in r.all_methods.iter().zip(want) {
            assert!((l.lower.unwrap() - w.0).abs() < 1e-9 && (l.upper.unwrap() - w.1).abs() < 1e-9, "{x}/{n} {m:?}: {l:?} vs {w:?}");
            assert_eq!(limits(&count(x, n, m.id())), (l.lower.unwrap(), l.upper.unwrap()));
        }
    }
}

/// scipy: binomtest(alternative="greater" / "less").proportion_ci.
#[test]
fn one_sided_proportions() {
    for (method, lo, hi) in [
        ("wilson", 0.370560970694454, 0.5320733013838636),
        ("wilson-cc", 0.36577609940662414, 0.5370169844179092),
        ("clopper-pearson", 0.36516229019426, 0.5371103986494798),
    ] {
        let i = count(45.0, 100.0, method);
        both(limits(&Input { side: "lower".into(), ..i.clone() }), (lo, 1.0), 1e-9);
        both(limits(&Input { side: "upper".into(), ..i }), (0.0, hi), 1e-9);
    }
}

/// scipy: beta.ppf / beta.isf at the largest accepted n (to 12 decimals,
/// and 7 significant digits for limits next to 0).
#[test]
fn largest_n() {
    for (x, lo, hi) in [
        (0.0, 0.0, 3.6888794473100202e-9),
        (3.0, 6.186721233228957e-10, 8.767273088677563e-9),
        (123_456_789.0, 0.12343640076269403, 0.12347717941704354),
        (5e8, 0.4999690097484223, 0.5000309902515777),
    ] {
        let got = limits(&count(x, 1e9, "clopper-pearson"));
        close(got.0, lo, (2e-8 * lo).min(1e-12));
        close(got.1, hi, (2e-8 * hi).min(1e-12));
    }
}

// ---- Behaviour

#[test]
fn raw_outcomes_match_counts() {
    let r = calculate(&raw("Yes, no; YES\nno no")).unwrap();
    assert_eq!((r.kind, r.successes, r.n), ("proportion", Some(2.0), 5.0));
    assert!(r.notes[0].contains("Counted as successes: yes."));
    let ones = Input { kind: "proportion".into(), ..raw("1 0 1 0 0") };
    assert_eq!(limits(&ones), limits(&count(2.0, 5.0, "")));
    assert!(error(&raw("1 0 1")).contains("Set type to proportion"));
    assert_eq!(calculate(&Input { kind: "mean".into(), ..raw("1 0 1") }).unwrap().kind, "mean");
    assert!(error(&Input { kind: "proportion".into(), ..raw("yes, maybe") }).contains("Item 2 in data, \"maybe\""));
}

#[test]
fn percentages() {
    assert_eq!(limits(&percent(52.0, 1000.0)), limits(&count(520.0, 1000.0, "")));
    assert_eq!(limits(&percent(0.0, 20.0)), limits(&count(0.0, 20.0, "")));
    assert_eq!(limits(&percent(100.0, 20.0)), limits(&count(20.0, 20.0, "")));
    let r = calculate(&percent(52.0, 1013.0)).unwrap();
    assert_eq!(r.estimate, 0.52);
    assert!(r.notes[0].contains("52% of 1013 is 526.76"), "{:?}", r.notes);
    assert_eq!(calculate(&percent(33.0, 3.0)).unwrap().estimate, 0.33);
    let e = error(&percent(50.0, 5.0));
    assert!(e.contains("2 of 5 (40%) and 3 of 5 (60%)"), "{e}");
    let e = error(&percent(0.52, 1000.0));
    assert!(e.contains("0.52 could mean 0.52% or 52%. Write 52 for 52%"), "{e}");
    for p in [-1.0, 100.5, f64::NAN] {
        assert!(error(&percent(p, 100.0)).contains("from 0 to 100"));
    }
}

#[test]
fn unclear_separators_are_rejected() {
    for d in ["1,234 2,345", "1,234\n987\n1,100", "3,5 4,2 5,1", "3,5; 4,2", "1.234,5 1.300,0", "-1,234\n5"] {
        assert!(error(&raw(d)).contains("Unclear comma"), "{d}");
    }
    for d in ["1\u{a0}234", "1\u{202f}234 5"] {
        assert!(error(&raw(d)).contains("special space"), "{d}");
    }
    for (d, n) in [("120,135,128", 3.0), ("12,15", 2.0), ("100,102,104\n101,98,99", 6.0), ("1.5,2.5\n3.5,4", 4.0), ("1, 2, 3,\n4", 4.0), ("5\u{a0}6 7", 3.0), ("1\t2\r\n3", 3.0)] {
        assert_eq!(calculate(&raw(d)).unwrap().n, n, "{d}");
    }
}

#[test]
fn bad_data_is_named() {
    for (d, want) in [
        ("weight 12 13", "Item 1 in data, \"weight\""),
        ("12 NA 13", "\"NA\""),
        ("12 nan", "\"nan\""),
        ("12 inf", "\"inf\""),
        ("$12 $13", "\"$12\""),
        ("é😀 12", "\"é😀\""),
        (",;", "no numbers"),
        ("5", "at least 2 values"),
        ("1e308 -1e308", "too large"),
    ] {
        assert!(error(&raw(d)).contains(want), "{d}: {}", error(&raw(d)));
    }
    assert!(error(&raw(&"é".repeat(500))).chars().count() < 250);
    assert_eq!(calculate(&raw("−3 −5")).unwrap().estimate, -4.0);
}

#[test]
fn conflicts_and_gaps_are_explained() {
    let base = Input::default();
    assert!(error(&base).contains("Nothing to calculate"));
    assert!(error(&Input { mean: Some(5.0), ..base.clone() }).contains("sd (the sample standard deviation), n (the sample size)"));
    assert!(error(&Input { successes: Some(5.0), ..base.clone() }).contains("also give n"));
    assert!(error(&Input { kind: "proportion".into(), n: Some(5.0), ..base.clone() }).contains("also give successes"));
    assert!(error(&Input { successes: Some(5.0), ..mean(10.0, 1.0, 1.0) }).contains("both filled in"));
    assert!(error(&Input { successes: Some(5.0), kind: "mean".into(), ..mean(10.0, 1.0, 1.0) }).contains("Clear successes"));
    assert!(error(&Input { kind: "proportion".into(), ..mean(10.0, 1.0, 1.0) }).contains("Clear mean and sd"));
    assert!(error(&Input { n: Some(3.0), ..raw("1 2 3") }).contains("Clear n"));
    assert!(error(&Input { population_sd: Some(1.0), ..mean(10.0, 1.0, 1.0) }).contains("not both"));
    assert!(error(&Input { percent: Some(50.0), ..count(5.0, 10.0, "") }).contains("not both"));
    assert!(error(&count(11.0, 10.0, "")).contains("cannot be more than n"));
    assert!(error(&count(4.5, 10.0, "")).contains("whole number"));
    assert!(error(&mean(0.0, 1.0, 1.0)).contains("from 1 to"));
    assert!(error(&mean(1.0, 1.0, 1.0)).contains("at least 2"));
    assert!(error(&mean(10.0, 1.0, -1.0)).contains("cannot be negative"));
    assert!(error(&mean(1e9 + 1.0, 1.0, 1.0)).contains("whole number from 1 to 1000000000"));
    assert!(error(&count(1.0, 2.0, "exact")).contains("must be one of wilson"));
    for (c, want) in [(0.95, "write 95"), (0.0, "from 50"), (100.0, "from 50"), (49.0, "from 50"), (f64::NAN, "from 50")] {
        assert!(error(&Input { confidence: Some(c), ..mean(10.0, 1.0, 1.0) }).contains(want));
    }
    assert!(error(&Input { decimals: Some(11.0), ..mean(10.0, 1.0, 1.0) }).contains("decimals"));
}

#[test]
fn size_limits() {
    let at = "1.5\n".repeat(MAX_VALUES);
    assert_eq!(calculate(&raw(&at)).unwrap().n, MAX_VALUES as f64);
    assert!(error(&raw(&format!("{at}2"))).contains("more than 100000 values"));
    assert!(error(&raw(&" ".repeat(MAX_CHARS + 1))).contains("longer than 2000000"));
}

#[test]
fn display_is_free_of_noise() {
    let r = calculate(&raw("0.1 0.1 0.1")).unwrap();
    assert_eq!((r.estimate, r.sd, r.lower, r.upper), (0.1, Some(0.0), Some(0.1), Some(0.1)));
    assert!(r.notes[0].contains("standard deviation is 0"));
    let r = calculate(&Input { decimals: Some(2.0), ..mean(100.0, 0.0, 1.0) }).unwrap();
    assert_eq!((r.lower, r.upper), (Some(-0.2), Some(0.2)));
    assert!(report(&r).starts_with("95% confidence interval for the mean: -0.20 to 0.20\n"));
    let r = calculate(&Input { decimals: Some(1.0), ..mean(100.0, -0.0, 0.001) }).unwrap();
    assert!(report(&r).starts_with("95% confidence interval for the mean: 0.0 to 0.0\n"));
    let r = calculate(&mean(25.0, 3e-20, 1e-20)).unwrap();
    assert!(report(&r).contains("2.587220e-20 to 3.412780e-20"), "{}", report(&r));
    let r = calculate(&mean(25.0, 3e20, 1e18)).unwrap();
    assert!(report(&r).contains("e20"), "{}", report(&r));
}

#[test]
fn notes_follow_the_result() {
    let has = |i: &Input, text: &str| calculate(i).unwrap().notes.iter().any(|n| n.contains(text));
    assert!(has(&mean(10.0, 5.0, 1.0), "small sample"));
    assert!(!has(&mean(30.0, 5.0, 1.0), "small sample"));
    assert!(has(&count(1.0, 29.0, "wald"), "outside 0%"));
    assert!(has(&count(1.0, 29.0, "wald"), "unreliable"));
    assert!(!has(&count(45.0, 100.0, "wald"), "unreliable"));
    assert!(calculate(&count(45.0, 100.0, "wilson")).unwrap().notes.is_empty());
}
