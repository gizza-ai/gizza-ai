use gizza_ai_dmarc_record_validator_core::check;

use super::*;

const BASE: Input = Input { domain: "example.com", policy: "", subdomain_policy: "", nonexistent_subdomain_policy: "", aggregate_reports: "", failure_reports: "", dkim_alignment: "", spf_alignment: "", failure_options: "", test_mode: "", percentage: "" };

fn ok(input: Input) -> Output {
    generate(&input).unwrap_or_else(|e| panic!("{e}"))
}

fn rua(list: &str) -> Result<Output, String> {
    generate(&Input { aggregate_reports: list, ..BASE })
}

/// The quoted strings of a zone file line, joined as DNS does.
fn joined(zone: &str) -> String {
    zone.split('"').skip(1).step_by(2).collect()
}

/// RFC 9989, appendix B.2.1 to B.2.5: the records as printed there, with their strings joined.
/// B.2.5 uses the address of the zone file entry (erratum 9262 is about the text above it).
#[test]
fn rfc_9989_examples() {
    let feedback = "dmarc-feedback@example.com";
    let r = ok(Input { aggregate_reports: feedback, ..BASE });
    assert_eq!((r.name.as_str(), r.value.as_str()), ("_dmarc.example.com", "v=DMARC1; p=none; rua=mailto:dmarc-feedback@example.com"));
    assert!(r.authorization_records.is_empty());
    let r = ok(Input { aggregate_reports: feedback, failure_reports: "auth-reports@example.com", ..BASE });
    assert_eq!(r.value, "v=DMARC1; p=none; rua=mailto:dmarc-feedback@example.com; ruf=mailto:auth-reports@example.com");
    let r = ok(Input { aggregate_reports: feedback, failure_reports: "auth-reports@thirdparty.example.net", ..BASE });
    assert_eq!(r.value, "v=DMARC1; p=none; rua=mailto:dmarc-feedback@example.com; ruf=mailto:auth-reports@thirdparty.example.net");
    let a = &r.authorization_records;
    assert_eq!((a.len(), a[0].name.as_str(), a[0].value), (1, "example.com._report._dmarc.thirdparty.example.net", "v=DMARC1;"));
    let test = Input { domain: "test.example.com", policy: "quarantine", aggregate_reports: "dmarc-feedback@example.com, tld-test@thirdparty.example.net", test_mode: "true", ..BASE };
    let r = ok(test);
    assert_eq!((r.name.as_str(), r.value.as_str()), ("_dmarc.test.example.com", "v=DMARC1; p=quarantine; rua=mailto:dmarc-feedback@example.com,mailto:tld-test@thirdparty.example.net; t=y"));
    assert_eq!(r.authorization_records.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["test.example.com._report._dmarc.thirdparty.example.net"]);
    assert_eq!(ok(Input { policy: "reject", test_mode: "", ..test }).value, "v=DMARC1; p=reject; rua=mailto:dmarc-feedback@example.com,mailto:tld-test@thirdparty.example.net");
}

/// RFC 9990, section 4: the example with blue.example.com and red.example.net.
#[test]
fn rfc_9990_external_destination() {
    let r = ok(Input { domain: "blue.example.com", aggregate_reports: "reports@red.example.net", ..BASE });
    assert_eq!(r.authorization_records[0].name, "blue.example.com._report._dmarc.red.example.net");
    // Step 4: a name that is too long for DNS.
    let long = format!("{0}.{0}.example.com", "a".repeat(60));
    let r = ok(Input { domain: &long, aggregate_reports: &format!("x@{0}.{0}.example.net", "b".repeat(60)), ..BASE });
    assert!(r.authorization_records.is_empty() && r.warnings[0].contains("more than 253"));
}

/// RFC 6068, section 6.1 and 6.2: the addresses in the text and the links printed for them.
/// The last two: RFC 9989, section 4.8, where comma and exclamation mark must be encoded.
#[test]
fn rfc_6068_examples() {
    for (address, uri) in [
        ("gorby%kremvax@example.com", "mailto:gorby%25kremvax@example.com"),
        ("unlikely?address@example.com", "mailto:unlikely%3Faddress@example.com"),
        ("Mike&family@example.org", "mailto:Mike%26family@example.org"),
        ("\"not@me\"@example.org", "mailto:%22not%40me%22@example.org"),
        ("\"oh\\\\no\"@example.org", "mailto:%22oh%5C%5Cno%22@example.org"),
        ("\"\\\\\\\"it's\\ ugly\\\\\\\"\"@example.org", "mailto:%22%5C%5C%5C%22it's%5C%20ugly%5C%5C%5C%22%22@example.org"),
        ("\"a,b\"@example.org", "mailto:%22a%2Cb%22@example.org"),
        ("a!b@example.org", "mailto:a%21b@example.org"),
        ("mailto:a%2cb@example.org", "mailto:a%2Cb@example.org"),
    ] {
        let value = format!("v=DMARC1; p=none; rua={uri}");
        assert_eq!(rua(address).unwrap().value, value);
        // The same address, already encoded.
        assert_eq!(rua(uri).unwrap().value, value);
    }
}

/// Owners by the test data of the Public Suffix List (tests/test_psl.txt) and by its
/// entry github.io, under which every name has its own owner.
#[test]
fn owners() {
    for (name, owner) in [
        ("com", None),
        ("example.com", Some("example.com")),
        ("a.b.example.com", Some("example.com")),
        ("biz", None),
        ("b.example.uk.com", Some("example.uk.com")),
        ("uk.com", None),
        ("test.ac", Some("test.ac")),
        ("c.kobe.jp", None),
        ("a.b.c.kobe.jp", Some("b.c.kobe.jp")),
        ("www.city.kobe.jp", Some("city.kobe.jp")),
        ("test.ck", None),
        ("www.www.ck", Some("www.ck")),
        ("www.test.k12.ak.us", Some("test.k12.ak.us")),
        ("xn--85x722f.xn--55qx5d.cn", Some("xn--85x722f.xn--55qx5d.cn")),
        ("xn--55qx5d.cn", None),
        ("me.github.io", Some("me.github.io")),
    ] {
        assert_eq!(organization(name), owner, "{name}");
    }
    for (domain, address, needed) in [
        ("example.com", "a@example.com", false),
        ("example.com", "a@mail.example.com", false),
        ("mail.example.com", "a@example.com", false),
        ("a.example.com", "x@b.example.com", false),
        ("one.github.io", "a@two.github.io", true),
        ("one.github.io", "a@github.io", true),
        ("one.co.uk", "a@two.co.uk", true),
        ("example.com", "a@badexample.com", true),
        ("example.com", "a@example.com.example.net", true),
        ("github.io", "a@me.github.io", true),
    ] {
        let r = ok(Input { domain, aggregate_reports: address, ..BASE });
        let host = address.split('@').nth(1).unwrap();
        let names: Vec<_> = r.authorization_records.iter().map(|a| a.name.clone()).collect();
        assert_eq!(names, if needed { vec![format!("{domain}._report._dmarc.{host}")] } else { vec![] }, "{domain} {address}");
    }
    // One record for each other domain, in rua and ruf together.
    let r = ok(Input { aggregate_reports: "a@example.net,b@example.net,c@example.org", failure_reports: "d@example.net", ..BASE });
    assert_eq!(r.authorization_records.len(), 2);
}

/// Python 3.13: "münchen.de".encode("idna"), "例え.テスト".encode("idna"); for ß the package
/// idna 3 (IDNA 2008) gives xn--strae-oqa.de and the codec of Python (IDNA 2003) strasse.de.
#[test]
fn international_names() {
    for (domain, name) in [("münchen.de", "xn--mnchen-3ya.de"), ("MÜNCHEN.de.", "xn--mnchen-3ya.de"), ("xn--mnchen-3ya.de", "xn--mnchen-3ya.de"), ("例え.テスト", "xn--r8jz45g.xn--zckzah"), ("例え。テスト", "xn--r8jz45g.xn--zckzah"), ("straße.de", "xn--strae-oqa.de"), ("Example.COM.", "example.com")] {
        let r = ok(Input { domain, aggregate_reports: &format!("a@{domain}"), ..BASE });
        assert_eq!((r.name, r.value), (format!("_dmarc.{name}"), format!("v=DMARC1; p=none; rua=mailto:a@{name}")));
        assert!(r.authorization_records.is_empty());
    }
    assert!(ok(Input { domain: "straße.de", ..BASE }).notes[0].contains("reads it as strasse.de, which is a different domain"));
}

/// Every combination of options: no error from dmarc-record-validator, and it reads the same
/// policies, alignment and report addresses that were asked for.
#[test]
fn every_combination_passes_the_validator() {
    let lists = [("", ""), ("a@example.com", ""), ("", "a!b@example.net"), ("a@example.com,\"x,y\"@münchen.de,c@example.net", "mailto:f%2Cg@example.org")];
    let policy_loop = &|policy: &str| {
        let mut count = 0;
        for sub in SUB_POLICIES {
            for np in SUB_POLICIES {
                for (dkim, spf) in [("relaxed", "relaxed"), ("strict", "relaxed"), ("relaxed", "strict"), ("strict", "strict")] {
                    for fo in FAILURE_OPTIONS {
                        for (rua, ruf) in lists {
                            for test in ["false", "true"] {
                                for percentage in ["", "0", "37", "100"] {
                                    let domain = if count % 2 == 0 { "example.com" } else { "news.example.com" };
                                    let r = ok(Input { domain, policy, subdomain_policy: sub, nonexistent_subdomain_policy: np, aggregate_reports: rua, failure_reports: ruf, dkim_alignment: dkim, spf_alignment: spf, failure_options: fo, test_mode: test, percentage });
                                    count += 1;
                                    let v = check(&r.zone_line, domain).unwrap();
                                    assert!(v.valid && v.effect.status == "applied", "{}: {:?}", r.value, v.findings);
                                    assert_eq!((v.record.as_str(), v.publish_at.as_deref()), (r.value.as_str(), Some(r.name.as_str())));
                                    let expected_sub = if sub == "inherit" { policy } else { sub };
                                    let expected_np = if np == "inherit" { expected_sub } else { np };
                                    let requested = [&v.effect.domain, &v.effect.subdomains, &v.effect.nonexistent_subdomains].map(|p| p.as_ref().unwrap().requested);
                                    assert_eq!(requested, [policy, expected_sub, expected_np], "{}", r.value);
                                    let value = |tag: &str| v.tags.iter().find(|t| t.tag == tag).map_or("", |t| t.value.as_str());
                                    assert_eq!((value("adkim"), value("aspf"), value("pct")), (&dkim[..1], &spf[..1], percentage));
                                    assert_eq!((value("t"), value("fo")), (if test == "true" { "y" } else { "n" }, if ruf.is_empty() { "" } else { fo }));
                                    assert_eq!(v.report_addresses.iter().filter(|a| a.tag == "rua").count(), rua.matches('@').count());
                                    let record = &r.value;
                                    assert!(record.starts_with(&format!("v=DMARC1; p={policy}")) && record.is_ascii() && !record.contains(['!', '"']), "{record}");
                                    // These do not depend on the last two options.
                                    if test == "true" || !percentage.is_empty() {
                                        continue;
                                    }
                                    for a in &r.authorization_records {
                                        let v = check(&a.zone_line, "").unwrap();
                                        assert!(v.valid && v.record_type == "report_authorization", "{}", a.zone_line);
                                    }
                                    for step in &r.rollout {
                                        assert!(check(&step.value, domain).unwrap().valid, "{}", step.value);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        count
    };
    let count: usize = std::thread::scope(|scope| POLICIES.map(|p| scope.spawn(move || policy_loop(p))).into_iter().map(|t| t.join().unwrap()).sum());
    assert_eq!(count, 3 * 4 * 4 * 4 * 11 * 4 * 2 * 4);
}

/// RFC 1035, section 3.3: a string has at most 255 characters. Nothing is lost at the splits.
#[test]
fn long_records() {
    let list: Vec<String> = (0..10).map(|i| format!("{}{i}@{}.example.com", "x".repeat(63), "y".repeat(60))).collect();
    let r = ok(Input { aggregate_reports: &list.join("\n"), failure_reports: &list.join(", "), ..BASE });
    assert!(r.zone_line.starts_with("_dmarc.example.com. 3600 IN TXT ( \"v=DMARC1; p=none; rua=mailto:xxx"), "{}", r.zone_line);
    assert!(r.zone_line.split('"').skip(1).step_by(2).all(|s| s.len() <= 255));
    assert_eq!(joined(&r.zone_line), r.value);
    assert!(check(&r.zone_line, "example.com").unwrap().valid);
    assert!(r.warnings.iter().any(|w| w.contains("trouble with such long answers")));
    // Fully encoded, one address is longer than a string.
    let odd = format!("\"{}\"@{}.{}.{}.com", "!".repeat(62), "a".repeat(63), "b".repeat(63), "c".repeat(40));
    let r = rua(&odd).unwrap();
    assert_eq!(joined(&r.zone_line), r.value);
    assert!(check(&r.zone_line, "example.com").unwrap().valid && r.zone_line.split('"').skip(1).step_by(2).all(|s| s.len() <= 255));
    let eleven = format!("{},z@example.com", list.join(","));
    assert!(rua(&eleven).unwrap_err().contains("aggregate_reports: there are more than 10 addresses"));
    assert!(rua(&"a".repeat(5001)).unwrap_err().contains("more than 5000 characters"));
    // _dmarc. and 246 characters make 253.
    let name = |n: usize| format!("{0}.{0}.{0}.{1}.com", "a".repeat(63), "b".repeat(n - 196));
    assert_eq!(ok(Input { domain: &name(246), ..BASE }).name.len(), 253);
    assert!(generate(&Input { domain: &name(247), ..BASE }).unwrap_err().contains("too long"));
}

/// Inputs that a person could mean in two ways: refused with both readings, or read with a note.
#[test]
fn ambiguous_input() {
    for (list, text) in [
        // Two addresses, the first without its domain, or a comma in one address.
        ("dmarc,reports@example.com", "`dmarc` is not an email address: there is no @. Write it in full, such as dmarc@example.com. If a comma is part of an address, write it as %2C"),
        // An encoded comma, or a real percent sign.
        ("a%2Cb@example.com", "can be read in two ways"),
        // A size limit, or a part of the domain.
        ("dmarc@example.com!10m", "Write `dmarc@example.com`"),
        ("mailto:dmarc@example.com!10m", "RFC 9989 dropped these limits"),
        ("DMARC <dmarc@example.com>", "`DMARC` is not an email address"),
        ("<dmarc@example.com>", "without a name"),
        ("rua=mailto:dmarc@example.com", "Enter only the addresses"),
        ("mailto: dmarc@example.com", "Remove the space after mailto:"),
        ("https://example.com/report", "only have to support email"),
        ("mailto:a@example.com?subject=x", "question mark after mailto:"),
        ("a@b@example.com", "two @ signs"),
        ("a@localhost", "the ending is missing"),
        ("a@192.0.2.1", "like an IP address"),
        ("jané@example.com", "`é` before the @"),
        ("\"a@example.com", "not closed"),
        ("\"example.com\"", "there is no @"),
    ] {
        let e = rua(list).map(|r| r.value).unwrap_err();
        assert!(e.starts_with("aggregate_reports: ") && e.contains(text), "{list}: {e}");
    }
    for (domain, text) in [
        ("jane@example.com", "is an email address"),
        ("https://example.com", "is a web address"),
        ("example.com, example.org", "make them one at a time"),
        ("example", "the ending is missing"),
        ("*.example.com", "has a wildcard"),
        ("192.0.2.1", "like an IP address"),
        ("example.com._report._dmarc.example.net", "the character `_`"),
        ("example..com", "two dots in a row"),
        ("xn--a", "international"),
        ("-a.com", "hyphen"),
        ("", "nothing was entered"),
    ] {
        let e = generate(&Input { domain, ..BASE }).map(|r| r.value).unwrap_err();
        assert!(e.starts_with("domain: ") && e.contains(text), "{domain}: {e}");
    }
    let notes = |i: Input| ok(i).notes.join("\n");
    // The name of the record, or a domain.
    assert!(notes(Input { domain: "_DMARC.example.com", ..BASE }).contains("read as the domain `example.com`"));
    // The website, or the domain of the addresses.
    assert!(notes(Input { domain: "www.example.com", ..BASE }).contains("If your addresses end in @example.com, enter example.com instead"));
    // One mailbox or two.
    let r = rua("DMARC@example.com dmarc@Example.com").unwrap();
    assert_eq!(r.value, "v=DMARC1; p=none; rua=mailto:DMARC@example.com");
    assert!(r.notes[0].contains("apart from capital letters"));
    for (percentage, text) in [("0.5", "if a share such as 0.5 was meant as 50 percent, write 50"), (".5", "write 50"), ("101", "0 to 100"), ("-1", "0 to 100"), ("1e1", "0 to 100"), ("1,5", "0 to 100"), ("٥", "0 to 100")] {
        let e = generate(&Input { percentage, ..BASE }).map(|r| r.value).unwrap_err();
        assert!(e.to_lowercase().contains(text), "{percentage}: {e}");
    }
    for (percentage, value) in [("1", "v=DMARC1; p=none; pct=1"), ("50%", "v=DMARC1; p=none; pct=50"), ("050", "v=DMARC1; p=none; pct=50")] {
        assert_eq!(ok(Input { percentage, ..BASE }).value, value);
    }
    for (failure_options, value) in [("s,d,1", "1:d:s"), ("D 0", "0:d"), ("s:s", "s")] {
        assert_eq!(ok(Input { failure_options, failure_reports: "a@example.com", ..BASE }).value, format!("v=DMARC1; p=none; ruf=mailto:a@example.com; fo={value}"));
    }
    assert!(generate(&Input { failure_options: "0:1", ..BASE }).unwrap_err().contains("exclude each other"));
    assert!(generate(&Input { failure_options: "1ds", ..BASE }).unwrap_err().contains("such as 1:d:s"));
    assert!(generate(&Input { policy: "monitor", ..BASE }).unwrap_err().contains("Use none (only monitor)"));
}

#[test]
fn advice_fits() {
    let has = |i: Input, text: &str| {
        let r = ok(i);
        (r.warnings.join("\n").contains(text), r.notes.join("\n").contains(text))
    };
    let with = Input { aggregate_reports: "a@example.com", ..BASE };
    for (input, text, expected) in [
        (Input { policy: "reject", ..BASE }, "no address for aggregate reports", (true, false)),
        (BASE, "then does nothing", (true, false)),
        (Input { subdomain_policy: "reject", ..BASE }, "then does nothing", (false, false)),
        (with, "no address", (false, false)),
        (with, ALIGNMENT_NOTE, (false, true)),
        (Input { subdomain_policy: "reject", ..with }, "forged mail from @example.com is still delivered", (false, true)),
        (Input { policy: "reject", subdomain_policy: "none", ..with }, "less protected", (true, false)),
        (Input { policy: "reject", nonexistent_subdomain_policy: "none", ..with }, "weaker", (true, false)),
        (Input { policy: "reject", percentage: "25", ..with }, "newer receivers ignore pct=25", (true, false)),
        (Input { policy: "reject", percentage: "0", ..with }, "Turn on test mode", (true, false)),
        (Input { policy: "reject", percentage: "0", test_mode: "true", ..with }, "nearly the same", (false, true)),
        (Input { policy: "reject", test_mode: "true", ..with }, "apply the full policy", (true, false)),
        (Input { test_mode: "true", ..with }, "has no effect", (false, true)),
        (Input { failure_options: "1", ..with }, "fo=1 was left out", (true, false)),
        (Input { domain: "news.example.com", subdomain_policy: "reject", ..with }, "ignore sp and np", (true, false)),
        (Input { domain: "news.example.com", ..with }, "Newer receivers only see that if example.com has a DMARC record too", (false, true)),
        (Input { domain: "co.uk", ..with }, "is a public suffix", (true, false)),
        (Input { aggregate_reports: "me@gmail.com", ..BASE }, "Reports to gmail.com will probably not arrive", (true, false)),
    ] {
        assert_eq!(has(input, text), expected, "{text}");
    }
}

/// RFC 9989, section 4.7 (t): one level lower; np falls back to sp, and sp to p.
#[test]
fn summaries() {
    for (policy, subdomain_policy, nonexistent_subdomain_policy, test_mode, text) in [
        ("none", "", "", "", "none, also for subdomains."),
        ("reject", "quarantine", "", "", "reject, for subdomains quarantine."),
        ("quarantine", "", "reject", "", "quarantine, for subdomains quarantine, for subdomains that do not exist reject."),
        ("none", "", "", "true", "none, also for subdomains."),
        ("reject", "quarantine", "", "true", "quarantine, for subdomains none, one level lower than written because of test mode."),
    ] {
        assert!(ok(Input { policy, subdomain_policy, nonexistent_subdomain_policy, test_mode, ..BASE }).summary.ends_with(&format!("fails DMARC: {text}")));
    }
}

#[test]
fn rollout_steps() {
    let r = ok(Input { policy: "reject", subdomain_policy: "quarantine", dkim_alignment: "strict", aggregate_reports: "a@example.com", test_mode: "true", percentage: "0", ..BASE });
    let steps: Vec<_> = r.rollout.iter().map(|s| (s.value.as_str(), s.chosen)).collect();
    assert_eq!(steps, [
        ("v=DMARC1; p=none; sp=none; adkim=s; rua=mailto:a@example.com", false),
        ("v=DMARC1; p=quarantine; sp=quarantine; adkim=s; rua=mailto:a@example.com", false),
        ("v=DMARC1; p=reject; sp=quarantine; adkim=s; rua=mailto:a@example.com", true),
    ]);
    let r = ok(Input { nonexistent_subdomain_policy: "reject", ..BASE });
    assert_eq!(r.rollout.iter().map(|s| (s.value.as_str(), s.chosen)).collect::<Vec<_>>(), [("v=DMARC1; p=none; np=reject", true), ("v=DMARC1; p=quarantine; np=reject", false), ("v=DMARC1; p=reject; np=reject", false)]);
    assert!(r.rollout[1].before.contains("source_ip") && r.rollout[2].before.contains("disposition"));
    assert!(ok(Input { subdomain_policy: "reject", ..BASE }).notes.join(" ").contains("no step has exactly your policies"));
}

#[test]
fn odd_input_does_not_panic() {
    for text in ["é", "%", "%é", "a%é@b.com", "mailto:é", "mailté:a@b.com", "mailto:%C3%A9@b.com", "mailto:a%00@b.com", "\"\\", "\"\"@b.com", "\"a\"b@c.com", "@", "@@", "a@", "@b.com", "!", "a@b.com!", "ruaé=", "\u{feff}a@b.com", "a@\u{200b}b.com", "😀@😀.com", "a@b.com\u{0}", "_dmarcé", "_dmarc.", ".", "xn--\u{fc}.com", "\u{202e}"] {
        for i in [Input { domain: text, ..BASE }, Input { aggregate_reports: text, ..BASE }, Input { failure_reports: text, failure_options: text, ..BASE }, Input { percentage: text, ..BASE }, Input { policy: text, ..BASE }] {
            if let Ok(r) = generate(&i) {
                assert!(r.value.is_ascii() && check(&r.zone_line, "").unwrap().valid, "{text}: {}", r.value);
            }
        }
    }
    assert!(generate(&Input { domain: &"é".repeat(100_000), ..BASE }).is_err());
    assert!(rua(&"a@".repeat(2500)).is_err() && rua(&"\"".repeat(4999)).is_err() && rua(&format!("a@{}.com", "ü".repeat(4990))).is_err());
}

/// RFC 9989, section 4.7: np is the policy for subdomains that do not exist.
#[test]
fn the_first_step_says_what_it_changes() {
    let input = Input { policy: "reject", aggregate_reports: "a@example.com", ..BASE };
    assert!(ok(input).rollout[0].before.contains("changes nothing about delivery"));
    assert!(ok(Input { nonexistent_subdomain_policy: "none", ..input }).rollout[0].before.contains("changes nothing about delivery"));
    let first = &ok(Input { nonexistent_subdomain_policy: "reject", ..input }).rollout[0];
    assert!(first.value.contains("p=none; np=reject") && first.before.contains("only for mail from subdomains that do not exist"));
    assert!(ok(Input { policy: "reject", ..BASE }).warnings.iter().any(|w| w.contains("see if receivers refuse some of your own mail. Add one")));
}
