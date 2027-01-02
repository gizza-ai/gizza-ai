use super::*;

fn plan() -> Input<'static> {
    Input { amount: "500", duration: "10", annual_return: "8", ..Input::default() }
}

fn list(amount: &'static str, prices: &'static str) -> Input<'static> {
    Input { amount, prices, ..Input::default() }
}

fn ok(i: Input) -> Plan {
    calculate(&i).unwrap_or_else(|e| panic!("{i:?}: {e}"))
}

fn err(i: Input) -> String {
    calculate(&i).map(|r| r.summary).expect_err(&format!("{i:?}"))
}

fn projection(i: Input) -> Projection {
    ok(i).projection.unwrap()
}

fn at(i: Input) -> AtPrices {
    ok(i).at_prices.unwrap()
}

fn prices(text: &str) -> Vec<f64> {
    let i = Input { amount: "100", prices: text, ..Input::default() };
    ok(i).at_prices.unwrap().by_purchase.iter().map(|r| r.price).collect()
}

fn has_note(i: Input, text: &str) {
    let r = ok(i);
    assert!(r.notes.iter().any(|n| n.contains(text)) && r.report().contains(text), "{i:?}: {:?}", r.notes);
}

// ---- Known answers from outside this code ----

/// Microsoft, help page of Excel's FV, example 2: FV(12%/12, 12, -1000) = 12,682.50.
#[test]
fn microsoft_fv_end_of_period() {
    let r = projection(Input { amount: "1000", duration: "1", annual_return: "12", return_type: "nominal", timing: "end", ..Input::default() });
    assert_eq!((r.regular_value, r.total_invested, r.regular_gain, r.purchases), (12682.5, 12000.0, 682.5, 12));
}

/// The same page, example 3: FV(11%/12, 35, -2000, , 1) = 82,846.25.
#[test]
fn microsoft_fv_start_of_period() {
    let r = projection(Input { amount: "2000", duration: "35", duration_unit: "months", annual_return: "11", return_type: "nominal", ..Input::default() });
    assert_eq!((r.regular_value, r.purchases), (82846.25, 35));
}

/// compoundladder.com, dollar cost averaging calculator: 500 a month, 10 years, 8%: 91,473,
/// and 60,000 at once 133,178, a difference of 41,705 (purchases at the end, 8%/12).
#[test]
fn compoundladder_lump_sum() {
    let r = projection(Input { return_type: "nominal", timing: "end", ..plan() });
    assert_eq!((r.regular_value.round(), r.lump_sum_value.round(), r.lump_sum_advantage.round(), r.total_invested), (91473.0, 133178.0, 41705.0, 60000.0));
}

/// miniwebtool.com, dollar cost averaging calculator: 500 a month at 10% for 10 years is
/// 103,276 (purchases at the start, 10%/12).
#[test]
fn miniwebtool_start() {
    assert_eq!(projection(Input { annual_return: "10", return_type: "nominal", ..plan() }).regular_value.round(), 103276.0);
}

/// calculate.co.nz, regular vs lump sum investing: 60,000 in 12 monthly parts, the first at
/// once, yearly returns as growth over a full year, 2.35% on the waiting cash. The page prints
/// both values for these market returns.
#[test]
fn calculate_co_nz_effective_return_with_cash() {
    for (market, at_once, drip) in [
        ("-40", 36000.0, 46528.58), ("-30", 42000.0, 50287.5), ("-20", 48000.0, 53873.12), ("-10", 54000.0, 57317.42), ("0", 60000.0, 60643.54),
        ("5", 63000.0, 62267.89), ("7", 64200.0, 62910.99), ("10", 66000.0, 63868.87), ("20", 72000.0, 67006.88), ("30", 78000.0, 70068.25),
    ] {
        let r = projection(Input { amount: "60000", amount_is: "total", duration: "12", duration_unit: "months", annual_return: market, cash_return: "2.35", ..Input::default() });
        assert_eq!((r.lump_sum_value, r.regular_value, r.amount_per_purchase), (at_once, drip, 5000.0), "{market}");
    }
    // The cost of spreading over other times, at 7%.
    for (months, cost) in [("3", 225.25), ("6", 570.61), ("12", 1289.01), ("18", 2045.58), ("24", 2841.92), ("36", 4560.58)] {
        let r = projection(Input { amount: "60000", amount_is: "total", duration: months, duration_unit: "months", annual_return: "7", cash_return: "2.35", ..Input::default() });
        assert_eq!(r.lump_sum_advantage, cost, "{months}");
    }
}

/// empower.com, "What is dollar-cost averaging?": 200 at 20, 16, 25 and 20 buys 40.5 shares
/// (10, 12.5, 8, 10), average cost 19.75, average price 20.25.
#[test]
fn empower_table() {
    let r = at(list("$200", "$20, $16, $25, $20"));
    assert_eq!((r.total_invested, r.shares, round(r.average_cost, 2), r.average_price), (800.0, 40.5, 19.75, 20.25));
    assert_eq!(r.by_purchase.iter().map(|p| p.shares).collect::<Vec<_>>(), [10.0, 12.5, 8.0, 10.0]);
}

/// statefarm.com, dollar-cost averaging: 100 a month at 12 prices, average price 10.57,
/// average cost 10.53; the first ten numbers of shares as printed (the last two are cut off there, not rounded).
#[test]
fn state_farm_table() {
    let r = at(list("100", "10.00\n9.78\n10.40\n9.62\n10.50\n10.75\n9.87\n10.75\n11.10\n11.50\n11.30\n11.25"));
    assert_eq!((r.total_invested, round(r.average_price, 2), round(r.average_cost, 2)), (1200.0, 10.57, 10.53));
    let shares: Vec<f64> = r.by_purchase.iter().map(|p| round(p.shares, 3)).collect();
    assert_eq!(shares[..10], [10.0, 10.225, 9.615, 10.395, 9.524, 9.302, 10.132, 9.302, 9.009, 8.696]);
}

/// wellsfargoadvisors.com, dollar-cost averaging: 500 a month at 12 prices, average cost
/// 26.22, average price 26.42.
#[test]
fn wells_fargo_table() {
    let r = at(list("500", "24;25;28;30;27;22;24;27;26;29;28;27"));
    assert_eq!((r.total_invested, round(r.average_cost, 2), round(r.average_price, 2)), (6000.0, 26.22, 26.42));
}

/// chrismenardtraining.com, DCA vs lump sum in Excel: 600 at 5.00 is 120 shares, 720 at 6.00.
/// The same page buys for 100 at 2.00 (50 shares) and 6.25 (16 shares).
#[test]
fn menard_lump_sum() {
    let r = at(Input { amount: "600", amount_is: "total", prices: "5, 5, 5, 5, 5, 5", current_price: "6", ..Input::default() });
    assert_eq!((r.lump_sum_shares, r.lump_sum_value, r.regular_value, r.lump_sum_advantage), (120.0, 720.0, 720.0, 0.0));
    assert_eq!(at(list("100", "2.00, 6.25")).by_purchase.iter().map(|p| p.shares).collect::<Vec<_>>(), [50.0, 16.0]);
}

/// Python, decimal arithmetic with 50 digits, summing every purchase on its own. In the order
/// regular, lump sum.
#[test]
fn python_decimal() {
    for (i, regular, lump) in [
        (Input { annual_return: "7", ..plan() }, 86009.44, 118029.08),
        (Input { annual_return: "-5", ..plan() }, 46837.24, 35924.22),
        (Input { amount: "100", frequency: "weekly", annual_return: "7", ..plan() }, 74380.14, 102291.87),
        (Input { amount: "1000", duration: "1", annual_return: "7", cash_return: "4", ..plan() }, 12674.15, 12840.0),
    ] {
        let r = projection(i);
        assert_eq!((r.regular_value, r.lump_sum_value), (regular, lump), "{i:?}");
    }
}

// ---- Behaviour ----

#[test]
fn effective_is_not_nominal() {
    let e = projection(plan());
    let n = projection(Input { return_type: "nominal", ..plan() });
    assert_eq!((e.effective_annual_return_percent, e.return_per_period_percent), (8.0, 0.643403));
    // 1.08 ^ (1/12) and (1 + 0.08/12) ^ 12, as in any table of effective rates: 8.30%.
    assert_eq!((round(n.effective_annual_return_percent, 2), n.return_per_period_percent), (8.3, 0.666667));
}

#[test]
fn who_is_ahead_is_called_an_assumption() {
    for (rate, cash, start) in [("8", "", "The lump sum comes out ahead"), ("-8", "", "Regular investing comes out ahead because this calculation assumes the same loss"), ("2", "5", "Regular investing comes out ahead because the assumed return is lower than"), ("0", "", "With these assumptions the time")] {
        let r = ok(Input { annual_return: rate, cash_return: cash, ..plan() });
        assert!(r.summary.contains(start) && r.report().contains(start), "{}", r.summary);
        assert!(rate == "0" || r.summary.contains("That is an assumption, not a finding"));
    }
}

#[test]
fn zero_return_and_total_loss() {
    let r = projection(Input { annual_return: "0", ..plan() });
    assert_eq!((r.regular_value, r.lump_sum_value, r.regular_gain, r.regular_gain_percent), (60000.0, 60000.0, 0.0, 0.0));
    let r = projection(Input { annual_return: "-99", timing: "end", ..plan() });
    assert!(r.regular_value > 0.0 && r.lump_sum_value == 0.0);
    assert_eq!(r.lump_sum_gain_percent, -100.0);
    let r = at(Input { current_price: "0", ..list("100", "20, 10") });
    assert_eq!((r.regular_value, r.regular_gain_percent), (0.0, -100.0));
}

#[test]
fn rows_by_year() {
    let r = projection(Input { duration: "18", duration_unit: "months", ..plan() });
    assert_eq!(r.by_year.iter().map(|y| (y.year, y.invested, y.not_yet_invested)).collect::<Vec<_>>(), [(1.0, 6000.0, 3000.0), (1.5, 9000.0, 0.0)]);
    assert_eq!((r.by_year[1].regular_value, r.by_year[1].lump_sum_value), (r.regular_value, r.lump_sum_value));
    // One year of purchases does not depend on what follows.
    assert_eq!(r.by_year[0].regular_value, projection(Input { duration: "1", ..plan() }).regular_value);
    assert!(projection(Input { duration: "1", ..plan() }).by_year.is_empty());
    assert!(projection(Input { show_table: "false", ..plan() }).by_year.is_empty());
    assert_eq!(projection(Input { duration: "100", frequency: "weekly", annual_return: "3", ..plan() }).by_year.len(), 100);
}

#[test]
fn durations() {
    for (duration, unit, frequency, n) in [
        ("0.5", "years", "monthly", 6), ("6", "months", "weekly", 26), ("18", "months", "quarterly", 6), ("24", "purchases", "every_two_weeks", 24),
        ("10 years", "", "annually", 10), ("18 months", "", "", 18), ("18 months", "months", "", 18), ("5200", "purchases", "weekly", 5200),
    ] {
        assert_eq!(projection(Input { duration, duration_unit: unit, frequency, annual_return: "1", ..plan() }).purchases, n, "{duration} {unit} {frequency}");
    }
    for (duration, unit, frequency, message) in [
        ("5", "months", "weekly", "is 21.6667 purchases, which is not a whole number. Set duration_unit to purchases and enter 21 or 22."),
        ("1", "months", "annually", "enter 1."),
        ("101", "years", "monthly", "more than 100 years"),
        ("5201", "purchases", "weekly", "At most 100 years"),
        ("0", "years", "monthly", "above 0"),
        ("-5", "years", "monthly", "could not be read"),
        ("9".repeat(99).leak(), "years", "monthly", "more than 100 years"),
    ] {
        let e = err(Input { duration, duration_unit: unit, frequency, ..plan() });
        assert!(e.contains(message), "{duration} {unit}: {e}");
    }
}

/// Inputs a person could mean in two ways: refused, with both readings or the way out.
#[test]
fn ambiguous_input_is_refused() {
    let p = plan();
    for (i, message) in [
        (Input { amount: "1.500", ..p }, "could be 1500 or 1.500"),
        (Input { amount: "1 500", ..p }, "could be one number or several"),
        (Input { amount: "(500)", ..p }, "in brackets"),
        (Input { amount: "500 a month", ..p }, "frequency"),
        (Input { amount: "6000 total", ..p }, "amount_is"),
        (Input { amount: "10%", ..p }, "is a percentage"),
        (Input { annual_return: "0.07", ..p }, "could be 0.07% or 7%"),
        (Input { frequency: "biweekly", ..p }, "twice in a period or every second one"),
        (Input { duration: "18 months", duration_unit: "years", ..p }, "Set duration_unit to months"),
        (Input { duration: "2035", ..p }, "looks like a calendar year"),
        (Input { duration: "10m", ..p }, "not clear"),
        (Input { duration: "120", ..p }, "If you mean months or purchases, set duration_unit"),
        (list("100", "20,16"), "could be one price or several"),
        (list("100", "1,500"), "could be one price or several"),
        (list("100", "100,105,110"), "could be one price or several"),
        (list("100", "20,16, 25"), "decimal comma or two prices"),
        (list("100", "100 105 110"), "could be one price or several"),
        (list("100", "1.500\n1,520"), "different decimal marks"),
        (list("100", "20.5\n16,25"), "different decimal marks"),
        (list("100", "2024-01-15 20\n2024-02-15 16"), "contains a date"),
        (list("100", "Jan 20\nFeb 16"), "contains a date"),
        (list("100", "1\t20\n2\t16"), "more than one value"),
        (list("100", "20;;16"), "no. 2 is empty"),
        (Input { amount_is: "total", prices: "20, 16", ..p }, "the duration has 120 and the price list 2"),
        (list("$100", "€20, €16"), "is in €, but another number is in $"),
    ] {
        let e = err(i);
        assert!(e.contains(message), "{i:?}: {e}");
    }
}

/// Only an amount: the assumed values are named.
#[test]
fn defaults_are_noted() {
    let r = ok(Input { amount: "500", ..Input::default() });
    assert_eq!(r.projection.as_ref().unwrap().regular_value, 86009.44);
    assert_eq!(r.notes, ["duration is not set, so 10 years are used.", "annual_return is not set, so 7% a year is assumed. Set the return you want to assume."]);
    has_note(Input { annual_return: "", ..plan() }, "annual_return is not set");
    assert!(ok(list("500", "20")).projection.is_none());
}

/// Inputs that are read the usual way, and the result says how.
#[test]
fn chosen_reading_is_noted() {
    has_note(Input { amount: "1,500", ..plan() }, "1,500 was read as 1500, with a thousands comma");
    has_note(Input { amount: "12,5", ..plan() }, "12,5 was read as 12.5, with a decimal comma");
    has_note(Input { amount: "1.2M", ..plan() }, "1.2M was read as 1.2 million");
    has_note(Input { annual_return: "6,5", ..plan() }, "6,5 was read as 6.5%");
    has_note(Input { duration: "1,5", ..plan() }, "1,5 was read as 1.5");
    has_note(list("100", "1,500\n1,520"), "1,500 was read as 1500, with a thousands comma");
    has_note(list("100", "10.125\n10.250"), "10.125 was read with a decimal point, not as 10125");
    has_note(list("100", "20,5\n16,25"), "20,5 was read with a decimal comma");
    has_note(list("100", "20\n\n16"), "1 empty line was skipped");
    has_note(Input { prices: "20, 16", ..plan() }, "two separate calculations");
    has_note(Input { cash_return: "4", ..list("100", "20, 16") }, "cash_return was not used");
    // One amount per purchase or for all: the result always names both.
    assert!(ok(Input { amount: "12000", duration: "1", ..plan() }).summary.contains("12,000 at the start of every month for 1 year (12 purchases, 144,000 in total)"));
    assert!(ok(Input { amount: "12000", amount_is: "total", duration: "1", ..plan() }).summary.contains("1,000 at the start of every month for 1 year (12 purchases, 12,000 in total)"));
}

#[test]
fn price_lists() {
    for (text, expected) in [
        ("20\n16.5\n25", &[20.0, 16.5, 25.0][..]),
        ("20, 16.5, 25", &[20.0, 16.5, 25.0]),
        ("20,16.5,25", &[20.0, 16.5, 25.0]),
        ("20,16,25,20", &[20.0, 16.0, 25.0, 20.0]),
        ("20.5,16", &[20.5, 16.0]),
        ("[20, 16.5, 25]", &[20.0, 16.5, 25.0]),
        ("20\t16.5\t25", &[20.0, 16.5, 25.0]),
        ("20; 16,5; 25", &[20.0, 16.5, 25.0]),
        ("20,\r\n16.5,\r\n25\r\n", &[20.0, 16.5, 25.0]),
        ("Price\n$20.00\n$16.50\n", &[20.0, 16.5]),
        ("\"1,500.25\"\n\"1,480\"", &[1500.25, 1480.0]),
        ("1.500,25\n1.480", &[1500.25, 1480.0]),
        ("1,500, 1,480.50", &[1500.0, 1480.5]),
        ("20 €\n16,50 €", &[20.0, 16.5]),
        ("60k\n1.1k", &[60000.0, 1100.0]),
        ("1\u{a0}500\n1\u{a0}480", &[1500.0, 1480.0]),
        ("0.00001234", &[0.00001234]),
        ("42", &[42.0]),
    ] {
        assert_eq!(prices(text), expected, "{text:?}");
    }
    let r = ok(list("$50", "0.00001234, 0.00002"));
    assert!(r.summary.contains("$0.0000152628"), "{}", r.summary);
}

#[test]
fn bad_prices() {
    for (text, message) in [
        ("20, 0, 25", "no. 2 is 0"),
        ("20\n-16", "line 2 is negative"),
        ("20\n10-12", "is a range"),
        ("20\nabc 16", "not a currency this tool knows"),
        ("Price", "Enter a number such as 24.50"),
        ("20\n5%", "is a percentage"),
        ("20, 1/2", "contains a date or more than a price"),
        ("1234567890123", "too large"),
        ("1.1234567890123", "13 decimals"),
        ("20 🙂, 16", "not a currency"),
    ] {
        let e = err(Input { amount: "100", prices: text, ..Input::default() });
        assert!(e.contains(message), "{text}: {e}");
    }
    let many = |n: usize| "20.5\n".repeat(n);
    let run = |p: String| calculate(&Input { amount: "100", prices: &p, ..Input::default() });
    let r = run(many(MAX_PRICES)).unwrap();
    assert!(r.notes[0].contains("more than 100 prices") && r.at_prices.unwrap().by_purchase.is_empty());
    assert!(run(many(MAX_PRICES + 1)).unwrap_err().contains("has 1001 prices"));
    assert!(run(" ".repeat(MAX_LIST_CHARS + 1)).unwrap_err().contains("too long"));
    assert_eq!(run(many(MAX_ROWS)).unwrap().at_prices.unwrap().by_purchase.len(), MAX_ROWS);
}

/// The average cost is never above the average price, and equal prices show no noise.
#[test]
fn equal_prices() {
    let r = at(list("100", "0.3, 0.3, 0.3"));
    assert_eq!((r.average_cost, r.average_price, r.regular_value, r.regular_gain, r.lump_sum_advantage), (0.3, 0.3, 300.0, 0.0, 0.0));
    assert!(!ok(list("100", "0.3, 0.3, 0.3")).report().contains("average cost is lower"));
    assert!(ok(list("100", "3, 0.3")).report().contains("average cost is lower"));
}

#[test]
fn missing_and_wrong_input() {
    for (i, message) in [
        (Input::default(), "amount is missing"),
        (Input { annual_return: "", prices: "20", ..plan() }, "annual_return is missing"),
        (Input { duration: "", prices: "20", ..plan() }, "or remove annual_return to use only the prices"),
        (Input { current_price: "20", ..plan() }, "only used together with prices"),
        (Input { amount: "0", ..plan() }, "above 0"),
        (Input { amount: "-500", ..plan() }, "is negative"),
        (Input { amount: "1".repeat(101).leak(), ..plan() }, "too long"),
        (Input { amount: "999999999999", ..plan() }, "more than 1 trillion"),
        (Input { annual_return: "-100", ..plan() }, "from -99% to 1000%"),
        (Input { annual_return: "1001", ..plan() }, "from -99% to 1000%"),
        (Input { annual_return: "1000", duration: "100", ..plan() }, "more than 1 trillion"),
        (Input { cash_return: "-1", ..plan() }, "from 0% to 100%"),
        (Input { timing: "middle", ..plan() }, "timing must be one of: start, end"),
        (Input { amount: "５００", ..plan() }, "is not a number"),
    ] {
        let e = err(i);
        assert!(e.contains(message), "{i:?}: {e}");
    }
}

#[test]
fn currencies_and_layout() {
    let r = ok(Input { amount: "€1.500,00", duration: "2", annual_return: "0", ..plan() });
    assert_eq!(r.currency.as_deref(), Some("€"));
    assert!(r.report().contains("Regular investing: €36,000\n- You invest €1,500 at the start of every month, 24 times: €36,000\n- Gain: €0 (0% of what you invested)"), "{}", r.report());
    assert!(r.report().contains("\nYear  Invested  Regular  Waiting  At once\n   1   €18,000  €18,000  €18,000  €36,000\n"), "{}", r.report());
    let r = ok(Input { amount: "JPY 100000", amount_is: "total", duration: "3", duration_unit: "months", ..plan() });
    assert!(r.summary.contains("about JPY 33,333 at the start of every month for 3 months (3 purchases, JPY 100,000 in total)"), "{}", r.summary);
    assert!(ok(Input { amount: "0.125", ..plan() }).summary.contains("0.125 at the start"));
}
