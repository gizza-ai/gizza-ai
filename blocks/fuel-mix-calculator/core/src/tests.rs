use super::*;

fn calc(ratio: &str, amount: &str, amount_is: &str) -> Outcome {
    calculate(&Input { ratio, amount, amount_is }).unwrap_or_else(|e| panic!("{ratio} {amount} {amount_is}: {e}"))
}

fn error(ratio: &str, amount: &str, amount_is: &str) -> String {
    match calculate(&Input { ratio, amount, amount_is }) {
        Ok(o) => panic!("{ratio} {amount} {amount_is}: {}", o.summary),
        Err(e) => e,
    }
}

fn near(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

// ---- Known answers ----

// MTD Products, "Fuel & Oil" (support.mtdproducts.com/articles/en_US/FAQ/347-1, read 2027-01-02):
// oil for 1 US gallon in oz, for 1 imperial gallon in oz, for 1 liter in mL.
#[test]
fn mtd_chart() {
    for (ratio, us, imperial, ml) in [("32:1", 4.0, 5.0, 31.25), ("40:1", 3.2, 4.0, 25.0), ("50:1", 2.6, 3.2, 20.0)] {
        assert!(near(calc(ratio, "1 US gal", "fuel").oil.us_fl_oz.value, us, 0.05), "{ratio}");
        assert!(near(calc(ratio, "1 imp gal", "fuel").oil.imp_fl_oz.value, imperial, 0.05), "{ratio}");
        assert_eq!(calc(ratio, "1 L", "fuel").oil.ml.value, ml, "{ratio}");
    }
}

// Tohatsu, "Oil & gas mixture ratios" (tohatsu.com/marine/int/tech_info/oil_gas.html, read 2027-01-02):
// 12 L = 240 mL, 25 L = 500 mL, and 6 gallons = 15.36 oz, all at 50:1.
#[test]
fn tohatsu_examples() {
    assert_eq!(calc("50:1", "12 L", "fuel").oil.ml.text, "240");
    assert_eq!(calc("50:1", "25 L", "fuel").oil.ml.text, "500");
    assert_eq!(calc("50:1", "6 US gal", "fuel").oil.us_fl_oz.text, "15.36");
}

// Omni Calculator, table of gas to oil ratios (omnicalculator.com/everyday-life/gas-oil-ratio,
// read 2027-01-02), US gallons and fl oz with one decimal.
#[test]
fn omni_table() {
    let ratios = ["16:1", "24:1", "32:1", "40:1", "50:1"];
    for (gallons, oil) in [
        ("1 US gal", [8.0, 5.3, 4.0, 3.2, 2.6]),
        ("2 US gal", [16.0, 10.7, 8.0, 6.4, 5.1]),
        ("3 US gal", [24.0, 16.0, 12.0, 9.6, 7.7]),
        ("4 US gal", [32.0, 21.3, 16.0, 12.8, 10.2]),
        ("5 US gal", [40.0, 26.7, 20.0, 16.0, 12.8]),
    ] {
        for (ratio, oz) in ratios.iter().zip(oil) {
            assert!(near(calc(ratio, gallons, "fuel").oil.us_fl_oz.value, oz, 0.0501), "{ratio} {gallons}");
        }
    }
}

// NIST SP 811, appendix B.8: gallon (US) 3.785411784 L, fluid ounce (US) 29.5735295625 mL,
// gallon (imperial) 4.54609 L, fluid ounce (imperial) 28.4130625 mL.
#[test]
fn nist_factors() {
    use read::{Country::*, Unit::*};
    assert_eq!((Gal(Us).ml(), FlOz(Us).ml()), (3785.411784, 29.5735295625));
    assert_eq!((Gal(Imperial).ml(), FlOz(Imperial).ml()), (4546.09, 28.4130625));
    let v = calc("50:1", "1 US gal", "fuel").fuel;
    assert_eq!((v.l.text.as_str(), v.ml.text.as_str(), v.us_fl_oz.text.as_str(), v.imp_gal.text.as_str()), ("3.785", "3785", "128", "0.8327"));
}

// 120 mixes from Python's fractions (exact), made by a separate script with the NIST factors:
// ratio|amount|unit|kind|oil mL|fuel mL|oil US fl oz|fuel US gal|oil imp fl oz|fuel imp gal
#[test]
fn python_cases() {
    let mut count = 0;
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split('|').collect();
        let o = calc(&format!("{}:1", f[0]), &format!("{} {}", f[1], f[2]), f[3]);
        for (got, want) in [&o.oil.ml, &o.fuel.ml, &o.oil.us_fl_oz, &o.fuel.us_gal, &o.oil.imp_fl_oz, &o.fuel.imp_gal].into_iter().zip(&f[4..]) {
            let want: f64 = want.parse().unwrap();
            // Shown with at least 4 digits.
            assert!(near(got.value, want, want * 0.000501), "{line}: {} and {want}", got.text);
        }
        count += 1;
    }
    assert_eq!(count, 120);
}

// By hand: 5000 ÷ 51 = 98.039 and 5000 × 50 ÷ 51 = 4901.96. The oil is 1/51 of the mix, not 1/50.
#[test]
fn finished_mix() {
    let o = calc("50:1", "5 L", "mix");
    assert_eq!(o.summary, "For 5 L of finished mix, use 98.04 mL of oil and 4.902 L of fuel (50:1)");
    assert_eq!((o.oil_percent_of_fuel.text.as_str(), o.oil_percent_of_mix.text.as_str()), ("2", "1.961"));
    assert_eq!(o.steps, ["5 L = 5,000 mL", "50 parts of fuel + 1 part of oil = 51 parts", "oil = mix ÷ 51 = 5,000 mL ÷ 51 ≈ 98.04 mL", "fuel = mix − oil ≈ 4,902 mL"]);
    assert_eq!(o.mix.l.text, "5");
}

// ---- Output ----

#[test]
fn summaries() {
    for (ratio, amount, kind, summary) in [
        ("50:1", "1 US gal", "fuel", "Add 2.56 US fl oz (75.71 mL) of oil to 1 US gal of fuel (50:1)"),
        ("40:1", "1 imp gal", "fuel", "Add 4 imp fl oz (113.7 mL) of oil to 1 imp gal of fuel (40:1)"),
        ("25:1", "5 L", "", "Add 200 mL of oil to 5 L of fuel (25:1)"),
        ("50:1", "100 mL", "oil", "100 mL of oil is enough for 5 L of fuel (50:1)"),
        ("50:1", "2.56 US fl oz", "oil", "2.56 US fl oz of oil is enough for 1 US gal (3.785 L) of fuel (50:1)"),
        ("50:1", "10000 L", "fuel", "Add 200 L of oil to 10,000 L of fuel (50:1)"),
        ("200:1", "1 mL", "fuel", "Add 0.005 mL of oil to 1 mL of fuel (200:1)"),
    ] {
        assert_eq!(calc(ratio, amount, kind).summary, summary);
    }
}

#[test]
fn text_report() {
    assert_eq!(
        calc("50:1", "1 US gal", "fuel").report(),
        "Add 2.56 US fl oz (75.71 mL) of oil to 1 US gal of fuel (50:1)

               Oil    Fuel     Mix
L          0.07571   3.785   3.861
mL           75.71   3,785   3,861
US gal        0.02       1    1.02
US fl oz      2.56     128   130.6
imp gal    0.01665  0.8327  0.8493
imp fl oz    2.665   133.2   135.9

Oil is 2% of the fuel and 1.961% of the mix

Steps
- 1 US gal = 128 US fl oz
- oil = fuel ÷ 50 = 128 US fl oz ÷ 50 = 2.56 US fl oz"
    );
}

#[test]
fn percent() {
    let o = calc("2%", "5 L", "fuel");
    assert_eq!((o.ratio.as_str(), o.oil.ml.text.as_str()), ("50:1", "100"));
    assert!(o.notes[0].contains("share of the fuel") && o.notes[0].contains("not 2% of the finished mix"), "{:?}", o.notes);
    let o = calc("3 percent", "5 L", "fuel");
    assert_eq!((o.ratio.as_str(), o.oil.ml.text.as_str(), o.oil_percent_of_fuel.text.as_str()), ("33.33:1", "150", "3"));
    assert_eq!(o.steps, ["ratio = 100 ÷ 3 ≈ 33.33:1", "5 L = 5,000 mL", "oil = fuel ÷ 33.33 = 5,000 mL ÷ 33.33 ≈ 150 mL"]);
    assert_eq!(calc("2,5%", "5 L", "fuel").ratio, "40:1");
    assert_eq!((calc("0.5%", "5 L", "fuel").ratio, calc("12.5%", "5 L", "fuel").ratio), ("200:1".into(), "8:1".into()));
}

// ---- Forms ----

#[test]
fn accepted_ratios() {
    for r in ["50:1", "50 : 1", "50: 1", "50 to 1", "50to1", "50 TO 1", "50.0:1", "50：1", "Ratio: 50:1", "mix ratio: 50:1", "\"50:1\"", "50:1.", "1:50", "1 : 50", "1 to 50", "50", "2%", "2 %", "2.0 percent", "about 50:1"] {
        let o = calc(r, "5 L", "fuel");
        assert_eq!((o.ratio.as_str(), o.oil.ml.value), ("50:1", 100.0), "{r}");
    }
    assert_eq!(calc("33.3:1", "5 L", "fuel").ratio, "33.3:1");
    assert!(calc("8:1", "5 L", "fuel").notes.is_empty() && calc("200:1", "5 L", "fuel").notes.is_empty());
}

#[test]
fn accepted_amounts() {
    for (list, ml) in [
        (&["5 L", "5l", "5 litres", "5 Liter", "5000 ML", "5000cc", "5.0 L", "5-litre", "5 L of petrol", "5 l fuel", "Fuel: 5 L", "Amount: 5 L", "“5 L”", "5 L.", "approx. 5 L", "~5 L", "5 ltr"][..], "5000"),
        (&["2,5 L", "2.5 l", "2,500.0 mL", "2.500,0 mL"], "2500"),
        (&["1 US gal", "1 gal", "1gal", "1 U.S. gallon", "1 gallon (US)", "1 gal US", "1-gallon", "1 gal.", "1 gallon of gas", "128 fl oz", "128 fl. oz.", "128 oz", "128 US fluid ounces", "128floz", "128 fl oz (US)"], "3785"),
        (&["1 imp gal", "1 imp. gal", "1 imperial gallon", "1 UK gallon", "1 gal (UK)", "1 gallon (imperial)", "1 IMP GAL", "160 imp fl oz", "160 UK fl oz", "160 imperial oz"], "4546"),
    ] {
        for a in list {
            assert_eq!(calc("50:1", a, "fuel").fuel.ml.text, ml, "{a}");
        }
    }
    assert_eq!(calc("50:1", "100 mL of oil", "oil").fuel.l.text, "5");
    assert_eq!(calc("50:1", "5 L finished mix", "mix").oil.ml.text, "98.04");
}

// ---- Inputs with two meanings ----

// "gal" and "oz" without a country: US, and the note has the imperial result.
#[test]
fn no_country() {
    let o = calc("50:1", "1 gal", "fuel");
    assert_eq!(o.notes, ["No country was given, so US gallons were used (3.785 L each). For imperial gallons (4.546 L each): Add 3.2 imp fl oz (90.92 mL) of oil to 1 imp gal of fuel (50:1)."]);
    let o = calc("50:1", "2.6 oz", "oil");
    assert!(o.notes[0].contains("For imperial fluid ounces (28.41 mL each): 2.6 imp fl oz of oil is enough for 0.8125 imp gal (3.694 L) of fuel (50:1)"), "{:?}", o.notes);
    assert!(o.notes[1].contains("not the ounce of weight"));
    assert_eq!(calc("50:1", "2.6 US oz", "oil").notes.len(), 1);
    for quiet in ["1 US gal", "1 imp gal", "5 L", "2 US fl oz"] {
        assert!(calc("50:1", quiet, "fuel").notes.is_empty(), "{quiet}");
    }
}

#[test]
fn two_meanings_with_a_note() {
    assert!(calc("1:50", "5 L", "fuel").notes[0].contains("1 part of oil to 50 parts of fuel, the same as 50:1"));
    assert_eq!((calc("13", "5 L", "fuel").ratio, calc("200", "5 L", "fuel").ratio), ("13:1".into(), "200:1".into()));
    assert!(calc("50", "5 L", "fuel").notes[0].contains("50 was read as 50:1"));
    assert!(calc("50:1", "1,500 mL", "fuel").notes[0].contains("If you mean 1.5"));
    assert!(calc("50:1", "1.500 L", "fuel").notes[0].contains("If you mean 1500"));
    // 20,000 L is outside the limits, so there is only one reading.
    assert!(calc("50:1", "20.000 L", "fuel").notes.is_empty());
    assert!(calc("50:1", "about 5 L", "fuel").notes[0].contains("exactly 5 L"));
}

#[test]
fn refused_ratios() {
    for (r, message) in [
        ("", "ratio is missing"),
        ("   ", "ratio is missing"),
        ("ratio:", "no value"),
        // A bare 2 or 10 can be a percentage.
        ("2", "no \":1\" and no \"%\""),
        ("10", "no \":1\" and no \"%\""),
        ("50.1", "no \":1\" and no \"%\""),
        ("12", "no \":1\" and no \"%\""),
        ("201", "no \":1\" and no \"%\""),
        ("501", "no \":1\" and no \"%\""),
        ("0.02", "no \":1\" and no \"%\""),
        ("50:10", "neither side is 1"),
        ("100:2", "neither side is 1"),
        ("7.9:1", "outside the limits, 8:1 to 200:1"),
        ("201:1", "outside the limits, 8:1 to 200:1"),
        ("1:1", "outside the limits"),
        ("0:1", "outside the limits"),
        ("50:0", "neither side is 1"),
        ("0%", "outside the limits, 0.5% to 12.5%"),
        ("98%", "outside the limits, 0.5% to 12.5%"),
        ("50:1 40:1", "could not be read"),
        ("50:1 or 40:1", "could not be read"),
        ("50:1 (2%)", "could not be read"),
        ("2% 50:1", "could not be read"),
        ("50/1", "could not be read"),
        ("1/50", "could not be read"),
        ("50-1", "could not be read"),
        ("-50:1", "could not be read"),
        ("50:1:1", "could not be read"),
        ("5O:1", "could not be read"),
        ("50:1 oil", "could not be read"),
        ("5 0:1", "could not be read"),
        ("1e2:1", "could not be read"),
        ("fünfzig:1", "could not be read"),
        ("٥٠:1", "could not be read"),
        ("%", "could not be read"),
        (":", "could not be read"),
    ] {
        let e = error(r, "5 L", "fuel");
        assert!(e.starts_with("ratio") && e.contains(message), "{r}: {e}");
        assert!(e.contains("50:1"), "{r}: {e}");
    }
}

#[test]
fn refused_amounts() {
    for (a, message) in [
        ("", "amount is missing"),
        ("5", "has no unit. Write 5 L, 5 mL, 5 US gal or 5 imp gal"),
        ("5 L 100 mL", "one volume"),
        ("5 L + 1 L", "one volume"),
        ("5 L, 10 L", "one volume"),
        ("1 gal 16 oz", "one volume"),
        ("1 US gal (3.785 L)", "one volume"),
        ("5-10 L", "one volume"),
        ("1 500 mL", "one volume"),
        ("2000,000 L", "not clear if the comma"),
        ("20,0000 L", "not clear if the comma"),
        ("3,7854 L", "not clear if the comma"),
        ("1/2 gal", "fraction"),
        ("2½ gal", "fraction"),
        ("5 g", "one volume"),
        ("2 lb", "one volume"),
        ("1 quart", "one volume"),
        ("1 pint", "one volume"),
        ("5 US L", "one volume"),
        ("1 US gal UK", "one volume"),
        ("5 L can", "one volume"),
        ("5 L of", "one volume"),
        ("5 O L", "one volume"),
        ("1O L", "one volume"),
        ("1e3 mL", "one volume"),
        ("L", "one volume"),
        ("五 L", "one volume"),
        ("-5 L", "below zero"),
        ("−5 L", "below zero"),
        ("0 L", "above zero"),
        ("0.9 mL", "outside the limits, 1 mL to 10,000 L"),
        ("10001 L", "outside the limits, 1 mL to 10,000 L"),
        ("5 L of oil", "says oil, but amount_is is fuel. Set amount_is to oil"),
        ("Oil: 100 mL", "says oil, but amount_is is fuel"),
        ("5 L of mix", "says mix, but amount_is is fuel"),
    ] {
        let e = error("50:1", a, "fuel");
        assert!(e.starts_with("amount") && e.contains(message), "{a}: {e}");
    }
    assert!(error("50:1", "5 L", "total").contains("fuel, oil and mix"));
    let long = "5".repeat(100_000);
    assert!(error("50:1", &long, "fuel").contains("longer than 100 characters"));
    assert!(error(&"é".repeat(101), "5 L", "fuel").contains("longer than 100 characters"));
}

#[test]
fn missing_fields() {
    let m = |ratio, amount| missing(&Input { ratio, amount, amount_is: "fuel" });
    assert_eq!((m("", ""), m("50:1", ""), m("", "5 L"), m("50:1", "5 L")), (Ok(Some("both")), Ok(Some("amount")), Ok(Some("ratio")), Ok(None)));
    assert!(m("5", "").is_err() && m("", "5").is_err());
}
