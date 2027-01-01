use super::*;

fn idna(s: &str) -> Outcome {
    calculate(s, "idna", "auto").unwrap()
}

fn one(s: &str) -> Name {
    let names = idna(s).names.unwrap();
    assert_eq!(names.len(), 1, "{s}");
    names.into_iter().next().unwrap()
}

fn code(s: &str) -> &'static str {
    let n = one(s);
    assert!(!n.valid && n.result.is_none() && n.ascii.is_none() && !n.idna2008_valid, "{s}");
    n.error.expect(s).code
}

fn noted(n: &Name, text: &str) -> bool {
    n.notes.iter().any(|x| x.contains(text))
}

/// All sample strings of RFC 3492 section 7.1, copied from the text of the RFC.
const RFC_3492: [(&str, &str, &str); 19] = [
    ("A", "0644 064A 0647 0645 0627 0628 062A 0643 0644 0645 0648 0634 0639 0631 0628 064A 061F", "egbpdaj6bu4bxfgehfvwxn"),
    ("B", "4ED6 4EEC 4E3A 4EC0 4E48 4E0D 8BF4 4E2D 6587", "ihqwcrb4cv8a8dqg056pqjye"),
    ("C", "4ED6 5011 7232 4EC0 9EBD 4E0D 8AAA 4E2D 6587", "ihqwctvzc91f659drss3x8bo0yb"),
    ("D", "0050 0072 006F 010D 0070 0072 006F 0073 0074 011B 006E 0065 006D 006C 0075 0076 00ED 010D 0065 0073 006B 0079", "Proprostnemluvesky-uyb24dma41a"),
    ("E", "05DC 05DE 05D4 05D4 05DD 05E4 05E9 05D5 05D8 05DC 05D0 05DE 05D3 05D1 05E8 05D9 05DD 05E2 05D1 05E8 05D9 05EA", "4dbcagdahymbxekheh6e0a7fei0b"),
    ("F", "092F 0939 0932 094B 0917 0939 093F 0928 094D 0926 0940 0915 094D 092F 094B 0902 0928 0939 0940 0902 092C 094B 0932 0938 0915 0924 0947 0939 0948 0902", "i1baa7eci9glrd9b2ae1bj0hfcgg6iyaf8o0a1dig0cd"),
    ("G", "306A 305C 307F 3093 306A 65E5 672C 8A9E 3092 8A71 3057 3066 304F 308C 306A 3044 306E 304B", "n8jok5ay5dzabd5bym9f0cm5685rrjetr6pdxa"),
    ("H", "C138 ACC4 C758 BAA8 B4E0 C0AC B78C B4E4 C774 D55C AD6D C5B4 B97C C774 D574 D55C B2E4 BA74 C5BC B9C8 B098 C88B C744 AE4C", "989aomsvi5e83db1d2a355cv1e0vak1dwrv93d5xbh15a0dt30a5jpsd879ccm6fea98c"),
    ("I", "043F 043E 0447 0435 043C 0443 0436 0435 043E 043D 0438 043D 0435 0433 043E 0432 043E 0440 044F 0442 043F 043E 0440 0443 0441 0441 043A 0438", "b1abfaaepdrnnbgefbaDotcwatmq2g4l"),
    ("J", "0050 006F 0072 0071 0075 00E9 006E 006F 0070 0075 0065 0064 0065 006E 0073 0069 006D 0070 006C 0065 006D 0065 006E 0074 0065 0068 0061 0062 006C 0061 0072 0065 006E 0045 0073 0070 0061 00F1 006F 006C", "PorqunopuedensimplementehablarenEspaol-fmd56a"),
    ("K", "0054 1EA1 0069 0073 0061 006F 0068 1ECD 006B 0068 00F4 006E 0067 0074 0068 1EC3 0063 0068 1EC9 006E 00F3 0069 0074 0069 1EBF 006E 0067 0056 0069 1EC7 0074", "TisaohkhngthchnitingVit-kjcr8268qyxafd2f1b9g"),
    ("L", "0033 5E74 0042 7D44 91D1 516B 5148 751F", "3B-ww4c5e180e575a65lsy2b"),
    ("M", "5B89 5BA4 5948 7F8E 6075 002D 0077 0069 0074 0068 002D 0053 0055 0050 0045 0052 002D 004D 004F 004E 004B 0045 0059 0053", "-with-SUPER-MONKEYS-pc58ag80a8qai00g7n9n"),
    ("N", "0048 0065 006C 006C 006F 002D 0041 006E 006F 0074 0068 0065 0072 002D 0057 0061 0079 002D 305D 308C 305E 308C 306E 5834 6240", "Hello-Another-Way--fc4qua05auwb3674vfr0b"),
    ("O", "3072 3068 3064 5C4B 6839 306E 4E0B 0032", "2-u9tlzr9756bt3uc0v"),
    ("P", "004D 0061 006A 0069 3067 004B 006F 0069 3059 308B 0035 79D2 524D", "MajiKoi5-783gue6qz075azm5e"),
    ("Q", "30D1 30D5 30A3 30FC 0064 0065 30EB 30F3 30D0", "de-jg4avhby1noc0d"),
    ("R", "305D 306E 30B9 30D4 30FC 30C9 3067", "d9juau41awczczp"),
    ("S", "002D 003E 0020 0024 0031 002E 0030 0030 0020 003C 002D", "-> $1.00 <--"),
];

#[test]
fn rfc_3492_samples() {
    for (name, points, punycode) in RFC_3492 {
        let text: String = points.split(' ').map(|p| char::from_u32(u32::from_str_radix(p, 16).unwrap()).unwrap()).collect();
        let encoded = calculate(&text, "raw", "to_ascii").unwrap().raw.unwrap();
        // The capital D of sample I is a mixed-case annotation (appendix A), which is optional.
        assert!(encoded.result.eq_ignore_ascii_case(punycode), "{name}: {}", encoded.result);
        if name != "I" {
            assert_eq!(encoded.result, punycode, "{name}");
        }
        assert_eq!(calculate(punycode, "raw", "to_unicode").unwrap().raw.unwrap().result, text, "{name}");
    }
}

/// Python 3.13: s.encode("punycode"). A run over 6000 random strings, both ways, had no difference.
#[test]
fn raw_like_python() {
    for (text, punycode) in [("bücher", "bcher-kva"), ("münchen", "mnchen-3ya"), ("☕", "53h"), ("i❤", "i-7iq"), ("💩", "ls8h"), ("abc", "abc-"), (" ü", " -eha")] {
        assert_eq!(calculate(text, "raw", "to_ascii").unwrap().raw.unwrap().result, punycode);
        assert_eq!(calculate(punycode, "raw", "to_unicode").unwrap().raw.unwrap().result, text);
    }
}

/// ASCII: Python package idna 3.10 (IDNA 2008) with uts46=True. Older reading: the idna codec
/// built into Python 3.13 (IDNA 2003).
#[test]
fn names_like_python() {
    for (unicode, ascii, old) in [
        ("bücher.de", "xn--bcher-kva.de", "xn--bcher-kva.de"),
        ("münchen.de", "xn--mnchen-3ya.de", "xn--mnchen-3ya.de"),
        ("例え.jp", "xn--r8jz45g.jp", "xn--r8jz45g.jp"),
        ("straße.de", "xn--strae-oqa.de", "strasse.de"),
        ("faß.de", "xn--fa-hia.de", "fass.de"),
        ("βόλος.com", "xn--nxasmm1c.com", "xn--nxasmq6b.com"),
        ("россия.рф", "xn--h1alffa9f.xn--p1ai", "xn--h1alffa9f.xn--p1ai"),
        ("中国.cn", "xn--fiqs8s.cn", "xn--fiqs8s.cn"),
        ("한국.kr", "xn--3e0b707e.kr", "xn--3e0b707e.kr"),
        ("नमस्ते.भारत", "xn--h2bhs4b8d8a.xn--h2brj9c", "xn--h2bhs4b8d8a.xn--h2brj9c"),
        ("שלום.ישראל", "xn--9dbne9b.xn--4dbrk0ce", "xn--9dbne9b.xn--4dbrk0ce"),
    ] {
        let n = one(unicode);
        assert_eq!((n.result.as_deref(), n.direction), (Some(ascii), "to_ascii"));
        assert!(n.valid && n.idna2008_valid, "{unicode}");
        assert_eq!(n.idna2003_ascii.as_deref(), (old != ascii).then_some(old));
        assert_eq!(noted(&n, "Two standards differ"), old != ascii);
        let back = one(ascii);
        assert_eq!((back.result.as_deref(), back.direction), (Some(unicode), "to_unicode"));
    }
}

/// Rows of IdnaTestV2.txt of Unicode. All 5990 rows of version 18.0.0 that this tool can read
/// were compared; they differ only in the root dot and the forbidden ASCII characters.
#[test]
fn unicode_conformance_rows() {
    // V4: still xn-- after decoding. The idna crate alone accepts this one.
    assert_eq!(code("xn--xn--a--gua.pt"), "punycode_invalid");
    // C1 and C2.
    assert_eq!(code("a\u{200C}b"), "joiner_context");
    assert_eq!(code("a\u{200D}b"), "joiner_context");
    // B1, B5 and B6.
    assert_eq!(code("0à.\u{05D0}"), "bidi");
    assert_eq!(code("à\u{05D0}"), "bidi");
    // Valid rows.
    assert_eq!(one("xn--fa-hia.de").unicode.unwrap(), "faß.de");
    assert_eq!(one("Bücher.de").ascii.unwrap(), "xn--bcher-kva.de");
    assert_eq!(one("日本語。ＪＰ").ascii.unwrap(), "xn--wgv71a119e.jp");
    assert_eq!(one("☕.us").ascii.unwrap(), "xn--53h.us");
    // The status V7: U+1160 is removed by the mapping, so it must not be in a decoded label.
    assert_eq!(code("xn--n3b742bkqf4ty"), "punycode_not_canonical");
}

#[test]
fn composed_and_decomposed_are_the_same() {
    let n = one("BU\u{308}CHER.de");
    assert_eq!(n.ascii.as_deref(), Some("xn--bcher-kva.de"));
    assert!(noted(&n, "capitals became lower case, letters and their separate accents or parts were joined (NFC)"));
    assert!(noted(&one("bu\u{AD}cher.de"), "invisible characters were removed"));
    assert!(noted(&one("ｂücher.de"), "compatibility characters were replaced"));
}

#[test]
fn all_full_stops_separate_labels() {
    for dot in ['。', '．', '｡'] {
        let n = one(&format!("www{dot}bücher{dot}de"));
        assert_eq!(n.ascii.as_deref(), Some("www.xn--bcher-kva.de"));
        assert_eq!(n.labels.len(), 3);
        assert!(noted(&n, "separates labels"));
    }
    assert_eq!(one("bücher.de.").ascii.as_deref(), Some("xn--bcher-kva.de."));
    assert_eq!(code("a..b"), "empty_label");
    assert_eq!(code(".de"), "empty_label");
    assert_eq!(code("."), "empty_label");
    // No other character becomes a full stop, or the labels would be counted wrong.
    for c in ('\u{80}'..=char::MAX).filter(|c| !input::DOTS.contains(c)) {
        assert!(!uni::map_char(c).contains('.'), "{c:?}");
    }
}

/// Python: len("xn--" + ("ü" + "a" * 55).encode("punycode")) is 63, and 64 with 56.
#[test]
fn length_limits() {
    assert!(one(&format!("ü{}", "a".repeat(55))).valid);
    let long = one(&format!("ü{}", "a".repeat(56)));
    assert!(long.error.unwrap().message.contains("64 bytes"));
    assert!(one(&"a".repeat(63)).valid);
    assert_eq!(code(&"a".repeat(64)), "label_too_long");
    // RFC 1035: 255 octets on the wire, which is 253 characters.
    let name = |last: usize| format!("{}{}", format!("{}.", "a".repeat(63)).repeat(3), "b".repeat(last));
    assert!(one(&name(61)).valid && one(&format!("{}.", name(61))).valid);
    assert_eq!(code(&name(62)), "name_too_long");
    assert_eq!(code(&"ü".repeat(1001)), "name_too_long");
    assert_eq!(code(&"ü".repeat(1000)), "label_too_long");
}

#[test]
fn spoofed_labels_are_refused() {
    for (label, expected, text) in [
        ("xn--abc-", "punycode_ascii", "plain ASCII"),
        ("xn--", "punycode_invalid", "nothing after"),
        ("xn--a!b", "punycode_invalid", "not valid Punycode"),
        ("xn--99999999", "punycode_invalid", "not valid Punycode"),
        ("xn--ü", "punycode_invalid", "Remove xn--"),
        // Python: "Bücher".encode("punycode") is Bcher-kva; "bÜcher" gives bcher-2pa.
        ("xn--bcher-2pa", "punycode_not_canonical", "xn--bcher-kva"),
        // Python: "bu\u0308cher".encode("punycode") is bucher-xyd.
        ("xn--bucher-xyd", "punycode_not_canonical", "xn--bcher-kva"),
    ] {
        let n = one(label);
        let e = n.error.clone().expect(label);
        assert_eq!(e.code, expected, "{label}: {}", e.message);
        assert!(e.message.contains(text), "{label}: {}", e.message);
        assert_eq!(n.labels[0].form, "punycode");
    }
}

/// Script values: Scripts.txt of Unicode. а is U+0430, Cyrillic.
#[test]
fn scripts_are_reported() {
    let n = one("p\u{430}ypal.com");
    assert!(n.valid);
    assert_eq!(n.labels[0].scripts, ["Latin", "Cyrillic"]);
    assert_eq!(n.labels[1].scripts, ["Latin"]);
    assert!(noted(&n, "2 scripts") && noted(&n, "Cyrillic (а U+0430)") && !noted(&n, "normally"));
    let n = one("日本のカメラ.jp");
    assert_eq!(n.labels[0].scripts, ["Han", "Hiragana", "Katakana"]);
    assert!(noted(&n, "Japanese is normally"));
    assert_eq!(one("123.de").labels[0].scripts, ["Common"]);
    assert!(!noted(&one("bücher.de"), "scripts"));
}

/// Python package idna 3.10 refuses each of these too. Its table for RFC 5892 was compared
/// with this one for all 140945 code points that UTS 46 leaves unchanged: no difference.
#[test]
fn strict_idna_2008_says_which_rule() {
    for (name, rule) in [
        ("☕.ws", "symbol"),
        ("i❤.ws", "RFC 5892"),
        ("-a.com", "RFC 5891"),
        ("ü-.com", "RFC 5891"),
        ("ab--ü.com", "positions 3 and 4"),
        ("r3---sn.com", "positions 3 and 4"),
        ("a_b.com", "LDH"),
        ("*.bücher.de", "LDH"),
        ("a·b.cat", "appendix A.3"),
        ("a・b.jp", "appendix A.7"),
    ] {
        let n = one(name);
        assert!(n.valid && !n.idna2008_valid, "{name}");
        assert!(n.idna2008_reason.as_deref().unwrap().contains(rule), "{name}: {:?}", n.idna2008_reason);
    }
    assert!(one("col·legi.cat").idna2008_valid && one("カ・メ.jp").idna2008_valid);
    assert_eq!(code("👨\u{200D}👩.ws"), "joiner_context");
}

#[test]
fn urls_and_addresses() {
    for (item, kind, host, full) in [
        ("https://user:x@bücher.de:8080/käse?x=ü#é", input::Kind::Url, "bücher.de", "https://user:x@xn--bcher-kva.de:8080/käse?x=ü#é"),
        ("//bücher.de/a", input::Kind::Url, "bücher.de", "//xn--bcher-kva.de/a"),
        ("bücher.de/a@b", input::Kind::Url, "bücher.de", "xn--bcher-kva.de/a@b"),
        ("bücher.de:443", input::Kind::Url, "bücher.de", "xn--bcher-kva.de:443"),
        ("jörg@bücher.de", input::Kind::Email, "bücher.de", "jörg@xn--bcher-kva.de"),
        ("MAILTO:a@bücher.de?subject=x", input::Kind::Email, "bücher.de", "MAILTO:a@xn--bcher-kva.de?subject=x"),
        ("Jörg B <j@bücher.de>", input::Kind::Email, "bücher.de", "j@xn--bcher-kva.de"),
    ] {
        let n = one(item);
        assert_eq!((n.kind, n.host.as_str(), n.full.as_deref()), (kind, host, Some(full)), "{item}");
        assert_eq!(n.result.as_deref(), Some("xn--bcher-kva.de"));
        assert!(noted(&n, "Only the"), "{item}");
    }
    assert!(noted(&one("jörg@bücher.de"), "SMTPUTF8") && !noted(&one("j@bücher.de"), "SMTPUTF8"));
    assert_eq!(one("https://b%C3%BCcher.de/").result.as_deref(), Some("xn--bcher-kva.de"));
    assert_eq!(code("https://"), "no_host");
    assert_eq!(code("user@"), "no_host");
    assert_eq!(code("http://[::1]:80/"), "ip_address");
    assert_eq!(code("2001:db8::1"), "ip_address");
}

#[test]
fn lists() {
    let split = |s: &str| idna(s).names.unwrap().into_iter().map(|n| n.input).collect::<Vec<_>>();
    assert_eq!(split("a.de, b.de;c.de\r\n\n d.de\te.de 例え.jp、ü.de，x.cn"), ["a.de", "b.de", "c.de", "d.de", "e.de", "例え.jp", "ü.de", "x.cn"]);
    assert_eq!(split("https://a.de/x,https://b.de/y z.de"), ["https://a.de/x", "https://b.de/y", "z.de"]);
    let o = idna("bücher.de\nexample.com\na..b");
    assert_eq!((o.valid_count, o.invalid_count), (Some(2), Some(1)));
    assert_eq!(o.text, "3 names: 1 converted, 1 already plain ASCII, 1 not valid.");
    assert!(calculate(&"ü.de\n".repeat(1000), "", "").is_ok());
    assert!(calculate(&"ü.de\n".repeat(1001), "", "").unwrap_err().contains("1001 names"));
    assert!(calculate(&"ü".repeat(200_001), "", "").unwrap_err().contains("limit is 200000"));
    assert!(calculate(&format!("{}a\n", "a.".repeat(126)).repeat(80), "", "").unwrap_err().contains("10000 labels"));
}

#[test]
fn direction() {
    let run = |s: &str, d: &str| calculate(s, "idna", d).unwrap().names.unwrap().remove(0);
    assert_eq!(run("xn--bcher-kva.de", "to_ascii").result.as_deref(), Some("xn--bcher-kva.de"));
    assert_eq!(run("BÜCHER.de", "to_unicode").result.as_deref(), Some("bücher.de"));
    let n = one("Example.COM");
    assert_eq!((n.result.as_deref(), n.direction), (Some("example.com"), "none"));
    assert!(calculate("a.de", "idna", "up").unwrap_err().contains("auto, to_ascii or to_unicode"));
    assert!(calculate("a.de", "idna2003", "").unwrap_err().contains("idna or raw"));
}

/// Input that a person could mean in two ways: refused with advice, or the reading is named.
#[test]
fn two_readings_are_refused_or_named() {
    // 1. One name with a stray space, or two names.
    assert!(one("my domain.com").error.unwrap().message.contains("put each on its own line"));
    // 2. Raw Punycode without its prefix, or a plain name with a hyphen.
    assert!(noted(&one("bcher-kva"), "stands for \"bücher\""));
    assert!(!noted(&one("foo-bar"), "no xn-- prefix") && !noted(&one("my-shop"), "no xn-- prefix"));
    // 3. ß: two standards, two names.
    assert!(noted(&one("straße.de"), "\"strasse.de\", which is a different name"));
    // 4. Both forms in one name.
    assert!(noted(&one("bücher.xn--p1ai"), "set direction to to_unicode"));
    assert_eq!(one("bücher.xn--p1ai").result.as_deref(), Some("xn--bcher-kva.xn--p1ai"));
    // 5. ASCII in raw mode: Punycode, or text to encode.
    let o = calculate("bcher-kva", "raw", "auto").unwrap();
    assert_eq!(o.raw.unwrap().result, "bücher");
    assert!(o.notes[0].contains("read as Punycode"));
    // 6. xn-- in raw mode.
    for d in ["auto", "to_unicode"] {
        assert!(calculate("xn--bcher-kva", "raw", d).unwrap_err().contains("Use mode idna"));
    }
    // 7. "?" for a lost letter, or the query of a URL.
    assert!(one("b?cher.de").error.unwrap().message.contains("lost"));
    // 8. A comma in a URL, or a second name.
    assert!(noted(&one("bücher.de/a,ü.de"), "read as part of the URL"));
    // 9. An IP address is not a name; a number at the end is read as one.
    assert!(noted(&one("192.168.0.1"), "IPv4 address, not a domain name"));
    assert!(noted(&one("ü.123"), "last label is a number") && !noted(&one("1.de"), "number"));
    // 10. An HTML entity, or two names separated by a semicolon.
    assert_eq!(code("b&uuml;cher.de"), "html_entity");
    // 11. Several lines in raw mode.
    assert!(calculate("ü\nä", "raw", "auto").unwrap_err().contains("one string"));
    // 12. A user name that looks like the host.
    assert!(noted(&one("https://bank.com@ü.de/"), "user name, not the host"));
}

#[test]
fn raw_notes_and_errors() {
    let run = |s: &str, d: &str| calculate(s, "raw", d);
    // Python: "bu\u0308cher".encode("punycode") is bucher-xyd.
    let o = run("bu\u{308}cher", "auto").unwrap();
    assert_eq!(o.raw.unwrap().result, "bucher-xyd");
    assert!(o.notes[0].contains("bcher-kva"));
    assert!(run("Bücher", "auto").unwrap().notes[0].contains("keeps capitals"));
    assert!(run("abc", "to_ascii").unwrap().notes[0].contains("and a hyphen"));
    assert!(run("hello world", "auto").unwrap_err().contains("set direction to to_ascii"));
    assert!(run("bücher", "to_unicode").unwrap_err().contains("all ASCII"));
    assert!(run("99999999", "auto").unwrap_err().contains("not valid Punycode"));
    assert!(run("\n", "auto").unwrap_err().contains("Enter a string"));
    assert!(run(&"ü".repeat(MAX_TEXT), "auto").is_ok());
    assert!(run(&"ü".repeat(MAX_TEXT + 1), "auto").unwrap_err().contains("at most 2000"));
    assert!(run(&"a".repeat(MAX_PUNYCODE + 1), "auto").unwrap_err().contains("at most 10000"));
    // The largest code point at the largest length does not overflow.
    assert!(run(&format!("{}\u{10FFFF}", "a".repeat(MAX_TEXT - 1)), "auto").is_ok());
}

#[test]
fn odd_input_does_not_panic() {
    for s in ["", " ", ",", ";;", "\u{0}", "@", "@@", "://", "//", "<>", "\"\"", "xn--", "XN--Ü", "é", "%", "%é%2", "&;", "&#;", "ü:", ":80", "[", "]", "[]:1", "\u{200D}", "\u{AD}", "\u{FFFD}", "https://\u{308}", "a@b@ü", "mailto:", "mailt€:x", "xn-€", "...", "。。"] {
        for (mode, d) in [("idna", "auto"), ("idna", "to_unicode"), ("raw", "auto"), ("raw", "to_unicode"), ("raw", "to_ascii")] {
            if let Ok(o) = calculate(s, mode, d) {
                assert!(!o.report().is_empty() && !o.text.is_empty(), "{s}");
            }
        }
    }
    assert!(calculate(" \n", "", "").unwrap_err().contains("Enter a domain name"));
}

#[test]
fn report_text() {
    assert_eq!(
        idna("https://faß.de/x").report(),
        "xn--fa-hia.de\n\nWith the rest: https://xn--fa-hia.de/x\nUnicode: faß.de\nASCII: xn--fa-hia.de\nUTS 46 (browsers): valid\nStrict IDNA 2008: valid\n\
         Label faß = xn--fa-hia (Latin)\nLabel de (Latin)\nNote: Only the host of the URL was converted; the rest was not changed.\n\
         Note: Two standards differ on \"ß\" (U+00DF). Current browsers use \"xn--fa-hia.de\" (non-transitional); software with the older rules (IDNA 2003 or transitional, such as the built-in idna codec of Python) turns the Unicode form into \"fass.de\", which is a different name."
    );
}

/// Expected hosts from the URL class of Node (WHATWG URL).
#[test]
fn slashes_as_browsers_read_them() {
    for s in ["https:/bücher.de/x", "https:///bücher.de/x", "https:\\\\bücher.de/x", "HTTPS:/bücher.de", "https://bücher.de\\@evil.com/"] {
        assert_eq!(one(s).ascii.as_deref(), Some("xn--bcher-kva.de"), "{s}");
    }
    assert_eq!(one("foo://bücher.de\\@evil.com/").ascii.as_deref(), Some("evil.com"));
    assert_eq!(one("foo://bücher.de/x").ascii.as_deref(), Some("xn--bcher-kva.de"));
    assert_eq!(one("http:80").ascii.as_deref(), Some("http"));
    assert_eq!(one("(bücher.de)").ascii.as_deref(), Some("xn--bcher-kva.de"));
}
