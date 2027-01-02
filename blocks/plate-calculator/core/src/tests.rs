use super::*;

fn run(target: &str, bar: &str, collars: &str, plates: &str) -> Result<Outcome, String> {
    calculate(&Input { target, bar, collars, plates, ..Input::default() })
}

fn loaded(loaded: &str, bar: &str, collars: &str) -> Result<Outcome, String> {
    calculate(&Input { loaded, bar, collars, ..Input::default() })
}

fn row(load: &Load) -> String {
    let all: Vec<String> = load.each_side.iter().flat_map(|s| vec![s.weight.to_string(); s.count as usize]).collect();
    if all.is_empty() { "0".into() } else { all.join("+") }
}

/// The exact loading, or "below / above".
fn answer(target: &str, bar: &str, collars: &str, plates: &str) -> String {
    let o = run(target, bar, collars, plates).unwrap_or_else(|e| panic!("{target} {bar} {collars} {plates}: {e}"));
    match &o.load {
        Some(l) => row(l),
        None => format!("{} / {}", o.nearest_below.as_ref().map_or("-".into(), row), o.nearest_above.as_ref().map_or("-".into(), row)),
    }
}

/// From the order for this tool, and by hand: (100 - 20) / 2 = 40 = 25 + 15.
#[test]
fn sure_values() {
    assert_eq!(answer("100 kg", "20 kg", "", ""), "25+15");
    assert_eq!(answer("140 kg", "20 kg", "", ""), "25+25+10");
    assert_eq!(answer("102.5 kg", "20 kg", "", ""), "25+15+1.25");
    assert_eq!(answer("225 lb", "45 lb", "", ""), "45+45");
    assert_eq!(answer("185 lb", "45 lb", "", ""), "45+25");
    // IWF: competition collars weigh 2.5 kg each.
    assert_eq!(answer("100 kg", "20 kg", "2.5 kg", ""), "25+10+2.5");
    let o = run("101 kg", "", "", "").unwrap();
    let (below, above) = (o.nearest_below.unwrap(), o.nearest_above.unwrap());
    assert_eq!((below.total_kg, above.total_kg), (100.0, 102.5));
    assert_eq!((below.difference, above.difference), (Some(-1.0), Some(1.5)));
    assert_eq!(o.target_possible, Some(false));
}

/// Table "45 lb bar" of strongermobileapp.com/tools/barbell-weight-calculator (read 2 January 2027).
#[test]
fn published_table_lb() {
    for (total, side) in [("95", "25"), ("135", "45"), ("185", "45+25"), ("225", "45+45"), ("275", "45+45+25"), ("315", "45+45+45"), ("405", "45+45+45+45")] {
        assert_eq!(answer(&format!("{total} lb"), "45 lb", "", ""), side);
        let sum = loaded(&format!("{} lb", side.replace('+', ", ")), "45 lb", "").unwrap();
        assert_eq!(sum.load.unwrap().total_lb.to_string(), total);
    }
}

/// The same page, 20 kg bar. It prefers 20 + 20 to 25 + 15, so the totals are compared from the plates,
/// and ours may not need more plates.
#[test]
fn published_table_kg() {
    for (total, side) in [(40.0, "10"), (60.0, "20"), (80.0, "20+10"), (100.0, "20+20"), (120.0, "20+20+10"), (140.0, "20+20+20")] {
        assert_eq!(loaded(&format!("{side} kg"), "20 kg", "").unwrap().load.unwrap().total_kg, total);
        let ours = answer(&format!("{total} kg"), "20 kg", "", "");
        assert!(ours.split('+').count() <= side.split('+').count(), "{total}");
        assert_eq!(answer(&format!("{total} kg"), "20 kg", "", "20, 10 kg"), side);
    }
}

/// gen.py: every multiset of plates in Python with exact fractions, without dynamic programming.
/// The first 1,100 rows are the standard sets up to 300 kg and 500 lb, the rest limited pairs.
#[test]
fn python_brute_force() {
    let mut rows = 0;
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split(';').collect();
        let [target, bar, collars, plates, below, above] = f[..] else { panic!("{line}") };
        let want = if above == "=" { below.to_string() } else { format!("{below} / {above}") };
        assert_eq!(answer(target, bar, collars, plates), want, "{line}");
        rows += 1;
    }
    assert!(rows > 1400);
}

/// Taking the heaviest plate first fails here: 15 leaves 5, which is not there. By hand.
#[test]
fn greedy_would_fail() {
    assert_eq!(answer("60 kg", "20 kg", "", "1x15, 2x10 kg"), "10+10");
    assert_eq!(answer("80 kg", "20 kg", "", "1x25, 2x15 kg"), "15+15");
}

/// 1 lb = 0.45359237 kg (international pound, 1959).
#[test]
fn kg_and_lb_together() {
    // 225 lb = 102.0583 kg, 100 kg = 220.462 lb, 102.5 kg = 225.974 lb.
    let o = run("225 lb", "20 kg", "", "").unwrap();
    assert_eq!(o.nearest_below.as_ref().unwrap().total_lb, 220.46);
    assert_eq!(o.nearest_above.as_ref().unwrap().total_kg, 102.5);
    assert_eq!(o.nearest_above.as_ref().unwrap().difference, Some(0.97));
    // 20 kg = 44.0925 lb, and 2 x 45 lb = 90 lb.
    let l = loaded("45 lb", "20 kg", "").unwrap().load.unwrap();
    assert_eq!((l.total_lb, l.total_kg), (134.09, 60.82));
    // A difference that is not zero is not shown as zero: 225 lb = 102.05828325 kg.
    let o = run("102.058 kg", "45 lb", "", "").unwrap();
    assert_eq!(o.nearest_above.unwrap().difference, Some(0.00028));
    assert!(o.text.contains("102.06 kg (225 lb), 0.00028 kg more"), "{}", o.text);
}

#[test]
fn text_of_a_result() {
    assert_eq!(
        run("100 kg", "", "2 x 2.5 kg", "").unwrap().text,
        "Each side: 25 + 10 + 2.5 kg\nTotal: 100 kg (220.46 lb)\n\nBar 20 kg (standard, as none was given) + 2 collars of 2.5 kg + 2 × 37.5 kg of plates\nPlates to choose from: any number of 25, 20, 15, 10, 5, 2.5 and 1.25 kg"
    );
    assert_eq!(
        run("130 kg", "20 kg", "", "2x20, 1x10 kg").unwrap().text,
        "130 kg cannot be loaded exactly with these plates.\n\nNearest below: 120 kg (264.55 lb), 10 kg less\nEach side: 20 + 20 + 10 kg\n\nNearest above: none, because all the plates are on the bar already.\n\nBar 20 kg\nPlates to choose from: 2 pairs of 20 and 1 pair of 10 kg"
    );
    assert_eq!(loaded("2x20, 10, 20 kg", "15 kg", "").unwrap().text, "Each side: 20 + 20 + 20 + 10 kg\nTotal: 155 kg (341.72 lb)\n\nBar 15 kg + 2 × 70 kg of plates");
    assert!(run("20 kg", "", "", "").unwrap().text.starts_with("Each side: no plates, only the bar\nTotal: 20 kg (44.09 lb)\n\nBar 20 kg"));
    assert!(run("1000 kg", "", "", "").unwrap().text.starts_with("Each side: 19 × 25 + 15 kg"));
}

fn refused(r: Result<Outcome, String>, part: &str) {
    match r {
        Ok(o) => panic!("expected an error with {part:?}, got\n{}", o.text),
        Err(e) => assert!(e.contains(part), "expected {part:?}, got {e}"),
    }
}

fn noted(r: Result<Outcome, String>, total_kg: f64, part: &str) {
    let o = r.unwrap();
    let l = o.load.as_ref().unwrap_or_else(|| panic!("{}", o.text));
    assert_eq!(l.total_kg, total_kg);
    assert!(o.notes.iter().any(|n| n.contains(part)), "expected {part:?} in {:?}", o.notes);
}

/// Input with two meanings that is refused with both of them in the message.
#[test]
fn two_meanings_refused() {
    // kg or lb
    for t in ["225", "135", "185", "315", "405"] {
        refused(run(t, "20 kg", "", ""), &format!("Write {t} kg or {t} lb"));
        refused(run(t, "20", "", ""), &format!("Write {t} kg or {t} lb"));
        refused(run(t, "", "", ""), &format!("Write {t} kg or {t} lb"));
    }
    refused(run("100 kg", "45", "", ""), "Write 45 kg or 45 lb");
    refused(run("225 lb", "20", "", ""), "Write 20 kg or 20 lb");
    refused(run("225 lb", "", "2.5", ""), "Write 2.5 kg or 2.5 lb");
    refused(run("100 kg", "", "", "45, 35, 25"), "is 45 in kg or in lb");
    refused(run("225 lb", "", "", "25, 20, 10"), "is 20 in kg or in lb");
    refused(loaded("45, 25", "20 kg", ""), "is 45 in kg or in lb");
    refused(run("100 kg", "", "", "45, 35, 25 lb"), "the bar is not clear");
    refused(run("100 kg", "", "", "25 kg, 45 lb"), "in kg and in lb");
    // one collar or both
    refused(run("100 kg", "", "5 kg", ""), "Write \"5 kg each\", or 2.5 kg if the pair is 5 kg");
    refused(run("100 kg", "", "5 kg a pair", ""), "weight of one collar");
    // a decimal comma or a list
    refused(loaded("2,5", "20 kg", ""), "one plate of 2.5 or the two plates 2 and 5");
    refused(run("100 kg", "", "", "25,20,2,5"), "Write 2.5, or put a space");
    refused(run("100 kg", "", "", "25, 20, 1,25"), "Write 1.25, or put a space");
    // a count or a size
    refused(loaded("20x2", "20 kg", ""), "For 2 plates of 20 write 2x20");
    refused(loaded("2 20", "20 kg", ""), "2x20 for two of 20");
    refused(loaded("2 5", "20 kg", ""), "not clear without commas");
    refused(run("100 kg", "", "", "20,2\n10,1"), "one kind of separator");
    for table in ["20;2\n10;1", "20\t2\n10\t1", "20 2\n10 1", "20 2,5\n10 1,25", "20+2; 10+1", "20, 2\n10, 1"] {
        refused(run("100 kg", "", "", table), "one kind of separator");
        refused(loaded(table, "20 kg", ""), "one kind of separator");
    }
    refused(run("100 kg", "", "", "20, 20, 10"), "2x20");
    refused(run("100 kg", "", "", "2x20, 10"), "every size");
    refused(run("100 kg", "", "", "20x2, 10x2 kg"), "For 2 plates of 20 write 2x20");
    refused(run("100 kg", "", "", "2x2.5, 2.5x2"), "number first everywhere");
    refused(run("100 kg", "", "", "20x2, 2.5x4 kg"), "number first everywhere");
    // thousands or decimals
    refused(run("1.000 kg", "", "", ""), "can mean 1 or 1000");
    refused(run("1 000 kg", "", "", ""), "more than one number");
    refused(run("2000,000 lb", "", "", ""), "cannot be read as one number");
    refused(run("100 kg", "020", "", ""), "begins with a zero");
    // gym talk with another bar
    refused(run("two plates", "15 kg", "", ""), "225 lb or 100 kg");
    refused(run("two plates", "20 kg", "2.5 kg", ""), "225 lb or 100 kg");
    // one side or the total
    refused(run("40 kg per side", "", "", ""), "use loaded");
    refused(run("25 + 15 kg", "", "", ""), "use loaded");
}

/// Input with two meanings that is read in one way, with a note about it.
#[test]
fn two_meanings_noted() {
    noted(run("100", "", "", ""), 100.0, "The target has no unit and was read in kg");
    noted(run("100", "20", "2.5", "25, 10, 2.5"), 100.0, "The target, the bar, the collars and the plates have no unit and were read in kg");
    noted(run("225", "45 lb", "", ""), 102.06, "The target has no unit and was read in lb");
    noted(run("225", "45", "", ""), 102.06, "The target and the bar have no unit and were read in lb");
    noted(run("225", "", "", "45, 25, 10"), 102.06, "read in lb");
    noted(loaded("45, 45", "", ""), 102.06, "The plates have no unit and were read in lb");
    noted(loaded("25, 15", "", ""), 100.0, "The plates have no unit and were read in kg");
    noted(run("two plates", "", "", ""), 100.0, "In lb gyms it means 225 lb");
    noted(run("2 plates", "45 lb", "", ""), 102.06, "In kg gyms it means 100 kg");
    noted(run("Three plates a side", "20", "", ""), 140.0, "In lb gyms it means 315 lb");
    noted(run("102,5 kg", "", "", ""), 102.5, "read as 102.5, with a decimal comma");
    noted(run("1,015 lb", "", "", ""), 460.4, "the comma for thousands");
    noted(run("about 100 kg", "", "", ""), 100.0, "exactly 100 kg");
    noted(run("105 kg", "", "", "25 kg; 15 kg; 2,5 kg"), 105.0, "\"2,5\" was read as 2.5");
    noted(loaded("20 10 2,5 1,25 kg", "", ""), 87.5, "\"1,25\" was read as 1.25");
    noted(loaded("25 + 2,5 + 1,25 kg", "", ""), 77.5, "\"1,25\" was read as 1.25");
}

/// The same bar written in the ways people do, without a note.
#[test]
fn accepted_forms() {
    for t in ["100kg", "100 KG", "100 Kgs.", "\"100 kg\"", "Target: 100 kg", "100.0 kg", "100 kilos", " 100 kg? ", "100\u{a0}kg", "220.462262185 lb"] {
        let o = run(t, "20 kg", "", "");
        if t.len() > 15 {
            refused(o, "too long");
            continue;
        }
        let o = o.unwrap();
        assert_eq!((row(o.load.as_ref().unwrap()).as_str(), o.notes.len()), ("25+15", 0), "{t}");
    }
    for b in ["20kg", "20 kg bar", "Bar: 20 kg", "20 kilograms"] {
        assert_eq!(answer("100 kg", b, "none", ""), "25+15", "{b}");
    }
    for c in ["2.5 kg", "2.5kg each", "2x2.5 kg", "2 × 2.5 kg", "2.5 kg each"] {
        assert_eq!(answer("100 kg", "20 kg", c, ""), "25+10+2.5", "{c}");
    }
    assert_eq!(answer("100 kg", "20 kg", "5 kg each", ""), "25+10");
    for p in ["2x20, 1x10 kg", "2 x 20 kg, 1 x 10 kg", "2×20 1×10 kg", "20 kg x 2, 10 kg x 1", "20kgx2; 10kgx1", "2 pairs of 20 kg and 1 pair of 10 kg", "2*20kg\n1*10kg\n", "1x10, 2x20 kg,", "2x20 kg, and 1x10 kg"] {
        let o = run("120 kg", "20 kg", "", p).unwrap_or_else(|e| panic!("{p}: {e}"));
        assert_eq!((row(o.load.as_ref().unwrap()).as_str(), o.plates_at_hand.len()), ("20+20+10", 2), "{p}");
    }
    for l in ["20, 20, 10 kg", "20,20,10 kg", "20 20 10 kg", "20 + 20 + 10 kg", "2x20 + 10 kg", "10 kg and 2x20 kg", "20 kg\n20 kg\n10 kg", "20 + 20 + 10 kg per side", "20kg,20kg,10kg"] {
        assert_eq!(loaded(l, "20 kg", "").unwrap_or_else(|e| panic!("{l}: {e}")).load.unwrap().total_kg, 120.0, "{l}");
    }
    assert_eq!(answer("225#", "45 lbs", "", "45 lbs., 25 lbs."), "45+45");
    for (target, loaded) in [("100 kg", "none"), ("None", "25, 15 kg")] {
        let o = calculate(&Input { target, loaded, ..Input::default() }).unwrap();
        assert_eq!(o.load.unwrap().total_kg, 100.0);
    }
    // A bar of 0 is a machine or a landmine without one.
    assert_eq!(answer("80 kg", "0", "", ""), "25+15");
}

#[test]
fn wrong_input() {
    refused(run("", "", "", ""), "Enter a target weight");
    refused(calculate(&Input { target: "100 kg", loaded: "20 kg", ..Input::default() }), "not both");
    refused(calculate(&Input { plates: "25 kg", loaded: "20 kg", ..Input::default() }), "only used with a target");
    refused(run("15 kg", "", "", ""), "less than the empty bar, which is 20 kg");
    refused(run("22 kg", "", "2.5 kg", ""), "with its collars, which is 25 kg");
    refused(run("20 kg", "45 lb", "", ""), "which is 45 lb (20.41 kg)");
    refused(run("0 kg", "", "", ""), "less than the empty bar");
    refused(run("-100 kg", "", "", ""), "negative");
    refused(run("1001 kg", "", "", ""), "limit of 1000 kg");
    refused(run("2201 lb", "", "", ""), "");
    for t in ["100 stone", "100 kg (220 lb)", "100 kg / 220 lb", "100-110 kg", "100k", "heavy", "1e2 kg", "1/2 kg", "100,5,5 kg", "100.1234 kg", "１００ kg", "2.5 plates", "11 plates", "100 kg 5x5", "💪", "level of 100 kg"] {
        assert!(run(t, "", "", "").is_err(), "{t}");
    }
    for b in ["olympic", "20 kg (men)", "101 kg", "221 lb", "-20 kg"] {
        assert!(run("100 kg", b, "", "").is_err(), "{b}");
    }
    for p in ["45/25/10", "2 1/2 kg", "2½ kg", "25-10 kg", "0x20 kg", "101x20 kg", "0.05 kg", "101 kg", "25,,20 kg", ",25 kg", "size pairs\n20 2", "Plate,Pairs\n20,2", "4 plates of 20 kg", "red, blue", "1.5x2.5 kg", "2x3x4", "é", "25; 20, 15"] {
        assert!(run("100 kg", "", "", p).is_err(), "{p}");
    }
    refused(loaded("2 pairs of 20 kg", "", ""), "only the plates on one side");
    refused(loaded("100x100 kg", "", ""), "more than the limit");
    refused(run(&"1".repeat(1_000_000), "", "", ""), "longer than 60");
    refused(run("100 kg", "", "", &"é, ".repeat(100_000)), "longer than 500");
    refused(run("100 kg", "", "", "1,3,4,6,8,9,11,13,14,16,18,19,21,23,24,26 kg"), "at most 15");
}

/// The advice in a message works when it is followed.
#[test]
fn advice_works() {
    // 2.5 is a size, so the order is clear for all entries.
    assert_eq!(answer("115 kg", "", "", "20x2, 2.5x3"), "20+20+2.5+2.5+2.5");
    assert_eq!(answer("53 kg", "", "", "8x2, 1x0.5 kg"), "2+2+2+2+2+2+2+2+0.5");
    assert_eq!(loaded("2, 5 kg", "20 kg", "").unwrap().load.unwrap().total_kg, 34.0);
    assert_eq!(loaded("20x2 kg", "20 kg", "").unwrap().load.unwrap().total_kg, 100.0);
    assert_eq!(answer("100 kg", "45 lb", "", "45, 35, 25, 10, 5, 2.5 lb"), "45+35+5+2.5 / 45+45");
    assert_eq!(answer("100 kg", "", "2.5 kg", ""), "25+10+2.5");
}

#[test]
fn a_size_in_front_is_noted() {
    let notes = |plates: &str| run("100 kg", "", "", plates).unwrap().notes.join("\n");
    assert!(notes("20x2 kg").contains("20x2 kg was read as 20 times 2 kg. For 2 of 20 kg write 2x20 kg."), "{}", notes("20x2 kg"));
    for plates in ["2x20 kg", "20 kg x 2", "2x20, 1x10 kg", "4x2.5, 2x20 kg"] {
        assert!(!notes(plates).contains("was read as"), "{plates}: {}", notes(plates));
    }
}
