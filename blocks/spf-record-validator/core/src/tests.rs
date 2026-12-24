use super::*;

fn ok(record: &str) -> Report {
    check(record, "").unwrap_or_else(|e| panic!("{record}: {e}"))
}

fn err(record: &str) -> String {
    check(record, "").map(|r| r.summary).expect_err(record)
}

/// The messages of one severity, in one text.
fn found(r: &Report, severity: Severity) -> String {
    r.findings.iter().filter(|f| f.severity == severity).map(|f| f.message.as_str()).collect::<Vec<_>>().join("\n")
}

/// Records and results of the official RFC 7208 test suite (openspf, rfc7208-tests.yml, as shipped
/// with pyspf 2.0.14). `false` stands for the result permerror, `true` for any other result. Left
/// out: tests with more than one allowed result, and those that depend only on DNS answers.
#[rustfmt::skip]
const SUITE: [(&str, bool); 137] = [
    ("v=spf1 -all", true), // longlabel
    ("v=spf1 -all exp=exp.example.net", true), // nolocalpart
    ("v=spf1 a:\u{00ef}\u{00bb}\u{00bf}garbage.example.net -all", false), // non-ascii-policy
    ("v=spf1 \u{0080}a:example.net -all", false), // non-ascii-mech
    ("v=spf1 a:example.net \u{0096}all", false), // non-ascii-result
    ("v=spf1 a:ctrl.example.com\rptr -all", false), // control-char-policy
    ("v=spf1 a  -all", true), // two-spaces
    ("v=spf1 a -all ", true), // trailing-space
    ("v=spf1 ip4:192.0.2.5 -all", true), // null-text
    ("v=spf1 ip4:192.0.2.5\n include:spf.protection.outlook.com ~all", false), // badip4
    ("v=spf1", true), // empty
    ("v=SpF1 ~all", true), // case-insensitive
    ("v=spf1 ip4:1.2.3.4 -all moo", false), // detect-errors-anywhere
    ("v=spf1 moo.cow-far_out=man:dog/cat ip4:1.2.3.4 -all", true), // modifier-charset-good
    ("v=spf1 moo.cow/far_out=man:dog/cat ip4:1.2.3.4 -all", false), // modifier-charset-bad1
    ("v=spf1 moo.cow:far_out=man:dog/cat ip4:1.2.3.4 -all", false), // modifier-charset-bad2
    ("v=spf1 redirect=t5.example.com ~all", true), // redirect-after-mechanisms1
    ("v=spf1 ip4:1.2.3.4 redirect=t2.example.com", true), // redirect-after-mechanisms2
    ("v=spf1 ip4:1.2.3.4", true), // default-result
    ("v=spf1 ip4:1.2.3.4 redirect:t2.example.com", false), // redirect-is-modifier
    ("v=spf1 a:foo-bar -all", false), // invalid-domain
    ("v=spf1 -all.", false), // all-dot
    ("v=spf1 -all:foobar", false), // all-arg
    ("v=spf1 -all/8", false), // all-cidr
    ("v=spf1 ?all", true), // all-neutral
    ("v=spf1 all -all", true), // all-double
    ("v=spf1 ptr/0 -all", false), // ptr-cidr
    ("v=spf1 ptr:example.com -all", true), // ptr-match-target
    ("v=spf1 ptr -all", true), // ptr-match-implicit
    ("v=spf1 ptr:", false), // ptr-empty-domain
    ("v=spf1 ptr:example.Com -all", true), // ptr-case-change
    ("v=spf1 ptr", true), // ptr-cname-loop
    ("v=spf1 a//33 -all", true), // a-cidr6
    ("v=spf1 a/33 -all", false), // a-bad-cidr4
    ("v=spf1 a//129 -all", false), // a-bad-cidr6
    ("v=spf1 a/24//64 -all", true), // a-dual-cidr-ip4-match
    ("v=spf1 a/24/64 -all", false), // a-dual-cidr-ip4-err
    ("v=spf1 a//64 -all", true), // a-dual-cidr-ip4-default
    ("v=spf1 a/24 -all", true), // a-dual-cidr-ip6-default
    ("v=spf1 a:foo.example.com/24", true), // a-multi-ip1
    ("v=spf1 a:example.com:8080", false), // a-bad-domain
    ("v=spf1 a/0 -all", true), // a-nxdomain
    ("v=spf1 a//0 -all", true), // a-cidr6-0-ip4
    ("v=spf1 a -all", true), // a-ip6-dualstack
    ("v=spf1 a:foo.example.com\u{0000}", false), // a-null
    ("v=spf1 a:111.222.33.44", false), // a-numeric
    ("v=spf1 a:abc.123", false), // a-numeric-toplabel
    ("v=spf1 a:foo.example.xn--zckzah -all", true), // a-dash-in-toplabel
    ("v=spf1 a:example.-com", false), // a-bad-toplabel
    ("v=spf1 a:museum", false), // a-only-toplabel
    ("v=spf1 a:museum.", false), // a-only-toplabel-trailing-dot
    ("v=spf1 a:foo:bar/baz.example.com", true), // a-colon-domain
    ("v=spf1 a:", false), // a-empty-domain
    ("v=spf1 include:ip5.example.com ~all", true), // include-fail
    ("v=spf1 include:ip6.example.com all", true), // include-softfail
    ("v=spf1 include:ip7.example.com -all", true), // include-neutral
    ("v=spf1 include +all", false), // include-syntax-error
    ("v=spf1 include:ip5.example.com/24 -all", false), // include-cidr
    ("v=spf1 include: -all", false), // include-empty-domain
    ("v=spf1 mx//33 -all", true), // mx-cidr6
    ("v=spf1 mx/33 -all", false), // mx-bad-cidr4
    ("v=spf1 mx//129 -all", false), // mx-bad-cidr6
    ("v=spf1 mx:foo.example.com/24", true), // mx-multi-ip1
    ("v=spf1 mx:example.com:8080", false), // mx-bad-domain
    ("v=spf1 mx/0 -all", true), // mx-nxdomain
    ("v=spf1 mx//0 -all", true), // mx-cidr6-0-ip4
    ("v=spf1 mx:foo.example.com\u{0000}", false), // mx-null
    ("v=spf1 mx:abc.123", false), // mx-numeric-top-label
    ("v=spf1 mx:foo:bar/baz.example.com", true), // mx-colon-domain
    ("v=spf1 mx:example.-com", false), // mx-bad-toplab
    ("v=spf1 mx", true), // mx-empty
    ("v=spf1 mx: -all", false), // mx-empty-domain
    ("v=spf1 exists:", false), // exists-empty-domain
    ("v=spf1 exists", false), // exists-implicit
    ("v=spf1 exists:mail.example.com/24", false), // exists-cidr
    ("v=spf1 exists:mail.example.com", true), // exists-ip4
    ("v=spf1 exists:mail6.example.com -all", true), // exists-ip6only
    ("v=spf1 ip4:1.1.1.1/0 -all", true), // cidr4-0
    ("v=spf1 ip4:1.2.3.4/32 -all", true), // cidr4-32
    ("v=spf1 ip4:1.2.3.4/33 -all", false), // cidr4-33
    ("v=spf1 ip4:1.2.3.4/032 -all", false), // cidr4-032
    ("v=spf1 ip4", false), // bare-ip4
    ("v=spf1 ip4:1.2.3.4:8080", false), // bad-ip4-port
    ("v=spf1 ip4:1.2.3", false), // bad-ip4-short
    ("v=spf1 ip4:1.2.3.4//32", false), // ip4-dual-cidr
    ("v=spf1 -ip4:1.2.3.4 ip6:::FFFF:1.2.3.4", true), // ip4-mapped-ip6
    ("v=spf1 -all ip6", false), // bare-ip6
    ("v=spf1 ip6:::1.1.1.1/0", true), // cidr6-0-ip4
    ("v=spf1 ip6:::1.1.1.1/129", false), // cidr6-129
    ("v=spf1 ip6:::1.1.1.1//33", false), // cidr6-bad
    ("v=spf1 ip6:Cafe:Babe:8000::/33", true), // cidr6-33
    ("v=spf1 ip6::CAFE::BABE", false), // ip6-bad1
    ("v=spf1 exp=exp1.example.com redirect=e2.example.com", true), // redirect-cancels-exp
    ("v=spf1 redirect=-all ?all", false), // redirect-syntax-error
    ("v=spf1 include:e3.example.com -all exp=exp3.example.com", true), // include-ignores-exp
    ("v=spf1 exp=exp1.example.com redirect=e4.example.com", true), // redirect-cancels-prior-exp
    ("v=spf1 1up=foo", false), // invalid-modifier
    ("v=spf1 =all", false), // empty-modifier-name
    ("v=spf1 -all exp=exp4.example.com", true), // dorky-sentinel
    ("v=spf1 -all exp=e11msg.example.com", true), // exp-multiple-txt
    ("v=spf1 exp=mail.example.com -all", true), // exp-no-txt
    ("v=spf1 exp=e21msg.example.com -all", true), // exp-dns-error
    ("v=spf1 exp= -all", false), // exp-empty-domain
    ("v=spf1 exp=e13msg.example.com -all", true), // explanation-syntax-error
    ("v=spf1 exp=-all", false), // exp-syntax-error
    ("v=spf1 exp=e13msg.example.com -all exp=e11msg.example.com", false), // exp-twice
    ("v=spf1 ?all redirect=", false), // redirect-empty-domain
    ("v=spf1 redirect=e12.example.com -all redirect=e12.example.com", false), // redirect-twice
    ("v=spf1 -all foo=%abc", false), // unknown-modifier-syntax
    ("v=spf1 default=pass", true), // default-modifier-obsolete
    ("v=spf1 default=+", true), // default-modifier-obsolete2
    ("v=spf1 exp=badexp.example.com -all", true), // non-ascii-exp
    ("v=spf1 exp=twoexp.example.com -all", true), // two-exp-records
    ("v=spf1 a:erehwon.example.com a:foobar.com exp=nxdomain.com -all", true), // exp-void
    ("v=spf1 redirect=testimplicit.example.com", true), // redirect-implicit
    ("v=spf1 redirect=%{d}.d.spf.example.com.", true), // trailing-dot-domain
    ("v=spf1 exp=msg.example.com. -all", true), // trailing-dot-exp
    ("v=spf1 -all exp=%{r}.example.com", false), // exp-only-macro-char
    ("v=spf1 -exists:%(ir).sbl.example.com ?all", false), // invalid-macro-char
    ("v=spf1 exists:foo%(ir).sbl.example.com ?all", false), // invalid-embedded-macro-char
    ("v=spf1 exists:foo%.sbl.example.com ?all", false), // invalid-trailing-macro-char
    ("v=spf1 a:macro%%percent%_%_space%-url-space.example.com -all", true), // macro-mania-in-domain
    ("v=spf1 -all exp=%{ir}.example.com", true), // exp-txt-macro-char
    ("v=spf1 -all exp=e4msg.example.com", true), // v-macro-ip4
    ("v=spf1 a:%{a}.example.com -all", false), // undef-macro
    ("v=spf1 -all exp=e6msg.example.com", true), // p-macro-ip4-novalid
    ("v=spf1 -all exp=msg8.%{D2}", true), // upper-macro
    ("v=spf1 a:%{H} -all", true), // hello-macro
    ("v=spf1 -include:_spfh.%{d2} ip4:1.2.3.0/24 -all", true), // require-valid-helo
    ("v=spf1 exists:%{i}.%{l2r-}.user.%{d2}", true), // macro-reverse-split-on-dash
    ("v=spf1 exists:%{l2r+-}.user.%{d2}", true), // macro-multiple-delimiters
    ("v=spf1 a mx a mx a mx a mx a ptr ip4:1.2.3.4 -all", true), // mech-at-limit
    ("v=spf1 a mx a mx a mx a mx a ptr a ip4:1.2.3.4 -all", false), // mech-over-limit
    ("v=spf1 a include:inc.example.com ip4:1.2.3.4 mx -all", true), // include-at-limit
    ("v=spf1 a:err.example.com a:err1.example.com ?all", true), // void-at-limit
    ("v=spf1 mx redirect=_spf.example.com", true), // bytes-bug
    ("v=spf1 include:a.example.org include:b.example.org -all", true), // cname-aliasing
];

#[test]
fn official_test_suite() {
    for (record, valid) in SUITE {
        // A line break in the input is an error of its own.
        let found = check(record, "").map(|r| r.valid).unwrap_or(false);
        assert_eq!(found, valid, "{record:?}: {:?}", check(record, "").map(|r| r.findings));
    }
}

/// RFC 7208 suite, "Selecting records" and "Processing limits": which record counts, and how
/// lookups in included records add up.
#[test]
fn official_test_suite_with_several_records() {
    // nospace2: v=spf10 is left out, the other record counts.
    let r = ok("\"v=spf10\"\n\"v=spf1 mx\"");
    assert_eq!((r.valid, r.record.as_str()), (true, "v=spf1 mx"));
    // multitxt2: two records are a permerror; the version is not case-sensitive.
    assert!(err("v=spf1 -all\nV=sPf1 +all").contains("permerror"));
    // nospace1: strings are joined without a space, and v=spf1mx is no SPF record.
    let r = ok("\"v=spf1\" \"mx\"");
    assert!(!r.valid && r.summary.contains("ignore") && found(&r, Severity::Error).contains("joined without a space"));
    // null-text: an address split over two strings.
    let r = ok("\"v=spf1 ip4:\" \"192.0.2.5 -all\"");
    assert_eq!((r.valid, r.record.as_str(), r.findings.len()), (true, "v=spf1 ip4:192.0.2.5 -all", 0));

}

/// Counts from pyspf 2.0.14 with a stubbed DNS and a sender that nothing matches. The last two are
/// at and over the limit, as are mech-at-limit and mech-over-limit in `SUITE`.
#[test]
fn lookup_counts_match_pyspf() {
    for (record, included, count) in [
        ("v=spf1 include:a.example include:b.example mx -all", "a.example v=spf1 include:c.example ip4:1.1.1.1 ~all\nb.example v=spf1 a mx ptr -all\nc.example v=spf1 a:x.example ~all", 8),
        ("v=spf1 mx redirect=r.example", "r.example v=spf1 a a:y.example -all", 4),
        ("v=spf1 a a mx -all", "", 3),
        ("v=spf1 include:a.example include:a.example ~all", "a.example v=spf1 mx include:c.example ~all\nc.example v=spf1 ip4:1.1.1.1 ~all", 6),
        ("v=spf1 a:1.example a:2.example a:3.example include:a.example -all", "a.example v=spf1 a a a a a a -all", 10),
        ("v=spf1 a:1.example a:2.example a:3.example include:a.example -all", "a.example v=spf1 a a a a a a a -all", 11),
    ] {
        let r = check(record, included).unwrap();
        assert_eq!((r.lookups.count, r.valid, r.lookups.complete), (count, count <= 10, true), "{record}");
    }
}

/// RFC 7208 suite, "Processing limits", with the included record given.
#[test]
fn official_test_suite_limits() {
    let inc = "inc.example.com v=spf1 a a a a a a a a";
    // include-at-limit: 1.2.3.4 passes after 10 lookups. The mx behind it is the 11th, for others.
    let r = check("v=spf1 a include:inc.example.com ip4:1.2.3.4 -all", inc).unwrap();
    assert_eq!((r.valid, r.lookups.count, r.lookups.in_record, r.lookups.status), (true, 10, 2, "within_limit"));
    assert!(found(&r, Severity::Warning).contains("uses 10 of 10"));
    let r = check("v=spf1 a include:inc.example.com ip4:1.2.3.4 mx -all", inc).unwrap();
    assert_eq!((r.valid, r.lookups.count), (false, 11));
    assert!(r.summary.contains("not matched before the limit"));
    // include-over-limit
    assert_eq!(check("v=spf1 a include:inc.example.com a ip4:1.2.3.4 -all", inc).unwrap().lookups.status, "exceeded");
    assert_eq!(r.other_senders, "permerror");
    // redirect-loop and include-loop; the domain comes from the zone line.
    let r = ok("e1.example.com. IN TXT \"v=spf1 ip4:1.1.1.1 redirect=e1.example.com\"");
    assert!(!r.valid && found(&r, Severity::Error).contains("loop"));
    let r = check("v=spf1 include:e3.example.com", "e2.example.com v=spf1 include:e3.example.com\ne3.example.com v=spf1 include:e2.example.com").unwrap();
    assert!(!r.valid && !r.lookups.complete && found(&r, Severity::Error).contains("loop"));
}

/// RFC 7208, appendix A.4: a multi-line zone entry, and +all that is not open to everybody.
#[test]
fn rfc_multiple_requirements_example() {
    let r = ok("example.com.           SPF  ( \"v=spf1 \"\n   \"-include:ip4._spf.%{d} \"\n   \"-include:ptr._spf.%{d} \"\n   \"+all\" )");
    assert_eq!((r.valid, r.record.as_str(), r.lookups.count), (true, "v=spf1 -include:ip4._spf.%{d} -include:ptr._spf.%{d} +all", 2));
    let w = found(&r, Severity::Warning);
    assert!(w.contains("only safe if") && !w.contains("lets every server") && w.contains("Publish it as type TXT"), "{w}");
    assert_eq!(r.lookups.not_followed, ["ip4._spf.%{d}", "ptr._spf.%{d}"]);
}

/// RFC 7208: %{d0} is an error (7.3, "MUST be nonzero"), unknown modifiers may repeat (6), redirect
/// is ignored next to all (6.1), nothing after all is reached (5.1), SPF is default neutral (4.7).
#[test]
fn rules_from_the_rfc_text() {
    assert!(!ok("v=spf1 a:%{d0}.example.com -all").valid);
    assert!(ok("v=spf1 foo=1 foo=2 -all").valid);
    let r = ok("v=spf1 mx redirect=_spf.example.com ~all a include:x.example.com");
    assert_eq!((r.valid, r.lookups.count, r.lookups.complete), (true, 1, true));
    assert_eq!(r.terms.iter().map(|t| t.used).collect::<Vec<_>>(), [true, false, true, false, false]);
    assert!(ok("v=spf1").other_senders.starts_with("neutral"));
    assert_eq!(ok("v=spf1 redirect=_spf.example.com").other_senders, "decided by the record of _spf.example.com");
    assert!(!ok("v=spf1 include:%{d} -all").valid, "includes itself");
    assert!(found(&ok("v=spf1 ptr -all"), Severity::Warning).contains("ptr"));
    assert!(found(&ok("v=spf1 +all"), Severity::Warning).contains("every server on the internet"));
    assert!(found(&ok("v=spf1 ?all"), Severity::Warning).contains("no statement"));
}

/// Ranges checked with Python's ipaddress module.
#[test]
fn ranges() {
    for (term, meaning) in [
        ("ip4:192.0.2.128/28", "pass for 192.0.2.128 to 192.0.2.143 (16 addresses)"),
        ("-ip4:40.92.0.0/15", "fail for 40.92.0.0 to 40.93.255.255 (131,072 addresses)"),
        ("ip4:0.0.0.0/0", "pass for 0.0.0.0 to 255.255.255.255 (4,294,967,296 addresses)"),
        ("~ip4:192.0.2.1", "softfail for 192.0.2.1"),
        ("ip6:2001:db8::/33", "pass for 2001:db8:: to 2001:db8:7fff:ffff:ffff:ffff:ffff:ffff"),
        ("ip6:::/0", "pass for :: to ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"),
        ("?ip6:2001:DB8::1", "neutral for 2001:db8::1"),
    ] {
        assert_eq!(ok(&format!("v=spf1 {term} -all")).terms[0].meaning, meaning);
    }
    let warned = |t: &str| !found(&ok(&format!("v=spf1 {t} -all")), Severity::Warning).is_empty();
    for t in ["ip4:1.0.0.0/11", "ip6:2000::/19", "a/11", "mx//19", "ip4:10.1.2.3", "ip4:192.168.0.0/16", "ip4:172.16.0.0/12", "ip4:127.0.0.1", "ip6:fd00::1", "ip6:::1", "ip6:::ffff:1.2.3.4"] {
        assert!(warned(t), "{t}");
    }
    for t in ["ip4:1.0.0.0/12", "-ip4:1.0.0.0/8", "ip6:2000::/20", "a/12", "mx//20", "ip4:172.32.0.0/16"] {
        assert!(!warned(t), "{t}");
    }
}

/// Input that somebody could mean in two ways: an error, or a finding that names the reading.
#[test]
fn ambiguous_input() {
    // 1. A wrapped line: is the break a space or nothing?
    assert!(err("v=spf1 include:_spf.exam\nple.com -all").contains("line break"));
    // 2. Two records: one domain or two?
    let e = err("example.com. IN TXT \"v=spf1 a -all\"\nexample.org. IN TXT \"v=spf1 mx -all\"");
    assert!(e.contains("merge") && e.contains("one at a time"));
    // 3. Quoted parts without a space between them: one word or two?
    let r = ok("\"v=spf1 include:a.example.com\" \"include:b.example.com -all\"");
    assert!(r.valid && found(&r, Severity::Warning).contains("joined without a space, so `include:a.example.com` and `include:b.example.com`"));
    assert!(!found(&ok("\"v=spf1 include:_spf.exa\" \"mple.com -\" \"all\""), Severity::Warning).contains("joined"));
    // 4. A second quoted line: part of the record or another TXT record?
    assert!(err("\"v=spf1 include:a.example.com \"\n\"include:b.example.com -all\"").contains("second part"));
    let r = ok("\"google-site-verification=abc\"\n\"v=spf1 -all\"");
    assert!(r.valid && found(&r, Severity::Info).contains("1 other TXT record in the input was left out"));
    // 5. `=` for `:` is an unknown modifier by the grammar.
    for (term, fix) in [("include=example.com", "include:example.com"), ("ip4=192.0.2.1", "ip4:192.0.2.1"), ("a=example.com", "a:example.com")] {
        let r = ok(&format!("v=spf1 {term} -all"));
        assert!(r.valid && r.lookups.count == 0 && found(&r, Severity::Warning).contains(&format!("The mechanism would be {fix}")), "{term}");
    }
    // 6. An address inside a network: the address or the whole network?
    let r = ok("v=spf1 ip4:192.0.2.5/24 -all");
    assert!(r.valid && found(&r, Severity::Info).contains("whole network 192.0.2.0/24, not only 192.0.2.5"));
    // 7. A comma between two terms is part of the domain by the grammar.
    let r = ok("v=spf1 include:a.example.com,include:b.example.com -all");
    assert!(r.valid && found(&r, Severity::Warning).contains("separate them with a space"));
    // 8. A zone line without quotes would be joined to v=spf1mx-all.
    let r = ok("example.com. 3600 IN TXT v=spf1 mx -all");
    assert!(r.valid && found(&r, Severity::Warning).contains("as if it had quotes"));
    // 9. One slash for the IPv6 prefix length.
    assert!(found(&ok("v=spf1 a/24/64 -all"), Severity::Error).contains("a/24//64"));
    // 10. redirect together with all.
    assert!(found(&ok("v=spf1 redirect=_spf.example.com -all"), Severity::Warning).contains("is ignored because"));
    // 11. Two records in one line: by the grammar the second version is an unknown modifier.
    let r = ok("v=spf1 a v=spf1 mx -all");
    assert!(r.valid && found(&r, Severity::Warning).contains("If you joined two records"));
}

/// A term that cannot be read may stand for a lookup, and the +all of a broken record passes nobody.
#[test]
fn broken_records_do_not_look_fine() {
    let r = ok("v=spf1 mx includes:example.com +all");
    assert_eq!((r.valid, r.lookups.count, r.lookups.complete, r.other_senders.as_str()), (false, 1, false, "permerror"));
    assert_eq!(r.summary, "Not valid: 1 error. Receivers return permerror. DNS lookups: at least 1 of 10.");
    let r = check("v=spf1 include:a.example -all", "a.example v=spf1 inc:b.example -all").unwrap();
    assert_eq!((r.valid, r.lookups.complete), (false, false));
}

#[test]
fn errors_say_how_to_fix_it() {
    for (term, text) in [
        ("ipv4:192.0.2.1", "Did you mean ip4:192.0.2.1?"),
        ("192.0.2.0/24", "Write ip4:192.0.2.0/24"),
        ("2001:db8::1", "Write ip6:2001:db8::1"),
        ("_spf.example.com", "Write include:_spf.example.com"),
        ("a:192.0.2.1", "Write ip4:192.0.2.1"),
        ("mx:192.0.2.0/24", "Write ip4:192.0.2.0"),
        ("ip4:2001:db8::/32", "Write ip6:2001:db8::/32"),
        ("ip6:192.0.2.1", "Write ip4:192.0.2.1"),
        ("ip4:mail.example.com", "write a:mail.example.com"),
        ("ip4:192.0.2.1-192.0.2.9", "range with a hyphen"),
        ("ip4:192.0.2.1,192.0.2.2", "one ip4: term for each"),
        ("ip4:192.0.2", "all four numbers"),
        ("ip4: 192.0.2.1", "directly after the colon"),
        ("ip4:192.0.2.0/024", "without leading zeros"),
        ("ip4:192.0.2.0/33", "from 0 to 32"),
        ("ip6:2001:db8::/129", "from 0 to 128"),
        ("include:example.com/24", "prefix length, which this term does not take"),
        ("a:example.com:25", "port"),
        ("a:example.com,", "comma"),
        ("mx,", "separated by spaces only"),
        ("include:google", "full domain name"),
        ("include", "include:example.com"),
        ("redirect:example.com", "redirect=example.com"),
        ("-redirect=example.com", "qualifier - in front of a modifier"),
        ("- all", "Remove the space"),
        ("\u{2013}all", "a long dash instead of a hyphen (U+2013)"),
        ("a\u{a0}mx", "a no-break space (U+00A0)"),
        ("include:m\u{fc}nchen.de", "xn--"),
        ("a\tmx", "a tab"),
        ("+v=spf1 mx", "only once"),
        ("a:%{x}.example.com", "unknown macro"),
        ("a:%{d.example.com", "closing brace"),
        ("a:50%.example.com", "starts no macro"),
        ("a:a..example.com", "empty part"),
    ] {
        let r = ok(&format!("v=spf1 {term} -all"));
        assert!(!r.valid, "{term}");
        assert!(found(&r, Severity::Error).contains(text), "{term}: {}", found(&r, Severity::Error));
    }
}

#[test]
fn input_that_is_not_an_spf_record() {
    for (input, text) in [
        ("", "Enter an SPF record"),
        (" \n\t", "Enter an SPF record"),
        ("example.com", "does not query DNS"),
        ("v=DMARC1; p=none", "DMARC"),
        ("v=DKIM1; k=rsa; p=abc", "DKIM"),
        ("\u{201c}v=spf1 -all\u{201d}", "a curly quotation mark (U+201C)"),
        ("spf1 -all", "not an SPF record"),
        ("\"v=spf1 -all", "not closed"),
        ("TXT ( \"v=spf1 -all\"", "parenthesis"),
        ("v=spf1 \"mx\" -all", "quotation marks inside"),
        ("\"v=spf1 a\" -all", "outside the quotes"),
        ("My SPF record: v=spf1 -all", "Paste only the record"),
        ("\"v=spf1 \\999 -all\"", "not a valid escape"),
        ("\"\u{e9}\u{1f600}\"", "not an SPF record"),
    ] {
        assert!(err(input).contains(text), "{input:?}: {}", err(input));
    }
    for (record, text) in [
        ("v=spf1include:example.com -all", "no space after v=spf1"),
        ("v=spf10 -all", "The version is not 1"),
        ("v=spf2.0/pra -all", "Sender ID"),
        ("v=spf1\u{a0}-all", "a no-break space"),
        ("\" v=spf1 -all\"", "a space in front"),
    ] {
        let r = ok(record);
        assert!(!r.valid && r.lookups.status == "not_checked" && found(&r, Severity::Error).contains(text), "{record}");
    }
}

#[test]
fn pasted_forms() {
    for input in [
        "  v=spf1 mx -all  \r\n",
        "\"v=spf1 mx -all\"",
        "example.com. 3600 IN TXT \"v=spf1 mx -all\"",
        "example.com. IN 1h TXT \"v=spf1 mx -all\" ; comment",
        "@ TXT (\n  \"v=spf1 \" ; first\n  \"mx -all\"\n)",
        "example.com\ttext = \"v=spf1 mx -all\"",
        ";; ANSWER SECTION:\nexample.com.\t300\tIN\tTXT\t\"v=spf1 mx -all\"\n",
        "example.com \"v=spf1 mx -\\097ll\"",
        "example.com v=spf1 mx -all",
    ] {
        let r = ok(input);
        assert_eq!((r.valid, r.record.trim_end(), r.findings.len()), (true, "v=spf1 mx -all", 0), "{input}: {:?}", r.findings);
    }
}

#[test]
fn included_records() {
    let record = "v=spf1 include:_spf.example.com ~all";
    let r = check(record, "").unwrap();
    assert_eq!((r.lookups.count, r.lookups.complete, r.lookups.status), (1, false, "incomplete"));
    assert_eq!(r.lookups.not_followed, ["_spf.example.com"]);
    assert!(r.summary.contains("at least 1 of 10") && found(&r, Severity::Info).contains("at most 9 more"));
    let r = check(record, "_SPF.Example.com. 300 IN TXT \"v=spf1 a mx ~all\"\n_spf.example.com. 300 IN TXT \"other=1\"").unwrap();
    assert_eq!((r.lookups.count, r.terms[0].lookups, r.lookups.complete, r.findings.len()), (3, 3, true, 0));
    let r = check(record, "_spf.example.com v=spf1 ip4:1.2.3 ~all").unwrap();
    assert!(!r.valid && found(&r, Severity::Error).contains("The record given for `_spf.example.com` is not valid"));
    assert!(!check(record, "_spf.example.com v=spf1 exp=a.example exp=b.example").unwrap().valid);
    let r = check(record, "_spf.example.com v=spf1 +all\nother.example v=spf1 -all").unwrap();
    assert!(found(&r, Severity::Warning).contains("passes every sender") && found(&r, Severity::Info).contains("`other.example` was not used"));
    for (included, text) in [
        ("v=spf1 -all", "domain is missing"),
        ("_spf.example.com", "has no SPF record"),
        ("a.example v=spf1 -all\nA.example. v=spf1 -all", "two SPF records for `a.example`"),
        ("a.example v=spf1mx", "not an SPF record"),
    ] {
        assert!(check(record, included).unwrap_err().contains(text), "{included}");
    }
}

#[test]
fn close_to_the_limit() {
    let with = |n: usize| (0..n).map(|i| format!("a:h{i}.example.com ")).collect::<String>();
    assert_eq!(ok(&format!("v=spf1 {}-all", with(7))).findings.len(), 0);
    assert!(found(&ok(&format!("v=spf1 {}-all", with(8))), Severity::Warning).contains("8 of 10"));
    let r = ok(&format!("v=spf1 {}include:x.example.com -all", with(9)));
    assert!(r.valid && found(&r, Severity::Warning).contains("Any lookup in them breaks the limit"));
    let r = ok(&format!("v=spf1 {}include:x.example.com -all", with(10)));
    assert!(!r.valid && found(&r, Severity::Error).contains("at least 11"));
    assert!(found(&ok("v=spf1 a:H.example.com A:h.example.com -all"), Severity::Warning).contains("another lookup"));
}

#[test]
fn length_limits() {
    let long = |n: usize| format!("v=spf1 x={} -all", "a".repeat(n - 14));
    let warnings = |r: Report| r.findings.iter().filter(|f| f.message.contains("characters")).count();
    assert_eq!(warnings(ok(&long(255))), 0);
    assert_eq!(warnings(ok(&long(256))), 1);
    assert_eq!(warnings(ok(&long(451))), 2);
    assert!(ok(&format!("\"{}\"", long(255))).valid);
    assert!(!ok(&format!("\"{}\"", long(256))).valid);
}

/// The caps hold, and output stays small for the largest input.
#[test]
fn caps() {
    let fill = |n: usize| format!("v=spf1{}", " a".repeat((n - 6) / 2));
    let r = ok(&fill(MAX_RECORD_CHARS));
    assert_eq!(r.lookups.count, COUNT_CAP);
    assert!(!r.lookups.complete && r.terms.len() == MAX_LISTED_TERMS && r.findings.len() <= MAX_LISTED_FINDINGS + 2);
    assert!(err(&"\u{e9}".repeat(MAX_RECORD_CHARS + 1)).contains("at most 10000"));
    assert!(check("v=spf1 -all", &" ".repeat(MAX_INCLUDED_CHARS + 1)).unwrap_err().contains("at most 50000"));
    // Records that double the count at each step.
    let chain: String = (0..60).map(|i| format!("d{i}.example v=spf1 include:d{0}.example include:d{0}.example\n", i + 1)).collect();
    let r = check("v=spf1 include:d0.example -all", &chain).unwrap();
    assert_eq!((r.valid, r.lookups.count), (false, COUNT_CAP));
    // Many comments and brackets.
    let _ = check(&format!("a TXT ( {}", ";\n".repeat(4_000)), "");
    let _ = check(&"\"\\".repeat(4_000), "");
}
