use super::*;

fn calc(values: &str, mode: &str, base: &str, bits: Option<f64>) -> Result<Outcome, String> {
    calculate(&Input { values, mode, base, bits })
}

fn rows(values: &str, mode: &str, base: &str, bits: Option<f64>) -> Vec<Row> {
    calc(values, mode, base, bits).unwrap().results.unwrap()
}

/// Gray bits of ordinary numbers.
fn gray(values: &str, base: &str) -> Vec<String> {
    rows(values, "binary_to_gray", base, None).into_iter().map(|r| r.gray).collect()
}

/// Binary bits of Gray codes.
fn plain(values: &str, base: &str) -> Vec<String> {
    rows(values, "gray_to_binary", base, None).into_iter().map(|r| r.binary).collect()
}

fn err(values: &str, base: &str) -> String {
    calc(values, "binary_to_gray", base, None).unwrap_err()
}

// ---- Known answers ----

/// OEIS A003188, "Decimal equivalent of Gray code for n", https://oeis.org/A003188/b003188.txt
const A003188: [u64; 32] = [0, 1, 3, 2, 6, 7, 5, 4, 12, 13, 15, 14, 10, 11, 9, 8, 24, 25, 27, 26, 30, 31, 29, 28, 20, 21, 23, 22, 18, 19, 17, 16];
/// OEIS A006068, its inverse, https://oeis.org/A006068/b006068.txt
const A006068: [u64; 32] = [0, 1, 3, 2, 7, 6, 4, 5, 15, 14, 12, 13, 8, 9, 11, 10, 31, 30, 28, 29, 24, 25, 27, 26, 16, 17, 19, 18, 23, 22, 20, 21];

fn list(n: u64) -> String {
    (0..n).map(|i| i.to_string()).collect::<Vec<_>>().join(", ")
}

#[test]
fn oeis_a003188_to_gray() {
    let got: Vec<u64> = rows(&list(32), "binary_to_gray", "decimal", None).iter().map(|r| r.gray_decimal.parse().unwrap()).collect();
    assert_eq!(got, A003188);
    // The same b-file: a(1000) = 540, a(1023) = 512.
    assert_eq!((to_gray(1000), to_gray(1023)), (540, 512));
}

#[test]
fn oeis_a006068_from_gray() {
    let got: Vec<u64> = rows(&list(32), "gray_to_binary", "decimal", None).iter().map(|r| r.decimal.parse().unwrap()).collect();
    assert_eq!(got, A006068);
    // The same b-file: a(1000) = 688, a(1023) = 682.
    assert_eq!((from_gray(1000), from_gray(1023)), (688, 682));
}

/// The table at the top of https://en.wikipedia.org/wiki/Gray_code, 0 to 15. It is also in
/// SymPy's documentation of GrayCode(4).generate_gray().
#[test]
fn published_four_bit_table() {
    let table = ["0000", "0001", "0011", "0010", "0110", "0111", "0101", "0100", "1100", "1101", "1111", "1110", "1010", "1011", "1001", "1000"];
    assert_eq!(calc("", "sequence", "auto", Some(4.0)).unwrap().sequence.unwrap(), table);
    assert_eq!(gray(&list(16), "auto"), table);
}

/// SymPy documentation, GrayCode(3).generate_gray().
#[test]
fn sympy_three_bit_sequence() {
    let got = calc("", "sequence", "", Some(3.0)).unwrap().sequence.unwrap();
    assert_eq!(got, ["000", "001", "011", "010", "110", "111", "101", "100"]);
}

/// Worked examples of other pages, read 2027-01-01.
#[test]
fn published_examples() {
    // dcode.fr/gray-code: binary 1011 is Gray 1110.
    assert_eq!(gray("1011", "binary"), ["1110"]);
    // mathcheck.net/calculators/gray-code: Gray 1110 is 11, not 14.
    assert_eq!(rows("1110", "gray_to_binary", "binary", None)[0].decimal, "11");
    // calculate.co.nz/gray-code-calculator.php: 5 is 101 in binary, 111 in Gray code, 7 in decimal.
    let five = &rows("5", "binary_to_gray", "auto", None)[0];
    assert_eq!((&*five.binary, &*five.gray, &*five.gray_decimal), ("101", "111", "7"));
}

/// bin_to_gray and gray_to_bin of sympy.combinatorics.graycode, run on 2027-01-01.
#[test]
fn sympy_64_bits() {
    for (input, gray, binary) in [
        ("0xDEADBEEFCAFEF00D", "0xB1FB61982F81880B", "0x94C92B4A8CAB5FF6"),
        ("0x0123456789ABCDEF", "0x01B2E7D44D7E2B18", "0x01C279BAF132894A"),
        ("0xFFFFFFFFFFFFFFFF", "0x8000000000000000", "0xAAAAAAAAAAAAAAAA"),
        ("0x8000000000000000", "0xC000000000000000", "0xFFFFFFFFFFFFFFFF"),
    ] {
        assert_eq!(rows(input, "binary_to_gray", "auto", None)[0].gray_hex, gray);
        assert_eq!(rows(input, "gray_to_binary", "auto", None)[0].hex, binary);
    }
    // The same functions on bit strings with leading zeros.
    assert_eq!(gray("00110, 00011111", "auto"), ["00101", "00010000"]);
    assert_eq!(plain("00101, 111, 1011", "auto"), ["00110", "101", "1101"]);
}

// ---- Input with two readings ----

#[test]
fn input_with_two_readings() {
    // Only 0 and 1: binary, and a note. A leading zero leaves no doubt.
    let o = calc("101", "binary_to_gray", "auto", None).unwrap();
    assert_eq!(o.results.as_ref().unwrap()[0].decimal, "5");
    assert!(o.notes[0].contains("101 was read as binary digits. If it is a decimal or hex number, set the base."));
    assert!(calc("0110", "binary_to_gray", "auto", None).unwrap().notes.is_empty());
    assert_eq!(rows("101", "binary_to_gray", "decimal", None)[0].binary, "1100101");
    assert_eq!(rows("101", "binary_to_gray", "hex", None)[0].binary, "000100000001");
    // Already Gray or not: the reading says it in both directions, also if mode is left out.
    assert_eq!(calc("101", "", "", None).unwrap().reading, o.reading);
    assert!(o.reading.unwrap().contains("Input read as ordinary numbers, in binary"));
    assert!(calc("101", "gray_to_binary", "auto", None).unwrap().reading.unwrap().contains("Input read as Gray code, in binary"));
    // 10 in a list with other digits is ten.
    assert_eq!(rows("8, 9, 10", "binary_to_gray", "auto", None)[2].binary, "1010");
    // Thousands separators or a list.
    for v in ["1,500", "100,101,110", "1 500", "1\u{a0}234\u{a0}567"] {
        assert!(err(v, "auto").contains("thousands separators or"), "{v}");
        assert!(err(v, "decimal").contains("thousands separators or"), "{v}");
    }
    assert_eq!(gray("100,101,110", "binary"), ["110", "111", "101"]);
    assert_eq!(rows("1, 500", "binary_to_gray", "auto", None).len(), 2);
    assert_eq!(gray("000,001,010", "auto"), ["000", "001", "011"]);
    // Groups of four bits, or values.
    for base in ["auto", "binary", "hex"] {
        assert!(err("1011 0110", base).contains("join the groups of one value with underscores: 1011_0110"));
    }
    assert_eq!(rows("3 5 7", "binary_to_gray", "auto", None).len(), 3);
    assert_eq!(gray("0b01 0b10", "auto"), ["01", "11"]);
    // A suffix or a hex digit, a power of ten or hex.
    assert!(err("0110b", "auto").contains("Write 0b0110 or 0x0110b"));
    assert!(err("1e3", "auto").contains("power of ten or a hex number"));
    assert_eq!(rows("1e3, ff", "binary_to_gray", "auto", None)[0].decimal, "483");
    // 0b101 is a hex number too.
    assert!(err("0b101", "hex").contains("the hex number 0x0b101"));
    assert_eq!(rows("0x0b101", "binary_to_gray", "hex", None)[0].decimal, "45313");
    // Plain digits next to a prefix.
    assert!(err("0x1F, 10", "auto").contains("10 can be binary or decimal"));
    assert_eq!(rows("0x1F, 12", "binary_to_gray", "auto", None)[1].decimal, "12");
    // A typing mistake in a binary list, or decimal.
    assert!(err("000, 001, 012", "auto").contains("000 looks like binary, but 012"));
    assert!(calc("012", "binary_to_gray", "auto", None).unwrap().notes[0].contains("leading zeros of decimal 012"));
    assert!(err("0x1F", "binary").contains("prefix of a hex number, but the base is set to binary"));
}

// ---- Width, separators and wrong input ----

#[test]
fn width() {
    assert_eq!(gray("00000110", "auto"), ["00000101"]);
    assert_eq!(gray("0x06", "auto"), ["00000101"]);
    // Decimal numbers share the widest width.
    assert_eq!(gray("0, 1, 6", "auto"), ["000", "001", "101"]);
    assert_eq!(rows("6", "binary_to_gray", "auto", Some(8.0))[0].gray, "00000101");
    assert_eq!(rows("0x1F", "binary_to_gray", "auto", Some(5.0))[0].gray, "10000");
    let e = calc("0x1F", "binary_to_gray", "auto", Some(4.0)).unwrap_err();
    assert_eq!(e, "0x1F needs 5 bits, but bits is 4. Increase bits or leave it empty.");
    let cut = calc("00000110", "binary_to_gray", "auto", Some(4.0)).unwrap();
    assert_eq!(cut.results.unwrap()[0].gray, "0101");
    assert!(cut.notes[0].contains("leading zeros were left out"));
    assert_eq!(gray("0", "auto"), ["0"]);
    for b in [0.0, -1.0, 65.0, 4.5, f64::NAN, f64::INFINITY] {
        assert!(calc("6", "binary_to_gray", "auto", Some(b)).unwrap_err().contains("from 1 to 64"));
    }
}

#[test]
fn limit_of_64_bits() {
    let max = &rows("18446744073709551615", "binary_to_gray", "auto", None)[0];
    assert_eq!((max.bits, &*max.gray_hex), (64, "0x8000000000000000"));
    assert!(err("18446744073709551616", "auto").contains("more than 64 bits"));
    assert!(err(&"1".repeat(65), "auto").contains("more than 64 bits"));
    assert!(err(&"0".repeat(65), "auto").contains("65 bits wide with its leading zeros"));
    assert_eq!(rows(&"0".repeat(65), "binary_to_gray", "auto", Some(64.0))[0].gray, "0".repeat(64));
}

#[test]
fn separators_and_prefixes() {
    assert_eq!(gray("0B0110;\t0X6\r\n\n0b01_10,\n", "auto"), ["0101", "0101", "0101"]);
    assert_eq!(rows("1_000", "binary_to_gray", "decimal", None)[0].decimal, "1000");
    for v in ["_1", "1_", "1__0", "0x", "0b_1"] {
        assert!(err(v, "auto").contains("is not complete"), "{v}");
    }
    assert!(err("1,,2", "auto").contains("missing next to a comma"));
    assert!(err(",1", "auto").contains("missing next to a comma"));
}

#[test]
fn wrong_input() {
    for (v, text) in [
        ("-5", "is negative"),
        ("\u{2212}5", "is negative"),
        ("0-7", "Ranges are not supported"),
        ("1.5", "decimal point"),
        ("4'b0110", "apostrophe"),
        ("0o17", "octal"),
        ("FFh", "Write hex as 0x1F"),
        ("0b012", "2 is not a binary digit"),
        ("٣", "which is not a digit"),
        ("😀é", "which is not a digit"),
        ("[1", "which is not a digit"),
        ("", "Enter at least one value"),
        (" ;\n", "Enter at least one value"),
    ] {
        assert!(err(v, "auto").contains(text), "{v}: {}", err(v, "auto"));
    }
    assert!(err("12", "binary").contains("2 is not a binary digit"));
    assert!(err("ff", "decimal").contains("f is not a decimal digit"));
    assert!(calc("1", "encode", "auto", None).unwrap_err().contains("mode cannot be \"encode\". Use one of binary_to_gray"));
    assert!(calc("1", "sequence", "octal", None).unwrap_err().contains("base cannot be"));
}

#[test]
fn size_limits() {
    assert_eq!(rows(&"7\n".repeat(MAX_VALUES), "binary_to_gray", "auto", None).len(), MAX_VALUES);
    assert!(err(&"7\n".repeat(MAX_VALUES + 1), "auto").contains("more than 500 values"));
    assert!(err(&"0".repeat(MAX_CHARS + 1), "auto").contains("longer than 50000 characters"));
    // Any message repeats only a short part of the input.
    assert!(err(&"é".repeat(20_000), "auto").len() < 400);
    let text = calc(&list(20), "binary_to_gray", "auto", None).unwrap().text;
    assert!(text.ends_with("12 more values are in the results."));
}

#[test]
fn sequence_limits() {
    let twelve = calc("", "sequence", "auto", Some(12.0)).unwrap();
    assert_eq!(twelve.sequence.as_ref().unwrap().len(), 4096);
    assert_eq!(calc("", "sequence", "auto", Some(1.0)).unwrap().sequence.unwrap(), ["0", "1"]);
    for bits in [None, Some(13.0)] {
        assert!(calc("", "sequence", "auto", bits).unwrap_err().contains("whole number from 1 to 12"));
    }
    assert!(calc("5", "sequence", "auto", Some(2.0)).unwrap().notes[0].contains("values were not used"));
}

#[test]
fn page_text() {
    assert_eq!(
        calc("0110", "binary_to_gray", "auto", None).unwrap().report(),
        "Binary 0110 (decimal 6) is Gray 0101.\n\n\
         \x20          Bits  Decimal  Hex\n\
         Number     0110  6        0x6\n\
         Gray code  0101  5        0x5\n\n\
         Calculation\n0110 XOR 0011 = 0101\n\n\
         How it was read\nInput read as ordinary numbers, in binary, because there are only the\ndigits 0 and 1. If it is already Gray code, choose Gray to binary."
    );
    let back = calc("0101", "gray_to_binary", "auto", None).unwrap().report();
    assert!(back.starts_with("Gray 0101 is binary 0110 (decimal 6)."));
    assert!(back.contains("0101 XOR 0010 XOR 0001 = 0110"));
    let list = calc("0,1,2", "binary_to_gray", "auto", None).unwrap().report();
    assert!(list.contains("Decimal  Hex  Binary  Gray code  Gray as hex  Gray as decimal\n0        0x0  00      00         0x0          0\n"));
}
