use super::*;

fn with(odds: &str, odds_format: &str, mode: &str, stake: &str) -> Result<Odds, String> {
    calculate(&Input { odds, odds_format, mode, stake })
}

fn convert(odds: &str) -> Odds {
    with(odds, "", "", "").unwrap_or_else(|e| panic!("{odds}: {e}"))
}

fn error(odds: &str) -> String {
    with(odds, "", "", "").err().unwrap_or_else(|| panic!("{odds} was accepted"))
}

fn decimals(o: &Odds) -> Vec<f64> {
    o.values.iter().map(|v| v.forms.decimal).collect()
}

fn has_note(o: &Odds, part: &str) -> bool {
    o.notes.iter().any(|n| n.contains(part))
}

/// A published number, rounded to as many decimals as were printed.
fn printed(v: f64, text: &str) {
    let places = text.split_once('.').map_or(0, |(_, d)| d.len());
    assert_eq!(format!("{v:.places$}"), text);
}

// ---- Values published elsewhere --------------------------------------------------------

/// Conversion table of https://www.thespread.com/betting-tools/odds-converter/ (read 2027-01-01).
#[test]
fn table_of_thespread() {
    for (american, decimal, fractional, probability) in [
        ("-500", "1.20", "1/5", "83.33"), ("-300", "1.33", "1/3", "75.00"), ("-200", "1.50", "1/2", "66.67"), ("-150", "1.67", "2/3", "60.00"),
        ("-125", "1.80", "4/5", "55.56"), ("-120", "1.83", "5/6", "54.55"), ("-110", "1.91", "10/11", "52.38"), ("-105", "1.95", "20/21", "51.22"),
        ("+100", "2.00", "1/1", "50.00"), ("+110", "2.10", "11/10", "47.62"), ("+120", "2.20", "6/5", "45.45"), ("+150", "2.50", "3/2", "40.00"),
        ("+200", "3.00", "2/1", "33.33"), ("+250", "3.50", "5/2", "28.57"), ("+300", "4.00", "3/1", "25.00"), ("+500", "6.00", "5/1", "16.67"),
    ] {
        for text in [american, fractional] {
            let o = convert(text);
            let f = &o.values[0].forms;
            printed(f.decimal, decimal);
            printed(f.implied_probability_percent, probability);
            assert_eq!((f.fractional.as_deref(), f.american.as_str()), (Some(fractional), american), "{text}");
        }
    }
}

/// Table and text of https://en.wikipedia.org/wiki/Fixed-odds_betting: 1/100 = 1.01 = -10000 =
/// 99.01%; 1/9 = 1.11 = -900 = 90.00%; 9/1 = 10.00; 100/1 = 101.00 = +10000 = 0.99%.
#[test]
fn table_of_wikipedia() {
    for (fractional, decimal, american, probability) in [("1/100", "1.01", "-10000", "99.01"), ("1/9", "1.11", "-900", "90.00"), ("9/1", "10.00", "+900", "10.00"), ("100/1", "101.00", "+10000", "0.99"), ("1/4", "1.25", "-400", "80.00"), ("4/1", "5.00", "+400", "20.00")] {
        let o = convert(fractional);
        let f = &o.values[0].forms;
        printed(f.decimal, decimal);
        printed(f.implied_probability_percent, probability);
        assert_eq!(f.american, american);
    }
}

/// Worked example of https://www.sportsbookreview.com/picks/tools/odds-converter/: -125 = 1.8000 =
/// 4/5 = Hong Kong 0.8000 = Indonesian -1.2500 = Malay 0.8000 = 55.56%; -400 is -4.00 in
/// Indonesian; Malay -0.5000 wins $200 on a $100 bet.
#[test]
fn asian_forms_of_sportsbookreview() {
    for (text, form) in [("-125", ""), ("1.8", "decimal"), ("0.8", "hong_kong"), ("-1.25", "indonesian"), ("0.8", "malay"), ("4/5", "")] {
        let o = with(text, form, "", "").unwrap();
        let f = &o.values[0].forms;
        assert_eq!((f.decimal, f.hong_kong, f.indonesian, f.malay, f.american.as_str()), (1.8, 0.8, -1.25, 0.8, "-125"), "{text} {form}");
        printed(f.implied_probability_percent, "55.56");
    }
    assert_eq!(convert("-400").values[0].forms.indonesian, -4.0);
    let o = with("-0.5", "malay", "", "$100").unwrap();
    assert_eq!(o.values[0].payout.as_ref().unwrap().profit, 200.0);
    assert_eq!((o.values[0].forms.malay, o.values[0].forms.indonesian), (-0.5, 2.0));
}

/// https://www.thespread.com/betting-tools/odds-converter/: $100 at -110 returns $190.91, a
/// profit of $90.91; at +250 $350, a profit of $250.
#[test]
fn payouts_of_thespread() {
    let o = with("-110; +250", "", "", "100").unwrap();
    let paid: Vec<_> = o.values.iter().map(|v| v.payout.as_ref().map(|p| (p.profit, p.total_return)).unwrap()).collect();
    assert_eq!(paid, [(90.91, 190.91), (250.0, 350.0)]);
}

/// Tables of https://therundown.io/betting-calculators/no-vig-calculator (proportional method).
#[test]
fn fair_odds_of_therundown() {
    for (market, vig, american, probabilities) in [
        ("-110 -110", "4.76", "+100 +100", "50.00 50.00"),
        ("-115 -105", "4.71", "-104 +104", "51.08 48.92"),
        ("-120 +100", "4.55", "-109 +109", "52.17 47.83"),
        ("-150 +130", "3.48", "-138 +138", "57.98 42.02"),
        ("-200 +170", "3.70", "-180 +180", "64.29 35.71"),
        ("-300 +240", "4.41", "-255 +255", "71.83 28.17"),
        ("+110 +240 +250", "5.60", "+122 +259 +270", "45.09 27.85 27.06"),
        ("-120 +260 +330", "5.58", "-107 +280 +354", "51.66 26.31 22.03"),
        ("-300 +450 +800", "4.29", "-256 +474 +839", "71.91 17.43 10.65"),
    ] {
        let o = with(market, "", "market", "").unwrap();
        printed(o.market.as_ref().unwrap().overround_percent, vig);
        for ((v, a), p) in o.values.iter().zip(american.split(' ')).zip(probabilities.split(' ')) {
            let fair = v.fair.as_ref().unwrap();
            printed(fair.probability_percent, p);
            assert_eq!(format!("{:+.0}", fair.american.parse::<f64>().unwrap()), a, "{market}");
        }
    }
}

/// https://en.wikipedia.org/wiki/Mathematics_of_bookmaking: Evens, 2-1 and 5-1 are a book of
/// 100%; 4-6, 6-4 and 4-1 of 120%, with a profit of 16 2/3% of the stakes; two times 5-6 is
/// 109.09%; a double of two 5-6 legs is 3.3611 with an implied probability of 29.752%.
#[test]
fn books_of_wikipedia() {
    let o = with("Home: Evens, Draw: 2-1, Away: 5-1", "", "market", "").unwrap();
    let m = o.market.as_ref().unwrap();
    assert_eq!((m.total_implied_probability_percent, m.overround_percent, m.hold_percent), (100.0, 0.0, 0.0));
    assert_eq!(o.values[1].name.as_deref(), Some("Draw"));
    let o = with("4-6\n6-4\n4-1", "", "market", "").unwrap();
    let m = o.market.as_ref().unwrap();
    assert_eq!((m.total_implied_probability_percent, m.hold_percent), (120.0, 16.666667));
    printed(with("5/6;5/6", "", "market", "").unwrap().market.unwrap().total_implied_probability_percent, "109.09");
    let o = with("5/6;5/6", "", "parlay", "").unwrap();
    let p = o.parlay.as_ref().unwrap();
    printed(p.forms.decimal, "3.3611");
    printed(p.forms.implied_probability_percent, "29.752");
    assert_eq!(p.forms.fractional.as_deref(), Some("85/36"));
}

// ---- Definitions -----------------------------------------------------------------------

/// By definition 1.91 is 91/100, and -100/0.91 = -109.8901. 10/11 is 1.9091 (thespread, above).
#[test]
fn exact_and_customary_fraction() {
    let o = convert("1.91");
    let f = &o.values[0].forms;
    assert_eq!((f.fractional.as_deref(), f.customary_fraction, f.customary_is_exact, f.customary_decimal), (Some("91/100"), Some("10/11"), Some(false), Some(1.909091)));
    assert_eq!((f.american.as_str(), f.american_rounded.as_deref(), f.american_rounded_probability_percent, f.implied_probability_percent), ("-109.8901", Some("-110"), Some(52.380952), 52.356021));
    let report = o.report();
    assert!(report.contains("91/100 (nearest usual fraction: 10/11, approximate, 1.9091 decimal)"), "{report}");
    assert!(report.contains("-109.8901 (rounded: -110, which is 52.38%)"), "{report}");
    for (text, exact, usual) in [("+150", "3/2", "6/4"), ("10/3", "10/3", "100/30"), ("2/3", "2/3", "4/6")] {
        let o = convert(text);
        let f = &o.values[0].forms;
        assert_eq!((f.fractional.as_deref(), f.customary_fraction, f.customary_is_exact), (Some(exact), Some(usual), Some(true)));
    }
    assert!(convert("2000/1").values[0].forms.customary_fraction.is_none());
}

#[test]
fn customary_list_is_sorted_and_named() {
    for w in CUSTOMARY.windows(2) {
        assert!(frac(w[0].0, w[0].1) < frac(w[1].0, w[1].1), "{} {}", w[0].2, w[1].2);
    }
    assert!(CUSTOMARY.iter().all(|(a, b, s)| format!("{a}/{b}") == *s));
}

#[test]
fn evens_in_every_form() {
    for (text, form) in [("evens", ""), ("Even money", ""), ("EVS", ""), ("2.00", ""), ("+100", ""), ("-100", ""), ("1/1", ""), ("50%", ""), ("1", "hong_kong"), ("-1", "indonesian"), ("1", "malay"), ("-1", "malay"), ("1 in 2", "")] {
        let o = with(text, form, "", "").unwrap();
        let f = &o.values[0].forms;
        assert_eq!((f.decimal, f.american.as_str(), f.fractional.as_deref(), f.hong_kong, f.indonesian, f.malay, f.implied_probability_percent), (2.0, "+100", Some("1/1"), 1.0, 1.0, 1.0, 50.0), "{text}");
    }
    assert!(has_note(&convert("-100"), "the same as +100"));
}

/// The list of the backlog: 5/2 = 3.50 = +250, 40% = 2.50, -120 = 1.8333 = 5/6.
#[test]
fn a_mixed_list() {
    for list in ["5/2, 3.50, +250, -120, evens, 40%", "5/2,3.50,+250,-120,evens,40%", "5/2 3.50 +250 -120 evens 40%", "5/2\n3.50\n\n+250\n-120\nevens\n40 %\n", "[\"5/2\",\"3.50\",\"+250\",\"-120\",\"evens\",\"40%\"]", "5 to 2; 3.50; + 250; \u{2212}120; evens; 40 percent;"] {
        let o = convert(list);
        assert_eq!(decimals(&o), [3.5, 3.5, 3.5, 1.833333, 2.0, 2.5], "{list}");
        let read: Vec<_> = o.values.iter().map(|v| v.read_as).collect();
        assert_eq!(read, ["fractional", "decimal", "american", "american", "evens", "probability"]);
    }
}

#[test]
fn names() {
    for list in ["Man City: 1.50\nDraw: 4/1\nReal Madrid: +500", "Man City 1.50, Draw 4/1, Real Madrid +500", "Man City\t1.50\nDraw = 4/1\nReal Madrid +500"] {
        let o = with(list, "", "market", "").unwrap();
        let names: Vec<_> = o.values.iter().map(|v| v.name.as_deref().unwrap()).collect();
        assert_eq!((names, decimals(&o)), (vec!["Man City", "Draw", "Real Madrid"], vec![1.5, 5.0, 6.0]), "{list}");
    }
    assert_eq!(convert("Over 2.5: 1.90").values[0].name.as_deref(), Some("Over 2.5"));
    assert_eq!(convert("São Paulo 🇧🇷: 2.10").values[0].name.as_deref(), Some("São Paulo 🇧🇷"));
    assert_eq!(convert("Home: 5:2").values[0].forms.decimal, 3.5);
}

// ---- Input with two meanings -----------------------------------------------------------

#[test]
fn ambiguous_input_is_refused() {
    for (text, part) in [
        ("150", "Write +150 (2.50 as decimal odds) or -150 (1.6667)"),
        ("0.5", "Hong Kong or Malay odds (1.50 as decimal odds) or a probability of 50%"),
        ("1", "For even money write evens"),
        ("-50", "Indonesian"),
        ("-3.5", "point spread"),
        ("+1.5", "2.50 as decimal odds"),
        ("2,10", "could be one number (2.10) or a list (2; 10)"),
        ("1,500", "1500 or 1.500"),
        ("2,500/1", "could be one number (2500) or a list"),
        ("+150,200", "or a list (150; 200)"),
        ("100,200,300", "or a list"),
        ("1.234,50", "1234.50"),
        ("2 1/2", "mixed number"),
        ("1 500", "thousands space"),
        ("2.5-3.5", "a range"),
        ("5-100", "two values"),
        ("2.10/3.40", "two decimal prices or one fraction"),
        ("Under 2.5", "goal or points line"),
        ("Home 2.10 Draw 3.40 Away 3.60", "A name goes before a colon"),
    ] {
        let e = error(text);
        assert!(e.contains(part), "{text}: {e}");
    }
    assert!(with("1", "probability", "", "").err().unwrap().contains("1% or 100%"));
    assert!(with("2.10", "", "", "1.500").err().unwrap().contains("could be 1500 or 1.50"));
}

#[test]
fn ambiguous_input_is_noted() {
    for (text, form, decimal, part) in [
        ("2.5", "", 2.5, "read as decimal odds, which include the stake"),
        ("5:2", "", 3.5, "the profit first and the stake second"),
        ("5-2", "", 3.5, "the profit first and the stake second"),
        ("1,91", "", 1.91, "decimal comma"),
        ("+1,500", "", 16.0, "thousands commas"),
        ("1,500", "american", 16.0, "thousands commas"),
        ("1,000,000/1", "", 1000001.0, "thousands commas"),
        ("-0.5", "", 3.0, "read as Malay odds"),
        ("6/4 on", "", 1.666667, "turns the fraction round"),
        ("150", "american", 2.5, "no sign"),
        ("0.4", "probability", 2.5, "a share of 1"),
        ("1/4", "probability", 4.0, "read as a probability"),
        ("40%", "decimal", 2.5, "although odds_format is decimal"),
        ("5", "fractional", 6.0, "fractional odds to 1"),
    ] {
        let o = with(text, form, "", "").unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(decimals(&o), [decimal], "{text}");
        assert!(has_note(&o, part), "{text}: {:?}", o.notes);
    }
    for list in ["2,10; 3,40", "2,10, 3,40", "2,10 3,40", "2,10\n3,40"] {
        assert_eq!(decimals(&convert(list)), [2.1, 3.4], "{list}");
    }
    assert_eq!(decimals(&convert("2,3,4")), [2.0, 3.0, 4.0]);
    assert_eq!(decimals(&convert("5/2,7/2")), [3.5, 4.5]);
    assert_eq!(decimals(&convert("+150 / -120")), [2.5, 1.833333]);
    assert_eq!(decimals(&convert("-110/-110")), [1.909091, 1.909091]);
    assert_eq!(decimals(&convert("2,3.40")), [2.0, 3.4]);
}

/// A form before the value wins over odds_format.
#[test]
fn form_of_one_value() {
    let o = convert("Malay: -0.5; Hong Kong: 0.8; decimal: 150; american 150");
    assert_eq!(decimals(&o), [3.0, 1.8, 150.0, 2.5]);
    assert!(o.values.iter().all(|v| v.name.is_none()));
}

// ---- Errors and limits -----------------------------------------------------------------

#[test]
fn errors() {
    for (text, form, part) in [
        ("", "", "odds is missing"),
        (" \n ", "", "odds is missing"),
        ("abc", "", "could not be read"),
        ("0", "", "is 0"),
        ("0/5", "", "contains a 0"),
        ("5/0", "", "contains a 0"),
        ("+5/2", "", "has a sign"),
        ("0%", "", "above 0% and below 100%"),
        ("100%", "", "above 0% and below 100%"),
        ("3 in 2", "", "above 0% and below 100%"),
        ("1/2/3", "", "not a number"),
        ("1e3", "", "could not be read"),
        ("2.50x", "", "could not be read"),
        ("1st 2.10", "", "A name goes before a colon"),
        ("½", "", "could not be read"),
        ("é😀\u{301}\u{202e}", "", "could not be read"),
        ("2.10;;3.40", "", "value 2 is empty"),
        ("2.10; x; 3", "", "\"x\" could not be read"),
        ("2.10; 150", "", "value 2: \"150\""),
        ("1.00", "decimal", "above 1"),
        ("0.9", "decimal", "above 1"),
        ("-1.5", "decimal", "has a sign"),
        ("99", "american", "+100 and up"),
        ("-0.5", "hong_kong", "above 0"),
        ("0.5", "indonesian", "1 and up or -1 and down"),
        ("1.5", "malay", "from -1 to 1"),
        ("2.10", "roman", "Use one of: auto, decimal"),
        ("1234567890.1234567", "", "more than 15 digits"),
        ("1.00001", "", "out of range"),
        ("1000001/1", "", "out of range"),
    ] {
        let e = with(text, form, "", "").err().unwrap_or_else(|| panic!("{text} was accepted"));
        assert!(e.contains(part), "{text}: {e}");
    }
    assert!(with("2.10", "", "market", "").err().unwrap().contains("at least 2 outcomes"));
    assert!(with("2.10", "", "double", "").err().unwrap().contains("convert, market, parlay"));
}

#[test]
fn stakes() {
    for (text, total) in [("100", 250.0), ("$1,000", 2500.0), ("25.50", 63.75), ("EUR 12,5", 31.25), ("10€", 25.0), ("1,234.50", 3086.25), ("0.01", 0.03), ("1.505,10", 3762.75)] {
        let o = with("2.5", "", "", text).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(o.values[0].payout.as_ref().unwrap().total_return, total, "{text}");
    }
    for (text, part) in [("-5", "negative"), ("0", "above 0"), ("10%", "not an amount"), ("ten", "not an amount"), ("1.5,1", "not an amount"), ("1.2345", "2 decimals"), ("1000000001", "at most"), ("é", "not an amount"), ("10 20", "not an amount")] {
        let e = with("2.5", "", "", text).err().unwrap_or_else(|| panic!("{text} was accepted"));
        assert!(e.contains(part), "{text}: {e}");
    }
    assert!(with("2.5", "", "", &"1".repeat(41)).err().unwrap().contains("too long"));
    assert!(with("1000000/1", "", "", "1000000000").err().unwrap().contains("smaller stake"));
}

#[test]
fn limits() {
    let list = |n: usize| vec!["1.5"; n].join("\n");
    assert_eq!(convert(&list(MAX_VALUES)).values.len(), 200);
    assert!(error(&list(MAX_VALUES + 1)).contains("more than 200 values"));
    assert!(error(&"x".repeat(MAX_CHARS + 1)).contains("too long"));
    for mode in ["market", "parlay"] {
        assert!(with(&list(MAX_OUTCOMES), "", mode, "").is_ok());
        assert!(with(&list(MAX_OUTCOMES + 1), "", mode, "").err().unwrap().contains("at most 50"));
    }
    assert!(with(&vec!["3"; 50].join(" "), "", "parlay", "").err().unwrap().contains("Use fewer legs"));
    for (text, decimal) in [("1/10000", 1.0001), ("-1000000", 1.0001), ("1000000/1", 1_000_001.0)] {
        assert_eq!(decimals(&convert(text)), [decimal]);
    }
}

#[test]
fn market_notes() {
    assert!(has_note(&with("3.00, 3.00", "", "market", "").unwrap(), "less than 100%"));
    assert!(has_note(&with("1.2, 1.2", "", "market", "").unwrap(), "more than 150%"));
    assert!(has_note(&with("-110, -110", "", "market", "").unwrap(), "proportional scaling"));
}

#[test]
fn no_rounding_noise() {
    assert_eq!(convert("1.1").values[0].forms.hong_kong, 0.1);
    assert_eq!(convert("1.0003").report().lines().nth(5), Some("Hong Kong:            0.0003"));
    assert_eq!(convert("0.0002%").values[0].forms.implied_probability_percent, 0.0002);
    assert!(convert("0.0002%").report().contains("Implied probability:  0.0002%"));
}

/// Values of -120 and evens from the table of thespread above; stake 100.
#[test]
fn table_of_a_list() {
    let report = with("-120\nevens", "", "", "100").unwrap().report();
    let lines: Vec<&str> = report.lines().collect();
    assert_eq!(lines[2], "Odds   Decimal  Fraction  Usual  American  Probability  Profit  Return  Hong Kong  Indonesian   Malay");
    assert_eq!(lines[3], "-120    1.8333       5/6    5/6      -120       54.55%   83.33  183.33     0.8333       -1.20  0.8333");
    assert_eq!(lines[4], "evens     2.00       1/1    1/1      +100       50.00%  100.00  200.00       1.00        1.00    1.00");
}
