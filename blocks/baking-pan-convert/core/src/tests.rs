use super::*;

fn run(from: &str, to: &str, amounts: &str) -> Outcome {
    calculate(&Input { from, to, amounts }).unwrap_or_else(|e| panic!("{from} -> {to}: {e}"))
}
fn fails(from: &str, part: &str) {
    match calculate(&Input { from, to: "9 in round", amounts: "" }) {
        Ok(o) => panic!("{from} was read as {} {}", o.recipe_pan.size, o.recipe_pan.shape),
        Err(e) => assert!(e.contains(part), "{from}: {e}"),
    }
}
/// count, shape, size, depth of the recipe pan
fn reads(from: &str, count: u32, shape: &str, size: &str, depth: Option<&str>) -> Vec<String> {
    let to = if size.ends_with("in") { "9 in round" } else { "23 cm round" };
    let o = run(from, to, "");
    let p = &o.recipe_pan;
    assert_eq!((p.count, p.shape, p.size.as_str(), p.depth.as_deref()), (count, shape, size, depth), "{from}");
    o.notes
}
fn line(text: &str, factor: f64) -> Line {
    amounts::scale(text, factor).unwrap().remove(0).unwrap()
}
/// Unchanged, with a reason that contains `part`
fn unchanged(text: &str, part: &str) {
    let l = line(text, 2.0);
    assert!(!l.scaled && l.output == text, "{text} -> {}", l.output);
    assert!(l.note.as_deref().unwrap().contains(part), "{text}: {:?}", l.note);
}

/// The sure values of the order for this tool (checked with Python: pi * d * d / 4).
#[test]
fn sure_values() {
    for (from, to, factor) in [
        ("9 in round", "8 in square", 1.0060),
        ("8 in round", "10 in round", 1.5625),
        ("9 x 13 in", "8 x 8 in", 0.54701),
        ("9 x 13 in", "two 9 in rounds", 1.0875),
        ("20 cm round", "23 cm round", 1.3225),
    ] {
        let o = run(from, to, "");
        assert_eq!((o.factor, o.factor_by), (factor, "area"), "{from} -> {to}");
    }
    let o = run("9 in round", "8 in square", "");
    assert_eq!((o.recipe_pan.area_sq_in, o.your_pan.area_sq_in, o.use_as_is), (63.62, 64.0, true));
}

/// Worked examples on https://www.omnicalculator.com/food/cake-pans (read 2027-01-02):
/// 6 x 2 in round to 7 x 11 x 2 in gives 2.72; 7 in to 9 in round 1.65 (38.5 and 63.6 sq in);
/// a 6.35 in pan is half of a 9 in pan.
#[test]
fn omni_examples() {
    let o = run("6x2 in round", "7x11x2 in", "");
    assert_eq!((o.factor_by, format!("{:.2}", o.factor)), ("volume", "2.72".into()));
    let o = run("7 in round", "9 in round", "");
    assert_eq!((format!("{:.2}", o.factor), format!("{:.1}", o.recipe_pan.area_sq_in), format!("{:.1}", o.your_pan.area_sq_in)), ("1.65".into(), "38.5".into(), "63.6".into()));
    // They round the diameter: (6.35 / 9)^2 = 0.4978.
    assert_eq!(format!("{:.2}", run("9 in round", "6.35 in round", "").factor), "0.50");
}

/// 600 random pairs of pans from a separate Python script with 50 digits (mpmath, Decimal):
/// recipe pan, your pan, area in sq in, area in cm², factor, an amount and its new value.
#[test]
fn python_cases() {
    let mut n = 0;
    for case in include_str!("python_cases.txt").lines() {
        let c: Vec<&str> = case.split('|').collect();
        let o = run(c[0], c[1], &format!("{} eggs", c[5]));
        let want = |i: usize| c[i].parse::<f64>().unwrap();
        assert_eq!((o.recipe_pan.area_sq_in, o.your_pan.area_sq_cm, o.factor), (want(2), want(3), want(4)), "{case}");
        assert_eq!(o.amounts[0].output, format!("{} eggs", c[6]), "{case}");
        n += 1;
    }
    assert_eq!(n, 600);
}

/// 9 x 13 x 2 = 234 cu in and 8 x 8 x 2 = 128; 8 x 8 x 3 = 192. 1 cu in = 16.387064 ml (exact).
#[test]
fn depths() {
    let o = run("9x13x2 in", "8x8 in, 3 in deep", "");
    assert_eq!((o.factor, o.area_factor, o.volume_factor), (0.82051, 0.54701, Some(0.82051)));
    assert_eq!((o.recipe_pan.volume_cu_in, o.recipe_pan.volume_ml), (Some(234.0), Some(3835.0)));
    assert!(o.notes.iter().any(|n| n.contains("1.5 times as deep")));
    let o = run("9x13x2 in", "8x8 in", "");
    assert_eq!((o.factor, o.volume_factor), (0.54701, None));
    assert!(o.notes.iter().any(|n| n.contains("Only one pan has a depth")));
    assert!(run("9x13x2 in", "8x8x2 in", "").notes.iter().any(|n| n.contains("equally deep")));
}

#[test]
fn ways_to_write_a_pan() {
    for text in ["9x13 in", "9 x 13 in", "9X13in", "9×13 inch", "9 by 13 inches", "9\" x 13\"", "9″×13″", "9-by-13-inch pan", "9 in x 13 in", "9 * 13 in", "9 in. x 13 in. baking dish", "\"9x13 in\"", "Recipe pan: 9x13 in.", "9 x 13 IN rectangular", "one 9x13 in pan", "1 9x13 in pan", "9''x13''"] {
        reads(text, 1, "rectangular", "9 × 13 in", None);
    }
    for text in ["two 9 in rounds", "two 9-inch round cake pans", "2 9-inch round pans", "2 round 9-inch pans", "two x 9 in round", "2 pans of 9 in round", "Two 9\" round layers"] {
        reads(text, 2, "round", "9 in", None);
    }
    for text in ["23cm round", "23 cm round", "round 23 cm", "23 cm diameter", "Ø 23 cm", "ø23cm", "23 CM Round tin", "23,0 cm round"] {
        reads(text, 1, "round", "23 cm", None);
    }
    for text in ["8 in square", "8x8 in", "8 x 8 in square", "8-inch square pan", "8 inch sq"] {
        reads(text, 1, "square", "8 × 8 in", None);
    }
    for text in ["8 1/2 x 11 in", "8½ x 11 in", "8.5x11 in", "8 ½ × 11\""] {
        reads(text, 1, "rectangular", "8.5 × 11 in", None);
    }
    for text in ["9 in round, 2 in deep", "9 in round 2 in deep", "9\" x 2\" round", "9 in round, depth 2 in", "9 in round, depth: 2 in", "9 in round; height 2\"", "2 in deep, 9 in round"] {
        reads(text, 1, "round", "9 in", Some("2 in"));
    }
    reads("9x13x2 in deep", 1, "rectangular", "9 × 13 in", Some("2 in"));
    reads("two 9x13x2-inch pans", 2, "rectangular", "9 × 13 in", Some("2 in"));
    reads("2 1/2 in round", 1, "round", "2.5 in", None);
    reads("2 8 1/2 in rounds", 2, "round", "8.5 in", None);
    reads("230 mm round", 1, "round", "230 mm", None);
    reads("9 in round, 5 cm deep", 1, "round", "9 in", Some("5 cm"));
    reads("twelve 4 in rounds", 12, "round", "4 in", None);
    assert!(reads("9 in springform", 1, "round", "9 in", None)[0].contains("springform pan was taken as round"));
    assert!(reads("about 9 in round", 1, "round", "9 in", None)[0].contains("left out"));
}

/// Inputs that a person could mean in two ways, settled with a note.
#[test]
fn two_meanings_noted() {
    let note = |text: &str, part: &str, notes: Vec<String>| assert!(notes.iter().any(|n| n.contains(part)), "{text}: {notes:?}");
    note("9x13", "read as inches", reads("9x13", 1, "rectangular", "9 × 13 in", None));
    note("19", "For cm, write 19 cm", reads("19 round", 1, "round", "19 in", None));
    note("9x2", "9 across and 2 deep", reads("9x2 in round", 1, "round", "9 in", Some("2 in")));
    note("2x9", "two pans", reads("2 x 9 in round", 2, "round", "9 in", None));
    note("2x8", "two pans", reads("2 x 8 in square", 2, "square", "8 × 8 in", None));
    note("23,5", "decimal comma", reads("23,5 cm round", 1, "round", "23.5 cm", None));
    note("depth", "depth has no unit", reads("23 cm round, 5 deep", 1, "round", "23 cm", Some("5 cm")));
    // 20 x 5 cm cannot be 20 pans.
    reads("20 x 5 cm round", 1, "round", "20 cm", Some("5 cm"));
}

/// Inputs that a person could mean in two ways, refused with advice.
#[test]
fn two_meanings_refused() {
    fails("20 round", "20 cm or 20 in");
    fails("23", "round or square");
    fails("20x30", "in cm or inches");
    fails("9 in", "round or square");
    fails("23 cm", "23 cm round or 23 cm square");
    fails("9 in rounds", "how many pans");
    fails("9x13 in pans", "how many pans");
    fails("2 x 9 in", "a depth or a number");
    fails("9 x 2 in", "a depth or a number");
    fails("2 x 9 x 13 in", "not clear which number");
    fails("9 in round x 2", "goes in front");
    fails("6 x 4 in round", "six round pans or one pan");
    fails("12 x 7 cm round", "twelve round pans or one pan");
    fails("8 8 in square", "numbers are unclear");
    fails("9,13 in", "unclear");
    fails("1,500 mm round", "can mean");
    fails("64 square inches", "an area");
    fails("8 square in", "an area");
    fails("8-9 in round", "dash");
    fails("9 in (23 cm) round", "without the part in brackets");
    fails("9 in 23 cm round", "more than one size");
    fails("9 in round, 2 in", "more than one size");
    fails("9 round, 5 cm deep", "in cm or inches");
    // The other pan is in cm, and this one has no unit.
    let e = calculate(&Input { from: "20 cm round", to: "15 round", amounts: "" }).unwrap_err();
    assert!(e.starts_with("Your pan: is 15 in cm or inches?"), "{e}");
}

#[test]
fn wrong_pans() {
    fails("", "enter the shape and size");
    fails("  ", "enter the shape and size");
    fails("bundt", "not covered");
    fails("9x5 in loaf", "straight sides");
    fails("9 in pie", "not covered");
    fails("half sheet", "13x18 in");
    fails("9 in radius", "twice the radius");
    fails("round", "size is missing");
    fails("9x13 in square", "two different sides");
    fails("9x13 in round", "one size");
    fails("9 in rectangular", "two sides");
    fails("9 in x 23 cm", "two units");
    fails("9 in round square", "two shapes");
    fails("9 in round and 8 in round", "one size of pan");
    fails("9x13 into 8x8", "other field");
    fails("9 x", "next side");
    fails("x 9", "between two sizes");
    fails("9 in round deep", "how deep");
    fails("0 in round", "above 0");
    fails("-9 in round", "cannot be negative");
    fails("9 x -13 in", "cannot be negative");
    fails("9 in round, -2 in deep", "cannot be negative");
    fails("1/2 sheet", "13x18 in");
    fails("3, 9 in round", "more than one size");
    fails("41 in round", "1 to 40 in");
    fails("2.5 cm round", "2.54 to 101.6 cm");
    fails("9 in round, 7 in deep", "0.5 to 6 in");
    fails("9 in round 2 in deep 3 in deep", "two depths");
    fails("9x13x2x3 in", "too many numbers");
    fails("kuchen 23 cm ründ", "not understood");
    fails("9 ft round", "inches or cm");
    fails("9in²", "not its area");
    fails("1/2/3 in round", "not a fraction");
    fails(&"9".repeat(101), "longer than 100");
    fails(&"é".repeat(100), "not understood");
    reads("40 in round", 1, "round", "40 in", None);
    reads("2.54 cm round, 1.27 cm deep", 1, "round", "2.54 cm", Some("1.27 cm"));
    reads("101.6 cm round, 15.24 cm deep", 1, "round", "101.6 cm", Some("15.24 cm"));
}

/// The advice in the errors works when it is followed.
#[test]
fn advice_works() {
    for text in ["9x13 in", "9 in round", "20 cm square", "two 9 in rounds", "9 x 13 in, 2 in deep", "two 9 x 13 in pans, 2 in deep", "two 9 in rounds, 2 in deep", "two 8 in squares, 2 in deep", "4 x 14 in rectangular", "9 x 5 in rectangular", "13x18 in",
        "six 4 in rounds", "6 in round, 4 in deep", "six 4 in squares", "eight 8 in rounds", "9 in square", "8 1/2 in round"] {
        run(text, "9 in round", "");
    }
}

/// Factor 9 x 13 to two 9 in rounds = 1.087546 (Python); 2 x 1.087546 = 2.17, 1.5 x = 1.63.
#[test]
fn list_of_amounts() {
    let o = run("9x13 in", "two 9 in rounds", "For the batter:\n1 1/2 cups (190 g) flour\n\n2 eggs\n250 g butter\npinch of salt\n");
    let text = o.text.split("Amounts × 1.0875:\n").nth(1).unwrap().split("\n\nNotes:").next().unwrap();
    assert_eq!(text, "For the batter:  [not scaled: no number at the start]\n1.63 cups (about 1 5/8) (190 g) flour  [the number in brackets is unchanged]\n\n2.17 eggs\n272 g butter\npinch of salt  [not scaled: no number at the start]");
    assert_eq!((o.amounts.len(), o.amounts.iter().filter(|l| l.scaled).count()), (5, 3));
    assert!(o.notes.iter().any(|n| n.starts_with("Not scaled: 2 of 5 lines")) && o.notes.iter().any(|n| n.starts_with("Eggs are not rounded")));
    // No notes about eggs or lines if they do not apply.
    let o = run("9x13 in", "two 9 in rounds", "200 g egg whites\n1 eggplant");
    assert!(!o.notes.iter().any(|n| n.contains("Eggs") || n.contains("lines")));
}

/// By hand: twice the amount.
#[test]
fn scaled_lines() {
    for (text, want) in [
        ("2 cups flour", "4 cups flour"), ("½ tsp salt", "1 tsp salt"), ("1½ cups milk", "3 cups milk"), ("1 ½ cups milk", "3 cups milk"), ("0.75 cup oil", "1.5 cup (1 1/2) oil"), ("1⁄2 cup oil", "1 cup oil"),
        ("200g sugar", "400g sugar"), ("- 2 eggs", "- 4 eggs"), ("• 2 eggs", "• 4 eggs"), ("☐ 2 eggs", "☐ 4 eggs"), ("[ ] 2 eggs", "[ ] 4 eggs"), ("2 x 400 g tins tomatoes", "4 x 400 g tins tomatoes"), ("2x400g tins", "4x400g tins"),
        ("3", "6"), ("2 tbsp. oil", "4 tbsp. oil"), ("1 cup 2% milk", "2 cup 2% milk"), ("500 g T55 flour", "1000 g T55 flour"), ("500 g type 00 flour", "1000 g type 00 flour"),
        ("1 apple, cut into 1/2-inch pieces", "2 apple, cut into 1/2-inch pieces"), ("1 tbsp butter, plus extra for the pan", "2 tbsp butter, plus extra for the pan"), ("2 c flour", "4 c flour"), ("200 g,flour", "400 g,flour"),
        ("3 Äpfel – geschält", "6 Äpfel – geschält"), ("1\u{a0}cup\tcrème fraîche", "2\u{a0}cup\tcrème fraîche"), ("1,500.25 g rice", "3001 g rice"), ("1 pinch of salt and pepper", "2 pinch of salt and pepper"),
    ] {
        let l = line(text, 2.0);
        assert!(l.scaled, "{text}: {:?}", l.note);
        assert_eq!(l.output, want);
    }
    assert_eq!(line("1,5 dl cream", 2.0).note.unwrap(), "1,5 was read as 1.5");
    assert_eq!(line("1 (14 oz) can", 2.0).note.unwrap(), "the number in brackets is unchanged");
    // A half goes up, although 2 x 1.5625 = 3.125 is close to noise.
    assert_eq!(line("2 eggs", 1.5625).output, "3.13 eggs");
}

/// Lines where the first number alone is not the whole amount, or no amount.
#[test]
fn lines_that_stay() {
    for (text, part) in [
        ("1-2 cups milk", "range"), ("1 – 2 cups milk", "range"), ("2 to 3 apples", "range"), ("1 or 2 apples", "range"), ("1 lb 4 oz beef", "second"), ("1 cup plus 2 tbsp flour", "second"), ("1 cup + 2 tbsp flour", "second"), ("1 cup minus one tbsp", "second"),
        ("2 and a half cups", "second"), ("2 and 1/2 cups", "second"), ("2 cups flour, 3 eggs", "second"), ("1 400g can tomatoes", "second"), ("2\t200\tg", "second"), ("1 cup / 240 ml milk", "second"),
        ("1,500 g flour", "can mean 1500 or 1.5"), ("1.500 g flour", "can mean 1.5 or 1500"), ("11/2 cups flour", "1 1/2"), ("1/0 cup", "not a fraction"), ("1/2/2027", "not a fraction"), ("1 / 2 cup", "unclear"), ("1'500 g", "a size"),
        ("350 F oven", "temperature"), ("350°F", "temperature"), ("180 C", "temperature"), ("30 minutes", "time"), ("9 in round pan", "a size"), ("9\" pan", "a size"), ("9x13 pan", "second"), ("70% chocolate", "percentage"),
        ("1. Preheat the oven", "list or step"), ("2) 3 eggs", "list or step"), ("-2 cups", "minus"), ("0 g sugar", "above 0"), ("00 flour", "starts with a zero"), ("1O g yeast", "not a known unit"), ("2eggs", "not a known unit"),
        ("flour 200 g", "not at the start"), ("about 2 cups", "not at the start"), ("flour,200 g", "not at the start"), ("Amount,Ingredient", "no number"), ("two eggs", "no number"), ("salt", "no number"), ("2000,000 g", "without the comma"), ("2.5 1/2 cups", "unclear"), ("1 3/2 cups", "unclear"),
    ] {
        unchanged(text, part);
    }
}

#[test]
fn limits() {
    let calc = |amounts: &str| calculate(&Input { from: "9x13 in", to: "8x8 in", amounts });
    assert!(calc(&"1 g\n".repeat(200)).is_ok());
    assert!(calc(&"1 g\n".repeat(201)).unwrap_err().contains("more than 200 lines"));
    assert!(calc(&"é".repeat(20_000)).is_ok());
    assert!(calc(&"é".repeat(20_001)).unwrap_err().contains("20000 characters"));
    assert_eq!(line("1000000 g", 0.5).output, "500000 g");
    unchanged("1000001 g", "above 1000000");
}

#[test]
fn factor_as_fraction() {
    for (value, want) in [(1.5625, "1 1/2"), (1.3225, "1 1/3"), (0.547, "1/2"), (0.667, "2/3"), (2.0, "2"), (1.99, "2"), (0.13, "1/8"), (2.72, "2 3/4")] {
        assert_eq!(number::handy(value).unwrap().0, want);
    }
    assert!(number::handy(0.05).is_none() && number::handy(25.0).is_none());
}

#[test]
fn whole_text() {
    assert_eq!(
        run("8 in round", "10 in round", "").text,
        "Multiply by 1.5625\nAbout 1 1/2, which is 4% less.\n\nRecipe pan: 8 in round (diameter)\n  Area: 50.27 sq in (324.3 cm²)\nYour pan: 10 in round (diameter)\n  Area: 78.54 sq in (506.7 cm²)\nFactor by area: 78.54 ÷ 50.27 sq in = 1.5625\n\nNotes:\n- Scaled by area, so the batter is as deep as before. Check that your pan is deep enough.\n- The baking time is not calculated. Start checking early, as it can change with the pan."
    );
    assert!(run("9 in round", "8 in square", "").text.starts_with("Use the recipe as it is\nThe exact factor is 1.006 (0.6% more)."));
    assert!(run("9 in round", "9 in round", "").text.starts_with("Use the recipe as it is\nBoth are the same size"));
}
