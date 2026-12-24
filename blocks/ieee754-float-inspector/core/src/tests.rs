use crate::*;

fn one(value: &str, format: &str) -> Float {
    let mut found = inspect(value, format, "big").unwrap_or_else(|e| panic!("{value}: {e}"));
    assert_eq!(found.floats.len(), 1, "{value}");
    found.floats.remove(0)
}

fn fields(f: &Float) -> String {
    format!("{} {} {}", f.sign_bit, f.exponent_bits, f.mantissa_bits)
}

fn error(value: &str) -> String {
    match inspect(value, "auto", "big") {
        Ok(found) => panic!("{value} was read as {}", found.read_as),
        Err(e) => e,
    }
}

/// Wikipedia, "Single-precision floating-point format", notable single-precision cases.
#[test]
fn published_float32_table() {
    for (hex, bits, value, class) in [
        ("0x00000001", "0 00000000 00000000000000000000001", "1.4012984643", "subnormal"),
        ("0x007FFFFF", "0 00000000 11111111111111111111111", "1.1754942107", "subnormal"),
        ("0x00800000", "0 00000001 00000000000000000000000", "1.1754943508", "normal"),
        ("0x7F7FFFFF", "0 11111110 11111111111111111111111", "34028234664", "normal"),
        ("0x3F7FFFFF", "0 01111110 11111111111111111111111", "0.99999994039535522", "normal"),
        ("0x3F800000", "0 01111111 00000000000000000000000", "1", "normal"),
        ("0x3F800001", "0 01111111 00000000000000000000001", "1.00000011920928955", "normal"),
        ("0xC0000000", "1 10000000 00000000000000000000000", "-2", "normal"),
        ("0x00000000", "0 00000000 00000000000000000000000", "0", "zero"),
        ("0x80000000", "1 00000000 00000000000000000000000", "-0", "zero"),
        ("0x7F800000", "0 11111111 00000000000000000000000", "Infinity", "infinity"),
        ("0xFF800000", "1 11111111 00000000000000000000000", "-Infinity", "infinity"),
        ("0x3EAAAAAB", "0 01111101 01010101010101010101011", "0.3333333432674407", "normal"),
        ("0x40490FDB", "0 10000000 10010010000111111011011", "3.1415927410125732", "normal"),
        ("0xFFC00001", "1 11111111 10000000000000000000001", "NaN", "quiet NaN"),
        ("0xFF800001", "1 11111111 00000000000000000000001", "NaN", "signaling NaN"),
    ] {
        let f = one(hex, "auto");
        assert_eq!((f.format, fields(&f).as_str(), f.class), ("float32", bits, class), "{hex}");
        // The table rounds its last digit in some rows, so those are one digit shorter here.
        let start = if value.len() > 9 && class != "infinity" { &value[..value.len() - 1] } else { value };
        assert!(f.exact_value.starts_with(start), "{hex}: {}", f.exact_value);
        assert_eq!(one(bits, "auto").hex, hex);
        assert_eq!(one(&bits.replace(' ', "|"), "auto").hex, hex);
        assert_eq!(one(&format!("0b{}", bits.replace(' ', "")), "auto").hex, hex);
    }
}

/// Wikipedia, "Double-precision floating-point format", double-precision examples.
#[test]
fn published_float64_table() {
    let (zeros, ones) = ("0".repeat(52), "1".repeat(52));
    for (hex, sign_exponent, mantissa, value) in [
        ("0x3FF0000000000000", "0 01111111111", zeros.as_str(), "1"),
        ("0x3FEFFFFFFFFFFFFF", "0 01111111110", &ones, "0.99999999999999988"),
        ("0x3FF0000000000001", "0 01111111111", &format!("{}1", &zeros[1..]), "1.000000000000000222"),
        ("0xC000000000000000", "1 10000000000", &zeros, "-2"),
        ("0x4037000000000000", "0 10000000011", &format!("0111{}", &zeros[4..]), "23"),
        ("0x3F88000000000000", "0 01111111000", &format!("1{}", &zeros[1..]), "0.01171875"),
        ("0x0000000000000001", "0 00000000000", &format!("{}1", &zeros[1..]), "4.9406564584124654"),
        ("0x000FFFFFFFFFFFFF", "0 00000000000", &ones, "2.225073858507200"),
        ("0x0010000000000000", "0 00000000001", &zeros, "2.225073858507201"),
        ("0x7FEFFFFFFFFFFFFF", "0 11111111110", &ones, "1797693134862315"),
        ("0xFFF0000000000000", "1 11111111111", &zeros, "-Infinity"),
        ("0x7FF0000000000001", "0 11111111111", &format!("{}1", &zeros[1..]), "NaN"),
    ] {
        let f = one(hex, "auto");
        assert_eq!((f.format, fields(&f)), ("float64", format!("{sign_exponent} {mantissa}")), "{hex}");
        assert!(f.exact_value.starts_with(value), "{hex}: {}", f.exact_value);
        assert_eq!(one(&fields(&f), "float64").hex, hex);
    }
}

/// glibc strtof and strtod, called through Python's ctypes.
#[test]
fn numbers_round_like_glibc() {
    for (value, single, double) in [
        ("0.1", "0x3DCCCCCD", "0x3FB999999999999A"),
        ("-118.625", "0xC2ED4000", "0xC05DA80000000000"),
        ("0.3", "0x3E99999A", "0x3FD3333333333333"),
        ("16777217.0", "0x4B800000", "0x4170000010000000"),
        ("9007199254740993.0", "0x5A000000", "0x4340000000000000"),
        // Rounding to float64 first would give 0x3F800000.
        ("1.000000059604644775390625000001", "0x3F800001", "0x3FF0000010000000"),
        ("3.4028235677973365e38", "0x7F7FFFFF", "0x47EFFFFFF0000000"),
        ("7.0064923216240853e-46", "0x00000000", "0x3690000000000000"),
        ("7.0064923216240854e-46", "0x00000001", "0x3690000000000000"),
        ("1e300", "0x7F800000", "0x7E37E43C8800759C"),
        ("1e400", "0x7F800000", "0x7FF0000000000000"),
        ("-1e-400", "0x80000000", "0x8000000000000000"),
        ("5e-324", "0x00000000", "0x0000000000000001"),
        ("2.2250738585072011e-308", "0x00000000", "0x000FFFFFFFFFFFFF"),
        ("0x1.8p+1", "0x40400000", "0x4008000000000000"),
        ("0x1.000001p0", "0x3F800000", "0x3FF0000010000000"),
        ("0x1.0000010000001p0", "0x3F800001", "0x3FF0000010000001"),
        ("0x1p-150", "0x00000000", "0x3690000000000000"),
        ("0x1.8p-150", "0x00000001", "0x3698000000000000"),
        ("0x1p-149", "0x00000001", "0x36A0000000000000"),
        ("0x1.ffffffp127", "0x7F800000", "0x47EFFFFFF0000000"),
        ("0x1.fffffffffffff8p1023", "0x7F800000", "0x7FF0000000000000"),
        ("-0x1p-1074", "0x80000000", "0x8000000000000001"),
        ("0x.8p0", "0x3F000000", "0x3FE0000000000000"),
        ("0x1.ffffffffffffffp-1023", "0x00000000", "0x0010000000000000"),
        ("0x1p-1075", "0x00000000", "0x0000000000000000"),
        ("0x1.fffffep-127", "0x00800000", "0x380FFFFFE0000000"),
        ("0x0p0", "0x00000000", "0x0000000000000000"),
    ] {
        assert_eq!(one(value, "float32").hex, single, "{value}");
        assert_eq!(one(value, "float64").hex, double, "{value}");
    }
}

/// Python: decimal.Decimal(x) prints the exact value of a float, float.hex() the hex float.
#[test]
fn exact_values_from_python() {
    let f = one("0.1", "float64");
    assert_eq!(f.exact_value, "0.1000000000000000055511151231257827021181583404541015625");
    assert_eq!(f.hex_float, "0x1.999999999999ap-4");
    assert_eq!(f.rounding.as_deref(), Some("the stored value is 5.551e-18 above the number entered"));
    let f = one("0.3", "float64");
    assert_eq!(f.exact_value, "0.299999999999999988897769753748434595763683319091796875");
    assert_eq!(f.rounding.as_deref(), Some("the stored value is 1.11e-17 below the number entered"));
    // Negative: -0.3 is stored as a value above it.
    assert_eq!(one("-0.3", "float64").rounding.as_deref(), Some("the stored value is 1.11e-17 above the number entered"));
    assert_eq!(one("16777217.0", "float32").rounding.as_deref(), Some("the stored value is 1 below the number entered"));
    assert_eq!(one("7.0064923216240854e-46", "float32").rounding.as_deref(), Some("the stored value is 7.006e-46 above the number entered"));
    assert_eq!(
        one("0x7FEFFFFFFFFFFFFF", "auto").exact_value,
        "179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368"
    );
    // 751 digits.
    let tiny = one("0x0000000000000001", "auto").exact_value;
    assert!(tiny.starts_with("4.9406564584124654417") && tiny.ends_with("2506419718265533447265625e-324"), "{tiny}");
    assert_eq!(tiny.len(), 751 + 1 + 5);
    // The exact value of a float is exact again, also with the largest number of characters.
    for hex in ["0x0000000000000001", "0x800FFFFFFFFFFFFF", "0x3FB999999999999A"] {
        let f = one(hex, "auto");
        let again = one(&f.exact_value, "float64");
        assert_eq!((again.hex, again.rounding.as_deref()), (f.hex, Some("none, the number is stored exactly")));
    }
    let longest = crate::decimal::Decimal::parse(&one("0x800FFFFFFFFFFFFF", "auto").exact_value).plain();
    assert_eq!(longest.len(), 1077);
    assert_eq!(one(&longest, "float64").hex, "0x800FFFFFFFFFFFFF");
}

/// Python: repr(x). In the first two, two decimals of the same length are equally near.
#[test]
fn shortest_decimals_from_python() {
    for (hex, repr) in [
        ("0xC301C8531AF1FD02", "-625666732998560.2"),
        ("0xC28E12139E02C740", "-4132873420888.9062"),
        ("0x3FD3333333333334", "0.30000000000000004"),
        ("0x0000000000000001", "5e-324"),
        ("0x7FEFFFFFFFFFFFFF", "1.7976931348623157e308"),
        ("0x0010000000000000", "2.2250738585072014e-308"),
        ("0x444B1AE4D6E2EF50", "1e21"),
    ] {
        assert_eq!(one(hex, "auto").shortest, repr, "{hex}");
    }
}

#[test]
fn explanation() {
    let f = one("0x00000003", "auto");
    assert_eq!((f.exponent, f.hex_float.as_str()), (Some(-126), "0x0.000006p-126"));
    assert_eq!(f.formula, "(-1)^0 × 2^-126 × 0.00000035762786865234375"); // 3 / 2^23
    assert_eq!(f.neighbours, Some(("3e-45".into(), "6e-45".into())));
    assert_eq!(one("0", "float32").neighbours, Some(("-1e-45".into(), "1e-45".into())));
    assert_eq!(one("-0", "float64").hex_float, "-0x0p+0");
    assert_eq!(one("0x7F7FFFFF", "auto").neighbours.unwrap().1, "Infinity");
    assert_eq!(one("0xBF800000", "auto").neighbours, Some(("-1.0000001".into(), "-0.99999994".into())));
    assert_eq!(one("inf", "float32").neighbours, None);
    assert_eq!(one("-nan", "float32").hex, "0xFFC00000");
    assert_eq!(one("1e39", "float32").rounding.as_deref(), Some("too large for float32, so it becomes infinity (the largest finite value is about 3.4028235e38)"));
    assert_eq!(one("0x1p-1075", "float64").rounding.as_deref(), Some("too small for float64, so it becomes 0 (the smallest value above 0 is about 5e-324)"));
    assert_eq!(one("0x1.000001p0", "float32").rounding.as_deref(), Some("the hex float has more bits than a float32, so it was rounded to the nearest one"));
    // 9.9996 rounds up through every digit.
    assert_eq!(crate::decimal::Decimal::parse("-9.9996e-9").rounded(4).short(), "-1e-8");
}

/// Two readings: an error that names both.
#[test]
fn ambiguous_input_is_refused() {
    for (value, both) in [
        ("1,500", ["1500", "1.500"]),
        ("-1,500e3", ["-1500e3", "-1.500e3"]),
        ("40400000", ["40400000.0", "0x40400000"]),
        ("4040_0000", ["40400000.0", "0x40400000"]),
        ("1e100000", ["1.0e100000", "0x1E100000"]),
        ("16777217", ["16777217.0", "0x16777217"]),
        ("4000000000000000", ["4000000000000000.0", "0x4000000000000000"]),
        ("0b101010", ["6 binary digits", "0x0B101010"]),
        ("1000 0000", ["8 binary digits", "0x10000000"]),
        ("40091EB8 51EB851F", ["0x40091EB851EB851F", "two float32"]),
        ("10f", ["3 hex digits", "10.0f"]),
    ] {
        let e = error(value);
        assert!(both.iter().all(|b| e.contains(b)), "{value}: {e}");
    }
    // What the messages say works.
    assert_eq!(one("1.0e100000", "float64").hex, "0x7FF0000000000000");
    assert_eq!(one("40400000.0", "float32").hex, "0x4C1A1D20"); // glibc strtof
    assert_eq!(one("40091EB8 51EB851F", "float64").shortest, "3.14"); // Python: struct.pack(">d", 3.14)
    assert_eq!(one("10.0f", "auto").shortest, "10");
}

/// Two readings: the usual one, and the result says so.
#[test]
fn chosen_reading_is_named() {
    let note = |value: &str, order: &str| {
        let found = inspect(value, "auto", order).unwrap();
        (found.floats[0].hex.clone(), found.read_as, found.notes.join(" "))
    };
    let (hex, _, notes) = note("0,1", "big");
    assert!(hex == "0x3DCCCCCD" && notes.contains("0,1 was read as 0.1"), "{notes}");
    let (hex, _, notes) = note("DB 0F 49 40", "big");
    assert!(hex == "0xDB0F4940" && notes.contains("that gives 3.1415927"), "{notes}");
    for bytes in ["DB 0F 49 40", "0xDB, 0x0F, 0x49, 0x40", "\\xdb\\x0f\\x49\\x40", "db:0f:49:40", "DB0F4940", "0xDB0F4940"] {
        let (hex, read_as, notes) = note(bytes, "little");
        assert_eq!((hex.as_str(), read_as.as_str(), notes.as_str()), ("0x40490FDB", "little-endian bytes, reversed to 0x40490FDB", ""), "{bytes}");
    }
    let (hex, _, notes) = note(&format!("1{}", "0".repeat(31)), "big");
    assert!(hex == "0x80000000" && notes.contains("read as bits"), "{notes}");
    assert_eq!(note("0x40490fdb", "big").1, "bits, 0x40490FDB");
    assert_eq!(note("1078530011", "big").1, "the number 1078530011");
    let found = inspect("1.5F", "auto", "big").unwrap();
    assert_eq!((found.floats.len(), found.read_as.as_str()), (1, "the number 1.5, as float32 because of the f"));
    assert_eq!(inspect("1.5", "auto", "big").unwrap().floats.len(), 2);
    assert!(note("nan", "big").2.contains("usual quiet NaN"));
}

#[test]
fn ways_to_write_a_value() {
    for (value, shortest) in [
        (" 1,234.5 ", "1234.5"), ("1,234,567", "1234567"), ("1_000", "1000"), (".5", "0.5"), ("5.", "5"), ("+5", "5"), ("\u{2212}2", "-2"),
        ("1E+3", "1000"), ("1e5f", "100000"), ("12.e2", "1200"), ("∞", "Infinity"), ("-Infinity", "-Infinity"), ("0,5e-3", "0.0005"),
        ("4049 0fdb", "3.1415927"), ("0x4049_0FDB", "3.1415927"), ("0x4049 0FDB", "3.1415927"), ("0X40490fdb", "3.1415927"), ("40490fdb", "3.1415927"),
        ("40 09 21 FB 54 44 2D 18", "3.141592653589793"), ("1e-7", "1e-7"), ("0.000001", "0.000001"), ("1e21", "1e21"), ("123456789012", "123456790000"),
    ] {
        assert_eq!(inspect(value, "auto", "big").unwrap().floats[0].shortest, shortest, "{value}");
    }
}

#[test]
fn bad_input_gets_a_clear_message() {
    for (value, message) in [
        ("", "value is empty"), (" \n", "value is empty"), ("é", "is not a number"), ("0xé", "is not a number"), ("３.１", "is not a number"), ("0b", "2 hex digits"),
        ("abc xyz", "is not a number"), ("1/3", "Calculations are not supported"), ("1 x 10^-3", "as 1e-3"), ("1 500", "without spaces"), ("0.1 0.2", "without spaces"),
        ("1.234.567", "is not a number"), ("1.234,5", "is not a number"), ("1,23,4", "is not a number"), (",5", "is not a number"), ("1__0.5", "is not a number"), ("-", "is not a number"), (".", "is not a number"), ("e5", "2 hex digits"), ("1e", "2 hex digits"), ("1.5e", "is not a number"),
        ("0x1", "1 hex digits"), ("3C00", "16-bit floats are not supported"), ("0x3DCCCCC", "7 hex digits"), ("40 490 fdb", "unequal groups"), ("0x40490FDB1", "9 hex digits"),
        ("-0x40490FDB", "sign in front"), ("0x1.8", "not a complete hex float"), ("0x1.8p", "not a complete hex float"), ("0xp3", "not a complete hex float"), ("0 10000000 1001", "13 binary digits"),
        ("0x3DCCCCCD 0x3DCCCCCD", "two float32 values"),
    ] {
        let e = error(value);
        assert!(e.contains(message), "{value}: {e}");
    }
    for (value, format, order, message) in [
        ("0x3DCCCCCD", "float64", "", "Set format to float32"),
        ("0.1f", "float64", "", "Remove the f"),
        ("0.1", "", "little", "only for bits"),
        ("0.1", "half", "", "format must be one of"),
        ("0.1", "", "é", "byte_order must be one of"),
    ] {
        let e = inspect(value, format, order).err().unwrap();
        assert!(e.contains(message), "{e}");
    }
}

#[test]
fn size_limit() {
    let longest = format!("0.{}", "3".repeat(MAX_CHARS - 2));
    assert_eq!(one(&longest, "float32").hex, "0x3EAAAAAB"); // 1/3 in the Wikipedia table
    assert!(error(&format!("{longest}3")).contains("at most 1200 characters"));
    assert!(error(&"é".repeat(MAX_CHARS + 1)).contains("at most 1200"));
    let nines = "9".repeat(1000);
    for (value, hex) in [(format!("1e{nines}"), "0x7F800000"), (format!("1e-{nines}"), "0x00000000"), (format!("0x1p{nines}"), "0x7F800000"), (format!("-0x1p-{nines}"), "0x80000000"), (format!("0e{nines}"), "0x00000000")] {
        assert_eq!(one(&value, "float32").hex, hex);
    }
    // 1000 zeros and an exponent that takes them away again.
    let shifted = one(&format!("0.{}1e1001", "0".repeat(1000)), "float64");
    assert_eq!((shifted.shortest.as_str(), shifted.rounding.as_deref()), ("1", Some("none, the number is stored exactly")));
}
