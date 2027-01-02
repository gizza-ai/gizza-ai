//! Day counts where Excel differs from the published rules, or from the calendar. Expected values:
//! - Excel 2010: testdata/coupdaysbs.test, coupdaysnc.test, coupnum.test and price.test of
//!   github.com/fsprojects/ExcelFinancialFunctions ("truth values from Excel 2010", its README);
//! - or worked out by hand from the formula in the comment.
use super::tests::{error, near, ok};
use super::*;

fn noted(v: &Valuation, text: &str) {
    assert!(v.notes.iter().any(|n| n.contains(text)), "no \"{text}\" in {:?}", v.notes);
}

fn silent(v: &Valuation, text: &str) {
    assert!(!v.notes.iter().any(|n| n.contains(text)), "\"{text}\" in {:?}", v.notes);
}

fn days(settlement: &str, maturity: &str, frequency: &str, day_count: &str) -> Days {
    ok(&[("settlement", settlement), ("maturity", maturity), ("coupon", "7"), ("yield", "3"), ("frequency", frequency), ("day_count", day_count)]).days.expect("days")
}

/// Excel's COUPDAYBS, basis 0, on day 31 of a period that starts at the end of February: 31, 241
/// and 301, and not the 30, 240 and 300 of the published 30/360 US rule.
#[test]
fn excel_days_since_end_of_february() {
    for (settlement, maturity, frequency, expected) in [
        ("1993-12-31", "2000-02-28", "1", 301),
        ("1993-12-31", "2008-02-29", "1", 301),
        ("2007-10-31", "2008-02-29", "1", 241),
        ("1981-03-31", "2000-02-28", "2", 31),
        ("1981-03-31", "1995-11-30", "4", 31),
        ("2004-03-31", "2008-02-29", "1", 31),
        ("2004-03-31", "2008-02-29", "2", 31),
        ("2004-03-31", "2008-02-29", "4", 31),
        // Day 31 after a start that is not the end of February.
        ("1993-12-31", "2008-02-29", "2", 120),
        ("2007-10-31", "2008-02-29", "2", 60),
    ] {
        assert_eq!(days(settlement, maturity, frequency, "30_360_us").accrued, expected, "{settlement} {maturity} {frequency}");
    }
}

/// The published rule is shown next to Excel's. 105.424496: LibreOffice's getPrice_, which counts
/// as Excel. 105.426631 and 0.5: a Python program with the published rule, by the reviewer.
#[test]
fn published_30_360_rule_is_named() {
    let bond = |settlement: &'static str, rest: &[(&'static str, &'static str)]| ok(&[&[("settlement", settlement), ("maturity", "2030-08-31"), ("coupon", "6")][..], rest].concat());
    let v = bond("2024-03-31", &[("yield", "5")]);
    near(v.clean_price, 105.424496367031, 1e-11);
    noted(&v, "By Excel's count 31 days have accrued from 2024-02-29 to 2024-03-31");
    noted(&v, "SIFMA) gives 30");
    noted(&v, "With 30 days the accrued interest would be 0.5 and the clean price would be 105.426631 per 100.");
    // At that clean price, the published rule gives the 5% back.
    noted(&bond("2024-03-31", &[("price", "105.4266308966")]), "and the yield would be 5%.");
    for settlement in ["2024-03-30", "2024-04-01", "2024-10-31"] {
        silent(&bond(settlement, &[("yield", "5")]), "SIFMA");
    }
    silent(&bond("2024-03-31", &[("yield", "5"), ("day_count", "30e_360")]), "SIFMA");
}

/// Excel's COUPDAYSNC counts the days that are left; its PRICE uses the period minus the accrued days.
#[test]
fn excel_days_to_the_next_coupon() {
    for (settlement, maturity, frequency, day_count, left, in_price) in [
        ("1980-02-15", "2000-02-28", "1", "actual_360", 13.0, 8.0),
        ("1980-02-15", "2000-02-28", "1", "actual_365", 13.0, 13.0),
        ("2004-03-31", "2009-10-01", "1", "actual_360", 184.0, 178.0),
        ("2004-03-31", "2009-10-01", "2", "actual_360", 1.0, -2.0),
        ("2004-03-31", "2009-10-01", "4", "actual_360", 1.0, 0.0),
        ("2004-03-31", "2009-10-01", "2", "30_360_us", 0.0, 0.0),
        ("1980-02-15", "1995-11-30", "4", "30e_360", 14.0, 15.0),
        ("1980-03-15", "2008-02-29", "4", "30e_360", 75.0, 74.0),
        ("2004-03-31", "2008-02-29", "4", "30e_360", 60.0, 59.0),
    ] {
        let d = days(settlement, maturity, frequency, day_count);
        assert_eq!((d.to_next_coupon, d.to_next_coupon_in_price), (left, in_price), "{settlement} {maturity} {frequency} {day_count}");
    }
}

/// Prices of Excel where the period minus the accrued days is -2, 0 and 0.
#[test]
fn excel_prices_without_days_left() {
    for (frequency, day_count, price) in [("2", "actual_360", 120.123802388), ("4", "actual_360", 120.211214594), ("2", "30_360_us", 120.1422355702)] {
        let v = ok(&[("settlement", "2004-03-31"), ("maturity", "2009-10-01"), ("coupon", "7"), ("yield", "3"), ("frequency", frequency), ("day_count", day_count)]);
        near(v.clean_price, price, 2e-10);
        assert!(v.macaulay_duration_years > 0.0);
    }
    let v = ok(&[("settlement", "2004-03-31"), ("maturity", "2009-10-01"), ("coupon", "7"), ("yield", "3"), ("day_count", "actual_360")]);
    noted(&v, "180 days in the period minus 182 accrued days = -2, as Excel's PRICE does. Because this is below 0");
    noted(&v, "gives 1 day until the next coupon");
    noted(&v, "182 days have accrued, more than the 180 days");
    let v = ok(&[("settlement", "2004-03-31"), ("maturity", "2009-10-01"), ("coupon", "7"), ("yield", "3")]);
    noted(&v, "The next coupon is 1 calendar day away, but 30/360 US (Excel basis 0) gives every month 30 days and counts 0 days until it.");
}

/// 50.567381 and 50.599019: the reviewer's Python program, with both rules.
#[test]
fn price_with_calendar_days_is_shown() {
    let bond = [("settlement", "2038-03-13"), ("maturity", "2059-10-31"), ("coupon", "7.25")];
    let v = ok(&[&bond[..], &[("yield", "15"), ("day_count", "actual_365")]].concat());
    near(v.clean_price, 50.567381, 5e-7);
    noted(&v, "gives 48 days until the next coupon. With 48 days the clean price would be 50.599019 per 100.");
    let v = ok(&[&bond[..], &[("price", "50.599019"), ("day_count", "actual_365")]].concat());
    noted(&v, "With 48 days the yield would be 15%.");
    silent(&ok(&[&bond[..], &[("yield", "15"), ("day_count", "actual_actual")]].concat()), "days until the next coupon");
}

/// One payment of 103, one calendar day away, 183 of 180 days accrued (3.05). By hand:
/// 103 / (1 + 1/180 × 0.05/2) - 3.05 = 99.935696431; duration 1/360 years, and / 1.025;
/// yield at a clean price of 100: (103 / 103.05 - 1) × 2 × 180 = -17.467249%.
#[test]
fn last_payment_tomorrow() {
    let bond = [("settlement", "2030-08-30"), ("maturity", "2030-08-31"), ("coupon", "6"), ("day_count", "actual_360")];
    let v = ok(&[&bond[..], &[("yield", "5")]].concat());
    near(v.clean_price, 99.93569643105124, 1e-11);
    near(v.accrued_interest, 3.05, 1e-12);
    near(v.macaulay_duration_years, 1.0 / 360.0, 1e-12);
    near(v.modified_duration_years, 0.002710027100271, 1e-12);
    near(v.cash_flows[0].years, 1.0 / 360.0, 1e-10);
    assert_eq!(v.days.as_ref().map(|d| (d.to_next_coupon, d.to_next_coupon_in_price)), Some((1.0, 1.0)));
    noted(&v, "The last payment is 1 calendar day away. By the formula of Excel's PRICE (days in the period minus accrued days) it would be -3 days");
    // 103 / (1 - 3/180 × 0.025) - 3.05
    noted(&v, "With -3 days the clean price would be 99.992935 per 100.");
    noted(&v, "more than one coupon");
    let v = ok(&[&bond[..], &[("price", "100")]].concat());
    near(v.yield_to_maturity_percent, -17.467248908296, 1e-9);
    noted(&v, "With -3 days no yield could be calculated.");
    // 30/360 US counts 0 days from the 30th to the 31st.
    let v = ok(&[("settlement", "2030-08-30"), ("maturity", "2030-08-31"), ("coupon", "6"), ("price", "99.99")]);
    near(v.yield_to_maturity_percent, (103.0 / 102.99 - 1.0) * 36000.0, 1e-8);
    // A coupon tomorrow, and more payments after it: 365 of 365 days have passed in a leap year.
    assert_eq!(days("2024-12-30", "2030-12-31", "1", "actual_365").to_next_coupon, 1.0);
}

/// Every day of a leap and a normal year: no negative days or duration, and the yield comes back.
#[test]
fn no_negative_days_or_duration() {
    for maturity in ["2025-02-28", "2024-08-31", "2025-01-30", "2024-12-31", "2026-05-29"] {
        for (month, last) in [(1, 31), (2, 29), (3, 31), (4, 30), (5, 31), (6, 30), (7, 31), (8, 30), (9, 30), (10, 31), (11, 30), (12, 30)] {
            for day in [1, 15, 26, 27, 28, 29, 30, 31].into_iter().filter(|d| *d <= last) {
                let settlement = format!("2024-{month:02}-{day:02}");
                if settlement.as_str() >= maturity {
                    continue;
                }
                for frequency in FREQUENCIES {
                    for day_count in DAY_COUNTS {
                        let terms = [("settlement", settlement.as_str()), ("maturity", maturity), ("coupon", "6"), ("frequency", frequency), ("day_count", day_count)];
                        let v = ok(&[&terms[..], &[("yield", "5")]].concat());
                        assert!(v.days.as_ref().is_some_and(|d| d.to_next_coupon >= 0.0) && v.macaulay_duration_years > 0.0 && v.modified_duration_years > 0.0, "{terms:?}");
                        let price = format!("{:.12}", v.clean_price);
                        near(ok(&[&terms[..], &[("price", &price)]].concat()).yield_to_maturity_percent, 5.0, 1e-7);
                    }
                }
            }
        }
    }
}

/// 2021-09-03 to 2048-12-28, monthly: 4 coupon dates in 2021 and 12 in each of 27 years = 328.
/// Excel's COUPNUM for the second bond: 23.
#[test]
fn zero_coupon_periods() {
    let v = ok(&[("settlement", "2021-09-03"), ("maturity", "2048-12-28"), ("coupon", "0"), ("yield", "4"), ("frequency", "12")]);
    assert_eq!((v.payments_left, v.coupon_periods_left, v.cash_flows.len()), (1, 328, 1));
    noted(&v, "(328 when the current one is counted in full), so compound interest is used, not the simple interest");
    let v = ok(&[("settlement", "2004-03-31"), ("maturity", "2009-10-01"), ("coupon", "7"), ("yield", "3"), ("frequency", "4")]);
    assert_eq!((v.payments_left, v.coupon_periods_left), (23, 23));
    let v = ok(&[("maturity", "3 months"), ("coupon", "0"), ("yield", "4")]);
    assert_eq!(v.coupon_periods_left, 1);
    silent(&v, "compound interest is used");
    noted(&v, "simple interest is used");
}

#[test]
fn exponents() {
    let face = |text: &str| ok(&[("maturity", "10 years"), ("coupon", "5"), ("yield", "5"), ("face", text)]).amounts.face_amount;
    for text in ["1e5", "1E5", "1e+5", "1.0e5", "$1e5", "1e5 USD", "1000000e-1", "0.1e6"] {
        assert_eq!(face(text), 100_000.0, "{text}");
    }
    // 1.125 alone could be 1125.
    assert_eq!(face("1.125e3"), 1125.0);
    assert_eq!(ok(&[("maturity", "10 years"), ("coupon", "5.75e0%"), ("price", "9.5e1")]).clean_price, 95.0);
    for text in ["1,000e5", "1 000e5", "1e5.5", "1e5k", "1e", "1e+", "e5", "1e999", "1e5e5", "1.2.3e4"] {
        let e = error(&[("maturity", "10 years"), ("coupon", "5"), ("yield", "5"), ("face", text)]);
        assert!(e.starts_with("face_amount: "), "{text}: {e}");
    }
    assert!(error(&[("maturity", "10 years"), ("coupon", "5"), ("yield", "5"), ("face", "1e12")]).contains("below 10^12"));
}

#[test]
fn days_and_weeks_are_refused_with_advice() {
    for maturity in ["90 days", "90d", "12 weeks", "1 week", "2 wk.", "90 calendar days", "3 months 15 days"] {
        for settlement in ["", "2026-02-15"] {
            let e = error(&[("maturity", maturity), ("settlement", settlement), ("coupon", "5"), ("yield", "5")]);
            assert!(e.contains("is a time in days or weeks") && e.contains("\"3 months\"") && e.contains("2035-02-15"), "{maturity}: {e}");
        }
    }
}
