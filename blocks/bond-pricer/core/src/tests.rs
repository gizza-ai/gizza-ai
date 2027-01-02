//! Right answers. Every expected value comes from outside this code; the source is named.
use super::*;

pub fn input<'a>(pairs: &[(&str, &'a str)]) -> Input<'a> {
    let mut i = Input::default();
    for (name, value) in pairs {
        *match *name {
            "maturity" => &mut i.maturity,
            "coupon" => &mut i.coupon_rate,
            "yield" => &mut i.yield_rate,
            "price" => &mut i.price,
            "price_type" => &mut i.price_type,
            "settlement" => &mut i.settlement,
            "frequency" => &mut i.coupons_per_year,
            "day_count" => &mut i.day_count,
            "face" => &mut i.face_amount,
            "redemption" => &mut i.redemption,
            other => panic!("{other}"),
        } = value;
    }
    i
}

pub fn ok(pairs: &[(&str, &str)]) -> Valuation {
    calculate(&input(pairs)).unwrap_or_else(|e| panic!("{pairs:?}: {e}"))
}

pub fn error(pairs: &[(&str, &str)]) -> String {
    calculate(&input(pairs)).expect_err("an error")
}

pub fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} is not {b}");
}

/// Microsoft, help page of PRICE: 94.63; digits from QuantLib 1.44.1, which also gives the rest.
#[test]
fn microsoft_price() {
    let v = ok(&[("settlement", "2008-02-15"), ("maturity", "2017-11-15"), ("coupon", "5.75"), ("yield", "6.5"), ("day_count", "30_360_us")]);
    near(v.clean_price, 94.63436162132218, 1e-11);
    near(v.accrued_interest, 1.4375, 1e-12);
    near(v.macaulay_duration_years, 7.416484696350573, 1e-11);
    near(v.modified_duration_years, 7.183036025521137, 1e-11);
    near(v.convexity_years_squared, 64.89774457314353, 1e-9);
    assert_eq!((v.payments_left, v.cash_flows.len(), v.previous_coupon_date.as_deref(), v.next_coupon_date.as_deref()), (20, 20, Some("2007-11-15"), Some("2008-05-15")));
    near(v.dirty_price, v.clean_price + 1.4375, 1e-11);
    near(v.cash_flows.iter().map(|c| c.present_value).sum::<f64>(), v.dirty_price * 10.0, 1e-6);
}

/// Microsoft, help page of YIELD: 6.5%.
#[test]
fn microsoft_yield() {
    let v = ok(&[("settlement", "15-Feb-2008"), ("maturity", "15-Nov-2016"), ("coupon", "5.75%"), ("price", "95.04287")]);
    near(v.yield_to_maturity_percent, 6.5, 1e-5);
    assert_eq!(v.solved_for, "yield");
}

/// Microsoft, help pages of DURATION (10.9191453) and MDURATION (5.736); more digits from QuantLib.
#[test]
fn microsoft_durations() {
    let v = ok(&[("settlement", "2018-07-01"), ("maturity", "2048-01-01"), ("coupon", "8"), ("yield", "9"), ("day_count", "actual_actual")]);
    near(v.macaulay_duration_years, 10.9191453, 5e-8);
    near(v.convexity_years_squared, 187.58527570538723, 1e-8);
    let v = ok(&[("settlement", "2008-01-01"), ("maturity", "2016-01-01"), ("coupon", "8"), ("yield", "9"), ("day_count", "actual_actual")]);
    near(v.modified_duration_years, 5.736, 5e-4);
    near(v.modified_duration_years, 5.735669813918837, 1e-11);
}

/// Microsoft, help pages of ACCRINT (16.666667 on 1000 at 10%, 60 days 30/360) and COUPDAYBS (71).
#[test]
fn microsoft_accrued_interest() {
    let v = ok(&[("settlement", "2008-05-01"), ("maturity", "2012-09-01"), ("coupon", "10"), ("yield", "10"), ("face", "1000")]);
    near(v.amounts.accrued_interest, 16.666667, 5e-7);
    let v = ok(&[("settlement", "2011-01-25"), ("maturity", "2011-11-15"), ("coupon", "5"), ("yield", "5"), ("day_count", "actual_actual")]);
    assert_eq!(v.days.map(|d| d.accrued), Some(71));
}

/// Results of Excel's PRICE itself: testdata/price.test of github.com/fsprojects/ExcelFinancialFunctions.
/// Settlement, maturity, coupon %, yield %, redemption, frequency, basis, price. All 10,982 rows
/// of that file were compared through the command line; these have month ends, the end of
/// February, the last coupon period, and days that Excel and LibreOffice count differently.
#[test]
fn excel_prices() {
    for (settlement, maturity, coupon, y, redemption, frequency, basis, price) in [
        ("1993-12-31", "2000-02-28", "7", "3", "100", "1", 0, 122.1941776237),
        ("1993-12-31", "2000-02-28", "7", "3", "67", "1", 0, 94.69075684855),
        ("1993-02-28", "1995-11-30", "7", "3", "100", "4", 0, 110.5206745182),
        ("1981-03-31", "1995-11-30", "10", "10", "100", "2", 0, 99.97282208132),
        ("1993-12-31", "2010-06-30", "10", "10", "100", "4", 0, 100.0),
        ("1980-03-15", "1980-05-04", "7", "10", "100", "1", 0, 99.51594576901),
        ("2003-02-14", "2003-05-14", "10", "3", "100", "2", 0, 101.7183622829),
        ("1993-12-31", "2009-10-01", "7", "10", "100", "2", 0, 76.43012019091),
        ("1980-03-15", "1994-01-31", "7", "3", "67", "4", 1, 123.4709160245),
        ("1980-03-15", "2000-02-28", "7", "10", "67", "2", 1, 69.56523091616),
        ("1993-12-31", "2008-02-29", "10", "3", "100", "4", 1, 180.5301528242),
        ("1980-02-15", "1980-05-04", "7", "3", "130", "1", 1, 130.6295053931),
        ("1993-02-28", "1994-01-31", "10", "3", "130", "1", 1, 135.459583545),
        ("1980-02-15", "2000-02-28", "7", "3", "100", "1", 2, 159.5561168405),
        ("1993-12-31", "1994-01-31", "10", "10", "100", "4", 2, 99.98645938581),
        ("2003-02-14", "2003-05-14", "10", "3", "67", "1", 2, 68.79808010593),
        ("1980-02-15", "2009-10-01", "10", "3", "100", "4", 2, 237.0727864296),
        ("1980-02-15", "2000-02-28", "7", "3", "100", "1", 3, 159.5840085847),
        ("1981-03-31", "1994-01-31", "7", "10", "100", "1", 3, 78.78013230709),
        ("2007-10-31", "2008-02-29", "7", "3", "100", "2", 3, 101.3067744017),
        ("1993-12-31", "2009-10-01", "7", "3", "130", "2", 3, 168.6793917584),
        ("1980-03-15", "2008-02-29", "10", "3", "130", "2", 4, 244.8829448128),
        ("2003-02-14", "2010-06-30", "7", "3", "67", "4", 4, 99.91379440551),
        ("1993-02-28", "1994-01-31", "7", "10", "67", "1", 4, 67.20733582005),
        ("1993-12-31", "2010-06-05", "10", "10", "130", "1", 4, 106.1493003035),
    ] {
        let day_count = DAY_COUNTS[basis];
        let terms = [("settlement", settlement), ("maturity", maturity), ("coupon", coupon), ("redemption", redemption), ("frequency", frequency), ("day_count", day_count)];
        let v = ok(&[&terms[..], &[("yield", y)]].concat());
        near(v.clean_price, price, 2e-10);
        // And back.
        let back = ok(&[&terms[..], &[("price", v.clean_price.to_string().as_str())]].concat());
        near(back.yield_to_maturity_percent, v.yield_to_maturity_percent, 1e-10);
    }
}

/// QuantLib 1.44.1, FixedRateBond: clean price, accrued, Macaulay, modified, convexity. With a
/// negative yield, 12 coupons a year, and maturities on Feb 29 and on a month end.
#[test]
fn quantlib() {
    for (settlement, maturity, coupon, y, frequency, day_count, [price, accrued, macaulay, modified, convexity]) in [
        ("2026-03-10", "2036-02-29", "3", "-0.5%", "1", "actual_actual", [135.881202343185, 0.08219178082191636, 8.961347240377501, 9.00637913605779, 95.57759869988631]),
        ("2026-03-10", "2031-08-31", "4", "5", "12", "actual_actual", [95.22037438344861, 0.10752688172042113, 4.901585587124152, 4.8812470577169975, 26.016150097626184]),
        ("2025-01-20", "2054-08-15", "4.25", "4.55", "2", "actual_actual", [95.14681476041969, 1.824728260869568, 16.45973628349026, 16.093606730374244, 376.17795070823115]),
        ("2024-02-29", "2034-02-28", "0", "4", "2", "actual_actual", [67.29713331080572, 0.0, 10.0, 9.80392156862745, 100.92272202998845]),
        ("2024-05-10", "2030-10-31", "3.5", "2", "4", "30e_360", [109.08477326996055, 0.09722222222221522, 5.849033098867174, 5.819933431708632, 37.58458410055022]),
    ] {
        let v = ok(&[("settlement", settlement), ("maturity", maturity), ("coupon", coupon), ("yield", y), ("frequency", frequency), ("day_count", day_count)]);
        near(v.clean_price, price, 1e-11);
        near(v.accrued_interest, accrued, 1e-11);
        near(v.macaulay_duration_years, macaulay, 1e-11);
        near(v.modified_duration_years, modified, 1e-11);
        near(v.convexity_years_squared, convexity, 1e-9);
    }
}

/// By definition: a bond that yields its coupon costs 100 on a coupon date.
#[test]
fn par() {
    for coupon in ["5", "0.125%", "7.3", "100", "3.333"] {
        for frequency in FREQUENCIES {
            for day_count in DAY_COUNTS {
                let v = ok(&[("settlement", "2024-02-29"), ("maturity", "2124-02-29"), ("coupon", coupon), ("yield", coupon), ("frequency", frequency), ("day_count", day_count)]);
                assert_eq!((v.clean_price, v.accrued_interest), (100.0, 0.0), "{coupon} {frequency} {day_count}");
            }
        }
    }
    assert_eq!(ok(&[("maturity", "10 years"), ("coupon", "6.5"), ("price", "100")]).yield_to_maturity_percent, 6.5);
}

/// Coupon dates counted back from maturity, as Excel's COUPPCD and COUPNCD.
#[test]
fn coupon_dates() {
    let dates = |maturity: &str, settlement: &str| -> Vec<String> {
        ok(&[("settlement", settlement), ("maturity", maturity), ("coupon", "5"), ("yield", "5")]).cash_flows.into_iter().filter_map(|c| c.date).collect()
    };
    assert_eq!(dates("2027-08-31", "2025-10-15"), ["2026-02-28", "2026-08-31", "2027-02-28", "2027-08-31"]);
    assert_eq!(dates("2024-02-29", "2022-12-01"), ["2023-02-28", "2023-08-31", "2024-02-29"]);
    // Not a month end, so day 30 comes back after February.
    assert_eq!(dates("2027-08-30", "2025-10-15"), ["2026-02-28", "2026-08-30", "2027-02-28", "2027-08-30"]);
    // On a coupon date, that coupon goes to the seller.
    assert_eq!(dates("2027-02-28", "2026-02-28"), ["2026-08-31", "2027-02-28"]);
}

/// Modified duration, convexity and the value of a basis point against differences of the price.
#[test]
fn derivatives() {
    for (settlement, maturity) in [("2026-03-10", "2041-08-31"), ("2026-03-10", "2026-08-31"), ("2026-03-10", "2027-01-15")] {
        for day_count in DAY_COUNTS {
            let price = |y: &str| ok(&[("settlement", settlement), ("maturity", maturity), ("coupon", "4"), ("yield", y), ("day_count", day_count)]);
            let (v, up, down) = (price("6%"), price("6.01%"), price("5.99%"));
            near(v.basis_point_value, (down.dirty_price - up.dirty_price) / 2.0, 1e-7);
            let second = (down.dirty_price + up.dirty_price - 2.0 * v.dirty_price) / 1e-8 / v.dirty_price;
            near(second / v.convexity_years_squared, 1.0, 1e-3);
            if v.payments_left > 1 {
                near(v.modified_duration_years * v.dirty_price * 1e-4, v.basis_point_value, 1e-11);
            }
        }
    }
}

#[test]
fn yield_from_price_over_the_whole_range() {
    for maturity in ["1 month", "7 months", "2.3 years", "30 years", "100 years"] {
        for coupon in ["0", "3", "12"] {
            for y in ["-20%", "-0.3%", "0", "0.01%", "4", "35", "400%"] {
                let Ok(v) = calculate(&input(&[("maturity", maturity), ("coupon", coupon), ("yield", y), ("frequency", "12")])) else { continue };
                if v.clean_price <= 1e-3 || v.clean_price > MAX_PRICE {
                    continue;
                }
                let price = v.clean_price.to_string();
                let back = ok(&[("maturity", maturity), ("coupon", coupon), ("price", &price), ("frequency", "12")]);
                // 1e-10 as a fraction.
                near(back.yield_to_maturity_percent, v.yield_to_maturity_percent, 1e-8);
            }
        }
    }
}
