//! Expected cells marked "Rules x.y" are examples printed in The Rules of Unified English Braille,
//! third edition 2024 (https://iceb.org), chosen where they contain no contractions. "liblouis"
//! means the output of liblouis 3.33.0 with the table en-ueb-g1.ctb.
use super::*;

fn translated(text: &str) -> Braille {
    translate(text, Options::default()).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn check(cases: &[(&str, &str)]) {
    for (text, expected) in cases {
        assert_eq!(translated(text).braille, *expected, "{text}");
    }
}

fn error(text: &str) -> String {
    translate(text, Options::default()).unwrap_err()
}

fn with(text: &str, format: Format, width: usize) -> String {
    translate(text, Options { format, width, capitals: true }).unwrap().braille
}

/// Rules, Appendix 3: every listed symbol that is a print character of its own.
#[test]
fn symbols_of_appendix_3() {
    let mut count = 0;
    for line in include_str!("appendix3.tsv").lines().filter(|l| !l.starts_with('#')) {
        let (cells, code) = line.split_once('\t').unwrap();
        let c = char::from_u32(u32::from_str_radix(code, 16).unwrap()).unwrap();
        let expected = match c {
            // Signs with more than one form; the form depends on the place (7.5, 7.6, 6.4).
            '?' | '“' | '”' | '’' => continue,
            '.' | ',' if cells.starts_with('⠼') => continue,
            _ => cells.to_string(),
        };
        assert_eq!(translated(&c.to_string()).braille, expected, "{c} U+{code}");
        count += 1;
    }
    assert!(count > 200, "{count}");
}

/// Rules 4.2 to 4.6.
#[test]
fn letters_with_accents() {
    check(&[
        ("crème brûlée", "⠉⠗⠘⠡⠑⠍⠑ ⠃⠗⠘⠩⠥⠇⠘⠌⠑⠑"),
        ("un bel dì", "⠥⠝ ⠃⠑⠇ ⠙⠘⠡⠊"),
        ("curação", "⠉⠥⠗⠁⠘⠯⠉⠘⠻⠁⠕"),
        ("skål!", "⠎⠅⠘⠫⠁⠇⠖"),
        ("maître d'hôtel", "⠍⠁⠘⠩⠊⠞⠗⠑ ⠙⠄⠓⠘⠩⠕⠞⠑⠇"),
        ("háček", "⠓⠘⠌⠁⠘⠬⠉⠑⠅"),
        ("Białka", "⠠⠃⠊⠁⠈⠡⠇⠅⠁"),
        ("AOÛT", "⠠⠠⠁⠕⠘⠩⠥⠞"),
        ("FRANÇOIS", "⠠⠠⠋⠗⠁⠝⠘⠯⠉⠕⠊⠎"),
        ("ŒDIPUS", "⠠⠠⠕⠘⠖⠑⠙⠊⠏⠥⠎"),
        ("Ætna", "⠠⠁⠠⠘⠖⠑⠞⠝⠁"),
        ("ΠΒΦ", "⠠⠠⠨⠏⠨⠃⠨⠋"),
        ("Voyage À Nice", "⠠⠧⠕⠽⠁⠛⠑ ⠠⠘⠡⠁ ⠠⠝⠊⠉⠑"),
        // The comma below is a transcriber-defined modifier.
        ("Săpânța, Romania", "⠠⠎⠈⠬⠁⠏⠘⠩⠁⠝⠘⠸⠂⠞⠁⠂ ⠠⠗⠕⠍⠁⠝⠊⠁"),
        // Rules 4.6.1, the word Großaspach
        ("Groß", "⠠⠛⠗⠕⠨⠮"),
    ]);
    // The same letters as separate characters.
    check(&[("cre\u{300}me", "⠉⠗⠘⠡⠑⠍⠑"), ("A\u{30a}", "⠠⠘⠫⠁")]);
}

/// Rules 6.2 to 6.7, 3.10, 3.24, 5.11, 11.3.
#[test]
fn numbers() {
    check(&[
        ("62", "⠼⠋⠃"),
        ("3,500", "⠼⠉⠂⠑⠚⠚"),
        ("8.93", "⠼⠓⠲⠊⠉"),
        (".7", "⠼⠲⠛"),
        (",7", "⠼⠂⠛"),
        ("4\u{a0}500\u{a0}000", "⠼⠙⠐⠑⠚⠚⠐⠚⠚⠚"),
        ("5⅜", "⠼⠑⠼⠉⠌⠓"),
        ("10:12:2009", "⠼⠁⠚⠒⠼⠁⠃⠒⠼⠃⠚⠚⠊"),
        ("1914–18", "⠼⠁⠊⠁⠙⠠⠤⠼⠁⠓"),
        ("7−5 = 2", "⠼⠛⠐⠤⠼⠑ ⠐⠶ ⠼⠃"),
        ("4..7", "⠼⠙⠲⠲⠛"),
        ("7(b)", "⠼⠛⠐⠣⠃⠐⠜"),
        ("3b", "⠼⠉⠰⠃"),
        ("3B", "⠼⠉⠠⠃"),
        ("3m", "⠼⠉⠍"),
        ("4.b", "⠼⠙⠲⠰⠃"),
        ("report3.doc", "⠗⠑⠏⠕⠗⠞⠼⠉⠲⠰⠙⠕⠉"),
        ("1960's", "⠼⠁⠊⠋⠚⠄⠎"),
        ("7/11/59", "⠼⠛⠸⠌⠼⠁⠁⠸⠌⠼⠑⠊"),
        ("20yr period", "⠼⠃⠚⠽⠗ ⠏⠑⠗⠊⠕⠙"), // the book contracts "er"
        ("Question 3c", "⠠⠟⠥⠑⠎⠞⠊⠕⠝ ⠼⠉⠰⠉"),
        ("$2bn", "⠈⠎⠼⠃⠰⠃⠝"),
        ("$23,783,200", "⠈⠎⠼⠃⠉⠂⠛⠓⠉⠂⠃⠚⠚"),
        ("4m²", "⠼⠙⠍⠔⠼⠃"),
        ("21°C", "⠼⠃⠁⠘⠚⠠⠉"),
        ("33°51′35.9″S", "⠼⠉⠉⠘⠚⠼⠑⠁⠶⠼⠉⠑⠲⠊⠶⠶⠠⠎"),
        ("a 4x4", "⠁ ⠼⠙⠭⠼⠙"),
        ("15×15×20 cm", "⠼⠁⠑⠐⠦⠼⠁⠑⠐⠦⠼⠃⠚ ⠉⠍"),
    ]);
}

/// Rules 8.3 to 8.8.
#[test]
fn capitals() {
    check(&[
        ("20B", "⠼⠃⠚⠠⠃"),
        ("B.C.", "⠠⠃⠲⠠⠉⠲"),
        ("DipTP", "⠠⠙⠊⠏⠠⠠⠞⠏"),
        ("NEW YORK", "⠠⠠⠝⠑⠺ ⠠⠠⠽⠕⠗⠅"),
        ("ANGLO-SAXON", "⠠⠠⠁⠝⠛⠇⠕⠤⠠⠠⠎⠁⠭⠕⠝"),
        ("DON'T", "⠠⠠⠙⠕⠝⠄⠠⠞"),
        ("OK'd", "⠠⠠⠕⠅⠄⠙"),
        ("AT&T", "⠠⠠⠁⠞⠈⠯⠠⠞"),
        ("(R)AC", "⠐⠣⠠⠗⠐⠜⠠⠠⠁⠉"),
        ("SWIFT & CO.", "⠠⠠⠎⠺⠊⠋⠞ ⠈⠯ ⠠⠠⠉⠕⠲"),
        ("THE BBC AFRICA NEWS", "⠠⠠⠠⠞⠓⠑ ⠃⠃⠉ ⠁⠋⠗⠊⠉⠁ ⠝⠑⠺⠎⠠⠄"), // the book contracts "the"
        ("ABCs", "⠠⠠⠁⠃⠉⠠⠄⠎"),
        ("VIIb", "⠠⠠⠧⠊⠊⠠⠄⠃"),
        ("OKd", "⠠⠠⠕⠅⠠⠄⠙"),
        ("KBr", "⠠⠅⠠⠃⠗"),
        ("BSc", "⠠⠃⠠⠎⠉"),
        ("MHz", "⠠⠍⠠⠓⠵"),
        ("'TIS", "⠄⠠⠠⠞⠊⠎"),
        ("WooOOOoo", "⠠⠺⠕⠕⠠⠠⠕⠕⠕⠠⠄⠕⠕"), // 8.8.2, shortened
        // Rules 5.8.1, 8.6.3 and 8.8.2, without the contractions of the book
        ("unSELFish", "⠥⠝⠠⠠⠎⠑⠇⠋⠠⠄⠊⠎⠓"),
        ("TVOntario", "⠠⠠⠞⠧⠠⠕⠝⠞⠁⠗⠊⠕"),
        ("PRESent", "⠠⠠⠏⠗⠑⠎⠠⠄⠑⠝⠞"),
    ]);
}

/// Where a passage starts and ends: Rules 8.5.4 and 8.6.2, without the contractions of the book.
#[test]
fn capital_passages() {
    check(&[
        ("He shouted \"I WILL NOT!\"", "⠠⠓⠑ ⠎⠓⠕⠥⠞⠑⠙ ⠦⠠⠠⠠⠊ ⠺⠊⠇⠇ ⠝⠕⠞⠖⠠⠄⠴"),
        ("IT'S A HOAX! (APRIL FOOL!)", "⠠⠠⠠⠊⠞⠄⠎ ⠁ ⠓⠕⠁⠭⠖ ⠐⠣⠁⠏⠗⠊⠇ ⠋⠕⠕⠇⠖⠐⠜⠠⠄"),
        ("for the ABC. A BBC man", "⠋⠕⠗ ⠞⠓⠑ ⠠⠠⠁⠃⠉⠲ ⠠⠁ ⠠⠠⠃⠃⠉ ⠍⠁⠝"),
        ("to point A. BUT NOT YET!", "⠞⠕ ⠏⠕⠊⠝⠞ ⠠⠁⠲ ⠠⠠⠠⠃⠥⠞ ⠝⠕⠞ ⠽⠑⠞⠖⠠⠄"),
        // liblouis
        ("FLAT 3B IS FREE", "⠠⠠⠠⠋⠇⠁⠞ ⠼⠉⠰⠃ ⠊⠎ ⠋⠗⠑⠑⠠⠄"),
        ("STOP THE CAR, he said", "⠠⠠⠠⠎⠞⠕⠏ ⠞⠓⠑ ⠉⠁⠗⠂⠠⠄ ⠓⠑ ⠎⠁⠊⠙"),
    ]);
}

/// Rules 7, without the contractions of the book.
#[test]
fn quotation_and_question_marks() {
    check(&[
        ("\"What?!\"", "⠦⠠⠺⠓⠁⠞⠦⠖⠴"),
        ("the play 'Hamlet'", "⠞⠓⠑ ⠏⠇⠁⠽ ⠠⠦⠠⠓⠁⠍⠇⠑⠞⠠⠴"),
        ("‘Sing “Happy Birthday”,’ he", "⠠⠦⠠⠎⠊⠝⠛ ⠦⠠⠓⠁⠏⠏⠽ ⠠⠃⠊⠗⠞⠓⠙⠁⠽⠴⠂⠠⠴ ⠓⠑"),
        ("Franc“e”s", "⠠⠋⠗⠁⠝⠉⠘⠦⠑⠘⠴⠎"),
        ("the ” at", "⠞⠓⠑ ⠘⠴ ⠁⠞"),
        ("rock ’n’ roll", "⠗⠕⠉⠅ ⠄⠝⠄ ⠗⠕⠇⠇"),
        ("“’Tis late.”", "⠦⠄⠠⠞⠊⠎ ⠇⠁⠞⠑⠲⠴"),
        ("the '90s", "⠞⠓⠑ ⠄⠼⠊⠚⠎"),
        ("n-i-‘g-h’-t", "⠝⠤⠊⠤⠠⠦⠛⠤⠓⠠⠴⠤⠞"),
        ("4' 11\"", "⠼⠙⠄ ⠼⠁⠁⠠⠶"),
        ("[?]", "⠨⠣⠰⠦⠨⠜"),
        ("(?—1750)", "⠐⠣⠰⠦⠠⠤⠼⠁⠛⠑⠚⠐⠜"),
        ("10:30-?", "⠼⠁⠚⠒⠼⠉⠚⠤⠰⠦"),
        ("?e??u", "⠰⠦⠑⠦⠦⠥"),
        ("...?\"", "⠲⠲⠲⠦⠴"),
        ("s_n", "⠎⠨⠤⠝"),
        ("c:\\desktop", "⠉⠒⠸⠡⠙⠑⠎⠅⠞⠕⠏"),
        ("△ABC", "⠫⠼⠉⠱⠠⠠⠁⠃⠉"),
    ]);
}

/// Print that a person can mean in two ways. The result, or a note, says which was used.
#[test]
fn two_meanings() {
    let cases = [
        // One number or three?
        ("4 500 000", "⠼⠙ ⠼⠑⠚⠚ ⠼⠚⠚⠚", "4 500 000 was read as separate numbers"),
        // Hyphen or minus?
        ("7-5=2", "⠼⠛⠤⠼⠑⠐⠶⠼⠃", "For a minus sign"),
        // The letter x or a multiplication sign?
        ("2x3=6", "⠼⠃⠭⠼⠉⠐⠶⠼⠋", "For a multiplication sign"),
        // End of the quotation or inches?
        ("\"a 6\" pipe\"", "⠦⠁ ⠼⠋⠠⠶ ⠏⠊⠏⠑⠴", "read as inches or seconds"),
        // End of the quotation or a possessive?
        ("'the boys' room'", "⠠⠦⠞⠓⠑ ⠃⠕⠽⠎⠠⠴ ⠗⠕⠕⠍⠄", "A ' after s was read as the end of a quotation"),
        // Four characters or one blank to fill in? (7.2.3)
        ("____ yes", "⠨⠤ ⠽⠑⠎", "one blank to fill in"),
        // The order of two accents
        ("ế", "⠘⠌⠘⠩⠑", "more than one accent"),
        ("№ 5", "⠠⠝⠕ ⠼⠑", "№ as No"),
    ];
    for (text, braille, note) in cases {
        let result = translated(text);
        assert_eq!(result.braille, braille, "{text}");
        assert_eq!(result.notes.len(), 1, "{text}: {:?}", result.notes);
        assert!(result.notes[0].contains(note), "{text}: {:?}", result.notes);
    }
    // No note where there is only one sensible reading.
    for text in ["2024-12-24", "'cats' and 'dogs'", "\"size 10\" and \"size 12\"", "5\" x 7\"", "in 2024 15 people", "a_b", "x²+y²=1"] {
        assert!(translated(text).notes.is_empty(), "{text}: {:?}", translated(text).notes);
    }
    // A slash stays a slash (11.3.3); ½ is a fraction. A full stop after a letter is no decimal point (6.4).
    check(&[("1/2", "⠼⠁⠸⠌⠼⠃"), ("½", "⠼⠁⠌⠃"), ("1⁄2", "⠼⠁⠌⠃"), ("³⁄₄", "⠼⠉⠌⠙"), ("No.16", "⠠⠝⠕⠲⠼⠁⠋"), ("=.375", "⠐⠶⠼⠲⠉⠛⠑")]);
}

#[test]
fn raised_and_lowered() {
    check(&[
        ("x²b", "⠭⠔⠼⠃⠰⠃"),
        ("10⁻³", "⠼⠁⠚⠔⠣⠐⠤⠼⠉⠜"),
        ("H₂O", "⠠⠓⠢⠼⠃⠠⠕"), // Rules 3.24, without the grade 1 indicator of grade 2 text
        ("x²3", "⠭⠔⠼⠃⠼⠉"),
        ("5 ㎡", "⠼⠑ ⠍⠔⠼⠃"),
    ]);
}

/// Rules 3.26: ‰ and ฿ have no sign of their own.
#[test]
fn symbols_without_a_sign() {
    let result = translated("35‰, ฿56 👨‍👩‍👧 🇳🇿 👍🏽 ‰");
    assert_eq!(result.braille, "⠼⠉⠑⠹⠂ ⠼⠹⠼⠑⠋ ⠈⠼⠹ ⠘⠼⠹ ⠸⠼⠹ ⠹");
    assert_eq!(result.notes.len(), 5);
    assert!(result.notes[2].contains("👨‍👩‍👧"));
    assert!(error("☀ ☁ ☂ ☃ ☄ ★ ☆ ☇").contains("more than 7 different symbols"));
    assert!(error("ż ą ő ạ").contains("more than 3 different accents"));
    // A crossed-out sign keeps its meaning (liblouis).
    check(&[("≠", "⠐⠶⠈⠱"), ("a∉b", "⠁⠘⠑⠈⠱⠃"), ("≰", "⠸⠈⠣⠈⠱")]);
}

#[test]
fn errors_say_what_to_do() {
    assert!(error("").contains("Enter the text"));
    assert!(error(" \n\t ").contains("Enter the text"));
    assert!(error("ok\nПривет").contains("No braille sign for П (U+041F), р"));
    assert!(error("ok\nПривет").contains("line 2"));
    assert!(error("日本").contains("Other scripts"));
    assert!(error("⠓⠊").contains("already has braille"));
    assert!(error("a\u{0}b").contains("U+0000"));
    assert!(error("1\u{301}").contains("not on a Latin or Greek letter"));
    assert!(error(&"a".repeat(MAX_CHARS + 1)).contains("20001 characters. The limit is 20000"));
    assert_eq!(translated(&"a".repeat(MAX_CHARS)).braille.chars().count(), MAX_CHARS);
    assert!(Format::parse("ascii").unwrap_err().contains("unicode, brf or dots"));
    for width in [1, 19, 101] {
        assert!(translate("a", Options { width, ..Options::default() }).unwrap_err().contains("20 to 100"));
    }
}

/// BRF: liblouis with the display table en-us-brf.dis.
#[test]
fn formats() {
    assert_eq!(with("Hello, World 123!", Format::Brf, 0), ",HELLO1 ,WORLD #ABC6");
    assert_eq!(with("café (A&B) 50% [x] c:\\d", Format::Brf, 0), "CAF^/E \"<,A@&,B\"> #EJ.0 .<X.> C3_*D");
    assert_eq!(with("Hi 5", Format::Dots, 0), "6-125-24 3456-15");
    // All 64 cells, compared with the same display table of liblouis.
    let ascii: String = ('\u{2800}'..='\u{283f}').map(table::braille_ascii).collect();
    assert_eq!(ascii, " A1B'K2L@CIF/MSP\"E3H9O6R^DJG>NTQ,*5<-U8V.%[$+X!&;:4\\0Z7(_?W]#Y)=");
}

#[test]
fn lines_and_spaces() {
    check(&[("  a \t b  \r\n\r\nc\n\n", "⠁ ⠃\n\n⠉"), ("a\u{200b}b\u{ad}c", "⠁⠃⠉"), ("5\u{a0}cm", "⠼⠑ ⠉⠍")]);
    // Capitals end on every line.
    check(&[("OH NO NO\nIT IS", "⠠⠠⠠⠕⠓ ⠝⠕ ⠝⠕⠠⠄\n⠠⠠⠊⠞ ⠠⠠⠊⠎")]);
}

#[test]
fn line_width() {
    let text = "the quick brown fox jumps over the lazy dog";
    assert_eq!(with(text, Format::Brf, 20), "THE QUICK BROWN FOX\nJUMPS OVER THE LAZY\nDOG");
    // Rules 6.10.5: the number breaks after a comma, with ⠐ and no new number sign.
    let number = "100,000,000,000,000,000,000,000,000,000,000°C.";
    assert_eq!(with(number, Format::Unicode, 28), "⠼⠁⠚⠚⠂⠚⠚⠚⠂⠚⠚⠚⠂⠚⠚⠚⠂⠚⠚⠚⠂⠚⠚⠚⠂⠐\n⠚⠚⠚⠂⠚⠚⠚⠂⠚⠚⠚⠂⠚⠚⠚⠂⠚⠚⠚⠘⠚⠠⠉⠲");
    // Rules 8.4.3: no sign is added after a hyphen.
    assert_eq!(with("ANTIDISESTABLISH-MENTARIANISM", Format::Unicode, 20), "⠠⠠⠁⠝⠞⠊⠙⠊⠎⠑⠎⠞⠁⠃⠇⠊⠎⠓⠤\n⠠⠠⠍⠑⠝⠞⠁⠗⠊⠁⠝⠊⠎⠍");
    for text in ["É".repeat(300), "ế1a-?".repeat(90), "x y ".repeat(80), "1½".repeat(99)] {
        for width in [20, 33, 100] {
            let result = with(&text, Format::Unicode, width);
            assert!(result.lines().all(|l| (1..=width).contains(&l.chars().count())), "{text} {width}");
            let unfolded: String = result.replace("⠐\n", "").replace('\n', " ");
            let plain = with(&text, Format::Unicode, 0);
            assert_eq!(unfolded.replace("⠤ ", "⠤"), plain.replace("⠤ ", "⠤"), "{width}");
        }
    }
}

#[test]
fn without_capital_signs() {
    let options = Options { capitals: false, ..Options::default() };
    assert_eq!(translate("Hello NEW YORK 3B Æ", options).unwrap().braille, "⠓⠑⠇⠇⠕ ⠝⠑⠺ ⠽⠕⠗⠅ ⠼⠉⠰⠃ ⠁⠘⠖⠑");
}

#[test]
fn signs_are_explained() {
    let result = translated("Room 3b");
    let cells: Vec<&str> = result.signs.iter().filter_map(|s| s.split(' ').next()).collect();
    assert_eq!(cells, ["⠠", "⠼", "⠰"]);
    assert!(translated("plain text").signs.is_empty());
}
