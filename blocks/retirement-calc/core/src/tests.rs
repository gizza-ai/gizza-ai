use super::*;

fn base() -> Input<'static> {
    Input { current_age: "35", retirement_age: "65", current_savings: "50000", contribution: "500", ..Input::default() }
}

fn ok(i: Input) -> Projection {
    calculate(&i).unwrap_or_else(|e| panic!("{i:?}: {e}"))
}

fn err(i: Input) -> String {
    calculate(&i).map(|r| r.summary).expect_err(&format!("{i:?}"))
}

/// Microsoft, FV function help page, example 2: FV(12%/12, 12, -1000) = 12,682.50.
#[test]
fn microsoft_fv_example_2() {
    let r = ok(Input { current_age: "40", retirement_age: "41", contribution: "1000", annual_return: "12", inflation: "0", compounding: "monthly", current_savings: "0", ..Input::default() });
    assert_eq!((r.savings_at_retirement, r.total_contributions, r.savings_at_retirement_today), (12682.5, 12000.0, 12682.5));
}

/// financeformulas.net, Future Value of Growing Annuity: a first payment of 2,000 a year,
/// growing 5%, for 5 years at 3% gives 11,700.75.
#[test]
fn financeformulas_growing_annuity() {
    let r = ok(Input { current_age: "40", retirement_age: "45", contribution: "2000", contribution_frequency: "annually", contribution_growth: "5", annual_return: "3", current_savings: "0", ..Input::default() });
    assert_eq!(r.savings_at_retirement, 11700.75);
}

/// Omni Calculator, retirement page: 100 at 5% from age 25 is "over 735" at 65. That is
/// monthly compounding; with 5% a year it is 100 × 1.05^40 = 704.00.
#[test]
fn omni_lump_sum() {
    let i = Input { current_age: "25", retirement_age: "65", current_savings: "100", annual_return: "5", ..Input::default() };
    assert_eq!(ok(Input { compounding: "monthly", ..i }).savings_at_retirement, 735.84);
    assert_eq!(ok(i).savings_at_retirement, 704.0);
}

/// Portland Community College, MTH 105, savings plans: 335.49 a month reaches 500,000 in
/// 30 years at 8% compounded monthly. Pima Open, Topics in Mathematics 6.5: 134.20 a month
/// reaches 200,000 on the same terms.
#[test]
fn college_required_contributions() {
    for (income, contribution, savings) in [("20000", 335.49, 500_000.0), ("8000", 134.2, 200_000.0)] {
        let r = ok(Input { current_age: "35", retirement_age: "65", current_savings: "0", desired_income: income, annual_return: "8", inflation: "0", compounding: "monthly", ..Input::default() });
        let goal = r.goal.unwrap();
        assert_eq!((goal.savings_needed, goal.contribution_needed), (savings, Some(contribution)));
        assert!(!goal.on_track && r.income.is_none());
    }
}

/// 4% is 1/25, so without growth after inflation the money lasts exactly 25 years.
#[test]
fn four_percent_without_real_return_lasts_25_years() {
    for rate in ["0", "3"] {
        let i = Input { current_age: "65", retirement_age: "65", current_savings: "300000", annual_return: rate, inflation: "0", ..Input::default() };
        if rate == "0" {
            assert_eq!(ok(i).income.unwrap().runs_out_age, Some(90.0));
            let income = ok(Input { plan_to_age: "90", ..i }).income.unwrap();
            assert_eq!((income.monthly, income.lasts_to_plan_age, income.balance_at_plan_age), (1000.0, true, 0.0));
        } else {
            assert!(ok(i).income.unwrap().lasts_to_plan_age);
        }
    }
}

/// Computed with a separate Python 3 program in 50-digit `decimal` arithmetic that grows
/// every deposit on its own to retirement. Order: current_age, retirement_age, savings,
/// contribution, frequency, contribution_growth, annual_return, inflation, withdrawal_rate,
/// desired_income, retirement_return, plan_to_age, compounding. Results: savings, in today's
/// money, contributions, monthly income, age it runs out (NAN: it lasts), balance at
/// plan_to_age, savings needed, age the desired income runs out.
#[test]
fn python_decimal_reference() {
    let cases: [([&str; 13], [f64; 8]); 24] = [
    (["25", "50", "250000", "250", "annually", "3.5", "9", "2", "2.5", "95000", "0", "114", "annually"], [2184223.96, 1331351.93, 9737.46, 4550.47, 79.67, 0.00, 6234302.78, 62.42]),
    (["23", "37", "250000", "5999.99", "monthly", "3.5", "9", "2", "4", "40000", "5", "77", "annually"], [3182630.22, 2412035.96, 1272740.90, 10608.77, f64::NAN, 1350082.93, 1319478.76, f64::NAN]),
    (["60", "68", "0", "250", "annually", "3.5", "-2", "2", "4", "95000", "5", "98", "monthly"], [2119.66, 1809.11, 2262.92, 7.07, f64::NAN, 2043.75, 2782691.03, 68.00]),
    (["22", "35", "12500.5", "250", "annually", "0", "0", "3.1", "12", "95000", "8", "50", "annually"], [15750.50, 10590.87, 3250.00, 157.51, 45.67, 0.00, 1177348.43, 35.08]),
    (["29", "74", "12500.5", "1000", "monthly", "2", "4", "2", "2.5", "40000", "5", "92", "annually"], [2152181.94, 882818.15, 862712.52, 4483.71, f64::NAN, 3377616.40, 3900566.73, f64::NAN]),
    (["38", "68", "250000", "1000", "annually", "2", "4", "2", "2.5", "95000", "5", "100", "annually"], [882451.17, 487175.60, 40568.08, 1838.44, f64::NAN, 2029710.87, 6883174.02, 73.58]),
    (["64", "98", "250000", "250", "monthly", "2", "4", "0", "2.5", "12000", "8", "120", "annually"], [1228631.93, 1228631.93, 144101.40, 2559.65, f64::NAN, 4903162.53, 480000.00, f64::NAN]),
    (["30", "34", "1000000", "5999.99", "annually", "0", "6.5", "2", "7.25", "12000", "5", "114", "monthly"], [1322540.83, 1221823.29, 23999.96, 7990.35, 52.00, 0.00, 179161.19, f64::NAN]),
    (["40", "77", "1000000", "5999.99", "annually", "3.5", "6.5", "3.1", "12", "12000", "0", "111", "monthly"], [12402188.69, 4008000.06, 440746.48, 124021.89, 84.50, 0.00, 309435.84, f64::NAN]),
    (["36", "66", "1000000", "1000", "annually", "2", "0", "2", "2.5", "40000", "3", "108", "monthly"], [1040568.08, 574467.34, 40568.08, 2167.85, f64::NAN, 559019.41, 2898178.53, 81.67]),
    (["23", "29", "250000", "250", "monthly", "3.5", "4", "6", "4", "12000", "8", "119", "monthly"], [339764.37, 239520.48, 19650.46, 1132.55, 66.17, 0.00, 425555.73, 55.92]),
    (["68", "71", "1000000", "250", "annually", "3.5", "4", "0", "4", "12000", "8", "85", "annually"], [1125671.31, 1125671.31, 776.56, 3752.24, f64::NAN, 2169301.15, 300000.00, f64::NAN]),
    (["19", "45", "0", "250", "annually", "0", "0", "6", "7.25", "40000", "0", "83", "monthly"], [6500.00, 1428.77, 6500.00, 39.27, 55.33, 0.00, 2510004.39, 45.00]),
    (["31", "52", "1000000", "1000", "monthly", "3.5", "6.5", "6", "4", "95000", "5", "70", "annually"], [4449930.69, 1308971.15, 363233.65, 14833.10, f64::NAN, 2525772.18, 8073963.55, 65.25]),
    (["46", "57", "250000", "5999.99", "monthly", "2", "9", "0", "2.5", "40000", "5", "80", "annually"], [2076204.42, 2076204.42, 876146.05, 4325.43, f64::NAN, 4168850.49, 1600000.00, f64::NAN]),
    (["28", "33", "12500.5", "1000", "annually", "2", "-2", "3.1", "7.25", "95000", "3", "76", "monthly"], [16315.76, 14006.00, 5204.04, 98.57, 46.92, 0.00, 1526437.14, 33.08]),
    (["19", "26", "0", "250", "annually", "0", "0", "3.1", "2.5", "12000", "3", "97", "monthly"], [1750.00, 1413.28, 1750.00, 3.65, 66.08, 0.00, 594363.18, 26.08]),
    (["36", "44", "12500.5", "5999.99", "monthly", "3.5", "9", "3.1", "7.25", "40000", "0", "106", "annually"], [945452.37, 740577.19, 651720.36, 5712.11, 55.58, 0.00, 704354.52, 58.83]),
    (["28", "38", "1000000", "5999.99", "monthly", "3.5", "9", "0", "7.25", "40000", "0", "111", "annually"], [3670715.25, 3670715.25, 844658.90, 22177.24, 51.75, 0.00, 551724.14, f64::NAN]),
    (["58", "87", "0", "1000", "annually", "0", "9", "6", "2.5", "40000", "3", "93", "monthly"], [132903.39, 24528.22, 29000.00, 276.88, f64::NAN, 133785.80, 8669420.64, 87.58]),
    (["30", "36", "1000000", "1000", "annually", "3.5", "4", "6", "4", "12000", "3", "41", "annually"], [1272531.76, 897084.68, 6550.15, 4241.77, f64::NAN, 1166672.76, 425555.73, f64::NAN]),
    (["63", "76", "250000", "250", "monthly", "0", "9", "6", "2.5", "40000", "8", "111", "annually"], [838107.60, 392937.55, 39000.00, 1746.06, f64::NAN, 4635782.88, 3412685.22, 87.08]),
    (["20", "29", "1000000", "5999.99", "monthly", "2", "-2", "0", "2.5", "40000", "3", "68", "monthly"], [1480083.06, 1480083.06, 702332.08, 3083.51, f64::NAN, 2020208.69, 1600000.00, f64::NAN]),
    (["50", "74", "12500.5", "5999.99", "monthly", "0", "6.5", "0", "2.5", "40000", "8", "87", "annually"], [4085456.96, 4085456.96, 1727997.12, 8511.37, f64::NAN, 8821435.17, 1600000.00, f64::NAN]),
    ];
    for (i, want) in cases {
        let r = ok(Input {
            current_age: i[0], retirement_age: i[1], current_savings: i[2], contribution: i[3], contribution_frequency: i[4], contribution_growth: i[5], annual_return: i[6],
            inflation: i[7], withdrawal_rate: i[8], desired_income: i[9], retirement_return: i[10], plan_to_age: i[11], compounding: i[12], schedule: "yearly",
        });
        let goal = r.goal.as_ref().unwrap();
        let (monthly, out, left) = r.income.as_ref().map_or((0.0, None, 0.0), |n| (n.monthly, n.runs_out_age, n.balance_at_plan_age));
        let got = [r.savings_at_retirement, r.savings_at_retirement_today, r.total_contributions, monthly, out.unwrap_or(f64::NAN), left, goal.savings_needed, goal.runs_out_age.unwrap_or(f64::NAN)];
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < 0.011 || g.is_nan() && w.is_nan(), "{i:?}\n{got:?}\n{want:?}");
        }
        assert_eq!(goal.on_track, r.savings_at_retirement >= goal.savings_needed);
        // The advice works: the contribution reaches the goal, two cents less does not (half a cent counts as reached), and so does the age.
        if let Some(c) = goal.contribution_needed.filter(|c| *c > 0.0) {
            let with = |c: f64| ok(Input { current_age: i[0], retirement_age: i[1], current_savings: i[2], contribution: &format!("{c:.2}0"), contribution_frequency: i[4], contribution_growth: i[5], annual_return: i[6], inflation: i[7], withdrawal_rate: i[8], desired_income: i[9], compounding: i[12], plan_to_age: "120", ..Input::default() }).goal.unwrap().on_track;
            assert!(with(c) && !with(c - 0.02), "{i:?} {c}");
        }
        if let Some(a) = goal.earliest_retirement_age {
            let at = |a: u32| ok(Input { current_age: i[0], retirement_age: &a.to_string(), current_savings: i[2], contribution: i[3], contribution_frequency: i[4], contribution_growth: i[5], annual_return: i[6], inflation: i[7], withdrawal_rate: i[8], desired_income: i[9], compounding: i[12], plan_to_age: "120", ..Input::default() }).goal.unwrap().on_track;
            assert!(at(a), "{i:?} {a}");
            assert!(a.to_string() == i[0] || !at(a - 1), "{i:?} {a}");
        }
    }
}

#[test]
fn report() {
    let r = ok(Input { current_savings: "$50000", desired_income: "40000", ..base() });
    println!("{}\n\n{}", r.report(), r.summary);
    let text = r.report();
    for part in ["Savings at age 65: $774,431\n", "In today's money: $319,055\n", "or $2,581 a month", "runs out at age 74 and 2 months", "Savings needed at 4%: $2,427,262", "$774,431"] {
        assert!(text.contains(part), "{part}");
    }
    assert!(text.lines().all(|l| l == l.trim_end()));
    let ages: Vec<u32> = r.schedule.iter().map(|r| r.age).collect();
    assert_eq!(ages, [35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85, 90, 95]);
    assert_eq!(ok(Input { schedule: "yearly", ..base() }).schedule.len(), 61);
    assert!(ok(Input { schedule: "none", ..base() }).schedule.is_empty());
}

/// Two readings and no way to tell: refused, and the message names both or the fix.
#[test]
fn ambiguous_input_is_refused() {
    for (i, message) in [
        (Input { current_savings: "1.500", ..base() }, "could be 1500 or 1.500"),
        (Input { current_savings: "1.500k", ..base() }, "could be 1500k or 1.500k"),
        (Input { annual_return: "0.07", ..base() }, "could be 0.07% or 7%"),
        (Input { withdrawal_rate: "0,04", ..base() }, "could be 0.04% or 4%"),
        (Input { inflation: "-0.5", ..base() }, "could be -0.5% or -50%"),
        (Input { contribution: "6000 a year", ..base() }, "contribution_frequency"),
        (Input { contribution: "500/month", ..base() }, "contribution_frequency"),
        (Input { contribution: "10%", ..base() }, "10% of a salary"),
        (Input { desired_income: "80%", ..base() }, "80% of an income"),
        (Input { desired_income: "3000 per month", ..base() }, "multiply a monthly amount by 12"),
        (Input { retirement_age: "30", ..base() }, "not the number of years until then"),
        (Input { retirement_age: "2055", ..base() }, "looks like a year"),
        (Input { current_age: "1990", ..base() }, "looks like a year"),
        (Input { withdrawal_rate: "40000", ..base() }, "use desired_income"),
        (Input { current_savings: "5 KR", ..base() }, "not a currency this tool knows"),
        (Input { current_savings: "(500)", ..base() }, "brackets"),
        (Input { current_savings: "20 000", ..base() }, "one number or several"),
        (Input { current_savings: "20000, 5000", ..base() }, "one number or several"),
        (Input { current_savings: "$500", contribution: "€5", ..base() }, "Convert them to one currency"),
        (Input { annual_return: "5-7", ..base() }, "Enter one number"),
    ] {
        let e = err(i);
        assert!(e.contains(message), "{e}");
    }
}

/// Read the usual way, and the result says so.
#[test]
fn chosen_reading_is_noted() {
    for (i, savings, note) in [
        (Input { current_savings: "1,500", ..base() }, 1500.0, "read as 1500, with a thousands comma"),
        (Input { current_savings: "12,5", ..base() }, 12.5, "read as 12.5, with a decimal comma"),
        (Input { current_savings: "1.2M", ..base() }, 1.2e6, "read as 1.2 million"),
        (Input { inflation: "2,5", ..base() }, 50000.0, "read as 2.5%"),
        (Input { inflation: "1,500", ..base() }, 50000.0, "read as 1.5%"),
    ] {
        let r = ok(i);
        assert_eq!(r.starting_savings, savings);
        assert!(r.notes.iter().any(|n| n.contains(note)), "{:?}", r.notes);
    }
    // Always stated: period of the contribution, and whether the return includes inflation.
    let r = ok(Input { contribution: "6000", ..base() });
    assert!(r.assumptions.iter().any(|a| a.contains("6,000 at the end of every month (72,000 a year)")), "{:?}", r.assumptions);
    assert!(r.assumptions[0].contains("6% a year before inflation") && r.assumptions[0].contains("2.91% after inflation"));
}

#[test]
fn accepted_forms() {
    for (text, value) in [("$1,234,567.89", 1234567.89), ("1.234.567,89 €", 1234567.89), ("12,34,567", 1234567.0), ("CHF 1’234.50", 1234.5), ("1\u{a0}500 kr", 1500.0), ("50k", 50000.0), ("€2k", 2000.0), ("1.5 million", 1.5e6), ("0.5", 0.5), ("+7", 7.0)] {
        assert_eq!(ok(Input { current_age: "65", current_savings: text, contribution: "", ..base() }).starting_savings, value, "{text}");
    }
    for (text, value) in [("7", "7%"), ("7%", "7%"), ("7 %", "7%"), ("7 percent", "7%"), ("0.5%", "0.5%"), ("0", "0%"), ("\u{2212}2", "-2%"), ("7.125", "7.125%"), ("7.0", "7%")] {
        let r = ok(Input { annual_return: text, ..base() });
        assert!(r.assumptions[0].starts_with(&format!("Return until retirement: {value} a year")), "{text} {}", r.assumptions[0]);
    }
    assert_eq!(ok(Input { current_age: "035", retirement_age: "65.0", ..base() }).years_to_retirement, 30);
}

#[test]
fn edges() {
    // Already retired: contributions do not count.
    let r = ok(Input { current_age: "65", ..base() });
    assert_eq!((r.savings_at_retirement, r.total_contributions), (50000.0, 0.0));
    assert!(r.notes[0].contains("no contributions"));
    // Yen and dinar.
    assert_eq!(ok(Input { current_savings: "¥1000", contribution: "", annual_return: "1", retirement_age: "36", ..base() }).savings_at_retirement, 1010.0);
    assert_eq!(ok(Input { current_savings: "1.2345 KWD", contribution: "", annual_return: "0", ..base() }).savings_at_retirement, 1.235);
    // Everything lost, or withdrawn within a year.
    let r = ok(Input { annual_return: "-50", current_savings: "0.01", contribution: "0", ..base() });
    assert_eq!((r.savings_at_retirement, r.total_growth), (0.0, -0.01));
    assert!(!r.report().contains("-0 ") && !r.report().contains("NaN") && !r.report().contains("inf "), "{}", r.report());
    assert_eq!(ok(Input { withdrawal_rate: "100", annual_return: "0", ..base() }).income.unwrap().runs_out_age, Some(66.0));
    // A goal without savings.
    let r = ok(Input { current_savings: "0", contribution: "", desired_income: "40000", ..base() });
    assert!(r.income.is_none() && r.goal.as_ref().unwrap().earliest_retirement_age.is_none());
    // Retired now: no second amount in today's money, which is the same.
    let r = ok(Input { current_age: "65", current_savings: "600000", desired_income: "20000", schedule: "none", ..base() });
    assert!(!r.report().contains("($") && !r.report().contains("In today's money:") && r.summary.starts_with("At age 65 you have 600,000. Taking out 4% in the first year gives 2,000 a month, and"), "{}", r.report());
    // Limits.
    for (i, message) in [
        (Input { current_savings: " ", ..base() }, "0 if nothing"),
        (Input { current_savings: "0", contribution: "", ..base() }, "nothing to project"),
        (Input { current_age: "101", ..base() }, "from 0 to 100"),
        (Input { current_age: "-1", ..base() }, "whole years"),
        (Input { current_age: "35.5", ..base() }, "whole years"),
        (Input { plan_to_age: "65", ..base() }, "higher than retirement_age"),
        (Input { plan_to_age: "121", ..base() }, "from 1 to 120"),
        (Input { annual_return: "51", ..base() }, "from -50% to 50%"),
        (Input { withdrawal_rate: "0", ..base() }, "from 0.1% to 100%"),
        (Input { contribution_growth: "-1", ..base() }, "from 0% to 50%"),
        (Input { current_savings: "-1", ..base() }, "is negative"),
        (Input { current_savings: "999999999999", annual_return: "50", ..base() }, "10 trillion"),
        (Input { desired_income: "999999999999", ..base() }, "10 trillion"),
        (Input { current_savings: "1000000M", ..base() }, "too large"),
        (Input { contribution_frequency: "weekly", ..base() }, "monthly or annually"),
        (Input { schedule: "all", ..base() }, "five_years, yearly or none"),
    ] {
        let e = err(i);
        assert!(e.contains(message), "{e}");
    }
    let long = "9".repeat(200_000);
    let odd = ["é😀", "٣", "%", ",", ".", "-", "$", "1e5", "NaN", "inf", "€€5", "5😀", "k", "1.2.3,4,5", "\u{a0}", "'", "5%%", &long];
    for text in odd {
        for i in [
            Input { current_age: text, ..base() },
            Input { current_savings: text, ..base() },
            Input { annual_return: text, ..base() },
            Input { compounding: text, ..base() },
        ] {
            if let Err(e) = calculate(&i) {
                assert!(e.chars().count() < 400, "{e}");
            } else {
                assert_eq!(text, "\u{a0}");
            }
        }
    }
}

/// The parts of the total add up, as text and as numbers.
#[test]
fn parts_add_up() {
    for savings in ["0.333", "1234.56", "9999.99", "87654.321"] {
        let savings = format!("{savings}0");
        let r = ok(Input { current_savings: &savings, contribution: "33.33", ..base() });
        assert!((r.starting_savings + r.total_contributions + r.total_growth - r.savings_at_retirement).abs() < 0.001);
    }
}
