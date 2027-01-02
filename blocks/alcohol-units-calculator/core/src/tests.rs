use super::*;

fn ok(drinks: &str) -> Outcome {
    calculate(drinks, "").unwrap_or_else(|e| panic!("{drinks}: {e}"))
}

fn err(drinks: &str) -> String {
    match calculate(drinks, "") {
        Err(e) => e,
        Ok(o) => panic!("{drinks}: {}", o.text),
    }
}

fn read_as(drinks: &str) -> Vec<String> {
    ok(drinks).results.iter().map(|r| r.drinks[0].read_as.clone()).collect()
}

/// To 1 decimal, as in the published tables.
fn one(value: f64) -> String {
    fixed(value, 1)
}

/// NHS, "Calculating alcohol units" (nhs.uk, read on 2027-01-02): all rows of the table "Units of
/// alcohol in drinks", the footnote about 35 ml, and the bottle of wine. Its pint of 3.6% is "2 units",
/// its 5.2% is "3 units" and its bottle "10 units": whole numbers there.
#[test]
fn nhs_table() {
    for (drink, units) in [
        ("25 ml at 40%", "1.0"), ("single 40%", "1.0"), ("275 ml at 4.6%", "1.3"), ("125 ml at 12%", "1.5"), ("330 ml at 5%", "1.7"), ("440 ml at 5.5%", "2.4"),
        ("175 ml at 12%", "2.1"), ("250 ml at 12%", "3.0"), ("35 ml at 40%", "1.4"), ("small glass of wine, 12%", "1.5"), ("standard glass of wine, 12%", "2.1"), ("large glass of wine, 12%", "3.0"),
    ] {
        assert_eq!(one(ok(drink).results[0].total.uk_units), units, "{drink}");
    }
    for (drink, units) in [("UK pint at 3.6%", "2"), ("UK pint at 5.2%", "3"), ("bottle of wine 13.5%", "10")] {
        assert_eq!(fixed(ok(drink).results[0].total.uk_units, 0), units, "{drink}");
    }
    // The worked example of the same page: 5.2 x 568 / 1,000 = 2.95.
    assert_eq!(ok("568 ml at 5.2%").results[0].total.uk_units, 2.95);
}

/// NIAAA, "What is a standard drink?" (niaaa.nih.gov, updated December 2025): each of these is one US
/// standard drink, 14 g; 12 fl oz at 10% is two. The page gives the strengths as "about".
#[test]
fn niaaa_drinks() {
    for (drink, drinks) in [("12 US fl oz at 5%", 1.0), ("5 US fl oz at 12%", 1.0), ("1.5 US fl oz at 40%", 1.0), ("US shot, 80 proof", 1.0), ("12 US fl oz at 10%", 2.0)] {
        let total = &ok(drink).results[0].total;
        assert_eq!(total.us_standard_drinks, drinks, "{drink}");
        assert_eq!(fixed(total.alcohol_g, 0), fixed(14.0 * drinks, 0), "{drink}");
    }
}

/// US standard drinks in containers and cocktails, from the tables of missvickie.com,
/// "Alcohol serving calculator": another calculator that uses 0.6 fl oz.
#[test]
fn another_calculator() {
    for (drink, drinks) in [
        ("16 US fl oz at 7%", "1.9"), ("US pint at 6%", "1.6"), ("750 ml at 12%", "5.1"), ("375 ml at 12%", "2.5"), ("750 ml at 40%", "16.9"), ("12 US fl oz at 4.2%", "0.8"),
        ("3 US fl oz at 40%", "2.0"), ("0.75 US fl oz at 30%", "0.4"), ("1 US fl oz at 16%", "0.3"),
    ] {
        assert_eq!(one(ok(drink).results[0].total.us_standard_drinks), drinks, "{drink}");
    }
}

/// Alcohol and Drug Foundation (adf.org.au, "What is a standard drink?"): a 375 ml stubby of
/// full-strength beer is about 1.4. The health.gov.au guide gives 4.8% for it. Label formula
/// (HealthEngine glossary): litres x ABV % x 0.789; 375 ml at 3.5% is 1.036.
#[test]
fn australian_drinks() {
    assert_eq!(one(ok("375 ml at 4.8%").results[0].total.australian_standard_drinks), "1.4");
    assert_eq!(ok("375 ml at 3.5%").results[0].total.australian_standard_drinks, 1.04);
}

/// The values of the order for this tool, calculated there from the NHS, NIAAA and label formulas.
#[test]
fn values_of_the_order() {
    let t = &ok("568 ml at 5.2%").results[0].total;
    assert_eq!((t.uk_units, one(t.alcohol_g), t.us_standard_drinks, t.australian_standard_drinks), (2.95, "23.3".into(), 1.66, 2.33));
    let t = &ok("175 ml at 13%").results[0].total;
    assert_eq!((t.uk_units, t.alcohol_g), (2.28, 17.95));
    let t = &ok("12 US fl oz at 5%").results[0].total;
    assert_eq!((one(t.alcohol_g), t.us_standard_drinks), ("14.0".into(), 1.0));
    assert_eq!(one(ok("750 ml at 13.5%").results[0].total.uk_units), "10.1");
}

/// 150 random drinks from a separate Python script with fractions.Fraction: the US gallon as 231 cubic
/// inches, the UK gallon as 4.54609 L, halves rounded up. One line for each drink, and all in lists.
#[test]
fn python_reference() {
    let mut count = 0;
    for case in include_str!("python_cases.txt").lines() {
        let cells: Vec<&str> = case.split('|').collect();
        let result = ok(cells[0]);
        assert_eq!(result.results[0].total.shown.as_slice(), &cells[1..], "{case}");
        assert_eq!(result.results[0].drinks[0].all.shown.as_slice(), &cells[1..], "{case}");
        count += 1;
    }
    assert_eq!(count, 150);
}

#[test]
fn text_of_one_drink() {
    assert_eq!(
        ok("568 ml at 5.2%").text,
        "568 ml at 5.2%\n2.95 UK units, 1.66 US standard drinks, 2.33 Australian standard drinks\n29.54 ml = 23.30 g of pure alcohol, 163 kcal from the alcohol\n\nNot worked out here: blood alcohol, whether someone is fit to drive, and what amount is safe."
    );
}

/// Python: 2 x 568 x 4% = 45.44 ml, 25 x 40% = 10 ml; sums before rounding.
#[test]
fn text_of_a_list() {
    assert_eq!(
        ok("2 UK pints of 4%\nGin: 25 ml at 40%").text,
        "Total of 3 drinks
5.54 UK units, 3.12 US standard drinks, 4.37 Australian standard drinks
55.44 ml = 43.74 g of pure alcohol, 306 kcal from the alcohol

Drink                       Alcohol ml  Grams  UK units  US drinks  AU drinks  kcal
2 × UK pint (568 ml) at 4%       45.44  35.85      4.54       2.56       3.59   251
  each                           22.72  17.93      2.27       1.28       1.79   125
Gin: 25 ml at 40%                10.00   7.89      1.00       0.56       0.79    55
Total                            55.44  43.74      5.54       3.12       4.37   306

Not worked out here: blood alcohol, whether someone is fit to drive, and what amount is safe."
    );
}

#[test]
fn accepted_forms() {
    for (drink, read) in [
        ("3x 330ml 4.5%", "3 × 330 ml at 4.5%"), ("3x330ml4.5%", "3 × 330 ml at 4.5%"), ("3 x 330 ml cans of Beer, 4.5 % ABV", "3 × 330 ml Beer at 4.5%"), ("3 cans of 330 ml at 4.5%", "3 × 330 ml at 4.5%"),
        ("3 cans x 330 ml @ 4.5%", "3 × 330 ml at 4.5%"), ("330 ML 4.5% x3", "3 × 330 ml at 4.5%"), ("330 ml × 3, 4.5%", "3 × 330 ml at 4.5%"), ("330 ml at 5%, 3 cans", "3 × 330 ml at 5%"), ("5% 330 ml", "330 ml at 5%"),
        ("2 UK pints of 4%", "2 × UK pint (568 ml) at 4%"), ("3 x 1 UK pint 4%", "3 × UK pint (568 ml) at 4%"), ("half a US pint of cider, 4.5%", "US half pint (236.5 ml) cider at 4.5%"), ("1.5 UK pints 4%", "1.5 UK pints (852 ml) at 4%"),
        ("a UK pint of lager 4%", "UK pint (568 ml) lager at 4%"), ("2 large glasses of red wine 13%", "2 × large glass (250 ml) red wine at 13%"), ("2 bottles of wine, 13%", "2 × bottle (750 ml) wine at 13%"),
        ("2 doubles of gin 40%", "2 × double (50 ml) gin at 40%"), ("2 US shots of rum, 80 proof", "2 × US shot (44.36 ml) rum at 40% (80 proof)"), ("33 cl 5%", "33 cl (330 ml) at 5%"), ("0,33 l 5 %", "0.33 L (330 ml) at 5%"),
        ("12 US fl. oz., alc. 5% by vol.", "12 US fl oz (354.88 ml) at 5%"), ("330 ml ABV: 5.2%", "330 ml at 5.2%"), ("330 ml - 5% alc./vol.", "330 ml at 5%"), ("25 ml shot of whisky 40%", "25 ml whisky at 40%"), ("\"330 ml at 5%\".", "330 ml at 5%"),
        ("Drinks: 330 ml at 5%", "330 ml at 5%"), ("330 ml 0%", "330 ml at 0%"), ("1.125 L 40%", "1.125 L (1125 ml) at 40%"), ("330 ml at 5 percent", "330 ml at 5%"), ("25 ml at 96%", "25 ml at 96%"), ("175 ml glass of rosé 12%", "175 ml rosé at 12%"),
        ("3 beers, 330 ml each, 5%", "3 × 330 ml beer at 5%"), ("bottle of wine 13% x 2", "2 × bottle (750 ml) wine at 13%"), ("white wine, large glass, 13%", "large glass (250 ml) white wine at 13%"), ("1.5-oz shot, 80-proof", "1.5 US fl oz (44.36 ml) at 40% (80 proof)"),
    ] {
        assert_eq!(read_as(drink), [read], "{drink}");
    }
}

/// Input that a person could mean in two ways: refused, with both ways to write it.
#[test]
fn two_meanings_refused() {
    for (drink, parts) in [
        ("3,330 ml,4.5%", ["3330 ml", "3 x 330 ml"]),
        ("1,500 ml 5%", ["1500 ml", "1 x 500 ml"]),
        ("1.500 ml 5%", ["1.5 or", "1500 ml"]),
        ("2,50 cl 40%", ["2.5 cl", "2 x 50 cl"]),
        ("330 ml 0.05", ["5%", "0.05%"]),
        ("330 ml 05%", ["such as 0.5", "or 5."]),
        ("175 wine 13%", ["175 was read as the count", "write 175 ml"]),
        ("glass of wine 13%", ["small, standard or large", "175"]),
        ("bottle of beer 5%", ["\"bottle\" has no fixed size", "330, 440 and 500 ml"]),
        ("shot of whisky 40%", ["1.5 fl oz in the US", "25 or 35 ml in the UK"]),
        ("double shot 40%", ["50 ml in the UK", "3 fl oz in the US"]),
        ("40° 25 ml", ["proof", "such as 40%"]),
        ("3 330 ml 5%", ["what 3 is", "3 x 330 ml"]),
        ("330 ml cans 5%", ["how many cans", "3 x 330 ml"]),
        ("3 x 2 UK pints 4%", ["two counts", "such as 6 x"]),
        ("330 ml 5%, 25 ml 40%", ["two sizes", "semicolon"]),
        ("2 pints: 568 ml 5%", ["has a number in it", "Lager: 2 x 330 ml"]),
        ("Two pints: 568 ml 5%", ["has a number in it", "after the colon"]),
        ("large beer 5%", ["only for a glass of wine", "UK pint (568 ml)"]),
    ] {
        let e = err(drink);
        assert!(parts.iter().all(|p| e.contains(p)), "{drink}: {e}");
    }
}

/// Input with two meanings where the result says which one was used.
#[test]
fn two_meanings_noted() {
    for (drink, part) in [
        ("12 fl oz 5%", "US fluid ounces"),
        ("12 oz 5%", "\"oz\" was read as fluid ounces"),
        ("330 ml 0.05%", "If you mean 5%, write 5%"),
        ("1,5 L 12%", "\"1,5\" was read as 1.5"),
        ("330 ml 5,2%", "\"5,2\" was read as 5.2"),
        ("25 ml 80 proof", "US proof"),
        ("single 40%", "Some bars pour 35 ml"),
        ("large glass of wine 13%", "UK size of 250 ml"),
        ("bottle of wine 13%", "read as 750 ml"),
        ("Double whisky: 25 ml 40%", "is only shown"),
        ("about 330 ml 5%", "\"About\" was left out"),
    ] {
        let notes = ok(drink).notes;
        assert!(notes.iter().any(|n| n.contains(part)), "{drink}: {notes:?}");
        assert!(ok(drink).text.contains(part), "{drink}");
    }
    assert!(ok("330 ml at 5%").notes.is_empty());
}

/// 568 x 4% = 22.72 ml and 473 x 4% = 18.92 ml.
#[test]
fn pint_without_a_country() {
    let both = ok("2 pints of 4%; 25 ml at 40%");
    assert_eq!(both.results.iter().map(|r| r.pints_read_as).collect::<Vec<_>>(), [Some("UK"), Some("US")]);
    assert_eq!(both.results.iter().map(|r| r.total.uk_units).collect::<Vec<_>>(), [5.54, 4.78]);
    assert!(both.text.starts_with("There are two results, because a pint is 568 ml in the UK and 473 ml in the US."));
    assert!(both.text.contains("Total of 3 drinks, with UK pints\n5.54 UK units") && both.text.contains("Total of 3 drinks, with US pints\n4.78 UK units"));
    for (country, units) in [("uk", 2.27), ("US", 1.89)] {
        let one = calculate("pint at 4%", country).unwrap();
        assert_eq!((one.results.len(), one.results[0].total.uk_units, one.results[0].pints_read_as), (1, units, None));
    }
    assert!(calculate("pint at 4%", "australia").unwrap_err().contains("570 ml"));
    assert!(calculate("UK pint at 4%", "australia").is_ok());
}

#[test]
fn country_decides() {
    let read = |drink: &str, country: &str| calculate(drink, country).map(|o| (o.results[0].drinks[0].read_as.clone(), o.notes.len()));
    assert_eq!(read("12 fl oz 5%", "uk").unwrap(), ("12 UK fl oz (340.96 ml) at 5%".into(), 0));
    assert_eq!(read("12 fl oz 5%", "us").unwrap(), ("12 US fl oz (354.88 ml) at 5%".into(), 0));
    assert_eq!(read("shot, 80 proof", "us").unwrap(), ("US shot (44.36 ml) at 40% (80 proof)".into(), 0));
    for (drink, country) in [("25 ml 80 proof", "uk"), ("25 ml 80 proof", "australia"), ("single 40%", "us"), ("large glass of wine 13%", "australia"), ("shot 40%", "uk")] {
        assert!(read(drink, country).is_err(), "{drink} {country}");
    }
    assert!(calculate("330 ml 5%", "germany").unwrap_err().contains("not_given, uk, us, australia"));
}

#[test]
fn refused() {
    for (drink, part) in [
        ("", "Enter at least one drink"), (" ; \n,", "Enter at least one drink"), ("330 ml beer", "strength is missing"), ("5%", "size of the drink is missing"), ("330 5%", "Write its unit"), ("330", "330 has no unit"),
        ("330 ml 97%", "highest strength here is 96%"), ("25 ml 200 proof", "twice"), ("330 ml 5% by weight", "by volume"), ("0 x 330 ml 5%", "whole number from 1 to 1000"), ("1001 x 330 ml 5%", "1 to 1000"),
        ("2.5 x 330 ml 5%", "whole number"), ("0 ml 5%", "size is zero"), ("0.5 ml 5%", "1 ml to 100 litres"), ("101 L 5%", "1 ml to 100 litres"), ("-330 ml 5%", "minus sign"), ("330 ml -5%", "minus sign"),
        ("330 ml each 5%", "needs a count in front"), ("330 ml 4-5%", "range"), ("330 ml 4 - 5%", "range"), ("1/2 pint 4%", "half pint"), ("½ pint 4%", "half pint"), ("12 US fl oz (355 ml) 5%", "brackets"), ("330 ml 5% + 25 ml 40%", "semicolon"), ("330 ml 5% and 25 ml 40%", "semicolon"),
        ("Pint of Guinness 4.2%", "\"My drink: 330 ml at 5%\""), ("6 pack of 330 ml 5%", "such as 6 x 330 ml"), ("two UK pints 4%", "with digits"), ("2 x 6 x 330 ml 5%", "such as 12 x 330 ml"), ("40% 80 proof 25 ml", "two strengths"),
        ("1O0 ml 5%", "\"O\" is not known"), ("1_000 ml 5%", "\"_\""), ("1e2 ml 5%", "\"e\" is not known"), ("330 mm 5%", "\"mm\" is not known"), ("330 ml 5% 3", "what 3 is"), ("٣ x 330 ml 5%", "\"٣\""), ("alcohol-free beer 330 ml 0.5%", "comes the strength"),
        ("330 ml 5% for me", "\"for\" is not known"), (": 330 ml 5%", "no name"), ("Wine: 175 ml: 13%", "second colon"), ("Beer 5%: 330 ml", "number in it"), ("💧 330 ml 5%", "\"💧\""), ("3 x", "After \"3 x\" comes the size"),
        ("1,000 x 330 ml 5%", "without separators"), ("1234567890123456 ml 5%", "longer than 15"),
    ] {
        let e = err(drink);
        assert!(e.contains(part), "{drink}: {e}");
    }
    assert!(err("330 ml 5%\n330 ml").starts_with("Drink 2 (\"330 ml\")"));
}

#[test]
fn pasted_lists() {
    let units = |text: &str| ok(text).results[0].drinks.iter().map(|d| d.all.uk_units).collect::<Vec<_>>();
    assert_eq!(units("1. 25 ml 40%\r\n2. 2 x 25 ml 40%\r\n"), [1.0, 2.0]);
    assert_eq!(units("- 25 ml 40%\n• 50 ml 40%"), [1.0, 2.0]);
    assert_eq!(units("Volume\tABV\n25 ml\t40%\n50 ml\t40%"), [1.0, 2.0]);
    assert!(ok("Volume, ABV\n25 ml,40%").notes[0].contains("taken as a heading"));
    // Without units a table is refused, not guessed.
    assert!(err("volume,abv\n330,5").starts_with("Drink 1 (\"330,5\")"));
    assert!(err("count,volume,abv\n3,330,5").starts_with("Drink 1"));
    assert!(err("1. 25 ml 40%").contains("Drink 1"));
}

#[test]
fn limits() {
    let list = |n: usize| vec!["25 ml 40%"; n].join("\n");
    assert_eq!(ok(&list(MAX_DRINKS)).results[0].total.uk_units, 30.0);
    assert!(err(&list(MAX_DRINKS + 1)).contains("31 lines"));
    assert!(err(&"é".repeat(MAX_CHARS + 1)).contains("longer than 5000"));
    assert!(err(&format!("25 ml{}40%", " ".repeat(MAX_LINE))).contains("longer than 200"));
    assert!(err(&"é".repeat(MAX_LINE)).contains("is not known"));
    assert!(ok(&format!("{}: 25 ml 40%", "é".repeat(40))).text.contains("é: 25 ml"));
    assert!(err(&format!("{}: 25 ml 40%", "é".repeat(41))).contains("longer than 40"));
    // 30 x 1000 x 100 L x 96% = 2,880,000 L: 288,000,000 units.
    assert_eq!(ok(&vec!["1000 x 100 L 96%"; 30].join(";")).results[0].total.uk_units, 288_000_000.0);
}

/// Text and JSON fields use the same rounding, also for very small values: 1 ml x 0.05% = 0.0005 ml.
#[test]
fn small_values_do_not_become_zero() {
    let o = ok("1 ml at 0.05%");
    let t = &o.results[0].total;
    assert_eq!((t.alcohol_ml, t.uk_units, t.kcal), (0.0005, 0.00005, 0.0028));
    assert!(o.text.contains("0.00005 UK units") && o.text.contains("0.0005 ml = 0.00039 g of pure alcohol, 0.0028 kcal"));
    assert!(ok("330 ml at 0%").text.contains("0.00 UK units, 0.00 US standard drinks"));
}

/// Every mix of a few words and signs: an answer or a message, never a panic.
#[test]
fn no_panic() {
    let parts = ["3", "x", "330 ml", "5%", "pint", ",", "half", "wine", "large", "glasses", "é", ":", "-", "US", "proof", "1,5", "of", "shots", "abv", "%"];
    for a in parts {
        for b in parts {
            for c in parts {
                for d in parts {
                    let _ = calculate(&format!("{a} {b}{c} {d}"), "");
                }
            }
        }
    }
}

mod review;
