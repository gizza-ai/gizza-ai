use super::*;

fn input<'a>(fixed_costs: &'a str, price: &'a str, variable_cost: &'a str) -> Input<'a> {
    Input { fixed_costs, price, variable_cost, ..Input::default() }
}

fn ok(fixed_costs: &str, price: &str, variable_cost: &str) -> BreakEven {
    calculate(&input(fixed_costs, price, variable_cost)).unwrap()
}

fn err(fixed_costs: &str, price: &str, variable_cost: &str) -> String {
    calculate(&input(fixed_costs, price, variable_cost)).unwrap_err()
}

/// OpenStax, Principles of Managerial Accounting, 3.2: Hicks Manufacturing, Marshall &
/// Hirito, Channing's Chairs and College Creations (its revenue is by hand: units × 500).
/// https://openstax.org/books/principles-managerial-accounting/pages/3-2-calculate-a-break-even-point-in-units-and-dollars
#[test]
fn openstax_break_even_and_target_profit() {
    for (fixed, price, variable, units, revenue, target, target_units, target_revenue) in [
        ("$18,000", "$100", "$20", 225.0, 22500.0, "$16,000", 425.0, 42500.0),
        // $24,000 after 40% tax is $40,000 before tax.
        ("$18,000", "$100", "$20", 225.0, 22500.0, "$40,000", 725.0, 72500.0),
        ("$14,000", "$400", "$150", 56.0, 22400.0, "$10,000", 96.0, 38400.0),
        ("$100,000", "$500", "$300", 500.0, 250000.0, "$50,000", 750.0, 375000.0),
    ] {
        let r = calculate(&Input { target_profit: target, ..input(fixed, price, variable) }).unwrap();
        assert_eq!((r.break_even.units, r.break_even.revenue), (units, revenue));
        let t = r.target.unwrap();
        assert_eq!((t.units, t.revenue), (target_units, target_revenue));
    }
    let chairs = ok("$16,800", "$1,250", "$850");
    assert_eq!((chairs.break_even.units, chairs.break_even.revenue, chairs.contribution_margin_percent), (42.0, 52500.0, 32.0));
    assert_eq!(ok("18000", "100", "20").contribution_margin_percent, 80.0);
}

/// Same page: Hicks at 175 and 300 units, College Creations at 0, 1 and 501 units.
#[test]
fn openstax_profit_at_a_volume() {
    for (fixed, price, variable, units, revenue, profit) in [
        ("18000", "100", "20", "175", 17500.0, -4000.0),
        ("18000", "100", "20", "300", 30000.0, 6000.0),
        ("100000", "500", "300", "0", 0.0, -100000.0),
        ("100000", "500", "300", "1", 500.0, -99800.0),
        ("100000", "500", "300", "501", 250500.0, 200.0),
    ] {
        let e = calculate(&Input { expected_units: units, ..input(fixed, price, variable) }).unwrap().expected.unwrap();
        assert_eq!((e.revenue, e.profit, e.total_costs), (revenue, profit, revenue - profit), "{units}");
    }
}

/// OpenStax 3.3, the Back Door Café with 1,500 expected units: break-even units and
/// dollars, contribution margin and net income of all scenarios.
/// https://openstax.org/books/principles-managerial-accounting/pages/3-3-perform-break-even-sensitivity-analysis-for-a-single-product-under-changing-business-situations
#[test]
fn openstax_sensitivity() {
    for (fixed, price, variable, margin, units, revenue, income) in [
        ("2475", "3.75", "1.50", 2.25, 1100.0, 4125.0, 900.0),
        ("2475", "4.25", "1.50", 2.75, 900.0, 3825.0, 1650.0),
        ("2475", "3.75", "1.55", 2.20, 1125.0, 4218.75, 825.0),
        ("2700", "3.75", "1.50", 2.25, 1200.0, 4500.0, 675.0),
        ("2875", "3.75", "1.45", 2.30, 1250.0, 4687.5, 575.0),
        ("2875", "3.95", "1.45", 2.50, 1150.0, 4542.5, 875.0),
    ] {
        let r = calculate(&Input { expected_units: "1500", ..input(fixed, price, variable) }).unwrap();
        assert_eq!((r.contribution_margin_per_unit, r.break_even.units, r.break_even.revenue, r.expected.unwrap().profit), (margin, units, revenue, income));
    }
}

/// OpenStax 3.5, Manteo Machine: 1,700 units, $153,000; at 2,500 units the margin of
/// safety is $72,000 or 32% of $225,000.
/// https://openstax.org/books/principles-managerial-accounting/pages/3-5-calculate-and-interpret-a-companys-margin-of-safety-and-operating-leverage
#[test]
fn openstax_margin_of_safety() {
    let r = calculate(&Input { expected_units: "2,500", ..input("$85,000", "$90", "$40") }).unwrap();
    assert_eq!((r.break_even.units, r.break_even.revenue), (1700.0, 153000.0));
    let e = r.expected.unwrap();
    assert_eq!((e.revenue, e.margin_of_safety_revenue, e.margin_of_safety_percent, e.margin_of_safety_units), (225000.0, 72000.0, Some(32.0), 800.0));
}

/// Fractions of a unit, printed on https://www.pearson.com/channels/calculators/break-even-point-calculator:
/// $8,000 ÷ $3.30 = 2,424.24, rounded up to 2,425; $2,000 profit takes 3,031; at 2,800
/// the margin of safety is 375 (13.4%). $6,000 with a 70% margin is $8,571 of revenue.
#[test]
fn pearson_rounds_up() {
    let r = calculate(&Input { target_profit: "2000", expected_units: "2800", ..input("8000", "5.50", "2.20") }).unwrap();
    assert_eq!((r.break_even.units, r.break_even.units_exact), (2425.0, 2424.242424));
    assert_eq!(r.target.unwrap().units, 3031.0);
    let e = r.expected.unwrap();
    assert_eq!((e.margin_of_safety_units, e.margin_of_safety_percent), (375.0, Some(13.42)));
    assert_eq!(ok("6000", "100", "30%").break_even.revenue, 8571.43);
}

/// Printed by AccountingCoach (oil change: 100 cars, $5,000, with $1,500 profit 150),
/// Omni Calculator (180 units, $8,100) and Chase (500 units).
/// https://www.accountingcoach.com/break-even-point/explanation
/// https://www.omnicalculator.com/finance/break-even
/// https://www.chase.com/business/knowledge-center/grow/how-to-calculate-break-even-point
#[test]
fn other_published_examples() {
    let r = calculate(&Input { target_profit: "1500", ..input("1600 + 800 + 600", "50", "14 + 4 + 0.5 + 0.5 + 1") }).unwrap();
    assert_eq!((r.break_even.units, r.break_even.revenue, r.contribution_margin_percent, r.target.unwrap().units), (100.0, 5000.0, 60.0, 150.0));
    let r = ok("2700", "45", "30");
    assert_eq!((r.break_even.units, r.break_even.revenue), (180.0, 8100.0));
    assert_eq!(ok("10000", "50", "30").break_even.units, 500.0);
}

/// Random cases, calculated with Python's fractions.Fraction and rounded half up with
/// decimal.Decimal.
#[test]
#[rustfmt::skip]
fn python_reference() {
        // fixed, price, variable, percent of price, target, expected | units, revenue, target units, target revenue, profit, safety units, safety %, break-even price
    let cases = [
        ("9.84", "8980.31", "7363.85 + 0.0%", "86616.98", "9035", [1.0, 54.67, 54.0, 481258.86, 14604706.26, 9034.0, 100.00, 7363.86]),
        ("3.21", "1.11", "0.34 + 0.0%", "13848.75", "7562", [5.0, 4.63, 17990.0, 19968.41, 5819.53, 7557.0, 99.94, 0.35]),
        ("938290.17", "398.53", "342.73 + 0.0%", "92163.09", "7610", [16816.0, 6701376.01, 18467.0, 7359615.37, -513652.17, -9206.0, -120.96, 466.03]),
        ("180826.49", "3370.87", "661.87 + 6.5%", "77153.74", "17069", [73.0, 244806.70, 104.0, 349259.05, 42319164.81, 16996.0, 99.57, 719.22]),
        ("6133.59", "52.44", "18.87 + 0.0%", "27254.96", "19522", [183.0, 9581.34, 995.0, 52156.56, 649219.95, 19339.0, 99.06, 19.19]),
        ("502.64", "2.59", "0.41 + 0.0%", "71361.79", "1127", [231.0, 597.17, 32966.0, 85380.22, 1954.22, 896.0, 79.54, 0.86]),
        ("245874.04", "629.82", "535.34 + 0.0%", "13547.88", "6048", [2603.0, 1639038.82, 2746.0, 1729351.33, 325541.00, 3445.0, 56.97, 576.00]),
        ("357185.68", "80.97", "46.96 + 0.0%", "61080.85", "4975", [10503.0, 850377.08, 12299.0, 995796.56, -187985.93, -5528.0, -111.10, 118.76]),
        ("8.11", "6448.43", "838.29 + 0.0%", "54766.53", "15543", [1.0, 9.32, 10.0, 62959.29, 87198397.91, 15542.0, 100.00, 838.30]),
        ("9481.54", "410.73", "184.82 + 0.0%", "23533.19", "528", [42.0, 17238.52, 147.0, 60024.52, 109798.94, 486.0, 92.05, 202.78]),
        ("389192.11", "7.96", "2.92 + 28.0%", "33912.02", "6217", [138444.0, 1102009.53, 150507.0, 1198032.47, -371714.88, -132227.0, -2126.85, 91.01]),
        ("412.67", "1.22", "0.82 + 9.6%", "80593.79", "17474", [1459.0, 1779.76, 286364.0, 349363.27, 4530.38, 16015.0, 91.65, 0.94]),
        ("8948340.88", "9.24", "7.76 + 0.0%", "95589.03", "19536", [6046177.0, 55866668.74, 6110764.0, 56463454.30, -8919427.60, -6026641.0, -30848.90, 465.81]),
        ("996054.75", "7727.15", "4249.93 + 0.0%", "21880.95", "11389", [287.0, 2213453.41, 293.0, 2262077.71, 38606003.83, 11102.0, 97.48, 4337.39]),
        ("9.83", "629.16", "408.56 + 17.8%", "87052.78", "14072", [1.0, 56.94, 802.0, 504341.72, 1528343.34, 14071.0, 100.00, 497.04]),
        ("42285.23", "3365.08", "1080.79 + 39.4%", "36283.49", "3787", [45.0, 148462.00, 82.0, 275852.10, 3587359.16, 3742.0, 98.84, 1801.91]),
    ];
    for (fixed_costs, price, variable_cost, target_profit, expected_units, want) in cases {
        let r = calculate(&Input { fixed_costs, price, variable_cost, target_profit, expected_units }).unwrap();
        let (t, e) = (r.target.unwrap(), r.expected.unwrap());
        let got = [r.break_even.units, r.break_even.revenue, t.units, t.revenue, e.profit, e.margin_of_safety_units, e.margin_of_safety_percent.unwrap(), e.break_even_price.unwrap()];
        assert_eq!(got, want, "{fixed_costs} {price} {variable_cost}");
    }
}

#[test]
fn report_text() {
    // Hicks Manufacturing from OpenStax 3.2.
    let r = calculate(&Input { target_profit: "$16,000", expected_units: "300", ..input("$18,000", "$100", "$20") }).unwrap();
    assert_eq!(r.summary, "Break-even at 225 units or $22,500 of revenue. A profit of $16,000 takes 425 units or $42,500 of revenue. At 300 units: a profit of $6,000.");
    assert_eq!(
        r.report().split("\n\nNotes:").next().unwrap(),
        "Break-even point: 225 units
Break-even revenue: $22,500

Variable cost per unit: $20
Contribution margin per unit: $80 (80% of the price)

For a profit of $16,000: 425 units
Revenue for that: $42,500

At 300 units: revenue $30,000, total costs $24,000, a profit of $6,000
Margin of safety: 75 units, $7,500 or 25% of these sales
Lowest price without a loss at 300 units: $80

Profit at other sales:
- 0 units: revenue $0, a loss of $18,000
- 112 units: revenue $11,200, a loss of $9,040
- 225 units: revenue $22,500, no profit and no loss
- 337 units: revenue $33,700, a profit of $8,960
- 450 units: revenue $45,000, a profit of $18,000

Calculation:
- Contribution margin per unit = price − variable cost = $100 − $20 = $80
- Break-even units = fixed costs ÷ contribution margin = $18,000 ÷ $80 = 225 units
- Break-even revenue = fixed costs × price ÷ contribution margin = $18,000 × $100 ÷ $80 = $22,500
- Units for the target profit = (fixed costs + target profit) ÷ contribution margin = ($18,000 + $16,000) ÷ $80 = 425 units"
    );
    let r = calculate(&Input { expected_units: "2000", ..input("8000 €", "5.50 €", "1.70 + 0.50") }).unwrap();
    for line in ["Break-even point: 2,425 units (2,424.2424 rounded up)\nBreak-even revenue: 13,333.33 € (2,425 units bring in 13,337.50 €)", "Below break-even by 425 units, 2,333.33 € of revenue", "- Variable cost per unit = 1.70 € + 0.50 € = 2.20 €"] {
        assert!(r.report().contains(line), "{}", r.report());
    }
}

/// Payment fees: 2.9% of the price + 0.30, on top of 12.
#[test]
fn percentage_of_the_price() {
    // By hand: 12 + 1.45 + 0.30 = 13.75; 50 − 13.75 = 36.25; 7250 ÷ 36.25 = 200.
    let r = ok("7250", "50", "12 + 2.9% + 0.30");
    assert_eq!((r.variable_cost_per_unit, r.contribution_margin_per_unit, r.break_even.units, r.break_even.revenue), (13.75, 36.25, 200.0, 10000.0));
    assert!(r.report().contains("Variable cost per unit = 12 + 2.9% of 50 + 0.30 = 13.75"));
    assert!(err("100", "50", "100%").contains("no price is high enough"));
}

/// Text that a person could mean in two ways is refused, with both spellings.
#[test]
fn ambiguous_input_is_refused() {
    for (fixed, price, variable, part) in [
        ("1.500", "10", "5", "could be 1500 or 1.500. Write 1500 for the first, or 1.5000"),
        ("1234,567", "10", "5", "could be 1234567 or 1234.567"),
        ("1 500", "10", "5", "one number or several"),
        ("1200, 450", "10", "5", "put + between them"),
        ("1200 450", "10", "5", "put + between them"),
        ("2M", "10", "5", "a thousand or a million"),
        ("(500)", "10", "5", "brackets"),
        ("36000 per year", "10", "5", "same period"),
        ("$3,000/month", "10", "5", "same period"),
        ("20%", "10", "5", "is a percentage"),
        ("500", "10-12", "5", "range"),
        ("500", "10", "50c", "cents or pence"),
        ("$500", "€10", "5", "price is in €, but another amount is in $"),
        ("500", "10", "$5%", "currency and a % sign"),
        // The total instead of the cost of one unit.
        ("500", "10", "5000", "not the total for all units"),
    ] {
        let e = err(fixed, price, variable);
        assert!(e.contains(part), "{fixed} {price} {variable}: {e}");
    }
    for (target, units, part) in [("10%", "", "of revenue or of costs"), ("", "1.200", "could be 1200 or 1.200"), ("", "$3000", "not their revenue"), ("", "300 + 20", "is a sum"), ("-500", "", "is negative")] {
        let e = calculate(&Input { target_profit: target, expected_units: units, ..input("500", "10", "5") }).unwrap_err();
        assert!(e.contains(part), "{target} {units}: {e}");
    }
}

/// The usual reading is taken, and a note says which.
#[test]
fn chosen_reading_is_noted() {
    for (fixed, value, note) in [
        ("1,500", 300.0, "1,500 was read as 1500"),
        ("12,5", 2.5, "12,5 was read as 12.5, with a decimal comma"),
        ("0,500", 0.1, "0,500 was read as 0.500"),
        ("1,500k", 300000.0, "1,500k was read as 1500k"),
    ] {
        let r = ok(fixed, "10", "5");
        assert!(r.notes.iter().any(|n| n.contains(note)), "{:?}", r.notes);
        assert_eq!(r.break_even.units_exact, value);
    }
}

#[test]
fn number_formats() {
    for (text, fixed) in [
        ("1,234.50", 1234.5), ("1.234,50", 1234.5), ("1'234.50", 1234.5), ("1\u{a0}234,50", 1234.5), ("1\u{202f}234", 1234.0),
        ("12,34,567", 1234567.0), ("1.500.000", 1500000.0), ("50k", 50000.0), ("$1.5K", 1500.0), ("5k €", 5000.0), ("5kr", 5.0), ("5 KR", 0.0),
        ("Rs.500", 500.0), ("USD 500", 500.0), ("500 usd", 500.0), ("5 A$", 5.0), ("+500", 500.0), (".5", 0.5), ("1.1250", 1.125), ("0.125", 0.125),
    ] {
        // One unit brings in 1, so units are the fixed costs.
        match calculate(&input(text, "1", "0")) {
            Ok(r) => assert_eq!(r.break_even.units_exact, fixed, "{text}"),
            Err(e) => assert!(text == "5 KR" && e.contains("not a currency"), "{text}: {e}"),
        }
    }
    // $ and USD are the same, $ and CAD may not be.
    assert_eq!(ok("$500", "10 USD", "US$5").break_even.units, 100.0);
    assert!(err("$500", "10 CAD", "5").contains("price is in CAD, but another amount is in $"));
    for bad in ["é", "١٢", "５", "12é", "-5", "−5", "1..2", "1,2,3", "5.", ",", "%", "1e5", "5 PCS", "5 + ", "+ + 5", "$", "5$5", "1.2345678", "NaN", "inf"] {
        assert!(calculate(&input(bad, "10", "5")).is_err(), "{bad}");
    }
}

#[test]
fn zero_and_limits() {
    let r = calculate(&Input { expected_units: "0", target_profit: "0", ..input("0", "10", "0") }).unwrap();
    assert_eq!((r.break_even.units, r.break_even.revenue), (0.0, 0.0));
    assert!(r.notes[0].contains("every unit sold makes a profit"));
    assert_eq!(r.expected.unwrap().margin_of_safety_percent, None);
    assert!(err("", "10", "5").contains("fixed_costs is missing"));
    assert!(err("5", " ", "5").contains("price is missing"));
    assert!(err("5", "10", "").contains("Enter 0 if there is none"));
    assert!(err("5", "0", "0").contains("price is 0"));
    assert!(err("500", "10", "10").contains("the same as the price"));
    let e = calculate(&Input { expected_units: "100", ..input("500", "10", "12") }).unwrap_err();
    assert!(e.contains("higher than the price") && e.contains("With 100 units the price would have to be at least 17."), "{e}");

    // The largest values do not overflow.
    let max = "999999999999.999999";
    for (fixed, price, variable, target, units) in [(max, max, "0", max, max), (max, "0.01", "0", max, max), (max, max, "999999999999.99", "", "0.000001"), ("0.000001", max, "99.999999%", max, max), (max, max, "999999999999%", "", max)] {
        let _ = calculate(&Input { target_profit: target, expected_units: units, ..input(fixed, price, variable) });
    }
    assert!(err(max, "1.000001", "1").contains("more than 10^15 units"));
    assert!(err("1000000000000", "1", "0").contains("At most 12 digits"));
    assert!(err("999999999999 + 1", "1", "0").contains("At most 12 digits"));
    assert!(err("999999999999k", "1", "0").contains("At most 12 digits"));
    assert!(calculate(&input(&"9".repeat(MAX_CHARS + 1), "1", "0")).unwrap_err().contains("200 characters"));
    assert!(calculate(&input(&"é".repeat(100_000), "1", "0")).unwrap_err().contains("too long"));
    assert_eq!(ok(&vec!["1"; MAX_PARTS].join("+"), "1", "0").break_even.units, 20.0);
    assert!(err(&vec!["1"; MAX_PARTS + 1].join("+"), "1", "0").contains("21 parts"));
}

/// 0.1 + 0.2 style noise, and rounding that hides or invents a fraction.
#[test]
fn no_rounding_noise() {
    let r = ok("0.30", "0.30", "0.20");
    assert_eq!((r.break_even.units, r.contribution_margin_per_unit), (3.0, 0.1));
    assert!(r.report().contains("Break-even point: 3 units\n"));
    // 100.00001 units: 101, and the text shows why.
    assert!(ok("1000.0001", "10", "0").report().contains("101 units (100.00001 rounded up)"));
    let r = calculate(&Input { expected_units: "2424.5", ..input("8000", "5.50", "2.20") }).unwrap();
    // A profit and a margin of safety always go together.
    assert!(r.report().contains("a profit of 0.85\nMargin of safety: 0 units"), "{}", r.report());
    // Dinars have 3 decimals and yen none. Prices below a cent keep their decimals.
    assert!(ok("KWD 10", "KWD 0.7", "0").report().contains("Break-even revenue: KWD 10 (15 units bring in KWD 10.500)"));
    assert!(ok("JPY 1000", "3", "1").report().contains("Break-even revenue: JPY 1,500\n"));
    let r = calculate(&Input { expected_units: "1000", ..input("1", "0.0035", "0.001") }).unwrap();
    assert_eq!((r.break_even.units, r.expected.unwrap().break_even_price), (400.0, Some(0.002)));
}
