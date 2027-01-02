use super::*;
use crate::number::hits;

fn run(groups: &str) -> Result<Analysis, String> {
    calculate(&Input { groups, ..Default::default() })
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1e-3), "{a} is not {b}");
}

/// (visitors, conversions) of every group, the control first.
fn read(groups: &str) -> Vec<(u64, u64)> {
    let r = run(groups).unwrap_or_else(|e| panic!("{groups}: {e}"));
    std::iter::once((r.control.visitors, r.control.conversions)).chain(r.variants.iter().map(|v| (v.visitors, v.conversions))).collect()
}

fn noted(r: &Analysis, text: &str) -> bool {
    r.notes.iter().any(|n| n.contains(text))
}

// Expected values from outside this code. R is R 4.6.0 (webR), statsmodels is 0.15.0 and
// scipy 1.18.1, all run on 2027-01-01.

/// R: prop.test(c(250, 200), c(10000, 10000), correct = FALSE): X-squared = 5.683432793407218,
/// p = 0.017125828872195, interval 0.000889912998001 to 0.009110087001999.
/// statsmodels: proportions_ztest z = 2.3839951328405053; confint_proportions_2indep with
/// compare="ratio", method="log": 1.040064397676184 to 1.5023108218020862.
#[test]
fn z_test_like_r_and_statsmodels() {
    let r = run("control 10000 200; B 10000 250").unwrap();
    let v = &r.variants[0];
    close(v.z.unwrap(), 2.3839951328405053);
    close(v.z.unwrap().powi(2), 5.683432793407218);
    close(v.p_value, 0.017125828872195);
    assert_eq!((r.control.rate_percent, v.rate_percent, v.difference_points, v.relative_lift_percent), (2.0, 2.5, 0.5, Some(25.0)));
    close(v.difference_low_points, 0.0889912998001);
    close(v.difference_high_points.unwrap(), 0.9110087001999);
    close(v.relative_lift_low_percent.unwrap(), 4.0064397676184);
    close(v.relative_lift_high_percent.unwrap(), 50.23108218020862);
    assert!(v.significant && v.test == Z_TEST && v.interval_method == WALD && v.adjusted_p_value.is_none());
}

/// R: the same with alternative = "greater": p = 0.00856291443610, interval from 0.00155070625499.
#[test]
fn one_sided_like_r() {
    let r = calculate(&Input { groups: "control 10000 200; B 10000 250", sides: "variant-better", ..Default::default() }).unwrap();
    let v = &r.variants[0];
    close(v.p_value, 0.0085629144361);
    close(v.difference_low_points, 0.155070625499);
    assert!(v.difference_high_points.is_none() && v.relative_lift_high_percent.is_none());
    assert!(r.report().contains("one-sided p (variant better): 0.008563") && !r.report().contains("two-sided"));
    // The other way round, the same test finds nothing: p = 1 - 0.0085629.
    let r = calculate(&Input { groups: "control 10000 250; B 10000 200", sides: "variant-better", ..Default::default() }).unwrap();
    close(r.variants[0].p_value, 0.9914370855639);
    assert!(!r.variants[0].significant && r.variants[0].verdict.contains("only looks for a higher rate"));
}

/// R: prop.test(c(120, 150), c(2400, 2000), correct = FALSE, conf.level = 0.9):
/// X-squared = 11.837503362927102, p = 0.000580496045934, interval of 120/2400 - 150/2000:
/// -0.037140665251936 to -0.012859334748064.
#[test]
fn another_confidence_level_like_r() {
    let r = calculate(&Input { groups: "A 2400 120; B 2000 150", confidence: "90%", ..Default::default() }).unwrap();
    let v = &r.variants[0];
    close(v.z.unwrap().powi(2), 11.837503362927102);
    close(v.p_value, 0.000580496045934);
    close(v.difference_low_points, 1.2859334748064);
    close(v.difference_high_points.unwrap(), 3.7140665251936);
}

/// R: fisher.test(matrix(c(8, 32, 1, 34), 2)): 0.0316662559262, alternative = "greater":
/// 0.0236083296826. scipy agrees. statsmodels, method="newcomb": 0.020903532880418324 to
/// 0.32086259093061753.
#[test]
fn fisher_and_newcombe_for_small_counts() {
    let r = run("A 35 1; B 40 8").unwrap();
    let v = &r.variants[0];
    close(v.p_value, 0.0316662559262);
    close(v.difference_low_points, 2.0903532880418324);
    close(v.difference_high_points.unwrap(), 32.086259093061753);
    assert!(v.z.is_none() && v.test == FISHER && v.interval_method == NEWCOMBE);
    assert!(noted(&r, "Fisher's exact test was used instead of the z-test"));
    let r = calculate(&Input { groups: "A 35 1; B 40 8", sides: "variant-better", ..Default::default() }).unwrap();
    close(r.variants[0].p_value, 0.0236083296826);
}

/// Fisher's lady tasting tea (The Design of Experiments, 1935): all 4 cups right has p = 1/70.
#[test]
fn lady_tasting_tea() {
    let r = calculate(&Input { groups: "A 4 0; B 4 4", sides: "variant-better", ..Default::default() }).unwrap();
    close(r.variants[0].p_value, 1.0 / 70.0);
    close(run("A 4 0; B 4 4").unwrap().variants[0].p_value, 2.0 / 70.0);
}

/// statsmodels, method="newcomb", and scipy.stats.fisher_exact: 6/50 against 0/50, 0/10
/// against 0/10, and 0/50 against 50/50.
#[test]
fn rates_of_0_and_100_percent() {
    let r = run("A 50 6; B 50 0").unwrap();
    let v = &r.variants[0];
    close(v.p_value, 0.026661076308390465);
    close(v.difference_low_points, -23.804817383202986);
    close(v.difference_high_points.unwrap(), -2.427130688538348);
    assert_eq!((v.relative_lift_percent, v.relative_lift_low_percent), (Some(-100.0), None));
    let r = run("A 10 0; B 10 0").unwrap();
    let v = &r.variants[0];
    assert_eq!((v.p_value, v.relative_lift_percent, v.significant), (1.0, None, false));
    close(v.difference_high_points.unwrap(), 27.753279986288926);
    assert!(r.report().contains("not defined, because A has no conversions"));
    let v = &run("A 50 0; B 50 50").unwrap().variants[0];
    close(v.difference_low_points, 89.90992576628452);
    assert_eq!((v.difference_high_points, v.interval_method), (Some(100.0), NEWCOMBE));
    assert_eq!(run("A 10 10; B 10 10").unwrap().variants[0].p_value, 1.0);
}

/// R: p.adjust(c(0.01, 0.04, 0.03, 0.005), "holm") is 0.03 0.06 0.06 0.02.
#[test]
fn holm_like_r() {
    for (a, b) in stats::holm(&[0.01, 0.04, 0.03, 0.005]).iter().zip([0.03, 0.06, 0.06, 0.02]) {
        close(*a, b);
    }
}

/// R: chisq.test(c(10000, 10500)): 12.1951219512, p = 0.000479146434587.
/// chisq.test(c(5000, 2600, 2400), p = c(.5, .25, .25)): 8, p = 0.0183156388887.
#[test]
fn traffic_split_like_r() {
    let r = run("A 10000 200; B 10500 210").unwrap();
    close(r.traffic_split.chi_square, 12.1951219512195);
    close(r.traffic_split.p_value, 0.000479146434587);
    assert!(r.traffic_split.mismatch && r.report().starts_with("Traffic split: WARNING") && r.summary.contains("sample ratio mismatch"));
    let r = calculate(&Input { groups: "A 5000 100; B 2600 50; C 2400 50", planned_split: "50/25/25", ..Default::default() }).unwrap();
    close(r.traffic_split.chi_square, 8.0);
    close(r.traffic_split.p_value, 0.0183156388887);
    assert!(!r.traffic_split.mismatch);
}

/// Standard tables: z for 90%, 95% and 99% (two-sided) and the 5% points of chi-square
/// (NIST/SEMATECH e-Handbook 1.3.6.7.4) for 1, 2, 3 and 10 degrees of freedom.
#[test]
fn published_tables() {
    for (tail, z) in [(0.05, 1.644854), (0.025, 1.959964), (0.005, 2.575829)] {
        assert!((stats::z_critical(tail) - z).abs() < 1e-6);
    }
    for (df, x) in [(1, 3.841), (2, 5.991), (3, 7.815), (10, 18.307)] {
        assert!((stats::chi_square_tail(x, df) - 0.05).abs() < 2e-5, "{df}");
    }
}

// What the tool does with its input.

#[test]
fn several_variants() {
    let groups = "A 10000 200\nB 10000 250\nC 10000 215";
    let r = run(groups).unwrap();
    close(r.variants[0].adjusted_p_value.unwrap(), 2.0 * 0.017125828872195);
    assert_eq!((r.correction, r.variants[0].significant, r.variants[1].significant), (Some("holm"), true, false));
    assert!(noted(&r, "Holm's correction"));
    // Three variants: 3 * 0.0171 is above 0.05, although the interval leaves out 0.
    let r = run(&format!("{groups}\nD 10000 205")).unwrap();
    assert!(!r.variants[0].significant && noted(&r, "B: the interval leaves out 0, but after the correction"));
    let r = calculate(&Input { groups, correction: "none", ..Default::default() }).unwrap();
    assert!(r.variants[0].significant && r.variants[0].adjusted_p_value.is_none() && noted(&r, "are not corrected"));
    assert_eq!(run("A 100 20; B 100 30").unwrap().correction, None);
}

#[test]
fn the_control() {
    let r = calculate(&Input { groups: "A 10000 200; B 10000 250", control: "b", ..Default::default() }).unwrap();
    assert_eq!((r.control.name.as_str(), r.variants[0].difference_points), ("B", -0.5));
    let r = run("B 10000 250; Control 10000 200").unwrap();
    assert!(r.control.name == "Control" && noted(&r, "was taken as the control because of its name"));
    let e = calculate(&Input { groups: "A 10 1; B 10 2", control: "C", ..Default::default() }).unwrap_err();
    assert!(e.contains("The groups are: A, B"), "{e}");
}

/// Each of these can be read in two ways. See also the notes that come with the result.
#[test]
fn unclear_rows() {
    let b = "\nB 20000 250";
    for (row, message) in [
        // One number or two.
        ("control 500,200", "could be one number or two"),
        ("control,1,500,200", "could be one number or two"),
        ("Variant 2,500,100", "could be one number or two"),
        // 1500 or 1.5.
        ("control 1.500 200", "could be 1500 or 1.5"),
        // "control 10" with 500 visitors, or 10500 visitors.
        ("control 10 500 200", "could mean 500 visitors, or 10500"),
        ("control 10 500 visitors, 200 orders", "could mean 500 visitors, or 10500"),
        ("control 10 000 200", "has a space in a number"),
        ("control 200 of 10 000", "could not be read"),
        // A year in the name, or a column.
        ("Summer 2024 10000 200", "If \"Summer 2024\" is the name"),
        // Conversions first.
        ("control 200 10000", "group, conversions, visitors"),
        // A rate as a fraction.
        ("control 10000 0.025", "2.5%"),
        // Two groups on one line.
        ("A 100 20, C 100 25", "more than two numbers"),
        ("control 500 20 5%", "has three numbers"),
        ("control,10000,200,3%", "another rate"),
        ("control 200/10000 (3%)", "another rate"),
    ] {
        let e = run(&format!("{row}{b}")).unwrap_err();
        assert!(e.contains(message), "{row}: {e}");
    }
}

#[test]
fn one_reading() {
    for row in [
        "control 10000 200", "control,10000,200", "control, 10000, 200", "control, 10,000, 200", "control 10,000 200", "control\t10 000\t200",
        "control\t10\u{a0}000\t200", "control;10000;200", "Variant 2 10000 200", "Summer 2024, 10000, 200", "control 200/10000", "control 200 of 10,000",
        "control: 200 conversions from 10000 visitors", "control: 10000 visitors, 200 conversions, 2%", "control visitors=10000 conversions=200",
        "control 200/10000 (2.0%)", "control 10000 200 2%", "| control | 10000 | 200 |", "\"My, control\",\"10,000\",\"200\"", "10000 200",
        "10000,200", "Größe 😀 10000 200", "control 10k 200", "control 10000 200.00", "control 2% of 10000", "control 10000 2%", "control 2% 10000",
    ] {
        assert_eq!(read(&format!("{row}\nvariant 10000 250")), [(10000, 200), (10000, 250)], "{row}");
    }
    assert_eq!(read("control,500,200\nB 100,20"), [(500, 200), (100, 20)]);
    let r = run("10000 200\n10000 250").unwrap();
    assert_eq!((r.control.name.as_str(), r.variants[0].name.as_str()), ("A", "B"));
    assert!(noted(&run("A 1,500 20; B 1500 30").unwrap(), "1,500 was read as 1500"));
}

#[test]
fn headings() {
    let expected = [(10000, 200), (10000, 250)];
    for text in [
        "group,conversions,visitors\nA,200,10000\nB,250,10000",
        "Variant\tUnique visitors\tSign-ups\tConversion rate\nA\t10 000\t200\t2%\nB\t10 000\t250\t2.5%",
        "| Variant | Sessions | Orders |\n|---|---|---|\n| A | 10000 | 200 |\n| B | 10000 | 250 |\n| Total | 20000 | 450 |",
        "group;visitors;conversions;revenue\nA;10000;200;5\nB;10000;250;6",
        "group visitors conversions\nred button 10000 200\nblue button 10000 250",
        "group, visitors, conversions\nA, 10,000, 200\nB, 10,000, 250",
        "variant,conversion rate,users\nA,2%,10000\nB,2.5%,10000",
    ] {
        assert_eq!(read(text), expected, "{text}");
    }
    assert!(noted(&run("group;visitors;conversions;revenue\nA;100;20;5\nB;100;25;6").unwrap(), "not used: revenue"));
    for (text, message) in [
        ("variant,visitors,users,conversions\nA,1,1,1", "more than one column"),
        ("variant,visitors,rate\nA,10000,2\nB,10000,3", "with a percent sign"),
        ("group,visitors,conversions\nA,1,500,20\nB,1,500,30", "but the headings have 3"),
        ("foo bar\nA 100 20\nB 100 30", "needs two whole numbers"),
    ] {
        let e = run(text).unwrap_err();
        assert!(e.contains(message), "{text}: {e}");
    }
}

/// A rate stands for every count that rounds to it.
#[test]
fn rates() {
    assert_eq!(hits(25, 1, 10000), Ok((250, 245, 255)));
    assert_eq!(hits(33, 0, 3), Ok((1, 1, 1)));
    assert_eq!(hits(333, 2, 30000), Ok((999, 998, 1000)));
    assert_eq!((hits(0, 0, 10), hits(100, 0, 10)), (Ok((0, 0, 0)), Ok((10, 10, 10))));
    assert!(hits(25, 1, 10).is_err() && hits(25, 1, 100).is_err());
    assert_eq!(hits(123456789012, 10, 1_000_000_000_000), Ok((123456789012, 123456789012, 123456789012)));
    assert!(noted(&run("A 2% of 10000; B 10000 250").unwrap(), "Every count from 150 to 250 rounds to 2%"));
    assert!(run("A 2.5% of 10; B 10000 250").unwrap_err().contains("no whole number rounds to 2.5%"));
    assert!(run("A 101% of 10; B 10 2").unwrap_err().contains("above 100%"));
}

#[test]
fn errors() {
    let long = format!("{} 10 1; B 10 2", "é".repeat(MAX_NAME + 1));
    let many = (0..12).map(|i| format!("v{i} 100 {i}\n")).collect::<String>();
    for (text, message) in [
        ("", "no groups were given"),
        ("A 10 1", "only one group"),
        ("A 10 1; a 10 2", "used twice"),
        ("A 0 0; B 10 1", "0 visitors"),
        ("A 10 11; B 10 1", "more than its 10 visitors"),
        ("A 10 -1; B 10 1", "negative"),
        ("A 1000000000001 1; B 10 1", "above the limit"),
        ("A 10; B 10 1", "needs two whole numbers"),
        (long.as_str(), "more than 60 characters"),
        (many.as_str(), "At most 11"),
        (&"é".repeat(MAX_CHARS + 1), "too long"),
    ] {
        let e = run(text).unwrap_err();
        assert!(e.contains(message), "{e}");
    }
    let groups = "A 1000 100; B 1000 120";
    for (input, message) in [
        (Input { confidence: "5%", ..Default::default() }, "confidence level of 95%"),
        (Input { confidence: "0.05", ..Default::default() }, "out of range"),
        (Input { confidence: "100", ..Default::default() }, "out of range"),
        (Input { confidence: "high", ..Default::default() }, "could not be read"),
        (Input { sides: "one-sided", ..Default::default() }, "Use one of: two-sided, variant-better"),
        (Input { correction: "x", ..Default::default() }, "Use one of: holm, none"),
        (Input { planned_split: "50/25/25", ..Default::default() }, "has 3 shares, but there are 2 groups"),
        (Input { planned_split: "50/0", ..Default::default() }, "is 0"),
        (Input { planned_split: "1,000:500", ..Default::default() }, "thousands or for decimals"),
        (Input { planned_split: "50%/50", ..Default::default() }, "some shares only"),
        (Input { planned_split: "80%/80%", ..Default::default() }, "more than 100%"),
        (Input { planned_split: "half", ..Default::default() }, "could not be read"),
    ] {
        let e = calculate(&Input { groups, ..input }).unwrap_err();
        assert!(e.contains(message), "{e}");
    }
}

#[test]
fn options() {
    let groups = "A 8000 100; B 2000 30";
    for split in ["80/20", "80:20", "80 20", "80,20", "80, 20", "80%/20%", "4:1", "0.8 0.2", "0,8/0,2", "8000; 2000"] {
        let r = calculate(&Input { groups, planned_split: split, ..Default::default() }).unwrap();
        assert_eq!((r.traffic_split.planned_percent.as_slice(), r.traffic_split.chi_square), ([80.0, 20.0].as_slice(), 0.0), "{split}");
    }
    for (text, level, note) in [("", 95.0, false), ("0.95", 95.0, true), ("99,9%", 99.9, false), ("99.9999", 99.9999, false), ("50", 50.0, false)] {
        let r = calculate(&Input { groups, confidence: text, ..Default::default() }).unwrap();
        assert_eq!((r.confidence_percent, noted(&r, "confidence:")), (level, note), "{text}");
    }
}

/// No result is NaN or infinite, and nothing is shown as equal that is not.
#[test]
fn extreme_counts() {
    let t = 1_000_000_000_000_u64;
    let cells = [(1, 0), (1, 1), (2, 1), (3_162_277, 3_162_277), (t, 0), (t, 1), (t, 3_162_277), (t, t / 2), (t, t - 1), (t, t)];
    for (n1, c1) in cells {
        for (n2, c2) in cells {
            for sides in SIDES {
                let groups = format!("A {n1} {c1}; B {n2} {c2}");
                let r = calculate(&Input { groups: &groups, sides, confidence: "99.9999", ..Default::default() }).unwrap();
                let v = &r.variants[0];
                let numbers = [Some(v.p_value), v.z, Some(v.difference_low_points), v.difference_high_points, v.relative_lift_percent, v.relative_lift_low_percent, v.relative_lift_high_percent];
                assert!(numbers.iter().flatten().all(|x| x.is_finite()), "{groups}: {v:?}");
                assert!((0.0..=1.0).contains(&v.p_value) && v.difference_low_points <= v.difference_points + 1e-9, "{groups}: {v:?}");
                assert!(!r.report().contains("NaN") && !r.report().contains("inf"), "{}", r.report());
            }
        }
    }
    assert!(run("A 1000000000000 1; B 1000000000000 999999999999").unwrap().report().contains("A 0.0000000001% (1 of 1,000,000,000,000), B 99.9999999999%"));
}

#[test]
fn report() {
    let r = run("control 10000 200; B 10000 250").unwrap();
    assert_eq!(
        r.report(),
        "Significant at 95% confidence: the rate of B is higher than that of control.
- Conversion rate: control 2% (200 of 10,000), B 2.5% (250 of 10,000)
- Difference: +0.5 percentage points (95% interval: from +0.08899 to +0.911 points)
- Relative lift: +25% (95% interval: from +4.006% to +50.23%)
- z = 2.3840, two-sided p: 0.01713
- Test: two-proportion z-test (pooled standard error, no continuity correction), the same as a chi-square test (chi-square = 5.6834)

Traffic split: fits the plan. Planned 50% / 50%, actual 50% / 50% (chi-square = 0, p = 1).

Notes:
- Significant means that chance alone is an unlikely explanation. It does not mean that the real lift is the measured one: look at the interval.
- These p-values are valid for one look at a finished test. Checking a running test again and again and stopping at the first significant result finds differences that are not there much more often."
    );
    assert_eq!(r.summary, "Significant at 95% confidence: the rate of B is higher than that of control. Difference +0.5 percentage points, +25% relative, p = 0.01713.");
}

/// p = 0.0500 on the screen must not look like the opposite of the verdict.
#[test]
fn p_near_the_limit() {
    assert_eq!((p_text(0.04999996, 0.05), p_text(0.05000004, 0.05)), ("0.04999996".into(), "0.05".into()));
    assert_eq!((p_text(1.0, 0.05), p_text(0.99999999, 0.05), p_text(0.0, 0.05)), ("1".into(), "0.99999999".into(), "below 1e-300".into()));
}

#[test]
fn a_rate_column_that_contradicts_the_counts_gets_a_note() {
    // 50 of 1000 is 5%, not 9%; 60 of 1000 is 6%.
    let r = run("name,visitors,conversions,rate\nA,1000,50,9%\nB,1000,60,6%").unwrap();
    assert!(noted(&r, "one line says 9%, next to 50 of 1000"), "{:?}", r.notes);
    let r = run("name,visitors,conversions,rate\nA,1000,50,5%\nB,1000,60,6.0%").unwrap();
    assert!(!noted(&r, "rate column"), "{:?}", r.notes);
}
