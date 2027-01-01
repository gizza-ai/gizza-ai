use crate::*;

/// 90,000 a year, 60,000 down, 6.5%, 30 years; every cost entered as 0.
fn base() -> Input<'static> {
    Input { income: "90000/year", monthly_debts: "0", down_payment: "60000", interest_rate: "6.5%", property_tax: "0", home_insurance: "0", pmi_rate: "0", ..Input::default() }
}

fn ok(input: &Input) -> Estimate {
    calculate(input).unwrap_or_else(|e| panic!("{e}"))
}

fn set<'a>(field: &str, value: &'a str) -> Input<'a> {
    let mut i: Input<'a> = base();
    match field {
        "income" => i.income = value,
        "monthly_debts" => i.monthly_debts = value,
        "down_payment" => i.down_payment = value,
        "interest_rate" => i.interest_rate = value,
        "loan_term" => i.loan_term = value,
        "property_tax" => i.property_tax = value,
        "home_insurance" => i.home_insurance = value,
        "hoa_fees" => i.hoa_fees = value,
        "pmi_rate" => i.pmi_rate = value,
        "front_end_limit" => i.front_end_limit = value,
        "back_end_limit" => i.back_end_limit = value,
        _ => panic!("{field}"),
    }
    i
}

/// SmartAsset, "How Much House Can I Afford?" (smartasset.com/mortgage/how-much-house-can-i-afford):
/// 36% of income for all debts and no front-end limit, 30 years at 7.23%, 20% down, property tax
/// 1.5% and insurance 0.5% of the price, rounded to the nearest 1,000.
#[test]
fn smartasset_table() {
    for (income, debts, price) in [("6000/month", "1200", 135_000.0), ("8000/month", "1200", 236_000.0), ("10000/month", "1200", 337_000.0), ("100000/year", "0", 422_000.0)] {
        let r = ok(&Input { income, monthly_debts: debts, down_payment: "20%", interest_rate: "7.23%", property_tax: "1.5%", home_insurance: "0.5%", front_end_limit: "none", ..Input::default() });
        assert_eq!((r.max_home_price / 1000.0).round() * 1000.0, price, "{income}");
        assert_eq!((r.binding_limit, r.front_end_max_housing), (Binding::BackEnd, None));
    }
}

/// mortgagecalculator.org, "How much income do I need to qualify": a home of 400,000 with 80,000
/// down at 6% for 30 years costs 1,918.56 + 225 tax + 200 insurance = 2,343.56 a month. That needs
/// 8,369.86 a month at 28%, and leaves 669.59 for debts at 36%, so both limits bind.
#[test]
fn qualifying_income_backwards() {
    let r = ok(&Input { income: "8369.86/month", monthly_debts: "669.59", down_payment: "80000", interest_rate: "6", property_tax: "2700/year", home_insurance: "2400/year", ..Input::default() });
    // Their income is rounded to a cent, which is worth less than one unit of the price.
    assert!((r.max_home_price - 400_000.0).abs() <= 1.0, "{}", r.max_home_price);
    let m = r.monthly_cost.unwrap();
    assert!((m.principal_and_interest - 1918.56).abs() < 0.011 && (m.total - 2343.56).abs() < 0.011, "{m:?}");
    assert!((r.front_end_max_housing.unwrap() - r.back_end_max_housing).abs() < 0.011);
}

/// InCharge, homeownership guide, table 4-6: loan payments for 30 years, in whole dollars.
/// With only the loan to pay and a front end of 100%, the income is the payment.
#[test]
fn incharge_payment_table() {
    for (income, rate, loan) in [("1073/month", "5%", 200_000.0), ("1199/month", "6%", 200_000.0), ("1264/month", "6.5%", 200_000.0), ("1996/month", "7%", 300_000.0), ("2201/month", "8%", 300_000.0), ("841/month", "9.5%", 100_000.0)] {
        let r = ok(&Input { income, interest_rate: rate, down_payment: "0", front_end_limit: "100", back_end_limit: "100", ..base() });
        // The table cuts off the cents (6.5% is 1,264.14, but 5% is 1,073.64), and a dollar of
        // payment is worth less than 200 of the loan.
        assert!((r.max_home_price - loan).abs() < 200.0, "{rate}: {}", r.max_home_price);
    }
}

/// InCharge, table 4-5: income x 36% minus other debts, in whole dollars.
#[test]
fn incharge_back_end_table() {
    for (income, debts, payment) in [("4500/month", "598", 1022.0), ("2482/month", "312", 582.0), ("5252/month", "683", 1208.0)] {
        assert_eq!(ok(&Input { income, monthly_debts: debts, ..base() }).back_end_max_housing.round(), payment);
    }
}

/// Bisection over whole prices with 50-digit decimals in Python: the highest price whose cost,
/// with the loan paid off by the sum of the discount factors, stays within both limits.
/// Fields in the order of `Input`, then the price and the monthly cost.
#[test]
fn reference_script() {
    #[rustfmt::skip]
    let cases = [
        ("81700/year", "1667", "3%", "9.125%", "120 months", "1.1%", "0.5%", "0", "0.5%", "28%", "36%", 55639.0, 784.00),
        ("57100/year", "0", "90%", "0.5%", "240 months", "2.3%", "0%", "350.5", "0%", "28%", "36%", 416985.0, 1332.33),
        ("191600/year", "640", "90%", "5.25%", "180 months", "0%", "0.5%", "0", "0.85%", "28%", "36%", 3662846.0, 4470.67),
        ("223300/year", "2836", "109000.00", "6%", "366 months", "2.3%", "0.35%", "75", "0.85%", "28%", "36%", 543246.0, 3863.00),
        ("255200/year", "1279", "19.99%", "7.23%", "360 months", "5005/year", "0%", "0", "1.5%", "28%", "43%", 858890.0, 5954.66),
        ("293700/year", "367", "146500.00", "6%", "480 months", "1.1%", "0.5%", "350.5", "1.5%", "28%", "36%", 926561.0, 6852.99),
        ("292000/year", "0", "187000.00", "5.25%", "366 months", "1.1%", "0.5%", "350.5", "0.85%", "28%", "50%", 1012546.0, 6813.33),
        ("381800/year", "0", "140500.00", "5.25%", "600 months", "2900/year", "0.5%", "350.5", "0.5%", "28%", "36%", 1627851.0, 8908.67),
        ("231100/year", "2579", "173000.00", "0%", "366 months", "2.3%", "0.35%", "350.5", "1.5%", "36%", "36%", 865000.0, 4151.42),
        ("98000/year", "0", "112500.00", "2.875%", "120 months", "1.1%", "0.5%", "0", "0%", "28%", "36%", 307953.0, 2286.66),
        ("271300/year", "0", "53000.00", "18%", "600 months", "0.55%", "0.5%", "75", "0.85%", "100%", "43%", 631837.0, 9721.57),
        ("24900/year", "2036", "46500.00", "5.25%", "360 months", "0%", "0%", "350.5", "0.85%", "100%", "43%", 0.0, 0.0),
    ];
    for (income, monthly_debts, down_payment, interest_rate, loan_term, property_tax, home_insurance, hoa_fees, pmi_rate, front_end_limit, back_end_limit, price, cost) in cases {
        let r = ok(&Input { income, monthly_debts, down_payment, interest_rate, loan_term, property_tax, home_insurance, hoa_fees, pmi_rate, front_end_limit, back_end_limit });
        assert_eq!((r.max_home_price, r.monthly_cost.map_or(0.0, |m| m.total)), (price, cost), "{income} {down_payment}");
    }
}

#[test]
fn which_limit_binds() {
    // 28% of 7,500 is 2,100 and 36% is 2,700, so 600 of debts make them equal.
    for (debts, binding) in [("599", Binding::FrontEnd), ("600", Binding::Both), ("601", Binding::BackEnd)] {
        let r = ok(&set("monthly_debts", debts));
        assert_eq!((r.binding_limit, r.front_end_max_housing), (binding, Some(2100.0)), "{debts}");
    }
}

/// 0%: 2,100 a month for 360 months is 756,000.
#[test]
fn no_interest() {
    let r = ok(&set("interest_rate", "0"));
    assert_eq!((r.max_home_price, r.loan_amount), (816_000.0, 756_000.0));
    // A tiny rate is close to that.
    assert!((ok(&set("interest_rate", "0.000001%")).max_home_price - 816_000.0).abs() <= 1.0);
}

#[test]
fn debts_above_the_limit() {
    // 36% of 7,500 is 2,700.
    let r = ok(&set("monthly_debts", "3000"));
    assert_eq!((r.affordable, r.max_home_price, r.loan_amount, r.back_end_max_housing, r.binding_limit), (false, 0.0, 0.0, 0.0, Binding::BackEnd));
    assert_eq!((r.monthly_cost.is_none(), r.total_debt_percent_of_income), (true, 40.0));
    assert!(r.summary.starts_with("No home price fits these limits. Debts of 3,000.00 a month use up the whole back-end limit of 2,700.00 a month (36% of 7,500)") && r.summary.contains("fall by more than 300.00"), "{}", r.summary);
    let r = ok(&set("monthly_debts", "2700"));
    assert!(!r.affordable && r.summary.contains("They would have to fall. "), "{}", r.summary);
    // Fees above the budget.
    let r = ok(&set("hoa_fees", "2100"));
    assert!(!r.affordable && r.summary.contains("already cost 2,100.00 a month"), "{}", r.summary);
    assert!(!r.report().contains("-0") && !r.report().contains("NaN"));
    assert!(!ok(&Input { down_payment: "0", ..set("income", "0.01/year") }).affordable);
}

/// Price x 10% / 12 = 2,100 gives 252,000, less than the down payment.
#[test]
fn no_loan_needed() {
    let r = ok(&Input { down_payment: "300000", property_tax: "10%", ..base() });
    assert_eq!((r.max_home_price, r.loan_amount, r.down_payment), (252_000.0, 0.0, 252_000.0));
    assert!(r.notes[0].contains("252,000 of the down payment of 300,000"), "{:?}", r.notes);
}

#[test]
fn mortgage_insurance() {
    let input = |down_payment, pmi_rate| Input { interest_rate: "0", down_payment, pmi_rate, ..base() };
    // Without interest: 2,100 = loan x (1/360 + 1.2%/12), so the loan is 2,100 / 0.00377778 = 555,882.35.
    let r = ok(&input("60000", "1.2%"));
    assert_eq!((r.max_home_price, r.binding_limit), (615_882.0, Binding::FrontEnd));
    // 20% down, as a percentage or not: 2,100 x 360 = 756,000 is 80% of 945,000.
    for down in ["20%", "189000", "200000"] {
        assert_eq!(ok(&input(down, "1.2%")).monthly_cost.unwrap().mortgage_insurance, 0.0, "{down}");
    }
    assert_eq!(ok(&input("189000", "1.2%")).max_home_price, 945_000.0);
    // One less down: with insurance only about 743,881 fits, so 20% down is the end: 5 x 188,999.
    let r = ok(&input("188999", "1.2%"));
    assert_eq!((r.max_home_price, r.binding_limit), (944_995.0, Binding::MortgageInsurance));
    assert!(r.monthly_cost.as_ref().unwrap().total < 2100.0 && r.report().contains("mortgage insurance on top would not fit"));
    // No rate, no guess: only a note.
    let r = ok(&input("60000", ""));
    assert!(r.max_home_price == 816_000.0 && r.notes.iter().any(|n| n.contains("7.35% of the price") && n.contains("pmi_rate")), "{:?}", r.notes);
}

#[test]
fn left_out_costs_are_named() {
    let r = ok(&Input { income: "90000/year", down_payment: "20%", interest_rate: "6.5", ..Input::default() });
    assert_eq!(r.notes.len(), 2, "{:?}", r.notes);
    assert!(r.notes[0].contains("No debts") && r.notes[1].contains("property_tax") && r.notes[1].contains("home_insurance"));
    assert!(ok(&base()).notes.iter().all(|n| !n.contains("Not counted")));
}

/// Two plausible readings: refused, and the message shows how to write each.
#[test]
fn ambiguous_input_is_refused() {
    for (field, value, message) in [
        ("income", "90000", "Write 90000/year or 90000/month"),
        ("income", "$90k", "Write $90k/year or $90k/month"),
        ("income", "90.000/year", "Write 90000 for the first, or 90.0000 for the second"),
        ("income", "60000 + 45000/year", "60000 could be per year or per month"),
        ("income", "4000 semi-monthly", "for a year or a month"),
        ("income", "5000/month after tax", "before tax"),
        ("monthly_debts", "350 150", "put + between several"),
        ("interest_rate", "6 1/2", "such as 6.5%"),
        ("down_payment", "0.2", "Write 20% for that part of the price"),
        ("monthly_debts", "(350)", "negative amount or one in brackets"),
        ("down_payment", "20", "Write 20% for the percentage, or 20k"),
        ("down_payment", "1.5M", "Write the number out"),
        ("interest_rate", "0.065", "could be 0.065% or 6.5%"),
        ("property_tax", "1.1", "Write 1.1% for a part of the home price, or 1.1/year"),
        ("property_tax", "4800", "Write 4800/year or 4800/month"),
        ("home_insurance", "$150", "Write $150/year or $150/month"),
        ("pmi_rate", "0.005", "could be 0.005% or 0.5%"),
        ("front_end_limit", "0.28", "could be 0.28% or 28%"),
        ("back_end_limit", "1", "could be 1% or 100%"),
        ("loan_term", "360", "For months write 360 months"),
    ] {
        let error = calculate(&set(field, value)).unwrap_err();
        assert!(error.contains(message), "{field} {value}: {error}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    for (field, value, message) in [
        ("interest_rate", "6,5", "6,5 was read as 6.5, with a decimal comma"),
        ("interest_rate", "65", "65 was read as 65% a year"),
        ("income", "3000 biweekly", "every two weeks, 26 times a year"),
        ("monthly_debts", "350,5", "read as 350.5"),
        ("interest_rate", "6.5% APR", "an APR includes fees"),
    ] {
        let r = ok(&set(field, value));
        assert!(r.notes.iter().any(|n| n.contains(message)), "{field} {value}: {:?}", r.notes);
    }
    // A plain debt is per month, and the result says so.
    assert!(ok(&set("monthly_debts", "500")).report().contains("- Debts: 500 per month"));
}

#[test]
fn ways_to_write_it() {
    for income in ["$90,000/year", "90000 per year", "90k a year", "90,000 annually", "$90,000 p.a.", "7500/month", "7500/mo", "7500 monthly gross", "USD 90'000 / yr", "45000/year + 3750/month", "12,00,000/year", "+7500 / month"] {
        let r = ok(&set("income", income));
        let expected = if income.starts_with("12,") { 100_000.0 } else { 7500.0 };
        assert_eq!(r.monthly_income, expected, "{income}");
    }
    // A plain space is not a thousands separator here, a no-break space is.
    assert!(calculate(&set("income", "7 500/month")).is_err());
    assert_eq!(ok(&set("income", "7\u{a0}500/month")).monthly_income, 7500.0);
    // 52 weeks, 26 pay days: 1,500 x 52 / 12 and 3,000 x 26 / 12.
    assert_eq!(ok(&set("income", "1500/week")).monthly_income, 6500.0);
    assert_eq!(ok(&set("income", "3000 every two weeks")).monthly_income, 6500.0);
    for (field, a, b) in [
        ("property_tax", "4800/year", "$400 per month"),
        ("property_tax", "1.2%", "1.2 % of the price per year"),
        ("down_payment", "60k", "$60,000"),
        ("down_payment", "20%", "20 percent down"),
        ("interest_rate", "6.125", "6.125% per year"),
        ("interest_rate", "6.5%", "6.5% fixed"),
        ("loan_term", "30", "30-year fixed"),
        ("loan_term", "15 yrs", "180 months"),
        ("hoa_fees", "150", "1800/year"),
        ("monthly_debts", "none", "0"),
    ] {
        assert_eq!(ok(&set(field, a)).max_home_price, ok(&set(field, b)).max_home_price, "{a} {b}");
    }
}

#[test]
fn currencies() {
    let r = ok(&Input { income: "€7.500,00/month", down_payment: "EUR 60000", ..base() });
    assert_eq!(r.currency.as_deref(), Some("€"));
    assert!(r.summary.contains("Housing costs €2,"), "{}", r.summary);
    let r = ok(&Input { income: "600000/month", down_payment: "¥5,000,000", ..base() });
    assert!(r.summary.contains("¥"));
    let r = ok(&Input { income: "JPY 600000/month", down_payment: "5000000", ..base() });
    assert!(r.summary.contains("Housing costs JPY 168,000 a month"), "{}", r.summary);
    assert!(calculate(&Input { income: "$7500/month", down_payment: "€60000", ..base() }).unwrap_err().contains("one currency"));
}

#[test]
fn refused() {
    let long = "1".repeat(MAX_CHARS + 1);
    let many = vec!["1"; MAX_PARTS + 1].join("+");
    for (field, value, message) in [
        ("income", "0/year", "more than 0"),
        ("income", "-5000/month", "negative"),
        ("income", "50000-60000/year", "range"),
        ("income", "7500*12", "calculation"),
        ("income", "40/hour", "for a year or a month"),
        ("income", "plenty", "no number"),
        ("income", "9000000000000000/year", "too large"),
        ("income", long.as_str(), "At most 200 characters"),
        ("income", "9,00,00/year", "not one number"),
        ("monthly_debts", many.as_str(), "At most 20"),
        ("monthly_debts", "350 +", "nothing on one side"),
        ("down_payment", "50000 + 10000", "calculation"),
        ("down_payment", "95%", "from 0% to 90%"),
        ("down_payment", "500/month", "whole down payment"),
        ("interest_rate", "$6", "amount of money"),
        ("interest_rate", "0.5%/month", "yearly percentage"),
        ("interest_rate", "101%", "from 0% to 100%, not 101%"),
        ("loan_term", "5/1 ARM", "fixed rate"),
        ("loan_term", "0", "from 1 to 50 years"),
        ("loan_term", "10.05", "whole number of months"),
        ("property_tax", "1.1%/month", "per year"),
        ("property_tax", "12%", "from 0% to 10%"),
        ("hoa_fees", "2%", "is a percentage"),
        ("pmi_rate", "150/month", "yearly percentage"),
        ("back_end_limit", "none", "cannot be left out"),
        ("front_end_limit", "28/36", "calculation"),
    ] {
        let error = calculate(&set(field, value)).unwrap_err();
        assert!(error.contains(message), "{field} {value}: {error}");
        assert!(error.starts_with(field), "{error}");
    }
}

/// Odd characters at every place where the text is cut.
#[test]
fn unicode_does_not_panic() {
    for odd in ["é😀", "\u{202e}5\u{301}", "ß20İ%", "€", "５００", "1\u{a0}", "%", ",", ".5.", "’1’", "Rs.", "k", "20%é", "1é/year", "+", "1+", "\u{0}"] {
        for field in ["income", "monthly_debts", "down_payment", "interest_rate", "loan_term", "property_tax", "home_insurance", "hoa_fees", "pmi_rate", "front_end_limit", "back_end_limit"] {
            let _ = calculate(&set(field, odd));
            let _ = calculate(&set(field, &odd.repeat(30)));
        }
    }
}

/// The largest result still has no noise in it.
#[test]
fn extremes() {
    let r = ok(&Input { income: "1000000000000/month", interest_rate: "0", loan_term: "50", front_end_limit: "100", back_end_limit: "100", down_payment: "0", ..base() });
    assert_eq!(r.max_home_price, 600e12);
    let r = ok(&Input { interest_rate: "100%", loan_term: "50", ..base() });
    // At 100% a year nearly everything is interest: 2,100 x 12 = 25,200 of loan.
    assert_eq!(r.max_home_price, 85_200.0);
    assert_eq!(r.monthly_cost.unwrap().total, 2100.0);
}
