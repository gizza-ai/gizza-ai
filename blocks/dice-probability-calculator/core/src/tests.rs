use super::*;

fn solve(dice: &str) -> Solution {
    calculate(dice, "", "10001").unwrap_or_else(|e| panic!("{dice}: {e}"))
}

fn error(dice: &str) -> String {
    match calculate(dice, "", "") {
        Ok(s) => panic!("{dice} was read as {}", s.roll),
        Err(e) => e,
    }
}

fn ways(dice: &str) -> Vec<u64> {
    let s = solve(dice);
    s.rows.iter().map(|r| s.ways(&r.ways).unwrap()).collect()
}

fn with_target(dice: &str, target: &str) -> String {
    calculate(dice, target, "").unwrap().report()
}

/// Source: table "oc, 3d6, 4d6, 5d6" in post 107 of the EN World thread
/// "Probability Distribution of Dice" (2003), where 4d6 is without the lowest die.
/// https://www.enworld.org/threads/probability-distribution-of-dice.43696/
#[test]
fn published_table_3d6_and_4d6_drop_lowest() {
    assert_eq!(ways("3d6"), [1, 3, 6, 10, 15, 21, 25, 27, 27, 25, 21, 15, 10, 6, 3, 1]);
    let drop_lowest = [1, 4, 10, 21, 38, 62, 91, 122, 148, 167, 172, 160, 131, 94, 54, 21];
    assert_eq!(ways("4d6dl1"), drop_lowest);
    assert_eq!(ways("4d6kh3"), drop_lowest);
    let r = solve("4d6dl1").report();
    for p in ["1.6204%", "4.1667%", "7.2531%", "13.2716%", "0.0772%"] {
        assert!(r.contains(p), "{p}\n{r}");
    }
}

/// Source: https://mathworld.wolfram.com/Dice.html, probabilities of the most
/// likely total of n six-sided dice, and equations 16 and 21.
#[test]
fn mathworld_most_likely_totals() {
    for (n, a, b) in [(2, 1, 6), (3, 1, 8), (4, 73, 648), (5, 65, 648), (6, 361, 3888), (7, 24017, 279_936), (8, 7553, 93312u32)] {
        let s = solve(&format!("{n}d6"));
        assert_eq!(&s.most_likely_ways * b, &s.outcomes * a as u32, "{n}d6");
    }
    assert_eq!(solve("3d6").most_likely, "10 and 11");
    assert_eq!(solve("4d6").most_likely, "14");
    for r in solve("2d6").rows {
        assert_eq!(r.ways, BigUint::from((6 - (r.total - 7).abs()) as u32));
    }
    for r in solve("3d6").rows {
        let p = r.total;
        let ways = match p {
            3..=8 => (p - 1) * (p - 2) / 2,
            9..=14 => -p * p + 21 * p - 83,
            _ => (19 - p) * (20 - p) / 2,
        };
        assert_eq!(r.ways, BigUint::from(ways as u32));
    }
}

/// Source: https://anydice.com/articles/4d6-drop-lowest/, chance that at least
/// one of six rolls of 4d6 drop lowest reaches a total, in percent.
#[test]
fn anydice_six_ability_scores() {
    for (total, chance) in [("18", "9.34"), ("17", "30.07"), ("16", "56.76"), ("15", "79.40"), ("14", "92.80")] {
        let s = calculate("4d6dl1", total, "").unwrap();
        let once = s.percent(&s.target.as_ref().unwrap().at_least) / 100.0;
        assert_eq!(format!("{:.2}", 100.0 * (1.0 - (1.0 - once).powi(6))), chance);
    }
}

/// Source: worked examples of https://calculover.com/math-science/statistics/dice-probability/
#[test]
fn published_examples_with_target() {
    assert!(with_target("2d6+3", "10").contains("At least 10: 58.3333% (21 of 36)"));
    assert!(with_target("1d20", "15").contains("At least 15: 30.0000% (6 of 20)"));
    assert!(with_target("2d20kh1", "15").contains("At least 15: 51.0000%"));
    assert!(with_target("2d20kl1", "15").contains("At least 15: 9.0000%"));
}

/// Lowest and highest total, outcomes, average, variance, and a checksum over all
/// totals with their counts. Source: icepool 2.2.2 (PyPI) with Python 3.13, e.g.
/// d(6).pool(4)[1:4].sum().
#[test]
#[rustfmt::skip]
fn same_as_icepool() {
    for (dice, min, max, outcomes, average, variance, checksum) in [
        ("3d6", 3, 18, "216", 10.5, 8.75, 2224698362605115872u64),
        ("4d6dl1", 3, 18, "1296", 12.244598765432098, 8.104523295800945, 1772066143672558655),
        ("2d20kh1", 1, 20, "400", 13.825, 22.194375, 1109395985778641819),
        ("2d20kl1", 1, 20, "400", 7.175, 22.194375, 1351215178525659721),
        ("5d6dh1dl1", 3, 18, "7776", 10.5, 8.37448559670782, 2175264102136252933),
        ("10d10kl4", 4, 40, "10000000000", 11.17423297, 15.659121587164979, 1686899745672275855),
        ("7d8dl2dh3", 2, 16, "2097152", 7.999443054199219, 6.28568809007993, 813882169252297107),
        ("20d100kh10", 10, 1000, "10000000000000000000000000000000000000000", 743.0785714285714, 5215.02271462585, 1508615473713484682),
        ("4dF", -4, 4, "81", 0.0, 2.6666666666666665, 2063124953068665475),
        ("5dFkh2", -2, 2, "243", 1.3580246913580247, 0.6578265508306661, 1594129414685160766),
        ("2d6+1d8-1d4+3", 2, 22, "1152", 12.0, 12.333333333333334, 576791123907044373),
        ("5d4*10", 50, 200, "1024", 125.0, 625.0, 894602313485368378),
        ("1d6*10+1d6", 11, 66, "36", 38.5, 294.5833333333333, 463663427342507929),
        ("1d20-2d6kh1*3", -17, 17, "720", -2.9166666666666665, 50.99305555555556, 1840675560941330734),
        ("3d6*2-2d4*5+3d8kh2", -32, 42, "1769472", 6.96875, 106.2568359375, 1159194197312461084),
        ("100d6", 100, 600, "653318623500070906096690267158057820537143710472954871543071966369497141477376", 350.0, 291.6666666666667, 907452019179753701),
        ("10d10-4d6dl1", -8, 97, "12960000000000", 42.7554012345679, 90.60452329580094, 583794224971623235),
    ] {
        let s = solve(dice);
        assert_eq!((s.min, s.max, s.outcomes.to_string().as_str()), (min, max, outcomes), "{dice}");
        assert!((s.average - average).abs() < 1e-9 && (s.variance - variance).abs() < 1e-8, "{dice}: {} {}", s.average, s.variance);
        let m = BigUint::from(2305843009213693951u64);
        let sum = s.rows.iter().fold(BigUint::ZERO, |h, r| (h * 1000003u32 + r.total.rem_euclid(1000007) as u64 * 31 + &r.ways) % &m);
        assert_eq!(sum, BigUint::from(checksum), "{dice}");
    }
}

/// Every roll of up to 5 dice, one by one.
#[test]
fn same_as_listing_all_outcomes() {
    for (n, faces) in [(1u32, 6u32), (3, 4), (4, 3), (5, 5), (4, 6), (3, 1)] {
        for low in 0..n {
            for high in 0..n - low {
                let mut counts = vec![0u64; (n * faces) as usize + 1];
                for i in 0..faces.pow(n) {
                    let mut roll: Vec<u32> = (0..n).map(|k| i / faces.pow(k) % faces + 1).collect();
                    roll.sort_unstable();
                    counts[roll[low as usize..(n - high) as usize].iter().sum::<u32>() as usize] += 1;
                }
                counts.retain(|c| *c > 0);
                let mut dice = format!("{n}d{faces}");
                if low > 0 {
                    dice += &format!("dl{low}");
                }
                if high > 0 {
                    dice += &format!("dh{high}");
                }
                assert_eq!(ways(&dice), counts, "{dice}");
            }
        }
    }
}

/// Inputs that can mean two things and are read the usual way, with a note.
#[test]
fn chosen_reading_is_noted() {
    for (dice, roll, note) in [
        ("4d6d1", "[highest 3 of 4d6]", "d1 was read as dl1, drop the lowest 1. For the highest write dh1."),
        ("4d6k3", "[highest 3 of 4d6]", "k3 was read as kh3, keep the highest 3. For the lowest write kl3."),
        // k1 with the digit one, kl with the letter L: opposite results.
        ("2d20k1", "[highest 1 of 2d20]", "k1 was read as kh1"),
        ("2d20kl", "[lowest 1 of 2d20]", "kl was read as kl1, keep the lowest 1. For the highest write kh1."),
        ("2d20kh", "[highest 1 of 2d20]", "kh was read as kh1"),
        ("4d6dh", "[lowest 3 of 4d6]", "dh was read as dh1, drop the highest 1. For the lowest write dl1."),
        ("d66", "1d66", "write 1d6*10 + 1d6"),
        ("1d666", "1d666", "write 1d6*100 + 1d6*10 + 1d6"),
        ("2*3d6", "3d6 * 2", "2 * dice was read as the total of one roll times 2"),
        ("1d8+1d6kh1", "1d8 + 1d6", "kh1 changes nothing, because it only applies to 1d6"),
    ] {
        let s = solve(dice);
        assert_eq!(s.roll, roll, "{dice}");
        assert!(s.notes.iter().any(|n| n.contains(note)), "{dice}: {:?}", s.notes);
    }
    // The advice of the notes works.
    assert_eq!(solve("1d6*10 + 1d6").rows.len(), 36);
    assert_eq!(solve("1d6*100 + 1d6*10 + 1d6").rows.len(), 216);
    for clear in ["4d6dl1", "4d6kh3+2", "2d20kl1 - 1", "3d6*2", "d%", "4dF", "1d6 + 1d6"] {
        assert!(solve(clear).notes.is_empty(), "{clear}");
    }
}

/// Inputs that can mean two things and are refused.
#[test]
fn ambiguous_input_is_rejected() {
    for (dice, message) in [
        ("5d4x10", "x could multiply or mark exploding dice"),
        ("5d10>=8", "compare the total or count single dice"),
        ("5d10>8", "enter the number as target"),
        ("2d6/2", "games round differently"),
        ("1d1,000", "without thousands separators"),
        ("1d1.000", "without thousands separators"),
        ("2d6, 1d8", "one roll at a time"),
        ("2d6 1d8", "Write + between two parts"),
        ("1 0d6", "no spaces inside a number"),
        ("2d6 d8", "write a plus: 2d6 + 1d8"),
        ("4d6kh3dl1", "kh3 and dl1 on the same dice are not clear"),
        ("4d6kh3kl1", "not clear"),
        ("4d6dl1dl1", "not clear"),
        ("4d6r1", "one reroll in some programs"),
        ("3d", "For six-sided dice write 3d6"),
        ("4d6-L", "4d6dl1"),
        ("(2d6+3)*2", "2d6*2 + 6"),
        ("2d6*1d4", "not by other dice"),
    ] {
        let e = error(dice);
        assert!(e.contains(message), "{dice}: {e}");
    }
}

#[test]
fn wrong_input_is_explained() {
    for (dice, message) in [
        ("", "Enter a roll"),
        (" \n", "Enter a roll"),
        ("20", "no dice"),
        ("0d6", "at least 1 die"),
        ("1d0", "0 faces"),
        ("-", "ends too early"),
        ("2d6+", "ends too early"),
        ("2d6+-1", "Two operators"),
        ("1d-6", "number of faces is missing"),
        ("4d6kh5", "kh5 keeps more dice than 4d6 has"),
        ("4d6kh0", "at least 1"),
        ("4d6dl4", "would leave no dice of 4d6"),
        ("4d6dl2dh2", "dl2 and dh2 would leave no dice"),
        ("2d6*0", "multiplied by 0"),
        ("3d6!", "Exploding dice are not supported"),
        ("1d20 adv", "2d20kh1"),
        ("1d20 disadvantage", "2d20kl1"),
        ("3w6", "Write d"),
        ("4d6dc1", "\"c\" at position 5"),
        ("é", "\"é\" at position 1"),
        ("3d６", "\"６\" at position 3"),
        ("3d6😀", "U+1F600 at position 4"),
        ("3d6\u{202e}", "U+202E"),
        ("99999999999999999999d6", "too large"),
        ("1000000*1000000+1d6", "too large"),
    ] {
        let e = error(dice);
        assert!(e.contains(message), "{dice}: {e}");
    }
}

#[test]
fn spelling_variants() {
    for (a, b) in [("3D6", "3d6"), (" 3 d 6 ", "3d6"), ("+d6", "1d6"), ("2d%", "2d100"), ("4DF", "4dF"), ("4d6 KH 3 + 2", "4d6kh3+2"), ("3d6−2", "3d6-2"), ("3d6×10", "3d6*10"), ("4d6dl1dh1", "4d6dh1dl1"), ("3d06", "3d6")] {
        assert_eq!(solve(a).report(), solve(b).report(), "{a}");
    }
}

#[test]
fn limits() {
    let long = |n: usize| format!("1d6{}", "+1".repeat((n - 3) / 2)) + if (n - 3) % 2 == 1 { " " } else { "" };
    assert!(calculate(&(long(199) + "0"), "", "").is_ok());
    assert!(error(&(long(199) + "00")).contains("at most 200 characters"));
    assert!(error(&"é".repeat(100_000)).contains("at most 200 characters"));
    for (ok, too_much, message) in [
        ("100d6", "101d6", "At most 100 dice"),
        ("50d6+50d8", "50d6+51d8", "this roll has 101"),
        ("10d1000", "1d1001", "at most 1000 faces"),
        ("20d100kh10", "21d100kh10", "At most 20 dice in all can have keep or drop"),
        ("10d6kh1+10d6kh1", "10d6kh1+11d6kh1", "this roll has 21"),
        ("2d100kh1", "2d101kh1", "at most 100 faces"),
        ("2d6*1000", "2d6*1001", "10010 apart; at most 10000"),
        ("1d6+1000000", "1d6+1000001", "at most 1000000"),
    ] {
        assert!(calculate(ok, "", "").is_ok(), "{ok}");
        assert!(error(too_much).contains(message), "{too_much}: {}", error(too_much));
    }
    assert_eq!(solve("2d6*1000").rows.len(), 11);
}

#[test]
fn target_and_max_rows() {
    let r = with_target("4d6dl1", "15");
    for line in ["At least 15: 23.1481% (300 of 1296)", "More than 15: 13.0401% (169 of 1296)", "Exactly 15: 10.1080% (131 of 1296)", "At most 15: 86.9599% (1127 of 1296)", "Less than 15: 76.8519% (996 of 1296)"] {
        assert!(r.contains(line), "{line}\n{r}");
    }
    let r = with_target("3d6", "19");
    assert!(r.contains("At least 19: 0% (0 of 216)") && r.contains("At most 19: 100%") && r.contains("exactly 19 is not possible with this roll: totals go from 3 to 18."), "{r}");
    assert!(with_target("3d6", "-2").contains("At least -2: 100%"));
    assert!(with_target("5d4*10", "105").contains("exactly 105 is not possible with this roll."));
    assert!(with_target("4dF", "0").contains("At least 0: 61.7284% (50 of 81)"));
    for (bad, message) in [("1,500", "thousands separators"), ("15.5", "decimals"), ("15+", "at least"), (">=15", "at least"), ("-", "one whole number"), ("1000000001", "from -1000000000"), ("99999999999999999999", "from -"), ("é", "one whole number")] {
        let e = calculate("3d6", bad, "").err().unwrap();
        assert!(e.contains(message), "{bad}: {e}");
    }
    for bad in ["0", "-1", "10002", "1,000", "x", "1.5"] {
        assert!(calculate("3d6", "", bad).err().unwrap().contains("from 1 to 10001"), "{bad}");
    }
    // 100d6: the 200 most likely of 501 totals.
    let s = calculate("100d6", "", "").unwrap();
    assert_eq!((s.rows.len(), s.rows[0].total, s.rows[199].total), (200, 250, 449));
    assert!(s.notes[0].contains("only 200 of the 501 possible totals, from 250 to 449"), "{:?}", s.notes);
    let s = calculate("4d6dl1", "", "1").unwrap();
    assert_eq!(s.rows[0].total, 13);
    assert!(s.notes[0].contains("probability of 13.2716%"), "{:?}", s.notes);
    // Equally likely totals: the middle ones.
    let s = calculate("1d1000", "", "").unwrap();
    assert_eq!((s.rows[0].total, s.rows[199].total), (401, 600));
}

#[test]
fn numbers_without_noise() {
    // icepool: P(100d6 >= 400) = 0.001823024308088837
    assert!(with_target("100d6", "400").contains("At least 400: 0.1823%\n"));
    let r = with_target("100d6", "101");
    assert!(r.contains("At least 101: >99.9999%") && r.contains("Less than 101: 1.531e-76%"), "{r}");
    assert!(!r.contains("Ways"));
    let r = solve("1d6-1d6").report();
    assert!(r.contains("Average: 0\n") && r.contains("Median: 0\n"), "{r}");
    let r = solve("1d1").report();
    assert!(r.contains("Standard deviation: 0 (variance 0)") && r.contains("Most likely: 1 (100% chance)"), "{r}");
    assert_eq!(solve("3d6").median, 10.5);
    assert_eq!(solve("1d6+1000000").average, 1000003.5);
    assert_eq!(solve("1d4+1d1000").most_likely, "997 totals from 5 to 1001");
    // 1000 bits do not overflow.
    let s = solve("10d1000");
    assert_eq!((s.average, s.min, s.max), (5005.0, 10, 10000));
    assert!((s.variance - 833_332.5).abs() < 1e-6);
}

#[test]
fn whole_report() {
    assert_eq!(
        with_target("2d4+1", "8"),
        "Roll: 2d4 + 1\nAverage: 6\nStandard deviation: 1.5811 (variance 2.5)\nLowest and highest total: 3 and 9\nMedian: 6\nMost likely: 6 (25.0000% chance)\nEqually likely outcomes: 16\n\n\
         At least 8: 18.7500% (3 of 16)\nMore than 8: 6.2500% (1 of 16)\nExactly 8: 12.5000% (2 of 16)\nAt most 8: 93.7500% (15 of 16)\nLess than 8: 81.2500% (13 of 16)\n\n\
         Total  Ways   Exactly  At least   At most\n    3     1   6.2500%      100%   6.2500%  ████████\n    4     2  12.5000%  93.7500%  18.7500%  ███████████████\n    5     3  18.7500%  81.2500%  37.5000%  ███████████████████████\n    6     4  25.0000%  62.5000%  62.5000%  ██████████████████████████████\n    7     3  18.7500%  37.5000%  81.2500%  ███████████████████████\n    8     2  12.5000%  18.7500%  93.7500%  ███████████████\n    9     1   6.2500%   6.2500%      100%  ████████"
    );
}
