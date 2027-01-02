use super::*;

fn odds(main: &str, bonus: &str, extra: &str, paying: &str) -> Odds {
    calculate(main, bonus, extra, paying).unwrap_or_else(|e| panic!("{main}, {bonus}, {extra}, {paying}: {e:?}"))
}

fn fail(main: &str, bonus: &str, extra: &str, paying: &str) -> String {
    match calculate(main, bonus, extra, paying) {
        Err(Problem::Invalid(m)) => m,
        other => panic!("{main}, {bonus}, {extra}, {paying}: {other:?}"),
    }
}

/// N of "1 in N" for main + bonus.
fn n(o: &Odds, main: u32, bonus: u32) -> String {
    let t = o.tiers.iter().find(|t| (t.main, t.bonus) == (main, bonus)).unwrap();
    one_in(t.ways, o.total)
}

/// N for a main number count, with or without the bonus.
fn main_n(o: &Odds, main: u32) -> String {
    one_in(o.main_only.iter().find(|(m, _)| *m == main).unwrap().1, o.total)
}

fn any(o: &Odds) -> String {
    one_in(o.any_prize.unwrap(), o.total)
}

/// Published tables often have no decimals.
fn rounded(text: &str) -> f64 {
    text.parse::<f64>().unwrap().round()
}

/// powerball.com/powerball-prize-chart, read on 2027-01-02.
#[test]
fn powerball() {
    let o = odds("5 of 69", "second_pool", "1 of 26", "5+1, 5, 4+1, 4, 3+1, 3, 2+1, 1+1, 0+1");
    for (main, bonus, expected) in [
        (5, 1, "292201338"), (5, 0, "11688053.52"), (4, 1, "913129.18"), (4, 0, "36525.17"), (3, 1, "14494.11"),
        (3, 0, "579.76"), (2, 1, "701.33"), (1, 1, "91.98"), (0, 1, "38.32"),
    ] {
        assert_eq!(n(&o, main, bonus), expected, "{main}+{bonus}");
    }
    assert_eq!(any(&o), "24.87");
    assert_eq!(o.tiers.iter().filter(|t| t.pays).count(), 9);
    assert!(o.notes.is_empty(), "{:?}", o.notes);
}

/// lottery.co.uk/euromillions/odds, read on 2027-01-02: 13 tiers, whole numbers.
#[test]
fn euromillions() {
    let o = odds("5/50", "second_pool", "2/12", "5+2,5+1,5+0,4+2,4+1,3+2,4+0,2+2,3+1,3+0,1+2,2+1,2+0");
    for (main, bonus, expected) in [
        (5, 2, 139838160.0), (5, 1, 6991908.0), (5, 0, 3107515.0), (4, 2, 621503.0), (4, 1, 31075.0), (3, 2, 14125.0), (4, 0, 13811.0),
        (2, 2, 985.0), (3, 1, 706.0), (3, 0, 314.0), (1, 2, 188.0), (2, 1, 49.0), (2, 0, 22.0),
    ] {
        assert_eq!(rounded(&n(&o, main, bonus)), expected, "{main}+{bonus}");
    }
    assert_eq!(rounded(&any(&o)), 13.0);
}

/// lottery.sd.gov/mega-millions-update (South Dakota Lottery), read on 2027-01-02.
#[test]
fn mega_millions() {
    let o = odds("5 of 70", "second_pool", "1 of 24", "5+1, 5, 4+1, 4, 3+1, 3, 2+1, 1+1, 0+1");
    for (main, bonus, expected) in [
        (5, 1, 290472336.0), (5, 0, 12629232.0), (4, 1, 893761.0), (4, 0, 38859.0), (3, 1, 13965.0), (3, 0, 607.0), (2, 1, 665.0),
        (1, 1, 86.0), (0, 1, 35.0),
    ] {
        assert_eq!(rounded(&n(&o, main, bonus)), expected, "{main}+{bonus}");
    }
    assert_eq!(any(&o), "23.07");
}

/// The task, for 6 of 49: 13,983,816; 2,330,636; 55,491.33; exactly three 56.66.
#[test]
fn six_of_49() {
    let o = odds("6/49", "same_pool", "1", "");
    assert_eq!((n(&o, 6, 0), n(&o, 5, 1), n(&o, 5, 0)), ("13983816".into(), "2330636".into(), "55491.33".into()));
    assert_eq!(main_n(&o, 3), "56.66");
    let plain = odds("6/49", "none", "", "");
    assert_eq!((n(&plain, 6, 0), n(&plain, 3, 0)), ("13983816".into(), "56.66".into()));
    assert!(plain.main_only.is_empty() && plain.any_prize.is_none());
}

/// lottery.co.uk/lotto/odds, read on 2027-01-02: jackpot 45,057,474 in one draw. The table is
/// for a win in at least one of two draws.
#[test]
fn six_of_59() {
    let o = odds("6 of 59", "same_pool", "1", "");
    assert_eq!(n(&o, 6, 0), "45057474");
    for (found, two_draws) in [(n(&o, 5, 1), 3754790.0), (n(&o, 5, 0), 72208.0), (main_n(&o, 4), 1091.0)] {
        let miss = 1.0 - 1.0 / found.parse::<f64>().unwrap();
        let either = 1.0 / (1.0 - miss * miss);
        assert!((either - two_draws).abs() < 1.0, "{either} {two_draws}");
    }
}

/// state/scratch/lotto_cases.py: 120 small formats by listing every ticket with itertools, and
/// 46 large ones with math.comb and fractions. Ways, 1 in N and probability of every tier.
#[test]
fn python_cases() {
    let mut count = 0;
    for line in include_str!("python_cases.txt").lines() {
        let parts: Vec<&str> = line.split('|').collect();
        let o = odds(parts[0], parts[1], parts[2].trim_matches('-'), "");
        assert_eq!(o.total.to_string(), parts[3], "{line}");
        let tiers: Vec<String> = o.tiers.iter().map(|t| format!("{}+{}:{}:{}", t.main, t.bonus, t.ways, one_in(t.ways, o.total))).collect();
        let expected: Vec<(&str, &str)> = parts[4].split(' ').map(|t| t.rsplit_once(':').unwrap()).collect();
        assert_eq!(tiers, expected.iter().map(|e| e.0).collect::<Vec<_>>(), "{line}");
        for (t, (_, p)) in o.tiers.iter().zip(&expected) {
            let (shown, p) = (percent(t.ways, o.total), p.parse::<f64>().unwrap() * 100.0);
            let value: f64 = shown.trim_end_matches('%').parse().unwrap();
            assert!((value / p - 1.0).abs() < 2e-3, "{shown} {p}");
        }
        assert_eq!(o.tiers.iter().map(|t| t.ways).sum::<u128>(), o.total);
        assert_eq!(o.main_only.iter().map(|m| m.1).sum::<u128>(), if o.bonus == Bonus::None { 0 } else { o.total });
        count += 1;
    }
    assert!(count > 150, "{count}");
}

/// Expected values from Python's decimal.
#[test]
fn rounding() {
    for (ways, total, one, pct) in [
        (1, 292201338, "292201338", "0.0000003422%"),
        (292201337, 292201338, "1.0000", "99.99999966%"),
        (1, 1, "1", "100%"),
        (1, 2, "2", "50%"),
        (2, 3, "1.5000", "66.67%"),
        (1, 3, "3", "33.33%"),
        (199, 200, "1.0050", "99.5%"),
        (1, 1000, "1000", "0.1%"),
        (3, 200, "66.67", "1.5%"),
        (99999, 10000000, "100.00", "1%"),
        (1, 1000000000000, "1000000000000", "0.0000000001%"),
        (1, 3000000000000, "3000000000000", "3.333e-11%"),
        (1, 9271818171474826926525817971072800, "9271818171474826926525817971072800", "1.079e-32%"),
        (9271818171474826926525817971072799, 9271818171474826926525817971072800, "1.0000", "over 99.99999999999%"),
    ] {
        assert_eq!((one_in(ways, total).as_str(), percent(ways, total).as_str()), (one, pct), "{ways}/{total}");
    }
}

#[test]
fn accepted_forms() {
    for main in [
        "5 of 69", "5/69", "5 / 69", "5 from 69", "5 out of 69", "5of69", "5 OF 69", "pick 5 of 69", "Pick 5 from 69", "choose 5 of 69", "\"5 of 69\"", "“5/69”",
        "5 of 69.", "Main: 5 of 69", "main numbers: 5/69", " 5\u{a0}of 69\n", "\u{feff}5/69", "05/69", "'main: 5/69'",
    ] {
        assert_eq!(odds(main, "none", "", "").main, Pool { pick: 5, size: 69 }, "{main}");
    }
    for extra in ["1 of 26", "1/26", "1 from 26", "Extra: 1 of 26", "second pool: 1/26", "pick 1 of 26"] {
        assert_eq!(odds("5/69", "Second_Pool", extra, "").bonus, Bonus::Second(Pool { pick: 1, size: 26 }), "{extra}");
    }
    for extra in ["2", "02", "\"2\"", "bonus balls: 2", " 2 "] {
        assert_eq!(odds("7/37", "same_pool", extra, "").bonus, Bonus::Same(2), "{extra}");
    }
    // The example link of the page is made from the placeholders in page/meta.toml.
    assert!(odds("5 of 69", "none", "none", "5, 4, 3").any_prize.is_some());
    for extra in ["", " ", "none", "0"] {
        assert_eq!(odds("6/49", "none", extra, "").bonus, Bonus::None);
    }
    for paying in ["5+1, 4+0", "5+1,4+0", "5 + 1; 4 + 0", "5+1\n4+0\n", "Paying: 5+1, 4+0.", "\"5+1, 4+0\"", "4+0, 5+1,", "5+1,\r\n4+0"] {
        let o = odds("5 of 69", "second_pool", "1 of 26", paying);
        // By hand: 1 + C(5,4) × 64 × 25
        assert_eq!(o.any_prize, Some(8001), "{paying}");
    }
}

#[test]
fn missing_fields_say_what_comes_next() {
    for (args, part) in [
        (["", "", "", ""], "Enter the main numbers"),
        (["6/49", "", "", ""], "Choose the kind of bonus ball"),
        (["6/49", "", "1", ""], "Choose the kind of bonus ball"),
        (["5/69", "second_pool", "", ""], "such as 1 of 26"),
    ] {
        match calculate(args[0], args[1], args[2], args[3]) {
            Err(Problem::Missing(m)) => assert!(m.contains(part), "{m}"),
            other => panic!("{args:?}: {other:?}"),
        }
    }
}

/// Inputs that a person can mean in two ways: refused, or a note with the reading.
#[test]
fn two_readings() {
    for (args, part) in [
        // Which number is the pick?
        (["69/5", "none", "", ""], "How many you pick comes first"),
        (["5 69", "none", "", ""], "could not be read"),
        (["5,69", "none", "", ""], "could not be read"),
        (["6-49", "none", "", ""], "could not be read"),
        (["5.69", "none", "", ""], "could not be read"),
        // A second pool, or a ball from the same pool?
        (["5 of 69 plus 1 of 26", "second_pool", "", ""], "more than the main numbers"),
        (["6/49 + 1", "same_pool", "", ""], "more than the main numbers"),
        (["5/69", "second_pool", "1", ""], "could not be read as the second pool"),
        (["5/69", "second_pool", "26", ""], "could not be read as the second pool"),
        (["6/49", "same_pool", "1 of 49", ""], "only how many bonus balls"),
        (["6/49", "same_pool", "1/10", ""], "only how many bonus balls"),
        (["6/49", "none", "1", ""], "No bonus ball is chosen"),
        (["6/49", "second_pool", "1 of 0-9", ""], "0 to 9 has ten numbers: 1 of 10"),
        // At least three, or an unfinished 3+1? A range, or a difference?
        (["6/49", "none", "", "3+"], "3 or more"),
        (["6/49", "none", "", "3-6"], "could not be read as a prize tier"),
        (["6/49", "none", "", "3 4 5 6"], "with commas between"),
        (["5/69", "second_pool", "1/26", "1+5"], "Main numbers come first"),
        (["5/69", "second_pool", "1/26", "51"], "only 5 are picked"),
        (["5/69", "second_pool", "1/26", "5:1"], "could not be read as a prize tier"),
    ] {
        let m = fail(args[0], args[1], args[2], args[3]);
        assert!(m.contains(part), "{args:?}: {m}");
    }
    // Four without the bonus ball, or four either way?
    let o = odds("6/49", "same_pool", "1", "6, 5+1, 5, 4, 3, 2+1");
    assert_eq!(o.notes, ["In the paying tiers, 4, 3 were read as with or without the bonus ball. If only the result without it pays, write 4+0."]);
    let explicit = odds("6/49", "same_pool", "1", "6, 5+1, 5+0, 4+1, 4+0, 3+1, 3+0, 2+1");
    assert_eq!(o.any_prize, explicit.any_prize);
    assert!(explicit.notes.is_empty());
    // By hand: 1 + 6 × 43 + 15 × C(43,2) + 20 × C(43,3) + 15 × C(42,3)
    assert_eq!(o.any_prize, Some(1 + 258 + 13545 + 246820 + 172200));
    // No advice to write 4+0 where that is impossible: 9 of 10 always match at least 8.
    let notes = odds("5/69", "second_pool", "9/10", "5, 4").notes;
    assert_eq!(notes, ["In the paying tiers, 5, 4 were read as with or without the bonus ball."]);
    // One bonus ball, or a forgotten number?
    assert_eq!(odds("6/49", "same_pool", "", "").notes, ["Calculated with 1 bonus ball. If more are drawn, enter how many in extra."]);
    // Keno draws more numbers than are picked: the format says what was calculated.
    assert!(odds("10/80", "none", "", "").report().contains("you pick 10 numbers from 80, and 10 are drawn"));
}

#[test]
fn refused() {
    for main in [
        "5", "5 of", "of 69", "/", "5/69/1", "-5 of 69", "5.0 of 69", "5 of 69 numbers", "5 of 1e2", "５ of 69", "é", "½", "5 of 69 💨", "about 5 of 69",
        "powerball", "5⁄69", "pick", "5 of 69\n6 of 49", "5x69", "pool: 5 of 69",
    ] {
        assert!(fail(main, "none", "", "").contains("could not be read as the main numbers"), "{main}");
    }
    for (args, part) in [
        (["0 of 49", "none", "", ""], "zero"),
        (["0/0", "none", "", ""], "zero"),
        (["6 of 101", "none", "", ""], "limit is 100"),
        (["21 of 80", "none", "", ""], "limit is 20"),
        (["1 of 99999999999999999999", "none", "", ""], "limit is 100"),
        (["99999999999999999999/99999999999999999999", "none", "", ""], "limit is 100"),
        (["5/69", "second_pool", "11 of 20", ""], "limit is 10"),
        (["5/69", "second_pool", "0 of 20", ""], "zero"),
        (["5/69", "second_pool", "none", ""], "could not be read as the second pool"),
        (["6/49", "same_pool", "0", ""], "set bonus to none"),
        (["6/49", "same_pool", "-1", ""], "whole number"),
        (["6/49", "same_pool", "1.5", ""], "whole number"),
        (["6/49", "same_pool", "11", ""], "limit is 10"),
        (["6/6", "same_pool", "1", ""], "0 are left"),
        (["6/49", "maybe", "", ""], "not a kind of bonus ball"),
        (["6/49", "none", "", "7"], "only 6 are picked"),
        (["6/49", "none", "", "5+1"], "bonus is none"),
        (["6/49", "same_pool", "1", "6+1"], "impossible"),
        (["5/8", "none", "", "1"], "every ticket matches more"),
        (["6/49", "none", "", "3,,4"], "empty place"),
        (["6/49", "none", "", ","], "no prize tiers"),
        (["6/49", "none", "", "3\n,\n4"], "empty place"),
        (["6/49", "none", "", "tier, 3"], "\"tier\" could not be read"),
        (["6/49", "none", "", "3 (free ticket)"], "could not be read"),
        (["5/69", "second_pool", "1/26", "powerball"], "could not be read"),
        (["5/69", "second_pool", "1/26", "5+é"], "could not be read"),
    ] {
        let m = fail(args[0], args[1], args[2], args[3]);
        assert!(m.contains(part), "{args:?}: {m}");
    }
    let long = "é".repeat(MAX_CHARS + 1);
    assert!(fail(&long, "none", "", "").contains("longer than 100"));
    assert!(fail("6/49", "none", &long, "").contains("longer than 100"));
    assert!(fail("6/49", "none", "", &"3,".repeat(MAX_PAYING_CHARS)).contains("longer than 3000"));
}

/// The advice in an error is a list that this format accepts.
#[test]
fn advice_works() {
    for (main, bonus, extra, example) in [
        ("6/49", "none", "", "6, 5, 4"), ("6/49", "same_pool", "1", "6+0, 5+1, 5+0"), ("5/69", "second pool", "1/26", "5+1, 5+0, 4+1"), ("1/2", "none", "", "1, 0"),
    ] {
        for bad in ["x", "1+", ",", "1,,1"] {
            assert!(fail(main, bonus, extra, bad).ends_with(&format!(" {example}.")), "{main} {bad}");
        }
        assert!(odds(main, bonus, extra, example).any_prize.is_some());
    }
}

#[test]
fn notes_and_limits() {
    let o = odds("6/49", "none", "", "3, 4, 3, 5");
    assert_eq!(o.notes, ["Listed more than once, counted once: 3.", "The jackpot is not in your list of paying tiers, so \"any prize\" leaves it out."]);
    // By hand: 20 × 12341 + 15 × 903 + 6 × 43
    assert_eq!(o.any_prize, Some(246820 + 13545 + 258));
    // The largest format, with every tier in the list
    let all: Vec<String> = odds("20/100", "second_pool", "10/100", "").tiers.iter().map(|t| format!("{} + {}", t.main, t.bonus)).collect();
    assert_eq!(all.len(), 231);
    let list = all.join(", ");
    assert!(list.len() < MAX_PAYING_CHARS, "{}", list.len());
    let o = odds("20/100", "second_pool", "10/100", &list);
    assert_eq!((o.any_prize, any(&o)), (Some(o.total), "1".into()));
    assert!(o.headline().ends_with("Any prize: 1 in 1 (100%)"));
}

#[test]
fn report_text() {
    assert_eq!(
        odds("2/5", "same_pool", "1", "2, 1+1").report(),
        // By hand: ticket 1 2; C(5,2) = 10 tickets; of these 1, 2 × 1, 2 × 2, 1 × 2, C(2,2) = 1
        "Jackpot: 1 in 10 (odds of 9 to 1 against)
Any prize: 1 in 3.3333 (30%)

Format: you pick 2 numbers from 5, and 2 are drawn; then 1 bonus ball from the other 3.
Possible tickets: 10

Exactly this many main + bonus numbers:
Match    1 in  Chance  Ways
2 + 0      10     10%     1  pays
1 + 1       5     20%     2  pays
1 + 0  2.5000     40%     4
0 + 1       5     20%     2
0 + 0      10     10%     1

Exactly this many main numbers, with or without the bonus:
Main    1 in  Chance  Ways
2         10     10%     1
1     1.6667     60%     6
0     3.3333     30%     3"
    );
    assert!(odds("6/49", "none", "", "").report().ends_with("For the chance of any prize, list the tiers that pay."));
}
