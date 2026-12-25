use super::*;

/// Every portion weight USDA gives for these foods; only one per ingredient is in chart.txt.
const USDA: &str = include_str!("reference/usda_portions.txt");

fn with(input: &str, options: Options) -> Result<Output, String> {
    convert(input, &options)
}

fn one(input: &str) -> Row {
    let mut out = convert(input, &Options::default()).unwrap_or_else(|e| panic!("{input}: {e}"));
    assert_eq!(out.results.len(), 1, "{input}");
    out.results.remove(0)
}

fn in_system(input: &str, system: System) -> Row {
    with(input, Options { system, ..Options::default() }).unwrap().results.remove(0)
}

fn grams(input: &str) -> f64 {
    one(input).grams.unwrap()
}

fn notes(input: &str) -> String {
    convert(input, &Options::default()).unwrap().notes.join("\n")
}

fn error(input: &str) -> String {
    match convert(input, &Options::default()) {
        Ok(o) => panic!("{input} gave {}", o.summary),
        Err(e) => e,
    }
}

fn near(a: f64, b: f64, tolerance: f64, what: &str) {
    assert!((a - b).abs() <= tolerance, "{what}: {a} is not {b}");
}

fn portion(id: &str, measure: &str) -> f64 {
    let row = USDA.lines().map(|l| l.split('|').collect::<Vec<_>>()).find(|f| f[0] == id && f.get(2) == Some(&measure));
    let row = row.unwrap_or_else(|| panic!("no {measure} for {id}"));
    row[3].parse::<f64>().unwrap() / row[1].parse::<f64>().unwrap()
}

/// The chart is a copy of USDA rows, checked against the copy of the CSV rows.
#[test]
fn chart_matches_usda_rows() {
    let chart = &CHART;
    let rows: Vec<&str> = include_str!("chart.txt").lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(chart.ingredients.len(), rows.len());
    assert!(rows.len() > 200);
    for (row, ingredient) in rows.iter().zip(&chart.ingredients) {
        let f: Vec<&str> = row.split('|').collect();
        assert!(USDA.contains(&format!("\n{}|{}|{}|{}\n", f[1], f[3], f[4], f[5])), "{row}");
        assert!((0.02..1.5).contains(&ingredient.grams_per_ml), "{row}");
        for name in std::iter::once(f[0]).chain(f[7].split(',')).chain(f[8].split(',')).filter(|n| !n.is_empty()) {
            let found = one(&format!("1 cup {name}"));
            assert_eq!(found.ingredient.as_deref(), Some(f[0]), "{name}");
        }
    }
}

/// USDA SR Legacy (April 2018), food_portion.csv: spoon, fluid ounce and stick weights that are not in
/// chart.txt. USDA weighs or rounds them on their own, to 0.1 g or 1 g.
#[test]
fn usda_spoons_fluid_ounces_and_sticks() {
    for (input, id, measure, tolerance) in [
        ("1 tbsp butter", "173430", "tbsp", 0.05),
        ("1 stick butter", "173430", "stick", 0.51),
        ("1 tbsp honey", "169640", "tbsp", 0.5),
        ("1 tsp granulated sugar", "169655", "tsp", 0.05),
        ("1 tbsp powdered sugar", "169656", "tbsp unsifted", 0.51),
        ("1 tsp table salt", "173468", "tsp", 0.5),
        ("1 tbsp table salt", "173468", "tbsp", 0.5),
        ("1 tbsp cocoa powder", "169593", "tbsp", 0.05),
        ("1 fl oz whole milk", "171265", "fl oz", 0.05),
        ("1 fl oz water", "174158", "fl oz", 0.05),
        ("1 fl oz sweetened condensed milk", "171275", "fl oz", 0.1),
        ("1 fl oz heavy cream", "170859", "fl oz", 0.0501),
        ("1 fl oz orange juice", "169098", "fl oz", 0.05),
        ("1 tbsp cream cheese", "173418", "tbsp", 0.05),
        ("1 tbsp lard", "171401", "tbsp", 0.05),
        ("1 tsp cider vinegar", "173469", "tsp", 0.5),
        ("1 tbsp maple syrup", "169661", "tbsp", 0.5),
        ("1 tsp active dry yeast", "175043", "tsp", 0.05),
        ("1 tsp ground cinnamon", "171320", "tsp", 0.05),
        ("1 tbsp mayonnaise", "171009", "tbsp", 0.1),
    ] {
        near(grams(input), portion(id, measure), tolerance, input);
        assert!(!include_str!("chart.txt").contains(&format!("|{id}|{measure}|")));
    }
}

/// Weights as published by USDA for one US cup (FoodData Central, SR Legacy), entered by hand.
#[test]
fn usda_cups() {
    for (input, g) in [
        ("1 cup all-purpose flour", 125.0),
        ("1 cup whole wheat flour", 120.0),
        ("1 cup bread flour", 137.0),
        ("1 cup granulated sugar", 200.0),
        ("1 cup packed brown sugar", 220.0),
        ("1 cup powdered sugar", 120.0),
        ("1 cup butter", 227.0),
        ("1 cup honey", 339.0),
        ("1 cup olive oil", 216.0),
        ("1 cup whole milk", 244.0),
        ("1 cup water", 237.0),
    ] {
        near(grams(input), g, 1e-9, input);
    }
    // 2 1/4 x 125
    let row = one("2 1/4 cups all-purpose flour");
    assert_eq!((row.value, row.text.as_deref()), (Some(281.25), Some("281 g")));
}

/// NIST Handbook 44, appendix C (US measures, ounce, pound) and the Weights and Measures Act 1985,
/// schedule 1 (UK pint 568.26125 ml, fluid ounce 1/20 of it).
#[test]
fn legal_unit_sizes() {
    for (input, ml) in [
        ("1 cup", 236.5882),
        ("1 tbsp", 14.78676),
        ("1 tsp", 4.928922),
        ("1 fl oz", 29.57353),
        ("1 pint", 473.1765),
        ("1 quart", 946.3529),
        ("1 gallon", 3785.4118),
        ("1 UK pint", 568.2613),
        ("1 imperial fl oz", 28.4131),
        ("1 imperial gallon", 4546.09),
    ] {
        near(one(&format!("{input} to ml")).value.unwrap(), ml, 6e-5, input);
    }
    near(one("1 oz to g").value.unwrap(), 28.3495, 6e-5, "oz");
    near(one("1 lb to g").value.unwrap(), 453.5924, 6e-5, "lb");
    near(one("1 kg to lb").value.unwrap(), 2.2046, 6e-5, "kg");
}

/// Metric cup 250 ml with a 15 ml tablespoon, Australian tablespoon 20 ml (Standards Australia
/// AS 1325), each against the USDA weight per 236.588 ml.
#[test]
fn cup_and_spoon_systems() {
    let flour_per_ml = 125.0 / 236.588_236_5;
    for (input, system, ml) in [
        ("1 cup all-purpose flour", System::Metric, 250.0),
        ("1 tbsp all-purpose flour", System::Metric, 15.0),
        ("1 tbsp all-purpose flour", System::Australia, 20.0),
        ("1 tsp all-purpose flour", System::Australia, 5.0),
        ("1 cup all-purpose flour", System::Uk, 284.130_625),
        ("1 tbsp all-purpose flour", System::Uk, 15.0),
        ("1 US cup all-purpose flour", System::Uk, 236.588_236_5),
        ("1 metric cup all-purpose flour", System::Us, 250.0),
        ("1 Australian tablespoon all-purpose flour", System::Us, 20.0),
    ] {
        let row = in_system(input, system);
        near(row.milliliters.unwrap(), ml, 1e-4, input);
        near(row.grams.unwrap(), ml * flour_per_ml, 1e-4, input);
    }
    for system in [System::Metric, System::Australia] {
        let e = with("1 pint milk", Options { system, ..Options::default() }).unwrap_err();
        assert!(e.contains("Write \"US pint\" or \"UK pint\""), "{e}");
    }
    assert!(notes("1 UK cup sugar").contains("284 ml"));
}

/// Back from weight: 200 g of sugar is a US cup, 113.5 g of butter a stick (USDA rows above).
#[test]
fn weight_to_volume() {
    for (input, text, spoons) in [
        ("200 g granulated sugar", "1 cup", "1 cup"),
        ("250 g granulated sugar", "1.25 cups", "1 1/4 cups"),
        ("227 g butter to tbsp", "16 tbsp", "1 cup"),
        ("113.5 g butter to sticks", "1 stick", ""),
        ("1 lb butter", "2 cups", "2 cups"),
        ("4.6 g baking powder", "1 tsp", "1 tsp"),
        // 1.6 cups are 76.8 tsp: 1 1/2 cups (72), 1 tbsp (3) and 1.8 tsp.
        ("200 g all-purpose flour", "1.6 cups", "1 1/2 cups + 1 tbsp + 1 3/4 tsp"),
        ("2/3 cup sugar to cups", "0.6667 cup", "2/3 cup"),
    ] {
        let row = one(input);
        assert_eq!(row.text.as_deref(), Some(text), "{input}");
        assert_eq!(row.spoons.as_deref().unwrap_or(""), spoons, "{input}");
    }
    let row = one("5 oz bread flour");
    // 141.7476 / 137
    near(row.value.unwrap(), 1.0347, 1e-4, "5 oz");
}

#[test]
fn spoons_never_miss_by_more_than_said() {
    for system in [System::Us, System::Metric, System::Australia, System::Uk] {
        for i in 1..4000 {
            let ml = f64::from(i) * 0.77;
            let Some(text) = spoons(ml, system) else {
                assert!(ml < system.teaspoon_ml() / 8.0);
                continue;
            };
            let sum: f64 = text
                .trim_start_matches("about ")
                .split(" + ")
                .map(|part| {
                    let (amount, unit) = part.rsplit_once(' ').unwrap();
                    let amount: f64 = amount
                        .split(' ')
                        .map(|n| match n.split_once('/') {
                            Some((a, b)) => a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap(),
                            None => n.parse().unwrap(),
                        })
                        .sum();
                    amount
                        * match unit {
                            "tsp" => system.teaspoon_ml(),
                            "tbsp" => system.tablespoon_ml(),
                            _ => system.cup_ml(),
                        }
                })
                .sum();
            // Half of a quarter teaspoon.
            near(sum, ml, (system.teaspoon_ml() / 8.0 + 1e-5).max(ml * 0.006), &format!("{ml} ml = {text}"));
        }
    }
}

#[test]
fn ways_to_write_an_amount() {
    for (input, g) in [
        ("1½ cups all-purpose flour", 187.5),
        ("1 1⁄2 cups all-purpose flour", 187.5),
        ("1 and 1/2 cups all-purpose flour", 187.5),
        ("1 ½ c. all-purpose flour", 187.5),
        ("½ cup all-purpose flour", 62.5),
        (".5 cup all-purpose flour", 62.5),
        ("half a cup all-purpose flour", 62.5),
        ("a cup of all-purpose flour", 125.0),
        ("3/2 cups all-purpose flour", 187.5),
        ("• 2 cups all‑purpose flour", 250.0),
        ("- 2 cups all-purpose flour", 250.0),
        ("1 cup plus 1 tbsp all-purpose flour", 132.8125),
        ("1 cup 1 tbsp all-purpose flour", 132.8125),
        ("200g all-purpose flour", 200.0),
        ("0.2 kg all-purpose flour", 200.0),
        ("all-purpose flour: 200 g", 200.0),
        ("1 lb 8 oz all-purpose flour", 680.3886),
        ("1\u{a0}cup\tFLOUR, All-Purpose", 125.0),
        ("8-oz all-purpose flour", 226.7962),
        ("1,000,000 mg all-purpose flour", 1000.0),
        ("1,234.5 g all-purpose flour", 1234.5),
        ("1.234,5 g all-purpose flour", 1234.5),
        ("1/2 cup (115 g; 1 stick) butter, cut into cubes", 113.5),
        ("2 cups all-purpose flour to oz", 250.0),
        ("2 cups all-purpose flour in grams?", 250.0),
    ] {
        near(grams(input), g, 1e-4, input);
    }
}

#[test]
fn names() {
    for (input, name) in [
        ("1 cup sugar, brown, packed", "packed brown sugar"),
        ("1 packed cup brown sugar", "packed brown sugar"),
        ("1 cup (packed) brown sugar", "packed brown sugar"),
        ("1 cup butter, unsalted, softened", "butter"),
        ("1 cup butter, at room temperature", "butter"),
        ("1 cup purée of pumpkin (canned)", ""),
        ("1 cup pumpkin purée", "canned pumpkin"),
        ("1 cup confectioners’ sugar", "powdered sugar"),
        ("1 cup half & half", "half-and-half"),
        ("1 cup 2% milk", "reduced-fat milk (2%)"),
        ("1 cup milk (2%)", "reduced-fat milk (2%)"),
        ("1 cup cream of coconut", "cream of coconut (sweetened)"),
        ("1 cup coconut cream", "coconut cream (unsweetened)"),
        ("1 cup finely chopped walnuts", "chopped walnuts"),
    ] {
        match convert(input, &Options::default()) {
            Ok(o) => assert_eq!(o.results[0].ingredient.as_deref(), Some(name), "{input}"),
            Err(e) => assert!(name.is_empty(), "{input}: {e}"),
        }
    }
    assert!(notes("1 cup butter, organic").contains("\"organic\""));
}

/// Inputs with two meanings: refused with a way out, or the reading is in the notes.
#[test]
fn two_readings() {
    for (input, message) in [
        ("1,500 g flour", "could be 1500 or 1.500"),
        ("1 500 g flour", "two numbers next to each other"),
        ("2 14-oz honey", "two numbers next to each other"),
        ("11/2 cups flour", "could be 1 1/2 without the space or 5.5"),
        ("1-2 cups flour", "is a range"),
        ("1 to 2 cups flour", "is a range"),
        ("2 x 400 g honey", "Enter the total amount"),
        ("1 cup cornflour", "cornstarch in the UK and ground corn in the US"),
        ("1 cup rice", "long-grain white rice (cooked)"),
        ("1 cup cream", "heavy cream"),
        ("1 cup walnuts", "walnut halves"),
        ("1 cup powdered sugar, sifted", "before or after sifting"),
        ("1 cup flour, sifted", "enter it without \"sifted\""),
        ("1 cup kosher salt", "depending on the brand"),
        ("200 g 7 oz butter", "has two amounts"),
        ("1 cup 100 g flour", "a weight and a volume"),
        ("1 heaped tbsp sugar", "no fixed size"),
        ("1 cup chocolate milk", "not exact enough"),
    ] {
        let e = error(input);
        assert!(e.contains(message), "{input}: {e}");
    }
    for (input, note) in [
        ("1 cup flour", "\"flour\" was read as all-purpose flour."),
        ("1 cup sugar", "read as granulated sugar"),
        ("1 cup brown sugar", "read as packed brown sugar"),
        ("8 oz milk", "oz was read as weight"),
        ("1 T sugar", "read as tablespoon"),
        ("1 t sugar", "read as teaspoon"),
        ("1-1/2 cups sugar", "read as 1 1/2"),
        ("1,5 cups sugar", "1,5 was read as 1.5"),
        ("1.500 g sugar", "not as 1500"),
        ("1 cup walnuts, chopped", "measured in that state"),
        ("1 cup (120 g) flour", "\"120 g\" in brackets was ignored"),
    ] {
        assert!(notes(input).contains(note), "{input}: {}", notes(input));
    }
    near(grams("1-1/2 cups sugar"), 300.0, 1e-9, "1-1/2");
    near(grams("8 oz milk"), 226.7962, 1e-4, "8 oz");
}

#[test]
fn errors() {
    for (input, message) in [
        ("", "The input is empty"),
        (" \n ", "The input is empty"),
        (" ; ", "No amounts found"),
        ("flour", "no amount with a unit"),
        ("2 eggs", "no unit this converter knows"),
        ("1 cup", "needs an ingredient"),
        ("0 cups flour", "greater than 0"),
        ("-1 cup flour", "greater than 0"),
        ("−1 cup flour", "greater than 0"),
        ("1/0 cup flour", "divides by zero"),
        ("1 3/2 cups flour", "less than 1"),
        ("1/2/3 cup flour", "is not a number"),
        ("1,23,4 g flour", "is not a number"),
        ("1000001 g flour", "at most 1000000"),
        ("99999999999999999999999 g flour", "too long"),
        ("1/99999999999 cup flour", "too long for a fraction"),
        ("1 cup unobtainium", "grams_per_cup"),
        ("1 cup caster sugar", "Similar: granulated sugar"),
        ("1 stick honey", "only known for butter"),
        ("1 cup honey to sticks", "only for butter"),
        ("1 cup 小麦粉", "\"小麦粉\" is not in the ingredient chart"),
        ("é", "no amount"),
    ] {
        let e = error(input);
        assert!(e.contains(message), "{input}: {e}");
    }
}

#[test]
fn own_weight() {
    let own = |input: &str, g: f64, system| {
        with(input, Options { grams_per_cup: Some(g), system, ..Options::default() })
    };
    // King Arthur Baking, Ingredient Weight Chart: 1 cup superfine (castor) sugar is 190 g.
    let row = own("1 1/2 cups caster sugar", 190.0, System::Us).unwrap().results.remove(0);
    assert_eq!((row.value, row.ingredient.as_deref()), (Some(285.0), Some("caster sugar")));
    assert!(row.source.unwrap().starts_with("your value"));
    let row = own("300 g flour", 150.0, System::Metric).unwrap().results.remove(0);
    assert_eq!((row.value, row.milliliters), (Some(2.0), Some(500.0)));
    for g in [0.0, -5.0, 0.99, 1000.1, f64::NAN, f64::INFINITY] {
        assert!(own("1 cup flour", g, System::Us).unwrap_err().contains("from 1 to 1000"));
    }
    assert!(own("1 cup flour, 1 cup sugar", 120.0, System::Us).unwrap_err().contains("one ingredient"));
}

#[test]
fn several_lines() {
    let o = convert("2 cups flour\n1 cup sugar, 1/2 cup butter and 3 tbsp milk\r\n2 eggs", &Options::default()).unwrap();
    assert_eq!(o.summary, "4 of 5 amounts converted; 1 not converted.");
    let g: Vec<Option<f64>> = o.results.iter().map(|r| r.value).collect();
    assert_eq!(g, [Some(250.0), Some(200.0), Some(113.5), Some(45.75), None]);
    assert!(o.results[4].error.as_ref().unwrap().contains("no unit"));
    assert!(o.report().contains("Not converted:\n- \"2 eggs\""));
    let o = convert("1 cup flour plus 2 tbsp", &Options::default()).unwrap();
    assert!(o.results[1].error.as_ref().unwrap().contains("without an ingredient"));
    // The line decides over the option.
    let to = Options { to: Some(Unit::Ounce), ..Options::default() };
    let o = with("1 cup butter\n1 cup butter to g", to).unwrap();
    assert_eq!((o.results[0].unit, o.results[1].unit), (Some("oz"), Some("g")));
}

#[test]
fn limits_and_odd_text() {
    let many = |n: usize| "1 g flour\n".repeat(n);
    assert_eq!(convert(&many(MAX_LINES), &Options::default()).unwrap().results.len(), MAX_LINES);
    assert!(error(&many(MAX_LINES + 1)).contains("at most 200"));
    assert!(error(&"1 g flour,".repeat(900)).contains("at most 200"));
    assert!(error(&"a".repeat(MAX_CHARS + 1)).contains("at most 10000 characters"));
    let _ = convert(&"é".repeat(MAX_CHARS), &Options::default());
    // Pieces that have broken parsers, in every order of three.
    let odd = [
        "1", " ", "½", "⁄", "/", "cup", "é", "😀", "(", ")", ",", "-", ".", "%", "flour", " to ", " and ", "fl", "\u{301}",
        "ß", "İ", "T", "a ", "packed", "US", "+", "0",
    ];
    for a in odd {
        for b in odd {
            for c in odd {
                for text in [format!("{a}{b}{c}"), format!("1 cup {a}{b}{c}"), format!("{a} {b} {c} flour")] {
                    if let Ok(o) = convert(&text, &Options::default()) {
                        assert!(!o.report().contains("NaN"), "{text}");
                    }
                }
            }
        }
    }
}


/// The page lists the whole chart, and its examples are right.
#[test]
fn page_tables() {
    let page = include_str!("../../page/content.md");
    for i in &CHART.ingredients {
        let cup = i.grams_per_ml * US_CUP_ML;
        let row = format!("| {} | {} | {} |", i.name, round(cup + 1e-9, 0), round(cup / 16.0 + 1e-9, 1));
        assert!(page.contains(&row), "{row}");
    }
    let examples = page.split("## Weight of one cup").next().unwrap();
    let mut count = 0;
    for f in examples.lines().filter(|l| l.starts_with("| `")).map(|l| l.split(" | ").collect::<Vec<_>>()) {
        let system = match f[1] {
            "US" => System::Us,
            "Metric" => System::Metric,
            _ => System::Australia,
        };
        let row = in_system(f[0].trim_matches(['|', ' ', '`']), system);
        assert_eq!(row.text.as_deref(), Some(f[2].trim_end_matches(" |")), "{}", f[0]);
        count += 1;
    }
    assert_eq!(count, 6);
}

/// "heavy cream, whipped" is mostly measured before whipping and weighs twice as much then.
#[test]
fn a_state_after_the_comma_is_never_silent() {
    for text in ["1 cup heavy cream, whipped", "1 cup cream, whipped"] {
        assert!(error(text).contains("before or after whipping"), "{text}");
    }
    assert_eq!(grams("1 cup whipped heavy cream").round(), 120.0);
    for text in ["1 cup strawberries, pureed", "1 cup long-grain white rice, cooked", "1 cup quinoa, cooked", "1 cup lentils, cooked", "1 cup couscous, cooked", "1 cup graham crackers, crushed"] {
        assert!(notes(text).contains("measured in that state"), "{text}: {}", notes(text));
    }
    grams("1 cup firmly packed light brown sugar");
}
