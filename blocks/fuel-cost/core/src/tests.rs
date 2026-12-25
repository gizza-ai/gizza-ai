use super::*;

fn run(distance: &str, efficiency: &str, price: &str) -> Result<Estimate, String> {
    calculate(&Input { distance, efficiency, price, ..Default::default() })
}

fn ok(distance: &str, efficiency: &str, price: &str) -> Estimate {
    run(distance, efficiency, price).unwrap_or_else(|e| panic!("{distance}, {efficiency}, {price}: {e}"))
}

fn total(e: &Estimate) -> f64 {
    e.cost.as_ref().expect("a cost").total
}

fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} is not {b}");
}

/// omnicalculator.com/everyday-life/gas: 295 km at 8 L/100 km is 23.6 L; at 1.6 €/L it
/// is €37.76, and €9.44 for each of 4 people.
#[test]
fn published_omni_gas() {
    let e = calculate(&Input { distance: "295 km", efficiency: "8 L/100km", price: "1.6 €/L", people: "4", ..Default::default() }).unwrap();
    assert_eq!(e.fuel.as_ref().unwrap().litres, 23.6);
    let cost = e.cost.as_ref().unwrap();
    assert_eq!((cost.total, cost.per_person, cost.currency.as_deref()), (37.76, Some(9.44), Some("€")));
    assert_eq!(e.summary, "295 km at 8 L/100 km uses 23.6 L of fuel and costs €37.76, €9.44 for each of 4 people.");
}

/// omnicalculator.com/everyday-life/fuel-cost: 100 km at 5 km/L is 20 L; at 7 per litre, 140.
#[test]
fn published_omni_fuel_cost() {
    let e = ok("100 km", "5 km/L", "$7 per litre");
    assert_eq!((e.fuel.as_ref().unwrap().litres, total(&e)), (20.0, 140.0));
}

/// inchcalculator.com/fuel-cost-calculator: 30 miles on 22 days at 25 mpg is 660 miles and
/// 26.4 gallons; at $3.20 it is $84.48.
#[test]
fn published_inch_calculator() {
    let e = calculate(&Input { distance: "30", distance_unit: "mi", efficiency: "25", efficiency_unit: "mpg_us", price: "$3.20", price_unit: "us_gallon", trips: "22", ..Default::default() }).unwrap();
    assert_eq!((e.total_distance_mi, e.fuel.as_ref().unwrap().us_gallons, total(&e)), (660.0, 26.4, 84.48));
    assert_eq!(e.cost.as_ref().unwrap().per_trip, Some(3.84));
}

/// gigacalculator.com/calculators/fuel-calculator.php: 500 miles at 20 mpg is 25 gallons,
/// 300 miles at 5 gallons per 100 miles is 15 gallons.
#[test]
fn published_giga_calculator() {
    assert_eq!(ok("500 miles", "20 mpg (US)", "").fuel.unwrap().us_gallons, 25.0);
    assert_eq!(ok("300 miles", "5 US gal/100 mi", "").fuel.unwrap().us_gallons, 15.0);
}

fn economy(efficiency: &str) -> FuelEfficiency {
    match ok("100 km", efficiency, "").efficiency {
        Efficiency::Fuel(f) => f,
        Efficiency::Electric(_) => panic!("electric"),
    }
}

/// inchcalculator.com, conversion tables mpg (US) to L/100 km and L/100 km to mpg (UK).
#[test]
fn published_conversion_tables() {
    for (mpg, litres) in [(5, 47.04), (10, 23.52), (24, 9.8006), (25, 9.4086), (30, 7.8405), (35, 6.7204), (40, 5.8804)] {
        near(economy(&format!("{mpg} mpg (US)")).l_per_100km, litres, 0.005);
    }
    for (litres, mpg) in [(4, 70.62), (5, 56.4962), (8, 35.31), (10, 28.25), (29, 9.7407), (40, 7.062)] {
        near(economy(&format!("{litres} L/100 km")).mpg_uk, mpg, 0.005);
    }
}

/// NIST SP 811, appendix B.8: 1 mpg (US) is 0.4251437 km/L, L/100 km is 235.215 ÷ mpg (US).
#[test]
fn published_nist_factors() {
    near(economy("1 mpg (US)").km_per_l, 0.4251437, 1e-6);
    near(economy("1 mpg (US)").l_per_100km, 235.215, 1e-3);
}

/// US EPA (via Wikipedia, "Miles per gallon gasoline equivalent"): 33.7 kWh is one gallon,
/// so 100 MPGe is 33.7 kWh/100 mi. Same page: 0.400 kWh/mi is 2.50 mi/kWh, 0.292 is 3.42.
#[test]
fn published_electric() {
    let electric = |text: &str| match ok("100 mi", text, "").efficiency {
        Efficiency::Electric(e) => e,
        Efficiency::Fuel(_) => panic!("fuel"),
    };
    assert_eq!(electric("100 MPGe").kwh_per_100mi, 33.7);
    assert_eq!(electric("400 Wh/mi").mi_per_kwh, 2.5);
    near(electric("29.2 kWh/100 mi").mi_per_kwh, 3.42, 0.005);
}

/// Computed with a separate Python program on exact fractions (fractions.Fraction) from the
/// NIST factors and 231 cubic inches per US gallon.
#[test]
fn python_reference() {
    #[rustfmt::skip]
    let rows = [
        ("1473.9", "km", "13.8", "mpg_us", "0.261", "us_gallon", true, 12, 4, 6029.2656, 415.71, 103.93),
        ("1564.9", "mi", "18.4", "mpg_uk", "1.518", "us_gallon", false, 6, 4, 2319.8401, 930.29, 232.57),
        ("299.3", "mi", "13.8", "l_per_100km", "1.102", "us_gallon", true, 7, 2, 930.5993, 270.91, 135.46),
        ("686.5", "mi", "16.4", "km_per_l", "1.287", "litre", true, 29, 4, 3907.2713, 5028.66, 1257.16),
        ("93.6", "km", "5.3", "gal_us_per_100mi", "2.167", "us_gallon", false, 10, 5, 116.6853, 66.80, 13.36),
        ("2446.6", "mi", "16.5", "kwh_per_100km", "2.939", "kwh", false, 16, 6, 10394.7915, 30550.29, 5091.72),
        ("761.8", "km", "42.3", "kwh_per_100mi", "0.363", "kwh", true, 24, 3, 9611.1131, 3488.83, 1162.94),
        ("79.9", "km", "227.6", "wh_per_km", "3.693", "kwh", true, 15, 1, 545.5572, 2014.74, 2014.74),
        ("2559.4", "mi", "230.4", "wh_per_mi", "3.453", "kwh", false, 29, 5, 17100.8870, 59049.36, 11809.87),
        ("1900.2", "km", "7.6", "km_per_kwh", "2.138", "kwh", false, 3, 2, 750.0789, 1603.67, 801.83),
        ("2105.6", "km", "3.6", "mi_per_kwh", "2.820", "kwh", true, 10, 6, 7268.6621, 20497.63, 3416.27),
        ("1259.3", "km", "70.3", "mpge", "2.596", "kwh", true, 24, 1, 18005.1246, 46741.30, 46741.30),
        ("2465.9", "mi", "37.1", "mpg_us", "4.453", "us_gallon", false, 15, 6, 3774.0351, 4439.62, 739.94),
        ("601.1", "km", "52.1", "mpg_uk", "2.959", "uk_gallon", true, 5, 6, 325.9103, 212.13, 35.36),
        ("2587.7", "mi", "5.3", "l_per_100km", "2.253", "uk_gallon", true, 28, 4, 12360.2344, 6125.62, 1531.40),
        ("583.8", "km", "25.3", "km_per_l", "3.600", "litre", false, 16, 3, 369.2016, 1329.13, 443.04),
        ("1930.7", "km", "3.2", "gal_us_per_100mi", "4.284", "uk_gallon", false, 28, 3, 4068.9940, 3834.41, 1278.14),
        ("370.8", "mi", "29.9", "kwh_per_100km", "4.989", "kwh", false, 3, 3, 535.2800, 2670.51, 890.17),
        ("1257.6", "mi", "47.5", "kwh_per_100mi", "3.372", "kwh", false, 11, 6, 6570.9600, 22157.28, 3692.88),
        ("2383.1", "mi", "241.9", "wh_per_km", "2.434", "kwh", false, 15, 3, 13916.1237, 33871.84, 11290.61),
        ("1429.5", "km", "364.6", "wh_per_mi", "3.459", "kwh", true, 28, 6, 18135.9356, 62732.20, 10455.37),
        ("1497.6", "km", "7.3", "km_per_kwh", "4.271", "kwh", true, 27, 3, 11078.1370, 47314.72, 15771.57),
        ("1163.2", "km", "5.3", "mi_per_kwh", "4.900", "kwh", false, 10, 5, 1363.7339, 6682.30, 1336.46),
        ("2955.1", "km", "85.3", "mpge", "4.552", "kwh", true, 8, 6, 11607.1113, 52835.57, 8805.93),
    ];
    for (distance, distance_unit, efficiency, efficiency_unit, price, price_unit, round_trip, trips, people, used, cost, share) in rows {
        let (trips, people) = (trips.to_string(), people.to_string());
        let e = calculate(&Input { distance, distance_unit, efficiency, efficiency_unit, price, price_unit, round_trip, trips: &trips, people: &people }).unwrap();
        let amount = e.electricity_kwh.unwrap_or_else(|| e.fuel.as_ref().unwrap().litres);
        near(amount, used, used * 1e-5);
        let c = e.cost.as_ref().unwrap();
        assert_eq!((c.total, c.per_person.unwrap_or(c.total)), (cost, share), "{distance} {efficiency} {efficiency_unit}");
    }
}

#[test]
fn report() {
    let e = calculate(&Input { distance: "300", distance_unit: "mi", efficiency: "30", efficiency_unit: "mpg_us", price: "$3.50", price_unit: "us_gallon", round_trip: true, people: "4", ..Default::default() }).unwrap();
    assert_eq!(
        e.report(),
        "Fuel cost: $70.00\nPer person: $17.50 (4 people)\nFuel used: 20 US gal (75.71 L, 16.65 UK gal)\n\n- Per mile: $0.1167, per km: $0.0725\n- Price: $3.50 per US gallon ($0.9246 per litre)\n- Distance: 600 mi (965.61 km): 300 mi there and back\n- Efficiency: 30 mpg (US) (36.03 mpg (UK), 7.84 L/100 km, 12.75 km/L)"
    );
    assert_eq!(ok("300 mi", "30 mpg (US)", "").report().lines().take(2).collect::<Vec<_>>(), ["Fuel used: 10 US gal (37.85 L, 8.33 UK gal)", "Enter a price to see the cost."]);
    assert!(ok("200 km", "18 kWh/100 km", "€0.30/kWh").report().starts_with("Charging cost: €10.80\nElectricity used: 36 kWh\n"));
}

/// Two plausible readings: refused, and the message shows how to write each.
#[test]
fn ambiguous_input_is_refused() {
    for (distance, efficiency, price, message) in [
        ("300", "30 mpg (US)", "", "300 could be miles or kilometres"),
        ("300 m", "30 mpg (US)", "", "could be miles or metres"),
        ("1.500 km", "8 L/100 km", "", "1.500 could be 1500 or 1.500. Write 1500 for the first, or 1.5000"),
        ("300 mi", "30 mpg", "", "could be US or UK miles per gallon"),
        ("300 mi", "30", "", "30 has no unit"),
        ("300 mi", "5 gal/100 mi", "", "could be US or UK gallons"),
        ("300 mi", "1.500 Wh/mi", "", "could be 1500 or 1.500"),
        ("300 mi", "25/32 mpg (US)", "", "has two numbers"),
        ("300 mi", "25-32 mpg (US)", "", "is a range"),
        ("300 km", "8 L/100 km", "3.50/gal", "could be per US or UK gallon"),
        ("300 km", "8 L/100 km", "1.65", "1.65 has no unit"),
        ("300 km", "8 L/100 km", "1,599/L", "could be 1599 or 1.599"),
        ("300 km", "8 L/100 km", "$1,599/L", "could be 1599 or 1.599"),
        ("300 km", "8 L/100 km", "25.000/L", "could be 25000 or 25.000"),
        ("300 km", "8 L/100 km", "JPY 1.599/L", "could be 1599 or 1.599"),
        ("300 km", "8 L/100 km", "145.9/L", "pence or cents"),
        ("300 km", "18 kWh/100 km", "28/kWh", "pence or cents"),
    ] {
        let error = run(distance, efficiency, price).unwrap_err();
        assert!(error.contains(message), "{distance}, {efficiency}, {price}: {error}");
    }
}

/// One plausible reading that is not the only one: used, with a note.
#[test]
fn chosen_reading_is_noted() {
    for (distance, efficiency, price, cost, note) in [
        ("1,500 km", "8 L/100 km", "€1.50/L", 180.0, "1,500 was read as 1500, with a thousands comma"),
        ("1 500 km", "8 L/100 km", "€1.50/L", 180.0, "read as one number, 1500"),
        ("1500 km", "7,5 L/100 km", "€2/L", 225.0, "7,5 was read as 7.5, with a decimal comma"),
        ("100 km", "10 L/100 km", "€1,599/L", 15.99, "1,599 was read as 1.599, with a decimal comma"),
        ("100 km", "10 L/100 km", "₩1,599/L", 15990.0, "1,599 was read as 1599, with a thousands comma"),
        ("100 km", "10 L/100 km", "145.9p/L", 14.59, "was read as £1.459"),
        ("100 km", "10 L/100 km", "189.9 ct/L", 18.99, "was read as 1.899 of the main unit"),
        ("100 km", "10 L/100 km", "£145.9/L", 1459.0, "unusually high"),
        ("300 mi", "30 mpg (US)", "$3.50/gal", 35.0, "read as a US gallon"),
        ("300 mi", "30 mpg (UK)", "£7/gal", 70.0, "read as a UK gallon"),
        ("100 km", "80 L/100 km", "€1/L", 80.0, "unusual for a car"),
        ("100 mi", "10 mpg (UK)", "$1/US gal", 12.01, "different gallons"),
    ] {
        let e = ok(distance, efficiency, price);
        assert_eq!(total(&e), cost, "{distance}, {efficiency}, {price}");
        assert!(e.notes.iter().any(|n| n.contains(note)), "{distance}, {efficiency}, {price}: {:?}", e.notes);
        assert!(e.report().contains(note));
    }
    // A unit typed with the number wins over the list, and that is said.
    let e = calculate(&Input { distance: "300 km", distance_unit: "mi", efficiency: "10 L/100km", efficiency_unit: "mpg_us", price: "€2/L", price_unit: "us_gallon", ..Default::default() }).unwrap();
    assert_eq!((total(&e), e.notes.len()), (60.0, 3));
    assert_eq!(e.notes[0], "distance: used km, as written with the number, instead of distance_unit mi.");
}

#[test]
fn clear_input_has_no_notes() {
    for (distance, efficiency, price, cost) in [
        ("1,234.5 miles", "24.69 US mpg", "$3.599 per US gallon", 179.95),
        ("1.234,5 km", "10 l/100km", "1.5 EUR/l", 185.18),
        ("1,23,456 km", "20 kmpl", "₹100 per litre", 617280.0),
        (".5 km", "10 kilometers per liter", "$2 USD per liter", 0.1),
        ("100 KM", "10 litres per 100 kilometres", "zł 6.5/L", 65.0),
        ("100 miles", "50 miles per imperial gallon", "6 GBP per imperial gallon", 12.0),
        ("100 km", "20 kWh/100km", "0/kWh", 0.0),
        ("100 km", "10 L/100km", "¥170/L", 1700.0),
        ("100 km", "10 L/100km", "0.6 KWD/L", 6.0),
    ] {
        let e = ok(distance, efficiency, price);
        assert_eq!((total(&e), e.notes.as_slice()), (cost, &[][..]), "{distance}, {efficiency}, {price}");
    }
}

#[test]
fn money_text() {
    for (price, text) in [
        ("€1.659/L", "€16.59"), ("16 kr/L", "160.00 kr"), ("Ft 600/L", "6,000 Ft"), ("JPY 171.4/L", "JPY 1,714"), ("¥8.15/L", "¥81.50"),
        ("₫25,000/L", "250,000 ₫"), ("R25/L", "R250.00"), ("usd 1/L", "USD 10.00"), ("0.0001/L", "0.001"), ("₦900/L", "₦9,000.00"), ("0.6 KWD/L", "KWD 6.000"),
    ] {
        assert_eq!(ok("100 km", "10 L/100km", price).report().lines().next().unwrap(), format!("Fuel cost: {text}"), "{price}");
    }
    // Exactly half a cent, which binary floating point stores as less: 1 km, 1.005 a litre.
    assert_eq!(total(&ok("1 km", "100 L/100km", "$1.005/L")), 1.01);
    // 1999999999.998 mi at 0.1 mpg is 19999999999.98 gallons; times 49.999999 by hand.
    let e = calculate(&Input { distance: "999999.999999 mi", efficiency: "0.1 mpg (US)", price: "$49.999999/US gal", round_trip: true, trips: "1000", ..Default::default() }).unwrap();
    assert_eq!(total(&e), 999_999_979_999.0);
    assert!(e.summary.starts_with("1,999,999,999.998 mi at 0.1 mpg (US)"));
    assert!(ok("0.1 km", "0.3 km/L", "").summary.starts_with("0.1 km at 0.3 km/L"));
}

#[test]
fn limits() {
    assert!(run("1000000 mi", "0.1 mpg (US)", "").is_ok());
    assert!(run("0.001 km", "1000 mpg (US)", "1000000 IRR/L").is_ok());
    for (distance, efficiency, price, message) in [
        ("1000000.1 mi", "30 mpg (US)", "", "distance must be from 0.001 to 1000000 mi"),
        ("0.0001 mi", "30 mpg (US)", "", "distance must be from"),
        ("0 mi", "30 mpg (US)", "", "distance is 0"),
        ("-5 mi", "30 mpg (US)", "", "distance is negative"),
        ("−5 mi", "30 mpg (US)", "", "distance is negative"),
        ("5 mi", "0 mpg (US)", "", "efficiency is 0"),
        ("5 mi", "0.09 mpg (US)", "", "efficiency must be from 0.1 to 1000"),
        ("5 mi", "1000.5 mpg (US)", "", "efficiency must be from 0.1 to 1000"),
        ("5 mi", "5001 Wh/mi", "", "efficiency must be from 1 to 5000"),
        ("5 mi", "30 mpg (US)", "-1/L", "price is negative"),
        ("5 mi", "30 mpg (US)", "$-1/L", "price is negative"),
        ("5 mi", "30 mpg (US)", "IRR 1000001/L", "price must be from 0 to 1000000"),
        ("1000000 mi", "0.1 mpg (US)", "IRR 1000000/L", "more than 10^12"),
        ("", "30 mpg (US)", "", "distance is missing"),
        ("5 mi", " ", "", "efficiency is missing"),
        ("5 mi", "18 kWh/100 km", "$3.50/L", "set price_unit to kwh"),
        ("5 mi", "30 mpg (US)", "$0.20/kWh", "burns fuel"),
        ("1e3 mi", "30 mpg (US)", "", "not a unit"),
        ("5 nmi", "30 mpg (US)", "", "not a unit"),
        ("5+5 mi", "30 mpg (US)", "", "calculation"),
        ("1,50,0 mi", "30 mpg (US)", "", "is not one number"),
        ("5 mi", "30 mpg (US)", "3.50 blah/L", "not a currency"),
        ("5 mi", "30 mpg (US)", "3.50/mile", "unit this field does not know"),
    ] {
        let error = run(distance, efficiency, price).unwrap_err();
        assert!(error.contains(message), "{distance}, {efficiency}, {price}: {error}");
    }
    let with = |trips: &str, people: &str| calculate(&Input { distance: "5 mi", efficiency: "30 mpg (US)", trips, people, ..Default::default() });
    assert!(with("1000", "100").is_ok() && with("2.0", "").is_ok());
    for (trips, people, message) in [("1001", "", "trips must be a whole number from 1 to 1000"), ("0", "", "trips must"), ("1.5", "", "trips must"), ("", "101", "people must be a whole number from 1 to 100"), ("", "0", "people must"), ("+2", "", "trips must")] {
        assert!(with(trips, people).unwrap_err().contains(message));
    }
    let bad = |d: &str, e: &str, p: &str| calculate(&Input { distance: "5", distance_unit: d, efficiency: "5", efficiency_unit: e, price_unit: p, ..Default::default() }).unwrap_err();
    assert!(bad("miles", "mpg_us", "").contains("Use one of: mi, km"));
    assert!(bad("mi", "mpg", "").contains("mpg_us, mpg_uk"));
    assert!(bad("mi", "mpg_us", "gallon").contains("us_gallon, uk_gallon, litre, kwh"));
}

#[test]
fn hostile_text_never_panics() {
    let long = "9".repeat(MAX_CHARS + 1);
    let nines = "9".repeat(MAX_CHARS);
    let samples = ["é😀", "1é", "é1", "€", "1 €€", "１２３", "1\u{301}", "½", "1/", "1/é", "1 per", "1 per é", "1péré", ".", ",", "1.", "1,", "1..2", "1,,2", "'1", "1'", "\u{202f}1\u{202f}000", "ß 1 İ", "1 İper", "NaN", "inf", "-", "1 p", "$", "$ 1 $", "\0", &long, &nines];
    for a in samples {
        for (d, e, p) in [(a, "8 L/100km", "1/L"), ("5 km", a, "1/L"), ("5 km", "8 L/100km", a), (a, a, a)] {
            for units in [("", "", ""), ("km", "wh_per_km", "kwh"), ("mi", "mpg_us", "us_gallon")] {
                let _ = calculate(&Input { distance: d, distance_unit: units.0, efficiency: e, efficiency_unit: units.1, price: p, price_unit: units.2, trips: a, people: a, ..Default::default() });
                let _ = calculate(&Input { distance: d, distance_unit: units.0, efficiency: e, efficiency_unit: units.1, price: p, price_unit: units.2, ..Default::default() });
            }
        }
    }
    assert!(run(&long, "8 L/100km", "").unwrap_err().contains("too long"));
}
