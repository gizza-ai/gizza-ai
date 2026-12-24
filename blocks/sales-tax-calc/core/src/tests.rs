use super::*;

fn calc(amount: &str, rate: &str, mode: &str) -> Result<Tax, String> {
    calculate(&Input { amount, rate, mode, ..Input::default() })
}

fn ntg(amount: &str, rate: &str, mode: &str) -> [String; 3] {
    let t = calc(amount, rate, mode).unwrap_or_else(|e| panic!("{amount} {rate} {mode}: {e}"));
    [t.net, t.tax, t.gross]
}

fn notes(amount: &str, rate: &str, mode: &str) -> String {
    calc(amount, rate, mode).unwrap_or_else(|e| panic!("{amount} {rate} {mode}: {e}")).notes.join(" | ")
}

fn error(amount: &str, rate: &str) -> String {
    calc(amount, rate, "add").map(|t| t.summary).expect_err(&format!("{amount} at {rate}"))
}

/// Worked examples printed on the pages named, read on 2026-12-24.
#[test]
fn published_examples() {
    for (amount, rate, mode, net, tax, gross) in [
        // gov.uk, VAT Notice 700, 7.3.1: the VAT in £2.40 at 20% is 40 pence.
        ("2.40", "20", "remove", "2.00", "0.40", "2.40"),
        // gov.uk, VAT Notice 700, 16.7: example invoice.
        ("348.90", "20", "add", "348.90", "69.78", "418.68"),
        // calculatorsoup.com, reverse sales tax calculator.
        ("858", "7.25", "remove", "800.00", "58.00", "858.00"),
        ("1593.75", "6.25", "remove", "1500.00", "93.75", "1593.75"),
        // calculatorsoup.com, sales tax calculator.
        ("70", "6.5", "add", "70.00", "4.55", "74.55"),
        // omnicalculator.com, VAT and sales tax.
        ("50", "23", "add", "50.00", "11.50", "61.50"),
        ("45", "4", "add", "45.00", "1.80", "46.80"),
        // calkoo.com, VAT calculator.
        ("200", "21", "add", "200.00", "42.00", "242.00"),
        ("180", "20", "remove", "150.00", "30.00", "180.00"),
        // Omni's example the other way round: €11.50 is the 23% VAT on €50.
        ("11.50", "23", "from-tax", "50.00", "11.50", "61.50"),
    ] {
        assert_eq!(ntg(amount, rate, mode), [net, tax, gross], "{amount} {rate} {mode}");
    }
}

/// gov.uk, VAT Notice 700, 7.3.1: table of VAT fractions. The VAT in a gross price of
/// 100 × the denominator is 100 × the numerator.
#[test]
fn hmrc_vat_fractions() {
    for (rate, numerator, denominator) in [("5", 1, 21), ("8", 2, 27), ("10", 1, 11), ("12.5", 1, 9), ("15", 3, 23), ("17.5", 7, 47), ("20", 1, 6), ("25", 1, 5)] {
        assert_eq!(ntg(&format!("{denominator}00"), rate, "remove")[1], format!("{numerator}00.00"), "{rate}");
    }
}

/// HMRC manual VATREC12030: VAT of less than half a penny is rounded down, half a penny
/// or more is rounded up. streamlinedsalestax.org states the same for US sales tax: up
/// if the third decimal exceeds four.
#[test]
fn half_a_cent_rounds_up() {
    // 0.0045, 0.005 and 0.0055
    for (amount, tax) in [("0.09", "0.00"), ("0.10", "0.01"), ("0.11", "0.01")] {
        assert_eq!(ntg(amount, "5", "add")[1], tax, "{amount}");
    }
    // Exactly 1.005 and 14.975, which binary floating point puts below the half.
    assert_eq!(ntg("20.10", "5", "add")[1], "1.01");
    assert_eq!(ntg("100", "14.975", "add")[1], "14.98");
}

/// Computed with Python 3 `decimal` at 60 digits (ROUND_HALF_UP, ROUND_DOWN, ROUND_UP):
/// random amounts, rates, modes, rounding and decimals.
#[test]
fn python_decimal_reference() {
    for (amount, rate, mode, rounding, decimals, net, tax, gross) in [
        ("919533529", "9.975%", "add", "down", "0", "919533529", "91723469", "1011256998"),
        ("72894.9692", "8.875%", "add", "nearest", "4", "72894.9692", "6469.4285", "79364.3977"),
        ("509.4813", "0.333333%", "from-tax", "up", "4", "152844.5428", "509.4813", "153354.0241"),
        ("-573.14", "7.7%", "remove", "up", "2", "-532.16", "-40.98", "-573.14"),
        ("1461859078.75", "5%", "add", "nearest", "3", "1461859078.750", "73092953.938", "1534952032.688"),
        ("422285858464", "8.875%", "add", "down", "4", "422285858464.0000", "37477869938.6800", "459763728402.6800"),
        ("69075", "6.0625%", "from-tax", "down", "0", "1139381", "69075", "1208456"),
        ("-693315026296", "9.975%", "add", "down", "2", "-693315026296.00", "-69158173873.02", "-762473200169.02"),
        ("-4405.43", "19%", "from-tax", "up", "4", "-23186.4737", "-4405.4300", "-27591.9037"),
        ("53.49", "14.975%", "remove", "down", "2", "46.53", "6.96", "53.49"),
        ("18826555", "9.975%", "from-tax", "up", "2", "188737393.48", "18826555.00", "207563948.48"),
        ("-50853493002", "14.975%", "add", "nearest", "0", "-50853493002", "-7615310577", "-58468803579"),
        ("124678186.27", "6.0625%", "from-tax", "up", "2", "2056547402.39", "124678186.27", "2181225588.66"),
        ("11644.32", "150%", "add", "down", "2", "11644.32", "17466.48", "29110.80"),
        ("8046934", "6.0625%", "from-tax", "down", "0", "132732932", "8046934", "140779866"),
        ("67980.63", "6.0625%", "remove", "nearest", "3", "64094.878", "3885.752", "67980.630"),
        ("5566990035", "25.5%", "from-tax", "up", "0", "21831333471", "5566990035", "27398323506"),
        ("496012.006", "20%", "remove", "up", "3", "413343.338", "82668.668", "496012.006"),
        ("116.89", "0.333333%", "remove", "nearest", "2", "116.50", "0.39", "116.89"),
        ("19152163", "9.975%", "from-tax", "down", "0", "192001634", "19152163", "211153797"),
        ("79.34", "8.875%", "remove", "nearest", "2", "72.87", "6.47", "79.34"),
        ("851927001287", "20%", "add", "nearest", "2", "851927001287.00", "170385400257.40", "1022312401544.40"),
        ("340282", "14.975%", "add", "nearest", "2", "340282.00", "50957.23", "391239.23"),
        ("-73203639.59", "8.875%", "remove", "nearest", "3", "-67236408.349", "-5967231.241", "-73203639.590"),
    ] {
        let t = calculate(&Input { amount, rate, mode, rounding, decimals, ..Input::default() }).unwrap();
        assert_eq!([t.net.as_str(), &t.tax, &t.gross], [net, tax, gross], "{amount} {rate} {mode} {rounding} {decimals}");
    }
}

/// Decimals per currency: ISO 4217, compared with Intl.NumberFormat of Node.js.
#[test]
fn currency_sets_the_decimals() {
    for (amount, summary) in [
        ("$100", "$100.00 without tax, plus 10% tax, is $110.00"),
        ("100 eur", "100.00 EUR without tax, plus 10% tax, is 110.00 EUR"),
        ("100€", "100.00€ without tax, plus 10% tax, is 110.00€"),
        ("1.234,50 €", "1234.50 € without tax, plus 10% tax, is 1357.95 €"),
        ("USD100", "USD 100.00 without tax, plus 10% tax, is USD 110.00"),
        ("1980 JPY", "1980 JPY without tax, plus 10% tax, is 2178 JPY"),
        ("¥105", "¥105 without tax, plus 10% tax, is ¥116"),
        ("KWD 1.500", "KWD 1.500 without tax, plus 10% tax, is KWD 1.650"),
        ("Rs.500", "Rs500.00 without tax, plus 10% tax, is Rs550.00"),
        ("250 kr", "250.00 kr without tax, plus 10% tax, is 275.00 kr"),
        ("-$50", "-$50.00 without tax, plus 10% tax, is -$55.00"),
        ("$-50", "-$50.00 without tax, plus 10% tax, is -$55.00"),
        ("\u{2212}50", "-50.00 without tax, plus 10% tax, is -55.00"),
    ] {
        assert_eq!(calc(amount, "10", "add").unwrap().summary, summary, "{amount}");
    }
}

#[test]
fn separators_that_are_clear() {
    for (amount, net) in [
        ("1,234.50", "1234.50"),
        ("1.234,50", "1234.50"),
        ("1 234,50", "1234.50"),
        ("1\u{a0}234,50", "1234.50"),
        ("1\u{202f}234\u{202f}567,5", "1234567.50"),
        ("1'234.50", "1234.50"),
        ("1’234", "1234.00"),
        ("1,234,567", "1234567.00"),
        ("1.234.567", "1234567.00"),
        ("12,34,567.50", "1234567.50"),
        ("1,23,456", "123456.00"),
        ("49,99", "49.99"),
        ("49,9", "49.90"),
        ("0,125", "0.125"),
        ("0.125", "0.125"),
        (".5", "0.50"),
        ("1234.567", "1234.567"),
        ("1.4590", "1.459"),
        ("007", "7.00"),
    ] {
        assert_eq!(calc(amount, "0", "add").unwrap().net, net, "{amount}");
    }
    assert_eq!(notes("1\u{a0}234,50", "20", "add"), "");
}

/// Input with two meanings: refused, with how to write either one.
#[test]
fn ambiguous_input_is_rejected() {
    // 1500 in German, 1.5 in English.
    assert_eq!(error("1.500", "20"), "The amount 1.500 could be 1500 or 1.500. Write 1500 for the first, or 1.5000 for the second.");
    // A price of 1.5 dinar in Tunisia, or 1500.
    assert!(error("1,500 TND", "19").contains("could be 1500 or 1.500"));
    // 20% as a fraction, or 0.2%.
    assert_eq!(error("100", "0.2"), "The rate 0.2 could mean 0.2% or 20%. Write 0.2% for the first, or 20 for the second.");
    // Local rates below 1%: the message has the rates as typed, not their sum.
    assert_eq!(error("100", "0.5+0.5"), "The rates 0.5 + 0.5 could mean 0.5% + 0.5% or 50% + 50%. Write 0.5% + 0.5% for the first, or 50 + 50 for the second.");
    assert!(error("100", "0.0625 + 0,02").contains("0.0625% + 0,02% or 6.25% + 2%."));
    assert!(error("100", "600 + 500").contains("The rates add up to 1100%"));
    // Two amounts, or one with a space for thousands.
    assert_eq!(error("50 100", "19"), "\"50 100\" could be the number 50100 or 2 amounts. Write 50100 for one number, or enter one amount at a time.");
    assert!(error("10 200 300", "19").contains("10200300 or 3 amounts"));
    for two in ["1 500", "-50 100", "999 999"] {
        assert!(error(two, "19").contains("or 2 amounts"), "{two}");
    }
    // Negative, or just brackets.
    assert!(error("(50)", "20").contains("minus sign"));
    // Two amounts, or one with a stray space.
    for two in ["100, 200", "100 20", "1 50", "10 000 00", "1,2,3", "1,500,00"] {
        assert!(error(two, "20").contains("is not one number"), "{two}: {}", error(two, "20"));
    }
    // The VAT fraction, or a rate of 1 6th percent.
    assert!(error("100", "1/6").contains("belongs to 20%"));
    assert!(error("100", "7 1/4").contains("7.25"));
    // Two rates, or one with a decimal comma.
    assert!(error("100", "5, 9.975").contains("several to add up"));
    // With words, the mode could contradict the text.
    assert!(error("120 inc VAT", "20").contains("\"inc VAT\" in the amount is not a currency"));
    // Which number is the rate?
    assert!(error("20%", "100").contains("percentage as rate"));
}

/// Input with one usual meaning is read that way, and a note says so.
#[test]
fn chosen_reading_is_noted() {
    let t = calc("1,500", "20", "add").unwrap();
    assert_eq!((t.net.as_str(), t.gross.as_str()), ("1500.00", "1800.00"));
    assert_eq!(t.notes, ["1,500 was read as 1500, with a thousands comma. If you mean 1.500, write 1.5000."]);
    assert_eq!(notes("1 500 €", "20", "add"), "\"1 500\" was read as one number, 1500.");
    assert_eq!(notes("1 234,50", "20", "add"), "\"1 234,50\" was read as one number, 1234.50.");
    assert!(notes("100", "8,875", "add").contains("read as a decimal mark: 8.875%"));
    assert_eq!(calc("100", "8,875", "add").unwrap().tax, "8.88");
    assert!(notes("100", "1.2", "add").contains("If 1.2 is the factor for price with tax, the rate is 20."));
    assert_eq!(notes("100", "1.2%", "add"), "");
    assert_eq!(calc("100", "0.2%", "add").unwrap().tax, "0.20");
    assert_eq!(calc("100", "6.25 + 0.5", "add").unwrap().tax, "6.75");
    assert!(notes("¥1000", "10", "add").contains("read as yen"));
    assert!(notes("¥99.50", "13", "add").contains("read as yuan"));
    assert_eq!(calc("¥99.50", "13", "add").unwrap().gross, "112.44");
    assert!(notes("-50", "20", "add").contains("refund"));
    // Decimals make it yuan, also if they are zero. Python 3 `decimal`: 198.00 × 8% = 15.84.
    for amount in ["¥198.00", "198,00 ¥", "¥198.0"] {
        assert_eq!(ntg(amount, "8", "add"), ["198.00", "15.84", "213.84"], "{amount}");
        assert!(notes(amount, "8", "add").contains("read as yuan, because the amount has decimals. For yen write JPY."), "{amount}");
    }
    assert_eq!(ntg("¥1,980.00", "13", "add"), ["1980.00", "257.40", "2237.40"]);
    assert_eq!(ntg("¥198", "8", "add"), ["198", "16", "214"]);
    assert_eq!(ntg("198.00 JPY", "8", "add"), ["198", "16", "214"]);
    assert!(notes("1.4590", "20", "add").contains("Rounded to 3 decimals"));
}

/// The omnicalculator.com example in `published_examples`, with a plus sign.
#[test]
fn leading_plus() {
    for amount in ["+50", "+ 50", "+$50", "$+50", "+50 EUR"] {
        assert_eq!(ntg(amount, "23", "add"), ["50.00", "11.50", "61.50"], "{amount}");
    }
    assert_eq!(ntg("50", "+23", "add")[2], "61.50");
    assert_eq!(ntg("50", "+20 + 3", "add")[2], "61.50");
}

#[test]
fn wording() {
    assert!(notes("1.5 JPY", "10", "add").contains("Rounded to 1 decimal,"));
    let error = calculate(&Input { amount: "1.5", rate: "10", decimals: "0", ..Input::default() }).unwrap_err();
    assert!(error.starts_with("The amount has 1 decimal, so"), "{error}");
    // Python 3 `decimal`: -0.000001 × 1% = -1E-8, which is 0 with 6 decimals.
    for (amount, mode) in [("-0.000001", "add"), ("-0.000001", "remove"), ("-0", "add"), ("-0.00", "from-tax")] {
        let t = calc(amount, "1%", mode).unwrap();
        let bare_zero = |s: &str| s.split([' ', '\n']).any(|w| w.starts_with('-') && w.contains('0') && !w.contains(|c: char| ('1'..='9').contains(&c)));
        assert!(!bare_zero(t.report()), "{amount}: {}", t.report());
    }
    assert_eq!(calc("-0.000001", "1%", "add").unwrap().calculation, "tax = -0.000001 × 1 ÷ 100 ≈ 0, rounded to 0.000000");
}

/// NIST, physics.nist.gov/cuu/Uncertainty/combination.html: a constant factor leaves the
/// relative uncertainty as it is. Half a cent of 999999999999999 is 5e-18 of it, and so
/// is 500000 of the net: the net is as reliable as the tax.
#[test]
fn from_tax_error_is_relative_to_the_tax() {
    let t = calc("999999999999999", "0.000001%", "from-tax").unwrap();
    assert_eq!(t.net, "99999999999999900000000.00");
    assert!(t.notes[0].ends_with("up to 500000.00."), "{:?}", t.notes);
}

#[test]
fn several_rates() {
    // Quebec, GST 5% and QST 9.975%. On 10.10 they are 0.505 and 1.007475: together
    // 1.512475, but 0.51 + 1.01 = 1.52 rounded one by one. By hand.
    let t = calc("$10.10", "5% + 9.975%", "add").unwrap();
    assert_eq!((t.rate.as_str(), t.tax.as_str(), t.gross.as_str()), ("14.975", "1.51", "11.61"));
    assert_eq!(t.parts.iter().map(|p| format!("{} {}", p.rate, p.tax)).collect::<Vec<_>>(), ["5 0.51", "9.975 1.01"]);
    assert!(t.notes[0].contains("adds up to $1.52, not $1.51"), "{:?}", t.notes);
    let t = calc("114.98", "5+9.975", "remove").unwrap();
    assert_eq!([t.net.as_str(), &t.tax, &t.parts[0].tax, &t.parts[1].tax], ["100.00", "14.98", "5.00", "9.98"]);
    assert!(t.notes.is_empty(), "{:?}", t.notes);
}

#[test]
fn rounding_effects_are_explained() {
    // 9.99 ÷ 1.2 = 8.325. 8.32 × 1.2 = 9.984.
    let t = calc("£9.99", "20", "remove").unwrap();
    assert_eq!([t.net.as_str(), &t.tax, &t.gross], ["8.32", "1.67", "9.99"]);
    assert_eq!(t.calculation, "tax = 9.99 × 20 ÷ (100 + 20) = 1.665, rounded to 1.67");
    assert!(t.notes[0].starts_with("Adding 20% to £8.32 gives £9.98 after rounding, not £9.99."), "{:?}", t.notes);
    let t = calc("1.67", "20", "from-tax").unwrap();
    assert_eq!([t.net.as_str(), &t.gross], ["8.35", "10.02"]);
    assert_eq!(t.notes, ["If the tax was itself a rounded amount, the net can be off by up to 0.03."]);
    let down = calculate(&Input { amount: "105 JPY", rate: "10", rounding: "down", ..Input::default() }).unwrap();
    assert_eq!((down.tax.as_str(), down.calculation.as_str()), ("10", "tax = 105 × 10 ÷ 100 = 10.5, rounded down to 10"));
}

#[test]
fn zero_and_limits() {
    assert_eq!(ntg("0", "20", "add"), ["0.00", "0.00", "0.00"]);
    assert_eq!(ntg("-0", "20", "remove"), ["0.00", "0.00", "0.00"]);
    assert_eq!(ntg("100", "0", "remove"), ["100.00", "0.00", "100.00"]);
    assert_eq!(ntg("-0.01", "20", "add"), ["-0.01", "0.00", "-0.01"]);
    assert!(calc("5", "0", "from-tax").unwrap_err().contains("rate above 0"));
    // Largest values, by hand: 999999999999999 × 11.
    assert_eq!(ntg("999,999,999,999,999", "1000", "add")[2], "10999999999999989.00");
    assert_eq!(calc("999999999999999.999999", "0.000001%", "from-tax").unwrap().net, "99999999999999999999900.000000");
    assert!(error("1000000000000000", "20").contains("At most 15 digits"));
    assert!(error("0.30000000000000004", "20").contains("17 decimals"));
    assert!(error("100", "8.1234567").contains("7 decimals"));
    assert!(error("100", "1000.1").contains("at most 1000%"));
    assert_eq!(calc("100", "1+1+1+1+1+1+1+1+1+1", "add").unwrap().tax, "10.00");
    assert!(error("100", "1+1+1+1+1+1+1+1+1+1+1").contains("At most 10"));
    let long = format!("{}1", "0".repeat(MAX_CHARS - 1));
    assert_eq!(calc(&long, "20", "add").unwrap().net, "1.00");
    assert!(error(&format!("0{long}"), "20").contains("at most 100 characters"));
    assert!(error("100", &"é".repeat(200_000)).contains("rate is too long"));
}

#[test]
fn options() {
    let with = |mode, rounding, decimals| calculate(&Input { amount: "10.55", rate: "7", mode, rounding, decimals, ..Input::default() });
    assert_eq!(with("", "", "").unwrap().tax, "0.74");
    assert_eq!(with("add", "up", "").unwrap().tax, "0.74");
    assert_eq!(with("add", "down", "").unwrap().tax, "0.73");
    assert_eq!(with("add", "nearest", "4").unwrap().tax, "0.7385");
    assert_eq!(with("add", "nearest", "6").unwrap().gross, "11.288500");
    assert!(with("add", "", "1").unwrap_err().contains("at least 2"));
    for bad in ["7", "-1", "2.5", "x"] {
        assert!(with("add", "", bad).unwrap_err().contains("from 0 to 6"), "{bad}");
    }
    assert!(with("inclusive", "", "").unwrap_err().contains("remove (the amount includes tax)"));
    assert!(with("add", "floor", "").unwrap_err().contains("nearest, down or up"));
    assert!(with("from-tax", "up", "").unwrap().notes[1].contains("rounded to the nearest"));
}

#[test]
fn wrong_input_never_panics() {
    for text in ["", " ", "abc", "é", "é5", "5é", "１００", "٣", "🇳🇿 5", "$", "-", "--5", "-$-5", "5-", "–5", "5+", "++5", "+-5", "-+5", "+$-5", "+", "1e3", "100+20", "5.", "5,", ".", ",", "100.-", "$5$", "NaN", "1.5k", "100\n200", "\u{0}5", "5\u{301}", "zł", ",5,", "'5"] {
        assert!(calc(text, "20", "add").is_err(), "amount {text:?}");
    }
    for text in ["", "abc", "%", "+", "5+", "++5", "+-5", "5++5", "5%%", "%5", "-5", "\u{2212}5", "5.", "1.2.3", "５", "20 VAT", "5 9", "é%", "1e1"] {
        assert!(calc("100", text, "add").is_err(), "rate {text:?}");
    }
    assert!(error("100", "-5").contains("mode remove"));
    assert!(error("", "20").contains("amount is missing"));
    assert!(error("100", "").contains("No rate is assumed"));
}

#[test]
fn whole_report() {
    assert_eq!(
        calc("$1,000", "5 + 9.975", "add").unwrap().report(),
        "$1000.00 without tax, plus 14.975% tax, is $1149.75\n\n\
         Net (without tax): $1000.00\nTax (14.975%): $149.75\n  of which 5%: $50.00\n  of which 9.975%: $99.75\nGross (with tax): $1149.75\n\n\
         Calculation: tax = 1000 × 14.975 ÷ 100 = 149.75\n\n\
         Notes:\n- 1,000 was read as 1000, with a thousands comma. If you mean 1.000, write 1.0000."
    );
    assert!(calc("-10", "5 + 9.975", "add").unwrap().report().contains("  of which 5%: -0.50\n"));
}
