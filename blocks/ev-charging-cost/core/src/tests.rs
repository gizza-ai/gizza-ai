use super::*;

/// Fields by name.
fn go(fields: &[(&str, &str)]) -> Result<Estimate, String> {
    let get = |name: &str| fields.iter().find(|(k, _)| *k == name).map_or("", |(_, v)| *v);
    calculate(&Input {
        battery: get("battery"),
        start: get("start"),
        target: get("target"),
        price: get("price"),
        charger_power: get("charger_power"),
        car_max_power: get("car_max_power"),
        consumption: get("consumption"),
        consumption_unit: get("consumption_unit"),
        consumption_includes_losses: get("consumption_includes_losses") == "true",
        charging_efficiency: get("charging_efficiency"),
        session_fee: get("session_fee"),
    })
}

/// These fields on top of a session of 75 kWh, 20% to 80%, 90%.
fn with(fields: &[(&str, &str)]) -> Result<Estimate, String> {
    go(&[fields, &[("battery", "75"), ("start", "20"), ("target", "80"), ("charging_efficiency", "90")]].concat())
}

fn total(e: &Estimate) -> f64 {
    e.cost.as_ref().unwrap().total
}

fn close(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance * b.abs()
}

/// calculator.academy/ev-charging-cost-calculator, example 1 and its table of losses.
#[test]
fn published_costs() {
    let e = with(&[("price", "$0.17")]).unwrap();
    assert_eq!((e.energy_into_battery_kwh, e.energy_from_charger_kwh, total(&e)), (45.0, 50.0, 8.5));
    assert_eq!(e.cost.unwrap().empty_to_full, 14.17);
    for (added, billed) in [("40", 44.4), ("60", 66.7), ("80", 88.9), ("100", 111.1)] {
        let e = go(&[("battery", added), ("start", "0"), ("target", "100"), ("charging_efficiency", "90")]).unwrap();
        assert!((e.energy_from_charger_kwh - billed).abs() < 0.05, "{added}");
    }
}

/// omnicalculator.com/everyday-life/tesla-charging-cost: 80 kWh at $0.15 is $12 without
/// losses, and $9 for 75% of it. afdc.energy.gov/fuels/electricity-charging-home: 54 kWh
/// at 10.7 cents is about $6 and, at 27 kWh per 100 miles, 200 miles.
#[test]
fn published_costs_without_losses() {
    let full = |battery, target, price, consumption| go(&[("battery", battery), ("start", "0"), ("target", target), ("charging_efficiency", "100"), ("price", price), ("consumption", consumption)]).unwrap();
    assert_eq!(total(&full("80", "100", "0.15", "")), 12.0);
    assert_eq!(total(&full("80", "75", "0.15", "")), 9.0);
    let e = full("54", "100", "¢10.7", "27 kWh/100 mi");
    assert_eq!(total(&e).round(), 6.0);
    assert_eq!(e.range.unwrap().added_mi, 200.0);
    assert_eq!((e.cost.unwrap().per_100mi.unwrap() / 100.0 * 100.0).round(), 3.0);
}

/// zecar.com/calculator/charging: 60 kWh from 20% to 80% at 35c with 10% on top is $13.86.
#[test]
fn published_cost_with_a_surcharge_for_losses() {
    let e = go(&[("battery", "60"), ("start", "20"), ("target", "80"), ("price", "35c"), ("charging_efficiency", "90.9090909")]).unwrap();
    assert_eq!((e.energy_into_battery_kwh, total(&e)), (36.0, 13.86));
}

/// calculator.academy/ev-charging-time-calculator: 75 kWh, 20% to 80%, 90% (93% for DC);
/// 6.7568 hours in its example 1, the others from its table, which uses 3 miles per kWh.
#[test]
fn published_times_and_range() {
    let e = with(&[("charger_power", "7.4 kW"), ("consumption", "3 mi/kWh")]).unwrap();
    assert!((e.time.unwrap().hours - 6.7568).abs() < 5e-5);
    for (power, efficiency, time, miles_per_hour) in [
        ("3.7", "90", "13 h 31 min", 10.0),
        ("11.5", "90", "4 h 21 min", 31.0),
        ("19.2", "90", "2 h 36 min", 52.0),
        ("50", "93", "58 min", 139.5),
        ("150", "93", "19 min", 418.5),
        ("250", "93", "12 min", 697.5),
    ] {
        let e = go(&[("battery", "75"), ("start", "20"), ("target", "80"), ("charger_power", power), ("charging_efficiency", efficiency), ("consumption", "3 mi/kWh")]).unwrap();
        assert_eq!(e.time.unwrap().text, time);
        assert!((e.range.unwrap().mi_per_hour_of_charging.unwrap() - miles_per_hour).abs() < 0.5, "{power}");
    }
}

/// inchcalculator.com/electric-vehicle-charging-time-calculator, table: 0 to 100% at 90%,
/// in hours and minutes, rounded up.
#[test]
fn published_time_table() {
    for (battery, power, h, min) in [
        ("5", "2.4", 2, 19), ("10", "120", 0, 6), ("25", "7.7", 3, 37), ("50", "3.7", 15, 1), ("60", "11", 6, 4), ("75", "22", 3, 48),
        ("90", "7.7", 13, 0), ("90", "100", 1, 0), ("100", "50", 2, 14), ("130", "2.4", 60, 12), ("150", "11", 15, 10), ("150", "120", 1, 24),
    ] {
        let e = go(&[("battery", battery), ("start", "0"), ("target", "100"), ("charger_power", power), ("charging_efficiency", "90")]).unwrap();
        let minutes = e.time.unwrap().hours * 60.0;
        assert_eq!((minutes - 1e-6).ceil() as i32, h * 60 + min, "{battery} kWh at {power} kW");
    }
}

/// engineeringtoolbox.com, EV charging speed: 45 kW at 0.2 kWh/km adds 225 km per hour;
/// one phase of 240 V and 32 A is 7.7 kW and adds 43 km per hour at 18 kWh/100 km.
#[test]
fn published_charging_speed() {
    let speed = |power, consumption| {
        let e = go(&[("battery", "75"), ("charging_efficiency", "100"), ("charger_power", power), ("consumption", consumption)]).unwrap();
        (e.range.unwrap().km_per_hour_of_charging.unwrap(), e.time.unwrap().power_kw)
    };
    assert_eq!(speed("45 kW", "0.2 kWh/km").0, 225.0);
    let spaced = format!("240 V{}32 A", " ".repeat(60));
    for typed in [spaced.as_str(), "240 V 32 A", "32A/240V", "240Vx32A", "240-volt, 32 amps", "240 V × 32 A"] {
        let (km, kw) = speed(typed, "18 kWh/100 km");
        assert_eq!((km.round(), (kw * 10.0).round()), (43.0, 77.0), "{typed}");
    }
}

/// Random cases computed with Python 3 fractions.Fraction, from the NIST mile (1.609344 km)
/// and the EPA's 33.7 kWh per gallon. Fields: battery, start, target, price, power,
/// charging efficiency, consumption, fee. Results: kWh from the charger, km, hours, cost.
#[test]
fn python_reference() {
    for (unit, with_losses, [battery, start, target, price, power, efficiency, consumption, fee], [bought, km, hours, cost]) in [
        ("mi_per_kwh", false, ["63.1", "9", "75", "0.1291", "3.8", "96", "3.7", "0.48"], [43.38125, 247.98414, 11.416118, 6.080519]),
        ("mi_per_kwh", true, ["67.4", "37", "53", "0.8813", "7.4", "75.9", "2.2", "2.22"], [14.208169, 50.304828, 1.9200228, 14.741659]),
        ("km_per_kwh", false, ["72.8", "4", "65", "0.1986", "16.1", "85.8", "3.3", "2.89"], [51.757576, 146.5464, 3.2147563, 13.169055]),
        ("km_per_kwh", true, ["42.6", "14", "90", "0.1513", "16.7", "89.9", "5.5", "0.25"], [36.013348, 198.07341, 2.1564879, 5.698820]),
        ("kwh_per_100mi", false, ["52.6", "2", "85", "0.2681", "9.4", "85.7", "27.6", "2.76"], [50.942824, 254.5679, 5.4194493, 16.417771]),
        ("kwh_per_100mi", true, ["42", "36", "69", "0.3461", "4.6", "89.8", "38.6", "0.96"], [15.434298, 64.349989, 3.3552823, 6.301811]),
        ("kwh_per_100km", false, ["68.1", "6", "85", "0.1528", "16.4", "76.5", "28.8", "1.05"], [70.32549, 186.80208, 4.2881396, 11.795735]),
        ("kwh_per_100km", true, ["80.8", "34", "77", "0.5646", "13.9", "89.9", "24.6", "1.85"], [38.647386, 157.1032, 2.7803875, 23.670314]),
        ("wh_per_mi", false, ["60.6", "15", "100", "0.3445", "19.8", "94.9", "339.9", "0.41"], [54.278188, 243.88735, 2.7413226, 19.108836]),
        ("wh_per_mi", true, ["88.8", "19", "83", "0.8611", "10.7", "93.6", "423.8", "1.47"], [60.717949, 230.57118, 5.6745746, 53.754226]),
        ("wh_per_km", false, ["92.3", "4", "57", "0.8887", "12.7", "79.2", "285", "1.75"], [61.766414, 171.64561, 4.8634972, 56.641812]),
        ("wh_per_km", true, ["45.5", "31", "76", "0.1142", "19.1", "76.9", "286.5", "2.85"], [26.625488, 92.933639, 1.3940046, 5.890631]),
        ("mpge", false, ["88.6", "20", "71", "0.6237", "17.2", "87.7", "129.3", "2.33"], [51.523375, 318.14259, 2.9955451, 34.465129]),
        ("full_range_mi", false, ["37", "5", "67", "0.8267", "19.8", "92", "176.6", "0.31"], [24.934783, 176.21029, 1.2593325, 20.923585]),
        ("full_range_km", false, ["104.8", "19", "91", "0.7801", "9.2", "93.3", "516", "1.77"], [80.874598, 371.52, 8.7907172, 64.860274]),
    ] {
        let losses = if with_losses { "true" } else { "" };
        let e = go(&[
            ("battery", battery), ("start", start), ("target", target), ("price", price), ("charger_power", power), ("charging_efficiency", efficiency),
            ("consumption", consumption), ("consumption_unit", unit), ("consumption_includes_losses", losses), ("session_fee", fee),
        ]).unwrap();
        assert!((total(&e) - cost).abs() <= 0.005001, "{unit}: {} {cost}", total(&e));
        assert!(close(e.energy_from_charger_kwh, bought, 1e-7), "{unit}");
        assert!(close(e.range.unwrap().added_km, km, 1e-7), "{unit} {with_losses}");
        assert!(close(e.time.unwrap().hours, hours, 1e-7), "{unit}");
    }
}

#[test]
fn ambiguous_input_is_refused() {
    for (field, value, message) in [
        ("price", "17", "could be pence or cents"),
        ("price", "28", "Write 28p or 28 ct"),
        ("price", "1,500", "could be 1500 or 1.500"),
        ("price", "$1.500", "could be 1500 or 1.500"),
        ("price", "HUF 36,386", "could be 36386 or 36.386"),
        ("price", "$0.17/kW", "per kW, which is power"),
        ("price", "0.30/min", "price for time"),
        ("price", "0.20-0.30", "range"),
        ("session_fee", "€1,500", "could be 1500 or 1.500"),
        ("session_fee", "0.17/kWh", "Put a price per kWh in price"),
        ("start", "0.2", "could be 0.2% or 20%"),
        ("start", "0.00000001", "0.00000001 could be 0.00000001% or 0.000001%"),
        ("target", "0.8", "could be 0.8% or 80%"),
        ("target", "1", "could be 1% or 100%"),
        ("start", "20-80", "range"),
        ("start", "20 80", "not one number"),
        ("start", "20 kWh", "not a percentage"),
        ("battery", "1,000", "could be 1000 or 1.000"),
        ("battery", "75 kW", "is a power"),
        ("battery", "100 Ah", "amp-hours by the volts"),
        ("battery", "75000", "write 75000 Wh"),
        ("charger_power", "7.4 kWh", "amount of energy"),
        ("charger_power", "32 A", "volts and amps"),
        ("charger_power", "240 V", "volts and amps"),
        ("charger_power", "400 V 16 A", "not a usual single-phase voltage"),
        ("charger_power", "3 x 230 V 16 A", "For three phases"),
        ("charger_power", "level 2", "different powers"),
        ("charger_power", "7400", "write 7400 W"),
        ("consumption", "18", "has no unit"),
        ("consumption", "28 kWh/100", "per 100 km or per 100 miles"),
        ("consumption", "28 kWh", "has no distance"),
        ("consumption", "300 m", "miles or metres"),
        ("consumption", "100 mpg", "MPGe"),
        ("charging_efficiency", "10", "for losses of 10%, enter 90%"),
    ] {
        let error = go(&[&[(field, value)][..], &[("battery", "75"), ("price", "0.17")]].concat()).unwrap_err();
        assert!(error.contains(message), "{field} {value}: {error}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    let check = |field: &str, value: &str, note: &str, result: &dyn Fn(&Estimate) -> f64, expected: f64| {
        let e = with(&[(field, value), ("price", "1"), ("charger_power", "10"), ("consumption", "3 mi/kWh")]).unwrap();
        assert!(e.notes.iter().any(|n| n.contains(note)), "{field} {value}: {:?}", e.notes);
        assert!(close(result(&e), expected, 1e-6), "{field} {value}: {}", result(&e));
    };
    let added_mi = |e: &Estimate| e.range.as_ref().unwrap().added_mi;
    let added_km = |e: &Estimate| e.range.as_ref().unwrap().added_km;
    let kw = |e: &Estimate| e.time.as_ref().unwrap().power_kw;
    check("price", "17 ct", "read as 0.17 of the main unit", &total, 8.5);
    check("price", "28p", "read as £0.28", &total, 14.0);
    check("price", "$17", "unusually high", &total, 850.0);
    check("price", "28 kr", "If you mean öre", &total, 1400.0);
    check("price", "NOK 89", "If you mean öre", &total, 4450.0);
    check("price", "89 øre/kWh", "read as 0.89 of the main unit", &total, 44.5);
    check("price", "0,30", "decimal comma", &total, 15.0);
    check("price", "€0,30", "decimal comma", &total, 15.0);
    check("charger_power", "11,000 W", "read as 11000", &kw, 11.0);
    check("charger_power", "7.400 W", "read as 7400", &kw, 7.4);
    check("charger_power", "7,4", "decimal comma", &kw, 7.4);
    check("charger_power", "240V 40A", "single phase, 9.6 kW", &kw, 9.6);
    check("consumption", "1,200 km", "read as 1200", &added_km, 720.0);
    check("consumption", "4 m/kWh", "miles per kWh", &added_mi, 180.0);
    check("consumption", "120 MPGe", "includes charging losses", &added_mi, 178.041543);
    check("consumption", "0.3 mi/kWh", "unusual for a car", &added_mi, 13.5);
    assert_eq!(added_mi(&with(&[("consumption", "300 miles")]).unwrap()), 180.0);
    // The number and the list disagree.
    let e = with(&[("consumption", "20 kWh/100 km"), ("consumption_unit", "mi_per_kwh")]).unwrap();
    assert!(e.notes[0].contains("used kWh/100 km, as written"));
    assert_eq!(added_km(&e), 225.0);
    let e = go(&[("battery", "75"), ("charging_efficiency", "0.9")]).unwrap();
    assert_eq!(e.energy_from_charger_kwh, 50.0);
    assert!(e.notes[0].contains("0.9 was read as 90%"));
    assert!(e.notes[1].contains("assumed: start 20%, target 80%."));
    // With a percent sign, small levels are what they say.
    let e = go(&[("battery", "100"), ("start", "0.5%"), ("target", "1%"), ("charging_efficiency", "100")]).unwrap();
    assert_eq!(e.energy_into_battery_kwh, 0.5);
}

#[test]
fn errors() {
    for (field, value, message) in [
        ("battery", "", "battery is missing"),
        ("battery", "0", "from 0.1 to 1000 kWh"),
        ("battery", "-75", "negative"),
        ("battery", "\u{2212}75", "negative"),
        ("battery", "1001 kWh", "from 0.1 to 1000 kWh"),
        ("battery", "big", "has no number"),
        ("battery", "75 🔋", "not a unit"),
        ("battery", "７５", "has no number"),
        ("start", "100.1", "from 0 to 100"),
        ("start", "80", "must be below target (80%). target is empty"),
        ("target", "15", "must be below target (15%). start is empty"),
        ("price", "-0.05", "negative"),
        ("price", "€-0.05", "negative"),
        ("price", "free", "0 if it is free"),
        ("price", "0.3 XYZ", "not a currency"),
        ("price", "JPY 1000001", "from 0 to 1000000"),
        ("charger_power", "0", "from 0.1 to 1000 kW"),
        ("consumption", "0 mi/kWh", "from 0.1 to 1000 mi/kWh"),
        ("consumption", "4 miles", "from 5 to 5000"),
        ("consumption_unit", "miles", "Use one of: mi_per_kwh"),
        ("charging_efficiency", "101%", "from 50 to 100"),
        ("session_fee", "1", "needs a price"),
    ] {
        let error = go(&[(field, value), ("battery", "75")]).unwrap_err();
        assert!(error.contains(message), "{field} {value}: {error}");
    }
    for field in ["battery", "start", "target", "price", "charger_power", "car_max_power", "consumption", "consumption_unit", "charging_efficiency", "session_fee"] {
        let long = "é".repeat(MAX_CHARS + 1);
        assert!(go(&[(field, &long), ("battery", "75")]).unwrap_err().contains("At most 100 characters"), "{field}");
        assert!(go(&[(field, &long[..200]), ("battery", "75")]).is_err());
    }
}

#[test]
fn currencies() {
    let show = |price: &str, fee: &str| with(&[("price", price), ("session_fee", fee)]).map(|e| e.report().lines().next().unwrap().to_string());
    for (price, fee, cost) in [
        ("0.17", "", "Cost: 8.50"),
        ("$0.17/kWh", "$1", "Cost: $9.50"),
        ("$0.17", "1 USD", "Cost: $9.50"),
        ("0.17", "€1", "Cost: €9.50"),
        ("28p per kWh", "50p", "Cost: £14.50"),
        ("JPY 31", "", "Cost: JPY 1,550"),
        ("¥31", "", "Cost: ¥1,550"),
        ("VND 3000", "", "Cost: VND 150,000"),
        ("2.5 kr", "10 SEK", "Cost: 135.00 kr"),
        ("0", "", "Cost: 0.00"),
        ("0", "$2 per session", "Cost: $2.00"),
        ("IRR 1,000,000", "", "Cost: IRR 50,000,000"),
    ] {
        assert_eq!(show(price, fee).unwrap(), cost, "{price} {fee}");
    }
    assert!(show("€0.30", "$1").unwrap_err().contains("one currency"));
}

#[test]
fn the_lower_power_counts() {
    let e = with(&[("charger_power", "22 kW AC"), ("car_max_power", "11 kW")]).unwrap();
    assert_eq!(e.time.as_ref().unwrap().power_kw, 11.0);
    assert!(e.report().contains("the car's limit of 11 kW, below the charger's 22 kW"));
    assert!(e.notes.is_empty());
    let e = with(&[("charger_power", "50"), ("car_max_power", "150")]).unwrap();
    assert_eq!(e.time.as_ref().unwrap().power_kw, 50.0);
    assert!(e.notes[0].contains("slows down"));
    assert!(with(&[("car_max_power", "11")]).unwrap().notes[0].contains("charger_power is empty"));
}

#[test]
fn no_noise_in_the_numbers() {
    let e = go(&[("battery", "57.7"), ("start", "13"), ("target", "87"), ("price", "0.1"), ("charger_power", "2.3"), ("consumption", "16.1 kWh/100 km"), ("charging_efficiency", "100")]).unwrap();
    assert_eq!(e.energy_into_battery_kwh, 42.698);
    assert!(!e.report().contains("0000") && !e.report().contains("9999"), "{}", e.report());
    assert_eq!((duration(0.001), duration(0.999), duration(2.0), duration(20000.0)), ("less than 1 min".into(), "1 h".into(), "2 h".into(), "20,000 h".into()));
}

#[test]
fn a_fee_is_named_where_it_is_included() {
    let e = with(&[("price", "$0.17"), ("session_fee", "$5"), ("consumption", "3 mi/kWh")]).unwrap();
    assert!(e.summary.contains("costs $13.50 with the $5.00 session fee"), "{}", e.summary);
    assert!(e.report().contains("per 100 km, with the fee"), "{}", e.report());
    let e = with(&[("price", "$0.17"), ("consumption", "3 mi/kWh")]).unwrap();
    assert!(!e.summary.contains("fee") && !e.report().contains("fee"));
}
