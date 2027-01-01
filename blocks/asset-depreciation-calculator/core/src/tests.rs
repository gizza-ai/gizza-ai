use super::*;

fn with(pairs: &[(&'static str, &'static str)]) -> Input<'static> {
    let mut i = Input::default();
    for (name, v) in pairs {
        match *name {
            "cost" => i.cost = v,
            "salvage" => i.salvage_value = v,
            "method" => i.method = v,
            "life" => i.useful_life = v,
            "factor" => i.factor = v,
            "switch" => i.switch_to_straight_line = v,
            "recovery" => i.recovery_period = v,
            "total" => i.total_units = v,
            "units" => i.units_per_year = v,
            "months" => i.first_year_months = v,
            "start" => i.start_year = v,
            _ => panic!("{name}"),
        }
    }
    i
}

fn ok(pairs: &[(&'static str, &'static str)]) -> Schedule {
    let s = calculate(&with(pairs)).unwrap_or_else(|e| panic!("{pairs:?}: {e}"));
    check(&s);
    s
}

fn error(pairs: &[(&'static str, &'static str)]) -> String {
    calculate(&with(pairs)).err().unwrap_or_else(|| panic!("{pairs:?} gave a result"))
}

fn amounts(s: &Schedule) -> Vec<f64> {
    s.years.iter().map(|y| y.depreciation).collect()
}

fn cents(v: f64) -> i64 {
    (v * 100.0).round() as i64
}

/// True for every schedule.
fn check(s: &Schedule) {
    let mut book = cents(s.cost);
    for y in &s.years {
        assert!(y.depreciation >= 0.0, "{}", s.report());
        book -= cents(y.depreciation);
        assert_eq!(book, cents(y.book_value), "{}", s.report());
        assert!(book >= cents(s.salvage_value.unwrap_or(0.0)), "{}", s.report());
    }
    assert_eq!(cents(s.total_depreciation) + cents(s.not_depreciated), cents(s.depreciable_amount), "{}", s.report());
    assert_eq!(book, cents(s.final_book_value));
    assert!(s.years.len() <= MAX_YEARS + 1);
}

fn noted(s: &Schedule, text: &str) {
    assert!(s.notes.iter().any(|n| n.contains(text)), "{text}: {:#?}", s.notes);
}

/// Microsoft, help pages of SLN and SYD: SLN(30000, 7500, 10) = 2,250;
/// SYD(30000, 7500, 10, 1) = 4,090.91 and SYD(30000, 7500, 10, 10) = 409.09.
/// LibreOffice help: SYD(50000; 10000; 5; 1) = 13,333.33.
#[test]
fn microsoft_sln_and_syd() {
    assert_eq!(amounts(&ok(&[("cost", "30000"), ("salvage", "7500"), ("life", "10")])), [2250.0; 10]);
    let s = ok(&[("cost", "30000"), ("salvage", "7500"), ("life", "10"), ("method", "sum_of_years_digits")]);
    assert_eq!((s.years[0].depreciation, s.years[9].depreciation), (4090.91, 409.09));
    assert_eq!((s.years[0].rate.as_str(), s.final_book_value), ("10/55", 7500.0));
    assert_eq!(ok(&[("cost", "50000"), ("salvage", "10000"), ("life", "5"), ("method", "sum_of_years_digits")]).years[0].depreciation, 13333.33);
}

/// Microsoft, help page of DDB: DDB(2400, 300, 10, 1, 2) = 480, DDB(2400, 300, 10, 2, 1.5) = 306
/// and DDB(2400, 300, 10, 10) = 22.12 (cut at the salvage value).
#[test]
fn microsoft_ddb() {
    let base = [("cost", "2400"), ("salvage", "300"), ("life", "10"), ("method", "declining_balance")];
    let s = ok(&base);
    assert_eq!((s.years[0].depreciation, s.years[9].depreciation, s.final_book_value), (480.0, 22.12, 300.0));
    noted(&s, "In year 10 the calculated 64.42 was cut to 22.12");
    assert_eq!(ok(&[&base[..], &[("factor", "1.5")]].concat()).years[1].depreciation, 306.0);
}

/// Microsoft, help page of DB: DB(1000000, 100000, 6, period, 7) for periods 1 to 7.
/// LibreOffice help: DB(25000; 1000; 3; 2; 6) = 11,037.95.
#[test]
fn microsoft_db() {
    let s = ok(&[("cost", "$1,000,000"), ("salvage", "$100,000"), ("life", "6"), ("months", "7"), ("method", "excel_db")]);
    assert_eq!(amounts(&s), [186083.33, 259639.42, 176814.44, 120410.64, 81999.64, 55841.76, 15845.10]);
    assert_eq!((s.years[1].rate.as_str(), s.not_depreciated), ("31.9%", 3365.67));
    assert_eq!(ok(&[("cost", "25000"), ("salvage", "1000"), ("life", "3"), ("months", "6"), ("method", "excel_db")]).years[1].depreciation, 11037.95);
}

/// Microsoft, help page of VDB: VDB(2400, 300, 10, 0, 1) = 480. The other years were calculated
/// with LibreOffice's own code (ScVDB in sc/source/core/tool/interpr2.cxx), compiled and run.
#[test]
fn vdb() {
    let switch = [("method", "declining_balance"), ("switch", "true")];
    let s = ok(&[&[("cost", "2400"), ("salvage", "300"), ("life", "10")][..], &switch].concat());
    assert_eq!(amounts(&s), [480.0, 384.0, 307.2, 245.76, 196.61, 157.29, 125.83, 100.66, 80.53, 22.12]);
    let s = ok(&[&[("cost", "10000"), ("salvage", "0"), ("life", "5")][..], &switch].concat());
    assert_eq!(amounts(&s), [4000.0, 2400.0, 1440.0, 1080.0, 1080.0]);
    noted(&s, "Straight line is used from year 4 on");
    assert_eq!(s.final_book_value, 0.0);
}

/// IRS Publication 946 (2025), Appendix A, Table A-1, copied from the PDF of irs.gov (page 71).
#[test]
fn irs_table_a1() {
    let table: [(&'static str, &[f64]); 6] = [
        ("3", &[33.33, 44.45, 14.81, 7.41]),
        ("5", &[20.00, 32.00, 19.20, 11.52, 11.52, 5.76]),
        ("7", &[14.29, 24.49, 17.49, 12.49, 8.93, 8.92, 8.93, 4.46]),
        ("10", &[10.00, 18.00, 14.40, 11.52, 9.22, 7.37, 6.55, 6.55, 6.56, 6.55, 3.28]),
        ("15", &[5.00, 9.50, 8.55, 7.70, 6.93, 6.23, 5.90, 5.90, 5.91, 5.90, 5.91, 5.90, 5.91, 5.90, 5.91, 2.95]),
        ("20", &[3.750, 7.219, 6.677, 6.177, 5.713, 5.285, 4.888, 4.522, 4.462, 4.461, 4.462, 4.461, 4.462, 4.461, 4.462, 4.461, 4.462, 4.461, 4.462, 4.461, 2.231]),
    ];
    for (period, column) in table {
        // With a cost of 100,000 every 0.001% is 1.00.
        let s = ok(&[("cost", "100000"), ("method", "macrs"), ("recovery", period)]);
        let expected: Vec<f64> = column.iter().map(|p| (p * 1000.0_f64).round()).collect();
        assert_eq!(amounts(&s), expected, "{period}-year");
        for (y, p) in s.years.iter().zip(column) {
            assert_eq!(y.rate, if period == "20" { format!("{p:.3}%") } else { format!("{p:.2}%") });
        }
    }
}

/// IRS Publication 946 (2025), chapter 4: office furniture for $10,000, 7-year property, has the
/// deductions 1,429, 2,449, 1,749, 1,249, 893, 892, 893 and 446.
#[test]
fn irs_example() {
    let s = ok(&[("cost", "$10,000"), ("method", "macrs"), ("recovery", "7-year property"), ("salvage", "500"), ("start", "2025")]);
    assert_eq!(amounts(&s), [1429.0, 2449.0, 1749.0, 1249.0, 893.0, 892.0, 893.0, 446.0]);
    assert_eq!((s.years[7].calendar_year, s.salvage_value, s.final_book_value), (Some(2032), None, 0.0));
    noted(&s, "MACRS ignores the salvage value, so 500.00 is not used");
}

#[test]
fn first_year_months() {
    // By hand: 10 years of 2,250, half a year at each end.
    let s = ok(&[("cost", "30000"), ("salvage", "7500"), ("life", "10"), ("months", "6")]);
    assert_eq!((s.years.len(), s.years[0].depreciation, s.years[10].depreciation), (11, 1125.0, 1125.0));
    assert_eq!(s.years[0].rate, "10% × 6/12");
    noted(&s, "The first year counts 6 of 12 months. The rest moves to an extra year at the end. 6 is the number of months in use");
    // By hand: 5/15, 4/15 ... of 15,000 is 5,000, 4,000 ...; 3 months of one and 9 of the one before.
    let s = ok(&[("cost", "15000"), ("life", "5"), ("months", "3"), ("method", "sum_of_years_digits")]);
    assert_eq!(amounts(&s), [1250.0, 4750.0, 3750.0, 2750.0, 1750.0, 750.0]);
}

/// VDB(10000, 0, 5, start, end, 2, no_switch) for 0 to 0.5, 0.5 to 1.5 and so on, and
/// VDB(10000, 500, 7.5, ...) for 0 to 0.25 and so on, from LibreOffice's ScVDB as above.
#[test]
fn vdb_with_parts_of_years() {
    let half = [("cost", "10000"), ("life", "5"), ("months", "6"), ("method", "declining_balance")];
    let s = ok(&half);
    assert_eq!(amounts(&s), [2000.0, 3200.0, 1920.0, 1152.0, 691.2, 259.2]);
    assert_eq!((s.years[0].rate.as_str(), s.years[1].rate.as_str()), ("40% × 6/12", "40%"));
    let s = ok(&[&half[..], &[("switch", "true")]].concat());
    assert_eq!(amounts(&s), [2000.0, 3200.0, 1920.0, 1260.0, 1080.0, 540.0]);
    assert_eq!((s.years[3].rate.as_str(), s.years[4].rate.as_str()), ("partly straight line", "straight line"));
    let s = ok(&[("cost", "10000"), ("salvage", "500"), ("life", "7.5"), ("months", "3"), ("method", "declining_balance"), ("switch", "true")]);
    assert_eq!(amounts(&s), [666.67, 2488.89, 1825.19, 1338.47, 981.54, 740.49, 648.33, 648.33, 162.09]);
    noted(&s, "is 162.09 instead of 162.08");
}

#[test]
fn units_of_production() {
    // By hand: (25,000 - 5,000) / 100,000 = 0.20 per unit.
    let base = [("cost", "25000"), ("salvage", "5000"), ("method", "units_of_production")];
    let s = ok(&[&base[..], &[("total", "100000"), ("units", "20000; 35000; 30000; 25000")]].concat());
    assert_eq!(amounts(&s), [4000.0, 7000.0, 6000.0, 3000.0]);
    assert_eq!((s.years[3].rate.as_str(), s.rate.starts_with("0.2 per unit")), ("15,000 of 25,000 units", true));
    noted(&s, "Only units up to that total count");
    let s = ok(&[&base[..], &[("total", "100000"), ("units", "20000; 0; 30000")]].concat());
    assert_eq!((s.not_depreciated, s.years[1].depreciation), (10000.0, 0.0));
    noted(&s, "10,000.00 above the salvage value is not depreciated yet");
    let s = ok(&[&base[..], &[("units", "20000, 60000, 20000")]].concat());
    assert_eq!(amounts(&s), [4000.0, 12000.0, 4000.0]);
    noted(&s, "total_units was not given");
    let s = ok(&[&base[..], &[("total", "100k miles"), ("units", "40,000 miles")]].concat());
    assert_eq!(amounts(&s), [8000.0, 8000.0, 4000.0]);
    noted(&s, "every year has 40,000 units");
    for (units, total, message) in [
        ("", "100", "needs the units of each year"),
        ("1500", "", "needed if units_per_year is one number"),
        ("0; 0", "100", "more than 0 units"),
        ("5", "0", "total_units: it must be above 0"),
        ("1", "1000", "take 1000 years"),
        ("5;;6", "", "number 2 is empty"),
        ("5;-6", "", "year 2: -6 is negative"),
        ("2026: 1500; 2027: 1200", "", "more than one number"),
        ("5 m", "100", "could mean million"),
    ] {
        let e = calculate(&Input { units_per_year: units, total_units: total, ..with(&base) }).unwrap_err();
        assert!(e.contains(message), "{units}: {e}");
    }
}

#[test]
fn rounding_goes_to_the_last_year() {
    let s = ok(&[("cost", "10000"), ("life", "3")]);
    assert_eq!(amounts(&s), [3333.33, 3333.33, 3333.34]);
    noted(&s, "The last depreciation, in year 3, is 3,333.34 instead of 3,333.33");
    // Half a cent goes up, also in binary fractions that are just below.
    assert_eq!(ok(&[("cost", "2.01"), ("life", "2")]).years[0].depreciation, 1.01);
    // More years than cents
    assert_eq!(ok(&[("cost", "0.50"), ("life", "100")]).total_depreciation, 0.5);
    assert_eq!(ok(&[("cost", "999999999999.99"), ("life", "99.9999"), ("months", "1")]).final_book_value, 0.0);
}

#[test]
fn declining_balance_ends() {
    let s = ok(&[("cost", "10000"), ("salvage", "200"), ("life", "5"), ("method", "declining_balance")]);
    assert_eq!((s.final_book_value, s.not_depreciated), (777.6, 577.6));
    noted(&s, "After year 5, 577.60 above the salvage value is not depreciated");
    let s = ok(&[("cost", "10000"), ("salvage", "5000"), ("life", "5"), ("method", "declining_balance"), ("start", "2026")]);
    assert_eq!(amounts(&s), [4000.0, 1000.0, 0.0, 0.0, 0.0]);
    noted(&s, "In year 2 (2027) the calculated 2,400.00 was cut to 1,000.00");
    noted(&s, "fully depreciated in year 2 (2027), before the end");
    let s = ok(&[("cost", "10000"), ("life", "1.5"), ("method", "declining_balance")]);
    assert_eq!(amounts(&s), [10000.0, 0.0]);
    noted(&s, "limited to 100% a year");
    // 1 - 0.1^(1/100) = 0.0228 is rounded up to 0.023, so Excel ends below the salvage value.
    let s = ok(&[("cost", "1000"), ("salvage", "100"), ("life", "100"), ("method", "excel_db")]);
    assert_eq!(s.final_book_value, 100.0);
    noted(&s, "Excel's DB does not stop at the salvage value");
    noted(&ok(&[("cost", "1000"), ("life", "5"), ("method", "excel_db")]), "the rate of Excel's DB is 100%");
    noted(&ok(&[("cost", "1000"), ("salvage", "999"), ("life", "50"), ("method", "excel_db")]), "rounds to 0 here");
}

/// Two plausible readings: refused, or read the usual way with a note.
#[test]
fn ambiguous_input() {
    let sl = [("life", "10")];
    let db = [("cost", "1000"), ("life", "10"), ("method", "declining_balance")];
    let up = [("cost", "1000"), ("method", "units_of_production")];
    for (pairs, message) in [
        ([&sl[..], &[("cost", "1.500")]].concat(), "could be 1500 or 1.5. Write one"),
        ([&sl[..], &[("cost", "1.234")]].concat(), "could be 1234 or 1.2340"),
        ([&sl[..], &[("cost", "30.000 EUR")]].concat(), "could be 30000 or 30."),
        ([&sl[..], &[("cost", "(500)")]].concat(), "without brackets"),
        ([&sl[..], &[("cost", "10-20")]].concat(), "more than one number"),
        ([&db[..], &[("factor", "20%")]].concat(), "looks like a yearly rate"),
        ([&db[..], &[("factor", "150")]].concat(), "or 1.5 or 150%"),
        ([&up[..], &[("units", "100,200")]].concat(), "could be one number or several"),
        ([&up[..], &[("units", "100,200,300")]].concat(), "could be one number or several"),
        ([&up[..], &[("units", "100 200")]].concat(), "could be one number or several"),
        ([&up[..], &[("units", "1500,12")]].concat(), "could be one number or several"),
        ([&up[..], &[("units", "1500,12, 700")]].concat(), "could be one number or two"),
        (vec![("cost", "1000"), ("life", "120")], "120 months"),
        (vec![("cost", "1000"), ("life", "2030")], "looks like a calendar year"),
        (vec![("cost", "1000"), ("life", "60m")], "Write 60 months"),
        (vec![("cost", "1000"), ("life", "10"), ("months", "July")], "For an asset in use from 1 July"),
    ] {
        let e = error(&pairs);
        assert!(e.contains(message), "{pairs:?}: {e}");
    }
    let s = ok(&[("cost", "1,500"), ("life", "10")]);
    assert_eq!(s.cost, 1500.0);
    noted(&s, "1,500 was read as 1500, with a thousands comma");
    let s = ok(&[("cost", "1000"), ("salvage", "0.1"), ("life", "10")]);
    noted(&s, "read as an amount of 0.10");
    let s = ok(&[("cost", "1000"), ("salvage", "10%"), ("life", "10")]);
    assert_eq!(s.final_book_value, 100.0);
    noted(&s, "percentage of the cost: 100.00");
    noted(&ok(&[("cost", "1000"), ("life", "60")]), "was read as years. If these are months, write 60 months");
    let s = ok(&[("cost", "1000"), ("life", "60 months")]);
    assert_eq!(s.years.len(), 5);
    noted(&s, "read as 5 years");
    noted(&ok(&[("cost", "1000"), ("life", "5"), ("months", "7")]), "not the month of the year");
    for units in ["1500,1200,1000", "1500 1200 1000", "1500, 1200, 1000", "1,500; 1,200; 1,000", "1500\n1200\n1000\n", "[1500, 1200, 1000]"] {
        let s = ok(&[&up[..], &[("units", units)]].concat());
        assert_eq!(amounts(&s), [405.41, 324.32, 270.27], "{units}");
    }
}

/// What an error message proposes must work.
#[test]
fn proposed_numbers_work() {
    for (cost, value) in [("1500", 1500.0), ("1.2340", 1.23), ("1.5", 1.5), ("30 000", 30000.0), ("1.234,50 €", 1234.5), ("1'500.5", 1500.5), ("0,5", 0.5), (".5", 0.5), ("Rs.500", 500.0), ("500.", 500.0), ("12,34,567", 1234567.0), ("2.5 million", 2_500_000.0), ("30k USD", 30000.0), ("1234.567", 1234.57)] {
        assert_eq!(ok(&[("cost", cost), ("life", "1")]).cost, value, "{cost}");
    }
}

#[test]
fn errors() {
    for (pairs, message) in [
        (vec![("life", "5")], "no cost was given"),
        (vec![("cost", "0"), ("life", "5")], "must be above 0"),
        (vec![("cost", "-5"), ("life", "5")], "negative"),
        (vec![("cost", "abc"), ("life", "5")], "not a number"),
        (vec![("cost", "5 apples"), ("life", "5")], "not a currency"),
        (vec![("cost", "1000000000000"), ("life", "5")], "below 10^12"),
        (vec![("cost", "1000k million"), ("life", "5")], "not a currency"),
        (vec![("cost", "$5"), ("salvage", "€1"), ("life", "5")], "Use one currency"),
        (vec![("cost", "1000"), ("salvage", "1000.01"), ("life", "5")], "more than the cost"),
        (vec![("cost", "1000"), ("salvage", "101%"), ("life", "5")], "not a percentage from 0% to 100%"),
        (vec![("cost", "1000"), ("life", "0")], "must be above 0"),
        (vec![("cost", "1000"), ("life", "100.1")], "limit of 100 years"),
        (vec![("cost", "1000"), ("life", "５")], "could not be read"),
        (vec![("cost", "1000"), ("life", "5.5"), ("method", "sum_of_years_digits")], "needs whole years"),
        (vec![("cost", "1000"), ("life", "5.5"), ("method", "excel_db")], "whole periods"),
        (vec![("cost", "1000"), ("life", "0.5"), ("method", "declining_balance")], "at least 1 year"),
        (vec![("cost", "1000"), ("life", "5"), ("months", "0")], "from 1 to 12"),
        (vec![("cost", "1000"), ("life", "5"), ("months", "13")], "from 1 to 12"),
        (vec![("cost", "1000"), ("life", "5"), ("start", "26")], "four digits"),
        (vec![("cost", "1000"), ("method", "macrs")], "the macrs method needs it"),
        (vec![("cost", "1000"), ("method", "macrs"), ("recovery", "4")], "is not possible"),
        (vec![("cost", "1000"), ("method", "macrs"), ("recovery", "27.5")], "mid-month"),
        (vec![("cost", "1000"), ("life", "5"), ("switch", "maybe")], "Use true or false"),
        (vec![("cost", "1000"), ("life", "5"), ("factor", "2")], "method: this is missing"),
    ] {
        let e = error(&pairs);
        assert!(e.contains(message), "{pairs:?}: {e}");
    }
    let long = "é".repeat(MAX_CHARS + 1);
    assert!(calculate(&Input { cost: &long, useful_life: "5", ..Input::default() }).unwrap_err().contains("too long"));
    let long = "1;".repeat(MAX_LIST_CHARS);
    assert!(calculate(&Input { cost: "5", method: "units_of_production", units_per_year: &long, ..Input::default() }).unwrap_err().contains("too long"));
    let many = "1;".repeat(MAX_YEARS + 1);
    assert!(calculate(&Input { cost: "5", method: "units_of_production", units_per_year: &many, ..Input::default() }).unwrap_err().contains("there are 101 numbers"));
}

#[test]
fn other_cases() {
    let s = ok(&[("cost", "30000")]);
    assert_eq!(s.years.len(), 10);
    assert!(s.notes[0].contains("useful_life was not given, so 10 years were used"));
    // A non-whole life
    let s = ok(&[("cost", "7500"), ("life", "7.5")]);
    assert_eq!((s.years.len(), s.years[6].depreciation, s.years[7].depreciation), (8, 1000.0, 500.0));
    let s = ok(&[("cost", "1000"), ("life", "0.5")]);
    assert_eq!(amounts(&s), [1000.0]);
    noted(&ok(&[("cost", "1000"), ("salvage", "1000"), ("life", "5")]), "nothing to depreciate");
    let s = ok(&[("cost", "1000"), ("method", "Straight-Line"), ("life", "5"), ("recovery", "5"), ("total", "9")]);
    noted(&s, "Not used by this method: recovery_period, total_units.");
    noted(&ok(&[("cost", "1000"), ("method", "macrs"), ("recovery", "5"), ("months", "4")]), "first_year_months. The half-year convention");
    assert_eq!(
        ok(&[("cost", "900"), ("life", "2"), ("start", "2026")]).report(),
        "Straight line: 450.00 in year 1 (2026), 900.00 in total over 2 years. The book value at the end is 0.00.\n\nCost: 900.00\nSalvage value: 0.00\nTo depreciate: 900.00\nRate: 50% of the cost minus the salvage value per year (450.00)\n\nYear  Depreciation  Accumulated  Book value  Rate\n2026        450.00       450.00      450.00  50%\n2027        450.00       900.00        0.00  50%"
    );
}
