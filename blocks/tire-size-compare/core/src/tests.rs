use super::*;

fn compared(original_size: &str, new_size: &str, speed: &str, speed_unit: &str) -> Result<Comparison, String> {
    compare(&Input { original_size, new_size, speed, speed_unit })
}

fn pair(original: &str, new: &str) -> Comparison {
    compared(original, new, "60", "mph").unwrap_or_else(|e| panic!("{original}, {new}: {e}"))
}

/// Both fields the same.
fn one(size: &str) -> Comparison {
    pair(size, size)
}

fn error(size: &str) -> String {
    match compared("205/55R16", size, "", "") {
        Err(e) => e,
        Ok(c) => panic!("{size:?} was read as {}, {}", c.new.size, c.new.read_as),
    }
}

fn close(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!((actual - expected).abs() <= tolerance + 1e-9, "{what}: {actual}, expected {expected}");
}

// ---- Values from outside this code

/// ajdesigner.com/tire-size, three worked examples: diameters in inches, change in percent,
/// true speed at an indicated 60 mph.
#[test]
fn ajdesigner_examples() {
    for (old, new, d1, d2, percent, speed) in [
        ("225/45R17", "235/40R18", 24.972, 25.402, 1.72, 61.0),
        ("245/65R17", "265/70R17", 29.539, 31.606, 7.00, 64.2),
        ("225/45R17", "245/40R18", 24.972, 25.717, 2.98, 61.8),
    ] {
        let c = pair(old, new);
        close(c.original.dimensions.diameter_in, d1, 0.001, old);
        close(c.new.dimensions.diameter_in, d2, 0.001, new);
        close(c.change.diameter_percent, percent, 0.005, new);
        close(c.speedometer.true_speed, speed, 0.05, new);
        assert_eq!(c.speedometer.reads, "too low", "a larger tire drives faster than shown");
    }
}

/// omnicalculator.com/everyday-life/tire-size: P215/65R15 is 26 in, 81.7 in around, 776 turns
/// per mile, sidewall 139.75 mm. 195/65R15 to 195/85R15 is 12.3% and 30 mph becomes 33.69 mph.
#[test]
fn omni_examples() {
    let d = one("P215/65R15").new.dimensions;
    close(d.diameter_in, 26.0, 0.05, "diameter");
    close(d.circumference_in, 81.7, 0.05, "circumference");
    close(d.revolutions_per_mile, 776.0, 0.6, "revolutions");
    assert_eq!(d.sidewall_mm, Some(139.75));
    let c = compared("195/65R15", "195/85R15", "30", "mph").unwrap();
    close(c.change.diameter_percent, 12.3, 0.05, "percent");
    close(c.speedometer.true_speed, 33.69, 0.02, "speed");
}

/// inchcalculator.com/tire-size-calculator: worked example 245/40R18 (sidewall 98 mm, 25.72 in,
/// 80.8 in around, 784 turns per mile with rounded steps) and its size chart, in tenths of an
/// inch, which cuts 33.46 to 33.4.
#[test]
fn inch_calculator_chart() {
    let d = one("245/40R18").new.dimensions;
    assert_eq!(d.sidewall_mm, Some(98.0));
    close(d.diameter_in, 25.72, 0.005, "diameter");
    close(d.circumference_in, 80.8, 0.05, "circumference");
    close(d.revolutions_per_mile, 784.16, 0.3, "revolutions");
    for (size, inches) in [
        ("205/70R15", 26.3), ("215/75R15", 27.7), ("235/75R15", 28.9), ("265/70R15", 29.6), ("225/75R16", 29.3),
        ("235/85R16", 31.7), ("265/75R16", 31.6), ("285/75R16", 32.8), ("315/75R16", 34.6), ("345/75R16", 36.4),
        ("235/65R17", 29.0), ("255/80R17", 33.0), ("285/70R17", 32.7), ("315/70R17", 34.4), ("335/35R17", 26.25),
        ("265/60R18", 30.5), ("275/65R18", 32.1), ("305/70R18", 34.8), ("285/60R20", 33.4), ("295/55R20", 32.8),
        ("325/60R20", 35.3), ("345/30R20", 28.2),
    ] {
        close(one(size).new.dimensions.diameter_in, inches, 0.07, size);
    }
}

/// tiresize.com/comparison, reference charts: "155/70R13 = 21.5X6.1R13" and others.
#[test]
fn tiresize_charts() {
    for (size, diameter, width) in [
        ("155/70R13", 21.5, 6.1), ("165/65R13", 21.4, 6.5), ("185/60R13", 21.7, 7.3), ("225/50R13", 21.9, 8.9), ("255/40R13", 21.0, 10.0), ("165/55R14", 21.1, 6.5),
    ] {
        let d = one(size).new.dimensions;
        close(d.diameter_in, diameter, 0.05, size);
        close(d.width_in.unwrap(), width, 0.05, size);
    }
}

/// Council Directive 92/23/EEC, Annex II, Appendix 5: outer diameters in mm. Part A table 3,
/// part B tables 1, 3, 10, 14 and 21.
#[test]
fn directive_diameters() {
    for (size, mm) in [
        ("145R10", 492.0), ("125R12", 510.0), ("165R13", 596.0), ("175R13", 608.0), ("185R14", 650.0), ("195R14C", 666.0), ("205R16", 736.0),
        ("155SR15", 630.0), ("235R15", 752.0), ("175R16", 686.0), ("175R16C", 684.0), ("185R16", 698.0), ("185R16C", 700.0),
        ("7.50R16", 802.0), ("7.50R16C", 802.0), ("7.50R16LT", 808.0), ("7.00R16", 784.0), ("7.00R16C", 778.0), ("LT7.50-16", 808.0),
        ("10R22.5", 1020.0), ("11R22.5", 1050.0), ("11R24.5", 1100.0), ("12R22.5", 1084.0), ("10.00R20", 1052.0),
    ] {
        let c = one(size);
        assert_eq!(c.new.dimensions.diameter_mm, mm, "{size}");
        assert!(c.notes[0].contains("no profile in its name"), "{size}: {:?}", c.notes);
    }
}

/// The same directive, part A table 6: 31 x 10.50 R 15 is 775 mm and 33 x 12.50 R 15 is 826 mm,
/// about 12 mm below the nominal inches. The note says so.
#[test]
fn flotation_is_nominal() {
    for (size, listed) in [("31x10.50R15", 775.0), ("33x12.50R15", 826.0), ("30x9.50R15", 750.0)] {
        let c = one(size);
        close(c.new.dimensions.diameter_mm - listed, 12.0, 0.5, size);
        assert!(c.notes.iter().any(|n| n.contains("about 0.5 in (12 mm) less")), "{:?}", c.notes);
    }
}

/// Computed with Python 3 fractions.Fraction and 40-digit decimals from the definitions:
/// diameters in mm, circumference of the new tire, its turns per mile, turns per km of the
/// original, percent, true speed, and what is shown at that true speed.
#[test]
#[rustfmt::skip]
fn exact_arithmetic() {
    for (old, new, speed, v) in [
        ("165/55R22", "43x8.50R17", 35.0, [740.30, 1092.20, 3431.25, 469.0, 430.0, 47.53, 51.64, 23.72]),
        ("185/25R13", "145/40R13", 112.0, [422.70, 446.20, 1401.78, 1148.1, 753.0, 5.56, 118.23, 106.10]),
        ("44x8.50R16.5", "305/25R21", 112.0, [1117.60, 685.90, 2154.82, 746.9, 284.8, -38.63, 68.74, 182.49]),
        ("33x8.50R20", "215/55R14", 35.0, [838.20, 592.10, 1860.14, 865.2, 379.8, -29.36, 24.72, 49.55]),
        ("295/75R14", "44x13.50R16.5", 90.0, [798.10, 1117.60, 3511.04, 458.4, 398.8, 40.03, 126.03, 64.27]),
        ("28x12.50R15", "275/75R20", 112.0, [711.20, 920.50, 2891.84, 556.5, 447.6, 29.43, 144.96, 86.53]),
        ("265/70R19", "195/85R14", 60.0, [853.60, 687.10, 2158.59, 745.6, 372.9, -19.51, 48.30, 74.54]),
        ("35x12.50R18", "355/60R16", 35.0, [889.00, 832.40, 2615.06, 615.4, 358.1, -6.37, 32.77, 37.38]),
        ("39x9.50R17", "41x11.50R15", 35.0, [990.60, 1041.40, 3271.65, 491.9, 321.3, 5.13, 36.79, 33.29]),
        ("305/85R17", "235/70R19", 112.0, [950.30, 811.60, 2549.72, 631.2, 335.0, -14.60, 95.65, 131.14]),
        ("28x10.50R18", "145/25R23", 90.0, [711.20, 656.70, 2063.08, 780.1, 447.6, -7.66, 83.10, 97.47]),
        ("335/60R16", "335/50R12", 112.0, [808.40, 639.80, 2009.99, 800.7, 393.8, -20.86, 88.64, 141.51]),
        ("315/30R19", "35x9.50R16.5", 112.0, [671.60, 889.00, 2792.88, 576.2, 474.0, 32.37, 148.25, 84.61]),
        ("275/30R14", "295/45R14", 112.0, [520.60, 621.10, 1951.24, 824.8, 611.4, 19.30, 133.62, 93.88]),
    ] {
        let c = compared(old, new, &speed.to_string(), "km/h").unwrap();
        let (a, b, s) = (&c.original.dimensions, &c.new.dimensions, &c.speedometer);
        let actual = [a.diameter_mm, b.diameter_mm, b.circumference_mm, b.revolutions_per_mile, a.revolutions_per_km, c.change.diameter_percent, s.true_speed, s.shown_at_that_true_speed];
        assert_eq!(actual, v, "{old} to {new}");
    }
}

// ---- Reading sizes

#[test]
fn sidewall_forms() {
    for form in [
        "225/45R17", "P225/45ZR17 94W", "p225/45 zr 17 (94Y)", "225/45 R 17 XL", "225/45RF17", "225/45ZRF17 94W", "225/45/17", "225/45/R17", "225 45 17", "225 45 R17", "225-45-17", "225x45x17",
        "225/45R17 94W XL Extra Load", "  225/45r17  ", "225\u{a0}/ 45R\u{a0}17", "225/45R17, 94W", "225/45R17 94 W", "225/45R17 94W M+S",
    ] {
        let c = one(form);
        assert_eq!(c.new.dimensions.diameter_mm, 634.3, "{form}");
        assert_eq!(c.notes.len(), 2, "{form}: {:?}", c.notes);
    }
    for form in ["LT265/70R17", "LT265/70R17/E", "LT265/70R17 121/118S E", "265/70R17LT", "LT265/70R17E 10PR", "LT265/70R17 LOAD RANGE E"] {
        assert_eq!(one(form).new.dimensions.diameter_mm, 802.8, "{form}");
    }
    for form in ["31x10.50R15", "31X10.50R15LT", "31×10.50 R15LT/C", "31x10.50-15", "31 x 10.5 x 15", "31*10.5R15", "31/10.50R15", "31\"x10.50\"R15\"", "LT31x10.50R15 109Q"] {
        let d = one(form).new.dimensions;
        assert_eq!((d.diameter_mm, d.width_mm, d.sidewall_mm), (787.4, Some(266.7), Some(203.2)), "{form}");
    }
    // Truck, motorcycle, spare and rims in mm.
    for (form, mm) in [("315/80R22.5 156/150L", 1075.5), ("120/70ZR17 M/C (58W)", 599.8), ("60/100-12", 424.8), ("T125/70D17", 606.8), ("190/65HR390", 637.0), ("205/55VR16", 631.9)] {
        assert_eq!(one(form).new.dimensions.diameter_mm, mm, "{form}");
    }
}

/// The inputs a person could mean in two ways that are read, with a note.
#[test]
fn chosen_reading_is_noted() {
    for (size, mm, note) in [
        ("2254517", 634.3, "2254517 was read as 225/45R17"),
        ("22545R17", 634.3, "22545R17 was read as 225/45R17"),
        ("31x1050R15", 787.4, "1050 was read as 10.50 inches wide"),
        ("31x10,5R15", 787.4, "10,5 was read with a decimal comma"),
        ("245/680R19", 680.0, "read as the overall diameter in mm"),
        ("190/65HR390", 637.0, "the rim 390 was read as mm"),
        ("185R14", 650.0, "close to a profile of 80%"),
        ("750R16", 802.0, "750R16 was read as 7.50R16"),
        ("80,3 cm", 803.0, "80,3 was read as 80.3"),
        ("226/45R17", 635.2, "Check the number for a typing error"),
        ("225/45R17 Michelin Pilot Sport 4S", 634.3, "Not used, after the size: michelin pilot sport 4s"),
    ] {
        let c = one(size);
        assert_eq!(c.new.dimensions.diameter_mm, mm, "{size}");
        assert_eq!(c.notes.iter().filter(|n| n.contains(note)).count(), 1, "{size}: {:?}", c.notes);
    }
}

/// The inputs a person could mean in two ways that are refused.
#[test]
fn ambiguous_input_is_refused() {
    for (size, message) in [
        ("17", "a width, a rim or an overall diameter"),
        ("31", "a width, a rim or an overall diameter"),
        ("225", "a width, a rim or an overall diameter"),
        ("20 in", "could be the rim or the overall diameter"),
        ("17.5\"", "could be the rim or the overall diameter"),
        ("diameter 31", "has no unit"),
        ("31x105R15", "such as 31x10.50R15"),
        ("45/225R17", "Write 225/45R17"),
        ("10.50x31R15", "Write 31x10.50R15"),
        ("195R17", "such as 195/80R17"),
        ("185-14", "has no profile"),
        ("6.50R16", "6.50R16C, 6.50R16LT"),
        ("225/45R17 235/40R18", "Enter one tire size"),
        ("225/45R17 vs 235/40R18", "more than one size"),
        ("225/45R17 x 8", "a rim width does not belong"),
        ("225/45R17 8J", "could not be read"),
        ("225/45R17 18", "could not be read"),
    ] {
        let e = error(size);
        assert!(e.starts_with("new_size: ") && e.contains(message), "{size}: {e}");
    }
    assert_eq!(one("diameter 20 in").new.dimensions.diameter_mm, 508.0);
}

#[test]
fn unusable_sizes() {
    for (size, message) in [
        ("225/45", "the rim diameter is missing"),
        ("225/45R", "the rim diameter is missing"),
        ("225/45R17.3", "not a rim diameter"),
        ("225/45R31", "not a rim diameter"),
        ("225/0R17", "not a possible profile"),
        ("225/150R17", "not a possible profile"),
        ("0/45R17", "do not fit a tire size"),
        ("-225/45R17", "cannot be negative"),
        ("700x25C", "the rim diameter is missing"),
        ("27/65-18", "do not fit a tire size"),
        ("15x5R15", "at least 2 inches larger"),
        ("245/400R17", "at least 2 inches larger"),
        ("E78-14", "not supported"),
        ("MT90B16", "not supported"),
        ("٢٢٥/45R17", "no tire size was found"),
        ("é😀", "no tire size was found"),
        ("31x😀R15", "only one number"),
        ("399 mm", "from 400 to 1600 mm"),
        ("1601 mm", "from 400 to 1600 mm"),
        ("99999999999999999999999999", "only one number"),
        ("225/45R99999999999999999999", "not a rim diameter"),
    ] {
        let e = error(size);
        assert!(e.contains(message), "{size}: {e}");
    }
    assert!(compared("", "225/45R17", "", "").unwrap_err().contains("original_size is missing"));
    assert!(compared("225/45R17", "  ", "", "").unwrap_err().contains("new_size is missing"));
    let long = "é".repeat(MAX_CHARS + 1);
    assert!(error(&long).contains("At most 100 characters"));
    assert!(compared("225/45R17", "225/45R17", &long, "").unwrap_err().contains("At most 100 characters"));
    assert_eq!(one(&format!("225/45R17{}", " ".repeat(MAX_CHARS - 9))).new.size, "225/45R17");
}

/// The limits in the descriptions are the ones used.
#[test]
fn limits() {
    for size in ["50/15R4", "600/100R30", "60x30R30", "12x3R4", "225/45R300", "400/50R700", "400 mm", "1600 mm", "62.99 in"] {
        one(size);
    }
    for size in ["49/80R17", "605/45R17", "225/10R17", "225/105R17", "225/45R3.5", "225/45R30.5", "225/45R299", "225/45R701", "61x12R20", "33x31R15", "33x2.5R15"] {
        error(size);
    }
}

// ---- Speed

#[test]
fn speeds() {
    let read = |speed: &str, unit: &str| compared("225/45R17", "235/40R18", speed, unit).map(|c| (c.speedometer.shown, c.speedometer.unit, c.notes.iter().any(|n| n.starts_with("speed:"))));
    assert_eq!(read("", ""), Ok((60.0, "mph", false)));
    assert_eq!(read("100", "km/h"), Ok((100.0, "km/h", false)));
    assert_eq!(read("100 km/h", ""), Ok((100.0, "km/h", false)));
    assert_eq!(read("100 kph", "mph"), Ok((100.0, "km/h", true)));
    assert_eq!(read("62,5 mph", "mph"), Ok((62.5, "mph", true)));
    assert_eq!((read("1", ""), read("500", "")), (Ok((1.0, "mph", false)), Ok((500.0, "mph", false))));
    for bad in ["0", "-60", "501", "0.99", "fast", "60 70", "1,000", "60 m/s", "1e2", "NaN", "é", "60-70", ",", "1.2.3"] {
        assert!(read(bad, "mph").unwrap_err().starts_with("speed: "), "{bad}");
    }
    assert!(read("60", "knots").unwrap_err().contains("mph or km/h"));
}

#[test]
fn smaller_and_same() {
    let c = pair("235/40R18", "225/45R17");
    assert_eq!((c.speedometer.reads, c.change.diameter_percent), ("too high", -1.69));
    assert!(c.speedometer.true_speed < 60.0 && c.speedometer.error_percent > 0.0);
    // 2 x 200 x 50% and 2 x 250 x 40% are both 200 mm.
    let c = pair("200/50R15", "250/40R15");
    assert_eq!((c.speedometer.reads, c.change.diameter_percent, c.speedometer.true_speed), ("unchanged", 0.0, 60.0));
    assert!(c.summary.contains("same diameter") && !c.report().contains("-0"), "{}", c.report());
}

#[test]
fn warnings() {
    let has = |old: &str, new: &str, text: &str| pair(old, new).notes.iter().any(|n| n.contains(text));
    assert!(has("225/45R17 94W", "225/45R17 91V", "lower load index (91 instead of 94)"));
    assert!(has("225/45R17 94W", "225/45R17 91V", "lower speed rating (V instead of W)"));
    assert!(!has("225/45R17 91V", "225/45R17 94W", "lower"));
    // H (210 km/h) is faster than U (200 km/h).
    assert!(has("225/45R17 91H", "225/45R17 91U", "(U instead of H)"));
    // E is a load range here, not a speed rating.
    assert!(!has("LT265/70R17 121S", "LT265/70R17 121 E", "speed rating"));
    assert!(has("245/65R17", "265/70R17", "more than 3%"));
    assert!(!has("225/45R17", "245/40R18", "more than 3%"));
    assert!(has("225/45R17", "245/40R18", "needs other wheels"));
    assert!(has("225/45R17", "225/45R17", "about 3% higher"));
}

/// The change column is the difference of the two shown values.
#[test]
fn report() {
    let text = pair("225/45R17", "235/40R18").report();
    for line in [
        "235/40R18 is 1.72% larger in diameter than 225/45R17: at 60 mph on the speedometer you really drive 61 mph.",
        "To really drive 60 mph, the speedometer must show 59 mph.",
        "Diameter, in             24.97    25.40    +0.43     +1.7",
        "Circumference, mm         1993     2027      +34     +1.7",
        "Sidewall, in              3.99     3.70    -0.29     -7.2",
        "Revolutions per km         502      493       -9     -1.7",
        "True speed, mph        20.3  30.5  40.7  50.9  61.0  71.2  81.4",
        "- Speedometer error: -1.69% (shown speed compared with true speed)",
    ] {
        assert!(text.lines().any(|l| l == line), "{line}\n{text}");
    }
    let text = pair("803 mm", "265/70R17").report();
    assert!(text.lines().any(|l| l == "Width, mm                    ?      265        ?        ?"), "{text}");
}

#[test]
fn high_load_prefix_and_diameter_sign() {
    let one = |text: &str| size::parse("original_size", text, &mut Vec::new()).unwrap().unwrap().diameter_mm;
    assert_eq!(one("HL245/40R19"), one("245/40R19"));
    assert_eq!(one("Ø 803 mm"), 803.0);
}
