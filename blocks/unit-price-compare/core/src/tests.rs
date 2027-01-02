use super::*;

fn ok(offers: &str) -> Outcome {
    calculate(offers, "", "").unwrap_or_else(|e| panic!("{offers}: {e}"))
}

fn err(offers: &str) -> String {
    match calculate(offers, "", "") {
        Ok(o) => panic!("{offers:?} was accepted: {}", o.text),
        Err(e) => e,
    }
}

/// How one line is read: the offer, without its name.
fn reads(line: &str) -> Ranked {
    let o = ok(&format!("{line}\n1 bar for 9.00"));
    o.groups.into_iter().flat_map(|g| g.offers).find(|o| o.offer == 1).unwrap()
}

fn refused(line: &str, part: &str) {
    let e = err(&format!("{line}\n500 g for 9.00"));
    assert!(e.starts_with("Offer 1 (\"") && e.contains(part), "{line}: {e}");
}

fn prices(o: &Outcome) -> Vec<(usize, usize, f64, f64)> {
    o.groups.iter().flat_map(|g| &g.offers).map(|o| (o.offer, o.rank, o.unit_price, o.best_is_cheaper_by_percent)).collect()
}

/// The values of the order for this tool, calculated again with Python 3 `fractions`:
/// 2.49/5 = 0.498, 3.29/7.5 = 0.43866..., 11.914...% cheaper.
#[test]
fn known_weight() {
    let o = ok("500 g for 2.49\n750 g for 3.29");
    assert_eq!(prices(&o), [(2, 1, 0.4387, 0.0), (1, 2, 0.498, 11.9)]);
    assert_eq!(o.groups[0].per, "100 g");
    assert!(o.text.starts_with("Best price: 750 g for 3.29, 0.4387 per 100 g.\nThat is 11.9% cheaper than 500 g for 2.49, 0.498 per 100 g."), "{}", o.text);
}

/// Python `fractions`: 3.99/12 = 0.3325 and 4.99/16 = 0.311875 per oz, 6.203...%.
#[test]
fn known_ounces() {
    let o = ok("12 oz for $3.99\n1 lb for $4.99");
    assert_eq!(prices(&o), [(2, 1, 0.3119, 0.0), (1, 2, 0.3325, 6.2)]);
    assert_eq!((o.groups[0].per.as_str(), o.currency), ("oz", Some("$")));
}

/// Python `fractions`: 4.50/1.98 = 2.2727... and 2.80/2 = 1.40 per litre, 38.4%.
#[test]
fn known_volume() {
    let o = ok("6 × 330 ml for 4.50\n2 L for 2.80");
    assert_eq!(prices(&o), [(2, 1, 1.4, 0.0), (1, 2, 2.2727, 38.4)]);
    assert_eq!(o.groups[0].per, "litre");
}

/// NIST Handbook 44, Appendix C: 1 lb = 453.59237 g, 1 oz = 28.349523125 g, 1 US fl oz =
/// 29.5735295625 ml, 1 US gallon = 3785.411784 ml, quart 946.352946, pint 473.176473.
/// UK: Weights and Measures Act 1985, Schedule 1: gallon 4.54609 dm³, pint 1/8, fl oz 1/160.
#[test]
fn published_factors() {
    for (line, amount) in [
        ("1 lb for 1", 453.59237), ("1 oz for 1", 28.349523125), ("1 US fl oz for 1", 29.5735295625), ("1 US gal for 1", 3785.411784),
        ("1 US quart for 1", 946.352946), ("1 US pint for 1", 473.176473), ("1 UK gallon for 1", 4546.09), ("1 UK pint for 1", 568.26125),
        ("1 UK fl oz for 1", 28.4130625), ("1 UK quart for 1", 1136.5225),
    ] {
        assert_eq!(reads(line).total_amount, amount, "{line}");
    }
}

/// 250 random lists. Expected values: a Python script with `fractions.Fraction` and factors from
/// the definitions (oz = lb/16, US gallon = 231 cubic inches of 2.54 cm), rounded by `decimal`.
#[test]
fn python_fractions() {
    let mut count = 0;
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let o = calculate(f[0], f[1], f[2]).unwrap_or_else(|e| panic!("{line}: {e}"));
        let expected: Vec<(usize, usize, f64, f64)> = f[3]
            .split(' ')
            .map(|r| {
                let v: Vec<&str> = r.split(':').collect();
                (v[0].parse().unwrap(), v[1].parse().unwrap(), v[2].parse().unwrap(), v[3].parse().unwrap())
            })
            .collect();
        assert_eq!(prices(&o), expected, "{line}");
        count += 1;
    }
    assert_eq!(count, 250);
}

#[test]
fn accepted_forms() {
    for (line, read_as) in [
        ("500 g for 2.49", "500 g for 2.49"), ("2.49 for 500 g", "500 g for 2.49"), ("500 g @ 2.49", "500 g for 2.49"), ("500 g at 2.49", "500 g for 2.49"),
        ("500g - 2.49", "500 g for 2.49"), ("500g-2.49", "500 g for 2.49"), ("500g–2,49", "500 g for 2.49"), ("500 g -2.49", "500 g for 2.49"),
        ("500g 2.49", "500 g for 2.49"), ("2.49 500g", "500 g for 2.49"), ("500g: 2.49", "500 g for 2.49"), ("500 g, 2.49", "500 g for 2.49"), ("500g,2.49", "500 g for 2.49"),
        ("500 g,2,49", "500 g for 2.49"), ("2,49, 500 g", "500 g for 2.49"), ("500 g = 2.49", "500 g for 2.49"), ("500 g | 2.49", "500 g for 2.49"), ("500 g\t2.49", "500 g for 2.49"),
        ("500 G for 2", "500 g for 2.00"), ("1.5kg 6", "1.5 kg for 6.00"), ("0,75 l 3", "0.75 L for 3.00"), ("0,750 L 3", "0.75 L for 3.00"), ("\"500 g for 2.49\"", "500 g for 2.49"), ("500 g for 2.49.", "500 g for 2.49"),
        ("500 g for .99", "500 g for 0.99"), ("70 cl 15", "70 cl for 15.00"), ("12 fl. oz. for 2", "12 US fl oz for 2.00"), ("12 fl oz US 2.00", "12 US fl oz for 2.00"), ("12 fluid ounces for 2", "12 US fl oz for 2.00"),
        ("2 imperial pints for 2", "2 UK pt for 2.00"), ("2 pints UK for 2", "2 UK pt for 2.00"),
        // Multipliers
        ("6 x 330 ml 4.50", "6 × 330 ml for 4.50"), ("6x330ml 4.50", "6 × 330 ml for 4.50"), ("6 * 330ml: 4.50", "6 × 330 ml for 4.50"), ("330 ml x 6 for 4.50", "6 × 330 ml for 4.50"),
        ("6 cans of 330 ml for 4.50", "6 × 330 ml for 4.50"), ("6-pack of 330 ml for 4.50", "6 × 330 ml for 4.50"), ("6 pack 330 ml 4.50", "6 × 330 ml for 4.50"), ("6 x 330 ml cans for 4.50", "6 × 330 ml for 4.50"),
        ("2 x 6 x 330 ml for 9", "2 × 6 × 330 ml for 9.00"), ("2 packs of 500 g for 4", "2 × 500 g for 4.00"), ("12 rolls x 200 sheets for 6", "12 × 200 sheets for 6.00"), ("12 rolls x 3 for 9", "3 × 12 rolls for 9.00"),
        ("500 g, 3 for 5.00", "3 × 500 g for 5.00"), ("500 g 3 for 5", "3 × 500 g for 5.00"), ("3 for 5.00, 500 g", "3 × 500 g for 5.00"), ("3 for 5.00 500 g", "3 × 500 g for 5.00"), ("2 x 500 g, 3 for 5", "3 × 2 × 500 g for 5.00"),
        ("6 x 330 ml, 0.75 each", "6 × 330 ml for 4.50"), ("6 x 330 ml @ 0.75 ea.", "6 × 330 ml for 4.50"),
        // Counts
        ("2 for 5", "2 pieces for 5.00"), ("3 for 5.00", "3 pieces for 5.00"), ("1 for 2", "1 piece for 2.00"), ("12 eggs 3.60", "12 eggs for 3.60"), ("2 dozen eggs for 6", "24 eggs for 6.00"), ("1 dozen for 3", "12 pieces for 3.00"),
        ("100 ct 7.99", "100 pieces for 7.99"), ("1,000 sheets for 5", "1000 sheets for 5.00"), ("6 packs for 5", "6 packs for 5.00"), ("6-pack for 5", "6 pieces for 5.00"), ("0.30 each", "1 piece for 0.30"),
        // Shelf prices
        ("2.49 per kg", "1 kg for 2.49"), ("2.49/kg", "1 kg for 2.49"), ("2.49 / 100 g", "100 g for 2.49"), ("3/lb", "1 lb for 3.00"),
    ] {
        assert_eq!(reads(line).read_as, read_as, "{line}");
    }
}

#[test]
fn currencies() {
    for (line, read_as) in [
        ("500 g for $2.49", "500 g for $2.49"), ("500 g for 2.49$", "500 g for $2.49"), ("$ 2.49 for 500 g", "500 g for $2.49"), ("€2,49 500 g", "500 g for €2.49"), ("500 g 2,49 €", "500 g for €2.49"),
        ("500 g for £2.49", "500 g for £2.49"), ("500 g for 99p", "500 g for £0.99"), ("500 g 99 pence", "500 g for £0.99"), ("500 g for 99¢", "500 g for 0.99"), ("500 g for 99 cents", "500 g for 0.99"), ("500 g for 99c", "500 g for 0.99"),
        ("500 g for 2.49 CHF", "500 g for 2.49 CHF"), ("500 g for CAD 2.49", "500 g for 2.49 CAD"), ("500 g for US$2.49", "500 g for 2.49 USD"), ("500 g for $2.49 USD", "500 g for 2.49 USD"), ("500 g for ¥300", "500 g for ¥300"),
        ("$5 for 2", "2 pieces for $5.00"), ("2/$5", "2 pieces for $5.00"), ("2 for $5", "2 pieces for $5.00"), ("$1.99/lb", "1 lb for $1.99"), ("500 g 3 for $5", "3 × 500 g for $5.00"), ("$2/3 lb", "3 lb for $2.00"),
    ] {
        // The other offer has no sign, and takes that of the first.
        assert_eq!(reads(line).read_as, read_as, "{line}");
    }
    assert!(ok("500 g for $2\n300 g for 99¢").text.contains("300 g for $0.99"));
    assert!(ok("500 g for $2\n300 g for 3").notes.iter().any(|n| n == "Prices without a currency sign were taken as $ too."));
    assert!(err("500 g for $2\n300 g for €2").contains("different currencies ($ and €)"));
    assert!(err("500 g for CAD 2\n300 g for $2\n1 g for USD 2").contains("different currencies"));
    assert!(err("500 g for £2\n300 g for 99¢").contains("does not fit"));
    assert!(err("500 g for 99p\n300 g for $2").contains("different currencies"));
    refused("500 g for $0.99¢", "two different currency signs");
    assert!(ok("500 g for 0.99¢\n300 g for 2").notes.iter().any(|n| n.contains("less than one cent")));
}

/// Inputs with two meanings. The list with the reasons is in the notes for this tool.
#[test]
fn two_meanings_refused() {
    for (line, part) in [
        ("2 500 g", "not clear if 2"), ("1 000 g for 2.49", ""), ("2-5 kg", "not clear if 2"), ("2 - 5 kg", "not clear if 2"), ("1/2 lb", "not clear if 1"), ("1/2 lb for 2", "0.5"),
        ("1,500 kg for 3", "can mean 1500 or 1.5"), ("1.500 g for 3", "can mean 1.500 or 1500"), ("1,500 oz for 3", "can mean 1500 or 1.5"), ("2000,000 g for 3", "typing error"),
        ("6 x 330 ml @ 0.75", "for one or for all"), ("3 @ 5.00", "amount"), ("12 eggs @ 3", "for one or for all"), ("12 eggs for 3 each", "needs a multiplier"), ("3 for 5 each", "each"),
        ("3 pounds for 500 g", "no price"), ("500 g for 99 ct", "no price"), ("1.000 sheets for 5", "whole number"), ("2.49 for 6.5", "whole number"), ("5 gr for 3", "grams or grains"), ("330 ml cans for 4", "how many cans"),
        ("2.49 500", "not clear"), ("500 g for 2.49 per kg", "more"), ("500 g / 2.49", "price first"), ("1,500 g", "no price"),
    ] {
        refused(line, part);
    }
    // With a decimal comma elsewhere, the point can separate thousands.
    assert!(err("500 g for 2,49\n1 kg for 1.299").contains("can mean 1.299 or 1299"));
    assert!(err("500 g for 2,49\n1 kg for 1,299").contains("can mean 1299 or 1.299"));
    for clear in ["1299", "1.2990"] {
        ok(&format!("500 g for 2,49\n1 kg for {clear}"));
    }
}

#[test]
fn two_meanings_noted() {
    for (line, part) in [
        ("1,000 g for 3.29", "If you mean 1.0,"), ("1.500 kg for 3", "If you mean 1500,"), ("1 kg for 1,500", "If you mean 1.5,"), ("12 oz for 3.99", "For a drink"), ("12 fl oz for 2", "read as US ones"), ("1 pint for 2", "read as US ones"),
        ("2 for 5", "counted as pieces"), ("$2.49 for 500", "counted as pieces"), ("6 x 330 ml for 4.50", "all of them together"), ("1.5 lb @ 2.49", "price per lb"), ("500 g @ 2.49", "2.49 per kg"), ("6 pack for 5", "6 packs"),
    ] {
        let o = ok(&format!("{line}\n500 g for 9.00"));
        assert!(o.notes.iter().any(|n| n.contains(part)), "{line}: {:?}", o.notes);
        assert!(o.text.contains(part));
    }
    // Nothing to note
    for line in ["500 g for 2.49", "12 US fl oz for 2", "1 UK pint for 2", "6 x 330 ml, 0.75 each", "1 lb for 2", "3 packs for 2"] {
        let o = ok(&format!("{line}\n{line}"));
        assert!(o.notes.is_empty(), "{line}: {:?}", o.notes);
    }
    // 20% between the pints is too much for a note.
    assert!(err("4 pints for £1.45\n2 L for £1.20").contains("Write \"UK pt\" or \"US pt\""));
    ok("4 UK pt for £1.45\n2 L for £1.20");
}

#[test]
fn refused_lines() {
    for (line, part) in [
        ("500 g", "no price"), ("2.49", "only the number"), ("$2.49", "no amount"), ("banana", "not known"), ("500 m for 2", "\"m\" is not known"), ("500 g for 0", "zero"), ("0 g for 2", "zero"), ("500 g for -2.49", "above zero"), ("-500 g for 2", "above zero"),
        ("-2.49 for 500 g", "above zero"), ("500 g for 2.49 2.99", "more"), ("1 lb 4 oz for 2", "more than one amount"), ("12 oz (340 g) for 2", "brackets"), ("½ lb for 2", "fraction"), ("buy 2 get 1 free 5.00", "not known"), ("5OO g for 2", ""),
        ("Brand A 500 g for 2", "Put a product name in front"), ("500 g for 2.49 vs 750 g for 3.29", "its own line"), ("500 g for 2.49, 750 g for 3.29", "its own line"), ("5 g for 1e3", ""), ("5 g for 1_000", ""), ("5 g for 0x10", ""),
        ("1000001 g for 2", "too large"), ("10001 x 5 g for 2", "too large"), ("1.1234567 g for 2", "decimals"), ("6.5 x 330 ml for 2", "whole number"), ("2 x 2 x 2 x 2 x 2 g for 1", "3 multipliers"), ("0.000001 g for 1", "too small"),
        ("500 g for 99999999999999999999999", "longer than 20"), ("٣ g for 2", ""), ("3 x 4 for 5", "no unit"), ("500 g for for 2", ""), ("for 2.49 500 g", ""), ("🍎 500 g for 2", ""),
    ] {
        refused(line, part);
    }
    assert!(err("").contains("at least 2 offers") && err(" \n ; ").contains("at least 2 offers"));
    assert!(err("500 g for 2").contains("only one offer"));
    assert!(err(&"5 g for 2\n".repeat(21)).contains("There are 21 offers"));
    assert_eq!(ok(&"5 g for 2\n".repeat(20)).groups[0].best.len(), 20);
    assert!(err(&format!("{}\n5 g for 1", "é".repeat(201))).contains("longer than 200"));
    assert!(err(&"é".repeat(5001)).contains("longer than 5000"));
    assert!(calculate("5 g for 1;6 g for 1", "stone", "").unwrap_err().contains("weight_per must be one of"));
}

#[test]
fn names() {
    for (line, name, read_as) in [
        ("Brand A: 500 g for 2.49", "Brand A", "500 g for 2.49"), ("Coca-Cola - 2 L - 1.80", "Coca-Cola", "2 L for 1.80"), ("Coffee, 500 g, 2.49", "Coffee", "500 g for 2.49"), ("Coffee\t500 g\t2.49", "Coffee", "500 g for 2.49"),
        ("7up: 6x330ml 4.50", "7up", "6 × 330 ml for 4.50"), ("Offer 2: 500 g for 2.49", "Offer 2", "500 g for 2.49"), ("Crème brûlée 日本: 500 g 2.49", "Crème brûlée 日本", "500 g for 2.49"), ("Sugar free: 330 ml 1.20", "Sugar free", "330 ml for 1.20"),
        ("Bread, white: 500 g 2.49", "Bread, white", "500 g for 2.49"),
    ] {
        let r = reads(line);
        assert_eq!((r.name.as_deref(), r.read_as.as_str()), (Some(name), read_as), "{line}");
    }
    // Nothing that belongs to the offer may hide in a name.
    for line in [
        "Coke 2 L: 6 x 330 ml 4.50", "Save 20%: 500 g 2.49", "$1 off: 500 g 2.49", "was 3.49, 500 g, 2.49", "3 pasta: 500 g 2.49", "Pasta x3: 500 g 2.49", "3, 500 g, 2.49", "Pasta 3, 500 g, 2.49", "price per kg: 500 g 2.49", "500 g for 2.49, 1 kg for 3", "2 for 5, 500 g, 330 ml",
    ] {
        refused(line, "");
    }
    refused(&format!("{}: 500 g for 2", "n".repeat(41)), "longer than 40");
    refused("Brand A: 500 mm for 2", "\"mm\" is not known");
}

#[test]
fn pasted_lists() {
    let o = ok("Product\tSize\tPrice\nA\t500 g\t2.49\nB\t750 g\t3.29");
    assert_eq!(prices(&o), [(2, 1, 0.4387, 0.0), (1, 2, 0.498, 11.9)]);
    assert!(o.notes[0].contains("taken as a heading"));
    assert!(err("Product,Unit price,Size\nA,2.49,500 g").contains("Offer 1"));
    for list in ["1. 500 g for 2.49\n2. 750 g for 3.29", "1) 500 g 2.49\r\n\r\n2) 750 g 3.29", "- 500 g for 2.49\n- 750 g for 3.29", "• 500 g for 2.49;• 750 g for 3.29", "\u{feff}size,price\n500 g,2.49\n750 g,3.29\n"] {
        assert_eq!(prices(&ok(list)), prices(&o), "{list}");
    }
    assert!(err("2. 500 g for 2\n3. 1 kg for 2").contains("Offer 1"));
}

#[test]
fn kinds_stay_apart() {
    let o = ok("500 g for 2\n500 ml for 1\n5 rolls for 2\n5 for 1\n1 kg for 3");
    assert_eq!(o.groups.iter().map(|g| g.kind).collect::<Vec<_>>(), ["weight", "volume", "pieces", "rolls"]);
    assert_eq!(o.groups[0].best, [5]);
    assert!(o.notes[0].contains("ranked separately"));
    assert!(o.text.contains("Only one offer by volume: 500 ml for 1.00, 2.00 per litre."));
}

#[test]
fn ties_and_close_prices() {
    let o = ok("500 g for 2.50\n1 kg for 5.00\n250 g for 2");
    assert_eq!(prices(&o), [(1, 1, 0.5, 0.0), (2, 1, 0.5, 0.0), (3, 3, 0.8, 37.5)]);
    assert!(o.text.starts_with("Tie: offer 1 (500 g for 2.50) and offer 2 (1 kg for 5.00) cost the same, 0.50 per 100 g.\nThat is 37.5% cheaper than 250 g for 2.00, 0.80 per 100 g."), "{}", o.text);
    // 1 lb is exactly 16 oz, and 1/3 is exactly 2/6.
    assert_eq!(ok("1 lb for 4.99; 16 oz for 4.99").groups[0].best, [1, 2]);
    assert_eq!(ok("3 for 1; 6 for 2").groups[0].best, [1, 2]);
    // Python fractions: 3.333333 and 3.333334 per 100 g differ by 0.00003%.
    let o = ok("100 g for 3.333333; 100 g for 3.333334");
    assert_eq!(prices(&o), [(1, 1, 3.333333, 0.0), (2, 2, 3.333334, 0.00003)]);
    // 1/1000000 of a cent and a million
    let o = ok("1 kg for 1000000\n10000 x 1000000 kg for 0.01");
    assert_eq!(o.groups[0].best, [2]);
    assert!(o.groups[0].offers[1].best_is_cheaper_by_percent < 100.0);
    assert!(o.groups[0].offers[0].unit_price > 0.0);
}

#[test]
fn chosen_basis() {
    for (w, v, per) in [("", "", ["100 g", "litre"]), ("kg", "100ml", ["kg", "100 ml"]), ("oz", "us_fl_oz", ["oz", "US fl oz"]), ("LB", "Litre", ["lb", "litre"])] {
        let o = calculate("500 g for 2\n1 lb for 2\n1 L for 2\n1 UK pt for 2", w, v).unwrap();
        assert_eq!([o.groups[0].per.as_str(), o.groups[1].per.as_str()], per);
    }
    // All in US units
    let o = ok("12 oz for 2\n1 lb for 2\n12 fl oz for 2\n1 US gal for 2");
    assert_eq!([o.groups[0].per.as_str(), o.groups[1].per.as_str()], ["oz", "US fl oz"]);
}

/// The numbers of the text are those of the fields.
#[test]
fn text_and_fields_agree() {
    for list in ["500 g for 2.49\n750 g for 3.29\n2 g for 0.0001", "1000000 kg for 0.01; 1 mg for 1000000", "3 for 0.05; 7 for 0.11"] {
        let o = ok(list);
        for r in &o.groups[0].offers {
            assert_eq!(r.shown_unit_price.parse::<f64>().unwrap(), r.unit_price);
            assert!(r.unit_price > 0.0 && o.text.contains(&format!("{}  {}", r.shown_unit_price, "")), "{list}");
        }
    }
}
