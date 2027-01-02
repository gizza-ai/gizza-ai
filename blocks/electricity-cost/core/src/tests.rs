//! Expected values come from published examples or a separate Python script, as named at
//! each test, not from this code.
use super::*;

fn input<'a>(power: &'a str, hours: &'a str, price: &'a str) -> Input<'a> {
    Input { power, hours_per_day: hours, price, ..Default::default() }
}

fn ok(i: &Input) -> Estimate {
    calculate(i).unwrap_or_else(|e| panic!("{} {} {}: {e}", i.power, i.hours_per_day, i.more_appliances))
}

fn list(text: &str) -> Result<Estimate, String> {
    calculate(&Input { price: "0.30", more_appliances: text, ..Default::default() })
}

/// Virginia Tech, publication 2901-9014, which reprints the method and the examples of the
/// US Department of Energy ("Estimating Appliance and Home Electronic Energy Use"):
/// a window fan, 200 W x 4 h x 120 days = 96 kWh x 8.5 cents = $8.16 a year;
/// a computer and monitor, (120 + 150) W x 4 h x 365 days = 394 kWh x 8.5 cents = $33.51.
#[test]
fn doe_examples() {
    let r = ok(&Input { days_of_use: "120/year", ..input("200 W", "4 h", "8.5 cents") });
    assert_eq!((r.per_year.kwh, r.per_year.cost), (96.0, 8.16));
    let r = ok(&input("270 W", "4", "$0.085"));
    assert_eq!((r.per_year.kwh, r.per_year.cost), (394.2, 33.51));
    let r = ok(&Input { price: "$0.085", more_appliances: "Computer: 120 W, 4 h\nMonitor: 150 W, 4 h", ..Default::default() });
    assert_eq!((r.per_year.kwh, r.per_year.cost), (394.2, 33.51));
}

/// The same publication: "divide the total time the refrigerator is plugged in by three".
/// So a third of the time at 24 h is 8 h at full power. 725 W is its table value.
#[test]
fn doe_refrigerator_rule() {
    let a = ok(&Input { duty_cycle: "1/3", ..input("725 W", "24 h", "$0.17") });
    let b = ok(&input("725 W", "8 h", "$0.17"));
    assert_eq!(a.per_year, b.per_year);
    assert!(a.notes.is_empty(), "{:?}", a.notes);
}

/// University of Alaska Fairbanks, EEM-00251: 60 W all year is 525 kWh (cut off, 525.6)
/// and about $120 at $0.23.
#[test]
fn alaska_example() {
    let r = ok(&input("60 W", "24 h", "$0.23"));
    assert_eq!((r.per_year.kwh, r.per_year.cost), (525.6, 120.89));
}

/// Examples printed on calculator pages: watts, time, price, kWh and cost of one day.
#[test]
fn published_days() {
    for (power, hours, price, kwh, cost) in [
        ("1000 W", "10 h", "0.28", 10.0, 2.80),    // omnicalculator.com/other/electricity-cost
        ("9,600 W", "4 h", "$0.18", 38.4, 6.91),   // inchcalculator.com/electricity-cost-calculator
        ("900 W", "10 min", "$0.20", 0.15, 0.03),  // thecalculatorsite.com, toaster
        ("1.5 kW", "1 h", "$0.20", 1.5, 0.30),     // thecalculatorsite.com, kettle
        ("700 W", "30 min", "$0.14", 0.35, 0.05),  // omnicalculator.com, single usage, vacuum
        ("1500 W", "1.5 h", "$0.16", 2.25, 0.36),  // omnicalculator.com, single usage, oven
        ("2000 W", "6 min", "$0.13", 0.2, 0.03),   // omnicalculator.com, single usage, kettle
    ] {
        let r = ok(&input(power, hours, price));
        // These pages print whole cents.
        assert_eq!((r.per_day.kwh, round(r.per_day.cost, 2)), (kwh, cost), "{power} {hours}");
    }
    // thecalculatorsite.com: five 10 W lamps for 6 h at $0.20 cost 6 cents a day.
    assert_eq!(ok(&Input { quantity: "5", ..input("10 W", "6 h", "$0.20") }).per_day.cost, 0.06);
}

/// miniwebtool.com: 1,500 W for 3 h a day at $0.18 is $24.64 a month (30.42 days).
/// rapidtables.com: 100 W for 5 h at 15 cents is $2.28 a month (30.4375 days there).
#[test]
fn published_months() {
    assert_eq!(ok(&input("1,500 W", "3 h", "$0.18")).per_month.cost, 24.64);
    assert_eq!(ok(&input("100 W", "5 h", "15 cents")).per_month.cost, 2.28);
}

/// The table of typical appliances on rapidtables.com: W, hours per day, kWh per day.
#[test]
fn published_table() {
    let rows = [
        (50, "24", 1.2), (40, "24", 0.96), (2000, "0.2", 0.4), (1100, "0.25", 0.275), (2400, "1", 2.4), (1500, "1", 1.5), (1200, "1", 1.2),
        (1000, "8", 8.0), (3500, "6", 21.0), (1500, "4", 6.0), (50, "8", 0.4), (4000, "3", 12.0), (3000, "1", 3.0), (1200, "0.25", 0.3),
        (150, "4", 0.6), (10, "24", 0.24), (10, "5", 0.05), (60, "5", 0.3), (1500, "0.15", 0.225), (7200, "1.5", 10.8),
    ];
    let mut text = String::new();
    for (watts, hours, kwh) in rows {
        assert_eq!(ok(&input(&format!("{watts} W"), hours, "1")).per_day.kwh, kwh, "{watts} W {hours} h");
        text += &format!("Appliance: {watts} W, {hours} h\n");
    }
    // The sum of the column.
    assert_eq!(list(&text).unwrap().per_day.kwh, 70.85);
}

/// Python 3 fractions.Fraction, rounded half up to 2 decimals, or 3 significant digits below 1; 365 days, a month is a twelfth of a year.
#[test]
fn reference_script() {
    for (power, hours, quantity, days, duty, price, day, month, year) in [
        ("1500 W", "20 min", "6", "365/year", "100%", "0.17", "0.51", "15.51", "186.15"),
        ("1500 W", "180 min", "1", "365/year", "100%", "0.17", "0.765", "23.27", "279.23"),
        ("2200 W", "90 min", "1", "120/year", "100%", "0.17", "0.184", "5.61", "67.32"),
        ("9 W", "1440 min", "1", "120/year", "100%", "0.17", "0.0121", "0.367", "4.41"),
        ("9 W", "20 min", "1", "120/year", "100%", "0.42", "0.000414", "0.0126", "0.151"),
        ("75 W", "180 min", "1", "365/year", "33%", "0.305", "0.0226", "0.689", "8.27"),
        ("150 W", "45 min", "1", "5/week", "100%", "0.17", "0.0137", "0.416", "4.99"),
        ("3600 W", "480 min", "6", "120/year", "33%", "0.1234", "2.31", "70.37", "844.41"),
        ("1500 W", "45 min", "1", "365/year", "100%", "0.305", "0.343", "10.44", "125.24"),
        ("850 W", "180 min", "6", "20/month", "33%", "0.1234", "0.41", "12.46", "149.53"),
        ("45 W", "5 min", "6", "5/week", "100%", "0.42", "0.00675", "0.205", "2.46"),
        ("3600 W", "90 min", "1", "20/month", "100%", "0.42", "1.49", "45.36", "544.32"),
    ] {
        let r = ok(&Input { power, hours_per_day: hours, price, quantity, days_of_use: days, duty_cycle: duty, more_appliances: "" });
        let expected: Vec<f64> = [day, month, year].iter().map(|v| v.parse().unwrap()).collect();
        assert_eq!(vec![r.per_day.cost, r.per_month.cost, r.per_year.cost], expected, "{power} {hours} {days}");
    }
}

/// EU energy label: kWh per year is the use of a year. By definition 45 kWh/1000 h is 45 W.
#[test]
fn energy_label() {
    for text in ["300 kWh/year", "300 kWh per year", "300 kWh/annum", "300 kwh a year", "25 kWh/month"] {
        let r = ok(&input(text, "", "€0.30"));
        assert_eq!((r.per_year.kwh, r.per_year.cost, r.per_month.cost), (300.0, 90.0, 7.5), "{text}");
        assert!(r.notes.is_empty(), "{:?}", r.notes);
        assert_eq!(r.appliances[0].power_w, None);
    }
    assert!(ok(&input("Fridge: 300 kWh/year", "24 h", "0.30")).notes.is_empty());
    assert_eq!(ok(&input("0.9 kWh/24h", "", "0.30")).per_year.kwh, 328.5);
    assert_eq!(ok(&input("45 kWh/1000 h", "4 h", "0.30")).per_day.kwh, 0.18);
    let r = ok(&Input { duty_cycle: "33%", ..input("300 kWh/year", "3 h", "0.30") });
    assert_eq!(r.per_year.kwh, 300.0);
    assert!(r.notes[0].contains("not used: hours of use, duty cycle"), "{:?}", r.notes);
}

#[test]
fn report_of_one() {
    let r = ok(&input("1500 W", "3 h", "$0.30"));
    assert_eq!(
        r.report(),
        "Cost per day: $1.35\nCost per month: $41.06\nCost per year: $492.75\n\
         Electricity: 4.5 kWh per day, 136.88 kWh per month, 1,642.5 kWh per year\n\n\
         - Appliance: 1,500 W for 3 h, every day\n- Cost per hour switched on: $0.45\n- Price: $0.30 per kWh\n\
         - A year is 365 days, and a month is a twelfth of that (30.42 days)"
    );
    assert_eq!(r.summary, "Appliance (1,500 W for 3 h, every day): $1.35 per day, $41.06 per month and $492.75 per year, using 1,642.5 kWh per year at $0.30 per kWh.");
    let r = ok(&Input { days_of_use: "2/week", quantity: "2", ..input("500 W", "1 h 30 min", "28p") });
    let text = r.report();
    assert!(ok(&input("Heater: 1500 W", "3 h", "$0.30")).report().contains("- Heater: 1,500 W for 3 h, every day"));
    // 1.5 kWh x 0.28 = 0.42 on a day of use, 104.29 times a year.
    for part in ["Cost per day of use: £0.42\n", "Cost per year: £43.80\n", "- 2 x Appliance: 500 W each for 1 h 30 min, 104.29 days a year", "Averaged over the whole year: £0.12 per day", "price: 28p was read as £0.28."] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

#[test]
fn report_of_several() {
    let r = ok(&Input { more_appliances: "Fridge: 150 W, 24 h, 33%\n\n6 x Lamp: 10 W, 5 h; TV, 100 W, 4 h, 5/week\nFreezer: 200 kWh/year", ..input("1500 W", "1 h", "€0.30") });
    let text = r.report();
    // 547.5 + 433.62 + 109.5 + 104.2857 + 200 kWh.
    assert_eq!(r.per_year.kwh, 1394.90571);
    for part in [
        "Cost per day: €1.15 on average over the year",
        "Cost per year: €418.47",
        "- Appliance in the first fields: €13.69 per month, €164.25 per year (39.2%): 1,500 W for 1 h, every day",
        "- Fridge: €10.84 per month, €130.09 per year (31.1%): 150 W for 24 h, drawing power 33% of that time, every day",
        "- 6 x Lamp: €2.74 per month, €32.85 per year (7.8%): 10 W each for 5 h, every day",
        "- TV: €2.61 per month, €31.29 per year (7.5%): 100 W for 4 h, 260.71 days a year",
        "- Freezer: €5.00 per month, €60.00 per year (14.3%): 200 kWh per year",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(r.notes.is_empty(), "{:?}", r.notes);
    assert!(r.summary.starts_with("10 appliances: €1.15 per day on average"), "{}", r.summary);
}

/// The same line in the ways people write it.
#[test]
fn list_forms() {
    for line in [
        "Lamp: 10 W, 5 h, x6, 5/week, 50%", "Lamp x6: 10W,5h,5 days/week,50%", "6 x Lamp, 0.01 kW, 300 min, 5 days a week, 1/2", "6x Lamp | 10 W each | 5 h/day | weekdays | 50 %",
        "Lamp\t10 watts\t5 hours\tqty 6\t5x/week\t50%", "50%, 5 per week, 6 pcs, 5:00, 10 W", "- Lamp: 10 W, 5 h, x6, 5/week, 50%", "Lamp: 10 W, 5 hours per day, 6x, 5 times a week, 50 percent",
    ] {
        let r = list(line).unwrap_or_else(|e| panic!("{line}: {e}"));
        // 10 W x 6 x 5 h x 50% = 0.15 kWh on 5 x 365 / 7 days.
        assert_eq!(r.per_year.kwh, 39.1071429, "{line}");
        assert_eq!(r.appliances[0].quantity, 6, "{line}");
    }
    assert_eq!(list("Heater: 1,500 W, 1,5 h").unwrap().per_day.kwh, 2.25);
    assert_eq!(list("Router: 10 W, 24/7").unwrap().per_day.kwh, 0.24);
    assert_eq!(list("Kühlschrank größe 🧊: 100 W, 8 h").unwrap().appliances[0].name.as_deref(), Some("Kühlschrank größe 🧊"));
}

#[test]
fn hours_and_days() {
    for (text, hours) in [("3", 3.0), ("0.5", 0.5), ("45 min", 0.75), ("1 h 30 min", 1.5), ("1h30", 1.5), ("1:30", 1.5), ("0:45", 0.75), ("7,5 h", 7.5), ("24/7", 24.0), ("24 hours per day", 24.0), ("2h/day", 2.0), ("36 s", 0.01), ("1440 min", 24.0), ("2 h daily", 2.0), ("half an hour", 0.5)] {
        assert_eq!(ok(&input("100 W", text, "0.30")).appliances[0].hours_per_day, Some(hours), "{text}");
    }
    for (text, days) in [("", 365.0), ("daily", 365.0), ("7/week", 365.0), ("365", 365.0), ("31/month", 365.0), ("30 days/month", 365.0), ("10 days a month", 120.0), ("120 days", 120.0), ("90 per year", 90.0), ("once a month", 12.0), ("every other day", 182.5), ("weekends", 104.285714), ("0.5/week", 26.0714286)] {
        assert_eq!(ok(&Input { days_of_use: text, ..input("100 W", "1 h", "0.30") }).appliances[0].days_per_year, days, "{text}");
    }
}

/// Text that a person could mean in two ways is refused, and the message says what to write.
#[test]
fn ambiguous_input_is_refused() {
    let base = || Input { days_of_use: "", ..input("1500 W", "3 h", "0.30") };
    for (i, message) in [
        // Price: cents or whole currency, thousands or decimals.
        (Input { price: "30", ..base() }, "Write 30 ct or 30p, or add the currency, such as JPY 30"),
        (Input { price: "$30", ..base() }, "write 30 ct or 30p. If it is right, write 3000 ct. For another currency with this sign, write its code, such as MXN 30"),
        (Input { price: "€17", ..base() }, "write 17 ct"),
        (Input { price: "1,500", ..base() }, "could be 1500 or 1.500"),
        (Input { price: "$0.30 ct", ..base() }, "has two units. Write $0.30 or 0.30 ct"),
        // Power: W or kW, energy or power, thousands or decimals.
        (Input { power: "2", ..base() }, "power: 2 could be 2 W or 2 kW"),
        (Input { power: "1.5", ..base() }, "1.5 could be 1.5 W or 1.5 kW"),
        (Input { power: "1.500 W", ..base() }, "could be 1500 or 1.500"),
        (Input { power: "2 kWh", ..base() }, "Write 2 kWh/year for the value on an energy label, or 2 kW"),
        (Input { power: "2 kW/h", ..base() }, "mixes power and energy"),
        (Input { power: "500 mW", ..base() }, "milliwatts or megawatts"),
        (Input { power: "1,234 kWh/day", ..base() }, "could be 1234 or 1.234"),
        (Input { power: "2 x Heater: 1500 W", ..base() }, "Enter it in quantity"),
        (Input { power: "Heater: 2", ..base() }, "could be 2 W or 2 kW"),
        (Input { power: "9000 BTU/h", ..base() }, "electrical input in W"),
        // Time: minutes or hours, a length or a time of day.
        (Input { hours_per_day: "30", ..base() }, "write 30 min"),
        (Input { hours_per_day: "12:30", ..base() }, "or a time of day"),
        (Input { hours_per_day: "3 h/week", ..base() }, "as days_of_use, such as 2/week"),
        // Days: per week, month or year.
        (Input { days_of_use: "5", ..base() }, "Write 5/week, 5/month or 5/year"),
        (Input { days_of_use: "20 days", ..base() }, "20 could be per month or year. Write 20/month or 20/year"),
        (Input { days_of_use: "2/day", ..base() }, "number of times per day"),
        // Duty cycle: percent or part, a part or hours.
        (Input { duty_cycle: "0.33", ..base() }, "could be 0.33% or 33%"),
        (Input { duty_cycle: "50/50", ..base() }, "Write 100% or 50%"),
        (Input { power: "2 x 60 W", ..base() }, "in quantity"),
        (Input { duty_cycle: "1", ..base() }, "could be 1% or 100%"),
        (Input { duty_cycle: "8 h", ..base() }, "enter it in hours_per_day"),
        // Fields that belong to no appliance.
        (Input { power: "", hours_per_day: "", quantity: "2", more_appliances: "TV: 100 W, 5 h", ..base() }, "belong to the appliance in power, which is empty"),
    ] {
        let e = calculate(&i).map(|r| r.report()).expect_err(message);
        assert!(e.contains(message), "{message}: {e}");
    }
    for (line, message) in [
        ("TV: 100, 5 h", "line 1: 100 has no unit"),
        ("TV: 100 W, 5", "line 1: 5 has no unit"),
        ("TV: 100 W, 5 h\nLamp: 5 W, 2 h, 3 days", "line 2, days_of_use: 3 could be per week, month or year"),
        ("TV: 100 W, 5 h, 0.5 W", "same kind of value twice"),
        ("2 x TV: 100 W, 5 h, x3", "two quantities"),
        ("TV: 100 W 5 h", "Put commas between the values"),
        ("TV 100 W 5 h", "has no power"),
        ("TV: 5 h", "has no power"),
        ("TV: 100 W", "has no time per day"),
        ("TV: 100 W, 5 h, old", "\"old\" was not understood"),
    ] {
        let e = list(line).map(|r| r.report()).expect_err(line);
        assert!(e.contains(message), "{line}: {e}");
    }
}

/// Where one reading is far more likely, it is used and named.
#[test]
fn chosen_reading_is_noted() {
    let base = || input("1500 W", "3 h", "0.30");
    for (i, note, kwh, price) in [
        (Input { power: "1,500 W", ..base() }, "1,500 was read as 1500", 4.5, 0.30),
        (Input { power: "1,5 kW", ..base() }, "1,5 was read as 1.5, with a decimal comma", 4.5, 0.30),
        (Input { power: "1,500 kW", ..base() }, "1,500 was read as 1.500, with a decimal comma", 4.5, 0.30),
        (Input { power: "1 500 W", ..base() }, "was read as one number, 1500", 4.5, 0.30),
        (Input { power: "230 V 2 A", ..base() }, "was read as 460 W. A label shows the highest current", 1.38, 0.30),
        (Input { price: "0,30 €", ..base() }, "0,30 was read as 0.30", 4.5, 0.30),
        (Input { price: "30 ct", ..base() }, "30 ct was read as 0.3 of the main unit", 4.5, 0.30),
        (Input { price: "0.30p", ..base() }, "very low. If you mean 0.3, write it without cents or pence", 4.5, 0.003),
        (Input { price: "$3", ..base() }, "is high for dollars", 4.5, 3.0),
        (Input { hours_per_day: "1:30", ..base() }, "was read as 1 h 30 min", 2.25, 0.30),
        (Input { hours_per_day: "1.30", ..base() }, "78 min. For 1 h 30 min write 1:30", 1.95, 0.30),
        (Input { hours_per_day: "15", ..base() }, "15 was read as hours. For minutes write 15 min", 22.5, 0.30),
        (Input { power: "12", ..base() }, "12 was read as watts. For kilowatts write 12 kW", 0.036, 0.30),
        (Input { days_of_use: "30/month", ..base() }, "was read as every day", 4.5, 0.30),
    ] {
        let r = ok(&i);
        assert!(r.notes.iter().any(|n| n.contains(note)), "{note}: {:?}", r.notes);
        assert_eq!((r.per_day.kwh, r.price_per_kwh), (kwh, price), "{note}");
    }
    let r = ok(&Input { days_of_use: "120", ..base() });
    assert!(r.notes[0].contains("120 days per year"));
    let r = list("3 lamps: 10 W, 5 h").unwrap();
    assert!(r.notes[0].contains("counted as one appliance") && r.notes[0].contains("\"3 x lamps\""), "{:?}", r.notes);
    assert!(list("60 W bulb: 60 W, 5 h\n32 inch TV: 50 W, 5 h").unwrap().notes.is_empty());
}

/// A fridge does not run all the time.
#[test]
fn always_on_is_noted() {
    for (power, hours, duty, noted) in [("150 W", "24 h", "", true), ("150 W", "24 h", "33%", false), ("150 W", "24 h", "100%", false), ("10 W", "24 h", "", false), ("1500 W", "8 h", "", false)] {
        let r = ok(&Input { duty_cycle: duty, ..input(power, hours, "0.30") });
        assert_eq!(r.notes.iter().any(|n| n.contains("Set duty_cycle")), noted, "{power} {hours} {duty}");
    }
    assert!(list("TV: 10 W, 1 h\nFridge: 150 W, 24 h").unwrap().notes[0].starts_with("more_appliances, line 2: counted as 150 W without a break for 24 h"));
}

#[test]
fn prices() {
    for (text, value, sign) in [
        ("0", 0.0, None), ("$0.17", 0.17, Some("$")), ("0.17 USD", 0.17, Some("USD")), ("€0.30/kWh", 0.3, Some("€")), ("0.30 € per kWh", 0.3, Some("€")), ("₹8/unit", 8.0, Some("₹")),
        ("¥31", 31.0, Some("¥")), ("2.50 kr", 2.5, Some("kr")), ("MXN 6", 6.0, Some("MXN")), ("$150 ARS", 150.0, Some("ARS")), ("27.69 pence", 0.2769, Some("£")), ("99999999 ct", 999_999.99, None), ("0,305", 0.305, None),
    ] {
        let r = ok(&input("1 kW", "1 h", text));
        assert_eq!((r.price_per_kwh, r.currency.as_deref()), (value, sign), "{text}");
    }
    assert!(ok(&input("1 kW", "1 h", "¥31")).report().contains("Cost per month: ¥943\n"));
    assert_eq!(ok(&input("1 kW", "1 h", "0")).appliances[0].share_percent, 100.0);
    for (text, message) in [("-0.30", "negative"), ("0.2-0.3", "range"), ("$150/MWh", "Divide it by 1000"), ("0.30/kW", "per kW"), ("0.50/day", "fixed charges"), ("abc", "could not be read"), ("0.30 xx", "not a currency"), ("JPY 1000001", "from 0 to 1000000 per kWh, not 1000001"), ("P 28", "not a currency")] {
        let e = calculate(&input("1 kW", "1 h", text)).expect_err(text);
        assert!(e.contains(message), "{text}: {e}");
    }
}

#[test]
fn limits() {
    let of = |power, hours, quantity, duty| calculate(&Input { quantity, duty_cycle: duty, ..input(power, hours, "0.30") });
    for (power, hours, quantity, duty) in [("0.01 W", "1 s", "1", "0.1%"), ("100 kW", "24 h", "10000", "100%"), ("1,000,000 kWh/year", "", "1", ""), ("100000", "24", "10,000", "1/1000")] {
        assert!(of(power, hours, quantity, duty).is_ok(), "{power} {:?}", of(power, hours, quantity, duty));
    }
    for (power, hours, quantity, duty, message) in [
        ("0", "1 h", "", "", "from 0.01 W to 100 kW"), ("100.01 kW", "1 h", "", "", "to 100 kW"), ("1500 kW", "1 h", "", "", "If you mean watts, write 1500 W"), ("-5 W", "1 h", "", "", "negative"),
        ("1000001 kWh/year", "", "", "", "From 0.01 to 1000000"), ("0.5 W", "0", "", "", "1 second to 24 hours"), ("10 W", "24 h 1 min", "", "", "24 hours"), ("10 W", "-1", "", "", "negative"),
        ("10 W", "1 h", "0", "", "from 1 to 10000"), ("10 W", "1 h", "10001", "", "from 1 to 10000"), ("10 W", "1 h", "1.5", "", "whole number"), ("10 W", "1 h", "", "0%", "from 0.1% to 100%"),
        ("10 W", "1 h", "", "101%", "use quantity"), ("10 W", "1 h", "", "3/2", "more than the whole time"), ("1e3 W", "1 h", "", "", "not a unit"), ("10-20 W", "1 h", "", "", "range"), ("10 W", "8am-5pm", "", "", "could not be read"),
    ] {
        let e = of(power, hours, quantity, duty).map(|r| r.report()).expect_err(message);
        assert!(e.contains(message), "{power} {hours}: {e}");
    }
    let days = |d| calculate(&Input { days_of_use: d, ..input("10 W", "1 h", "0.30") });
    for d in ["0", "0/week", "8/week", "32/month", "366", "366/year", "-1/week"] {
        assert!(days(d).is_err(), "{d}");
    }
    let e = calculate(&Input { quantity: "10000", ..input("100 kW", "24 h", "JPY 1000000") }).unwrap_err();
    assert!(e.contains("over 1,000,000,000,000"), "{e}");
    let line = "TV: 100 W, 5 h\n";
    assert_eq!(list(&line.repeat(200)).unwrap().appliances.len(), 200);
    assert!(list(&line.repeat(201)).unwrap_err().contains("At most 200 appliances"));
    assert!(list(&" ".repeat(20_001)).is_err());
    assert!(list(&format!("{}: 10 W, 1 h", "ü".repeat(60))).is_ok());
    assert!(list(&format!("{}: 10 W, 1 h", "ü".repeat(61))).unwrap_err().contains("At most 60"));
    assert!(calculate(&input(&"1".repeat(101), "1", "1")).unwrap_err().contains("too long"));
}

#[test]
fn missing_fields_are_named() {
    assert!(calculate(&Input::default()).unwrap_err().contains("Still needed: power"));
    let e = calculate(&input("1500 W", "", "")).unwrap_err();
    assert!(e.contains("hours_per_day") && e.contains("price") && !e.contains("power ("), "{e}");
    assert!(calculate(&Input { hours_per_day: "", ..input("300 kilowatt-hours/year", "", "0.30") }).is_ok());
    assert!(list(";;\n").unwrap_err().contains("has no appliance"));
}

/// Nothing may panic, whatever the text.
#[test]
fn hostile_text() {
    let bits = ["é😀", "½ h", "1", "1,5", ",", ".", ":", "/", "x", "×2", "２ W", "-", "%", " W", "kWh/", "per ", "24/7", "1:", ":3", "a", "İ", "\u{202e}", "$", "¥", "٣ W", "240vx3a", "Rs.", "|", "\t", "5 a week"];
    for a in bits {
        for b in bits {
            for c in bits {
                let text = format!("{a}{b}{c}");
                for i in [input(&text, "1 h", "0.30"), input("10 W", &text, "0.30"), input("10 W", "1 h", &text), Input { quantity: &text, days_of_use: &text, ..input("10 W", "1 h", "0.3") }, Input { days_of_use: &text, duty_cycle: "50%", ..input("10 W", "1 h", "0.3") }, Input { duty_cycle: &text, more_appliances: &text, ..input("10 W", "1 h", "0.3") }] {
                    let _ = calculate(&i);
                }
                let _ = list(&text);
                let _ = list(&format!("{text}: 10 W, 1 h, {b}"));
            }
        }
    }
}

/// Regression: "White lamp" and "Whirlpool" contain "wh", so the hours were not asked for
/// and 24 h were invented. A power in watts always needs the hours, wherever "wh" stands.
/// kWh/1000 h is watts too: Regulation (EU) 2019/2015 gives it for the on-mode of a lamp,
/// and EPREL lists a lamp of 4.00 W as 4 kWh/1000h.
#[test]
fn watts_need_the_hours() {
    let expected = calculate(&input("60 W", "", "0.2")).unwrap_err();
    assert_eq!(expected, "Still needed: hours_per_day (the time in use on one day, such as 3 h or 45 min).");
    for power in ["White lamp: 60 W", "Whirlpool washer: 500 W", "50 kWh/1000 h", "4 kWh/1000h", "50000 Wh/1000 h", "Lamp: 50 kWh per 1000 hours", "Old kWh meter: 60", "white: 120 V 1.5 A", "WH-1000: 0.06 kW"] {
        for hours in ["", " "] {
            assert_eq!(missing(&input(power, hours, "0.2")).as_ref(), Some(&expected), "{power}");
            assert_eq!(calculate(&input(power, hours, "0.2")).unwrap_err(), expected, "{power}");
        }
        let line = if power.contains(':') { power.replace("meter: 60", "meter: 60 W") } else { format!("Lamp: {power}") };
        assert!(list(&line).unwrap_err().contains("has no time per day"), "{line}");
    }
    // 4 W for 1000 h, over 365 days of 1000/365 h: the 4 kWh of the label.
    assert_eq!(ok(&Input { days_of_use: "100/year", ..input("4 kWh/1000h", "10 h", "0.2") }).per_year.kwh, 4.0);
    // A real label needs none, and a power that cannot be read is named first.
    for power in ["Whirlpool fridge: 300 kWh/year", "300 watt-hours/day", "25 kWh/month"] {
        assert!(ok(&input(power, "", "0.2")).notes.is_empty(), "{power}");
    }
    for (power, message) in [("White lamp: 2 kWh", "without a period"), ("White lamp: 2", "could be 2 W or 2 kW")] {
        assert!(calculate(&input(power, "", "0.2")).unwrap_err().contains(message), "{power}");
    }
}

/// Regression: 3/7 on a line was silently a duty cycle. 3 / 7 = 42.857143%.
#[test]
fn fractions_on_a_line() {
    for (part, message) in [
        ("3/7", "line 1: 3/7 could be 3 days a week or 42.857143% of the time in use. Write 3/week for the first, or 42.857143% for the second."),
        ("7/7", "Write 7/week for the first, or 100%"), ("20 / 30", "Write 20/month for the first, or 66.666667%"), ("10/31", "Write 10/month"), ("73/365", "Write 73/year for the first, or 20%"),
        ("10/7", "more than the whole time"), ("50/50", "Write 100% or 50%"),
    ] {
        let e = list(&format!("Kettle: 2 kW, 5 min, {part}")).map(|r| r.report()).expect_err(part);
        assert!(e.contains(message), "{part}: {e}");
    }
    // What the message says to write is accepted. 3 days a week are 156.43 a year.
    let r = list("Kettle: 2 kW, 5 min, 3/week").unwrap();
    assert_eq!((r.appliances[0].days_per_year, r.appliances[0].duty_cycle_percent), (156.428571, Some(100.0)));
    let r = list("Kettle: 2 kW, 5 min, 42.857143%").unwrap();
    assert_eq!((r.appliances[0].days_per_year, r.appliances[0].duty_cycle_percent), (365.0, Some(42.857143)));
    // Usual fractions get a note. With the days given as well, or in its own field, there is one reading.
    let r = list("Fridge: 150 W, 24 h, 1/3").unwrap();
    assert_eq!(r.notes, ["more_appliances, line 1: 1/3 was read as 33.333333% of the time in use. For days of use write them like 3/week or 120/year."]);
    assert!(list("Pump: 150 W, 8 h, 3/7, 5/week").unwrap().notes.is_empty());
    assert!(ok(&Input { duty_cycle: "3/7", ..input("150 W", "8 h", "0.3") }).notes.is_empty());
}

/// Regression: prices with three decimals were refused in most currencies. Eurostat
/// nrg_pc_204 (households, 2500 to 4999 kWh, all taxes): Poland 1.0640 zl in 2024-S2,
/// Denmark 1.7748 kr in 2026-S1. 1 kWh a day: 365 x 1.064 = 388.36, 365 x 1.775 = 647.875.
/// Vietnam (EVN, November 2026): from 1,901 dong. 365 x 1901 = 693,865.
#[test]
fn three_decimal_prices() {
    for (text, price, year) in [
        ("1.064 zł", 1.064, 388.36), ("PLN 1.064", 1.064, 388.36), ("1.775 kr", 1.775, 647.88), ("DKK 1.775", 1.775, 647.88), ("1.775 kr./kWh", 1.775, 647.88), ("1.875 kr", 1.875, 684.38), ("₹1.875", 1.875, 684.38),
        ("VND 1,901", 1901.0, 693_865.0), ("1901 ₫", 1901.0, 693_865.0),
    ] {
        let r = ok(&input("1 kW", "1 h", text));
        assert_eq!((r.price_per_kwh, r.per_year.cost), (price, year), "{text}");
        assert!(r.notes.is_empty(), "{text}: {:?}", r.notes);
    }
    for (text, price, note) in [("1,775 kr", 1.775, "with a decimal comma"), ("VND 1.901", 1901.0, "with a thousands separator")] {
        let r = ok(&input("1 kW", "1 h", text));
        assert_eq!(r.price_per_kwh, price);
        assert!(r.notes[0].contains(note), "{:?}", r.notes);
    }
    // Pesos and dollars share a sign, and in yen neither reading is usual.
    for text in ["$1.050", "1.875", "JPY 1,500"] {
        assert!(calculate(&input("1 kW", "1 h", text)).unwrap_err().contains("could be"), "{text}");
    }
    assert!(calculate(&input("1 kW", "1 h", "1,500")).unwrap_err().ends_with("From 5 a price needs its currency too, such as JPY 31."));
}

/// Regression: 28p worked and 28 P did not. 100 pence are a pound.
#[test]
fn units_in_capitals() {
    for text in ["28p", "28 P", "28P/kWh", "28 Pence", "£0.28", "0.28 gbp"] {
        let r = ok(&input("1 kW", "1 h", text));
        assert_eq!((r.price_per_kwh, r.per_day.cost), (0.28, 0.28), "{text}");
    }
    assert!(ok(&input("1 kW", "1 h", "28 P")).notes[0].contains("28 P was read as £0.28"));
    assert_eq!(ok(&input("1 kW", "1 h", "28 CT")).price_per_kwh, 0.28);
    for (text, sign) in [("2.50 KR", "kr"), ("2,50 Kr.", "kr"), ("40 FT", "Ft"), ("1.10 ZŁ", "zł"), ("RS 8", "Rs"), ("Rs.8", "Rs."), ("us$0.17", "US$")] {
        assert_eq!(ok(&input("1 kW", "1 h", text)).currency.as_deref(), Some(sign), "{text}");
    }
    assert!(calculate(&input("1 kW", "1 h", "£0.28 P")).unwrap_err().contains("two units"));
}

/// Regression: 1000001 was answered with "write JPY 1000001", which is refused too. The
/// limit comes first, and nothing outside the limits of a field is suggested.
#[test]
fn suggestions_are_accepted() {
    for text in ["1000001", "$1000001", "JPY 1000001", "100000001 ct", "100000001p", "9999999999"] {
        let e = calculate(&input("1 kW", "1 h", text)).unwrap_err();
        assert!(e.starts_with("price must be from 0 to 1000000 per kWh, not ") && !e.contains("Write"), "{text}: {e}");
    }
    assert!(ok(&input("1 W", "1 h", "JPY 1000000")).notes.is_empty());
    for (i, message) in [
        (input("0.005", "1 h", "0.3"), "power: 0.005 could be 0.005 kW. Write"),
        (input("0.000001", "1 h", "0.3"), "from 0.01 W to 100 kW"),
        (input("500 kWh", "1 h", "0.3"), "Write 500 kWh/year for the value on an energy label."),
        (input("500 Wh", "1 h", "0.3"), "Write 500 Wh/year for the value on an energy label, or 500 W if"),
        (input("1 kW", "1500", "0.3"), "a day has 24 hours, not 1500."),
        (Input { duty_cycle: "0.05", ..input("1 kW", "1 h", "0.3") }, "0.05 could be 5%. Write"),
        (Input { duty_cycle: "0.0005", ..input("1 kW", "1 h", "0.3") }, "from 0.1% to 100%"),
    ] {
        let e = calculate(&i).unwrap_err();
        assert!(e.contains(message), "{message}: {e}");
        assert!(!e.contains("1500 min") && !e.contains("500 kW "), "{e}");
    }
}

/// Regression: small amounts lost up to half their value to rounding. By hand:
/// 0.06 kW x 0.20 = 0.012 an hour, x 4 h = 0.048 a day; 0.1 kW x 5 h x 15 ct = 7.5 cents;
/// 0.06 kW x 31 yen = 1.86 yen; 1 kW x 1 h x 0.5 = 0.50.
#[test]
fn small_amounts() {
    let r = ok(&input("60", "4", "0.2"));
    let a = &r.appliances[0];
    // 87.6 kWh a year: 17.52, a month 1.46.
    assert_eq!((a.cost_per_hour, a.cost_per_day_of_use, a.cost_per_month, a.cost_per_year, r.per_day.cost), (Some(0.012), 0.048, 1.46, 17.52, 0.048));
    assert!(r.report().contains("Cost per hour switched on: 0.012\n"));
    let r = ok(&input("100 W", "5 h", "$0.15"));
    assert_eq!(r.per_day.cost, 0.075);
    assert!(r.report().starts_with("Cost per day: $0.075\n") && r.summary.contains("$0.075 per day"));
    let r = ok(&input("60 W", "1 h", "JPY 31"));
    assert_eq!(r.appliances[0].cost_per_hour, Some(1.86));
    for (price, day) in [("0.5", "0.50"), ("$1", "$1.00"), ("0", "0.00"), ("JPY 31", "JPY 31"), ("$0.9999", "$1.00"), ("JPY 1234", "JPY 1,234"), ("2.5 kr", "2.50 kr")] {
        assert!(ok(&input("1 kW", "1 h", price)).report().starts_with(&format!("Cost per day: {day}\n")), "{price}: {}", ok(&input("1 kW", "1 h", price)).report());
    }
}
