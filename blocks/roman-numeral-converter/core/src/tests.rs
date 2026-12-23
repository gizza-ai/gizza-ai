use super::*;

const OVER: Style = Style { notation: Notation::Overline, lowercase: false };
const UNDER: Style = Style { notation: Notation::Underscore, lowercase: false };

fn one(text: &str) -> Conversion {
    let mut all = convert(text, UNDER).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert_eq!(all.len(), 1, "{text}");
    all.remove(0)
}

fn number(text: &str) -> u32 {
    one(text).number
}

fn roman(text: &str) -> String {
    one(text).roman
}

fn error(text: &str) -> String {
    match convert(text, UNDER) {
        Ok(r) => panic!("{text} was accepted: {r:?}"),
        Err(e) => e,
    }
}

// Wikipedia, "Roman numerals", section "Standard form".
const WIKIPEDIA: [(u32, &str); 13] = [
    (39, "XXXIX"),
    (246, "CCXLVI"),
    (789, "DCCLXXXIX"),
    (2421, "MMCDXXI"),
    (160, "CLX"),
    (207, "CCVII"),
    (1009, "MIX"),
    (1066, "MLXVI"),
    (1776, "MDCCLXXVI"),
    (1918, "MCMXVIII"),
    (1944, "MCMXLIV"),
    (2026, "MMXXVI"),
    (3999, "MMMCMXCIX"),
];

#[test]
fn wikipedia_examples_both_ways() {
    for (n, r) in WIKIPEDIA {
        assert_eq!(roman(&n.to_string()), r);
        assert_eq!((number(r), one(r).note), (n, None));
    }
}

/// Reference: GNU groff 1.23.0 (`.af n I`), all numbers from 1 to 3999, one per
/// line. Chromium's CSS `list-style: upper-roman` gives the same 3999 lines. The
/// constant is the 64-bit FNV-1a hash of that file.
#[test]
fn all_standard_numerals_match_groff_and_css() {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for n in 1..=3999 {
        let r = roman(&n.to_string());
        for b in r.bytes().chain([b'\n']) {
            hash = (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
        assert_eq!((number(&r), one(&r).note), (n, None), "{r}");
    }
    assert_eq!(hash, 0x2dbf_dd8d_2962_8b4d);
}

/// CalculatorSoup, "Roman Numerals Converter": the underscore stands for the
/// overline; _I = 1,000, _V = 5,000, _L = 50,000, _C = 100,000, _C_M = 900,000,
/// _M = 1,000,000, MMMDCCXXIV = 3724.
#[test]
fn calculatorsoup_large_numbers() {
    for (r, n) in
        [("_I", 1000), ("_V", 5000), ("_L", 50_000), ("_C", 100_000), ("_C_M", 900_000), ("_M", 1_000_000), ("MMMDCCXXIV", 3724)]
    {
        assert_eq!(number(r), n);
        if n != 1000 {
            assert_eq!(roman(&n.to_string()), r);
        }
    }
}

/// RapidTables, "Roman Numerals Converter": X with a line is 10,000, M with a
/// line is 1,000,000, and the range is 1 to 3,999,999.
#[test]
fn rapidtables_overline() {
    for (r, n) in [("X\u{305}", 10_000), ("M\u{305}", 1_000_000)] {
        assert_eq!(number(r), n);
        assert_eq!(convert(&n.to_string(), OVER).unwrap()[0].roman, r);
    }
    assert_eq!(number(&roman("3999999")), 3_999_999);
    assert!(error("4000000").contains("The largest number that can be converted is 3999999"));
}

/// Wikipedia, "Roman numerals", section "Irregular subtractive and additive
/// notation": IIII on clocks, XXIIII = 24, CCCCLXXXX = 490, MDCCCCX = 1910 on
/// Admiralty Arch, XLIIII = 44 on the Colosseum.
#[test]
fn additive_forms_are_read_with_a_note() {
    for (r, n) in [("IIII", 4), ("VIIII", 9), ("XXIIII", 24), ("CCCCLXXXX", 490), ("MDCCCCX", 1910), ("XLIIII", 44)] {
        assert_eq!(number(r), n);
        assert!(one(r).note.unwrap().starts_with(&format!("{r} is not the standard form. The standard form of {n} is ")));
    }
    assert_eq!(one("IIII").roman, "IV");
}

/// Unicode Character Database, numeric values of U+2160 to U+2188 (read with
/// Python's unicodedata.numeric).
#[test]
fn unicode_numerals() {
    let small = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 50, 100, 500, 1000];
    for (i, c) in ('\u{2160}'..='\u{217F}').enumerate() {
        assert_eq!(number(&c.to_string()), small[i % 16], "{c}");
    }
    for (c, n) in [("ↀ", 1000), ("ↁ", 5000), ("ↂ", 10_000), ("ↇ", 50_000), ("ↈ", 100_000)] {
        assert_eq!(number(c), n);
    }
    assert_eq!(number("ⅯⅯⅩⅩⅥ"), 2026);
    assert_eq!(number("ＸＩＶ"), 14);
    assert_eq!(roman("２０２６"), "MMXXVI");
    assert!(error("ↅ").contains("contains \"ↅ\""));
    assert!(error("Ↄ").contains("contains \"Ↄ\""));
}

#[test]
fn ways_to_write_thousands() {
    // The value is the overlined part times 1000 plus the rest.
    for r in ["_X_X_V", "X̅X̅V̅", "X\u{304}X\u{304}V\u{304}", "x̅x̅v̅", "ↂↂↁ"] {
        assert_eq!((number(r), one(r).roman.as_str(), one(r).note), (25_000, "_X_X_V", None), "{r}");
    }
    assert_eq!((roman("3999").as_str(), roman("4000").as_str(), roman("4001").as_str()), ("MMMCMXCIX", "_I_V", "_I_VI"));
    assert_eq!(roman("6000"), "_V_I");
    assert_eq!(roman("1234567"), "_M_C_C_X_X_X_I_VDLXVII");
    assert_eq!(convert("4321", OVER).unwrap()[0].roman, "I\u{305}V\u{305}CCCXXI");
    // M is also 1000 next to an overlined letter, and only marked letters count as thousands.
    for (r, n, standard) in [("M_V", 4000, "_I_V"), ("_VM", 6000, "_V_I"), ("MMMM", 4000, "_I_V"), ("_XXV", 10_015, "_XXV"), ("ĪV", 1005, "MV")] {
        assert_eq!((number(r), one(r).roman.as_str()), (n, standard), "{r}");
        assert_eq!(one(r).note.is_some(), r != standard, "{r}");
    }
    assert!(error("_M_M_M_M").contains("larger than 3999999"));
    assert!(error("__V").contains("does not belong to a letter"));
    assert!(error("_V\u{305}").contains("two lines on one letter"));
    assert!(error("V\u{305}\u{305}").contains("two lines on one letter"));
    assert!(error("_ↁ").contains("two lines on one letter"));
    assert!(error("\u{305}V").contains("does not belong to a letter"));
    assert!(error("V_").contains("ends with an underscore"));
    // (IV) is 4000 for some people and a list label for others.
    assert!(error("(IV)").contains("_I_V is 4000"));
}

#[test]
fn malformed_numerals_are_rejected_with_a_reason() {
    for (r, reason) in [
        ("IC", "I cannot stand before C. Only the pairs IV, IX, XL, XC, CD and CM subtract. If IC is meant to be 99, write XCIX"),
        ("VX", "If VX is meant to be 5, write V"),
        ("MIM", "If IM is meant to be 999, write CMXCIX"),
        ("IIX", "I cannot be subtracted from X here, because it comes after I"),
        ("VIX", "I cannot be subtracted from X here, because it comes after V"),
        ("IXC", "X cannot be subtracted from C here, because it comes after I"),
        ("VV", "V cannot be repeated"),
        ("MDDL", "D cannot be repeated"),
        ("IIIII", "I is repeated more than four times"),
        ("MMMMM", "M is repeated more than four times"),
        ("IXI", "I cannot follow IX"),
        ("CMC", "C cannot follow CM"),
        ("IVI", "I cannot follow IV"),
        ("XCX", "X cannot follow XC"),
        ("IV_I", "V cannot stand before _I"),
    ] {
        let e = error(r);
        assert!(e.starts_with(&format!("\"{r}\" is not a valid Roman numeral: ")) && e.contains(reason), "{e}");
    }
}

/// All 32,768 strings of five letters or underscores.
#[test]
fn every_short_string_is_rejected_or_has_a_standard_value() {
    let letters = ['I', 'V', 'X', 'L', 'C', 'D', 'M', '_'];
    for code in 0..8usize.pow(5) {
        let text: String = (0..5).map(|i| letters[code / 8usize.pow(i) % 8]).collect();
        if let Ok(r) = convert(&text, UNDER) {
            assert_eq!((r[0].roman == text), r[0].note.is_none(), "{text}");
            assert_eq!(number(&r[0].roman), r[0].number, "{text}");
        }
    }
}

#[test]
fn numbers_that_cannot_be_converted() {
    for (text, message) in [
        ("0", "There is no Roman numeral for 0"),
        ("000", "There is no Roman numeral for 0"),
        ("N", "There is no Roman numeral for 0"),
        ("-5", "is negative"),
        ("−5", "is negative"),
        ("99999999999999999999", "is too large"),
        ("3.5", "is not a whole number"),
        ("1.994", "write 1994"),
        ("1.234.567", "is not a whole number"),
        ("1'994", "is not a whole number"),
        ("½", "is not a whole number"),
        ("٢٠٢٦", "is not a whole number"),
        ("1e3", "mixes digits and letters"),
        ("22/12/2026", "looks like a date"),
        ("2026-12-22", "looks like a date"),
        ("5.20.2025", "looks like a date"),
        ("1 994", "has a space in it"),
        ("1\u{a0}994", "has a space in it"),
        ("MCM XCIV", "has a space in it"),
    ] {
        let e = error(text);
        assert!(e.contains(message), "{text}: {e}");
    }
    assert!(NO_ZERO.contains(&MAX_NUMBER.to_string()));
    assert_eq!(roman("007"), "VII");
}

#[test]
fn other_text() {
    assert!(error("hello").contains("contains \"h\""));
    assert!(error("é😀").contains("contains \"é\""));
    assert!(error("X😀").contains("contains \"😀\""));
    assert!(error("ХIV").contains("U+0425, a Greek or Cyrillic letter that looks like X"));
    assert!(error("").starts_with("Enter a number such as 2026"));
    assert!(error(" ,;\n\u{feff}").starts_with("Enter a number such as 2026"));
    assert_eq!(number("\u{feff} mcmxciv \r\n"), 1994);
}

#[test]
fn lists() {
    let values = |text: &str| convert(text, UNDER).unwrap().iter().map(|c| (c.number, c.roman.clone())).collect::<Vec<_>>();
    let expected = vec![(22, "XXII".to_string()), (12, "XII".into()), (2026, "MMXXVI".into())];
    for text in ["22, 12, 2026", "22,12,2026", "22\nXII\r\nmmxxvi\n", "22;12\t2026,"] {
        assert_eq!(values(text), expected, "{text}");
    }
    // A comma directly between digits can be a thousands separator.
    for text in ["1,994", "12,100", "3,999,999", "XIV\n1,994"] {
        assert!(error(text).contains("could be one number or two"), "{text}");
    }
    assert!(error("1,994").contains("Write 1994 for one number, or \"1, 994\" with a space"));
    assert_eq!(values("1, 994").len(), 2);
    assert_eq!(values("1994,100").len(), 2);
    assert!(error("4, 5, IC").starts_with("Value 3: \"IC\""));
}

#[test]
fn size_limit() {
    let full = "8,".repeat(MAX_CHARS / 2);
    assert_eq!(convert(&full, OVER).unwrap().len(), MAX_CHARS / 2);
    assert!(error(&format!("{full} ")).contains("longer than 10000 characters"));
    let e = error(&"M".repeat(MAX_CHARS));
    assert!(e.contains("repeated more than four times") && e.len() < 300, "{e}");
}

#[test]
fn styles() {
    let lower = Style::new("underscore", "lower").unwrap();
    let page = |text: &str, style| report(&convert(text, style).unwrap(), style);
    assert_eq!(page("4004", lower), "_i_viv\n\n4004 = _i_v (4000) + iv (4)");
    assert_eq!(Style::new("", ""), Ok(OVER));
    assert!(Style::new("bar", "").unwrap_err().contains("overline or underscore"));
    assert!(Style::new("", "Title").unwrap_err().contains("upper or lower"));
}

#[test]
fn page_text() {
    let page = |text: &str| report(&convert(text, OVER).unwrap(), OVER);
    assert_eq!(page("mcmxciv"), "1994\n\nMCMXCIV = M (1000) + CM (900) + XC (90) + IV (4)");
    assert_eq!(page("3000"), "MMM\n\n3000 = MMM (3000)");
    assert_eq!(page("16050"), "X̅V̅I̅L\n\n16050 = X̅ (10000) + V̅I̅ (6000) + L (50)");
    assert_eq!(page("IIII"), "4\n\nNote: IIII is not the standard form. The standard form of 4 is IV.");
    assert_eq!(
        page("4, IIII, IX"),
        "4 = IV\nIIII = 4\n  Note: IIII is not the standard form. The standard form of 4 is IV.\nIX = 9"
    );
}
