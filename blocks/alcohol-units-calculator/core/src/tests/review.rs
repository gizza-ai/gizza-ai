//! One group for each finding of the review on 2027-01-02. Expected values are from a published
//! table, or volume x strength worked out by hand as in the NHS formula (ml x % / 1000 = units).
use super::*;

fn units(drinks: &str) -> f64 {
    ok(drinks).results[0].total.uk_units
}

fn refused_with(cases: &[(&str, &[&str])]) {
    for (drink, parts) in cases {
        let e = err(drink);
        assert!(parts.iter().all(|p| e.contains(p)), "{drink}: {e}");
    }
}

/// NHS: the 125, 175 and 250 ml are glasses; its bottle of wine is 750 ml. So no other container
/// may take the size of a glass, wherever it is in the line.
#[test]
fn size_of_a_glass_is_only_for_a_glass() {
    for wine in ["wine", "white wine", "red wine", "sparkling wine"] {
        for size in ["small", "medium", "standard", "large"] {
            for other in ["bottle", "bottles", "can", "cans", "tin", "shot", "measure"] {
                for line in [
                    format!("{wine} {size} {other} 12%"), format!("{wine}, {size} {other}, 12%"), format!("{wine} - {size} {other} 12%"), format!("{wine} {other} {size} 12%"), format!("2 {wine} {size} {other} 12%"),
                    format!("{size} {wine} {other} 12%"), format!("{size} {other} of {wine} 12%"), format!("{other} {size} {wine} 12%"), format!("{wine} 12% {size}, 2 {other}"), format!("12% {other}, {wine} {size}"),
                ] {
                    for country in ["", "uk", "us", "australia"] {
                        assert!(calculate(&line, country).is_err(), "{line} {country}");
                    }
                }
            }
        }
    }
    refused_with(&[("white wine small bottle 12%", &["\"small\" together with \"bottle\"", "glass of wine", "size in ml"]), ("port wine, large glass 20%", &["\"large\" together with \"port\""])]);
    // NHS: 125, 175 and 250 ml at 12% are 1.5, 2.1 and 3 units, and 750 x 12 / 1000 = 9.
    for (drink, units) in [("white wine small glass 12%", 1.5), ("wine 12% standard", 2.1), ("white wine, 12%, large glass", 3.0), ("wine bottle 12%", 9.0), ("white wine 750 ml bottle 12%", 9.0)] {
        assert_eq!(calculate(drink, "uk").unwrap().results[0].total.uk_units, units, "{drink}");
    }
}

/// The same mistake with the other names of a size.
#[test]
fn spirit_measures_are_only_for_spirits() {
    for line in [
        "single can of beer 5%", "can of beer, single 5%", "single bottle of wine 12%", "wine bottle double 12%", "single glass of wine 12%", "double beer 5%", "beer double 5%", "US shot bottle 40%", "bottle of rum, US shot 40%",
        "bottle of beer and wine 5%", "bottle beer wine 5%",
    ] {
        err(line);
    }
    // NHS: a single of 25 ml at 40% is 1 unit.
    assert_eq!((units("single measure of white rum 40%"), units("double gin 40%")), (1.0, 2.0));
}

/// UK pint = 568 ml = 20 UK fl oz, US pint = 473 ml = 16 US fl oz (Weights and Measures Act 1985;
/// NIST Handbook 44): these numbers in front of "pint" are its size as likely as a count.
#[test]
fn large_number_before_a_singular_size() {
    for line in [
        "568 pint 4%", "473 pint 4%", "570 pint 4%", "20 pint 4%", "16 pint 4%", "20 UK pint 4%", "16 US pint 4%", "10 half pint 4%", "284 half pint 4%", "20.0 pint 4%", "568 beer pint 4%", "pint, 568 beer 4%",
        // The same with the other sizes that have a name.
        "25 single gin 40%", "50 double gin 40%", "175 standard glass of wine 13%", "175 wine large glass 13%", "750 bottle of wine 13%", "wine 13%, 750 bottle",
    ] {
        let e = err(line);
        assert!(e.contains("It is not clear"), "{line}: {e}");
    }
    refused_with(&[("20 pint 4%", &["20 x pint", "\"pint\" without the number"]), ("750 bottle of wine 13%", &["750 x bottle"])]);
    // What the errors advise: 20 x 568 x 4 / 1000 = 45.44; 568 x 4 / 1000 = 2.272.
    assert_eq!((units("20 x UK pint 4%"), units("20 UK pints 4%"), units("UK pint 4%"), units("568 ml 4%")), (45.44, 45.44, 2.27, 2.27));
    assert_eq!((units("2 UK pint 4%"), units("3 x 1 UK pint 4%")), (4.54, 6.82));
    // A clear count that is still unusual gets a note.
    for (line, note) in [("568 UK pints 4%", "568 was read as the count"), ("330 cans 500 ml 5%", "330 was read as the count"), ("330 can 500 ml 5%", "such as 330 ml")] {
        assert!(ok(line).notes.iter().any(|n| n.contains(note)), "{line}");
    }
    assert!(ok("24 cans 500 ml 5%").notes.is_empty() && ok("20 UK pints 4%").notes.is_empty());
}

/// NHS: 25 ml at 40% is 1 unit, 330 ml at 5% is 1.7, 125 ml at 12% is 1.5. missvickie.com: 375 ml at 12% is 2.5 US drinks.
#[test]
fn decimal_comma_of_labels() {
    for (line, ml, units) in [("2,5 cl 40%", 25.0, 1.0), ("2,5cl, 40%", 25.0, 1.0), ("33,0 cl 5%", 330.0, 1.65), ("1,25 dl 12%", 125.0, 1.5), ("12,5 cl, 12%", 125.0, 1.5), ("37,5 cl 12%", 375.0, 4.5), ("187,5 ml 12%", 187.5, 2.25)] {
        let o = ok(line);
        assert_eq!((o.results[0].drinks[0].volume_ml, o.results[0].total.uk_units), (ml, units), "{line}");
        assert!(o.notes.iter().any(|n| n.contains("with a decimal comma")), "{line}");
    }
    assert_eq!(one(ok("37,5 cl 12%").results[0].total.us_standard_drinks), "2.5");
    assert_eq!(read_as("33,3 cl 5%"), ["33.3 cl (333 ml) at 5%"]);
    // Still two meanings: two digits can be a size of their own, and so can any after a CSV comma.
    refused_with(&[
        ("2,50 cl 40%", &["2.5 cl", "2 x 50 cl"]), ("3,33 cl 5%", &["3.33 cl", "3 x 33 cl"]), ("3,5 cl,40%", &["3.5 cl", "3 x 5 cl"]), ("2,1 L,12%", &["2.1 L", "2 x 1 L"]), ("44,36 ml 40%", &["44 x 36 ml"]), ("3,5 fl oz 40%", &["3 x 5 fl oz"]),
    ]);
}

#[test]
fn markdown_tables_and_titles() {
    // NHS: 330 ml at 5% 1.7 units (1.65), 25 ml at 40% 1 unit, large glass at 12% 3 units.
    let table = "| Drink | Size | ABV |\n|---|:---:|--:|\n| Beer | 330 ml | 5% |\n| Gordon's | 2,5 cl | 40% |\n| White wine | large glass | 12% |";
    let o = ok(table);
    assert_eq!(o.results[0].drinks.iter().map(|d| d.all.uk_units).collect::<Vec<_>>(), [1.65, 1.0, 3.0]);
    assert_eq!(o.results[0].drinks[1].name.as_deref(), Some("Gordon's"));
    assert!(o.notes[0].contains("\"| Drink | Size | ABV |\" was taken as a heading"));
    assert_eq!(units("Drink | Size | ABV\n--- | --- | ---\nBeer | 330 ml | 5%"), 1.65);
    for list in ["My drinks tonight:\n330 ml 5%\n25 ml 40%", "Drinks:\n1. 330 ml 5%\n2. 25 ml 40%", "Saturday evening:\n- 330 ml 5%\n- 25 ml 40%"] {
        let o = ok(list);
        assert_eq!((o.results[0].total.uk_units, o.results[0].drinks.len(), o.notes.len()), (2.65, 2, 1), "{list}");
    }
    assert_eq!(ok(&format!("My drinks tonight:\n{table}")).results[0].total.uk_units, 5.65);
    // A line that can be a drink is never a title, and a title is only the first line.
    for list in ["Gin tonight:\n330 ml 5%", "Two drinks tonight:\n330 ml 5%", "Guinness:\n330 ml 5%", "Pint tonight:\n330 ml 5%", "330 ml 5%\nMore drinks tonight:", "My drinks tonight:", "3 drinks tonight:\n330 ml 5%"] {
        err(list);
    }
    refused_with(&[("| 3 | 5 cl | 40% |", &["3 has no unit", "a count an x"]), ("| Beer | 330 ml | 25 ml | 5% |", &["two sizes"]), ("| Heineken 0.0 | 330 ml | 0% |", &["\"Heineken 0.0: 330 ml at 5%\""])]);
}

#[test]
fn errors_name_the_fix() {
    refused_with(&[
        ("4 pints @ 4.5%, 2 x 25ml @ 40%", &["second drink begins at \"2 x\"", "own line", "semicolon"]),
        ("4 pints @ 4.5%, 2 cans 330 ml 5%", &["two counts", "semicolon"]),
        ("4 cans 4.5%, 2 x 25 ml 40%", &["two counts", "semicolon"]),
        ("330 ml 5%, Heineken 330 ml 4%", &["second drink begins there", "semicolon"]),
        ("Lager: 330 ml 5%, wine: 175 ml 13%", &["second colon", "semicolon"]),
        ("330 ml, 3 x 4.5%", &["Write the count first"]),
        ("1 000 ml 5%", &["Write 1000 ml without the space"]), ("1\u{a0}000 ml 5%", &["Write 1000 ml"]), ("10 000 ml 5%", &["Write 10000 ml"]), ("1 000 x 330 ml 5%", &["Write 1000 x 330 ml"]),
        ("3 330 ml 5%", &["write 3 x 330 ml", "write 3330 ml"]), ("3 50 ml 5%", &["write 3 x 50 ml"]), ("4.5 330 ml", &["If it is the strength, write 4.5%"]),
        ("330 ml 5% each", &["\"each\" needs a count", "3 x 330 ml at 5% each"]),
        ("330 ml about 5%", &["Leave out \"about\""]), ("330 ml at approx. 5%", &["Leave out \"approx\""]), ("330 ml ~5%", &["Leave out \"~\""]),
        ("one beer 330 ml 5%", &["\"one\" with digits"]),
    ]);
    assert!(!err("1 000 ml 5%").contains("1 x 000"));
    // The advice, followed. 4 x 568 x 4.5 / 1000 = 10.224 and 2 x 1 unit; 1000 x 5 / 1000 = 5.
    assert_eq!((units("4 UK pints @ 4.5%; 2 x 25ml @ 40%"), units("1000 ml 5%"), units("3 x 330 ml at 5% each")), (12.22, 5.0, 4.95));
}

/// The strengths and sizes are of these products; the units are ml x % / 1000.
#[test]
fn names_with_a_number() {
    for (line, name, units) in [
        ("Heineken 0.0: 330 ml 0%", "Heineken 0.0", 0.0), ("Heineken 0,0: 330 ml 0%", "Heineken 0,0", 0.0), ("1664: 330 ml 5%", "1664", 1.65), ("Kronenbourg 1664: 330 ml 5%", "Kronenbourg 1664", 1.65), ("Jack Daniel's No. 7: 25 ml 40%", "Jack Daniel's No. 7", 1.0),
        ("Old No. 7 Whiskey: 25 ml 40%", "Old No. 7 Whiskey", 1.0), ("Three Floyds: 330 ml 5%", "Three Floyds", 1.65), ("Seven Seas Stout: 330 ml 5%", "Seven Seas Stout", 1.65), ("Four Roses: 2 x 25 ml 40%", "Four Roses", 2.0), ("Half Acre: 330 ml 5%", "Half Acre", 1.65),
    ] {
        let o = ok(line);
        assert_eq!((o.results[0].drinks[0].name.as_deref(), o.results[0].total.uk_units), (Some(name), units), "{line}");
        assert!(o.notes[0].contains("is only shown"), "{line}");
    }
    // A number that looks like a count, size or strength is not hidden in a name.
    for name in [
        "2 pints", "Two pints", "2 Heineken", "3 x Lager", "Lager x3", "Lager 3x", "Lager x 3", "Lager (2)", "Lager, 2", "Lager 2 cans", "Two large beers", "Two pale ales", "Half pint", "Half a pint", "Lager 330 ml", "Lager 330ml", "Lager 12-oz", "Beer 5%", "Rum 80 proof", "Beer 5 percent",
        "6 pack", "Lager six pack", "Dozen lagers", "A couple of beers", "½ lager", "Gin 40°", "Lager 2 UK pints",
    ] {
        assert!(err(&format!("{name}: 330 ml 5%")).contains("has a number in it"), "{name}");
    }
}

#[test]
fn names_without_a_colon() {
    for (line, name, read, units) in [
        ("Guinness 568 ml at 4.2%", "Guinness", "568 ml at 4.2%", 2.39), ("Stella Artois 4.6% 568ml", "Stella Artois", "568 ml at 4.6%", 2.61), ("Guinness - 2 x 568 ml - 4.2%", "Guinness", "2 × 568 ml at 4.2%", 4.77), ("Guinness,568 ml,4.2%", "Guinness", "568 ml at 4.2%", 2.39),
        ("Red Stripe 2 cans of 330 ml 5%", "Red Stripe", "2 × 330 ml at 5%", 3.3), ("St. Peter's ale 500 ml 5%", "St. Peter's ale", "500 ml at 5%", 2.5),
    ] {
        let o = ok(line);
        let row = &o.results[0].drinks[0];
        assert_eq!((row.name.as_deref(), row.read_as.as_str(), row.all.uk_units), (Some(name), read, units), "{line}");
        assert!(o.notes[0].contains("read as the name"), "{line}");
    }
    assert_eq!(read_as("Guinness 2 UK pints 4%"), ["2 × UK pint (568 ml) at 4%"]);
    // Known words keep their meaning, and a number behind the name may belong to it.
    for line in [
        "Guinness large 568 ml 4.2%", "Two Heineken 330 ml 5%", "Twenty Heineken 330 ml 5%", "Heineken six pack 330 ml 5%", "Heinekens and wine 330 ml 5%", "I had 330 ml 5%", "up to 330 ml 5%", "I25 ml 5%", "Guinness330 ml 5%", "Merlot large glass 13%", "Alcohol 330 ml 5%",
        "Heineken 0.0 330 ml 0%", "Kronenbourg 1664 330 ml 5%", "Area 51 lager 330 ml 5%", "Bud 7 pint 5%", "Mini 2 bottles of wine 12%", "Jeroboam 12% bottle of wine", "Doble 40% US shot of gin", "a b c d e f 330 ml 5%",
    ] {
        err(line);
    }
    refused_with(&[
        ("Heineken 0.0 330 ml 0%", &["put a colon behind it: \"Heineken 0.0: 330 ml at 5%\""]), ("Jeroboam 12% bottle of wine", &["about the size", "\"Jeroboam: 750 ml"]), ("Kronenbourg 1664 330 ml 5%", &["Write its unit", "\"Kronenbourg 1664: 330 ml at 5%\""]), ("Area 51 lager 330 ml 5%", &["\"Area: 51 x 330 ml at 5%\"", "\"Area 51: 330 ml at 5%\""]),
    ]);
}
