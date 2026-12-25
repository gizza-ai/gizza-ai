use super::*;

fn try_bet(win_probability: &str, odds: &str) -> Result<Kelly, String> {
    calculate(&Input { win_probability, odds, ..Input::default() })
}

fn bet(win_probability: &str, odds: &str) -> Kelly {
    try_bet(win_probability, odds).unwrap_or_else(|e| panic!("{win_probability} {odds}: {e}"))
}

fn try_format(odds: &str, odds_format: &str) -> Result<Kelly, String> {
    calculate(&Input { win_probability: "50%", odds, odds_format, ..Input::default() })
}

fn try_trade(win_probability: &str, gain: &str, loss: &str) -> Result<Kelly, String> {
    calculate(&Input { win_probability, odds: &format!("{gain}/{loss}"), odds_format: "gain_loss", ..Input::default() })
}

fn trade(win_probability: &str, gain: &str, loss: &str) -> Kelly {
    try_trade(win_probability, gain, loss).unwrap()
}

fn with_money(bankroll: &str, kelly_fraction: &str) -> Result<Kelly, String> {
    calculate(&Input { win_probability: "55%", odds: "-110", bankroll, kelly_fraction, ..Input::default() })
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} is not {b}");
}

/// As published: rounded to the decimals of `text`.
fn shows(v: f64, text: &str) {
    let decimals = text.split_once('.').map_or(0, |(_, f)| f.len());
    assert_eq!(format!("{v:.decimals$}"), text);
}

/// en.wikipedia.org/wiki/Kelly_criterion: a coin with 60% heads at even money and $25. Kelly is
/// 20% of the bankroll per toss, and the average growth 2.034% per round.
#[test]
fn wikipedia_coin() {
    let r = calculate(&Input { win_probability: "0.6", odds: "1/1", bankroll: "$25", ..Input::default() }).unwrap();
    assert_eq!((r.stake_percent, r.stake_amount, r.decimal_odds), (20.0, Some(5.0), Some(2.0)));
    shows(r.growth_per_bet_percent, "2.034");
}

/// topendsports.com Kelly criterion calculator, worked examples, table and FAQ.
#[test]
fn topendsports_examples() {
    for (p, odds, full, quarter) in [
        ("45%", "+150", "8.33", "2.08"),
        ("40%", "+180", "6.67", "1.67"),
        ("35%", "+250", "9", "2.25"),
        ("25%", "+500", "10", "2.50"),
        ("55%", "+110", "14.09", "3.52"),
    ] {
        let r = calculate(&Input { win_probability: p, odds, kelly_fraction: "1/4", ..Input::default() }).unwrap();
        shows(r.full_kelly_percent, full);
        shows(r.stake_percent, quarter);
    }
    shows(bet("55%", "1.909").full_kelly_percent, "5.50");
    assert_eq!(bet("50%", "-110").stake_percent, 0.0);
}

/// miniwebtool.com Kelly criterion calculator, FAQ: -110 at 55% is 5.5%, half Kelly 2.75%, implied
/// probability 52.4%; $1,000 at 55% and even money is $100, or $50 with half Kelly.
#[test]
fn miniwebtool_examples() {
    let r = with_money("", "half").unwrap();
    assert_eq!((r.full_kelly_percent, r.stake_percent), (5.5, 2.75));
    shows(r.break_even_probability_percent, "52.4");
    for (part, amount) in [("", 100.0), ("0.5", 50.0)] {
        let r = calculate(&Input { win_probability: "55%", odds: "evens", bankroll: "$1,000", kelly_fraction: part, ..Input::default() }).unwrap();
        assert_eq!(r.stake_amount, Some(amount));
    }
}

/// CFA Institute, Enterprising Investor, "The Kelly Criterion: You Don't Know the Half of It"
/// (2018): 60% chance of +20% or else -20% is 60%/20% - 40%/20% = 100%, with an expected value of
/// 4%; a reader's example with +20% or -10% is 60/10 - 40/20 = 4, or 400%.
#[test]
fn cfa_institute_examples() {
    let r = trade("60%", "20%", "20%");
    assert_eq!((r.stake_percent, r.expected_profit_percent, r.risk_percent), (100.0, 4.0, 20.0));
    assert!(r.notes.is_empty());
    let r = trade("60", "20", "10");
    assert_eq!(r.stake_percent, 400.0);
    assert!(r.notes[0].contains("borrowed money"));
}

/// Python 3 `decimal` with 60 digits: the stake that maximises the expected logarithm of the
/// wealth, by golden-section search, without the Kelly formula; with the growth there and at half.
#[test]
fn numeric_maximum() {
    for (p, odds, full, growth, half) in [
        ("55%", "-110", 5.5, 0.1378881908, 0.1033128665),
        ("40%", "3.75", 18.1818181818, 4.2668847877, 3.2591139483),
        ("55%", "11/10", 14.0909090909, 1.0968669662, 0.8210665895),
        ("48%", "+120", 4.6666666667, 0.1304033254, 0.0978628588),
        ("45%", "40¢", 8.3333333333, 0.5159372661, 0.3880802776),
        ("2%", "99/1", 1.0101010101, 0.3921287786, 0.3152224087),
    ] {
        let r = bet(p, odds);
        close(r.stake_percent, full);
        close(r.growth_per_bet_percent, growth);
        let r = calculate(&Input { win_probability: p, odds, kelly_fraction: "50%", ..Input::default() }).unwrap();
        close(r.growth_per_bet_percent, half);
    }
    for (p, gain, loss, full, growth) in [("60%", "40", "10", 500.0, 46.5078025792), ("35%", "45%", "-12%", 147.2222222222, 5.2908866659), ("60%", "20", "20", 100.0, 2.0339600501)] {
        let r = trade(p, gain, loss);
        close(r.stake_percent, full);
        close(r.growth_per_bet_percent, growth);
    }
}

/// vsin.com/kelly-criterion: -110 is 1.91 decimal and 10/11; 52¢ is a chance of 52%.
/// topendsports.com: +150 is 2.50.
#[test]
fn odds_notations() {
    let expected = bet("55%", "-110");
    shows(expected.decimal_odds.unwrap(), "1.91");
    for odds in ["10/11", "10 to 11", "\u{2212}110", " -110 ", "- 110"] {
        assert_eq!(bet("55%", odds), expected, "{odds}");
    }
    close(bet("55%", "52¢").break_even_probability_percent, 52.0);
    for odds in ["+150", "2.50", "2,5", "3/2", "1.5/1", "40%", "40¢", "40 cents", "$0.40", "40c"] {
        close(bet("50%", odds).american_odds.unwrap(), 150.0);
    }
    for (odds, format) in [("150", "american"), ("+150", "american"), ("1.5", "fractional"), ("3/2", "fractional"), ("0.4", "price"), ("40", "price"), ("40%", "price"), ("2.5", "decimal"), ("2.5", ""), ("2.5", "Auto")] {
        close(try_format(odds, format).unwrap().decimal_odds.unwrap(), 2.5);
    }
    close(bet("50%", "+1,200").decimal_odds.unwrap(), 13.0);
    close(bet("50%", "-100").decimal_odds.unwrap(), 2.0);
    close(bet("50%", "Evens").decimal_odds.unwrap(), 2.0);
}

#[test]
fn ambiguous_odds() {
    // Decimal odds, or 2 to 1.
    let r = bet("60%", "2");
    assert_eq!(r.decimal_odds, Some(2.0));
    assert!(r.notes[0].contains("write 2/1"), "{:?}", r.notes);
    // A win/loss ratio of 1.5 would be a good bet, decimal odds of 1.5 are not.
    assert!(bet("55%", "1.5").notes[0].contains("write 1.5/1"));
    assert!(bet("55%", "2.5").notes.is_empty());
    // A ratio: the amount at risk, or the position.
    assert!(try_format("2", "fractional").unwrap().notes[0].contains("stop-loss"));
    for (odds, message) in [
        ("150", "Write +150 or -150"),
        ("100", "could be American or decimal"),
        ("3:1", "both directions"),
        ("1:3", "both directions"),
        ("6-4", "a range"),
        ("1.9-2.0", "a range"),
        ("0.4", "set odds_format to price"),
        ("1", "even money"),
        ("1,909", "could be 1909 or 1.909"),
        ("+1.5", "point spread"),
        ("-50", "+100 or higher"),
    ] {
        let error = try_bet("50%", odds).unwrap_err();
        assert!(error.contains(message), "{odds}: {error}");
    }
    assert!(try_format("1", "price").unwrap_err().contains("1 cent or the full payout"));
    for (odds, format) in [("3/2", "decimal"), ("+150", "decimal"), ("40%", "decimal"), ("3/2", "american"), ("1.91", "american"), ("-110", "fractional"), ("40¢", "american"), ("2", "malay")] {
        assert!(try_format(odds, format).is_err(), "{odds} {format}");
    }
}

#[test]
fn ambiguous_probability() {
    for (text, percent) in [("0.55", 55.0), ("55", 55.0), ("55 %", 55.0), ("55 percent", 55.0), ("11/20", 55.0), (".55", 55.0), ("0,55", 55.0), ("0.5", 50.0), ("0.5%", 0.5), ("1.5", 1.5), ("1%", 1.0), ("0.550", 55.0), ("55.125", 55.125)] {
        close(bet(text, "3.5").win_probability_percent, percent);
    }
    // The result says how it was read.
    assert!(bet("0.5", "3.5").report().contains("Chance of winning: 50% (you entered 0.5)"));
    assert!(bet("1/4", "3.5").report().contains("Chance of winning: 25% (you entered 1/4)"));
    assert!(bet("50%", "3.5").report().contains("Chance of winning: 50%\n"));
    for (text, message) in [
        ("1", "could be 1% or 100%"),
        ("1.0", "could be 1% or 100%"),
        ("100%", "not below 100%"),
        ("110", "not below 100%"),
        ("99.99999999999999999%", "not below 100%"),
        ("50-60%", "a range"),
        ("99.99995%", "too close"),
        ("0.00005%", "too close"),
        ("3/1", "looks like odds"),
        ("1/0", "divides by 0"),
        ("-5%", "negative"),
        ("52,400", "could be 52400 or 52.400"),
        ("1 in 4", "could not be read"),
        ("", "missing"),
    ] {
        let error = try_bet(text, "2.5").unwrap_err();
        assert!(error.contains(message), "{text}: {error}");
    }
}

#[test]
fn ambiguous_gain_and_loss() {
    assert!(try_trade("60%", "0.2", "10").unwrap_err().contains("could be 20% or 0.2%"));
    assert!(try_trade("60%", "20", "0.07").unwrap_err().contains("could be 7% or 0.07%"));
    assert_eq!(trade("60%", "0.2%", "0.1%").gain_percent, 0.2);
    assert_eq!(trade("60%", "+20%", "-10%"), trade("60%", "20", "10"));
    // Half of the position lost and everything lost are not the same.
    close(trade("60%", "50%", "50%").stake_percent, 40.0);
    close(trade("60%", "50%", "100%").full_kelly_percent, -20.0);
    for (gain, loss, message) in [
        ("-20", "10", "wrong order or sign"),
        ("20", "101", "out of range"),
        ("20", "0", "out of range"),
        ("0.009%", "10", "out of range"),
        ("1000001", "10", "out of range"),
        ("20-30", "10", "a range"),
        ("20", "", "could not be read"),
        ("-10%", "+20%", "the gain comes first"),
    ] {
        let error = try_trade("60%", gain, loss).unwrap_err();
        assert!(error.contains(message), "{gain} {loss}: {error}");
    }
    // Two percentages are a trade, one is a price, none are fractional odds.
    for odds in ["20%/10%", "+20% / -10%", "20 %/10 %", "20%/\u{2212}10%"] {
        assert_eq!(bet("60%", odds), trade("60%", "20", "10"), "{odds}");
    }
    assert_eq!(bet("60%", "20%").decimal_odds, Some(5.0));
    assert_eq!(bet("60%", "20/10").decimal_odds, Some(3.0));
    assert!(try_bet("60%", "20%/10").unwrap_err().contains("one side only"));
    assert!(try_format("20%", "gain_loss").unwrap_err().contains("no gain and loss"));
    assert!(try_format("20%/10%", "fractional").unwrap_err().contains("odds_format to gain_loss"));
}

#[test]
fn half_cents_round_up() {
    let stake = |win_probability, odds, bankroll, kelly_fraction| {
        calculate(&Input { win_probability, odds, bankroll, kelly_fraction, ..Input::default() }).unwrap().stake_amount
    };
    // Exactly 96.875 and 510.985.
    assert_eq!(stake("19/20", "-1590", "€2500", "quarter"), Some(96.88));
    assert_eq!(stake("90.03%", "-698", "2500", "full"), Some(510.99));
}

#[test]
fn comma_in_an_unusual_place() {
    assert!(with_money("1,5000", "full").unwrap_err().contains("unusual place"));
}

#[test]
fn ambiguous_bankroll() {
    for (text, amount, unit) in [
        ("1000", 1000.0, None),
        ("$1,000", 1000.0, Some("$")),
        ("1.000,50 €", 1000.5, Some("€")),
        ("USD 5k", 5000.0, Some("USD")),
        ("5K", 5000.0, None),
        ("500 kr", 500.0, Some("kr")),
        ("0.5 BTC", 0.5, Some("BTC")),
        ("100 units", 100.0, Some("units")),
        ("1,234,567", 1234567.0, None),
        ("999,999,999,999", 999999999999.0, None),
    ] {
        let r = with_money(text, "").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((r.bankroll, r.currency.as_deref()), (Some(amount), unit), "{text}");
        assert!(r.notes.is_empty(), "{text}");
    }
    assert!(with_money("1,500", "").unwrap().notes[0].contains("read as 1500"));
    assert!(with_money("€1,500", "").unwrap().notes[0].contains("read as 1500"));
    for (text, message) in [
        ("1.500", "could be 1500 or 1.500"),
        ("1 500", "one number or several"),
        ("1,50,000", "unusual places"),
        ("5m", "in full"),
        ("10%", "percentage"),
        ("-100", "negative"),
        ("100-200", "a range"),
        ("0", "is 0"),
        ("1000000000000", "too large"),
        ("0.00009", "too small"),
        ("$", "not an amount"),
        ("$5 max", "does not know"),
        ("1e6", "one number or several"),
    ] {
        let error = with_money(text, "").unwrap_err();
        assert!(error.contains(message), "{text}: {error}");
    }
}

#[test]
fn ambiguous_kelly_fraction() {
    for (text, part) in [("", 1.0), ("1", 1.0), ("full", 1.0), ("Half Kelly", 0.5), ("half-kelly", 0.5), ("½", 0.5), ("1/4", 0.25), ("0.25", 0.25), ("25%", 0.25), ("1%", 0.01), ("100%", 1.0), ("0,3", 0.3)] {
        close(with_money("", text).unwrap().kelly_fraction, part);
    }
    for (text, message) in [("25", "could be 25% or 25 times"), ("2", "could be 2% or 2 times"), ("150%", "more than full"), ("101", "more than full"), ("3/2", "more than full"), ("0", "too small"), ("0.0009", "too small"), ("-1", "could not be read"), ("some", "could not be read")] {
        let error = with_money("", text).unwrap_err();
        assert!(error.contains(message), "{text}: {error}");
    }
}

#[test]
fn no_edge() {
    // Break-even exactly, with values that floating point cannot store.
    for (p, odds) in [("50%", "2.0"), ("1/3", "2/1"), ("40%", "2.5"), ("10%", "9/1"), ("70%", "70%"), ("11/21", "-110")] {
        let r = bet(p, odds);
        assert_eq!((r.stake_percent, r.full_kelly_percent, r.expected_profit_percent), (0.0, 0.0, 0.0), "{p} {odds}");
        assert!(r.report().contains("Expected result: breaks even"));
    }
    let r = with_money("$1,000", "").unwrap();
    assert_eq!(r.stake_amount, Some(55.0));
    let r = calculate(&Input { win_probability: "50%", odds: "-110", bankroll: "$1,000", ..Input::default() }).unwrap();
    assert_eq!((r.stake_percent, r.stake_amount, r.growth_per_bet_percent), (0.0, Some(0.0), 0.0));
    close(r.full_kelly_percent, -5.0);
    assert_eq!(r.summary, "No bet: with a 50% chance of winning, it loses 4.55% of the bet on average. The chance must be above 52.38%.");
    close(bet("0%", "3").full_kelly_percent, -50.0);
}

#[test]
fn reports() {
    assert_eq!(
        with_money("$1,000", "1/2").unwrap().report(),
        "Bet: 2.75% of your bankroll\nAmount: $27.50 of $1,000\n\n- Full Kelly: 5.50% ($55)\n- Half Kelly: 2.75% ($27.50), used here\n- Quarter Kelly: 1.38% ($13.75)\n- Chance of winning: 55%\n- Needed to break even: 52.38%\n- Odds: 1.9091 decimal, -110 American, 0.9091 to 1\n- Expected result: earns 5.00% of the bet on average\n- Expected growth: 0.10% of your bankroll per bet, compounded"
    );
    let r = calculate(&Input { win_probability: "60%", odds: "20%/20%", bankroll: "€10000", kelly_fraction: "0.3", ..Input::default() }).unwrap();
    assert!(r.report().starts_with("Position size: 30.00% of your capital\nAmount: €3,000 of €10,000\n"), "{}", r.report());
    assert!(r.report().contains("- Used here: 30% of full Kelly\n"));
    assert!(r.report().contains("- Result: +20% if it wins, -20% if it loses\n- At risk: 6.00% of your capital (€600)\n"));
}

#[test]
fn hostile_text() {
    let long = "9".repeat(100_000);
    let wide = "é".repeat(100);
    let digits = "9".repeat(100);
    let mixed = "1,".repeat(50);
    for text in [&long, &wide, &digits, &mixed, "é😀", "½", "，", "٥٥%", "%", "/", "-", "+", ".", ",", "$", "¢", "c", "to", " to ", "k", "€k", "½kelly", "1½", "NaN", "inf", "0x10", "\u{0}"] {
        for field in 0..6 {
            let mut values = ["55%", "2.5", "", "100", "", ""];
            values[field.min(4)] = text;
            let trade = format!("20%/{text}");
            if field == 5 {
                values = ["55%", &trade, "", "100", "", ""];
            }
            let [win_probability, odds, odds_format, bankroll, kelly_fraction, _] = values;
            let result = calculate(&Input { win_probability, odds, odds_format, bankroll, kelly_fraction });
            match result {
                Ok(_) => assert!(field == 4 && matches!(text, "½" | "½kelly"), "{field} {text}"),
                Err(e) => assert!(e.chars().count() < 450, "{e}"),
            }
        }
    }
    assert!(try_bet(&long, "2").unwrap_err().contains("At most 100 characters"));
}

/// The largest and smallest accepted values give finite numbers and short text.
#[test]
fn limits() {
    for p in ["0%", "0.0001%", "50%", "99.9999%", "0.000001", "0.999999"] {
        for odds in ["1.0001", "1000000", "999999/1", "-1000000", "0.0001%", "0.01%/0.01%", "1000000%/100%", "0.01%/100%", "1000000%/0.01%"] {
            for part in ["0.001", "1"] {
                for bankroll in ["0.0001", "999999999999"] {
                    let odds_format = if odds == "1000000" { "decimal" } else { "" };
                    let r = calculate(&Input { win_probability: p, odds, odds_format, bankroll, kelly_fraction: part }).unwrap_or_else(|e| panic!("{p} {odds}: {e}"));
                    for v in [r.stake_percent, r.full_kelly_percent, r.growth_per_bet_percent, r.stake_amount.unwrap(), r.risk_percent] {
                        assert!(v.is_finite(), "{p} {odds}");
                    }
                    assert!(r.risk_percent <= 100.0 && r.growth_per_bet_percent >= 0.0);
                    assert!(!r.summary.contains(" 100% chance") && !r.summary.contains("above 100%"), "{}", r.summary);
                    assert!(r.report().len() < 1500, "{}", r.report());
                }
            }
        }
    }
    for odds in ["1.00009", "1000001/1", "0.00009%", "-1000001"] {
        assert!(try_bet("50%", odds).unwrap_err().contains("out of range"), "{odds}");
    }
}
