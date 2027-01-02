use super::*;

fn opts(size: &str, input_type: &str) -> Options {
    Options { size: size.into(), input_type: input_type.into(), ..Options::default() }
}

fn make(data: &str, size: &str, input_type: &str) -> Output {
    generate(data, &opts(size, input_type)).unwrap()
}

fn auto(data: &str) -> Result<Output, String> {
    generate(data, &Options::default())
}

fn err(data: &str, size: &str, input_type: &str) -> String {
    generate(data, &opts(size, input_type)).unwrap_err()
}

/// Rows as hex digits, filled up with zeros on the right, as `zint --dump` prints them.
fn rows_hex(o: &Output) -> String {
    let row = |r: &[bool]| r.chunks(4).map(|n| format!("{:X}", (0..4).fold(0, |v, i| v * 2 + u8::from(n.get(i) == Some(&true))))).collect::<String>();
    o.modules.chunks(o.cols).map(row).collect::<Vec<_>>().join(" ")
}

// ---- Known answers ----

/// "123456" is the worked example of ISO/IEC 16022 (data codewords 142 164 186). The
/// modules are the output of Zint 2.15.0: `zint -b 71 -d 123456 --dump --verbose`.
#[test]
fn iso_example_123456() {
    let o = make("123456", "square", "text");
    assert_eq!((o.rows, o.cols), (10, 10));
    assert_eq!(o.data_codewords, [142, 164, 186]);
    assert_eq!(rows_hex(&o), "AA8 CB4 C10 C74 C20 83C EC0 F64 9D0 FFC");
}

/// Zint 2.15.0: `zint -b 71 -d hello --dump`, and `-d 'Aé'` (Latin-1: 66 235 106).
#[test]
fn zint_hello_and_latin1() {
    assert_eq!(rows_hex(&make("hello", "square", "text")), "AAA B6B C6C EC9 D00 F97 FA6 96F B16 AD5 D62 FFF");
    let o = make("Aé", "square", "text");
    assert_eq!(o.data_codewords, [66, 235, 106]);
    assert_eq!(rows_hex(&o), "AA8 E8C D30 B2C A20 B8C 9C0 CF4 D78 FFC");
}

/// Zint 2.15.0: `zint -b 71 --vers=27 -d 12345678901234567890123456789012 --dump`.
#[test]
fn zint_rectangle_12x26() {
    let o = make("12345678901234567890123456789012", "12x26", "text");
    assert_eq!(
        rows_hex(&o),
        "AAAAAA8 C95389C CC1D360 C7E47D4 E8F0EC0 8F1E69C B2A1288 90313AC 9FDCF48 CB5C1E4 FE49C68 FFFFFFC"
    );
}

/// Zint 2.15.0: `zint -b 71 --vers=10 -d 1234567890123456 --dump`: four data regions and
/// 54 padding codewords.
#[test]
fn zint_fixed_32x32_with_padding() {
    let o = make("1234567890123456", "32x32", "text");
    assert_eq!(o.used, 8);
    assert_eq!(
        rows_hex(&o),
        "AAAAAAAA C901C82F CC5EEC00 C72BE9C5 E8AA8BDE 8EC1BC25 B72CDA9E 8B75CB2D 928AE730 D77B9C1F 8574D3C6 \
         92EFB5AF F3429E6E 9E15FE17 FA8EF466 FFFFFFFF AAAAAAAA C181B2F5 DCF0EA1E CFC9A623 CF1689E0 C5B7D5BB \
         D9A4CDEA AADDBFE5 9BFCDA42 9D91CC79 E0D6E770 9801E69F EAA8D2B8 8B5BE5F1 CFFA8568 FFFFFFFF"
    );
}

/// Zint 2.15.0 with `--dmiso144`: 3116 digits, `0123456789` repeated. FNV-1a hash of the 144
/// rows of 36 hex digits. Without that option Zint (like BWIPP) orders the error correction
/// of this one size differently from ISO/IEC 16022; libdmtx reads only the ISO order.
#[test]
fn zint_largest_symbol() {
    let o = make(&"0123456789".repeat(312)[..3116], "square", "text");
    let hash = rows_hex(&o).replace(' ', "").bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
    assert_eq!((o.rows, hash), (144, 0x18ebd73e84c4144e));
}

/// Zint 2.15.0: `zint -b 71 --eci=26 -d '€' --dump --verbose`.
#[test]
fn zint_utf8_with_eci() {
    let o = auto("€").unwrap();
    assert_eq!(o.data_codewords, [241, 27, 231, 90, 206, 4, 196, 129]);
    assert_eq!(o.schemes, [(Scheme::Ascii, 2), (Scheme::Base256, 5)]);
    assert_eq!(rows_hex(&o), "AAA8 9D84 BD10 B384 8C58 C224 E160 925C 9AF8 8CE4 D338 B1B4 C718 FFFC");
    assert!(o.report.contains("UTF-8 with ECI 26"), "{}", o.report);
}

/// Zint 2.15.0: `zint -b 71 --gs1 --gs1parens -d '...' --dump --verbose`. 232 is FNC1: at
/// the start and after (10), which has no predefined length.
#[test]
fn zint_gs1() {
    let o = make("(01)03453120000011(17)191125(10)ABCD1234(21)10", "square", "gs1");
    assert_eq!(
        o.data_codewords[..o.used],
        [232, 131, 133, 175, 161, 150, 130, 130, 141, 147, 149, 141, 155, 140, 66, 67, 68, 69, 142, 164, 232, 151, 140]
    );
    assert_eq!(
        rows_hex(&o),
        "AAAAA8 D6D00C 8BB518 B93144 E25790 95410C B265B8 95159C CAAB50 CCF944 9B7CC8 D8E0C4 B97700 AE3BFC \
         82F408 C1B154 FD1640 CE7EEC 828918 914374 C62E58 FFFFFC"
    );
    assert!(o.report.contains("<FNC1>01034531200000111719112510ABCD1234<FNC1>2110"), "{}", o.report);
}

/// Numeric, alphanumeric and binary capacity of all 30 sizes, as published by Keyence
/// (keyence.com, "What Is a DataMatrix Code? Structure, Sizes and Data Capacity"), the
/// figures of ISO/IEC 16022, table 7. The counts must fit, and one more must not.
#[test]
fn published_capacities() {
    let table: [(usize, usize, usize); 30] = [
        (6, 3, 1), (10, 6, 3), (16, 10, 6), (24, 16, 10), (36, 25, 16), (44, 31, 20), (60, 43, 28), (72, 52, 34),
        (88, 64, 42), (124, 91, 60), (172, 127, 84), (228, 169, 112), (288, 214, 142), (348, 259, 172),
        (408, 304, 202), (560, 418, 278), (736, 550, 366), (912, 682, 454), (1152, 862, 574), (1392, 1042, 694),
        (1632, 1222, 814), (2100, 1573, 1048), (2608, 1954, 1302), (3116, 2335, 1556),
        (10, 6, 3), (20, 13, 8), (32, 22, 14), (44, 31, 20), (64, 46, 30), (98, 72, 47),
    ];
    for ((rows, cols, _), (digits, letters, bytes)) in SIZES.into_iter().zip(table) {
        let size = format!("{rows}x{cols}");
        for (one, n, kind) in [("7", digits, "text"), ("A", letters, "text"), ("81", bytes, "hex")] {
            let o = make(&one.repeat(n), &size, kind);
            assert_eq!((o.rows, o.cols), (rows, cols));
            assert!(generate(&one.repeat(n + 1), &opts(&size, kind)).is_err(), "{size} {one} x {}", n + 1);
        }
    }
}

/// Examples in the GS1 General Specifications: GTIN 9521234543213, SSCC 106141412345678908
/// (section 7.9 shows its check digit).
#[test]
fn gs1_check_digits() {
    make("(01)09521234543213", "square", "gs1");
    make("(00)106141412345678908", "square", "gs1");
    assert!(err("(00)106141412345678909", "square", "gs1").contains("should be 8, not 9"));
}

// ---- Rules ----

#[test]
fn errors_name_the_size_needed() {
    assert_eq!(err(&"7".repeat(25), "16x16", "text"), "The data does not fit in 16x16. The smallest size that holds it is 18x18 or, as a rectangle, 12x26.");
    assert!(err(&"7".repeat(99), "rectangle", "text").contains("needs 32x32"));
    assert!(err(&"7".repeat(3117), "square", "text").contains("144x144, holds 3116 digits"));
    assert!(err(&"é".repeat(1557), "smallest", "text").contains("1557 bytes"));
    assert!(err("", "square", "auto").contains("empty"));
}

/// 1290 mixed characters, refused in 8x18. The sizes are those of bwip-js 4.11.4, another
/// encoder: it refuses 8x18, 120x120 and every rectangle, chooses 132x132 by itself and
/// accepts 144x144.
#[test]
fn long_mixed_text_is_refused_only_where_it_does_not_fit() {
    let d = include_str!("../testdata/mixed-1290.txt");
    assert_eq!(d.chars().count(), 1290);
    for small in ["8x18", "16x48", "120x120"] {
        assert_eq!(err(d, small, "auto"), format!("The data does not fit in {small}. The smallest size that holds it is 132x132."));
    }
    assert!(err(d, "rectangle", "auto").contains("needs 132x132"));
    for (size, rows) in [("square", 132), ("smallest", 132), ("132x132", 132), ("144x144", 144)] {
        let o = make(d, size, "auto");
        assert_eq!((o.rows, o.cols), (rows, rows), "{size}");
    }
}

/// The slowest inputs that are accepted, as listed for the time check: all must stay
/// accepted. bwip-js 4.11.4 makes 144x144 of each of them too.
#[test]
fn slowest_inputs_are_accepted() {
    let hex: String = (0..1556).map(|i| format!("{:02x}", i * 167 % 256)).collect();
    for (data, input_type, charset, size) in [
        ("ABC012*> ".repeat(260)[..2330].to_string(), "auto", "auto", "smallest"),
        (include_str!("../testdata/mixed-1290.txt").to_string(), "auto", "auto", "144x144"),
        ("a1".repeat(1167), "auto", "auto", "smallest"),
        (" ".repeat(95_000) + &hex, "hex", "auto", "smallest"),
        ("€".repeat(517), "auto", "utf8_eci", "smallest"),
        ("7".repeat(3116), "text", "auto", "smallest"),
    ] {
        let options = Options { charset: charset.into(), format: "png".into(), module_size: 40, quiet_zone: 10, ..opts(size, input_type) };
        let o = generate(&data, &options).unwrap();
        assert_eq!((o.rows, o.cols), (144, 144));
    }
}

#[test]
fn smallest_prefers_the_smaller_area() {
    let dims = |n: usize| {
        let o = make(&"7".repeat(n), "smallest", "text");
        (o.rows, o.cols)
    };
    assert_eq!(dims(10), (12, 12)); // 8x18 has the same area
    assert_eq!(dims(20), (16, 16)); // 8x32 has the same area
    assert_eq!(dims(32), (12, 26)); // 312 modules, 18x18 has 324
    assert_eq!(dims(98), (16, 48)); // 768 modules, 32x32 has 1024
}

#[test]
fn capacity_left_is_usable() {
    let o = make("Hello", "26x26", "text");
    assert!(o.report.contains("5 of 44 data codewords used, 39 left: room for at least 78 more digits or 39 more ASCII characters"), "{}", o.report);
    make(&format!("Hello{}", "7".repeat(78)), "26x26", "text");
    assert!(make("123456", "square", "text").report.contains("all 3 data codewords used"));
}

#[test]
fn schemes_are_reported() {
    use Scheme::*;
    let schemes = |d: &str| make(d, "square", "text").schemes;
    assert_eq!(schemes("hello"), [(Ascii, 5)]);
    // Latch, eight pairs for 24 values, unlatch.
    assert_eq!(schemes("abcdefghijklmnopqrstuvwx"), [(Text, 18)]);
    assert_eq!(make(&"ff".repeat(20), "square", "hex").schemes, [(Base256, 22)]);
}

/// The ten inputs with two readings that are listed in the build notes.
#[test]
fn input_with_two_readings() {
    // 1. GS1 brackets, or brackets as text: refused until the caller says which.
    for d in ["(01)09521234543213", "(01) 09521234543213", "(01)123", "(10)ABC", "(415)555-2671"] {
        assert!(auto(d).unwrap_err().contains("two things"), "{d}");
        assert!(generate(d, &opts("square", "text")).is_ok(), "{d}");
    }
    for d in ["(415) 555-2671", "(212)555-2671", "(10) items left", "(a)", "(", "(01"] {
        assert!(auto(d).is_ok(), "{d}");
    }
    let note = |d: &str, part: &str| {
        let r = auto(d).unwrap().report;
        assert!(r.contains(part), "{d}: {r}");
    };
    // 2. Hex bytes or text.
    note("48 65 6C 6C 6F", "looks like hex bytes");
    note("0x48656C", "looks like hex bytes");
    assert!(!auto("12").unwrap().report.contains("Note"));
    // 3. Several lines: one symbol or one each.
    note("SKU-1\nSKU-2", "the 2 lines are in this one symbol");
    // 4. Written control characters.
    note("A\\x1DB", "\\x1D is encoded as these 4 characters");
    note("0109521234543213<GS>10A", "<GS> is encoded as these 4 characters");
    note("a\\nb", "\\n is encoded as these 2 characters");
    // 5. GS1 data without brackets.
    note("010952123454321310ABC", "looks like GS1 data without brackets");
    assert!(err("010952123454321310ABC", "square", "gs1").contains("in brackets"));
    // 6. Characters outside ASCII: Latin-1, UTF-8 or UTF-8 with ECI.
    note("é", "written as Latin-1");
    note("é", "first é (U+00E9)");
    note("A\u{a0}B", "invisible or combining character U+00A0");
    note("e\u{301}", "U+0301");
    // 7. Spaces around the data.
    note(" A ", "at the start or end are encoded too");
    note("A\n", "at the start or end are encoded too");
    // 8. Single hex digits.
    assert!(err("4 8", "square", "hex").contains("two digits"));
    // 9. Turned sizes, and one number for a size.
    assert!(err("A", "18x8", "text").contains("write 8x18"));
    assert!(err("A", "26", "text").contains("Write 26x26"));
    // 10. A bracket inside a GS1 value.
    assert!(make("(10)ABC(21)XYZ", "square", "gs1").report.contains("2 elements: (10) ABC, (21) XYZ"));
    assert!(make("(10)ABC\\(21\\)XYZ", "square", "gs1").report.contains("1 element: (10) ABC(21)XYZ"));
    assert!(err("(10)AB(C)", "square", "gs1").contains("literal bracket"));
}

#[test]
fn gs1_rules() {
    let bad = |d: &str, part: &str| {
        let e = err(d, "square", "gs1");
        assert!(e.contains(part), "{d}: {e}");
    };
    bad("(01)9521234543213", "zeros in front: 09521234543213");
    bad("(01)09521234543214", "should be 3, not 4");
    bad("(01)0952123454321A", "not allowed");
    bad("(01)095212345432130", "has 15 characters but takes 14 digits");
    bad("(17)261301", "not a date");
    bad("(17)230229", "not a date");
    bad("(7006)240200", "not a date");
    bad("(10)", "has no value");
    bad("(10)A B", "' ' is not allowed");
    bad("(10)é", "not allowed");
    bad("(10)123456789012345678901", "1 to 20 characters");
    bad("(05)1", "not a GS1 Application Identifier");
    bad("(10)A(10)B", "there twice");
    bad("ABC", "in brackets");
    for d in ["(17)240229", "(17)260200", "(7006)240229", "(3103)001750", "(8008)26010112", "(01) 09521234543213 (10) A"] {
        make(d, "square", "gs1");
    }
    // (3103) has a predefined length, (37) has not.
    let text = make("(02)09521234543213(3103)001750(37)12(10)A", "square", "gs1").report;
    assert!(text.contains("<FNC1>02095212345432133103001750371210A") || text.contains("3712<FNC1>10A"), "{text}");
    assert!(text.contains("3712<FNC1>10A"), "{text}");
}

#[test]
fn charsets() {
    let run = |d: &str, charset: &str| generate(d, &Options { charset: charset.into(), ..Options::default() });
    assert!(run("é", "utf8").unwrap().report.contains("2 bytes; written as UTF-8 without ECI"));
    assert_eq!(run("é", "utf8_eci").unwrap().data_codewords[..2], [241, 27]);
    assert!(run("5 €", "latin1").unwrap_err().contains("€ (U+20AC)"));
    assert!(run("A", "latin1").unwrap().report.contains("ASCII characters only"));
    assert!(run("A", "utf16").unwrap_err().contains("not one of auto, latin1, utf8_eci, utf8"));
}

#[test]
fn hex_forms() {
    for d in ["48656C6C6F", "48 65 6c 6c 6f", "0x48, 0x65, 0x6C, 0x6C, 0x6F", "48:65:6C:6C:6F", "48-65-6C-6C-6F\n"] {
        assert_eq!(rows_hex(&make(d, "square", "hex")), rows_hex(&make("Hello", "square", "text")), "{d}");
    }
    assert!(err("48 6G", "square", "hex").contains("'G'"));
    assert!(err("é", "square", "hex").contains("'é'"));
    assert!(err(" , ", "square", "hex").contains("no bytes"));
}

#[test]
fn svg_and_png_agree_with_the_modules() {
    let o = make("123456", "square", "text");
    let svg = String::from_utf8(o.image).unwrap();
    assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"140\" height=\"140\" viewBox=\"0 0 14 14\""), "{svg}");
    assert!(svg.contains("<rect width=\"14\" height=\"14\" fill=\"#ffffff\"/>"));
    // Row 0 is 1010101010, the last row is solid.
    assert!(svg.contains("d=\"M2 2h1v1h-1zM4 2h1v1h-1z") && svg.contains("M2 11h10v1h-10z"), "{svg}");

    let png_of = |o: &Options| generate("123456789", o).unwrap();
    let options = Options { size: "8x18".into(), format: "png".into(), module_size: 3, quiet_zone: 1, ..Options::default() };
    let o = png_of(&options);
    let mut reader = png::Decoder::new(std::io::Cursor::new(&o.image)).read_info().unwrap();
    assert_eq!((reader.info().width, reader.info().height), (60, 30));
    let mut raw = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut raw).unwrap();
    for (i, dark) in o.modules.iter().enumerate() {
        for (dx, dy) in [(0, 0), (2, 2)] {
            let (x, y) = ((i % 18 + 1) * 3 + dx, (i / 18 + 1) * 3 + dy);
            assert_eq!(raw[y * 8 + x / 8] >> (7 - x % 8) & 1 == 1, *dark, "module {i}");
        }
    }
}

#[test]
fn colours_and_limits() {
    let run = |f: &dyn Fn(&mut Options)| {
        let mut o = Options::default();
        f(&mut o);
        generate("A", &o)
    };
    assert!(run(&|o| o.dark_color = "red".into()).unwrap_err().contains("#rrggbb"));
    assert!(run(&|o| o.dark_color = "#éé".into()).is_err());
    assert!(run(&|o| o.dark_color = "#fff".into()).unwrap_err().contains("almost the same"));
    assert!(run(&|o| (o.dark_color, o.light_color) = ("fff".into(), "#000".into())).unwrap().report.contains("lighter than the background"));
    let clear = run(&|o| o.light_color = "transparent".into()).unwrap();
    assert!(!String::from_utf8(clear.image).unwrap().contains("<rect"));
    assert!(run(&|o| o.quiet_zone = 0).unwrap().report.contains("at least 1 module"));
    assert!(run(&|o| o.quiet_zone = 11).is_err());
    assert!(run(&|o| o.module_size = 0).is_err());
    assert!(run(&|o| o.module_size = 41).is_err());
}

#[test]
fn hostile_input_does_not_panic() {
    for d in ["\0", "(", "((((", "(01)\\", "(01)é", "\u{1d}", "(99)\\((", "0xé", "😀", "01é95212345432131234", "FNC1é", "ı<gs>", "ß<GS>"] {
        for kind in INPUT_TYPES {
            for size in ["square", "8x18", "é", "x", "99999999999999999999"] {
                let _ = generate(d, &opts(size, kind));
            }
        }
    }
}
