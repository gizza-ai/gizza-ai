//! Expected values come from outside this code; each test names its source.
use super::*;

const NONE: Input = Input { solve_for: "", mode: "", periods: "", rate: "", present_value: "", payment: "", future_value: "", payments_per_year: "", timing: "", compounds_per_year: "" };

pub fn with(f: impl Fn(&mut Input<'static>)) -> Input<'static> {
    let mut input = NONE;
    f(&mut input);
    input
}

/// solve_for, N, rate, PV, PMT, FV; payments a year, timing, compounding; the answer and its tolerance.
type Case = (&'static str, [&'static str; 5], [&'static str; 3], f64, f64);

fn check(cases: &[Case]) {
    for (solve_for, [periods, rate, present_value, payment, future_value], [payments_per_year, timing, compounds_per_year], expected, tolerance) in cases.iter().copied() {
        let s = calculate(&Input { solve_for, mode: "", periods, rate, present_value, payment, future_value, payments_per_year, timing, compounds_per_year }).unwrap();
        assert!((s.answer - expected).abs() <= tolerance, "{solve_for} {periods} {rate}: {} instead of {expected}", s.answer);
    }
}

const MONTHLY: [&str; 3] = ["12", "end", "same"];
const YEARLY: [&str; 3] = ["1", "end", "same"];
const CENT: f64 = 0.005;

/// HP 12C Platinum user's guide (bpia5309), section 3, pages 42 to 51.
#[test]
fn hp_12c_manual() {
    check(&[
        ("rate", ["32", "", "-6000", "", "10000"], ["4", "end", "same"], 6.44, CENT),
        ("present_value", ["48", "15", "", "-150", ""], MONTHLY, 5389.72, CENT),
        ("present_value", ["5", "12", "", "17500", "540000"], YEARLY, -369494.09, CENT),
        ("payment", ["29 years", "14.25", "43400", "", ""], MONTHLY, -523.99, CENT),
        ("payment", ["30", "9.75", "-3200", "", "60000"], ["2", "end", "same"], -717.44, CENT),
        ("future_value", ["60", "14.25", "43400", "-523.99", ""], MONTHLY, -42652.37, CENT),
        ("future_value", ["24", "6.25", "", "-50", ""], ["12", "begin", "same"], 1281.34, CENT),
        ("future_value", ["6", "-2", "-32000", "", ""], YEARLY, 28346.96, CENT),
    ]);
}

/// The same guide, pages 42 to 44: N rounded up, the balance and the fractional last payment.
#[test]
fn hp_12c_last_payment() {
    let s = calculate(&with(|i| (i.solve_for, i.rate, i.present_value, i.payment) = ("periods", "10.5", "35000", "-325"))).unwrap();
    let w = s.whole_payments.clone().unwrap();
    assert_eq!((s.answer.ceil(), w.full_payments), (328.0, 327.0));
    assert!((w.future_value_after_full_payments + 141.87).abs() < CENT);
    assert!((w.future_value_with_one_more_full_payment - 181.89).abs() < CENT);
    assert!((w.last_payment.unwrap() + 143.11).abs() < CENT);
    // 327 × 325 + 143.11
    assert!((s.total_of_payments + 106_418.11).abs() < CENT && (s.interest + 71_418.11).abs() < CENT);
    assert!(s.summary.contains("327 full payments of 325.00 and a last one of 143.11"), "{}", s.summary);

    let s = calculate(&with(|i| (i.solve_for, i.rate, i.present_value, i.payment, i.future_value, i.payments_per_year) = ("periods", "6.25", "-775", "-50", "4000", "24"))).unwrap();
    let w = s.whole_payments.unwrap();
    assert_eq!((s.answer.ceil(), w.full_payments), (58.0, 57.0));
    assert!((w.future_value_with_one_more_full_payment - 4027.27).abs() < CENT);
    assert!((w.last_payment.unwrap() + 22.73).abs() < CENT);
}

/// Microsoft, help pages of PMT, FV, PV, NPER and RATE (RATE × 12 is 9.24%).
#[test]
fn excel_help_pages() {
    check(&[
        ("payment", ["10", "8", "10000", "", ""], MONTHLY, -1037.03, CENT),
        ("payment", ["10", "8", "10000", "", ""], ["12", "begin", "same"], -1030.16, CENT),
        ("payment", ["18 years", "6", "0", "", "50000"], MONTHLY, -129.08, CENT),
        ("future_value", ["12", "6", "-1000", "-100", ""], ["12", "begin", "same"], 2301.40, CENT),
        ("present_value", ["20 years", "8", "", "500", "0"], MONTHLY, -59777.15, CENT),
        ("periods", ["", "12", "-1000", "-100", "10000"], ["12", "begin", "same"], 59.6738657, 5e-8),
        ("periods", ["", "12", "-1000", "-100", "10000"], MONTHLY, 60.0821229, 5e-8),
        ("rate", ["48", "", "8000", "-200", ""], MONTHLY, 9.24, CENT),
    ]);
}

/// numpy-financial 1.0.0: pmt, fv, nper, rate, pv. The last is a yearly rate of 5%, effective.
#[test]
fn numpy_financial() {
    check(&[
        ("payment", ["360", "6", "200000", "", ""], MONTHLY, -1199.101050305518, 1e-9),
        ("future_value", ["120", "5", "-10000", "-200", ""], MONTHLY, 47526.55086603624, 1e-7),
        ("periods", ["", "7", "", "-500", "100000"], MONTHLY, 132.93305816301702, 1e-9),
        ("rate", ["60", "", "20000", "-400", ""], MONTHLY, 7.420095794554586, 1e-8),
        ("present_value", ["10", "4", "", "-1000", ""], YEARLY, 8110.8957793550335, 1e-8),
        ("present_value", ["10", "4", "", "-1000", ""], ["1", "begin", "same"], 8435.331610529236, 1e-8),
        ("future_value", ["24.5", "6", "-1000", "-100", ""], MONTHLY, 3729.457403052409, 1e-8),
        ("rate", ["60", "", "20000", "-300", ""], MONTHLY, -4.070324679886584, 1e-8),
        ("payment", ["12", "0", "", "", "1200"], MONTHLY, -100.0, 0.0),
        ("future_value", ["120", "5", "-1000", "-200", ""], ["12", "end", "1"], 32501.52688707074, 1e-7),
    ]);
}

/// Business Math: A Step-by-Step Handbook (Olivier), section 13.4, example 13.4.1:
/// P/Y 52, C/Y 2, 5.29%, 358,726.15 over 25 years.
#[test]
fn canadian_mortgage() {
    check(&[("payment", ["25 years", "5.29", "358726.15", "", "0"], ["52", "end", "2"], -494.398328, 1e-6)]);
}

/// numpy.roots on the 11 payments: two positive roots, and none for -2500.
#[test]
fn two_rates_or_none() {
    let input = |fv| with(move |i| (i.solve_for, i.periods, i.present_value, i.payment, i.future_value, i.payments_per_year) = ("rate", "10", "-1000", "300", fv, "1"));
    let s = calculate(&input("-1500")).unwrap();
    assert!((s.answer - -12.641315112378171).abs() < 1e-8 && (s.other_rate_percent_per_year.unwrap() - 20.69391647300605).abs() < 1e-8);
    // 3000 comes back for 2500, so the note about a loss would be false.
    assert!(s.notes.iter().any(|n| n.starts_with("Two rates fit")) && !s.notes.iter().any(|n| n.contains("less money")));
    assert!(calculate(&input("-2500")).unwrap_err().starts_with("No rate fits"));
}

/// By hand: N of 2 gives PV x² + PMT x + (PMT + FV) = 0 with x = 1 + i, solved with the school formula.
#[test]
fn rate_outside_the_search() {
    let solve = |n, pv, pmt, fv| calculate(&with(|i| (i.solve_for, i.periods, i.present_value, i.payment, i.future_value) = ("rate", n, pv, pmt, fv)));
    for (n, pv, pmt, fv, message) in [
        // x² - 100000x - 100000 = 0: x = 100001, 10,000,000% a month
        ("2", "1", "-100000", "", "The rate would be above 1,000,000% per month, and"),
        // x = 20001
        ("1", "1", "", "-20001", "above 1,000,000% per month"),
        // x² - 300000x + 2×10^10 = 0: x = 100000 and 200000
        ("2", "1", "-300000", "20000300000", "above 1,000,000% per month"),
        // x = 0.00001: -99.999%
        ("1", "100000", "", "-1", "The rate would be below -99.99% per month, and"),
        // x² - 100000x + 1 = 0: x = 0.00001 and 99999.99999
        ("2", "1", "-100000", "100001", "below -99.99% per month or above 1,000,000% per month"),
        // x² - x + 1 = 0 has no real solution
        ("2", "1", "-1", "2", "No rate fits: at every rate"),
    ] {
        let error = solve(n, pv, pmt, fv).unwrap_err();
        assert!(error.contains(message), "{n} {pv} {pmt} {fv}: {error}");
    }
    // x = 9999: inside, 999,800% a month
    assert!((solve("1", "1", "", "-9999").unwrap().rate_percent_per_period - 999_800.0).abs() < 1e-3);
}

/// Interest-only loan: 6% of 100,000 is 500 a month, by hand.
#[test]
fn no_number_of_periods() {
    let input = |pmt, fv| with(move |i| (i.solve_for, i.rate, i.present_value, i.payment, i.future_value) = ("periods", "6", "100000", pmt, fv));
    for (pmt, fv, message) in [
        ("-500", "", "PMT must be above 500.00"),
        ("-400", "", "PMT must be above 500.00"),
        ("-500", "-100000", "Every number of periods fits"),
        ("-700", "-100000", "N would be 0"),
        ("-700", "-120000", "moves away from FV"),
        ("", "-50000", "the amount only grows"),
        ("700", "", "have the same sign"),
    ] {
        let error = calculate(&input(pmt, fv)).unwrap_err();
        assert!(error.contains(message), "{pmt} {fv}: {error}");
    }
    let too_long = with(|i| (i.solve_for, i.rate, i.present_value, i.payment) = ("periods", "0", "100000", "-0.5"));
    assert!(calculate(&too_long).unwrap_err().contains("200,000 payments (16,666.67 years), above the limit"));
    // Just above the interest: 2169 full payments and a last one of 182.822222746 (mpmath, 40 digits)
    let w = calculate(&input("-500.01", "")).unwrap().whole_payments.unwrap();
    assert!(w.full_payments == 2169.0 && (w.last_payment.unwrap() + 182.822222746).abs() < 1e-6, "{w:?}");
    // Payments at the start: 100000 × 0.005 / 1.005 = 497.51
    let mut early = input("-497", "");
    early.timing = "begin";
    assert!(calculate(&early).unwrap_err().contains("PMT must be above 497.51"));
}

/// 5% of 100,000 is 416.67 a month, by hand.
#[test]
fn money_that_never_runs_out() {
    let input = with(|i| (i.solve_for, i.mode, i.rate, i.present_value, i.payment) = ("periods", "payout", "5", "100000", "400"));
    let error = calculate(&input).unwrap_err();
    assert!(error.contains("the money never runs out. The interest of one period is 416.67"), "{error}");
}

/// By hand: all of these follow from the equation without a calculator.
#[test]
fn extremes() {
    let s = calculate(&with(|i| (i.solve_for, i.periods, i.present_value, i.payment) = ("rate", "60", "24000", "-400"))).unwrap();
    assert_eq!((s.answer, s.interest, s.equation), (0.0, 0.0, "PV + PMT × N + FV = 0"));
    // Too large, not 0
    let huge = calculate(&with(|i| (i.solve_for, i.periods, i.rate, i.present_value) = ("future_value", "100000", "1000%", "1000")));
    assert!(huge.unwrap_err().contains("above 10^15"));
    // Too small: said so
    let s = calculate(&with(|i| (i.solve_for, i.periods, i.rate, i.future_value) = ("present_value", "100000", "1000%", "1000"))).unwrap();
    assert!(s.answer == 0.0 && s.notes.iter().any(|n| n == NOT_ZERO));
    // mpmath, 40 digits: 4319793.67 × i / ((1 + i)^N - 1)
    let s = calculate(&with(|i| (i.solve_for, i.periods, i.rate, i.future_value, i.payments_per_year) = ("payment", "178.11", "14.159%", "-4319793.67", "1"))).unwrap();
    assert!((s.answer / 3.494312412327058e-05 - 1.0).abs() < 1e-9, "{}", s.answer);
    // The first payment on the same day as PV
    let same = |pv, n| with(move |i| (i.solve_for, i.periods, i.present_value, i.payment, i.timing) = ("rate", n, pv, "-100", "begin"));
    assert!(calculate(&same("100", "1")).unwrap_err().starts_with("Every rate fits"));
    assert!(calculate(&same("100", "5")).unwrap_err().contains("is not smaller than PV"));
    assert!(calculate(&same("90", "5")).unwrap_err().contains("is not smaller than PV"));
    assert!(calculate(&with(|i| (i.solve_for, i.periods, i.present_value, i.future_value, i.payments_per_year, i.compounds_per_year) = ("rate", "1", "-1", "1000", "365", "1"))).unwrap_err().contains("10^9"));
}
