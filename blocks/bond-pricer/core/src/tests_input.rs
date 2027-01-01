//! Input that is missing, wrong or can be read in two ways, and the text of the result.
use super::tests::{error, near, ok};
use super::*;

const BASE: [(&str, &str); 2] = [("maturity", "10 years"), ("coupon", "5.75")];

fn with(pairs: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
    BASE.into_iter().filter(|(n, _)| !pairs.iter().any(|(m, _)| m == n)).chain(pairs.iter().copied()).collect()
}

fn noted(v: &Valuation, text: &str) {
    assert!(v.notes.iter().any(|n| n.contains(text)), "no \"{text}\" in {:?}", v.notes);
}

fn refused(pairs: &[(&'static str, &'static str)], text: &str) {
    let e = error(&with(pairs));
    assert!(e.contains(text), "{pairs:?}: {e}");
}

/// Inputs that a person could mean in two ways.
#[test]
fn ambiguous_input() {
    // 1. 0.065: 6.5% or 0.065%.
    let v = ok(&with(&[("yield", "0.065"), ("coupon", "0.0575")]));
    assert_eq!((v.yield_to_maturity_percent, v.coupon_rate_percent), (6.5, 5.75));
    noted(&v, "yield_rate: \"0.065\" was read as 6.5%. If you mean 0.065%");
    noted(&v, "coupon_rate: \"0.0575\" was read as 5.75%");
    assert_eq!(ok(&with(&[("yield", "0.065%")])).yield_to_maturity_percent, 0.065);
    assert_eq!(ok(&with(&[("yield", "-0.005")])).yield_to_maturity_percent, -0.5);
    // 2. 0.5: 0.5% or 50%.
    refused(&[("yield", "0.5")], "could be 0.5% or 50%");
    refused(&[("coupon", "0.125"), ("yield", "1")], "could be 0.125% or 12.5%");
    // 3. 650: a percentage or basis points.
    refused(&[("yield", "650")], "basis points");
    refused(&[("yield", "650 bp")], "650 basis points are 6.5%");
    // 4. A day and month that can be swapped.
    refused(&[("maturity", "2035-01-01"), ("settlement", "03/04/2026"), ("yield", "5")], "could be 2026-03-04 or 2026-04-03");
    assert_eq!(ok(&with(&[("maturity", "11/15/2017"), ("settlement", "15.02.2008"), ("yield", "5")])).settlement.as_deref(), Some("2008-02-15"));
    // 5. 946.34: an amount of money, or per 100.
    refused(&[("price", "946.34")], "set price_type to clean_amount");
    let v = ok(&with(&[("price", "$946.34"), ("price_type", "clean_amount"), ("face", "$1,000")]));
    near(v.clean_price, 94.634, 1e-12);
    noted(&v, "face_amount: \"1,000\" was read as 1000");
    assert!(v.conventions[0].contains("amount of money for the whole face amount of 1,000.00"));
    refused(&[("price", "946.34"), ("price_type", "clean_amount")], "face_amount: this is missing");
    noted(&ok(&with(&[("price", "94.63"), ("price_type", "clean_amount"), ("face", "1000")])), "is only 9.463 per 100");
    // 6. 0.95: 95% or 0.95 per 100.
    noted(&ok(&with(&[("price", "0.95")])), "If you mean 0.95 per 1 of face value, write 95");
    // 7. Clean or dirty: the result says which.
    let clean = ok(&[("settlement", "2008-02-15"), ("maturity", "2017-11-15"), ("coupon", "5.75"), ("price", "96.0718616213")]);
    let dirty = ok(&[("settlement", "2008-02-15"), ("maturity", "2017-11-15"), ("coupon", "5.75"), ("price", "96.0718616213"), ("price_type", "dirty_per_100")]);
    near(dirty.yield_to_maturity_percent, 6.5, 1e-9);
    assert!(clean.yield_to_maturity_percent < 6.4 && clean.conventions[0].contains("clean price, without accrued") && dirty.conventions[0].contains("dirty price, with accrued"));
    // 8. Commas and points.
    refused(&[("price", "94,634")], "could be 94.634 or 94634");
    near(ok(&with(&[("price", "94,63")])).clean_price, 94.63, 1e-12);
    refused(&[("yield", "5"), ("face", "1.000")], "could be 1000 or 1.000");
    assert_eq!(ok(&with(&[("yield", "5,5"), ("face", "1.000.000")])).amounts.face_amount, 1e6);
    // 9. Maturity 10, 2035 and 18 months.
    noted(&ok(&with(&[("maturity", "10"), ("yield", "5")])), "was read as 10 years");
    refused(&[("maturity", "2035"), ("yield", "5")], "could be a calendar year");
    assert_eq!(ok(&with(&[("maturity", "18 months"), ("yield", "5")])).years_to_maturity, 1.5);
    // 10. 1000 as the amount paid back.
    refused(&[("redemption", "1000"), ("yield", "5")], "per 100 of face value");
    // 11. 100m: thousand or million.
    refused(&[("face", "100m"), ("yield", "5")], "thousand or million");
    assert_eq!(ok(&with(&[("face", "100k"), ("yield", "5")])).amounts.face_amount, 1e5);
    // 12. An effective annual yield.
    refused(&[("yield", "6.6% effective")], "effective annual yield");
    // 13. A yield and a price: the price decides, and the note has the other one.
    let v = ok(&[("settlement", "2008-02-15"), ("maturity", "2017-11-15"), ("coupon", "5.75"), ("yield", "6.5"), ("price", "95")]);
    assert_eq!((v.solved_for, v.clean_price), ("yield", 95.0));
    noted(&v, "At your yield of 6.5% the clean price would be 94.634362 per 100");
    // 14. 32nds of US Treasury prices.
    refused(&[("price", "99-16")], "99-16 is 99 + 16/32 = 99.5");
}

#[test]
fn missing_and_wrong_input() {
    refused(&[("maturity", ""), ("yield", "5")], "maturity: this is missing");
    refused(&[("coupon", ""), ("yield", "5")], "coupon_rate: this is missing");
    refused(&[], "Give yield_rate to get the price");
    refused(&[("yield", "solve")], "price: this is missing");
    refused(&[("maturity", "2035-02-15"), ("yield", "5")], "settlement: this is missing");
    refused(&[("maturity", "2026-02-15"), ("settlement", "2026-02-15"), ("yield", "5")], "must be after the settlement date");
    refused(&[("maturity", "2126-02-16"), ("settlement", "2026-02-15"), ("yield", "5")], "more than 100 years");
    refused(&[("maturity", "2026-02-30"), ("settlement", "2025-02-15"), ("yield", "5")], "February 2026 has 28 days");
    refused(&[("maturity", "2100-02-29"), ("settlement", "2025-02-15"), ("yield", "5")], "February 2100 has 28 days");
    refused(&[("maturity", "39493"), ("settlement", "2025-02-15"), ("yield", "5")], "not possible");
    refused(&[("settlement", "39493"), ("yield", "5")], "day number of a spreadsheet");
    refused(&[("settlement", "2026-02-15T23:00:00+02:00"), ("yield", "5")], "has a time");
    refused(&[("settlement", "15.02.26"), ("yield", "5")], "four digits");
    refused(&[("maturity", "10.5 weeks"), ("yield", "5")], "is a time in days or weeks");
    refused(&[("maturity", "-5 years"), ("yield", "5")], "after the settlement date");
    refused(&[("maturity", "0"), ("yield", "5")], "above 0");
    refused(&[("maturity", "100.1 years"), ("yield", "5")], "at most 100 years");
    refused(&[("maturity", "10.03 years"), ("settlement", "2026-01-01"), ("yield", "5")], "whole number of months");
    refused(&[("coupon", "-1"), ("yield", "5")], "from 0% to 100%");
    refused(&[("yield", "-50.1")], "from -50% to 1000%");
    refused(&[("yield", "1001%")], "from -50% to 1000%");
    refused(&[("price", "-5")], "above 0");
    refused(&[("price", "0")], "above 0");
    refused(&[("price", "€95"), ("price_type", "clean_amount"), ("face", "$100")], "same currency");
    refused(&[("face", "0"), ("yield", "5")], "at least 1");
    refused(&[("face", "1x6"), ("yield", "5")], "not a number");
    refused(&[("coupon", "5 3/4"), ("yield", "5")], "5 3/4 is 5.75");
    refused(&[("frequency", "0"), ("yield", "5")], "zero-coupon bond set coupon_rate to 0");
    refused(&[("frequency", "3"), ("yield", "5")], "Use one of: 1, 2, 4, 12");
    refused(&[("day_count", "31/360"), ("yield", "5")], "is not known");
    refused(&[("price_type", "total"), ("yield", "5")], "Use one of: clean_per_100");
    refused(&[("maturity", "1 month"), ("price", "50"), ("coupon", "0"), ("frequency", "12")], "No yield from -50% to 1000%");
    refused(&[("maturity", "100 years"), ("yield", "-45%")], "more than 10^9");
}

/// No byte position may be assumed in any field.
#[test]
fn hostile_text() {
    let long = "9".repeat(101);
    let longest = "9".repeat(100);
    for text in ["é", "日本語日本語", "５.５", "−5", "٣", "5\u{a0}000", "15 é 2026", "€", "%", ".", ",", "'", "-", "1.2.3,4", "ſ", "İ 5 2026", "2026-é-01", "May", "10 é", "\u{0}", "1é2026", &long, &longest] {
        for field in ["maturity", "coupon", "yield", "price", "price_type", "settlement", "frequency", "day_count", "face", "redemption"] {
            let mut pairs: Vec<(&str, &str)> = BASE.to_vec();
            if field != "price" {
                pairs.push(("yield", "5"));
            }
            pairs.retain(|(n, _)| *n != field);
            pairs.push((field, text));
            if let Ok(v) = calculate(&super::tests::input(&pairs)) {
                assert!(v.clean_price.is_finite() && v.yield_to_maturity_percent.is_finite(), "{field} {text}");
            }
        }
    }
    assert!(error(&[("maturity", &long), ("coupon", "5"), ("yield", "5")]).contains("At most 100 characters"));
}

#[test]
fn accepted_forms() {
    for date in ["2008-02-15", "20080215", "15 Feb 2008", "February 15, 2008", "15-Feb-2008", "2008/2/15", "2/15/2008", "15th February 2008"] {
        assert_eq!(ok(&with(&[("settlement", date), ("yield", "5")])).settlement.as_deref(), Some("2008-02-15"), "{date}");
    }
    for y in ["6.5", "6.5%", " 6.5 % ", "6,5", "6.5% p.a.", "6.5 percent", "+6.5"] {
        assert_eq!(ok(&with(&[("yield", y)])).yield_to_maturity_percent, 6.5, "{y}");
    }
    for f in ["1,000,000", "1 000 000", "1'000'000.00", "$1M", "USD 1,000,000.00", "1 million", "1000k EUR", "10,00,000"] {
        assert_eq!(ok(&with(&[("face", f), ("yield", "5")])).amounts.face_amount, 1e6, "{f}");
    }
    assert_eq!(ok(&with(&[("maturity", "10.5 years"), ("yield", "5")])).years_to_maturity, 10.5);
    assert_eq!(ok(&with(&[("maturity", "10 years"), ("settlement", "2024-02-29"), ("yield", "5")])).maturity.as_deref(), Some("2034-02-28"));
    assert_eq!(ok(&with(&[("price", "98.125%"), ("yield", "solve")])).clean_price, 98.125);
    assert_eq!(ok(&with(&[("yield", "5"), ("frequency", "quarterly"), ("day_count", "30/360")])).coupons_per_year, 4);
}

/// The last coupon period, as Excel, and a day count by which no day is left.
#[test]
fn last_period() {
    let v = ok(&[("settlement", "2026-03-10"), ("maturity", "2026-08-31"), ("coupon", "4"), ("yield", "6")]);
    noted(&v, "Only one payment is left. As in Excel, simple interest");
    noted(&v, "the sensitivity of this price itself");
    let late = [("settlement", "2026-12-30"), ("maturity", "2026-12-31"), ("coupon", "4"), ("frequency", "1"), ("day_count", "actual_360")];
    let v = ok(&[&late[..], &[("yield", "6")]].concat());
    noted(&v, "The last payment is 1 calendar day away. By the formula of Excel's PRICE (days in the period minus accrued days) it would be -4 days");
    // 364 of 360 days have accrued: (104 / (99 + 4 × 364/360) - 1) × 360.
    near(ok(&[&late[..], &[("price", "99")]].concat()).yield_to_maturity_percent, 333.8365322406691, 1e-9);
}

#[test]
fn zero_coupon_and_fractions() {
    let v = ok(&[("maturity", "5 years"), ("coupon", "0"), ("yield", "4")]);
    near(v.clean_price, 100.0 / 1.02f64.powi(10), 1e-11);
    assert_eq!((v.macaulay_duration_years, v.current_yield_percent, v.accrued_interest), (5.0, 0.0, 0.0));
    noted(&v, "zero-coupon bond");
    assert_eq!((v.payments_left, v.cash_flows.len(), v.cash_flows[0].years, v.cash_flows[0].payment), (1, 1, 5.0, 1000.0));
    let v = ok(&[("maturity", "4.75 years"), ("coupon", "6"), ("yield", "6")]);
    noted(&v, "4.75 years to maturity are 9.5 coupon periods, so 50%");
    near(v.accrued_interest, 1.5, 1e-12);
}

#[test]
fn report() {
    let v = ok(&[("maturity", "1 year"), ("coupon", "6"), ("yield", "5")]);
    assert_eq!(v.summary, "At a yield of 5% the clean price is 100.9637 per 100 of face value. No interest has accrued, so this is also what the buyer pays.");
    let r = v.report();
    assert!(r.contains("Clean price (quoted)    100.963712      1,009.64\n"), "{r}");
    assert!(r.contains("Effective annual yield  5.0625%"), "{r}");
    assert!(r.ends_with("No.   Years   Payment  Present value\n1    0.5000     30.00          29.27\n2    1.0000  1,030.00         980.37"), "{r}");
    assert_eq!((number::fixed(1234567.125, 2), number::fixed(-0.001, 2), number::short(0.1 + 0.2, 10)), ("1,234,567.13".into(), "0.00".into(), "0.3".into()));
}

#[test]
fn a_misplaced_comma_is_not_a_decimal_comma() {
    let base = [("settlement", "2008-02-15"), ("maturity", "2017-11-15"), ("coupon", "5.75"), ("yield", "6.5")];
    let with = |face: &'static str| [base.as_slice(), &[("face", face)]].concat();
    for face in ["1,0000", "10,0000", "1,23456"] {
        assert!(error(&with(face)).contains("is not clear"), "{face}");
    }
    assert!(calculate(&super::tests::input(&with("10,000"))).is_ok());
    assert!(calculate(&super::tests::input(&with("946,34"))).is_ok());
}
