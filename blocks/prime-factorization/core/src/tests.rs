use super::*;

fn get(text: &str) -> Factorization {
    factorize(text, DEFAULT_DIVISORS).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn error(text: &str) -> String {
    factorize(text, DEFAULT_DIVISORS).map(|f| f.plain()).expect_err(text)
}

// ---- Known answers ----

/// b-files of OEIS A000005 (number of divisors), A000203 (their sum), A000010 (totient).
#[test]
fn oeis_divisor_functions() {
    for (n, count, sum, totient) in [
        ("1", 1, "1", 1),
        ("360", 24, "1170", 96),
        ("1001", 8, "1344", 720),
        ("9999", 12, "15912", 6000),
        ("65536", 17, "131071", 32768),
        ("99999", 12, "148512", 64800),
    ] {
        let f = get(n);
        assert_eq!((f.divisor_count, f.divisor_sum.as_str(), f.totient), (count, sum, totient), "{n}");
        assert_eq!(f.divisors.len() as u64, count);
        assert_eq!(f.divisors.iter().sum::<u128>().to_string(), sum);
    }
}

/// OEIS A002182 (highly composite numbers) and A002183 (their number of divisors), b-files.
#[test]
fn oeis_highly_composite_numbers() {
    for (n, count) in [
        ("2244031211966544000", 122_880),
        ("563703799144329816907334400", 3_732_480),
        ("33406818792002125627716189959328000", 74_317_824),
        ("166969507443679424029034031829385299200", 286_654_464),
    ] {
        let f = factorize(n, 2000.0).unwrap();
        assert_eq!(f.divisor_count, count);
        assert_eq!(f.divisors.len(), 2000);
        // The list is the smallest divisors, without gaps.
        let last = f.divisors[1999];
        let direct: Vec<u128> = (1..=last).filter(|d| f.size % d == 0).collect();
        assert_eq!(f.divisors, direct);
    }
}

/// Published factorizations: calculator.net (820, 900), miniwebtool.com (360, 84), Project
/// Euler problem 3 (600851475143), F. N. Cole 1903 (2^67 - 1), Landry 1880 (2^64 + 1).
#[test]
fn published_factorizations() {
    for (n, expected) in [
        ("820", "2^2 × 5 × 41"),
        ("900", "2^2 × 3^2 × 5^2"),
        ("360", "2^3 × 3^2 × 5"),
        ("84", "2^2 × 3 × 7"),
        ("600851475143", "71 × 839 × 1471 × 6857"),
        ("147573952589676412927", "193707721 × 761838257287"),
        ("18446744073709551617", "274177 × 67280421310721"),
    ] {
        assert_eq!(get(n).plain(), expected);
    }
}

/// GNU coreutils 9.7 `factor`: 2^101 - 1, 2^103 - 1, 2^128 - 1, 2^127 - 3, A014233(13) and
/// 10^37 + 1. Then the square and the product of the two largest 64-bit primes, which it
/// confirms as primes, the largest powers of 2 and 3, and other powers.
#[test]
fn gnu_factor() {
    for (n, expected) in [
        ("2535301200456458802993406410751", "7432339208719 × 341117531003194129"),
        ("10141204801825835211973625643007", "2550183799 × 3976656429941438590393"),
        (
            "340282366920938463463374607431768211455",
            "3 × 5 × 17 × 257 × 641 × 65537 × 274177 × 6700417 × 67280421310721",
        ),
        ("170141183460469231731687303715884105725", "5^2 × 213156431 × 31927947500766558008599290859"),
        ("3317044064679887385961981", "1287836182261 × 2575672364521"),
        ("10000000000000000000000000000000000001", "11 × 7253 × 422650073734453 × 296557347313446299"),
        ("340282366920938461286658806734041124249", "18446744073709551557^2"),
        ("340282366920938460843936948965011886881", "18446744073709551533 × 18446744073709551557"),
        ("170141183460469231731687303715884105728", "2^127"),
        ("1000000000000000000000000000000000000", "2^36 × 5^36"),
        ("118587876497", "17^9"),
        ("1000006000012000008", "2^3 × 3^3 × 166667^3"),
        ("147808829414345923316083210206383297601", "3^80"),
    ] {
        assert_eq!(get(n).plain(), expected);
    }
}

/// OEIS A000668 (Mersenne primes) and A014233 (smallest composite that passes
/// Miller-Rabin for the first k primes), which must not be called prime.
#[test]
fn oeis_primes_and_pseudoprimes() {
    for n in ["2", "3", "2147483647", "2305843009213693951", "618970019642690137449562111",
        "162259276829213363391578010288127", "170141183460469231731687303715884105727"] {
        let f = get(n);
        assert!(f.is_prime && f.divisors == [1, f.size], "{n}");
        assert_eq!(f.notes.is_empty(), f.size < PROVEN_BELOW);
    }
    for n in ["2047", "1373653", "25326001", "3215031751", "2152302898747", "3474749660383", "341550071728321",
        "3825123056546413051", "318665857834031151167461", "3317044064679887385961981"] {
        assert!(!get(n).is_prime, "{n}");
    }
    // There are 9592 primes below 100000 (OEIS A006880).
    let primes: Vec<u128> = (0..100_000).filter(|n| prime::is_prime(*n)).collect();
    assert_eq!(primes.len(), 9592);
}

/// OEIS A217255: all strong Lucas pseudoprimes (Selfridge parameters) up to 324899.
#[test]
fn oeis_strong_lucas_pseudoprimes() {
    let found: Vec<u128> = (13..=324_899)
        .step_by(2)
        .filter(|n| prime::strong_lucas(&modular::Modulus::new(*n)) != prime::is_prime(*n))
        .collect();
    assert_eq!(
        found,
        [
            5459, 5777, 10877, 16109, 18971, 22499, 24569, 25199, 40309, 58519, 75077, 97439, 100127, 113573, 115639,
            130139, 155819, 158399, 161027, 162133, 176399, 176471, 189419, 192509, 197801, 224369, 230691, 231703,
            243629, 253259, 268349, 288919, 313499, 324899
        ]
    );
}

/// sigma(3^80) = (3^81 - 1)/2 and sigma(2^128 - 1): Python 3.13 integers. The second is
/// larger than 2^128.
#[test]
fn large_divisor_sums() {
    assert_eq!(get("147808829414345923316083210206383297601").divisor_sum, "221713244121518884974124815309574946401");
    assert_eq!(get("340282366920938463463374607431768211455").divisor_sum, "579635355680680760500280067547463052288");
    assert_eq!(get("166969507443679424029034031829385299200").divisor_sum, "1302186402020012183263205472243548160000");
}

/// OEIS A000396 (perfect numbers: the proper divisors add up to the number) and A063990
/// (amicable numbers: 220 and 284, 1184 and 1210 are pairs).
#[test]
fn oeis_proper_divisor_sums() {
    for (n, proper) in [
        ("1", "0"),
        ("28", "28"),
        ("8128", "8128"),
        ("2305843008139952128", "2305843008139952128"),
        ("220", "284"),
        ("284", "220"),
        ("1184", "1210"),
        ("1210", "1184"),
    ] {
        assert_eq!(get(n).proper_divisor_sum, proper, "{n}");
    }
    // 2^128 - 1 is deficient, and its sum passes 2^128: Python 3.13 integers.
    assert_eq!(
        get("340282366920938463463374607431768211455").proper_divisor_sum,
        "239352988759742297036905460115694840833"
    );
}

/// Review: products of two primes of 4 and 5 digits failed after up to 2 minutes or took
/// tens of seconds. Factors from GNU coreutils 9.7 `factor`.
#[test]
fn review_small_products() {
    for (n, expected) in [
        ("26784113", "4519 × 5927"),
        ("17574331", "3823 × 4597"),
        ("5521349", "1433 × 3853"),
        ("10714393", "3121 × 3433"),
        ("28813399", "5323 × 5413"),
        ("1724381", "1009 × 1709"),
        ("1123417", "1013 × 1109"),
        ("1060819", "1021 × 1039"),
        ("7061321", "2521 × 2801"),
        ("26775299", "4789 × 5591"),
        ("223994497", "10909 × 20533"),
        ("113927117", "6563 × 17359"),
        ("309028231", "13267 × 23293"),
        ("75744443", "8209 × 9227"),
        ("492714853", "16901 × 29153"),
    ] {
        assert_eq!(get(n).plain(), expected);
    }
}

/// Review: the work-limit error said the factors were hard to find and nothing else. It
/// now says what is known and what to do. 2^67 - 1 = 193707721 × 761838257287 (Cole 1903).
#[test]
fn work_limit_message() {
    let rest = 147_573_952_589_676_412_927;
    let e = unfinished(rest, &factor::Unfinished { found: vec![], rest });
    assert_eq!(
        e,
        "147573952589676412927 is not prime, but its prime factors could not be found within this tool's work \
         limit. The result is the same every time, so trying again does not help. Factor 147573952589676412927 \
         with a program that has no work limit, such as GNU factor (factor 147573952589676412927)."
    );
    let e = unfinished(12 * rest, &factor::Unfinished { found: vec![(2, 2), (3, 1)], rest });
    assert!(e.starts_with("1770887431076116955124 = 2^2 × 3 × 147573952589676412927, but the prime factors of 147573952589676412927 could"), "{e}");
    assert!(e.ends_with("(factor 147573952589676412927). The factors before 147573952589676412927 are prime."), "{e}");
}

// ---- Input ----

/// One number that a person could mean in two ways, and is not read silently.
#[test]
fn ambiguous_input_is_rejected() {
    for (text, message) in [
        ("1.500", "could mean 1500 with a thousands separator, or 1 and a decimal part"),
        ("12.000", "could mean 12000"),
        ("12,34,567", "enter one number at a time"),
        ("1,50", "leave out the commas"),
        ("12, 180", "enter one number at a time"),
        ("12 18", "enter one number at a time"),
        ("12\n180", "enter one number at a time"),
        ("1,234 567", "enter one number at a time"),
        ("1\u{202f}234\u{a0}567", "leave out the commas, points and spaces"),
        ("5-10", "calculation or a range"),
        ("3/4", "calculation or a range"),
        ("2^64-1", "calculation or a range"),
        ("0x1F", "Enter it in decimal digits: 31."),
        ("10⁶", "not a whole number"),
    ] {
        let e = error(text);
        assert!(e.contains(message), "{text}: {e}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    for (text, number, note) in [
        ("1,500", "1500", "the commas were taken as thousands separators"),
        ("120,180,360", "120180360", "Read as the single number 120180360"),
        ("1.234.567", "1234567", "the points were taken as"),
        ("1 500", "1500", "the spaces were taken as"),
        ("1\u{202f}234\u{202f}567", "1234567", "the spaces were taken as"),
        ("1'234'567", "1234567", "the apostrophes were taken as"),
        ("1_000", "1000", "the underscores were taken as"),
        ("12.0", "12", "Read as 12"),
        ("1,500.00", "1500", "Read as 1500"),
        ("007", "7", "zeros at the start were ignored"),
        ("1e6", "1000000", "in scientific notation"),
        ("1.5E+3", "1500", "in scientific notation"),
        // Review: the note said "read as 05". The note names the value after zeros at the
        // start are dropped, as the number itself does.
        ("0.5e1", "5", "0.5e1 was read as 5, in scientific notation."),
        ("00.012e3", "12", "00.012e3 was read as 12, in scientific notation."),
        ("012.0", "12", "Read as 12; the point was taken as a decimal point followed only by zeros."),
        ("360.0", "360", "Read as 360; the point"),
        ("-360", "-360", "minus sign"),
        ("−1,500", "-1500", "Read as the single number 1500"),
    ] {
        let f = get(text);
        assert_eq!(f.number(), number);
        assert!(f.notes.iter().any(|n| n.contains(note)), "{text}: {:?}", f.notes);
    }
    for text in ["360", " 360\n", "+360", "\u{feff}360"] {
        assert_eq!((get(text).size, get(text).notes.len()), (360, 0));
    }
}

#[test]
fn zero_one_and_negative() {
    for zero in ["0", "-0", "0.0", "000", "0e5"] {
        assert!(error(zero).contains("0 has no prime factorization"), "{zero}");
    }
    let one = get("1");
    assert_eq!((one.plain().as_str(), one.is_prime, &one.divisors[..]), ("1", false, &[1][..]));
    assert!(one.notes[0].contains("neither prime nor composite"));
    assert_eq!(get("-1").plain(), "-1");
    assert_eq!(get("-7").plain(), "-1 × 7");
    assert!(!get("-7").is_prime);
}

#[test]
fn wrong_input() {
    for text in ["", " \n", "abc", "12 apples", "é😀", "😀12", "１２", "١٢", "NaN", "1.5", "0.5", "0.500", "1e-2", "1.23e1",
        "-", "--5", ".", "5.", ".5", ",500", "1,,500", "0,500", "0x", "0xé", "e5", "1e", "$5", "1.5.2"] {
        let e = error(text);
        assert!(e.contains("Enter") || e.contains("enter"), "{text}: {e}");
    }
    assert!(error("1.5").contains("is not a whole number"));
}

#[test]
fn size_limits() {
    let e = error("340282366920938463463374607431768211456");
    assert!(e.contains("has 39 digits and is too large") && e.contains("2^128 - 1"), "{e}");
    assert!(error("1e39").contains("too large"));
    assert!(error("1e999999999999999999999999").contains("too large"));
    assert!(error(&"9".repeat(200)).contains("has 200 digits"));
    assert!(error(&"9".repeat(201)).contains("longer than 200 characters"));
    assert!(error(&"é".repeat(100_000)).len() < 200);
    for max in [0.0, -1.0, 1.5, 10_001.0, f64::NAN, f64::INFINITY] {
        assert!(factorize("12", max).unwrap_err().contains("from 1 to 10000"));
    }
    let f = factorize("12", 3.0).unwrap();
    assert_eq!(f.divisors, [1, 2, 3]);
    assert!(f.notes[0].contains("smallest 3 of 6"));
    assert_eq!(factorize("12", 6.0).unwrap().notes.len(), 0);
}

#[test]
fn page_text() {
    assert_eq!(
        get("12").report(),
        "12 = 2² × 3\n12 = 2 × 2 × 3\n\nDivisors (6): 1, 2, 3, 4, 6, 12\nSum of divisors: 28, or 16 without 12 itself\n\
         Euler's totient φ(12): 4\n\nDivision by the smallest prime, step by step:\n12 ÷ 2 = 6\n6 ÷ 2 = 3\n3 ÷ 3 = 1"
    );
    assert_eq!(
        get("97").report(),
        "97 is a prime number.\n\nDivisors (2): 1, 97\nSum of divisors: 98, or 1 without 97 itself\nEuler's totient φ(97): 96"
    );
    assert!(get("-7").report().starts_with("-7 = -1 × 7\nNote: "));
    assert!(get("1").report().starts_with("1 = 1\nNote: 1 has no prime factors."));
    assert!(factorize("360", 5.0).unwrap().report().contains("Divisors (first 5 of 24): 1, 2, 3, 4, 5\n"));
}
