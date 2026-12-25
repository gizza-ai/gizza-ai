use super::*;

fn run(holdings: &str, targets: &str, cash_flow: &str, method: &str, whole_shares: bool) -> Result<Rebalance, String> {
    calculate(&Input { holdings, targets, cash_flow, method, whole_shares })
}

fn both(holdings: &str, targets: &str) -> Rebalance {
    run(holdings, targets, "", "", false).unwrap_or_else(|e| panic!("{holdings} | {targets}: {e}"))
}

fn error(holdings: &str, targets: &str) -> String {
    match run(holdings, targets, "", "", false) {
        Ok(r) => panic!("{holdings} | {targets}: {}", r.report),
        Err(e) => e,
    }
}

/// Signed amounts.
fn amounts(r: &Rebalance) -> Vec<f64> {
    r.trades.iter().map(|t| if t.action == "sell" { -t.amount } else { t.amount }).collect()
}

fn shares(r: &Rebalance) -> Vec<Option<f64>> {
    r.trades.iter().map(|t| t.shares).collect()
}


// ---- Known answers from outside this code ----

/// calculator.academy, portfolio rebalancing calculator, introduction: a $100,000 portfolio.
/// calculate.co.nz publishes the same case: "move $10,000 from growth to income".
#[test]
fn published_two_assets() {
    let r = both("Stocks, $70,000\nBonds, $30,000", "Stocks 60%, Bonds 40%");
    assert_eq!(amounts(&r), [-10000.0, 10000.0]);
    assert_eq!((r.trades[0].current_percent, r.trades[0].new_percent), (Some(70.0), 60.0));
}

/// calculator.academy, example 1: weights 65% / 27.5% / 7.5%; sell $4,000, buy $2,000 twice.
#[test]
fn published_three_assets() {
    let r = both("Stocks, $52,000\nBonds, $22,000\nGold, $6,000", "Stocks 60%, Bonds 30%, Gold 10%");
    assert_eq!(amounts(&r), [-4000.0, 2000.0, 2000.0]);
    assert_eq!(r.trades.iter().map(|t| t.current_percent.unwrap()).collect::<Vec<_>>(), [65.0, 27.5, 7.5]);
    assert_eq!(r.trades.iter().map(|t| t.new_value).collect::<Vec<_>>(), [48000.0, 24000.0, 8000.0]);
}

/// calculator.academy, example 2: $4,000 of fresh cash without selling is $2,000 each to bonds and gold.
#[test]
fn published_new_money_only() {
    let r = run("Stocks, $52,000\nBonds, $22,000\nGold, $6,000", "60/30/10", "4000", "cash_flow_only", false).unwrap();
    assert_eq!(amounts(&r), [0.0, 2000.0, 2000.0]);
}

/// flaviocopes.com, "rebalance portfolio with new money without selling": $71,661.10 in six positions
/// and $2,000. In whole shares: 26 VXUS ($1,660.10), 1 VTI ($289.40), 1 BNDX ($49.20), $1.30 left.
#[test]
fn published_whole_shares() {
    let holdings = "VTI Brokerage, 85 @ $289.40\nVXUS, 210 @ $63.85\nQQQ, $6,147.60\nVTI Roth, 40 @ $289.40\nBND, $12,978.00\nBNDX, 60 @ $49.20";
    let r = run(holdings, "35/25/0/20/15/5", "2000", "cash_flow_only", true).unwrap();
    assert_eq!(r.current_total, 71661.10);
    assert_eq!(r.trades.iter().map(|t| t.current_value).collect::<Vec<_>>(), [24599.0, 13408.5, 6147.6, 11576.0, 12978.0, 2952.0]);
    assert_eq!(shares(&r), [Some(0.0), Some(26.0), None, Some(1.0), None, Some(1.0)]);
    assert_eq!(amounts(&r), [0.0, 1660.10, 0.0, 289.40, 0.0, 49.20]);
    assert_eq!(r.left_over, 1.30);
    // The same page: VXUS should be $18,415.28 (25% of $73,661.10), a gap of $5,006.78.
    let r = run(holdings, "35/25/0/20/15/5", "2000", "", false).unwrap();
    assert_eq!((r.trades[1].new_value, r.trades[1].amount), (18415.28, 5006.78));
}

/// lakshmi 3.2.0 (PyPI), tests/test_analyze.py, test_allocate_cash_rebalance_large_portfolio:
/// 90% equity (60% US, 40% international) and 10% bonds, with $10 million added.
#[test]
fn lakshmi_large_portfolio() {
    let r = run("Total US, 50000000\nTotal Intl, 40000000\nTotal Bond, 0", "Total US 54%, Total Intl 36%, Total Bond 10%", "10000000", "", false).unwrap();
    assert_eq!(amounts(&r), [4e6, -4e6, 10e6]);
}

/// lakshmi 3.2.0, test_allocate_zero_ratio_{rebalance,withdraw,withdraw_less,withdraw_more}.
#[test]
fn lakshmi_zero_target() {
    let (holdings, targets) = ("Market, 90\nBond, 10\nZero, 10", "Market 90%, Bond 10%, Zero 0%");
    assert_eq!(amounts(&both(holdings, targets)), [9.0, 1.0, -10.0]);
    for (flow, expected) in [("-10", [0.0, 0.0, -10.0]), ("-5", [0.0, 0.0, -5.0]), ("-20", [-9.0, -1.0, -10.0])] {
        assert_eq!(amounts(&run(holdings, targets, flow, "cash_flow_only", false).unwrap()), expected, "{flow}");
    }
}

/// The default portfolio of optimalrebalancing.info, whose published goal is to maximize the lowest
/// value/target when contributing and to minimize the highest one when withdrawing. Values from a
/// Python reference that finds this level by bisection on fractions, without sorting.
#[test]
fn reference_cash_flow_only() {
    let holdings = "Bond fund, 16500\nTIPS fund, 6500\nDomestic Stock ETF, 43500\nInternational Stock ETF, 33500";
    for (flow, expected) in [
        ("5000", [2166.67, 2833.33, 0.0, 0.0]),
        ("-5000", [0.0, 0.0, -2357.14, -2642.86]),
        ("1000", [0.0, 1000.0, 0.0, 0.0]),
        ("-1000", [0.0, 0.0, -71.43, -928.57]),
        ("20000", [7500.0, 5500.0, 4500.0, 2500.0]),
    ] {
        assert_eq!(amounts(&run(holdings, "20/10/40/30", flow, "cash_flow_only", false).unwrap()), expected, "{flow}");
    }
}

/// The same Python reference, with uneven numbers; its unrounded values are in the comments.
#[test]
fn reference_uneven_numbers() {
    let holdings = "A, 12345.67\nB, 8901.23\nC, 45678.90\nD, 234.56\nE, 7777.77";
    let targets = "A 22.5%, B 17.5%, C 35%, D 10%, E 15%";
    // 1201.327, 1635.323, 0, 5786.328, 1253.562
    let r = run(holdings, targets, "9876.54", "cash_flow_only", false).unwrap();
    assert_eq!(amounts(&r), [1201.33, 1635.32, 0.0, 5786.33, 1253.56]);
    // 6737.631, 5941.337, -15993.765, 8246.907, 4944.431: the last cent goes to the largest remainders.
    let r = run(holdings, targets, "9876.54", "", false).unwrap();
    assert_eq!(amounts(&r), [6737.63, 5941.34, -15993.77, 8246.91, 4944.43]);
}

/// Investormint's equation for bonds at $30,000 of $100,000 with a target of 40%:
/// 30,000 + x = 40% of (100,000 + x), so x = 16,666.67.
#[test]
fn amount_that_reaches_the_targets() {
    let r = run("Stocks, 70000\nBonds, 30000", "60/40", "5000", "cash_flow_only", false).unwrap();
    assert_eq!(r.cash_flow_to_reach_targets, Some(16666.67));
    let r = run("Stocks, 70000\nBonds, 30000", "60/40", "16666.67", "cash_flow_only", false).unwrap();
    assert_eq!((r.cash_flow_to_reach_targets, r.trades[1].new_percent), (None, 40.0));
}

// ---- Rules that must always hold ----

/// Trades add up to the money that comes in, nothing is oversold, and whole shares are whole.
#[test]
fn trades_add_up() {
    let mut seed = 7_u64;
    let mut random = |n: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) % n
    };
    for case in 0..400 {
        let n = 2 + random(7) as usize;
        let mut holdings = String::new();
        let mut targets = Vec::new();
        let mut left = 100;
        for i in 0..n {
            let price = 1 + random(90_000);
            holdings += &match random(3) {
                0 => format!("H{i}, {}.{:02}\n", random(100_000), random(100)),
                1 => format!("H{i}, {} @ {}.{:02}\n", random(500), price / 100, 1 + price % 99),
                _ => format!("H{i}, {}.{:03} @ {}.{:02}\n", random(500), random(1000), price / 100, 1 + price % 99),
            };
            let part = if i + 1 == n { left } else { random(left + 1) };
            left -= part;
            targets.push(format!("H{i}: {part}%"));
        }
        holdings += "Base, 100\n";
        targets.push("Base: 0%".into());
        let targets = targets.join("\n");
        for flow in ["", "2500.55", "-99.99"] {
            for method in ["", "cash_flow_only"] {
                if flow.is_empty() && !method.is_empty() {
                    continue;
                }
                for whole in [false, true] {
                    let label = format!("{case} {flow} {method} {whole}\n{holdings}{targets}");
                    let r = run(&holdings, &targets, flow, method, whole).unwrap_or_else(|e| panic!("{label}: {e}"));
                    let cents = |v: f64| (v * 100.0).round() as i64;
                    let sum: i64 = amounts(&r).iter().map(|a| cents(*a)).sum();
                    assert_eq!(sum + cents(r.left_over), cents(r.cash_flow), "{label}");
                    assert!(r.left_over >= 0.0 && (whole || r.left_over == 0.0), "{label}");
                    for t in &r.trades {
                        assert!(t.new_value >= 0.0, "{label}");
                        if method == "cash_flow_only" {
                            assert!(t.action != if flow.starts_with('-') { "buy" } else { "sell" }, "{label}");
                        }
                        if let (true, Some(s), Some(p)) = (whole, t.shares, t.price) {
                            assert!(s.fract() == 0.0 || t.new_value == 0.0, "{label}: {t:?}");
                            let slack = 0.02 + r.new_total * 1e-6;
                            let goal = r.new_total * t.target_percent / 100.0;
                            let (old, new) = ((t.current_value - goal).abs(), (t.new_value - goal).abs());
                            // Only a withdrawal can move a holding away from its target, and there is a note then.
                            assert!(new <= old + slack || flow.starts_with('-') && r.notes.iter().any(|n| n.contains("Further from the target than before")), "{label}: {t:?}");
                            if !flow.starts_with('-') && t.action == "sell" && t.new_value > 0.0 {
                                assert!(new <= p / 2.0 + slack, "{label}: {t:?}");
                            }
                            // Money that is left cannot buy a share that brings the holding closer.
                            if method.is_empty() || !flow.starts_with('-') {
                                assert!(p > r.left_over || (t.new_value + p - goal).abs() >= new - slack, "{label}: {t:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn whole_shares() {
    // 1/3 of $1,000 at $100 a share is 3.33 shares; a fourth share would be further from the target.
    let r = run("A, 10 @ 100\nB, 0 @ 100\nC, 0 @ 100", "33.33/33.33/33.33", "", "", true).unwrap();
    assert_eq!((amounts(&r), r.left_over), (vec![-700.0, 300.0, 300.0], 100.0));
    // Selling out sells the part of a share too.
    let r = run("A, 10.5 @ 100\nB, 500", "A 0%, B 100%", "", "", true).unwrap();
    assert_eq!((shares(&r)[0], r.left_over), (Some(10.5), 0.0));
    // A withdrawal sells enough.
    let r = run("A, 10 @ 100\nB, 10 @ 30", "A 77%, B 23%", "-101", "cash_flow_only", true).unwrap();
    assert!(r.total_sells >= 101.0 && r.total_sells < 201.0, "{}", r.report);
    // No price: no effect, and a note.
    assert!(run("A, 10\nB, 20", "50/50", "", "", true).unwrap().notes.iter().any(|n| n.contains("no holding has a price")));
}

/// By hand: total 2,800, goals 1,680 and 1,120. A is 120 above its goal; one share less is 480 below.
/// And total 1,600, goals 480 and 1,120: A is 120 above, sold out it is 480 below.
#[test]
fn whole_shares_sell_to_the_nearest() {
    for (holdings, targets) in [("A, 3 @ 600\nB, 100 @ 10", "A 60%, B 40%"), ("A, 1 @ 600\nB, 100 @ 10", "A 30%, B 70%")] {
        let r = run(holdings, targets, "", "", true).unwrap();
        assert_eq!((amounts(&r), r.left_over), (vec![0.0, 0.0], 0.0), "{}", r.report);
        assert!(r.summary.starts_with("No trades: a trade in whole shares would bring no holding closer"), "{}", r.summary);
        assert!(r.notes.iter().any(|n| n.ends_with("more than 1 percentage point from their target: \"A\", \"B\".")), "{:?}", r.notes);
    }
    // Exactly between two counts nothing is sold: 300 above, or 300 below.
    assert_eq!(amounts(&run("A, 1 @ 600\nB, 0 @ 10", "50/50", "", "", true).unwrap()), [0.0, 0.0]);
    // 1,000 above at 600 a share: 2 shares end 200 below, 1 share 400 above. B needs 100 shares.
    let r = run("A, 5 @ 600\nB, 100 @ 10", "A 50%, B 50%", "", "", true).unwrap();
    assert_eq!((amounts(&r), r.left_over), (vec![-1200.0, 1000.0], 200.0));
}

/// The least money below the targets, without moving a holding away from its target if that is possible. Values
/// from a Python brute force over all numbers of shares, in exact decimals.
#[test]
fn whole_shares_withdrawal() {
    let r = run("H0, 79 @ 769.14\nH1, 1 @ 578.23\nH2, 219.6 @ 36.72", "H0 23%, H1 1%, H2 76%", "-24671.88", "", true).unwrap();
    assert_eq!((shares(&r), r.left_over), (vec![Some(66.0), Some(0.0), Some(706.0)], 167.04));
    let r = run("A, 10 @ 70\nB, 10 @ 50\nC, 10 @ 30", "45/35/20", "-200", "", true).unwrap();
    assert_eq!((shares(&r), r.left_over), (vec![Some(2.0), Some(1.0), Some(1.0)], 20.0));
    // By hand: goals 1,000 and 500. A is nearest with 2 shares, so all of it comes from the cash.
    let r = run("A, 2 @ 600\nCash, 800", "A 66.6666%, Cash 33.3334%", "-500", "", true).unwrap();
    assert_eq!((amounts(&r), r.left_over), (vec![0.0, -500.0], 0.0));
    // Only one share can pay it. Then the result says so.
    let r = run("A, 1 @ 600", "100%", "-100", "", true).unwrap();
    assert_eq!((amounts(&r), r.left_over), (vec![-600.0], 500.0));
    assert!(r.notes[0].contains("Further from the target than before: \"A\""), "{:?}", r.notes);
}

/// Yen, won and dong have no smaller unit in use (ISO 4217 lists 0 decimals for JPY, KRW and VND).
#[test]
fn currencies_without_decimals() {
    // 100 + 102 = 202, so 101 each.
    let r = both("A, 100 JPY\nB, 101.5 JPY", "A 50%, B 50%");
    assert_eq!((r.summary.as_str(), r.current_total), ("Sell ¥1 of B. Buy ¥1 of A.", 202.0));
    assert_eq!(r.notes, ["Amounts in yen have no decimals, so \"101.5\" was rounded to 102."]);
    // The sign is also used for yuan, which have decimals.
    assert!(both("A, ¥100\nB, ¥101.5", "A 50%, B 50%").notes[0].ends_with("For yuan write CNY instead of ¥."));
    assert_eq!(both("A, 100 CNY\nB, 101.5 CNY", "A 50%, B 50%").summary, "Sell CNY 0.75 of B. Buy CNY 0.75 of A.");
    for flow in ["0.5", "-0.5"] {
        let e = run("A, ₩1000\nB, ₩1001", "50/50", flow, "", false).unwrap_err();
        assert!(e.contains("has decimals, but amounts in won have none"), "{e}");
    }
    // A price can have decimals; the amounts are whole. A total may differ by the rounding.
    assert_eq!(both("A, 10 @ ¥100.25\nB, ¥0", "50/50").trades[0].amount, 501.0);
    assert_eq!(both("A, ₫100.5\nB, ₫100.5\nTotal, ₫201", "A 50%, B 50%").current_total, 202.0);
    assert!(error("A, ₫100\nB, ₫100\nTotal, ₫201", "50/50").contains("not the sum"));
}

/// The page promises these forms, and says where they do not work.
#[test]
fn page_is_true_about_decimal_commas() {
    let row = include_str!("../../page/content.md").lines().find(|l| l.starts_with("| Decimal comma")).unwrap();
    assert!(row.contains("`Stocks; 70.000,00`") && row.contains("semicolon or a tab"), "{row}");
    for text in ["Stocks; 70.000,00\nBonds; 30.000,00", "Stocks\t70.000,00\nBonds\t30.000,00"] {
        assert_eq!(amounts(&both(text, "50/50")), [-20000.0, 20000.0], "{text}");
    }
    for text in ["Stocks, 70.000,00\nBonds, 30.000,00", "A, 1,50\nB, 2"] {
        assert!(error(text, "50/50").contains("for a decimal comma put a semicolon after the name"), "{text}");
    }
}

// ---- Input that a person could mean in two ways: refused, or read and named ----

#[test]
fn ambiguous_thousands_comma() {
    // 1,500 is 1500, not the numbers 1 and 500 and not 1.5.
    let r = both("Stocks, 1,500\nBonds,2,500", "50/50");
    assert_eq!(amounts(&r), [500.0, -500.0]);
    assert!(r.notes.contains(&"\"1,500\" was read as 1500.".into()), "{:?}", r.notes);
    // With a dollar sign it is clear.
    assert_eq!(both("Stocks, $1,500\nBonds, $2,500", "Stocks 50%, Bonds 50%").notes, Vec::<String>::new());
    // Next to decimal commas it could be 1.5.
    assert!(error("Stocks; 1,500\nBonds; 12,50", "Stocks 50%; Bonds 50%").contains("could be 1500 or 1.500"));
}

#[test]
fn ambiguous_thousands_point() {
    assert!(error("Stocks, 1.500\nBonds, 2000", "50/50").contains("could be 1500 or 1.500"));
    // Another number settles it.
    let r = both("Stocks; 1.500\nBonds; 2.000,50", "50/50");
    assert_eq!((r.trades[0].current_value, r.trades[1].current_value), (1500.0, 2000.5));
    assert!(r.notes[0].contains("\"1.500\" was read as 1500"), "{:?}", r.notes);
    // Shares often have three decimals.
    let r = both("Fund, 1.500 @ 200\nBonds, 300", "50/50");
    assert_eq!(r.trades[0].current_value, 300.0);
    assert!(r.notes[0].contains("\"1.500\" was read as 1.5."), "{:?}", r.notes);
}

#[test]
fn rounding_to_cents_is_in_the_notes() {
    let r = both("Stocks, 70000.555\nBonds, 30000", "60/40");
    assert_eq!(r.trades[0].current_value, 70000.56);
    assert!(r.notes[0].contains("\"70000.555\" was rounded to 70000.56."), "{:?}", r.notes);
    let r = both("Stocks, 0.004\nBonds, 30000.1234", "50/50");
    assert!(r.notes[0].contains("\"0.004\" was rounded to 0.00, and others too."), "{:?}", r.notes);
    // Two decimals, and shares at a price with more of them, need no note.
    assert!(!both("Stocks, 70000.55\nFund, 3 @ 10.1234", "50/50").notes.iter().any(|n| n.contains("rounded")));
}

/// The reading of a decimal comma is in the notes, and so is a line that is left out.
#[test]
fn notes_name_every_reading() {
    for (flow, value, note) in [("1,5", 1.5, "\"1,5\" was read as 1.5, with a decimal comma."), ("5,00", 5.0, "\"5,00\" was read as 5.00, with a decimal comma."), ("-1,5k", -1500.0, "\"1,5k\" was read as 1.5k, with a decimal comma."), ("1,500", 1500.0, "\"1,500\" was read as 1500.")] {
        let r = run("A, 5000\nB, 5000", "A 50%, B 50%", flow, "", false).unwrap();
        assert_eq!((r.cash_flow, r.notes), (value, vec![note.to_string()]), "{flow}");
    }
    assert_eq!(both("A; 12,5\nB; 7,5", "A 50%, B 50%").notes, ["\"12,5\" was read as 12.5, with a decimal comma."]);
    let r = both("Name, Value\nA, 5\nB, 5", "Name, Target\nA, 50%\nB, 50%\nTotal, 100%");
    assert_eq!(r.notes, ["The first line of the holdings, \"Name, Value\", was read as column names.", "The first line of the targets, \"Name, Target\", was read as column names.", "The total in the targets (100%) was left out."]);
}

/// What the error proposes must work, and mean the same.
#[test]
fn unclear_numbers_get_useful_advice() {
    for (value, advice, read) in [("1.500", "Write 1500 or 1.5.", 1.5), ("1.250", "Write 1250 or 1.25.", 1.25), ("1.000", "Write 1000 or 1.", 1.0), ("1.234", "Write 1234 or 1.23.", 1.23), ("1.500k", "Write 1500k or 1.5k.", 1500.0), ("1.234k", "Write 1234k or 1.2340k.", 1234.0)] {
        let e = error(&format!("A, {value}\nB, 1000"), "50/50");
        assert!(e.ends_with(advice), "{value}: {e}");
        let new = advice.trim_end_matches('.').rsplit(' ').next().unwrap();
        assert_eq!(both(&format!("A, {new}\nB, 1000"), "50/50").trades[0].current_value, read, "{new}");
    }
}

#[test]
fn ambiguous_second_number() {
    // Value and target, shares and price, or 70000.60?
    for text in ["Stocks, 70000, 60\nBonds, 30000, 40", "Stocks 70000 60\nBonds 30000 40", "Stocks\t70000\t60\nBonds\t30000\t40", "Stocks,70000,60\nBonds,30000,40"] {
        let e = error(text, "Stocks 60%, Bonds 40%");
        assert!(e.contains("60%"), "{text}: {e}");
    }
    // 1500.50, or 1500 and 50?
    assert!(error("Stocks, 1500,50\nBonds, 200", "50/50").contains("more than one number"));
    assert_eq!(both("Stocks; 1500,50\nBonds; 200", "50/50").trades[0].current_value, 1500.5);
}

#[test]
fn ambiguous_number_in_name() {
    // "S&P 500" with 100, or "S&P" with 500,100?
    assert!(error("S&P 500,100\nBonds,200", "50/50").contains("can be read in two ways"));
    let r = both("S&P 500,100", "100%");
    assert!(r.notes[0].contains("If the name is \"S&P 500\", put a space after the comma"), "{:?}", r.notes);
    for text in ["S&P 500, 70000\nBonds, 70000", "S&P 500,70000\nBonds,70000", "\"S&P 500\",\"70,000\"\nBonds,\"70,000\"", "S&P 500: 70000\nBonds: 70000"] {
        let r = both(text, "S&P 500 60%, Bonds 40%");
        assert_eq!((r.trades[0].name.as_str(), r.trades[0].current_value, amounts(&r)[0]), ("S&P 500", 70000.0, 14000.0), "{text}");
    }
    assert!(error("S&P 500 70000\nBonds 30000", "60/40").contains("more than one number"));
    // In the targets: the 500 is not a percentage.
    for text in ["S&P 500, 60, Bonds, 40", "S&P 500,60\nBonds,40", "60% S&P 500, 40% Bonds", "S&P 500: 60\nBonds: 40"] {
        assert_eq!(both("S&P 500, 70\nBonds, 30", text).trades[0].target_percent, 60.0, "{text}");
    }
}

#[test]
fn ambiguous_targets() {
    let holdings = "Stocks, 700\nBonds, 300";
    // 0.6 is 60%, or 0.6%?
    let r = both(holdings, "Stocks 0.6, Bonds 0.4");
    assert_eq!(r.trades[0].target_percent, 60.0);
    assert!(r.notes[0].ends_with("read as fractions: 0.6 is 60%."));
    // With a number from the input.
    for (targets, note) in [("Stocks 1, Bonds 0", "add up to 1, so they were read as fractions: 1 is 100%."), ("Stocks 0, Bonds 1", ": 1 is 100%."), ("0.125/0.875", ": 0.125 is 12.5%."), ("Stocks 0.333, Bonds 0.666", "add up to 0.999, so they were read as fractions: 0.333 is 33.3%.")] {
        let notes = both(holdings, targets).notes;
        assert!(notes.iter().any(|n| n.ends_with(note)), "{targets}: {notes:?}");
    }
    assert!(error(holdings, "Stocks 0.6%, Bonds 0.4%").contains("add up to 1%"));
    // Without names: the order of the holdings.
    assert!(both(holdings, "60/40").notes[0].contains("in the order of the holdings"));
    assert!(error(holdings, "60/30/10").contains("3 numbers without names"));
    // 33,3 is one number, or the end of one entry and the start of the next?
    assert!(error(holdings, "Stocks 33,3%, Bonds 66,7%").contains("Use a point for decimals"));
    assert_eq!(both(holdings, "Stocks; 33,3%\nBonds; 66,7%").trades[0].target_percent, 33.3);
    // Not 100%: scaled only if it is rounding.
    assert!(both(holdings, "Stocks 66.6%, Bonds 33.3%").notes[0].contains("add up to 99.9%"));
    assert!(error(holdings, "Stocks 60%, Bonds 30%").contains("90%, not 100% (10 points missing)"));
    assert!(error(holdings, "Stocks 60%, Bonds 50%").contains("10 points too many"));
}

#[test]
fn ambiguous_missing_name() {
    // Forgotten, misspelled, or meant to be sold?
    let e = error("Stocks, 700\nBonds, 300", "Stock 60%, Bonds 40%");
    assert!(e.contains("no target for \"Stocks\"") && e.contains("match no holding: \"Stock\""), "{e}");
    let r = both("Stocks, 700\nBonds, 300", "Stocks 60%, Bonds 30%, Gold 10%");
    assert_eq!(amounts(&r), [-100.0, 0.0, 100.0]);
    assert!(r.notes[0].contains("counted as 0 now: \"Gold\""));
    assert_eq!(amounts(&both("Stocks, 700\nBonds, 300", "Stocks 0%, Bonds 100%")), [-700.0, 700.0]);
}

#[test]
fn ambiguous_rows() {
    // Two lines with one name: added up. A total line: left out if it is the sum.
    let r = both("Stocks, 300\nstocks, 400\nBonds, 300\nTotal, 1000", "Stocks 60%, Bonds 40%");
    assert_eq!(amounts(&r), [-100.0, 100.0]);
    assert!(r.notes[0].contains("total was left out") && r.notes[1].contains("added up: Stocks"), "{:?}", r.notes);
    assert!(error("Stocks, 300\nBonds, 300\nTotal, 1000", "50/50").contains("not the sum"));
    // Shares or money first?
    assert!(error("VTI, $250 @ 10", "100%").contains("Write the number of shares first"));
    assert!(error("VTI, 10 x 250", "100%").contains("120 @ 250.50"));
    // Millions or thousandths?
    assert!(error("VTI, 5m", "100%").contains("Write all digits"));
    // Two currencies cannot be added.
    assert!(error("A, $500\nB, €500", "50/50").contains("more than one currency ($ and €)"));
    assert!(error("A, 500 CAD\nB, $500", "50/50").contains("more than one currency"));
    assert!(error("A, 10 @ $5\nA, 10 @ $6", "100%").contains("different prices"));
}

// ---- Formats, limits and odd input ----

#[test]
fn holdings_formats() {
    for text in [
        "Stocks, 70000\nBonds, 30000", "Stocks,70000\r\nBonds,30000\r\n", "Stocks: $70,000\nBonds: $30,000", "Stocks 70000\nBonds 30000",
        "Stocks $70,000\nBonds $30,000", "- Stocks: 70k\n- Bonds: 30k", "Stocks\t$70,000.00\nBonds\t$30,000.00", "Name,Value\nStocks,70000\nBonds,30000",
        "| Name | Value |\n|---|---|\n| Stocks | 70,000 |\n| Bonds | 30,000 |", "Stocks = 70 000 €\nBonds = 30 000 €", "Stocks, 70'000 CHF\nBonds, CHF 30'000",
        "Stocks 70,000 USD\nBonds US$ 30,000", "\u{feff}Stocks,\u{a0}70\u{202f}000\nBonds, 30\u{a0}000", "Stocks, 700 shares @ $100\nBonds, 300@100", "Stocks 700 @ 100\nBonds 300 shares @ 100",
        "Stocks; 70.000,00\nBonds; 30.000,00", "\"Stocks\",\"$70,000.00\"\n\"Bonds\",\"$30,000.00\"",
    ] {
        let r = both(text, "Stocks 60%, Bonds 40%");
        assert_eq!(amounts(&r), [-10000.0, 10000.0], "{text}");
    }
    for text in ["Stocks, 70000, 60%\nBonds, 30000, 40%", "Stocks 70,000 60%\nBonds 30,000 40%", "Stocks,70,000,60%\nBonds,30,000,40%", "Stocks\t70000\t60 %\nBonds\t30000\t40 %", "Name, Value, Target\nStocks, 700 @ 100, 60.0%\nBonds, 30000, 40.0%", "Stocks; 70000; 60,0%\nBonds; 30000; 40,0%"] {
        assert_eq!(amounts(&both(text, "")), [-10000.0, 10000.0], "{text}");
    }
}

#[test]
fn target_formats() {
    for text in [
        "Stocks 60%, Bonds 30%, Cash 10%", "60% stocks 30% bonds 10% cash", "60% stocks, 30% bonds and 10% cash", "60% in stocks, 30% in bonds, and 10% in cash.", "Stocks 60% Bonds 30% Cash 10%",
        "Stocks: 60\nBonds: 30\nCash: 10", "Stocks,60\nBonds,30\nCash,10", "Name,Target\nStocks,60%\nBonds,30%\nCash,10%", "Stocks\t60%\nBonds\t30%\nCash\t10%", "Stocks=60;Bonds=30;Cash=10",
        "| Stocks | 60% |\n| Bonds | 30% |\n| Cash | 10% |", "60/30/10", "60, 30, 10", "60 30 10", "60,30,10", "60%/30%/10%", "60:30:10", "Stocks (60%), Bonds (30%), Cash (10%)", "Stocks - 60%\nBonds - 30%\nCash - 10%",
        "Stocks 60 percent, Bonds 30 percent, Cash 10 percent", "- Cash 10%\n- Bonds 30%\n- STOCKS 60%", "Stocks 60%, Bonds 30%, Cash 10%, Total 100%",
    ] {
        let r = both("Stocks, 70000\nBonds, 20000\nCash, 10000", text);
        assert_eq!(amounts(&r), [-10000.0, 10000.0, 0.0], "{text}");
    }
}

#[test]
fn bad_input() {
    let long = format!("{}, 5", "x".repeat(101));
    for (holdings, targets, message) in [
        ("", "50/50", "holdings is missing"),
        ("Stocks", "100%", "has no amount"),
        ("Stocks, none", "100%", "has no amount"),
        ("Stocks, 60%", "100%", "has no amount"),
        ("Stocks\t60%", "100%", "is a percentage"),
        ("70000", "100%", "has no name"),
        ("VTI, Vanguard, 7000", "100%", "more than one text column"),
        ("Stocks, -500", "100%", "is negative"),
        ("Stocks, (500)", "100%", "is negative"),
        ("Stocks, $-500", "100%", "is negative"),
        ("Stocks, 1e5", "100%", "could not be read"),
        ("Stocks, 10 @ 0", "100%", "price of 0"),
        ("Stocks, 0", "100%", "total value is 0"),
        ("Stocks, 1000000000000", "100%", "must be below"),
        ("Stocks, 999999999999 @ 999999999999", "100%", "worth too much"),
        ("Stocks, 12,34,567", "100%", "more than one number"),
        (long.as_str(), "100%", "more than 100 characters"),
        ("A, 5\nB, 5", "A 50%, A 50%", "listed twice"),
        ("A, 5\nB, 5", "A 150%, B -50%", "more than 100%"),
        ("A, 5\nB, 5", "A 50%, B -50%", "negative"),
        ("A, 5\nB, 5", "A 50% B 50", "on one of its numbers only"),
        ("A, 5\nB, 5", "A 50 B 50", "They were read as: A 50 B 50%"),
        ("A, 5\nB, 5", "A, B", "has no percentage"),
        ("A, 5, 50%\nB, 5, 50%", "50/50", "in one place"),
        ("A, 5, 50%\nB, 5", "", "\"B\" has no target"),
    ] {
        let e = error(holdings, targets);
        assert!(e.contains(message), "{holdings} | {targets}: {e}");
    }
    for (flow, message) in [("-1000", "cannot withdraw"), ("5 to 10", "could not be read"), ("1.500", "could be 1500 or 1.500"), ("0.001", "more than 2 decimals"), ("€5", "more than one currency"), ("abc", "could not be read"), ("--5", "could not be read")] {
        let e = run("A, $500\nB, $500", "50/50", flow, "", false).unwrap_err();
        assert!(e.contains(message), "{flow}: {e}");
    }
}

#[test]
fn cash_flow_formats() {
    for (text, value) in [("1000", 1000.0), ("+$1,000", 1000.0), ("-$250.50", -250.5), ("$-250.50", -250.5), ("\u{2212}250.5", -250.5), ("1k", 1000.0), ("", 0.0), ("0", 0.0)] {
        assert_eq!(run("A, $500\nB, $500", "50/50", text, "", false).unwrap().cash_flow, value, "{text}");
    }
}

#[test]
fn display() {
    let r = run("Stocks, $70,000\nCash, $30,000", "60/40", "", "", false).unwrap();
    assert_eq!(r.report, "Sell $10,000.00 of Stocks\nAdd $10,000.00 to Cash\n\nTotal: $100,000.00\n\nHolding        Now   Now %  Target %       Trade      After  After %\nStocks   70,000.00  70.00%    60.00%  -10,000.00  60,000.00   60.00%\nCash     30,000.00  30.00%    40.00%  +10,000.00  40,000.00   40.00%\n\nNotes:\n- The targets have no names, so they were used in the order of the holdings.");
    // Yen have no decimals.
    assert_eq!(both("株式, ¥1000\n債券, ¥2001", "50/50").summary, "Sell ¥501 of 債券. Buy ¥501 of 株式.");
    assert_eq!(both("A, 50\nB, 50", "50/50").summary, "No trades: the portfolio is at its targets.");
    // Enough decimals for an expensive share.
    let r = both("BTC, 0.5 @ $60,000\nCash, $10,000", "50/50");
    assert_eq!((r.trades[0].amount, r.trades[0].shares), (10000.0, Some(0.1666667)));
    // Nothing held yet.
    let r = run("A, 0\nB, 0", "60/40", "1000", "", false).unwrap();
    assert_eq!((amounts(&r), r.trades[0].current_percent), (vec![600.0, 400.0], None));
}

#[test]
fn limits_and_odd_text() {
    let many = |n: usize| (0..n).map(|i| format!("H{i}, 5")).collect::<Vec<_>>().join("\n");
    let targets = |n: usize| (0..n).map(|i| format!("H{i}: {}%", if i == 0 { 100 } else { 0 })).collect::<Vec<_>>().join("\n");
    assert_eq!(both(&many(200), &targets(200)).trades.len(), 200);
    // The number of lines comes first, also if the targets do not add up.
    assert!(error(&many(201), &targets(201)).contains("holdings has too many lines"));
    assert!(error(&many(201), "H0 5%").contains("holdings has too many lines"));
    assert!(error("H0, 5", &targets(202)).contains("At most 200"));
    assert!(error(&"x".repeat(20_001), "100%").contains("too long"));
    // No panics on any mix of these, whatever the answer is.
    let parts = ["é", "😀", "%", ",", "1,500", "1.5", "60%", " ", "\n", "\t", ";", "|", "@", "$", "kr", "zł", "k", ":", "=", "-", "(", ")", "\"", "S&P 500", "0", "/", "x", "\u{0}", "İ", "and "];
    let mut seed = 3_usize;
    for _ in 0..60_000 {
        let mut text = [String::new(), String::new(), String::new()];
        for t in &mut text {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let mut s = seed >> 20;
            for _ in 0..(s % 9) {
                s /= 7;
                *t += parts[s % parts.len()];
            }
        }
        let _ = run(&text[0], &text[1], &text[2], "", true);
        let _ = run(&format!("A, 5\nB, {}", text[0]), &format!("A 50%, B {}", text[1]), "5", "cash_flow_only", true);
    }
}
