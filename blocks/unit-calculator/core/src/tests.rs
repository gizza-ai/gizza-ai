use super::*;

fn full(expression: &str, to: &str, measures: &str, digits: Option<u32>) -> Result<Solution, String> {
    solve(&Request { expression, to, measures, digits })
}

fn ask(expression: &str) -> Result<Solution, String> {
    full(expression, "", "", None)
}

fn result(expression: &str) -> String {
    ask(expression).map_or_else(|e| format!("error: {e}"), |s| s.result)
}

fn noted(expression: &str, text: &str) {
    let s = ask(expression).unwrap_or_else(|e| panic!("{expression}: {e}"));
    assert!(s.notes.iter().any(|n| n.contains(text)), "{expression}: {:?}", s.notes);
}

fn refused(expression: &str, text: &str) {
    match ask(expression) {
        Ok(s) => panic!("{expression} gave {} ({})", s.result, s.read_as),
        Err(e) => assert!(e.contains(text), "{expression}: {e}"),
    }
}

/// Source: NIST SP 811 (2008), appendix B.8, the table on nist.gov, read on 2026-12-31. The
/// columns are the expression, the target, the printed factor and the printed name. The value has
/// to agree with every printed digit. Units based on the US survey foot (acre) are left out: they
/// are obsolete since 2023, and the tool uses the international foot.
#[test]
fn nist_sp811_table() {
    let mut count = 0;
    for line in include_str!("nist_sp811.tsv").lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let (mantissa, _) = fields[2].split_once('e').unwrap();
        let digits = mantissa.len() - 1;
        let got = full(fields[0], fields[1], "", Some(digits as u32)).unwrap_or_else(|e| panic!("{line}: {e}")).value.unwrap();
        let want: f64 = fields[2].parse().unwrap();
        assert!((got / want - 1.0).abs() < 1e-12, "{line}: {got}");
        count += 1;
    }
    assert!(count > 100);
}

/// Source: GNU units 2.24 (Debian 2.24-1+deb13u1), run on 2026-12-31 on random expressions. Its
/// parsec is au/tan(1 arcsec); it was given the IAU 2012 definition 648000/pi au instead.
#[test]
fn gnu_units_expressions() {
    let mut count = 0;
    for line in include_str!("gnu_units.tsv").lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let want: f64 = fields[2].parse().unwrap();
        for text in [format!("{} in {}", fields[0], fields[1]), format!("{} -> {}", fields[0], fields[1])] {
            let got = full(&text, "", "", Some(15)).unwrap_or_else(|e| panic!("{line}: {e}")).value.unwrap();
            assert!((got / want - 1.0).abs() < 1e-9, "{line}: {got}");
        }
        count += 1;
    }
    assert!(count > 100);
}

#[test]
fn known_answers() {
    for (expression, want) in [
        // GNU units 2.24: 5 km + 3 mi = 9828.032 m; 60 mph * 2.5 hour = 150 mile.
        ("5 km + 3 mi in m", "9828.032 m"),
        ("60 mph * 2.5 h", "150 mi"),
        // GNU units 2.24: 1 kWh / (230 V) = 4.3478260869565 A hour.
        ("1 kWh / 230 V in Ah", "4.34782608696 Ah"),
        // SI Brochure (2019), 2.3.1: t/°C = T/K - 273.15.
        ("0 K in degC", "-273.15 °C"),
        // NIST SP 811 B.8: t/°C = (t/°F - 32)/1.8.
        ("212 degF in degC", "100 °C"),
        ("-40 degC in degF", "-40 °F"),
        // NIST SP 811 B.8, "mile per gallon": divide 235.215 by the number of miles per gallon.
        ("1 mpg in L/100 km", "235.214583333 L/(100 km)"),
        // SI Brochure (2019), table 8: 1 eV = 1.602 176 634e-19 J, 1 au = 149 597 870 700 m.
        ("1 eV in J", "1.602176634e-19 J"),
        ("1 au in km", "149597870.7 km"),
        // IEC 80000-13: 1 KiB = 1024 B, 1 byte = 8 bit.
        ("1 KiB in bit", "8192 bit"),
        // NIST Handbook 44, appendix C: 1 US gallon = 231 cubic inches, 4 quarts, 128 fluid ounces.
        ("1 US gal in in^3", "231 in^3"),
        ("1 US gal in US fl oz", "128 US fl oz"),
        // Weights and Measures Act 1985, schedule 1: 1 gallon = 4.54609 L, 1 pint = 20 fl oz.
        ("1 imp gal in L", "4.54609 L"),
        ("1 imp pt in imp fl oz", "20 imp fl oz"),
        // IAU 2015 B3 and B2 (2012): the light year is 9 460 730 472 580 800 m.
        ("1 ly in m", "9460730472580800 m"),
    ] {
        assert_eq!(result(expression), want, "{expression}");
    }
}

/// Inputs that a person can mean in two ways: refused with a way out, or named in a note.
#[test]
fn two_meanings() {
    // The word in: inch or conversion.
    assert_eq!(result("5 in in cm"), "12.7 cm");
    assert_eq!(result("5 cm in in"), "1.96850393701 in");
    assert_eq!(result("5 in cm"), "12.7 cm");
    noted("5 in cm", "“in” was read as inches");
    assert_eq!(result("5 ft 3 in cm"), "160.02 cm");
    assert_eq!(result("10 lbf in in N m"), "1.12984829028 N·m");
    assert_eq!(result("0.25 in %"), "25 %");
    noted("5 in * 3 in cm", "sign for a conversion");
    refused("10 lbf in", "the unit after “in” is missing");
    refused("5 km in m * 3", "before the conversion");
    refused("5 km in m / 3", "before the conversion");
    assert_eq!(result("1 kg*m/s^2 in lbf"), "0.2248089431 lbf");
    assert_eq!(result("9 m^2 in in * ft"), "1162.502325 in·ft");
    // 1/2 m
    assert_eq!(result("1/2 m"), "0.5 m");
    noted("1/2 m", "1/(2 m)");
    refused("1 / 2 m", "(1/2) m or 1/(2 m)");
    refused("1 / 50 Hz", "(1/50) Hz or 1/(50 Hz)");
    refused("1/20 ms in Hz", "1/(20 ms)");
    assert_eq!(result("2 1/2 ft in cm"), "76.2 cm");
    noted("2 1/2 ft in cm", "2 + 1/2");
    // The divisor
    assert_eq!(result("100 km / 50 km/h"), "2 h");
    noted("100 km / 50 km/h", "division by (50 km / h)");
    refused("100 km/50 km/h", "write 100 km / (50 km/h)");
    refused("10 J / 2 kg / K", "is unclear");
    noted("5 J/kg*K", "/(kg*K)");
    noted("5 W/m^2 K", "(m^2 K)");
    // Sums and products without an operator
    assert_eq!(result("5 ft 3 in"), "5.25 ft");
    refused("2 ft 3 ft", "write “+” to add");
    refused("5 m 3 s", "operator");
    // Separators
    assert_eq!(result("1,500 m in km"), "1.5 km");
    noted("1,500 m in km", "read as 1500");
    refused("1,5 m", "is unclear");
    refused("0,500 m", "is unclear");
    refused("1.500.000 m", "one decimal point");
    refused("1 500 m", "two numbers");
    // Upper and lower case
    assert_eq!(result("1 MW in mW"), "1000000000 mW");
    refused("1 mw in W", "MW (megawatt) or mW (milliwatt)");
    refused("5 MM", "Mm (megametre) or mm (millimetre)");
    noted("5 KM", "read as km");
    noted("5 KG", "read as kg");
    noted("5 kb", "for bytes");
    noted("5 ML", "megalitres");
    // Units with several sizes
    noted("1 gal", "“imp gal”");
    noted("1 pint", "“imp pt”");
    noted("1 cup", "metric cup");
    refused("1 ton", "short ton");
    refused("1 cwt", "long cwt");
    refused("1 kt", "knots or kilotonnes");
    noted("1 hp", "PS");
    noted("1 cal", "4.184 J");
    noted("1 yr", "365.25");
    noted("5' 3\"", "feet and inches");
    assert_eq!(result("5° 30' in deg"), "5.5 deg");
    // The same symbol for something else
    refused("50 ft lb in N m", "for the force write lbf");
    refused("12 oz in mL", "fl oz");
    refused("25 C in F", "degC and degF");
    refused("5 m + 30 s", "for minutes write min");
    noted("25 C", "for degrees Celsius");
    // Angles and cycles
    refused("sin(30)", "sin(30 deg) or sin(30 rad)");
    refused("50 Hz in rad/s", "1 turn");
    assert_eq!(result("60 rpm in Hz"), "1 Hz");
    noted("60 rpm in Hz", "one turn");
    assert_eq!(result("10 m/s / (2 m) in rad/s"), "5 rad/s");
    assert_eq!(result("10 m / 5 m/s * 2"), "4 s");
    assert_eq!(result("6ft 2in in cm"), "187.96 cm");
    // x^1/2
    refused("4 m^1/2", "x^(1/2)");
}

#[test]
fn temperatures() {
    assert_eq!(result("25 °C in °F"), "77 °F");
    assert_eq!(result("25 degrees Celsius to fahrenheit"), "77 °F");
    assert_eq!(result("20 degC in K"), "293.15 K");
    assert_eq!(result("-5 °C in K"), "268.15 K");
    refused("20 degC + 5 degC", "293.15 K + 5 delta_degC in degC");
    assert_eq!(result("293.15 K + 5 delta_degC in degC"), "25 °C");
    refused("30 degC - 20 degC", "303.15 K - 293.15 K");
    refused("70 degF - 10 K", "do not start at zero");
    refused("2 * 20 degC", "293.15 K");
    refused("100 J / 20 degC", "delta_degC");
    refused("(20 degC)^2", "293.15 K");
    refused("-300 degC in K", "below absolute zero");
    refused("-1 K in degF", "below absolute zero");
    refused("10 delta_degC in degF", "temperature difference");
    refused("20 degC in delta_degC", "temperature difference");
    noted("300 K in degC", "read as a temperature");
    // In a compound unit a degree is a difference. 1 Btu/(lb*degF) = 4186.8 J/(kg*K): NIST SP 811.
    assert_eq!(result("1 Btu/(lb*degF) in J/(kg*K)"), "4186.8 J/(kg·K)");
    assert_eq!(result("0.5 °C/W * 10 W"), "5 K");
    assert_eq!(result("0.9 °F/W * 10 W"), "9 delta_degF");
}

#[test]
fn dimensions_in_errors() {
    refused("5 km + 3 kg", "cannot add 3 kg (mass, kg) to 5 km (length, m)");
    refused("5 km in kg", "cannot convert 5 km (length, m) to kg (mass, kg)");
    refused("3 kg - 5", "a plain number");
    refused("20 kg + 10%", "multiply it by (1 + 10 %)");
    refused("20 ms in Hz", "reciprocal");
    refused("2^(3 m)", "exponent");
    refused("sin(3 kg)", "needs an angle");
    refused("1 cd in lm", "luminous");
    refused("5 m^2 in mpg", "cannot convert");
}

#[test]
fn powers_roots_functions() {
    assert_eq!(result("sqrt(2 * 9.81 m/s^2 * 10 m) in km/h"), "50.4257077293 km/h");
    assert_eq!(result("(1.75 m)^2"), "3.0625 m^2");
    assert_eq!(result("10 J / (2 kg*K)"), "5 J/(kg·K)");
    assert_eq!(result("100 km / 2 h"), "50 km/h");
    assert_eq!(result("9.81 m/s^2 * 80 kg"), "784.8 N");
    assert_eq!(result("5 nV/Hz^(1/2) * (100 Hz)^(1/2)"), "50 nV");
    assert_eq!(result("cbrt(27 L) in cm"), "30 cm");
    assert_eq!(result("sin(30 deg)"), "0.5");
    assert_eq!(result("cos(90 deg)"), "0");
    assert_eq!(result("tan(45 deg)"), "1");
    refused("tan(90 deg)", "no value");
    assert_eq!(result("asin(1/2) in deg"), "30 deg");
    assert_eq!(result("acos(-1) in deg"), "180 deg");
    assert_eq!(result("sin(2 pi * 50 Hz * 5 ms)"), "1");
    // Python 3.13: math.sin(math.radians(20)), math.atan2(3, 4), math.exp(-0.25), math.log(2), math.log10(2)
    assert_eq!(result("sin(20 deg)"), "0.342020143326");
    assert_eq!(result("atan(3/4) in rad"), "0.643501108793 rad");
    assert_eq!(result("exp(-5 min / (20 min))"), "0.778800783071");
    assert_eq!(result("ln(2)"), "0.69314718056");
    assert_eq!(result("log10(2)"), "0.301029995664");
    refused("log(5)", "ln and log10");
    refused("foo(5)", "unknown function");
    refused("sqrt(-4 m^2)", "negative");
    refused("asin(2)", "from -1 to 1");
}

#[test]
fn no_noise_in_numbers() {
    assert_eq!(result("0.1 m + 0.2 m"), "0.3 m");
    assert_eq!(result("sqrt(2)^2 m - 2 m"), "0 m");
    assert_eq!(result("1 in + 1 cm - 3.54 cm in m"), "0 m");
    assert_eq!(result("180 deg in rad"), "3.14159265359 rad");
    assert_eq!(result("pi rad in deg"), "180 deg");
    assert_eq!(result("1 TiB in B"), "1099511627776 B");
    assert_eq!(result("-5 ft 3 in in cm"), "-160.02 cm");
    assert_eq!(result("0 kg in lb"), "0 lb");
    let digits = |e: &str, d: u32| full(e, "", "", Some(d)).unwrap().result;
    assert_eq!(digits("123456 m", 3), "123000 m");
    assert_eq!(digits("2.5 m", 1), "3 m");
    assert_eq!(digits("-2.5 m", 1), "-3 m");
    // pi to 30 digits, OEIS A000796
    assert_eq!(digits("180 deg in rad", 30), "3.14159265358979323846264338328 rad");
    assert!(ask("1 mi in m").unwrap().exact && !ask("1 m in mi").unwrap().exact);
}

#[test]
fn several_target_units() {
    assert_eq!(result("1.75 m in ft + in"), "5 ft 8.89763779528 in");
    assert_eq!(result("1.8288 m in ft and in"), "6 ft 0 in");
    assert_eq!(result("100000 s in d + h + min + s"), "1 d 3 h 46 min 40 s");
    assert_eq!(result("-5400 s in h + min"), "-(1 h 30 min)");
    assert_eq!(full("1.828799 m", "ft + in", "", Some(3)).unwrap().result, "6 ft 0 in");
    assert_eq!(full("86399.99999 s in d + h + min + s", "", "", Some(4)).unwrap().result, "1 d 0 h 0 min 0 s");
    refused("1.75 m in in + ft", "from large to small");
    refused("1.75 m in ft + s", "cannot convert");
}

/// Food labels write Calories, and capitals are common for kN and Pa.
#[test]
fn everyday_capitals() {
    assert_eq!(result("2000 Calories in kJ"), "8368 kJ");
    assert_eq!(result("1 Calorie in J"), "4184 J");
    assert_eq!(result("2000 calories in kJ"), "8.368 kJ");
    noted("2000 Calories in kJ", "food calories");
    noted("2000 calories in kJ", "food labels is the kcal");
    noted("5 KN * 2 m", "kilonewtons");
    assert_eq!(result("3 PA in Pa"), "3 Pa");
}

#[test]
fn spellings() {
    for (a, b) in [
        ("5 square metres in cm^2", "5 m2 in cm²"),
        ("5 kilometers in miles", "5 km → mi"),
        ("3 N·m in J", "3 newton metres to J"),
        ("5 µm in mm", "5 um in mm"),
        ("5 μm in mm", "5 micrometres in mm"),
        ("10 Ω * 2 A", "10 ohm * 2 A"),
        ("60 miles per hour in km/h", "60 mph in kph"),
        ("5 kW-h in J", "5 kWh in J"),
        ("20% of 50 kg", "20 % * 50 kg"),
        ("what is 5 km in mi?", "5 km = ? mi"),
        ("6 US fluid ounces in mL", "6 US fl oz in mL"),
        ("5 m/s² in ft/s^2", "5 m*s⁻² in ft/s^2"),
    ] {
        let (x, y) = (result(a), result(b));
        assert_eq!(x.replace("mph", "").replace("km/h", ""), y.replace("km/h", ""), "{a} | {b}");
        assert!(!x.starts_with("error"), "{a}: {x}");
    }
    refused("5 kilometrs", "did you mean “kilometre”");
    refused("$5 / kg", "currency-converter");
}

#[test]
fn measures_and_target() {
    assert_eq!(full("1 gal", "L", "imperial", None).unwrap().result, "4.54609 L");
    assert_eq!(full("40 mpg in L/100 km", "", "imperial", None).unwrap().result, "7.0620234083 L/(100 km)");
    assert_eq!(full("1 US gal", "L", "imperial", None).unwrap().result, "3.785411784 L");
    assert!(full("1 cup", "mL", "imperial", None).unwrap_err().contains("metric cup"));
    assert!(full("1 gal", "L", "metric", None).unwrap_err().contains("us or imperial"));
    assert_eq!(full("10 lbf in", "N m", "", None).unwrap().result, "1.12984829028 N·m");
    assert_eq!(full("5 ft", "in m", "", None).unwrap().result, "1.524 m");
    assert_eq!(full("5 ft", "in", "", None).unwrap().result, "60 in");
    assert!(full("5 km in m", "cm", "", None).unwrap_err().contains("already has a target"));
    assert!(full("5 km to m", "cm", "", None).unwrap_err().contains("already has a target"));
    assert!(full("5 km", "5", "", None).unwrap_err().contains("not a unit"));
}

#[test]
fn limits_and_hostile_input() {
    refused("", "enter an expression");
    refused("   ", "enter an expression");
    let at = format!("1 m{}", "+1 m".repeat((MAX_CHARS - 3) / 4));
    assert!(ask(&at).is_ok());
    refused(&"1".repeat(MAX_CHARS + 1), "the limit is 2000");
    refused(&"é".repeat(MAX_CHARS + 1), "the limit is 2000");
    assert!(full("5 m", &"m".repeat(MAX_TARGET_CHARS + 1), "", None).is_err());
    refused(&format!("{}1{}", "(".repeat(41), ")".repeat(41)), "nested more than 40");
    assert_eq!(result(&format!("{}1 m{}", "(".repeat(40), ")".repeat(40))), "1 m");
    refused(&"-".repeat(1000), "more than 40 signs in a row");
    refused("1e2000 m", "too large");
    refused("9^9^9^9", "too large");
    refused("5 m / (3 - 3)", "division by 0");
    refused("0^0", "no value");
    for digits in [0, 31] {
        assert!(full("5 m", "", "", Some(digits)).is_err());
    }
    for text in ["é😀 5", "5 😀", "5 m😀", "İ ß ǆ", "\u{0}", "5 °", "°", "²", "m²²", "5 ′", "'", "%", "in", "in in", "in in in", "to", "5 to", "to m", "/", "5 /", "^2", "5^", "(", ")", "()", "sqrt", "sqrt(", "sqrt()", "SI", "5 SI", "5 m in SI + m", "1.", ".", "..", "1e", "1e+", "5 squared", "square", "5 square", "5 per", "per", "5 m in 0 m", "5 m in -1 m", "5 m in (", "x", "5 x", "=", "=?", "5 = ? m", "0x10", "5 _", "5 m_", "-", "+", "5 m--3 m", "\u{202e}5 m"] {
        // No panic; most of these are errors.
        let _ = ask(text);
        let _ = full("5 m", text, "imperial", Some(3));
    }
    assert_eq!(result("5 m--3 m"), "8 m");
}

/// Every symbol and name in the table is found, and means what the table says.
#[test]
fn the_table_is_consistent() {
    let mut context = Context::default();
    for (i, def) in units::UNITS.iter().enumerate() {
        for word in def.symbols.iter().chain(def.names) {
            let parsed = lex(&format!("1 {word}"), Measures::Us).unwrap_or_else(|e| panic!("{word}: {e}")).tokens;
            match (&parsed[1].tok, parsed.len()) {
                (Tok::Unit(unit, 1), 2) => assert_eq!((unit.def, unit.prefix.is_none()), (i, true), "{word}"),
                (Tok::In, 2) => assert_eq!(*word, "in"),
                _ if *word == "km/h" => {}
                other => panic!("{word}: {other:?}"),
            }
        }
        context.explain(units::Unit { def: i, prefix: None }).unwrap();
    }
}

/// What the tool prints can be entered again and means the same.
#[test]
fn results_can_be_entered_again() {
    for text in ["5 km + 3 mi", "60 mph * 2.5 h", "9.81 m/s^2 * 80 kg", "3 kg/m^3 * 2 m/s", "5 / (3 s)", "1 imp gal", "3 ft lbf", "7 W/(m^2*K)", "2 m^(1/2)", "20 degC", "100 J/(kg*K)", "3 sq ft"] {
        let first = ask(text).unwrap();
        for again in [&first.result, &first.read_as] {
            let second = ask(again).unwrap_or_else(|e| panic!("{text} -> {again}: {e}"));
            assert_eq!(second.si.as_ref().unwrap_or(&second.result), first.si.as_ref().unwrap_or(&first.result), "{text} -> {again}");
        }
    }
}

#[test]
fn page_text() {
    assert_eq!(
        report(&ask("5 km + 3 mi in ft").unwrap()),
        "≈ 32244.2 ft\n".replace("32244.2", "32244.1994751") + "\nRead as: (5 km + 3 mi) → ft\nIn SI units: 9828.032 m\nQuantity: length, m\n\nUnits\n  1 km (kilometre) = 1000 m\n  1 mi (mile) = 1609.344 m\n  1 ft (foot) = 0.3048 m"
    );
}

/// Large terms that cancel, and powers of numbers next to 1. Sources: (1 + 1/n)^n tends to e, OEIS
/// A001113; sqrt(2), OEIS A002193; ln 2, OEIS A002162; the others follow from x - x = 0.
#[test]
fn cancellation_keeps_the_digits() {
    let long = |e: &str| full(e, "", "", Some(30)).unwrap_or_else(|x| panic!("{e}: {x}")).result;
    for (expression, want) in [
        ("(1+1e-16)^(1e16)", "2.71828182846"),
        ("(1+1e-20)^(1e20)", "2.71828182846"),
        ("1.0000000000000001^10000000000000000", "2.71828182846"),
        ("(1+1e-300)^(1e300)", "2.71828182846"),
        ("sqrt(2) * 1e16 m - sqrt(2) * 1e16 m + 1 m", "1 m"),
        ("exp(40) - exp(40) + 1", "1"),
        ("1e17 m + sqrt(2) m - 1e17 m", "1.41421356237 m"),
        ("sin(45 deg)*1e17 - sin(45 deg)*1e17 + 3", "3"),
        ("ln(2)*1e300 - ln(2)*1e300 + 1e-300", "1e-300"),
    ] {
        assert_eq!(result(expression), want, "{expression}");
    }
    assert_eq!(long("1e200 + sqrt(2) - 1e200"), "1.41421356237309504880168872421");
    assert_eq!(long("(1+1e-40)^(1e40)"), "2.71828182845904523536028747135");
    assert_eq!(long("ln(2)"), "0.693147180559945309417232121458");
    // 0 is only shown if nothing above 1e-308 can be left, and with a note.
    assert_eq!(result("sqrt(2)^2 m - 2 m"), "0 m");
    noted("sqrt(2)^2 m - 2 m", "0, or closer to 0 than 1e-308");
    assert!(ask("1 m - 1 m").unwrap().notes.is_empty());
    let tiny = "((sqrt(2)*1e300 + exp(-690)) - sqrt(2)*1e300)";
    refused(&format!("1/{tiny} - 1/{tiny}"), "no digit of the rest is certain");
    refused("exp(-1000)", "too small");
    refused("1/(sqrt(2)^2 - 2)", "division by 0");
}

/// Python 3.13, module decimal with 90 digits. exp, ln and log10 are its functions, sin and cos
/// the recipes of its documentation, and 2 sin(asin(x)) and 2 tan(atan(x)) have to be 2 x.
#[test]
fn thirty_digits() {
    for (expression, want) in [
        ("exp(-0.25)", "0.778800783071404868245170266978"),
        ("exp(700)", "1.01423205473500450945532959523e304"),
        ("ln(0.1)", "-2.30258509299404568401799145468"),
        ("log10(7)", "0.845098040014256830712216258593"),
        ("sin(20 rad)", "0.912945250727627654376099983846"),
        ("cos(0.7 rad)", "0.764842187284488426255859990192"),
        ("3^2.7", "19.4190235197713378959945402438"),
        ("sqrt(7)", "2.64575131106459059050161575364"),
        ("sin(asin(0.99999999999)) * 2", "1.99999999998"),
        ("tan(atan(123456.789)) * 2", "246913.578"),
        ("sin(asin(-0.3)) * 2", "-0.6"),
    ] {
        assert_eq!(full(expression, "", "", Some(30)).unwrap().result, want, "{expression}");
    }
}

/// 1/2 pi has the two readings of 1/2 m.
#[test]
fn fractions_of_pi() {
    // pi/2, OEIS A019669; 10/(2 pi) = 1.5915494309189533..., from 1/(2 pi) in OEIS A086201.
    assert_eq!(result("1/2 pi"), "1.57079632679");
    noted("1/2 pi", "if pi belongs below the line, write brackets: 1/(2 pi)");
    refused("1 / 2 pi", "(1/2) pi or 1/(2 pi)");
    refused("1/2pi", "(1/2) pi or 1/(2 pi)");
    refused("2 pi / 3 pi", "is unclear");
    assert_eq!(result("1/(2 pi)"), "0.159154943092");
    assert_eq!(result("10 m / 2 pi"), "1.59154943092 m");
    noted("10 m / 2 pi", "division by (2 pi)");
}

#[test]
fn chained_and_misplaced_in() {
    let one = "only one conversion is possible";
    for text in ["5 km in m in cm", "5 kg in lb in oz", "5 km to mi to ft", "5 km in m to cm", "5 km to m in cm", "(5 km in m) in cm", "5 in in cm in mm"] {
        refused(text, one);
    }
    for text in ["5 km in m", "5 km in m in ft"] {
        assert!(full(text, "cm", "", None).unwrap_err().contains("already has a target"));
    }
    refused("50 Hz * 2 pi in rad/s", "cannot convert 50 Hz * 2 pi (frequency");
    refused("50 Hz * 2 pi in rad/s", "as in 2 pi rad");
    refused("5 km * 3 in kg", "cannot convert 5 km * 3 (length, m) to kg");
    // Mains frequency: omega = 2 pi * 50 Hz = 314.159... rad/s, the digits of pi.
    assert_eq!(result("50 Hz * 2 pi rad in rad/s"), "314.159265359 rad/s");
    assert_eq!(result("2 pi in deg"), "360 deg");
    refused("in m", "the value before “in” is missing");
    // Real products with inches still work: 1 lbf*in = 0.1129848 N*m, NIST SP 811 B.8.
    assert_eq!(full("1 lbf in in N m", "", "", Some(7)).unwrap().result, "0.1129848 N·m");
}

#[test]
fn nesting_is_named() {
    let tower = vec!["2"; 900].join("^");
    refused(&tower, "a chain of “^” has more than 40 levels");
    refused(&format!("{}1{}", "2^(".repeat(30), ")".repeat(30)), "brackets, “^” and signs");
    assert!(!ask(&tower).unwrap_err().contains("bracket"));
}

/// SI Brochure (2019), table 4: V = W/A, Ω = V/A, C = A s, N = kg m/s^2, J = N m, lm = cd sr, lx = lm/m^2.
#[test]
fn results_in_named_and_base_units() {
    for (expression, want) in [
        ("100 W / 12 V", "8.33333333333 A"),
        ("12 V / 4 ohm", "3 A"),
        ("1 C / 1 s", "1 A"),
        ("10 W / 2 A", "5 V"),
        ("100 J / 5 s", "20 W"),
        ("100 J / 50 N", "2 m"),
        ("10 N / (2 m/s^2)", "5 kg"),
        ("6 V*s / (2 V)", "3 s"),
        ("500 lx * 10 m^2", "5000 lm"),
        ("5 cd * 2 sr", "10 lm"),
        ("5 cd * 2 sr in SI", "10 lm"),
        ("100 km / 2 h", "50 km/h"),
        ("300 mi / 60 mph", "5 h"),
    ] {
        assert_eq!(result(expression), want, "{expression}");
    }
}

#[test]
fn unusual_readings_are_named() {
    noted("5 am", "read as attometres");
    noted("5 pm", "read as picometres");
    noted("7 pH", "picohenries");
    noted("5 Gs", "gigaseconds");
    noted("5 G", "gauss");
    noted("1 b", "read as bits");
    refused("1 b in m^2", "write barn");
    refused("5 G in m/s^2", "write gn");
    noted("5 km ++ 3 km", "“++” was read as “+”");
    noted("5 km +- 3 km", "“+-” was read as “-”");
    noted("5 m--3 m", "“--” was read as “+”");
    for clear in ["5 km - -3 km", "5 km + -3 km", "5 * -3 km", "-5 km"] {
        assert!(ask(clear).unwrap().notes.is_empty(), "{clear}");
    }
}

/// Factors: NIST SP 811 B.8 (troy ounce 3.110348 E-02 kg, survey foot 3.048006 E-01 m, survey mile
/// 1.609347 E+03 m, fluid ounce 2.957353 E+01 mL, cubic foot 2.831685 E-02 m^3, square inch
/// 6.4516 E+00 cm^2, inch 2.54 E+00 cm).
#[test]
fn common_phrases() {
    let seven = |e: &str| full(e, "", "", Some(7)).unwrap_or_else(|x| panic!("{e}: {x}")).result;
    for (expression, want) in [
        ("1 troy oz in kg", "0.03110348 kg"),
        ("1 survey foot in m", "0.3048006 m"),
        ("1 US survey feet in m", "0.3048006 m"),
        ("1 survey mile in m", "1609.347 m"),
        ("1 fl. oz in mL", "29.57353 mL"),
        ("1 fl. oz. in mL", "29.57353 mL"),
        ("1 cu. ft. in m^3", "0.02831685 m^3"),
        ("1 sq. in. in cm^2", "6.4516 cm^2"),
        ("1 in. in cm.", "2.54 cm"),
    ] {
        assert_eq!(seven(expression), want, "{expression}");
    }
    refused("5 N.m", "“.”");
}

#[test]
fn wording() {
    // 491.67 °R is the ice point 32 °F, NIST SP 811 B.8: t/°C = T/°R / 1.8 - 273.15.
    let s = ask("491.67 degR in degC").unwrap();
    assert_eq!(s.result, "0 °C");
    assert!(s.notes.iter().all(|n| !n.contains("kelvin")), "{:?}", s.notes);
    // IAU: 299792458 m/s * 365.25 d = 9460730472580.8 km; rounded to a whole number, not further.
    assert_eq!(result("1 light year in km"), "9460730472581 km");
    assert_eq!(full("1 light year in km", "", "", Some(14)).unwrap().result, "9460730472580.8 km");
}
