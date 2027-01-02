use super::*;

fn calc(v: [&str; 4]) -> Result<Decay, String> {
    let [start_amount, remaining_amount, elapsed_time, half_life] = v;
    calculate(&Input { start_amount, remaining_amount, elapsed_time, half_life })
}

fn ok(v: [&str; 4]) -> Decay {
    calc(v).unwrap_or_else(|e| panic!("{v:?}: {e}"))
}

fn err(v: [&str; 4]) -> String {
    calc(v).map(|d| d.report).expect_err(&format!("{v:?}"))
}

/// Rounded to as many significant digits as the source prints.
fn printed(value: f64, digits: usize) -> f64 {
    format!("{value:.*e}", digits - 1).parse().unwrap()
}

/// Printed answers of the OpenStax textbook, Chemistry 2e, section 21.3, "Radioactive Decay"
/// (https://openstax.org/books/chemistry-2e/pages/21-3-radioactive-decay, 2026-12-31).
/// Example 21.5 calculates with the rounded constant 0.132 per year, so the test does too.
#[test]
fn openstax_chemistry_examples() {
    for (example, input, answer, digits) in [
        ("21.5 a, decay constant of Co-60", ["", "", "", "5.27 y"], 0.132, 3),
        ("21.5 b, percent left after 15 y", ["", "", "15 y", "0.132 y^-1"], 13.8, 3),
        ("21.5 c, time until 2.00% is left", ["", "2.00%", "", "0.132 per year"], 29.6, 3),
        ("21.5 check, Rn-222", ["0.750 g", "0.100 g", "", "3.823 days"], 11.1, 3),
        ("21.6, Dead Sea Scrolls", ["13.6 disintegrations/min/g", "10.8 disintegrations/min/g", "", "5730 years"], 1910.0, 3),
        ("21.6 check, King Tut", ["13.6 dpm/g", "9.07 dpm/g", "", "5730 years"], 3350.0, 3),
        ("21.7, U-238 in a rock", ["5.25e-7 mol", "4.03×10⁻⁷ mol", "", "4.5e9 y"], 1.7e9, 2),
        ("figure 21.10, Co-60 after two half-lives", ["", "25%", "", "5.27 y"], 10.54, 4),
        ("figure 21.10, Co-60 after three half-lives", ["10 g", "", "15.81 y", "5.27 y"], 1.25, 3),
    ] {
        let value = ok(input).value.unwrap();
        assert_eq!(printed(value, digits), answer, "example {example}: {value}");
    }
}

/// Printed answers of OpenStax College Physics 2e, section 31.5, "Half-Life and Activity"
/// (https://openstax.org/books/college-physics-2e/pages/31-5-half-life-and-activity, 2026-12-31).
#[test]
fn openstax_physics_examples() {
    // Example 31.4, Shroud of Turin: 92% of the carbon-14 is left. Printed: 690 y.
    assert_eq!(printed(ok(["", "92%", "", "5730 y"]).value.unwrap(), 2), 690.0);
    // "if ten half-lives have passed ... This reduces it to N/1024"
    assert_eq!(ok(["1024", "", "10 half-lives", ""]).value, Some(1.0));
    // "declines to 0.500 mCi in one half-life, to 0.250 mCi in two, to 0.125 mCi in three"
    for (n, left) in [("1", 0.5), ("2", 0.25), ("3", 0.125)] {
        assert_eq!(ok(["1.00 mCi", "", &format!("{n} half-lives"), ""]).value, Some(left));
    }
    // Example 31.5: 6.52e13 nuclei of carbon-14 have an activity of 250 decays per second.
    let per_second = ok(["", "", "", "5730 y"]).decay_constant_per_second.unwrap();
    assert_eq!(printed(6.52e13 * per_second, 3), 250.0);
}

/// Printed examples of other calculators, all read on 2026-12-31.
#[test]
fn printed_examples_of_other_calculators() {
    // https://www.omnicalculator.com/chemistry/half-life
    assert_eq!(printed(ok(["2.5 kg", "2.1 kg", "5 minutes", ""]).value.unwrap(), 4), 19.88);
    // https://www.calculator.net/half-life-calculator.html
    assert_eq!(ok(["", "25%", "", "5,730 years"]).value, Some(11460.0));
    // https://www.inchcalculator.com/half-life-calculator/: about 15,680 years
    assert_eq!(printed(ok(["100", "15", "", "5730 years"]).value.unwrap(), 4), 15680.0);
}

/// Reference values from a Python 3 script with `decimal` at 60 digits, which shares no
/// code with this tool: random values and units, seed 20261231.
#[test]
fn python_decimal_reference() {
    for (input, expected) in [
        (["957.3 Bq", "0.00000322485 mCi", "719.56 s", ""], 2.39523e2),
        (["", "3960.0 Bq", "3.92221E+20 ms", "234.7152 million years"], 3.45109e19),
        (["1812.0 mg", "1.01876E+6 ug", "137.2068 s", ""], 1.65156e2),
        (["1414.234 ug/L", "", "4821.73 s", "262.3 s"], 4.13844e-3),
        (["", "147.0 MBq", "8.29951E-8 million years", "15.8455 h"], 9.74763e15),
        (["4533.97 ng/mL", "2.59012 mg/L", "", "134.64 s"], 1.08756e2),
        (["3266.5 MBq", "", "6.25876E+8 s", "245.2655 weeks"], 1.75367e2),
        (["3823.1234 kg", "496240 g", "404.3171 ms", ""], 1.37259e2),
        (["3349.155 mg", "", "0.00106415 h", "205.463 ms"], 8.16790e-3),
        (["2406.0 g", "1.49694E+9 ug", "", "219.64 years"], 1.50370e2),
        (["3304.7 Bq", "0.0880798 uCi", "220.99 h", ""], 1.09885e4),
        (["1449.885 ng/mL", "1.09794 mg/L", "", "667.15 s"], 2.67620e2),
        (["740.89 ng/mL", "58.4141 ng/mL", "", "136.1 months"], 4.98789e2),
        (["994.8 mg/L", "899963 ng/mL", "687.581 months", ""], 4.75700e3),
        (["3024.0 MBq", "", "0.00594981 million years", "193.33 years"], 1.64536e-6),
        (["1607.62 Bq", "", "1.63087E+11 s", "321.0 years"], 2.28967e-2),
        (["53.759 mCi", "", "0.0428805 weeks", "637.0 s"], 2.98293e-11),
        (["969.11 MBq", "2726.97 uCi", "351.482 days", ""], 1.07692e2),
        (["1270.0 MBq", "624.055 MBq", "", "75.9 years"], 7.78038e1),
        (["2998.0 ug", "", "3.88458E+8 ms", "283.0 min"], 3.89092e-4),
        (["3559.4 mg/L", "1.75389E+6 ng/mL", "", "649.7816 years"], 6.63476e2),
        (["33.0 ug/L", "", "16395.3 s", "605.2491 s"], 2.31237e-7),
        (["1993.1872 Bq", "0.0467575 uCi", "301.4 million years", ""], 1.47541e3),
        (["", "4579.059 ug/L", "0.000257852 days", "569.3025 ms"], 2.76013e15),
    ] {
        assert_eq!(ok(input).value, Some(expected), "{input:?}");
    }
}

/// By definition: 24 h are three half-lives of 8 h, and 80 ÷ 2^3 = 10.
/// ln 2 ÷ 8 = 0.0866434 and 8 ÷ ln 2 = 11.5416 (bc -l).
#[test]
fn full_report() {
    let d = ok(["80 mg", "solve", "1 day", "8 h"]);
    assert_eq!(
        d.report(),
        "Remaining amount: 10 mg\n\nStart amount: 80 mg\nDecayed amount: 70 mg\nRemaining: 12.5%\nDecayed: 87.5%\nElapsed time: 1 day (24 h)\nHalf-life: 8 h\n\
         Number of half-lives: 3\nDecay constant (ln 2 ÷ half-life): 0.0866434 per hour (2.40676e-5 per second)\nMean lifetime (half-life ÷ ln 2): 11.5416 h\n\n\
         Calculation: remaining amount = start amount × (1/2)^(elapsed time ÷ half-life) = 80 mg × (1/2)^(1 day ÷ 8 h) = 80 mg × (1/2)^3 = 10 mg"
    );
    assert_eq!((d.elapsed_seconds, d.half_life_seconds, d.fraction_remaining), (Some(86400.0), Some(28800.0), Some(0.125)));
}

/// 1 year is 365.25 days, a month a twelfth of it, 1 Ci is 3.7e10 Bq.
#[test]
fn units_are_converted() {
    for (input, result) in [
        (["8 g", "", "365.25 days", "1 year"], "4 g"),
        (["8 g", "", "1 year", "12 months"], "4 g"),
        (["8 g", "", "30.4375 days", "1 month"], "4 g"),
        (["8 g", "", "1 million years", "1e6 a"], "4 g"),
        (["8 g", "", "4.5 billion years", "4.5 Gyr"], "4 g"),
        (["8 g", "", "1 h 30 min", "90 min"], "4 g"),
        (["8 g", "", "1 hour, 30 minutes and 30 seconds", "5430 s"], "4 g"),
        (["8 g", "", "2 weeks", "7 d"], "2 g"),
        (["8 g", "", "1 century", "5 decades"], "2 g"),
        (["8 g", "", "3 half-lives", "5 h"], "1 g"),
        (["1 mCi", "18.5 MBq", "", "110 min"], "110 min"),
        (["1 mg/L", "250 ug/l", "", "6 h"], "12 h"),
        (["1 mg", "500 mcg", "", "6 h"], "6 h"),
        (["", "2 µmol", "6 h", "2 h"], "16 µmol"),
        (["0.5 M", "250 mM", "", "6 h"], "6 h"),
        (["100%", "", "6 h", "2 h"], "12.5%"),
        (["80", "", "6", "2"], "10"),
        (["", "50%", "0.0001 years", ""], "0.0001 years (52.596 min)"),
    ] {
        assert_eq!(ok(input).result, result, "{input:?}");
    }
    assert!(ok(["8 g", "", "1 year", "1 year"]).notes.iter().any(|n| n.contains("365.25 days")));
    assert!(ok(["8 g", "", "1 month", "1 day"]).notes.iter().any(|n| n.contains("30.4375 days")));
}

/// Text that a person could mean in two ways and that has no usual reading.
#[test]
fn ambiguous_input_is_rejected() {
    for (input, message) in [
        (["80 mg", "", "5 m", "2 h"], "Write 5 min, 5 months or 5 million years"),
        (["80 mg", "", "5 h", "2 M"], "minutes or months"),
        (["80 mg", "25", "", "2 h"], "Write 25 mg or 25%, whichever you mean"),
        (["80 mg", "0.5", "", "2 h"], "Write 0.5 mg or 50%, whichever you mean"),
        (["", "25", "", "2 h"], "If you mean 25% of it, write 25%"),
        (["80", "25 mg", "", "2 h"], "such as 80 mg"),
        (["80 mg", "", "5", "2 h"], "Write the unit, such as 5 h"),
        (["80 mg", "", "5 h", "2"], "Write the unit, such as 2 h"),
        (["80 mg", "60 mg decayed", "", "2 h"], "Enter what is left"),
        (["12,5 g", "3,125 g", "", "2 h"], "unclear if 3,125"),
        (["12,5 g", "", "1.500 h", "2 h"], "unclear if 1.500"),
        (["80 mg", "", "5 h", "5% per year"], "such as 95%"),
        (["80 mg", "", "1:30", "2 h"], "1 h 30 min"),
        (["80 mg", "", "1 h 30", "2 h"], "without a unit"),
        (["80 mg", "", "5 730 years", "2 h"], "without spaces"),
        (["80 mg", "", "5-6 h", "2 h"], "ranges"),
        (["80 mg", "", "5 Ms", "2 h"], "capital letters matter"),
        (["80 mg", "", "5 ma", "2 h"], "write Ma"),
        (["5 1/2 mg", "", "5 h", "2 h"], "not one number"),
        (["80 mg", "", "2026-01-01", "2 h"], "between two dates"),
        (["80 mg", "", "01/02/2026", "2 h"], "is not a time"),
        (["80 MG", "25 mg", "", "2 h"], "same capital letters"),
        (["80 mg caffeine", "25 mg", "", "2 h"], "without names of substances"),
    ] {
        let e = err(input);
        assert!(e.contains(message), "{input:?}: {e}");
    }
}

/// Text with a usual reading: the notes say which was used.
#[test]
fn chosen_reading_is_noted() {
    for (input, result, message) in [
        (["80 mg", "25%", "", "2 h"], "4 h", "25% was read as the share that remains, so 75% has decayed"),
        (["80 mg", "75% decayed", "", "2 h"], "4 h", "75% decayed means that 25% remains"),
        (["80 mg", "1/4", "", "2 h"], "4 h", "1/4 was read as the share of the start amount that remains"),
        (["", "0.25", "", "2 h"], "4 h", "0.25 was read as a fraction"),
        (["200", "50", "", "2 h"], "4 h", "not as a percentage"),
        (["80%", "20%", "", "2 h"], "4 h", "same scale"),
        (["80 mg", "", "5,730 years", "5730 years"], "40 mg", "5,730 was read as 5730"),
        (["80 mg", "", "2,5 h", "2.5 h"], "40 mg", "2,5 was read as 2.5"),
        (["80 mg", "", "2 h", "0.693147180559945 per hour"], "20 mg", "read as the decay constant"),
        (["80 mg", "", "2 h", "mean 1.44269504088896 h"], "20 mg", "read as the mean lifetime"),
        (["1 g", "250 mg", "", "2 h"], "4 h", "250 mg was converted to 0.25 g"),
        (["80", "", "4", "2"], "20", "The times have no unit"),
    ] {
        let d = ok(input);
        assert_eq!(d.result, result, "{input:?}");
        assert!(d.notes.iter().any(|n| n.contains(message)), "{input:?}: {:?}", d.notes);
    }
    // Nothing is unclear here.
    assert!(ok(["80 mg", "25% left", "", "2 h"]).notes.is_empty());
}

#[test]
fn rates_and_lifetimes() {
    for text in ["0.5 per day", "0.5/day", "0.5 /d", "0.5 1/day", "0.5 day^-1", "0.5 d⁻¹", "0.5 days-1", "5e-1 per day"] {
        assert_eq!(ok(["", "", "", text]).value, Some(0.5), "{text}");
    }
    for text in ["mean 5 days", "mean lifetime 5 days", "tau = 5 d", "τ=5 days", "Mean life: 5 days"] {
        assert_eq!(ok(["", "", "", text]).mean_lifetime.unwrap(), "5 days", "{text}");
    }
    for (input, message) in [
        (["", "", "0.5 per day", "2 h"], "is a rate"),
        (["", "", "", "0.5 per dog"], "not a decay constant"),
        (["", "", "", "0.5 mg per day"], "not a decay constant"),
        (["", "", "", "0.5 per m"], "not a decay constant"),
        (["", "", "", "1/2 y"], "not a decay constant"),
        (["", "", "", "0 per day"], "half_life is 0"),
    ] {
        let e = err(input);
        assert!(e.contains(message), "{input:?}: {e}");
    }
}

#[test]
fn impossible_values() {
    for (input, message) in [
        (["10 g", "20 g", "", "2 h"], "check that the two are not swapped"),
        (["10 mg", "1 g", "", "2 h"], "larger than the start amount"),
        (["10 g", "101%", "", "2 h"], "more than 100%"),
        (["101%", "", "1 h", "2 h"], "more than 100%"),
        (["0 g", "", "1 h", "2 h"], "start_amount is 0"),
        (["10 g", "0 g", "", "2 h"], "never reaches exactly 0"),
        (["10 g", "0%", "", "2 h"], "never reaches exactly 0"),
        (["10 g", "100% decayed", "", "2 h"], "never reaches exactly 0"),
        (["10 g", "120% decayed", "", "2 h"], "never reaches exactly 0"),
        (["10 g", "0/5", "", "2 h"], "not a possible share"),
        (["10 g", "5/4", "", "2 h"], "not a possible share"),
        (["10 g", "", "1 h", "0 h"], "half_life is 0"),
        (["10 g", "", "1 h", "0 h 0 min"], "half_life is 0"),
        (["-10 g", "", "1 h", "2 h"], "start_amount cannot be negative"),
        (["10 g", "-1 g", "", "2 h"], "remaining_amount cannot be negative"),
        (["10 g", "", "\u{2212}1 h", "2 h"], "enter the later one as remaining_amount"),
        (["10 g", "", "1 h", "-2 h"], "half_life cannot be negative"),
        (["10 g", "10 g", "1 h", ""], "nothing has decayed"),
        (["10 g", "5 g", "0 h", ""], "elapsed_time is 0"),
        (["10 g", "5 L", "", "2 h"], "cannot be converted"),
        (["7 pH", "", "1 h", "2 h"], "does not halve"),
        (["10 h", "", "1 h", "2 h"], "is a time"),
        (["10 g", "", "1 mg", "2 h"], "That is an amount"),
        (["", "1 g", "2000 h", "1 h"], "larger than 1e300"),
        (["1e31 g", "", "1 h", "2 h"], "out of range"),
        (["10 g", "", "1e-99999999999999999999 h", "2 h"], "out of range"),
    ] {
        let e = err(input);
        assert!(e.contains(message), "{input:?}: {e}");
    }
}

#[test]
fn missing_and_superfluous_values() {
    for (input, message) in [
        (["80 mg", "10 mg", "24 h", "8 h"], "They fit together"),
        (["80 mg", "20 mg", "24 h", "8 h"], "do not fit together: by the times 12.5% remains, by the amounts 25%"),
        (["", "25%", "24 h", "8 h"], "To calculate the start amount"),
        (["80 mg", "", "", "8 h"], "One more value is needed: the elapsed time or the remaining amount"),
        (["", "10 mg", "", "8 h"], "One more value is needed: the elapsed time or the start amount"),
        (["80 mg", "", "8 h", ""], "One more value is needed: the half-life or the remaining amount"),
        (["", "", "8 h", ""], "One more value is needed: the half-life"),
        (["80 mg", "", "", ""], "One more value is needed: the remaining amount"),
        (["", "", "", ""], "Not enough values"),
    ] {
        let e = err(input);
        assert!(e.contains(message), "{input:?}: {e}");
    }
    for (input, solved_for, result) in [
        (["80 mg", "10 mg", "", ""], "number_of_half_lives", "3"),
        (["", "", "24 h", "8 h"], "percent_remaining", "12.5%"),
        (["", "", "", "10 s"], "decay_constant", "0.0693147 per second"),
        (["10 g", "10 g", "", "2 h"], "elapsed_time", "0 h"),
        (["10 g", "", "0 h", "2 h"], "remaining_amount", "10 g"),
    ] {
        let d = ok(input);
        assert_eq!((d.solved_for, d.result.as_str()), (solved_for, result), "{input:?}");
    }
}

/// Expected values from bc -l: 80 × 2^-1000 = 7.46611e-300, and 100 × 2^-1100 is far below 1e-300.
#[test]
fn very_small_remainders_are_not_zero() {
    let d = ok(["80 mg", "", "1000 h", "1 h"]);
    assert_eq!((d.result.as_str(), d.value), ("7.46611e-300 mg", Some(7.46611e-300)));
    let d = ok(["100 mg", "", "1100 h", "1 h"]);
    assert_eq!((d.result.as_str(), d.value, d.fraction_remaining), ("less than 1e-300 mg", None, None));
    assert_eq!((d.percent_remaining.as_deref(), d.percent_decayed.as_deref()), (Some("less than 1e-300%"), Some("just under 100%")));
    assert_eq!(d.decayed_amount.as_deref(), Some("just under 100 mg"));
    assert!(d.notes[0].contains("in practice nothing is left"), "{:?}", d.notes);
    // 2^-1100 alone underflows, 1e30 × 2^-1090 = 7.7e-299 does not.
    assert!(ok(["1e30 g", "", "1090 h", "1 h"]).value.is_some());
    let d = ok(["1e-30 g", "", "1e30 billion years", "1e-30 fs"]);
    assert_eq!(d.value, None);
}

#[test]
fn very_little_decay_is_not_none() {
    let d = ok(["80 mg", "", "1 ns", "8 h"]);
    assert_eq!((d.result.as_str(), d.percent_remaining.as_deref()), ("just under 80 mg", Some("just under 100%")));
    // 80 × ln 2 × 1e-9 ÷ 28800 = 1.92541e-12
    assert_eq!(d.decayed_amount.as_deref(), Some("1.92541e-12 mg"));
    // 8 h × 1e-12 ÷ ln 2 = 1.15416e-11 h, from all the digits that were typed.
    assert_eq!(ok(["", "99.9999999999%", "", "8 h"]).value, Some(1.15416e-11));
    // log2(1e12) × 8 h = 318.905 h
    assert_eq!(ok(["", "99.9999999999% decayed", "", "8 h"]).value, Some(318.905));
    // log2(1e22) = 73.0824 half-lives, although a float cannot tell this from 100%.
    assert_eq!(ok(["", "99.99999999999999999999% decayed", "", "1 h"]).value, Some(73.0824));
    // 0.3 g and 300 mg differ in binary, not in fact.
    assert_eq!(ok(["0.3 g", "300 mg", "", "8 h"]).result, "0 h");
}

#[test]
fn any_text_is_handled() {
    let long = "9".repeat(MAX_CHARS + 1);
    assert!(err([&long, "", "1 h", "2 h"]).contains("at most 100 characters"));
    let edge = format!("0.{} g", "1".repeat(MAX_CHARS - 4));
    assert_eq!(ok([&edge, "", "2 h", "2 h"]).value, Some(0.0555556));
    for text in [
        "é", "µ", "5 é", "5 µ", "💧", "1/💧", "5‰", "/", "%", "x", "10^", "10^-", "1e", "e", "-1", "⁻¹", "5⁻¹", "5 ⁻¹", "5 é⁻¹", " per ", "5 per", "5 per ", "½", "５ h", ",", ".", "1,,5", "5.", ".5 h",
        "\u{0}", "5 h\u{301}", "mean", "tau", "τ", "τ é", "mean é", "decayed", "% decayed", "é decayed", "5é decayed", "left", "half-lives", "é half-lives", "1/2/3", "1 h 1 h", "1 h 1", "1 h é 1 min", "5 İ", "1/0", "+", "+ 5 h", "10⁻³ h", "1.5 × 10⁻³ h",
    ] {
        for i in 0..4 {
            for blank in 0..4 {
                let mut input = ["5 g", "1 g", "1 h", "5 h"];
                input[blank] = "";
                input[i] = text;
                let _ = calc(input);
            }
        }
    }
    assert_eq!(ok(["1.5 × 10⁻³ g", "", "10⁻³ h", "0.001 h"]).result, "0.00075 g");
}
