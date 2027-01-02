use super::*;

fn make(to: &str, cc: &str, bcc: &str, subject: &str, body: &str) -> Result<Link, String> {
    generate(&Input { to, cc, bcc, subject, body, link_text: "" })
}

fn uri(to: &str, cc: &str, subject: &str, body: &str) -> String {
    make(to, cc, "", subject, body).unwrap().uri
}

fn error(to: &str) -> String {
    make(to, "", "", "", "").unwrap_err()
}

fn notes(to: &str, subject: &str, body: &str) -> String {
    make(to, "", "", subject, body).unwrap().notes.join("\n")
}

/// RFC 6068 section 6.1, all examples that need no other header field (line folds removed).
#[test]
fn rfc6068_basic_examples() {
    for (to, cc, subject, body, expected) in [
        ("chris@example.com", "", "", "", "mailto:chris@example.com"),
        ("infobot@example.com", "", "current-issue", "", "mailto:infobot@example.com?subject=current-issue"),
        ("infobot@example.com", "", "", "send current-issue", "mailto:infobot@example.com?body=send%20current-issue"),
        ("infobot@example.com", "", "", "send current-issue\nsend index", "mailto:infobot@example.com?body=send%20current-issue%0D%0Asend%20index"),
        ("majordomo@example.com", "", "", "subscribe bamboo-l", "mailto:majordomo@example.com?body=subscribe%20bamboo-l"),
        ("joe@example.com", "bob@example.com", "", "hello", "mailto:joe@example.com?cc=bob@example.com&body=hello"),
        ("gorby%kremvax@example.com", "", "", "", "mailto:gorby%25kremvax@example.com"),
        ("unlikely?address@example.com", "", "", "", "mailto:unlikely%3Faddress@example.com"),
        ("Mike&family@example.org", "", "", "", "mailto:Mike%26family@example.org"),
    ] {
        let link = make(to, cc, "", subject, body).unwrap();
        assert_eq!(link.uri, expected);
        assert_eq!((link.length, link.notes.len()), (expected.len(), 0), "{:?}", link.notes);
    }
    // Section 2: several addresses.
    assert_eq!(uri("addr1@an.example, addr2@an.example", "", "", ""), "mailto:addr1@an.example,addr2@an.example");
}

/// RFC 6068 section 6.2.
#[test]
fn rfc6068_complicated_addresses() {
    for (to, expected) in [
        (r#""not@me"@example.org"#, "mailto:%22not%40me%22@example.org"),
        (r#""oh\\no"@example.org"#, "mailto:%22oh%5C%5Cno%22@example.org"),
        (r#""\\\"it's\ ugly\\\""@example.org"#, "mailto:%22%5C%5C%5C%22it's%5C%20ugly%5C%5C%5C%22%22@example.org"),
    ] {
        assert_eq!(uri(to, "", "", ""), expected);
    }
}

/// RFC 6068 section 6.3. For the Japanese domain the RFC gives the ASCII form in the message
/// that results, and section 2 recommends that form in the URI.
#[test]
fn rfc6068_utf8_examples() {
    assert_eq!(uri("user@example.org", "", "café", ""), "mailto:user@example.org?subject=caf%C3%A9");
    assert_eq!(uri("user@example.org", "", "=?utf-8?Q?caf=C3=A9?=", ""), "mailto:user@example.org?subject=%3D%3Futf-8%3FQ%3Fcaf%3DC3%3DA9%3F%3D");
    assert_eq!(uri("user@example.org", "", "=?iso-8859-1?Q?caf=E9?=", ""), "mailto:user@example.org?subject=%3D%3Fiso-8859-1%3FQ%3Fcaf%3DE9%3F%3D");
    assert_eq!(uri("user@example.org", "", "café", "café"), "mailto:user@example.org?subject=caf%C3%A9&body=caf%C3%A9");
    let link = make("user@納豆.example.org", "", "", "Test", "NATTO").unwrap();
    assert_eq!(link.uri, "mailto:user@xn--99zt52a.example.org?subject=Test&body=NATTO");
    assert_eq!(link.to, ["user@納豆.example.org"]);
    assert_eq!(link.notes, ["to: the domain is written in its ASCII form, which more email programs understand: 納豆.example.org as xn--99zt52a.example.org."]);
}

/// The anchor in RFC 6068 section 6.1, whose text is the URI itself.
#[test]
fn rfc6068_html_example() {
    let plain = "mailto:joe@an.example?cc=bob@an.example&body=hello";
    let link = generate(&Input { to: "joe@an.example", cc: "bob@an.example", body: "hello", link_text: plain, ..Input::default() }).unwrap();
    assert_eq!(link.uri, plain);
    assert_eq!(link.html, r#"<a href="mailto:joe@an.example?cc=bob@an.example&amp;body=hello">mailto:joe@an.example?cc=bob@an.example&amp;body=hello</a>"#);
}

/// Python 3.13: urllib.parse.quote(text, safe="").
#[test]
fn python_quote() {
    let text = "50% off? A&B = #1 + tea/coffee; “quotes” 'x' (y) *z* ~ 日本 🎉";
    let quoted = "50%25%20off%3F%20A%26B%20%3D%20%231%20%2B%20tea%2Fcoffee%3B%20%E2%80%9Cquotes%E2%80%9D%20%27x%27%20%28y%29%20%2Az%2A%20~%20%E6%97%A5%E6%9C%AC%20%F0%9F%8E%89";
    assert_eq!(uri("", "", text, text), format!("mailto:?subject={quoted}&body={quoted}"));
}

/// Python 3.13: html.escape(text). The Markdown form follows CommonMark 0.31 section 2.4.
#[test]
fn html_and_markdown_text() {
    let link = generate(&Input { to: "it's_me@example.com", subject: "a\"b>(c", link_text: "Tom & \"Jane\" <x> 'y'", ..Input::default() }).unwrap();
    assert_eq!(link.uri, "mailto:it's_me@example.com?subject=a%22b%3E%28c");
    assert_eq!(link.html, "<a href=\"mailto:it&#x27;s_me@example.com?subject=a%22b%3E%28c\">Tom &amp; &quot;Jane&quot; &lt;x&gt; &#x27;y&#x27;</a>");
    assert_eq!(link.markdown, r#"[Tom \& "Jane" \<x\> 'y'](mailto:it's_me@example.com?subject=a%22b%3E%28c)"#);
    // Without a text: the only address, or a phrase.
    assert_eq!(make("a_b@example.com", "", "", "", "").unwrap().markdown, r"[a\_b@example.com](mailto:a_b@example.com)");
    assert_eq!(make("a@example.com, b@example.com", "", "", "", "").unwrap().markdown, "[Send email](mailto:a@example.com,b@example.com)");
    assert_eq!(make("", "", "", "Hi", "").unwrap().html, "<a href=\"mailto:?subject=Hi\">Send email</a>");
}

/// RFC 6068 section 5: bill+ietf@example.org keeps its plus, and a plus may be %2B.
#[test]
fn plus_signs() {
    let link = make("bill+ietf@example.org", "a+b@x.org", "c+d@x.org", "C++ 1 + 1", "").unwrap();
    assert_eq!(link.uri, "mailto:bill+ietf@example.org?cc=a%2Bb@x.org&bcc=c%2Bd@x.org&subject=C%2B%2B%201%20%2B%201");
    assert_eq!((link.to, link.cc, link.bcc), (vec!["bill+ietf@example.org".into()], vec!["a+b@x.org".into()], vec!["c+d@x.org".into()]));
}

/// Section 5: "line breaks in the body of a message MUST be encoded with %0D%0A".
#[test]
fn line_breaks() {
    for (body, encoded) in [("a\nb", "a%0D%0Ab"), ("a\r\nb", "a%0D%0Ab"), ("a\rb", "a%0D%0Ab"), ("a\n\nb\r\n\r\nc\n", "a%0D%0A%0D%0Ab%0D%0A%0D%0Ac%0D%0A"), ("a\u{2028}b\u{b}c", "a%0D%0Ab%0D%0Ac"), ("a\tb", "a%09b")] {
        assert_eq!(uri("", "", "", body), format!("mailto:?body={encoded}"));
    }
    for breaking in ["\n", "\r", "\r\n", "\u{2028}", "\u{85}"] {
        assert!(error(&format!("a@x.org{breaking}Bcc: b@x.org")).contains("line break"));
        assert!(make("a@x.org", &format!("b@x.org{breaking}"), "", "", "").unwrap_err().starts_with("cc contains a line break"));
        assert!(make("a@x.org", "", "", &format!("Hi{breaking}Bcc: b@x.org"), "").unwrap_err().starts_with("subject contains a line break"));
        assert!(generate(&Input { to: "a@x.org", link_text: &format!("a{breaking}b"), ..Input::default() }).unwrap_err().starts_with("link_text contains a line break"));
    }
    assert!(make("a@x.org", "", "", "a\tb", "").unwrap_err().contains("tab"));
    assert!(make("a@x.org", "", "", "", "a\0b").unwrap_err().contains("U+0000"));
    assert!(error("a\u{7f}@x.org").contains("U+007F"));
}

#[test]
fn names_are_dropped() {
    for typed in [
        "\"Doe, Jane\" <jane@example.com>",
        "Jane Doe <jane@example.com>",
        "\"Jane \\\"JD\\\" Doe; <CEO>\" <jane@example.com>",
        "Jané Døe <jane@example.com>",
        "'Jane' <jane@example.com>",
        "jane@example.com <jane@example.com>",
        "Jane @ Work <jane@example.com>",
    ] {
        let link = make(typed, "", "", "", "").unwrap();
        assert_eq!(link.uri, "mailto:jane@example.com", "{typed}");
        assert!(link.notes[0].starts_with("to: names are left out"), "{typed}");
        assert_eq!(link.html, "<a href=\"mailto:jane@example.com\">jane@example.com</a>");
        // The next address is still found.
        assert_eq!(uri(&format!("{typed}, bob@example.com"), "", "", ""), "mailto:jane@example.com,bob@example.com");
    }
    assert!(notes("<jane@example.com>", "", "").is_empty());
}

/// Input that a person could mean in two ways: refused, or read in one way with a note.
#[test]
fn two_meanings() {
    // A name with a comma, or a forgotten address?
    assert!(error("Doe, Jane <jane@example.com>").contains("\"Doe\" is not an email address: it has no @. If it is part of a name with a comma"));
    // Two addresses, or a typo?
    assert!(error("a@example.com b@example.com").contains("comma between two addresses"));
    assert!(error("<a@example.com><b@example.com>").contains("angle brackets"));
    assert!(error("<a@example.com> b@example.com").contains("comma between two addresses"));
    // Which of the two addresses?
    assert!(error("boss@example.com <jane@example.org>").contains("two different addresses"));
    // Text with %20, or text that was encoded before?
    assert!(notes("", "Hello%20World", "").contains("subject contains %20"));
    assert_eq!(uri("", "", "Hello%20World", ""), "mailto:?subject=Hello%2520World");
    assert!(notes("a%2Bb@example.com", "", "").contains("percent sign is taken as part of the address"));
    assert!(notes("", "", "é%é 100% 5%-7%").is_empty());
    assert!(error("jane%40example.com").contains("@ instead of %40"));
    // Two characters, or a new line?
    assert!(notes("", "", r"Hi\nBye").contains("real line break"));
    assert_eq!(uri("", "", "", r"Hi\nBye"), "mailto:?body=Hi%5CnBye");
    // HTML, or text about HTML?
    assert!(notes("", "", "Hi<br>Bye").contains("(<br)"));
    assert!(notes("", "Q&amp;A", "").contains("(&amp;)"));
    assert!(notes("", "a < b", "Write to <jane@example.com> <3").is_empty());
    // Semicolons.
    let link = make("a@example.com; b@example.com", "", "", "", "").unwrap();
    assert_eq!(link.uri, "mailto:a@example.com,b@example.com");
    assert!(link.notes[0].contains("semicolons were read as separators"));
    assert!(notes("a@example.com;", "", "").is_empty());
    // A missing address, or a comma too many?
    assert!(notes("a@example.com,, b@example.com", "", "").contains("empty place"));
    assert!(notes("a@example.com, ", "", "").is_empty());
    // A local host, or a missing ".com"?
    assert!(notes("jane@example", "", "").contains("no dot"));
    // The end of a sentence, or of a domain?
    assert!(error("jane@example.com.").contains("remove the dot"));
    // An address or a finished link?
    assert_eq!(uri("MAILTO:jane@example.com", "", "", ""), "mailto:jane@example.com");
    assert!(error("mailto:jane@example.com?subject=Hi").contains("finished mailto link"));
    assert!(error("jane@192.0.2.1").contains("square brackets"));
}

#[test]
fn repeated_addresses() {
    let link = make("a@example.com, A@example.com, a@EXAMPLE.com", "b@example.com, a@example.com", "b@example.com", "", "").unwrap();
    assert_eq!(link.uri, "mailto:a@example.com,A@example.com?cc=b@example.com");
    assert_eq!(link.notes, [
        "Left out of to, because the link already has it: a@EXAMPLE.com.",
        "Left out of cc, because the link already has it: a@example.com.",
        "Left out of bcc, because the link already has it: b@example.com.",
    ]);
    assert!(make("", "", "b@example.com", "", "").unwrap().notes[0].starts_with("bcc is not secret"));
}

#[test]
fn addresses() {
    // RFC 5321 section 4.1.3 for the brackets; the RFC 6068 grammar has them percent-encoded.
    assert_eq!(uri("jane@[192.0.2.1], jane@[IPv6:2001:db8::1]", "", "", ""), "mailto:jane@%5B192.0.2.1%5D,jane@%5BIPv6:2001:db8::1%5D");
    assert_eq!(uri("a!#$&'*+-/=?^_`{|}~b@example.com", "", "", ""), "mailto:a!%23$%26'*+-%2F%3D%3F%5E_%60%7B%7C%7D~b@example.com");
    assert_eq!(uri("jörg@example.com", "", "", ""), "mailto:j%C3%B6rg@example.com");
    assert!(notes("jörg@example.com", "", "").contains("outside ASCII"));
    let (local, label) = ("a".repeat(64), "b".repeat(63));
    assert!(make(&format!("{local}@{label}.com"), "", "", "", "").is_ok());
    for (bad, message) in [
        (format!("{local}a@example.com"), "at most 64"),
        (format!("a@{label}b.com"), "at most 63"),
        (format!("a@{}com", format!("{label}.").repeat(4)), "at most 253"),
        (format!("{local}@{}com", format!("{label}.").repeat(3)), "at most 254"),
        (format!("a@{}", "納".repeat(300)), "at most 253"),
        ("jane".into(), "no @"),
        ("@example.com".into(), "nothing before"),
        ("jane@".into(), "nothing after"),
        ("jane@@example.com".into(), "more than one @"),
        (".jane@example.com".into(), "a dot cannot"),
        ("ja..ne@example.com".into(), "a dot cannot"),
        ("jane doe@example.com".into(), "a space before"),
        ("jane(work)@example.com".into(), "\"(\" is not allowed"),
        ("To: jane@example.com".into(), "\":\" is not allowed"),
        ("jane@exa mple.com".into(), "a space after"),
        ("jane@example..com".into(), "two dots"),
        ("jane@-example.com".into(), "hyphen"),
        ("jane@exa_mple.com".into(), "\"_\" is not allowed"),
        ("jane@example.com?subject=Hi".into(), "\"?\" is not allowed"),
        ("jane@[300.0.2.1]".into(), "square brackets"),
        ("jane@[".into(), "square brackets"),
        ("\"jane@example.com".into(), "quote is not closed"),
        ("\"a\"b\"c\"@example.com".into(), "quotes before the @"),
        ("\"a\"\"b\"@example.com".into(), "quotes before the @"),
        ("\"\"@example.com".into(), "quotes before the @"),
        ("Jane <jane@example.com".into(), "no matching"),
        ("jane@example.com>".into(), "do not fit"),
        ("jane\u{200b}@example.com".into(), "U+200B"),
        ("a@example.com\tb@example.com".into(), "contains a tab"),
        (", ;".into(), "no address"),
        ("“Doe, Jane” <jane@example.com>".into(), "no @"),
        ("é".repeat(200), "no @"),
    ] {
        let e = error(&bad);
        assert!(e.contains(message), "{bad}: {e}");
    }
}

#[test]
fn limits() {
    // "mailto:?body=" has 13 characters.
    let body = |n: usize| make("", "", "", "", &"x".repeat(n));
    assert!(body(1987).unwrap().notes.is_empty());
    let long = body(1988).unwrap();
    assert_eq!(long.length, 2001);
    assert!(long.notes[0].starts_with("The link has 2001 characters."));
    assert_eq!(body(31_987).unwrap().length, MAX_LINK);
    assert!(body(31_988).unwrap_err().starts_with("The link would have 32001 characters"));
    assert!(body(32_001).unwrap_err().starts_with("body is too long: at most 32000"));
    for (text, length) in [(" x", 4), ("\nx", 7), ("éx", 7), ("🎉x", 13)] {
        assert_eq!(make("", "", "", "", text).unwrap().length, 13 + length);
    }
    for input in [Input::default(), Input { to: " ", subject: " ", body: "\n", link_text: "Hi", ..Input::default() }] {
        assert!(generate(&input).unwrap_err().starts_with("Nothing to put in the link"));
    }
}
