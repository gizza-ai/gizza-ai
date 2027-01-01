//! Names that are numbers or end in one, fractions with a decimal point, and other input that
//! was once read as something it does not say.
use super::*;

fn with(odds: &str, odds_format: &str, mode: &str, stake: &str) -> Result<Odds, String> {
    calculate(&Input { odds, odds_format, mode, stake })
}

fn read(odds: &str) -> Vec<(String, f64)> {
    let o = with(odds, "", "", "").unwrap_or_else(|e| panic!("{odds}: {e}"));
    o.values.iter().map(|v| (v.name.clone().unwrap_or_default(), v.forms.decimal)).collect()
}

fn error(odds: &str, form: &str) -> String {
    with(odds, form, "", "").err().unwrap_or_else(|| panic!("{odds} was accepted"))
}

/// Name, fair probability with 3 decimals; and the overround.
fn market(odds: &str) -> (Vec<(String, String)>, String) {
    let o = with(odds, "", "market", "").unwrap_or_else(|e| panic!("{odds}: {e}"));
    let rows = o.values.iter().map(|v| (v.name.clone().unwrap_or_default(), format!("{:.3}", v.fair.as_ref().unwrap().probability_percent)));
    (rows.collect(), format!("{:.3}", o.market.as_ref().unwrap().overround_percent))
}

fn named(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

/// Expected values from Python's `fractions`: 1/2.10 + 1/1.80 = 103.175%, and 1/2.10 + 1/3.40 +
/// 1/3.60 = 104.809%.
#[test]
fn names_that_end_in_a_digit() {
    for list in ["Team 1:2.10; Team 2:1.80", "Team 1:2.10\nTeam 2:1.80", "Team 1:2.10, Team 2:1.80", "Team 1 : 2.10; Team 2 : 1.80", "Team 1 :2.10; Team 2 :1.80", "Team 1: 2.10; Team 2: 1.80", "Team 1:2,10; Team 2:1,80", "[\"Team 1:2.10\", \"Team 2:1.80\"]"] {
        assert_eq!(market(list), (named(&[("Team 1", "46.154"), ("Team 2", "53.846")]), "3.175".into()), "{list}");
    }
    for list in ["1:2.10; X:3.40; 2:3.60", "1: 2.10; X: 3.40; 2: 3.60", "1 : 2.10; X : 3.40; 2 : 3.60", "1=2.10; X=3.40; 2=3.60", "1:2,10; X:3,40; 2:3,60", "1:2.10,X:3.40,2:3.60"] {
        assert_eq!(market(list), (named(&[("1", "45.434"), ("X", "28.062"), ("2", "26.503")]), "4.809".into()), "{list}");
    }
    // 1/2.5 + 1/3.2 + 1/2.9 = 105.733%
    assert_eq!(market("1: 2.5; X: 3.2; 2: 2.9"), (named(&[("1", "37.831"), ("X", "29.556"), ("2", "32.613")]), "5.733".into()));
    let o = with("1:2.10; X:3.40; 2:3.60", "", "market", "").unwrap();
    assert!(o.notes.iter().any(|n| n.starts_with("1:2.10, 2:3.60: the number before the colon was read as a name")), "{:?}", o.notes);
}

/// https://therundown.io/betting-calculators/no-vig-calculator: +110 +240 +250 has a vig of 5.60%
/// and fair probabilities of 45.09, 27.85 and 27.06%. In fractions these are 11/10, 12/5 and 5/2.
#[test]
fn numbered_names_with_every_form() {
    for list in ["1: +110; X: +240; 2: +250", "1:+110; X:+240; 2:+250", "1:11/10; X:12/5; 2:5/2", "Team 1:11/10; Draw:12 to 5; Team 2:5 to 2"] {
        let o = with(list, "", "market", "").unwrap_or_else(|e| panic!("{list}: {e}"));
        let fair: Vec<_> = o.values.iter().map(|v| format!("{:.2}", v.fair.as_ref().unwrap().probability_percent)).collect();
        assert_eq!((fair.join(" "), format!("{:.2}", o.market.unwrap().overround_percent)), ("45.09 27.85 27.06".into(), "5.60".into()), "{list}");
    }
    // 40% is 2.50 and evens 2.00 by definition.
    let pair = |n: &str, d: f64| (n.to_string(), d);
    assert_eq!(read("1:40%; 2:evens; 12: 1.30; U21:1.90; 1X:1.25; 7: 50%"), [pair("1", 2.5), pair("2", 2.0), pair("12", 1.3), pair("U21", 1.9), pair("1X", 1.25), pair("7", 2.0)]);
    assert_eq!(read("1-0: 6.50; 2:1: 8.00; Arsenal 2:1: 9.00; Over 2.5:1.90; #4: 3.00"), [pair("1-0", 6.5), pair("2:1", 8.0), pair("Arsenal 2:1", 9.0), pair("Over 2.5", 1.9), pair("#4", 3.0)]);
}

/// A name with a whole price and a fraction look the same.
#[test]
fn name_or_fraction_is_refused() {
    for (text, part) in [
        ("Team 1:2; Team 2:3", "the name \"Team 1\" with odds 2, or \"Team\" with odds 1/2. Write \"Team 1: 2.00\" or \"Team: 1/2\""),
        ("Home 5:2", "Write \"Home 5: 2.00\" or \"Home: 5/2\""),
        ("Home 5 : 2", "or \"Home\" with odds 5/2"),
        ("1: 2", "the name 1 with odds 2, or the fraction 1/2"),
        ("1:2; X:3.40; 2:4", "value 1: \"1:2\" could be the name 1"),
        ("1:2.10; X:3.40; 2:4", "value 3: \"2:4\" could be the name 2"),
        ("1:5:2", "more than one colon"),
        ("Team 1:5:2", "more than one colon"),
        ("2.5: 1.90", "Write a name with a letter"),
        ("5/2: 1.90", "Write a name with a letter"),
        ("1:2.10 X:3.40; 2:3.60", "more than one value"),
        ("Home 2.10 Away 1:1.80", "could not be read"),
        ("1:", "has no odds"),
    ] {
        let e = error(text, "");
        assert!(e.contains(part), "{text}: {e}");
    }
    for long in ["1:".repeat(9999), format!("{}: 2", "1".repeat(9999)), format!("{}1:2", "Team ".repeat(3000))] {
        assert!(error(&long, "").chars().count() < 500);
    }
    // What the messages advise. 1/2 is 1.50 and 5/2 is 3.50 in the table of thespread.com.
    assert_eq!(read("Team 1: 2.00; Team: 1/2; 1: 2.00; Home: 5/2").iter().map(|v| v.1).collect::<Vec<_>>(), [2.0, 1.5, 2.0, 3.5]);
    // Still lists and fractions.
    assert_eq!(read("5:2 3:1 evens").iter().map(|v| v.1).collect::<Vec<_>>(), [3.5, 4.0, 2.0]);
    assert_eq!(read("Malay: -0.5; 5:2; fractional 5:2").iter().map(|v| v.1).collect::<Vec<_>>(), [3.0, 3.5, 3.5]);
    assert!(with("5:2", "", "", "").unwrap().notes[0].contains("If the number before the colon is a name"));
}

/// The usual British prices have whole numbers (list CUSTOMARY; no page prints 1/2.10). 20/21 and
/// 10/11 are -105 and -110 at thespread.com, 1.95 and 1.91.
#[test]
fn fractions_with_a_decimal_point_and_times() {
    for text in ["1/2.10", "5/2.5", "2.5/2", "1 to 2.10", "Home 1/2.10", "Home: 1/2.10", "Team 1/2.10", "+1:2.10"] {
        let e = error(text, "");
        assert!(e.contains("one part of the fraction has a decimal point"), "{text}: {e}");
    }
    for text in ["12:30", "9:30", "09:05", "19:45", "Home: 12:30"] {
        let e = error(text, "");
        assert!(e.contains("could be a time of day"), "{text}: {e}");
    }
    assert!(error("Race 12:30", "").contains("could be the name"));
    for (text, decimal) in [("10:11", "1.91"), ("20/21", "1.95"), ("10/11", "1.91")] {
        assert_eq!(format!("{:.2}", read(text)[0].1), decimal);
    }
    // 2.5 to 1 is 5/2, 3.50 at thespread.com.
    let o = with("2.5/1", "", "", "").unwrap();
    assert_eq!(o.values[0].forms.decimal, 3.5);
    assert!(o.notes[0].contains("the profit for every 1 staked"));
    // By definition the implied probability of 2.10 is 1/2.10.
    assert_eq!(with("1/2.10", "probability", "", "").unwrap().values[0].forms.decimal, 2.1);
}

/// +250 is 3.50 and -200 is 1.50 at thespread.com; Indonesian odds are American odds / 100
/// (sportsbookreview.com: -125 is -1.25).
#[test]
fn american_odds_in_another_form() {
    for (text, form, parts) in [
        ("+250", "hong_kong", ["3.50 as decimal odds", "such as 2.50"]),
        ("-200", "hong_kong", ["1.50 as decimal odds", "such as 2.50"]),
        ("+250", "indonesian", ["3.50 as decimal odds", "that price is +2.5"]),
        ("-200", "indonesian", ["1.50 as decimal odds", "that price is -2"]),
        ("+100", "indonesian", ["2.00 as decimal odds", "that price is +1"]),
        ("Indonesian: -125", "", ["1.80 as decimal odds", "that price is -1.25"]),
    ] {
        let e = error(text, form);
        assert!(e.contains("written like American odds") && parts.iter().all(|p| e.contains(p)), "{text} {form}: {e}");
    }
    for form in FORMS {
        let accepted = with("+250", form, "", "").is_ok();
        assert_eq!(accepted, matches!(form, "auto" | "american"), "{form}");
    }
    for (text, form, decimal) in [("+2.5", "indonesian", 3.5), ("-1.25", "indonesian", 1.8), ("+0.8", "hong_kong", 1.8), ("250", "hong_kong", 251.0)] {
        assert_eq!(with(text, form, "", "").unwrap().values[0].forms.decimal, decimal, "{text} {form}");
    }
}

/// RFC 8259, section 5: the elements of an array are separated by commas.
#[test]
fn json_array_as_text() {
    for (text, expected) in [
        ("[2,3]", vec![2.0, 3.0]),
        ("[2,3.5]", vec![2.0, 3.5]),
        ("[2,10]", vec![2.0, 10.0]),
        ("[\n  2,\n  3\n]", vec![2.0, 3.0]),
        ("[1.91,+150,-110]", vec![1.91, 2.5, 1.909091]),
        ("[5/2,7/2]", vec![3.5, 4.5]),
        ("[\"2,10\",\"3,40\"]", vec![2.1, 3.4]),
        ("['5/2', 3]", vec![3.5, 3.0]),
        ("[\"O'Brien: 2.10\",\"D'Arcy: 3\"]", vec![2.1, 3.0]),
        ("[2,10; 3,40]", vec![2.1, 3.4]),
    ] {
        assert_eq!(read(text).iter().map(|v| v.1).collect::<Vec<_>>(), expected, "{text}");
    }
    assert!(error("[1,500]", "").contains("value 1: \"1\""));
    assert!(error("[]", "").contains("odds is missing"));
    assert!(error("2,3", "").contains("could be one number (2.3) or a list (2; 3)"));
}

/// https://en.wikipedia.org/wiki/Fixed-odds_betting: "four-to-one on" is 1/4, which is 1.25.
#[test]
fn on_after_a_fraction() {
    for text in ["4/1 on", "4 to 1 on", "4:1 on", "Home 4/1 on"] {
        assert_eq!(read(text)[0].1, 1.25, "{text}");
    }
    assert_eq!(read("1/1 on")[0].1, 2.0);
    for text in ["1/4 on", "1 to 4 on", "1:4 on", "Home: 1/4 on"] {
        let e = error(text, "");
        assert!(e.contains("\"1/4 on\"") || e.contains("\"1:4 on\""), "{e}");
        assert!(e.contains("Write 1/4 (1.25 as decimal odds) or 4/1 (5.00)"), "{text}: {e}");
    }
}

/// ISO 4217 list one (six-group.com, published 2026-09-17): 178 codes, 155 without the 23 funds,
/// metals, units of account and test codes.
#[test]
fn stake_currencies() {
    let codes: Vec<&str> = stake::CURRENCIES.split(' ').collect();
    assert_eq!(codes.len(), 155);
    assert!(codes.windows(2).all(|w| w[0] < w[1]) && codes.iter().all(|c| c.len() == 3));
    for text in ["EUR 100", "100 usd", "GBP100", "100 JPY", "XAF 100", "$100", "100 €"] {
        assert!(with("2.5", "", "", text).is_ok(), "{text}");
    }
    for text in ["100 bet", "bet 100", "100 per", "XXX 100", "XAU 100"] {
        let e = with("2.5", "", "", text).err().unwrap_or_else(|| panic!("{text} was accepted"));
        assert!(e.contains("is not a currency code"), "{text}: {e}");
    }
}

#[test]
fn a_line_is_not_odds() {
    for text in ["o/u 2.5", "O/U 2.5", "Handicap 1.5", "Spread 3.5", "Total 2.5", "Asian handicap 0.5"] {
        let e = with(text, "", "", "").err().unwrap_or_else(|| panic!("{text} was accepted"));
        assert!(e.contains("goal or points line"), "{text}: {e}");
    }
    // -110 is 1 + 100/110 and 10/11 is the same price.
    for text in ["Spread -110", "Total 10/11", "Spread 3.5: -110"] {
        assert!((read(text)[0].1 - 21.0 / 11.0).abs() < 1e-5, "{text}");
    }
}
