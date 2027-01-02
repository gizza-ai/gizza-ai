use super::*;

fn run(recipe: &str, make: &str, starter_hydration: &str, starter_method: &str) -> Result<Outcome, String> {
    calculate(&Input { recipe, make, starter_hydration, starter_method })
}

fn ok(recipe: &str, make: &str) -> Outcome {
    run(recipe, make, "", "").unwrap_or_else(|e| panic!("{recipe:?} {make:?}: {e}"))
}

fn err(recipe: &str, make: &str) -> String {
    match run(recipe, make, "", "") {
        Err(e) => e,
        Ok(o) => panic!("{recipe:?} {make:?} was accepted:\n{}", o.text),
    }
}

fn percents(o: &Outcome) -> Vec<f64> {
    o.ingredients.iter().map(|i| i.percent).collect()
}

fn grams(o: &Outcome) -> Vec<f64> {
    o.ingredients.iter().map(|i| i.grams.expect("grams")).collect()
}

#[track_caller]
fn near(found: &[f64], expected: &[f64], within: f64) {
    assert!(found.len() == expected.len() && found.iter().zip(expected).all(|(a, b)| (a - b).abs() <= within), "{found:?} is not {expected:?}");
}

const LB: f64 = 453.59237;

// ---- Known answers ----

/// King Arthur Baking, "Baker's Percentage" (pro reference), white bread: 50, 33, 1 and 0.6 pounds.
#[test]
fn king_arthur_white_bread() {
    let o = ok("flour 50 pounds\nwater 33 pounds\nsalt 1 pound\nyeast 0.6 pound", "");
    near(&percents(&o), &[100.0, 66.0, 2.0, 1.2], 1e-9);
    assert_eq!(o.true_hydration_percent, 66.0);
}

/// Same page, ciabatta with 50 pounds of flour: 36.5, 0.9 and 0.55 pounds.
#[test]
fn king_arthur_ciabatta() {
    let o = ok("flour 100%\nwater 73%\nsalt 1.8%\nyeast 1.1%", "50 lb flour");
    near(&grams(&o), &[50.0 * LB, 36.5 * LB, 0.9 * LB, 0.55 * LB], 0.01);
}

/// Same page, French bread: 120, 78, 2.4 and 1.5 pounds are 168.25% and 201.9 pounds; for 150 pounds
/// of dough one percent is 150 / 168.25 = 0.8915 pounds (the page then rounds that up to 0.9).
#[test]
fn king_arthur_french_bread() {
    let recipe = "flour 120 lb\nwater 78 lb\nsalt 2.4 lb\nyeast 1.5 lb";
    let o = ok(recipe, "");
    near(&percents(&o), &[100.0, 65.0, 2.0, 1.25], 1e-9);
    assert_eq!(o.dough_percent, 168.25);
    near(&[o.dough_grams.unwrap() / LB], &[201.9], 1e-4);
    let o = ok(recipe, "150 lb");
    near(&[o.ingredients[0].grams.unwrap() / LB / 100.0], &[0.8915], 0.00005);
}

/// Same page, French bread with a poolish of equal weights: 59.44 pounds of flour and 38.64 of water
/// in total, which are 65% water and 2% salt.
#[test]
fn king_arthur_poolish() {
    let recipe = "flour 40.12 lb\nwater 19.32 lb\nsalt 1.19 lb\nyeast 0.72 lb\npoolish 38.64 lb";
    let o = run(recipe, "", "100", "included").unwrap();
    near(&[o.total_flour_grams.unwrap() / LB, o.total_water_grams.unwrap() / LB], &[59.44, 38.64], 1e-4);
    near(&[o.true_hydration_percent, o.ingredients[1].percent, o.ingredients[2].percent], &[65.0, 65.0, 2.0], 0.05);
    // On top: 48% water, 3% salt, 1.8% yeast and 96% poolish.
    near(&percents(&ok(recipe, "")), &[100.0, 48.0, 3.0, 1.8, 96.0], 0.5);
}

/// King Arthur Baking, "Sourdough Baguettes" (pro formula): final dough with 3.663 kg of liquid levain
/// at 100%. The overall formula is 10 kg flour and 73% water, if the small starter of 0.333 kg in the
/// levain is left out, so the levain here is 1.665 + 1.665 kg.
#[test]
fn king_arthur_sourdough_baguettes() {
    let o = run("Sir Galahad flour (flour) 7.335 kg\nhigh extraction flour 1 kg\nwater 5.635 kg\nsalt 0.2 kg\nyeast 0.02 kg\nliquid levain 3.33 kg", "", "", "included").unwrap();
    assert_eq!((o.total_flour_grams, o.total_water_grams, o.true_hydration_percent), (Some(10000.0), Some(7300.0), 73.0));
    near(&percents(&o)[2..5], &[73.0, 2.0, 0.2], 1e-9);
}

/// Wikipedia, "Baker percentage": 10 kg flour, and the sum of 175.8%.
#[test]
fn wikipedia() {
    let o = ok("flour 100%, water 35%, milk 35%, fresh yeast 4%, salt 1.8%", "10 kg flour");
    near(&grams(&o), &[10000.0, 3500.0, 3500.0, 400.0, 180.0], 1e-6);
    assert_eq!((o.dough_percent, o.dough_grams), (175.8, Some(17580.0)));
}

/// Weekend Bakery, "Baker's percentage demystified": 6 loaves of 750 g, 12 of 250 g, and the recipe
/// with two flours. The page rounds one percent to 26.44 and 17.62 g.
#[test]
fn weekend_bakery() {
    let recipe = "flour 100%\nwater 63%\nsalt 1.8%\ndry yeast 1.4%\nbutter 4%";
    near(&grams(&ok(recipe, "6 loaves of 750 g")), &[2644.0, 1666.0, 48.0, 37.0, 106.0], 0.6);
    near(&grams(&ok(recipe, "12 x 250 g")), &[1762.0, 1110.0, 32.0, 25.0, 70.0], 0.9);
    let o = ok("wholewheat flour 50 g\nflour 400 g\nwater 298 g\nsalt 8 g\ndry yeast 6 g", "");
    near(&percents(&o), &[11.0, 89.0, 66.0, 1.77, 1.33], 0.3);
}

/// The Perfect Loaf, "Introduction to baker's percentages": 1800 g with two flours, and with 15% walnuts.
#[test]
fn perfect_loaf() {
    let base = "High protein bread flour (flour) 80%\nWhole wheat flour 20%\nWater 76%\nSalt 1.9%";
    // Its starter of 0.8% is an ingredient there, without a split into flour and water.
    let o = ok(&format!("{base}\nSourdough starter (other) 0.8%"), "1800 g");
    near(&grams(&o), &[805.8, 201.5, 765.5, 19.1, 8.1], 0.1);
    let o = ok(&format!("{base}\nSourdough starter (other) 0.8%\nWalnuts 15%"), "2 x 900 g");
    near(&grams(&o), &[743.4, 185.9, 706.2, 17.7, 7.4, 139.4], 0.1);
}

/// Values given with the order for this tool, calculated again by hand.
#[test]
fn starter_on_top_and_included() {
    let o = ok("1000 g flour\n700 g water\n20 g salt\n200 g starter at 100%", "");
    assert_eq!(percents(&o), [100.0, 70.0, 2.0, 20.0]);
    assert_eq!((o.dough_grams, o.true_hydration_percent, o.hydration_without_starter_percent), (Some(1920.0), 72.73, 70.0));
    assert!(o.text.contains("True hydration, with the starter: 72.7% (800 g water ÷ 1100 g flour)"));

    let o = run("flour 100%\nwater 70%\nsalt 2%\nstarter 20%", "1800 g", "100%", "included").unwrap();
    near(&grams(&o), &[941.9, 627.9, 20.9, 209.3], 0.05);
    near(&[o.total_flour_grams.unwrap()], &[1046.5], 0.05);
    assert_eq!((o.true_hydration_percent, o.dough_grams), (70.0, Some(1800.0)));
    // On top: 1800 / 1.92 = 937.5
    let other = o.other_method.unwrap();
    assert_eq!(other.starter_method, Method::OnTop);
    near(&other.ingredients.iter().map(|i| i.grams.unwrap()).collect::<Vec<_>>(), &[937.5, 656.25, 18.75, 187.5], 1e-9);
}

/// That Sourdough Gal: 500 g flour, 325 g water, 120 g starter, 10 g salt are 65, 24 and 2%; with 375 g
/// of flour 243 (375 x 0.65 = 243.75), 90 and 7 g (7.5).
#[test]
fn scale_to_flour() {
    let recipe = "flour 500 g\nwater 325 g\nstarter 120 g\nsalt 10 g";
    assert_eq!(percents(&ok(recipe, "")), [100.0, 65.0, 24.0, 2.0]);
    let o = ok(recipe, "375 g flour");
    assert_eq!((grams(&o), o.scale_factor), (vec![375.0, 243.75, 90.0, 7.5], Some(0.75)));
}

/// 150 g at 50% is 100 g flour and 50 g water: (300 + 50) / (400 + 100) = 70%.
#[test]
fn stiff_starter() {
    for (line, field) in [("biga 150 g", "50"), ("biga 150 g at 50%", ""), ("150 g biga (50% hydration)", ""), ("50% hydration stiff starter 150 g", "100")] {
        let o = run(&format!("flour 400 g\nwater 300 g\n{line}"), "", field, "").unwrap();
        assert_eq!((o.true_hydration_percent, o.total_flour_grams, o.total_water_grams), (70.0, Some(500.0), Some(350.0)), "{line}");
    }
    assert!(err("flour 400 g\nwater 300 g\nbiga 150 g", "").contains("starter_hydration"));
    assert!(err("flour 400 g\nwater 300 g\nstiff starter 150 g", "").contains("needed"));
}

// ---- Found in review ----

/// King Arthur Baking, "Hydration in bread dough, explained": 400 + 50 + 50 g flour, 375 g water, 11 g salt
/// and 100 g preferment (50 + 50). The page: 425 / 550 = 77%.
const COUNTRY: &str = "All-purpose flour: 400g\nWhole wheat flour: 50g\nRye flour: 50g\nWater: 375g\nSalt: 11g";

fn country(starter: &str) -> Outcome {
    let o = ok(&format!("{COUNTRY}\n{starter}"), "");
    assert_eq!((o.total_water_grams, o.total_flour_grams, o.true_hydration_percent), (Some(425.0), Some(550.0), 77.27), "{starter}");
    o
}

/// The word hydration next to the amount, in every order that has one reading.
#[test]
fn hydration_in_the_line_of_the_starter() {
    for line in [
        "starter 100 g hydration 100%", "100% hydration starter 100 g", "starter 100% hydration 100 g", "starter hydration 100% 100 g", "starter 100 g with a hydration of 100%",
        "starter 100 g at 100% hydration", "starter 100 g at 100% (20%)", "starter 100 g (20%) at 100%", "starter 100 g (hydration 100%)",
    ] {
        country(line);
    }
    // The same dough in percent: 100 g is 20% of 500 g.
    let base = "flour 100%, water 75%, salt 2.2%";
    for line in ["starter 20% hydration 100%", "starter 20% (100% hydration)", "starter 20% at 100%", "100% hydration starter 20%", "starter at 20% (100% hydration)", "starter 20% with hydration 100%", "starter: 20% hydration: 100%"] {
        let o = ok(&format!("{base}, {line}"), "500 g flour");
        assert_eq!((o.ingredients[3].grams, o.ingredients[3].starter_hydration_percent, o.true_hydration_percent), (Some(100.0), Some(100.0), 77.27), "{line}");
    }
}

/// Either number can be the hydration, so nothing is calculated, and the advice gives the wanted dough:
/// (700 + 150) / (1000 + 150) = 73.9%.
#[test]
fn hydration_with_two_readings_is_refused() {
    for line in [
        "starter 30% hydration 100%", "levain 30% hydration 100%", "poolish 40% hydration 100%", "starter 100% hydration 30%", "starter at 30% hydration 100%", "starter 30% hydration (100%)", "starter (100%) hydration 30%",
        "starter 40% hydration 25%", "starter at 30% (100%)", "starter 300 g 30% hydration 100%", "starter 30% hydrated 100%",
    ] {
        let e = err(&format!("flour 100%, water 70%, salt 2%, {line}"), "1000 g flour");
        assert!(e.contains("either percentage can be the hydration") && e.contains("starter 20% at 100%"), "{line}: {e}");
    }
    let o = ok("flour 100%, water 70%, salt 2%, starter 30% at 100%", "1000 g flour");
    assert_eq!((o.ingredients[3].grams, o.dough_grams, o.true_hydration_percent), (Some(300.0), Some(2020.0), 73.91));
}

/// "hydration" on its own line next to water was added to the water.
#[test]
fn hydration_is_not_a_second_water() {
    for (recipe, method, part) in [
        ("flour 100%, water 70%, hydration 70%", "", "counts water twice"),
        ("flour 500 g, water 350 g, hydration 70%", "", "counts water twice"),
        ("flour 100%, water 70%, starter 30%, hydration 100%", "included", "in the line of the starter"),
        ("flour 100%, water 70%, starter 30%, hydration 100%", "on-top", "in the line of the starter"),
        ("flour 1000 g, water 700 g, starter 300 g, 100% hydration", "", "starter 300 g at 100%"),
        ("flour 1000 g, water 700 g, starter 300 g, starter hydration 100%", "", "starter 300 g at 100%"),
        ("flour 1000 g, water 700 g, starter 300 g hydration 100", "", "starter 300 g at 100%"),
    ] {
        let e = run(recipe, "", "", method).unwrap_err();
        assert!(e.contains(part), "{recipe:?}: {e}");
    }
    assert_eq!(run("flour 100%, hydration 70%, starter 20%", "", "", "included").unwrap().true_hydration_percent, 70.0);
}

/// King Arthur's white bread is 66% water, 2% salt and 1.2% yeast. Other numbers next to its weights are wrong.
#[test]
fn stated_percentages_must_agree() {
    let bread = |water: &str, yeast: &str| run(&format!("flour 50 lb\nwater 33 lb ({water})\nsalt 1 lb (2%)\nyeast 0.6 lb ({yeast})"), "", "", "");
    assert!(bread("66%", "1.2%").unwrap().notes.iter().any(|n| n.ends_with("the percentages agree with them.")));
    // 1.2 rounds to 1, and the note gives both.
    assert!(bread("66%", "1%").unwrap().notes.iter().any(|n| n.contains("apart from rounding: yeast is 1.2% (written: 1%)")));
    for (water, yeast) in [("63%", "1.2%"), ("65%", "1.2%"), ("67%", "1.2%"), ("66.2%", "1.2%"), ("69%", "1.2%"), ("66%", "1.3%"), ("66%", "2%")] {
        assert!(bread(water, yeast).unwrap_err().contains("but by weight it is"), "{water} {yeast}");
    }
    for water in ["67%", "72%", "69%", "71%"] {
        assert!(err(&format!("flour 500 g, water 350 g ({water}), salt 10 g"), "").contains("by weight it is 70%"));
    }
    // A round unit is not a wide margin: 0.7 kg is not 0.65 to 0.75 kg.
    assert!(err("flour 1 kg, water 0.7 kg (67%)", "").contains("by weight it is 70%"));
    // The preferment of the country loaf is 100 / 550 = 18.2% of all flour, and all water 77%.
    run(&format!("{COUNTRY} (2%)\nstarter 100 g (18.2%) at 100%"), "", "", "included").unwrap();
    assert!(run(&format!("{COUNTRY} (2%)\nstarter 100 g (20%) at 100%"), "", "", "included").is_err());
}

/// Hydration is all water in the dough (King Arthur, same page), and ice is frozen water.
#[test]
fn products_and_ice() {
    let with = |line: &str| ok(&COUNTRY.replace("Water: 375g", &format!("Water: 325g\n{line}")), "");
    for line in ["ice (water) 50 g", "crushed ice 50 g (water)", "ice water 50 g"] {
        // 375 / 500
        assert_eq!(with(line).true_hydration_percent, 75.0, "{line}");
    }
    assert_eq!(with("ice cream (other) 50 g").true_hydration_percent, 65.0);
    assert!(err("flour 500 g\nice (water) 50 ml", "").contains("only a line with the name water"));
    let role = |name: &str| ok(&format!("flour 500 g\nwater 300 g\n{name} 50 g"), "").ingredients[2].counted_as;
    for name in ["rye bread (other)", "flour tortillas (other)", "Sea Salt", "eggs", "baker's yeast", "poppy seeds", "dried cranberries", "crème fraîche"] {
        assert_eq!(role(name), Role::Other, "{name}");
    }
    for name in ["Bread Flour", "flours", "flour type 550", "flour T65", "00 flour", "dark rye", "flour (sifted)", "flour tortillas (flour)", "all-purpose flour", "King Arthur all-purpose flour (flour)", "semolina"] {
        assert_eq!(role(name), Role::Flour, "{name}");
    }
    for name in ["cold water", "ice-cold water", "water (lukewarm)"] {
        assert_eq!(role(name), Role::Water, "{name}");
    }
    for name in ["sourdough discard", "sourdough starter (active)", "liquid levain", "rye starter", "poolish"] {
        assert_eq!(role(name), Role::Starter, "{name}");
    }
}

/// A liquid starter is flour and water, as in King Arthur's "liquid levain".
#[test]
fn liquid_starter_is_a_starter() {
    let o = country("starter (liquid) 100 g");
    assert_eq!((o.ingredients[5].counted_as, o.ingredients[5].name.as_str()), (Role::Starter, "starter (liquid)"));
    assert!(o.notes.iter().any(|n| n.contains("counted as a liquid starter")));
    country("liquid starter 100 g");
    country("levain 100 g (liquid) at 100%");
}

/// The limit of 1000% is also for percentages that come from weights.
#[test]
fn limit_for_weights() {
    for (recipe, method) in [("flour 10 g, water 700 g", ""), ("flour 0.0000001 g, water 700 g", ""), ("flour 1 kg, water 700 kg", ""), ("flour 10 g, starter 101 g", ""), ("flour 10 g, water 101 g", "included"), ("flour 10 g, water 50 g, starter 20 g, milk 250 g", "included")] {
        let e = run(recipe, "", "", method).unwrap_err();
        assert!(e.contains("limit of 1000% per ingredient"), "{recipe}: {e}");
    }
    assert_eq!(percents(&ok("flour 10 g, water 100 g", "")), [100.0, 1000.0]);
    // 10 + 500 g flour: possible this way, and the other way is left out.
    let o = run("flour 10 g, starter 1000 g", "", "", "included").unwrap();
    assert!(o.other_method.is_none() && o.true_hydration_percent == 98.04);
}

/// 1000 kg is allowed, also if the sum of the scaled parts is a hair more.
#[test]
fn exactly_the_largest_dough() {
    for n in 1..40 {
        let recipe: String = (1..=n).map(|i| format!("milk {i}.37 g\n")).collect();
        assert_eq!(ok(&format!("flour 1000 g\nwater 333.3 g\n{recipe}"), "1000 kg").dough_grams, Some(1_000_000.0));
    }
}

/// King Arthur's poolish dough without the water of the final dough: 59.44 lb flour in total, and the
/// 19.32 lb water of the poolish are 19.32 / 59.44 = 32.5%.
#[test]
fn included_without_a_line_for_water() {
    let recipe = "flour 40.12 lb\nsalt 1.19 lb\npoolish 38.64 lb";
    let o = run(recipe, "", "100", "included").unwrap();
    near(&[o.total_flour_grams.unwrap() / LB, o.total_water_grams.unwrap() / LB, o.true_hydration_percent], &[59.44, 19.32, 32.5], 0.005);
    near(&percents(&o), &[100.0, 2.0, 65.0], 0.015);
    assert_eq!(o.hydration_without_starter_percent, 0.0);
    let on_top = ok(recipe, "");
    assert_eq!(on_top.true_hydration_percent, o.true_hydration_percent);
    assert_eq!(on_top.other_method.unwrap().true_hydration_percent, o.true_hydration_percent);
    run("flour 500 g, starter 500 g, salt 10 g", "1 kg", "", "included").unwrap();
}

/// The country loaf again: of 550 g flour in total, 50 g is in the 100 g of starter (18.18%).
#[test]
fn typed_flour_that_changes_is_said() {
    let recipe = "flour 550 g, water 77.2727%, starter 18.1818%";
    let o = run(recipe, "", "", "included").unwrap();
    near(&grams(&o), &[500.0, 375.0, 100.0], 0.01);
    assert!(o.text.starts_with("For 550 g of flour, with the flour in the starter\n"), "{}", o.text);
    assert!(o.notes.iter().any(|n| n.contains("The 550 g of flour in the recipe was taken as all flour, with the 50 g in the starter, so 500 g is left to add.")), "{:?}", o.notes);
    for o in [ok(recipe, ""), run("flour 550 g, water 70%", "", "", "included").unwrap(), run(recipe, "1 kg", "", "included").unwrap()] {
        assert!(!o.notes.iter().any(|n| n.contains("taken as all flour")));
    }
}

// ---- Input with two meanings ----

#[test]
fn two_meanings_refused() {
    for (recipe, make, part) in [
        ("flour 1.000 g\nwater 700 g", "", "can mean 1 or 1000"),
        ("flour 1,500 kg\nwater 1 kg", "", "can mean 1500 or 1.5"),
        ("flour 2000,000 g\nwater 700 g", "", "cannot be read as one number"),
        ("flour 1 000 g\nwater 700 g", "", "space inside the number"),
        ("flour 1 000\nwater 700", "", "space inside the number"),
        ("1 100 g flour\nwater 700 g", "", "more than one amount"),
        ("flour 100%\nwater 0.7%", "", "not as 0.7"),
        ("flour 100\nwater 0.7", "", "not as 0.7"),
        ("flour 100%\nhydration 70%\nstarter 20%", "", "with or without"),
        ("flour 100%\nwater 70%\nstarter at 20%", "", "amount or the hydration"),
        ("flour 1000 g\nwater 700 g\nstarter 200 g (100%)", "", "For the hydration of a starter, write at 100%"),
        ("flour 1000 g\nwater 70%\nsalt 20 g", "", "mixes weights and percentages"),
        ("flour 90%\nwater 70%", "", "must be 100%"),
        ("flour 500 g\nstarter water 100 g", "", "does not know the name \"starter water\""),
        ("flour 500 g\npizza dough 100 g", "", "pizza dough (starter) for a mix of flour and water"),
        ("flour 500 g\nwater 300 g\ntotal flour 500 g", "", "Leave out totals"),
        ("flour 500\nwater 300\neggs 2", "", "number of eggs"),
        ("flour 500 g\nwater 300 g\n2 eggs", "", "number of eggs"),
        ("flour 500 g\nwatr 300 g", "", "does not know the name \"watr\""),
        ("flower 500 g\nwater 300 g", "", "does not know the name \"flower\""),
        ("flour 500 g\nwater 300", "", "has no unit"),
        ("Ingredient, oz\nflour 50\nwater 30", "", "has no unit"),
        ("flour, water 500 g", "", "has no amount"),
        ("flour 500 g, water", "", "has no amount"),
        ("flour 500-550 g\nwater 300 g", "", "range"),
        ("flour 500 g\nwater 300 g", "6 balls", "weight of one piece"),
        ("flour 500 g\nwater 300 g", "6", "no unit"),
        ("flour 500 g\nwater 300 g", "6 250 g", "not understood"),
        ("flour 500 g\nwater 300 g", "250-280 g", "range"),
        ("flour 20 oz\nwater 13 oz", "1800", "no unit"),
        ("flour 500 g\nwater 300 g", "1.800 g", "can mean"),
        ("flour 500 g\nwater 300 g", "6 x 250 g flour", "not understood"),
    ] {
        let e = err(recipe, make);
        assert!(e.contains(part), "{recipe:?} {make:?}: {e}");
    }
}

#[test]
fn two_meanings_noted() {
    let note = |recipe: &str, make: &str, part: &str| {
        let o = ok(recipe, make);
        assert!(o.notes.iter().any(|n| n.contains(part)) && o.text.contains(part), "{recipe:?}: {:?}", o.notes);
        o
    };
    assert_eq!(grams(&note("flour 1,000 g\nwater 700 g", "", "comma for thousands"))[0], 1000.0);
    assert_eq!(grams(&note("flour 1000 g\nsalt 12,5 g", "", "decimal comma"))[1], 12.5);
    assert_eq!(percents(&note("flour 100\nwater 70", "", "read as percentages")), [100.0, 70.0]);
    assert_eq!(percents(&note("flour 1\nwater 0.7\nsalt 0.02", "", "0.7 is 70%")), [100.0, 70.0, 2.0]);
    assert_eq!(percents(&note("flour 500\nwater 350", "", "read as grams")), [100.0, 70.0]);
    assert_eq!(note("flour 500 g\nwater 350 g", "1700", "read as grams").dough_grams, Some(1700.0));
    assert_eq!(note("flour 500 g\nmilk 350 g", "", "Not counted in the hydration: milk").true_hydration_percent, 0.0);
    assert_eq!(note("flour 500 g\nmilk (liquid) 350 g", "", "with the full weight: milk").true_hydration_percent, 70.0);
    note("flour 100%\nwater 70%\nsalt 0.02%", "", "If you mean 2%");
    note("flour 500 g\nwater 350 ml", "", "1 g per ml");
}

// ---- Forms ----

#[test]
fn forms_of_the_recipe() {
    for text in [
        "flour 1000 g\nwater 700 g\nsalt 20 g",
        "1000 g flour, 700 g water, 20 g salt",
        "1000g of flour; 700g water; 20g salt",
        "- flour: 1 kg\n- water: 0.7 kg\n- salt: 20 g",
        "Ingredient,Weight\nflour,1000 g\nwater,700 g\nsalt,20 g",
        "| Ingredient | Weight (g) |\n|---|---|\n| flour | 1000 |\n| water | 700 |\n| salt | 20 |",
        "flour\t1000 g\t100%\r\nwater\t700 g\t70%\r\nsalt\t20 g\t2%",
        "Recipe: flour 1000 g\nwater, lukewarm, 700 g\nsalt (fine) 20 g.",
        "flour 1000 g\nwater 70%\nsalt 2%",
        "FLOUR 1000 G\nWATER 700 ML\nSALT 20 G",
        "flour – 1000 g\nwater – 700 g\nsalt – 20 g",
    ] {
        let o = ok(text, "");
        assert_eq!((percents(&o), grams(&o)), (vec![100.0, 70.0, 2.0], vec![1000.0, 700.0, 20.0]), "{text:?}");
    }
    let names = |t: &str| ok(t, "").ingredients.iter().map(|i| (i.name.clone(), i.counted_as)).collect::<Vec<_>>();
    assert_eq!(names("00 flour 500 g\nflour type 550 500 g\nT65 flour 1 g\n7-grain flour (flour) 1 g\nwhole wheat 5 g\ndark rye 5 g\nManitoba 5 g").iter().filter(|n| n.1 == Role::Flour).count(), 7);
    assert_eq!(names("Weizenmehl (flour) 500 g\nWasser (liquid) 300 g\ncrème fraîche 10 g\n小麦 (other) 5 g")[2].0, "crème fraîche");
    assert_eq!(grams(&ok("flour 1 lb 4 oz\nwater 12 oz", ""))[0], 566.99);
}

#[test]
fn forms_of_the_size() {
    for make in ["1500 g", "1.5 kg", "6 x 250 g", "6x250g", "6×250 g", "6 balls of 250 g", "6 dough balls of 250 g each", "6 250 g balls", "250 g x 6", "250gx6", "make: 1500 g", "\"1500 g\"", "1500 g of dough", "about 1500 g", "1500 g.", "1,500 g", "6 balls @ 250 g"] {
        assert_eq!(ok("flour 100%\nwater 50%", make).ingredients[0].grams, Some(1000.0), "{make}");
    }
    for make in ["1000 g flour", "flour: 1000 g", "1 kg of flour", "total flour 1000 g"] {
        assert_eq!(ok("flour 100%\nwater 50%", make).dough_grams, Some(1500.0), "{make}");
    }
    for make in ["0 g", "-5 g", "70%", "6 x 250", "2.5 x 250 g", "0 x 250 g", "1001 x 1 g", "1001 kg", "1500 ml", "1500 g bread flour", "two balls of 250 g", "1500 g 6 balls", "6 x 250 g x 2", "x", "1500 foo", "1/2 kg"] {
        err("flour 100%\nwater 50%", make);
    }
}

#[test]
fn refused_with_advice() {
    for (recipe, part) in [
        ("", "no recipe yet"),
        ("water 70 g\nsalt 2 g", "no flour"),
        ("water 70%\nsalt 2%", "no flour"),
        ("2 cups flour\nwater 300 g", "cooking-convert"),
        ("flour 500 g\n1 tbsp sugar", "cooking-convert"),
        ("flour 500 g\n12 fl oz water", "cooking-convert"),
        ("flour 500 g\nmilk 200 ml", "only a line with the name water"),
        ("flour 500 g\nsalt to taste", "has no amount"),
        ("flour 500 g\nsalt 0 g", "amount of 0"),
        ("flour -500 g", "negative"),
        ("1/2 lb flour", "fraction"),
        ("1½ lb flour", "fraction"),
        ("flour 500 g (12% protein)", "not understood"),
        ("flour (500 g", "brackets"),
        ("flour 500 g\nrice flour for dusting 20 g", "flour for dusting"),
        ("flour 500 g 17.6 oz", "more than one amount"),
        ("flour 500 g\nwater 300 g 80%", "says 80%"),
        ("500 g", "no ingredient name"),
        ("flour 2000 kg", "limit of 1000 kg"),
        ("flour 100%\nwater 1001%", "limit"),
    ] {
        let e = err(recipe, "");
        assert!(e.contains(part), "{recipe:?}: {e}");
    }
    let starter = |h: &str, method: &str, recipe: &str| run(recipe, "", h, method).unwrap_err();
    let r = "flour 100%\nwater 70%\nstarter 20%";
    assert!(starter("0.5", "", r).contains("If you mean 50%"));
    assert!(starter("29", "", r).contains("outside 30 to 300"));
    assert!(starter("1:1", "", r).contains("not understood"));
    assert!(starter("", "both", r).contains("on-top or included"));
    assert!(starter("", "included", "flour 100%\nwater 20%\nstarter 50%").contains("already holds 25% water"));
    assert!(starter("", "included", "flour 100%\nstarter 50%").contains("needs a line for water"));
    assert!(err(&"flour 1 g\n".repeat(MAX_ITEMS + 1), "").contains("more than 50"));
    assert!(err(&"é".repeat(MAX_RECIPE + 1), "").contains("longer than 5000"));
    assert!(err(&format!("{} flour 5 g", "é".repeat(61)), "").contains("longer than 60"));
}

#[test]
fn rounding() {
    for (value, text) in [(1046.5, "1047 g"), (9.96, "10 g"), (9.94, "9.9 g"), (7.0, "7 g"), (0.254, "0.25 g"), (0.996, "1 g"), (0.0123, "0.012 g")] {
        assert_eq!(report::grams(value), text);
    }
    for (value, text) in [(72.727, "72.7%"), (168.25, "168.25%"), (1.8181, "1.82%"), (100.0, "100%"), (0.05, "0.05%"), (0.1 + 0.2, "0.3%")] {
        assert_eq!(report::percent(value), text);
    }
}

#[test]
fn ounces_and_pounds() {
    // 1 lb = 453.59237 g, 1 oz = 28.349523125 g: 0.6 lb = 9.6 oz.
    let text = ok("flour 50 lb\nwater 33 lb\nyeast 0.6 lb", "").text;
    assert!(text.contains("22680 g  50.00 lb") && text.contains("272 g    9.6 oz"), "{text}");
}

/// The two ways to count describe the same dough.
#[test]
fn methods_agree_on_weights() {
    let text = "bread flour 800 g\nrye flour 200 g\nwater 700 g\nsalt 20 g\nstarter 200 g\nstiff levain 90 g at 50%";
    let a = ok(text, "");
    let b = run(text, "", "", "included").unwrap();
    assert_eq!((grams(&a), a.true_hydration_percent), (grams(&b), b.true_hydration_percent));
    let back: Vec<String> = b.ingredients.iter().map(|i| format!("{} {}%{}", i.name, i.percent, i.starter_hydration_percent.map_or(String::new(), |h| format!(" at {h}%")))).collect();
    near(&grams(&run(&back.join("\n"), "2010 g", "", "included").unwrap()), &grams(&a), 0.1);
}

// ---- Found in the second review ----

/// Every name that is on no list is refused with its line and the marks. The same names with a mark give the
/// percentages of King Arthur's definition (ingredient / all flour): 350 / 500 = 70%, 10 / 500 = 2%.
#[test]
fn unknown_names_are_refused() {
    for (recipe, name) in [
        ("strong white 450 g, rye 50 g, water 350 g, salt 10 g", "strong white"),
        ("AP 450 g, whole wheat 50 g, water 350 g, salt 10 g", "AP"),
        ("bread fluor 450 g, whole wheat flour 50 g, water 350 g, salt 10 g", "bread fluor"),
        ("Caputo Pizzeria 450 g, semolina 50 g, water 350 g, salt 10 g", "Caputo Pizzeria"),
    ] {
        let e = err(recipe, "");
        for part in [format!("\"{name} 450 g\""), format!("{name} (flour)"), format!("{name} (water)"), format!("{name} (other)")] {
            assert!(e.contains(&part), "{recipe}: {e}");
        }
        let o = ok(&recipe.replace(name, &format!("{name} (flour)")), "");
        assert_eq!((percents(&o), o.dough_percent, o.true_hydration_percent), (vec![90.0, 10.0, 70.0, 2.0], 172.0, 70.0), "{recipe}");
    }
    for name in [
        "watre", "watr", "ice", "crushed ice", "coconut water", "salt water", "rose water", "yeast water", "almond flour", "cornflour", "rye bread", "rye flakes", "flour tortillas", "flour and salt", "sourdough bread", "water kefir",
        "cornmeal", "total", "dough", "flour for dusting", "zout",
    ] {
        let e = err(&format!("flour 500 g, water 350 g, {name} 50 g"), "");
        assert!(e.contains(&format!("does not know the name \"{name}\"")) && e.contains(&format!("{name} (water)")), "{name}: {e}");
    }
}

/// (300 + 50) / 500 = 70%.
#[test]
fn unknown_water_is_refused() {
    let recipe = "bread flour 450 g, whole wheat flour 50 g, watre 300 g, ice 50 g, salt 10 g";
    assert!(err(recipe, "").contains("\"watre 300 g\""));
    assert!(err(&recipe.replace("watre", "water"), "").contains("\"ice 50 g\""));
    let o = ok(&recipe.replace("watre", "water").replace("ice", "ice (water)"), "");
    assert_eq!(o.true_hydration_percent, 70.0);
    assert!(o.notes.iter().any(|n| n == "Counted as water, with the full weight: water and ice."), "{:?}", o.notes);
    // (350 + 100) / (500 + 50) = 81.8%, only with both marks and with both notes.
    let o = ok("flour 500 g, water 350 g, coconut water (water) 100 g, almond flour (flour) 50 g", "");
    assert_eq!(o.true_hydration_percent, 81.82);
    assert!(o.notes.iter().any(|n| n.ends_with("water and coconut water.")) && o.notes.iter().any(|n| n.ends_with("flour and almond flour.")), "{:?}", o.notes);
}

/// 350 / 50 = 700%, 50 / 500 = 10%; 150 and 750 g are the limits for 500 g flour.
#[test]
fn unusual_hydration_is_noted() {
    let unusual = |recipe: &str| ok(recipe, "").notes.into_iter().find(|n| n.contains("is unusual"));
    let note = unusual("strong white (other) 450 g, rye 50 g, water 350 g, salt 10 g").unwrap();
    assert!(note.contains("hydration of 700% ") && note.contains("Counted as flour: rye. Counted as water: water."), "{note}");
    let note = unusual("bread flour 450 g, rye 50 g, watre (other) 300 g, water 50 g").unwrap();
    assert!(note.contains("hydration of 10% ") && note.contains("Counted as flour: bread flour and rye. Counted as water: water."), "{note}");
    assert!(unusual("flour 500 g, milk 300 g").unwrap().contains("hydration of 0% is") );
    assert!(unusual("flour 500 g, milk 300 g").unwrap().contains("Counted as water: no line."));
    for (water, noted) in [(149.0, true), (150.0, false), (750.0, false), (751.0, true)] {
        assert_eq!(unusual(&format!("flour 500 g, water {water} g")).is_some(), noted, "{water}");
    }
    // (5 + 50) / (10 + 50) is 92%.
    assert!(unusual("flour 10 g, starter 100 g, water 5 g").is_none());
    assert!(unusual("flour 100 g, starter 10 g").unwrap().contains("in the starter are counted too"));
}

#[test]
fn temperatures_are_named() {
    for text in ["at 30C", "at 30 °C", "(90°F)", "(30C)", "at 90 F", "30 degrees", "at 30℃"] {
        let e = err(&format!("flour 500 g\nwater 350 g {text}"), "");
        assert!(e.contains("looks like a temperature. Leave temperatures out"), "{text}: {e}");
        assert_eq!(e.contains("cooking-convert"), text.contains("30C"), "{text}: {e}");
    }
    assert!(err("1 c flour, water 200 g", "").contains("cooking-convert"));
}

/// 1000 / 1500, 30 / 1500, and the first worked example of the page.
#[test]
fn several_ingredients_on_one_line() {
    let o = ok("flour 1.5kg water 1kg salt 30g", "");
    assert_eq!((grams(&o), percents(&o)), (vec![1500.0, 1000.0, 30.0], vec![100.0, 66.67, 2.0]));
    for text in ["flour 1000 g | water 700 g | salt 20 g", "1000 g bread flour 700 g cold water 20 g salt", "flour 100% water 70% salt 2%", "| flour | 1000 g | 100% |\n| water | 700 g | 70% |\n| salt | 20 g | 2% |", "flour,1000 g,100%\nwater,700 g,70%\nsalt,20 g,2%"] {
        assert_eq!(percents(&ok(text, "")), [100.0, 70.0, 2.0], "{text}");
    }
    for text in ["flour 500 g water 300 g plus 50 g", "flour 500 g watre 300 g", "flour 500 g water 300 g 50 g salt", "flour 500 water 350 salt 10", "500 g flour 300 g", "flour 500 g 300 g water"] {
        assert!(err(text, "").contains("more than one amount"), "{text}");
    }
    // What is in the starter is not added to the dough.
    for text in ["flour 500 g\nwater 350 g\nstarter 200 g flour 100 g water 100 g", "flour 100%, water 70%, levain 20% water 100%"] {
        assert!(err(text, "").contains("more than one amount"), "{text}");
    }
    assert!(err("flour 500 g water salt 10 g", "").contains("more than one amount"));
    assert!(err("flour 1 g ".repeat(MAX_ITEMS + 1).trim(), "").contains("more than 50"));
}

#[test]
fn titles_are_named() {
    for text in ["My pizza dough: flour 500 g, water 350 g", "My pizza dough: 500 g flour\nwater 350 g"] {
        assert!(err(text, "").contains("\"My pizza dough:\" looks like a title. Leave titles out"), "{text}");
    }
    assert!(err("Here is my recipe\nflour 500 g\nwater 350 g", "").contains("Leave out titles and sentences"));
    assert!(err("Poolish: flour 100 g, water 100 g", "").contains("does not know the name \"Poolish flour\""));
}

#[test]
fn starter_method_in_any_case() {
    for (text, method) in [("Included", Method::Included), (" INCLUDED ", Method::Included), ("On-Top", Method::OnTop)] {
        assert_eq!(run("flour 1000 g, water 700 g, starter 200 g", "", "", text).unwrap().starter_method, Some(method));
    }
}

/// 1000000 / 1.7 = 588235.294...; 1000 / 1.7 = 588.235..., 1500 / 1920 = 0.78125.
#[test]
fn scale_factor_is_not_cut() {
    for (recipe, make, text, factor) in [
        ("flour 1 g, water 0.7 g", "1000 kg", "(recipe × 588235.29)", 588235.294118),
        ("flour 1 g, water 0.7 g", "1 kg", "(recipe × 588.24)", 588.235294118),
        ("flour 1000 g, water 920 g", "1500 g", "(recipe × 0.7813)", 0.78125),
        ("flour 50 g, water 50 g", "1000 g", "(recipe × 10)", 10.0),
    ] {
        let o = ok(recipe, make);
        assert!(o.text.contains(text), "{}", o.text);
        near(&[o.scale_factor.unwrap()], &[factor], 1e-6);
    }
}

/// A name on two lists would get the role of the first.
#[test]
fn lists_hold_every_name_once() {
    let names = role::all_names();
    for (i, name) in names.iter().enumerate() {
        assert!(!names[..i].contains(name), "{name}");
    }
}
