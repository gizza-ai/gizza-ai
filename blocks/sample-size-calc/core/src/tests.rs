use super::*;

const SHARE: Input = Input {
    study: "", margin_of_error: "", sample_size: "", expected_percentage: "", standard_deviation: "", difference: "",
    difference_type: "", population: "", response_rate: "", confidence: "", power: "", sides: "",
};
const AVERAGE: Input = Input { study: "survey_average", ..SHARE };
const TWO_SHARES: Input = Input { study: "compare_percentages", ..SHARE };
const TWO_AVERAGES: Input = Input { study: "compare_averages", standard_deviation: "1", ..SHARE };

fn plan(input: Input) -> Plan {
    calculate(&input).unwrap()
}

fn size(input: Input) -> f64 {
    plan(input).sample_size
}

fn error(input: Input) -> String {
    calculate(&input).unwrap_err()
}

#[track_caller]
fn near(got: f64, want: f64) {
    assert!((got - want).abs() <= 1e-8 * want.abs(), "{got} is not {want}");
}

// ---- Known answers ----

/// Krejcie & Morgan, "Determining Sample Size for Research Activities", 1970, table 1
/// (95%, ±5%, 50%). They round to the nearest person; this tool rounds up, so 217 (217.49)
/// is 218 here and 384 (384.0) is 384.
#[test]
fn krejcie_and_morgan_table() {
    for (population, want) in [("10", 10.0), ("100", 80.0), ("500", 218.0), ("1000", 278.0), ("10000", 370.0), ("1000000", 384.0)] {
        assert_eq!(size(Input { margin_of_error: "5%", population, ..SHARE }), want, "{population}");
    }
}

/// statsmodels 0.15.0, samplesize_confint_proportion(p, margin, alpha), rounded up:
/// 384.146, 1067.072, 663.490, 245.854, 9603.647.
#[test]
fn survey_of_a_percentage_as_in_statsmodels() {
    for (margin_of_error, expected_percentage, confidence, want) in
        [("5%", "", "", 385.0), ("3%", "50", "95", 1068.0), ("5%", "50%", "99%", 664.0), ("5%", "20%", "95%", 246.0), ("1%", "", "", 9604.0)]
    {
        assert_eq!(size(Input { margin_of_error, expected_percentage, confidence, ..SHARE }), want, "{margin_of_error}");
    }
}

/// scipy 1.18.1: norm.isf(0.025) * sqrt(0.25 / 1000) is 0.030989750. The correction for 1,000
/// of 5,000 people is sqrt(4000 / 4999).
#[test]
fn margin_of_error_of_a_percentage() {
    let p = plan(Input { sample_size: "1000", ..SHARE });
    let z = 1.959963984540054;
    near(p.margin_of_error.unwrap(), 100.0 * z * 0.00025_f64.sqrt());
    assert!(p.report().starts_with("Margin of error: ±3.1 percentage points\n"));
    let p = plan(Input { sample_size: "1000", population: "5000", ..SHARE });
    near(p.margin_of_error.unwrap(), 100.0 * z * (0.00025 * 4000.0 / 4999.0_f64).sqrt());
}

/// NIST/SEMATECH e-Handbook 7.2.2.2: N >= (1.96 / delta)^2 sigma^2, so 138.3 for 15 and 2.5.
#[test]
fn survey_of_an_average_as_in_nist() {
    assert_eq!(size(Input { margin_of_error: "2.5", standard_deviation: "15", ..AVERAGE }), 139.0);
    let p = plan(Input { sample_size: "100", standard_deviation: "15", ..AVERAGE });
    near(p.margin_of_error.unwrap(), 1.959963984540054 * 1.5);
}

/// Chinese University of Hong Kong, Two Proportions Cross-Sectional, "N Fleiss": 170 and 388.
/// R manual, power.prop.test(p1 = .50, p2 = .75, power = .90): n = 76.7.
/// statsmodels 0.15.0, samplesize_proportions_2indep_onetail: 3840.85, 3212.94, 9335.06,
/// 370165.96, and 3025.3 with alternative="larger".
#[test]
fn two_percentages() {
    for (expected_percentage, difference, confidence, power, sides, want) in [
        ("35%", "15 points", "", "", "", 170.0),
        ("50%", "-10 points", "", "", "", 388.0),
        ("50%", "25 points", "95%", "90%", "", 77.0),
        ("10%", "20% relative", "", "", "", 3841.0),
        ("10%", "-2 points", "", "", "", 3213.0),
        ("60%", "2 points", "", "", "two-sided", 9336.0),
        ("1%", "10% relative", "99%", "95%", "", 370166.0),
        ("10%", "2pp", "", "", "one-sided", 3026.0),
    ] {
        let p = plan(Input { expected_percentage, difference, confidence, power, sides, ..TWO_SHARES });
        assert_eq!(p.sample_size, want, "{expected_percentage} {difference}");
        assert_eq!(p.total_sample_size, Some(2.0 * want));
    }
}

/// Cohen, "A Power Primer", 1992, table 2, difference between two means at 80% power:
/// 586, 95, 38 / 393, 64, 26 / 310, 50, 20 per group, rounded to the nearest person.
/// statsmodels 0.15.0, TTestIndPower.solve_power, has the decimals: 585.6, 95.1, 38.2 /
/// 393.4, 63.8, 25.5 / 309.8, 50.1, 20.03. This tool rounds up.
#[test]
fn cohens_table() {
    for (confidence, want) in [("99", [586.0, 96.0, 39.0]), ("95", [394.0, 64.0, 26.0]), ("90", [310.0, 51.0, 21.0])] {
        for (difference, want) in ["0.2", "0.5", "0.8"].into_iter().zip(want) {
            assert_eq!(size(Input { difference, confidence, ..TWO_AVERAGES }), want, "{confidence} {difference}");
        }
    }
}

/// R manual, power.t.test(power = .90, delta = 1): n = 22.02; one-sided: n = 17.85.
/// scipy 1.18.1, noncentral t by integrate.quad: 39246, 751 and 15.
#[test]
fn two_averages() {
    for (difference, confidence, power, sides, want) in [
        ("1", "", "90%", "", 23.0),
        ("1", "", "90%", "one-sided", 18.0),
        ("0.02", "", "", "", 39246.0),
        ("0.5", "99.9999", "99.9999", "", 751.0),
        ("3", "99.9999", "90", "", 15.0),
    ] {
        assert_eq!(size(Input { difference, confidence, power, sides, ..TWO_AVERAGES }), want, "{difference}");
    }
}

/// scipy 1.18.1: noncentral t by integrate.quad, solved with brentq.
#[test]
fn smallest_detectable_difference_of_averages() {
    for (sample_size, confidence, power, want) in [
        ("64", "", "", 0.49906917796581046),
        ("2", "", "", 5.653489266407312),
        ("2", "99", "99", 21.49002304479425),
        ("3", "99.9", "99.9", 15.441640079769067),
        ("2", "99.9999", "99.9999", 3716.922983556863),
    ] {
        let p = plan(Input { sample_size, confidence, power, ..TWO_AVERAGES });
        near(p.difference.unwrap(), want);
    }
}

/// R manual: power.prop.test(p1 = .50, p2 = .75, power = .90) has n = 76.7, so 77 per group
/// detect slightly less than 25 points and 76 slightly more.
#[test]
fn smallest_detectable_difference_of_percentages() {
    let rise = |sample_size| plan(Input { sample_size, expected_percentage: "50%", power: "90%", ..TWO_SHARES }).difference.unwrap();
    assert!(rise("77") < 25.0 && rise("77") > 24.8);
    assert!(rise("76") > 25.0 && rise("76") < 25.2);
    // statsmodels: 10% against 8% needs 3212.94 per group.
    let p = plan(Input { sample_size: "3213", expected_percentage: "10%", ..TWO_SHARES });
    assert!((p.detectable_drop.unwrap() + 2.0).abs() < 1e-4);
    let p = plan(Input { sample_size: "5", expected_percentage: "10%", ..TWO_SHARES });
    assert_eq!(p.detectable_drop, None);
    assert!(p.report().contains("- Drop: not detectable, even to 0%"));
    let p = plan(Input { sample_size: "100000000000", expected_percentage: "99.9999%", ..TWO_SHARES });
    assert!(p.report().contains("(99.9999% to 99.99990125%, "), "{}", p.report());
}

// ---- Input with two readings ----

#[test]
fn a_fraction_may_be_a_percentage() {
    let e = error(Input { margin_of_error: "0.05", ..SHARE });
    assert_eq!(e, "margin_of_error: \"0.05\" could be 5% or 0.05%. Write it with a percent sign.");
    assert!(error(Input { margin_of_error: "5", expected_percentage: "0.5", ..SHARE }).contains("could be 50% or 0.5%"));
    assert!(error(Input { margin_of_error: "5", response_rate: "0.2", ..SHARE }).contains("could be 20% or 0.2%"));
    assert!(error(Input { margin_of_error: "5", response_rate: "1", ..SHARE }).contains("could be 100% or 1%"));
    assert_eq!(size(Input { margin_of_error: "0.5%", ..SHARE }), 38415.0); // 38414.6
    // A margin of 100% is not possible, so this can only be 1%.
    assert_eq!(size(Input { margin_of_error: "1", ..SHARE }), 9604.0);
}

#[test]
fn a_level_may_be_a_fraction_or_a_significance_level() {
    let p = plan(Input { margin_of_error: "5", confidence: "0.95", ..SHARE });
    assert_eq!((p.sample_size, p.confidence_percent), (385.0, 95.0));
    assert_eq!(p.notes, ["confidence: 0.95 was read as 95%."]);
    for confidence in ["5%", "0.05", "5", "1.96"] {
        assert!(error(Input { margin_of_error: "5", confidence, ..SHARE }).contains("5% (α = 0.05) is a confidence level of 95%"), "{confidence}");
    }
    assert!(error(Input { expected_percentage: "10", difference: "2 points", power: "0.2", ..TWO_SHARES }).contains("a power of 80%"));
    assert_eq!(plan(Input { expected_percentage: "10", difference: "2 points", power: "0.8", ..TWO_SHARES }).power_percent, Some(80.0));
}

#[test]
fn a_difference_may_be_points_or_relative() {
    let e = error(Input { expected_percentage: "10%", difference: "20%", ..TWO_SHARES });
    assert!(e.contains("20 percentage points (10% to 30%) or 20% of the current percentage (10% to 12%)"), "{e}");
    assert!(e.contains("Write \"20 points\" or \"20% relative\""), "{e}");
    assert!(error(Input { expected_percentage: "10%", difference: "-0.02", ..TWO_SHARES }).contains("Write \"-0.02 points\", \"-2 points\" or \"-2% relative\""));
    // Half a point is the likely meaning, also where 50 points are impossible.
    for expected_percentage in ["10%", "60%"] {
        assert!(error(Input { expected_percentage, difference: "0.5", ..TWO_SHARES }).contains("\"0.5 points\""));
    }
    let p = plan(Input { expected_percentage: "10%", difference: "-50", ..TWO_SHARES });
    assert_eq!(p.new_percentage, Some(5.0));
    assert!(p.notes[0].contains("read as -50% of the current percentage"), "{:?}", p.notes);
    for (difference, difference_type, to) in [
        ("2", "points", 12.0), ("2%", "points", 12.0), ("20", "relative", 12.0), ("20%", "relative", 12.0), ("-20%", "relative", 8.0),
        ("0.5%", "points", 10.5), ("2 percentage points", "auto", 12.0), ("20% lift", "", 12.0), ("−2 pp", "", 8.0),
        ("2 %-points", "", 12.0), ("2 percentage-points", "", 12.0), ("-2%-points", "", 8.0),
    ] {
        let p = plan(Input { expected_percentage: "10%", difference, difference_type, ..TWO_SHARES });
        assert_eq!(p.new_percentage, Some(to), "{difference}");
    }
    assert!(error(Input { expected_percentage: "10%", difference: "0.02", difference_type: "points", ..TWO_SHARES }).contains("could be 2% or 0.02%"));
    assert!(error(Input { expected_percentage: "10%", difference: "2 points", difference_type: "relative", ..TWO_SHARES }).contains("is in points"));
    // 60 + 50 points is impossible, so only one reading is left.
    let p = plan(Input { expected_percentage: "60%", difference: "50%", ..TWO_SHARES });
    assert_eq!(p.new_percentage, Some(90.0));
    assert_eq!(p.notes[0], "difference: 50% was read as 50% of the current percentage (60% to 90%).");
}

/// Without a sign it is a rise, and the drop is shown too.
#[test]
fn a_difference_may_go_both_ways() {
    let p = plan(Input { expected_percentage: "10%", difference: "2 points", ..TWO_SHARES });
    assert!(p.report().contains("- For a drop of the same size: 3,213 per group (10% against 8%)"), "{}", p.report());
    let p = plan(Input { expected_percentage: "10%", difference: "+2 points", ..TWO_SHARES });
    assert!(!p.report().contains("drop"));
}

#[test]
fn separators_in_numbers() {
    let of = |population| calculate(&Input { margin_of_error: "5", population, ..SHARE });
    let p = of("1,500").unwrap();
    assert_eq!((p.population, p.sample_size), (Some(1500.0), 306.0)); // 384.146 / (1 + 383.146 / 1500) = 305.98
    assert_eq!(p.notes, ["population: 1,500 was read as 1500, with a thousands comma."]);
    assert!(of("1.500").unwrap_err().contains("could be 1500 or 1.500"));
    for (text, want) in [("1 500", 1500.0), ("1\u{202f}500", 1500.0), ("1'500", 1500.0), ("1,234,567", 1234567.0), ("1.234.567", 1234567.0), ("15k", 15e3), ("2.3M", 2.3e6), ("5m", 5e6), ("8 billion", 8e9)] {
        assert_eq!(of(text).unwrap().population, Some(want), "{text}");
    }
    assert_eq!(of("100 200").unwrap().notes, ["population: 100 200 was read as 100200."]);
    assert_eq!(of("5m").unwrap().notes, ["population: 5m was read as 5,000,000."]);
    for text in ["1,5", "1.5", "12,34,567", "1 2", "1,5000", "1e6", "abc", "-5", "0", "10-20", "50%", "½", "١٢", "9999999999999"] {
        assert!(of(text).is_err(), "{text}");
    }
    let of = |standard_deviation| calculate(&Input { sample_size: "100", standard_deviation, ..AVERAGE });
    assert_eq!(of("1,500").unwrap().notes, ["standard_deviation: 1,500 was read as 1500, with a thousands comma."]);
    assert_eq!(of("1.500").unwrap().notes, ["standard_deviation: 1.500 was read as 1.500, with a decimal point."]);
    assert!(of("0.125").unwrap().notes.is_empty() && of("0,125").unwrap().notes.is_empty() && of("2,5").unwrap().notes.is_empty());
    assert_eq!(size(Input { margin_of_error: "2,5%", ..SHARE }), 1537.0); // 1536.6
    assert!(error(Input { margin_of_error: "2,500%", ..SHARE }).contains("could be 2.500 or 2500"));
}

/// The size of one group or of both.
#[test]
fn a_sample_size_is_per_group() {
    let p = plan(Input { sample_size: "1000", expected_percentage: "10%", ..TWO_SHARES });
    assert!(p.report().contains("- Sample size: 1,000 per group, 2,000 in total"));
}

#[test]
fn a_percentage_is_not_a_margin_for_an_average() {
    for margin_of_error in ["5%", "5 points"] {
        assert!(error(Input { margin_of_error, standard_deviation: "15", ..AVERAGE }).contains("in the unit you measure in"));
    }
    assert!(error(Input { margin_of_error: "$5", standard_deviation: "15", ..AVERAGE }).contains("Leave out the unit"));
    assert!(error(Input { difference: "5", difference_type: "relative", ..TWO_AVERAGES }).contains("cannot be relative"));
    assert_eq!(size(Input { margin_of_error: "±2.5", standard_deviation: "15", ..AVERAGE }), 139.0);
}

// ---- Fields together ----

#[test]
fn exactly_one_figure_is_left_open() {
    let p = plan(SHARE);
    assert_eq!((p.sample_size, p.notes), (385.0, vec!["margin_of_error is not given, so the usual 5% is used.".to_string()]));
    assert!(error(Input { standard_deviation: "15", ..AVERAGE }).starts_with("margin_of_error is missing"));
    assert!(error(Input { margin_of_error: "5", sample_size: "100", ..SHARE }).contains("both filled in"));
    assert!(error(AVERAGE).starts_with("standard_deviation is missing"));
    assert!(error(TWO_SHARES).starts_with("expected_percentage is missing"));
    assert!(error(Input { expected_percentage: "10", ..TWO_SHARES }).starts_with("difference is missing"));
    assert!(error(TWO_AVERAGES).starts_with("difference is missing"));
    assert!(error(Input { difference: "1", sample_size: "100", ..TWO_AVERAGES }).contains("both filled in"));
}

#[test]
fn none_is_an_empty_field() {
    let p = plan(Input { margin_of_error: "5%", sample_size: "none", standard_deviation: "None", difference: "n/a", power: "none", ..SHARE });
    assert_eq!((p.sample_size, p.notes.len()), (385.0, 0));
}

#[test]
fn fields_of_another_study() {
    assert!(error(Input { margin_of_error: "5", difference: "2", ..SHARE }).contains("set study to compare_percentages"));
    assert!(error(Input { margin_of_error: "5", standard_deviation: "2", ..SHARE }).contains("set study to survey_average"));
    assert!(error(Input { margin_of_error: "5", ..TWO_AVERAGES }).contains("margin_of_error is not used"));
    let p = plan(Input { sample_size: "100", power: "90", sides: "one-sided", response_rate: "20%", ..SHARE });
    assert_eq!(p.notes, ["response_rate is not used here.", "power is not used here.", "sides is not used here."]);
    assert!(error(Input { study: "poll", ..SHARE }).contains("Use one of: survey_percentage, "));
}

#[test]
fn people_to_invite() {
    // 385 / 0.25 = 1540; 80 / 0.1 = 800 has no rounding noise.
    assert_eq!(plan(Input { margin_of_error: "5", response_rate: "25%", ..SHARE }).people_to_invite, Some(1540.0));
    let p = plan(Input { margin_of_error: "5", population: "100", response_rate: "10%", ..SHARE });
    assert_eq!(p.people_to_invite, Some(800.0));
    assert!(p.notes[0].contains("Invite everyone, and get at least 80% of them"), "{:?}", p.notes);
    assert_eq!(plan(Input { difference: "0.5", response_rate: "80", ..TWO_AVERAGES }).people_to_invite, Some(80.0));
    // Per group, so the summary also gives the total.
    let p = plan(Input { expected_percentage: "10%", difference: "2 points", response_rate: "50", ..TWO_SHARES });
    assert_eq!(p.people_to_invite, Some(7682.0));
    assert!(p.summary.ends_with("Invite 7,682 per group, 15,364 in total."), "{}", p.summary);
    assert_eq!(plan(Input { sample_size: "1000 people", ..SHARE }).sample_size, 1000.0);
}

#[test]
fn small_populations_and_samples() {
    for population in ["1", "2", "3"] {
        let p = plan(Input { margin_of_error: "5", population, ..SHARE });
        assert_eq!(Some(p.sample_size), p.population);
        assert!(p.report().contains("this is everyone") && p.notes.is_empty());
    }
    assert_eq!(plan(Input { sample_size: "50", population: "50", ..SHARE }).margin_of_error, Some(0.0));
    assert!(error(Input { sample_size: "51", population: "50", ..SHARE }).contains("larger than population"));
    let p = plan(Input { margin_of_error: "5", expected_percentage: "1%", ..SHARE });
    assert!(p.notes[0].contains("not reliable"));
    assert_eq!(size(Input { margin_of_error: "1000", standard_deviation: "1", population: "5", ..AVERAGE }), 1.0);
    assert_eq!(size(Input { difference: "1000000", ..TWO_AVERAGES }), 2.0);
}

#[test]
fn limits() {
    for margin_of_error in ["0", "0.009%", "51%", "-5%", "5%%", "3 to 5%", "%", ".", "5 %é", "😀", "±"] {
        assert!(calculate(&Input { margin_of_error, ..SHARE }).is_err(), "{margin_of_error}");
    }
    for confidence in ["100", "49.9", "99.99999", "-95", "95-99"] {
        assert!(calculate(&Input { margin_of_error: "5", confidence, ..SHARE }).is_err(), "{confidence}");
    }
    for expected_percentage in ["0%", "100%", "101"] {
        assert!(calculate(&Input { margin_of_error: "5", expected_percentage, ..SHARE }).is_err());
    }
    let long = "9".repeat(200_000);
    assert!(error(Input { margin_of_error: &long, ..SHARE }).len() < 100);
    assert!(error(Input { study: &long, ..SHARE }).len() < 100);
    assert!(calculate(&Input { margin_of_error: "0.01%", confidence: "99.9999", ..SHARE }).is_ok());
    assert!(error(Input { difference: "0.000000001", ..TWO_AVERAGES }).contains("a trillion"));
    assert!(error(Input { margin_of_error: "0.000000001", standard_deviation: "1000000000000", ..AVERAGE }).contains("a trillion"));
    assert!(error(Input { expected_percentage: "10%", difference: "-10 points", ..TWO_SHARES }).contains("must be above 0%"));
    assert!(error(Input { expected_percentage: "10%", difference: "0 points", ..TWO_SHARES }).contains("no difference"));
    assert!(error(Input { difference: "1", confidence: "50", power: "50", ..TWO_AVERAGES }).contains("higher than the significance level"));
}

#[test]
fn numbers_are_shown_without_noise() {
    assert_eq!((plain(0.57 * 100.0), plain(1e12), plain(0.0001)), ("57".into(), "1000000000000".into(), "0.0001".into()));
    assert_eq!((grouped(1234567.5), grouped(999.0), grouped(100000.0)), ("1,234,567.5".into(), "999".into(), "100,000".into()));
    assert_eq!((figure(3.09899), figure(0.0031234), figure(1234.567)), ("3.1".into(), "0.00312".into(), "1,234.57".into()));
    let p = plan(Input { expected_percentage: "10.1%", difference: "0.2 points", ..TWO_SHARES });
    assert_eq!(p.new_percentage, Some(10.3));
    assert!(p.report().contains("10.1% against 10.3% (+0.2 percentage points, +1.98% relative)"), "{}", p.report());
}

#[test]
fn whole_report() {
    let p = plan(Input { margin_of_error: "5%", population: "20,000", response_rate: "25%", ..SHARE });
    // 384.146 / (1 + 383.146 / 20000) = 376.93
    assert_eq!(p.report(), "Sample size: 377 completed responses\n\n- Margin of error: ±5 percentage points\n- Confidence level: 95% (z = 1.960)\n- Expected percentage: 50% (not given, so the most cautious value)\n- Population: 20,000 people\n- To invite: 1,508 people at a response rate of 25%\n\nNotes:\n- population: 20,000 was read as 20000, with a thousands comma.");
}
