use super::*;

fn ok(record: &str) -> Report {
    check(record, "").unwrap_or_else(|e| panic!("{record}: {e}"))
}

fn messages(r: &Report, severity: Severity) -> String {
    r.findings.iter().filter(|f| f.severity == severity).map(|f| f.message.as_str()).collect::<Vec<_>>().join("\n")
}

fn applied(r: &Report) -> [&str; 3] {
    [&r.effect.domain, &r.effect.subdomains, &r.effect.nonexistent_subdomains].map(|p| p.as_ref().map_or("-", |p| p.applied))
}

fn value<'a>(r: &'a Report, tag: &str) -> &'a str {
    r.tags.iter().rev().find(|t| t.tag == tag).map_or("", |t| &t.value)
}

/// Expected values: output of checkdmarc 6.0.4 (Python, follows RFC 9989) for these records,
/// run without DNS: the policies p, sp and np after defaults, adkim and aspf.
#[test]
fn agrees_with_checkdmarc() {
    for (record, expected) in [
        ("v=DMARC1; p=none", "none none none r r"),
        ("v=DMARC1; p=quarantine;", "quarantine quarantine quarantine r r"),
        ("v=DMARC1;p=reject;", "reject reject reject r r"),
        ("v=DMARC1 ; p = reject ; sp = none", "reject none none r r"),
        ("v=DMARC1; p=REJECT; sp=Quarantine", "reject quarantine quarantine r r"),
        ("v=DMARC1; p=none; sp=reject", "none reject reject r r"),
        ("v=DMARC1; p=quarantine; np=reject", "quarantine quarantine reject r r"),
        ("v=DMARC1; p=none; sp=quarantine; np=reject", "none quarantine reject r r"),
        ("v=DMARC1; p=reject; adkim=s; aspf=S", "reject reject reject s s"),
        ("v=DMARC1; p=reject; rua=mailto:a@example.com, mailto:b@example.net!10m", "reject reject reject r r"),
        ("v=DMARC1; p=reject; ruf=mailto:a@example.com; fo=d:s:1", "reject reject reject r r"),
        ("v = DMARC1; p=none; t=y; psd=n", "none none none r r"),
        ("v=DMARC1; sp=reject; p=quarantine", "quarantine reject reject r r"),
        ("v=DMARC1; p=reject; rua=https://example.com/r", "reject reject reject r r"),
        ("v=DMARC1; p=reject; foo=bar", "reject reject reject r r"),
        ("v=DMARC1; p=reject; rua=mailto:a%2Cb@example.com", "reject reject reject r r"),
        ("v=dmarc1; p=none", "not valid"),
        ("v=DMARC2; p=none", "not valid"),
        ("v=DMARC1 p=none", "not valid"),
        ("v=DMARC1, p=none", "not valid"),
        ("p=none; v=DMARC1", "not valid"),
        ("v=DMARC1; p=none; p=reject", "not valid"),
        ("v=DMARC1; p=none;; sp=none", "not valid"),
        ("v=DMARC1; p=none; sp", "not valid"),
        ("v=DMARC1; p=none rua=mailto:a@example.com", "not valid"),
        ("v=DMARC1; p=monitor", "not valid"),
        ("v=DMARC1; p=none; sp=block", "not valid"),
        ("v=DMARC1; p=none; np=x", "not valid"),
        ("v=DMARC1; p=none; t=yes", "not valid"),
        ("v=DMARC1; p=none; psd=x", "not valid"),
        ("v=DMARC1; p=none; fo=2", "not valid"),
        ("v=DMARC1; p=none; fo=1,d", "not valid"),
        ("v=DMARC1; p=none; rua=a@example.com", "not valid"),
        ("v=DMARC1; p=none; rua=mailto:a@example.com,", "not valid"),
        ("v=DMARC1; p=none; rua=mailto:", "not valid"),
        ("v=DMARC1; p=none; rua=mailto:é@example.com", "not valid"),
    ] {
        let r = ok(record);
        assert_eq!(r.valid, expected != "not valid", "{record}: {:?}", r.findings);
        if r.valid {
            let [p, sp, np] = [&r.effect.domain, &r.effect.subdomains, &r.effect.nonexistent_subdomains].map(|p| p.as_ref().unwrap().requested);
            assert_eq!(format!("{p} {sp} {np} {} {}", value(&r, "adkim").to_lowercase(), value(&r, "aspf").to_lowercase()), expected, "{record}");
        }
    }
}

/// Records and results from OpenDMARC, libopendmarc/tests/test_dmarc_parse.c. Left out: `p=n`,
/// which it accepts as a short form of none, and `ruf=mailto://...`, which it does not check.
#[test]
fn agrees_with_opendmarc_test_suite() {
    for (record, valid) in [
        ("v=DMARC1; p=none; rf=afrf; rua=mailto:dmarc-a@abuse.net; ruf=mailto:dmarc-f@abuse.net", true),
        ("v=DMARC1; p=none;", true),
        ("v=DMARC1; p=reject;", true),
        ("v=DMARC1; p=quarantine;", true),
        ("v=DMARC1; p=bob;", false),
        ("v=DMARC1; p=none; sp=bob;", false),
        ("v=DMARC1; p=none; adkim=bob;", false),
        ("v=DMARC1; p=none; aspf=bob;", false),
        ("v=DMARC1; p=none; rf=bob;", false),
        ("v=DMARC1; p=none; ri=bob;", false),
        ("v=DMARC1; p=none; pct=500;", false),
        ("v=DMARC1; pct=100;", false),
        ("v=DMARC1; p=none; rua=ftp://abuse.com", true),
        ("v=DMARC1; p=none; rf=000000000000000000000000000000000", false),
    ] {
        assert_eq!(ok(record).valid, valid, "{record}");
    }
    assert!(check("V=BOB", "").is_err() && check("", "").is_err());
}

/// Zone file entries and their explanation from RFC 9989, appendix B.2, with erratum 9262.
#[test]
fn rfc_9989_examples() {
    let zone = |name: &str, rest: &str| check(&format!("{name}.example.com.  IN TXT ( {rest} )"), "").unwrap();
    let r = zone("_dmarc", "\"v=DMARC1; p=none; \"\n   \"rua=mailto:dmarc-feedback@example.com\"");
    assert!(r.valid);
    assert_eq!((applied(&r), r.publish_at.as_deref()), (["none"; 3], Some("_dmarc.example.com")));
    assert_eq!(r.report_addresses[0].destination, "own");

    // B.2.3: the third party must publish this name.
    let r = zone("_dmarc", "\"v=DMARC1; p=none; \"\n\"rua=mailto:dmarc-feedback@example.com; \"\n\"ruf=mailto:auth-reports@thirdparty.example.net\"");
    assert_eq!(r.report_addresses[1].destination, "external");
    assert_eq!(r.report_addresses[1].authorization_record.as_deref(), Some("example.com._report._dmarc.thirdparty.example.net"));
    let r = ok("example.com._report._dmarc.thirdparty.example.net.   IN   TXT    \"v=DMARC1;\"");
    assert_eq!((r.valid, r.record_type, r.effect.status), (true, "report_authorization", "report_authorization"));

    // B.2.4: the override is at the same host.
    let name = "example.com._report._dmarc.thirdparty.example.net. IN TXT";
    let r = ok(&format!("{name} ( \"v=DMARC1; \"\n\"rua=mailto:aggregate-reports@thirdparty.example.net; \"\n\"ruf=mailto:failure-reports@thirdparty.example.net\" )"));
    assert!(r.valid);
    // RFC 9990, section 4, step 9: the overriding URI must use the same destination host.
    assert!(!ok(&format!("{name} \"v=DMARC1; rua=mailto:a@example.net\"")).valid);

    // B.2.5: quarantine with t=y, two addresses split after the comma.
    let r = zone("_dmarc.test", "\"v=DMARC1; p=quarantine; \"\n\"rua=mailto:dmarc-feedback@example.com,\"\n\"mailto:example-tld-test@thirdparty.example.net; \"\n\"t=y\"");
    assert!(r.valid);
    assert_eq!(applied(&r), ["none"; 3]);
    assert_eq!(r.report_addresses.iter().map(|a| a.destination).collect::<Vec<_>>(), ["own", "external"]);
}

/// RFC 9990, section 4: the example with blue.example.com and red.example.net.
#[test]
fn rfc_9990_external_destination() {
    let r = check("v=DMARC1; p=none; rua=mailto:reports@red.example.net", "blue.example.com").unwrap();
    assert_eq!(r.report_addresses[0].authorization_record.as_deref(), Some("blue.example.com._report._dmarc.red.example.net"));
    for (domain, host, expected) in [
        ("example.com", "example.com", "own"),
        ("example.com", "mail.example.com", "own"),
        ("mail.example.com", "example.com", "own"),
        ("example.com", "badexample.com", "external"),
        ("a.example.com", "b.example.com", "unclear"),
        ("one.co.uk", "two.co.uk", "unclear"),
        ("example.com", "example.net", "external"),
    ] {
        assert_eq!(destination(domain, host, false), expected, "{domain} {host}");
    }
    let long = format!("{0}.{0}.{0}.example.com", "a".repeat(60));
    let r = check(&format!("v=DMARC1; p=none; rua=mailto:x@{}.example.net", "b".repeat(60)), &long).unwrap();
    assert!(messages(&r, Warning).contains("longer than 253"));
    assert_eq!(r.report_addresses[0].authorization_record, None);
}

/// RFC 9989, section 4.7 (t): one level lower, and no effect on none.
#[test]
fn test_mode() {
    assert_eq!(applied(&ok("v=DMARC1; p=reject; sp=quarantine; np=none; t=y")), ["quarantine", "none", "none"]);
    assert_eq!(applied(&ok("v=DMARC1; p=reject; t=n")), ["reject"; 3]);
    assert!(messages(&ok("v=DMARC1; p=none; t=y; rua=mailto:a@example.com"), Info).contains("t=y has no effect"));
}

/// RFC 9989, section 4.10.1: without a valid p, or with a faulty sp or np, a usable rua address
/// decides between p=none and no DMARC at all.
#[test]
fn faulty_policy() {
    for (record, status, valid) in [
        ("v=DMARC1; rua=mailto:a@example.com", "treated_as_none", true),
        ("v=DMARC1;", "no_dmarc", false),
        ("v=DMARC1; sp=reject", "no_dmarc", false),
        ("v=DMARC1; p=bob; rua=mailto:a@example.com", "treated_as_none", false),
        ("v=DMARC1; p=bob; rua=a@example.com", "no_dmarc", false),
        ("v=DMARC1; p=reject; sp=bob; rua=mailto:a@example.com", "treated_as_none", false),
        ("v=DMARC1; p=reject; np=bob", "no_dmarc", false),
        ("v=DMARC1; p=reject; adkim=bob", "applied", false),
        ("v=DMARC1; p=reject; p=reject", "unclear", false),
        ("v=dmarc1; p=reject", "no_dmarc", false),
    ] {
        let r = ok(record);
        assert_eq!((r.effect.status, r.valid), (status, valid), "{record}");
        assert_eq!(applied(&r), if status == "treated_as_none" { ["none"; 3] } else if status == "applied" { ["reject"; 3] } else { ["-"; 3] }, "{record}");
    }
    // Section 4.8: a faulty adkim falls back to its default.
    let r = ok("v=DMARC1; p=reject; adkim=bob");
    assert_eq!(value(&r, "adkim"), "r");
}

/// RFC 7489, section 6.4: 1*3DIGIT, and 6.3: 0 to 100.
#[test]
fn percentages() {
    for value in ["0", "5", "050", "100"] {
        assert!(ok(&format!("v=DMARC1; p=reject; pct={value}")).valid, "{value}");
    }
    for (value, hint) in [("101", "0 to 100"), ("-1", "0 to 100"), ("50%", "Write pct=50."), ("50 %", "Write pct=50."), ("0050", "three digits: write pct=50"), ("0.5", "write pct=50"), (".5", "write pct=50"), ("50.0", "whole number"), ("1,00", "whole number"), ("+50", "whole number"), ("", "no value"), ("٥٠", "outside ASCII"), ("99999999999999999999", "0 to 100")] {
        let r = ok(&format!("v=DMARC1; p=reject; pct={value}"));
        assert!(!r.valid && messages(&r, Error).contains(hint), "{value}: {}", messages(&r, Error));
        assert_eq!(applied(&r), ["reject"; 3], "RFC 9989 ignores pct");
    }
    assert!(messages(&ok("v=DMARC1; p=reject; pct=20"), Warning).contains("older ones to about 20%"));
    assert!(messages(&ok("v=DMARC1; p=reject; pct=0"), Warning).contains("add t=y"));
    // 32 bits: 4294967295 is the largest.
    assert!(ok("v=DMARC1; p=none; ri=4294967295").valid && !ok("v=DMARC1; p=none; ri=4294967296").valid);
}

/// RFC 7489, section 6.4: units are powers of two, "a kilobyte is 2^10, a megabyte is 2^20".
#[test]
fn size_limits() {
    for (suffix, bytes) in [("10m", "10,485,760 bytes"), ("1K", "1,024 bytes"), ("1", "1 byte"), ("2g", "2,147,483,648 bytes"), ("1t", "1,099,511,627,776 bytes"), ("99999999t", "64-bit")] {
        let r = ok(&format!("v=DMARC1; p=none; rua=mailto:a@example.com!{suffix}"));
        assert!(r.valid && messages(&r, Warning).contains(bytes), "{suffix}: {}", messages(&r, Warning));
    }
    for suffix in ["10mb", "", "m", "1.5m", "1,5m", "10m!5"] {
        assert!(!ok(&format!("v=DMARC1; p=none; rua=mailto:a@example.com!{suffix}")).valid, "{suffix}");
    }
}

#[test]
fn report_addresses() {
    for (uri, text) in [
        ("dmarc@example.com", "Write `mailto:dmarc@example.com`"),
        ("mailto=dmarc@example.com", "Write `mailto:dmarc@example.com`"),
        ("mailto://a@example.com", "no slashes"),
        ("mailto: a@example.com", "Remove the space"),
        ("mailto:a@example.com mailto:b@example.com", "with a comma"),
        ("mailto:a@example.com;mailto:b@example.com", "by a comma, not by a semicolon"),
        ("mailto:a@example.com,,mailto:b@example.com", "empty address"),
        ("mailto:a@example.com, b@example.com", "Write `mailto:b@example.com`"),
        ("mailto:a@b@example.com", "not an email address"),
        ("mailto:a@-example.com", "not a domain name"),
        ("mailto:.a@example.com", "before the @"),
        ("mailto:a%2@example.com", "hexadecimal"),
        ("mailto:<a@example.com>", "the character <"),
    ] {
        let r = ok(&format!("v=DMARC1; p=reject; rua={uri}"));
        assert!(!r.valid && messages(&r, Error).contains(text), "{uri}: {}", messages(&r, Error));
        assert_eq!(applied(&r), ["reject"; 3], "{uri}");
    }
    for (uri, text) in [("https://example.com/r", "only have to support mailto"), ("mail:a@example.com", "write mailto: in front"), ("mailto:a@localhost", "not a full domain"), ("mailto:a@example.com?subject=x", "question mark"), ("mailto:a@example.com,mailto:A@example.com", "twice")] {
        let r = ok(&format!("v=DMARC1; p=reject; rua={uri}"));
        assert!(r.valid && messages(&r, Warning).contains(text), "{uri}: {:?}", r.findings);
    }
}

/// Inputs that a person could mean in two ways: refused, or read with a finding that says how.
#[test]
fn ambiguous_input() {
    for (input, domain, refused) in [
        // A line break stands for a space, for a semicolon or for nothing.
        ("v=DMARC1; p=none\nrua=mailto:a@example.com", "", "line break stands for a space"),
        ("v=DMARC1; p=none; rua=mailto:a@exam\nple.com", "", "line break stands for a space"),
        ("\"v=DMARC1; p=\nnone\"", "", "goes over a line break"),
        // One name (no policy at all) or two names.
        ("v=DMARC1; p=none\nv=DMARC1; p=reject", "", "There are 2 DMARC records"),
        // The second half, or another record.
        ("\"v=DMARC1; p=none; \"\n\"rua=mailto:a@example.com\"", "", "could be the second part"),
        // A domain to look up, not a record.
        ("example.com", "", "dig +short TXT _dmarc.example.com"),
        // Two statements about the name.
        ("_dmarc.a.com. TXT \"v=DMARC1; p=none\"", "b.com", "says something else"),
        ("v=DMARC1; p=\"none\"", "", "quotation marks inside"),
        ("_dmarc IN TXT ( v=DMARC1; p=none )", "", "parentheses has no quotes"),
    ] {
        let e = check(input, domain).map(|r| r.summary).unwrap_err();
        assert!(e.contains(refused), "{input}: {e}");
    }
    for (input, severity, text) in [
        ("v=DMARC1; p=none;\nrua=mailto:a@example.com", Info, "read as a space"),
        ("v=DMARC1\\; p=reject\\; rua=mailto:a@example.com", Warning, "read as a plain semicolon"),
        ("_dmarc.example.com. IN TXT v=DMARC1; p=reject", Warning, "would be a comment"),
        ("_dmarc.example.com IN TXT \"v=DMARC1; p=reject\"", Info, "read as the full name"),
        ("\"v=DMARC1; p=none\" \"rua=mailto:a@example.com\"", Warning, "become one tag"),
        ("example.com. IN TXT \"v=DMARC1; p=reject\"", Error, "belongs at `_dmarc.example.com`"),
        ("\"v=DMARC1; p=reject\"\n\"v=spf1 -all\"", Info, "left out: `v=spf1 -all`"),
        ("v=DMARC1; p=reject; rua=mailto:a@example.com!10", Warning, "counts bytes"),
        ("v=DMARC1; p=reject; ri=24", Warning, "one day is 86400"),
        ("v=DMARC1; p=reject; pct=0.5", Error, "meant as 50 percent"),
        ("v=DMARC1; P=reject", Warning, "read as p"),
        ("v=DMARC1; p=reject; fo=1d", Error, "fo=1:d:s"),
        ("v=DMARC1; p=reject sp=none", Error, "no semicolon in front of sp="),
        ("v=DMARC1; p=reject; rau=mailto:a@example.com", Warning, "Did you mean rua=?"),
        ("v=DMARC1; p=reject; foo=1 sp=none", Error, "no semicolon in front of sp="),
    ] {
        let r = ok(input);
        assert!(messages(&r, severity).contains(text), "{input}: {:?}", r.findings);
    }
    // In the zone file of example.com, `_dmarc.shop` is the record of shop.example.com.
    let r = check("_dmarc.shop IN TXT \"v=DMARC1; p=reject\"", "shop.example.com").unwrap();
    assert_eq!(r.publish_at.as_deref(), Some("_dmarc.shop.example.com"));
}

#[test]
fn version_faults() {
    for (record, text) in [
        ("v=dmarc1; p=none", "case-sensitive"),
        ("v=DMARC1 p=none", "no semicolon after"),
        ("v=DMARC1, p=none", "a comma instead of a semicolon"),
        ("p=none; v=DMARC1", "not the first tag"),
        ("p=none; rua=mailto:a@example.com", "There is no v=DMARC1"),
        ("v=DMARC2; p=none", "The version is `DMARC2`"),
        ("v=DMARC1\u{a0}; p=none", "no-break space"),
        ("\" v=DMARC1; p=none\"", "space in front"),
    ] {
        let r = ok(record);
        assert!(messages(&r, Error).contains(text), "{record}: {:?}", r.findings);
        assert_eq!((r.valid, r.effect.status), (false, "no_dmarc"));
    }
    for (other, name) in [("v=spf1 mx -all", "an SPF record"), ("v=DKIM1; k=rsa; p=MIGf", "a DKIM record"), ("v=BIMI1; l=https://example.com/a.svg", "a BIMI record"), ("\u{201c}v=DMARC1; p=none\u{201d}", "curly quotation mark")] {
        assert!(check(other, "").unwrap_err().contains(name), "{other}");
    }
}

#[test]
fn pasted_output() {
    for input in [
        ";; ANSWER SECTION:\n_dmarc.example.com.\t300\tIN\tTXT\t\"v=DMARC1; p=reject\"\n\n;; Query time: 4 msec",
        "Server:  dns.example\nAddress:  192.0.2.53\n\nNon-authoritative answer:\r\n_dmarc.example.com\ttext =\r\n\r\n\t\"v=DMARC1; p=reject\"\r\n",
        "_dmarc.example.com descriptive text \"v=DMARC1; p=reject\"",
        "_dmarc.example.com. 1h TXT \"v=DMARC1\\; p\\061reject\" ; comment",
    ] {
        let r = ok(input);
        assert_eq!((r.record.as_str(), r.publish_at.as_deref(), r.valid), ("v=DMARC1; p=reject", Some("_dmarc.example.com"), true), "{input}");
    }
}

#[test]
fn domains() {
    for (domain, name) in [("example.com", "_dmarc.example.com"), (" Example.COM. ", "_dmarc.example.com"), ("_dmarc.example.com", "_dmarc.example.com")] {
        assert_eq!(check("v=DMARC1; p=reject", domain).unwrap().publish_at.as_deref(), Some(name));
    }
    for (domain, text) in [("https://example.com", "web address"), ("a@example.com", "email address"), ("münchen.de", "xn--"), ("example", "not a full domain"), ("exa mple.com", "not a full domain"), ("_dmarc", "no domain")] {
        assert!(check("v=DMARC1; p=reject", domain).unwrap_err().contains(text), "{domain}");
    }
}

#[test]
fn limits_and_odd_input() {
    let fill = |unit: &str| format!("v=DMARC1; p=none{}", unit.repeat((MAX_RECORD_CHARS - 16) / unit.len()));
    for record in [fill(";"), fill(";a=1"), fill(",mailto:a@b.co"), fill("="), fill("; p=x"), format!("v=DMARC1; p=none; rua={}", "mailto:é@b,".repeat(900)), (0..1200).map(|i| format!("{}=1;", "abcdefghij".chars().cycle().skip(i % 10).take(i % 9 + 1).collect::<String>())).collect::<String>().replacen("", "v=DMARC1;", 1)] {
        let r = ok(&record);
        assert!(r.findings.len() <= MAX_LISTED_FINDINGS + 3 && r.tags.len() <= MAX_LISTED_TAGS && r.report_addresses.len() <= MAX_LISTED_ADDRESSES);
        assert!(r.text().len() < 40_000);
    }
    assert!(ok(&"v=DMARC1; p=none".chars().chain("é".repeat(9_984).chars()).collect::<String>()).length == MAX_RECORD_CHARS);
    assert!(check(&"é".repeat(10_001), "").unwrap_err().contains("10001 characters; at most 10000"));
    assert!(messages(&ok(&format!("\"v=DMARC1; p=none; a={}\"", "x".repeat(250))), Warning).contains("at most 255"));
    assert!(!messages(&ok(&format!("\"v=DMARC1; p=none; a={}\"", "x".repeat(234))), Warning).contains("255"));
    for text in ["é", "\\", "\"", "\"\\", "\"\\9", "\"\\é", "(", ")", "=", ";", "v", "v=", "v=é", "vé=DMARC1", "=;=;é=é", "\u{feff}v=DMARC1; p=none", "İ v=DMARC1; p=none", "_dmarc.é TXT \"v=DMARC1\"", "\"\"", "v=DMARC1;é", "v=DMARC1; é=é; mailté:é; p=é; rua=é:é,mailto:é!é,%é,mailto:a%é@b.com; fo=é; pct=é%; ri=é; t=é", "v=DMARé1; p=none"] {
        if let Ok(r) = check(text, text) {
            r.text();
        }
        if let Ok(r) = check(text, "") {
            r.text();
        }
    }
}
