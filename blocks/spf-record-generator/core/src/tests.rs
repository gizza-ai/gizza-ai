use super::*;

const BASE: Input = Input { domain: "example.com", use_a: "", use_mx: "", ip_addresses: "", hosts: "", google_workspace: "", microsoft_365: "", includes: "", redirect: "", ending: "", mode: "", existing_record: "" };

fn ok(input: Input) -> Output {
    generate(&input, false).unwrap_or_else(|e| panic!("{e}"))
}

fn err(input: Input) -> String {
    match generate(&input, false) {
        Ok(o) => panic!("no error: {}", o.value),
        Err(e) => e,
    }
}

fn ips(list: &str) -> Result<String, String> {
    generate(&Input { ip_addresses: list, ending: "fail", ..BASE }, false).map(|o| o.value)
}

fn merge(record: &str) -> Input<'_> {
    Input { existing_record: record, ..BASE }
}

fn has(list: &[String], text: &str) -> bool {
    list.iter().any(|n| n.contains(text))
}

/// What a DNS server answers for a zone file line: the strings, joined without a space.
fn joined(zone: &str) -> String {
    zone.split('"').skip(1).step_by(2).collect()
}

/// RFC 7208, appendix A.1 and A.2, sections 10.1.1 and 10.1.2: the records as printed there.
#[test]
fn records_of_rfc_7208() {
    let fail = Input { ending: "fail", ..BASE };
    for (input, record) in [
        (Input { use_a: "true", ..fail }, "v=spf1 a -all"),
        (Input { use_mx: "true", ..fail }, "v=spf1 mx -all"),
        (Input { hosts: "example.org", ..fail }, "v=spf1 a:example.org -all"),
        (Input { ip_addresses: "192.0.2.128/28", ..fail }, "v=spf1 ip4:192.0.2.128/28 -all"),
        (Input { domain: "example.org", includes: "example.com example.net", ..fail }, "v=spf1 include:example.com include:example.net -all"),
        (Input { domain: "la.example.org", redirect: "example.org", ..BASE }, "v=spf1 redirect=example.org"),
        (Input { domain: "relay.example.com", use_a: "true", ..fail }, "v=spf1 a -all"),
        (Input { domain: "www.example.com", mode: "no_mail", ..BASE }, "v=spf1 -all"),
        (Input { ending: "allow_everyone", ..BASE }, "v=spf1 +all"),
        // Records that the tool can only take over.
        (merge("v=spf1 mx:example.org -all"), "v=spf1 mx:example.org -all"),
        (merge("v=spf1 mx mx:example.org -all"), "v=spf1 mx mx:example.org -all"),
        (merge("v=spf1 mx/30 mx:example.org/30 -all"), "v=spf1 mx/30 mx:example.org/30 -all"),
        (merge("v=spf1 ptr -all"), "v=spf1 ptr -all"),
        (merge("v=spf1 mx include:mobile-users._spf.%{d} include:remote-users._spf.%{d} -all"), "v=spf1 mx include:mobile-users._spf.%{d} include:remote-users._spf.%{d} -all"),
    ] {
        assert_eq!(ok(input).value, record);
    }
}

/// https://knowledge.workspace.google.com/admin/security/set-up-spf and
/// https://learn.microsoft.com/en-us/defender-office-365/email-authentication-spf-configure,
/// read on 2027-01-01.
#[test]
fn records_of_the_providers() {
    let google = Input { google_workspace: "true", ..BASE };
    assert_eq!(ok(google).value, "v=spf1 include:_spf.google.com ~all");
    assert_eq!(ok(Input { microsoft_365: "true", ..google }).value, "v=spf1 include:_spf.google.com include:spf.protection.outlook.com ~all");
    assert_eq!(ok(Input { includes: "amazonses.com", ..google }).value, "v=spf1 include:_spf.google.com include:amazonses.com ~all");
    let microsoft = Input { microsoft_365: "true", ending: "fail", ..BASE };
    assert_eq!(ok(microsoft).value, "v=spf1 include:spf.protection.outlook.com -all");
    let r = ok(Input { ip_addresses: "192.168.0.10", ..microsoft });
    assert_eq!(r.value, "v=spf1 ip4:192.168.0.10 include:spf.protection.outlook.com -all");
    assert!(has(&r.warnings, "private address") && has(&r.notes, "Check the provider's current documentation"));
}

/// Networks and the short form of IPv6 from the ipaddress module of Python 3.13:
/// ip_network(text, strict=False).
#[test]
fn networks_from_python() {
    for (text, network) in [
        ("203.0.113.77/24", "ip4:203.0.113.0/24"),
        ("192.0.2.130/28", "ip4:192.0.2.128/28"),
        ("198.51.100.255/31", "ip4:198.51.100.254/31"),
        ("2001:db8:0:ff::1/56", "ip6:2001:db8::/56"),
        ("2001:db8::ffff/127", "ip6:2001:db8::fffe/127"),
        ("2001:DB8:0:0:1:0:0:1", "ip6:2001:db8::1:0:0:1"),
        ("192.0.2.1/32", "ip4:192.0.2.1"),
    ] {
        assert_eq!(ips(text), Ok(format!("v=spf1 {network} -all")), "{text}");
    }
    let r = ok(Input { ip_addresses: "203.0.113.77/24", ..BASE });
    assert!(has(&r.notes, "`203.0.113.77/24` was read as the whole network 203.0.113.0/24, and is written that way. If only 203.0.113.77 sends, leave out /24."));
}

/// RFC 7208, section 4.6.4: include, a, mx, ptr, exists and redirect count; all, ip4, ip6 do not.
#[test]
fn lookups_by_rfc_7208() {
    let count = |i: Input| { let l = ok(i).lookups; (l.count, l.complete) };
    assert_eq!(count(Input { ip_addresses: "192.0.2.1 2001:db8::1", ..BASE }), (0, true));
    assert_eq!(count(Input { use_a: "true", use_mx: "true", hosts: "m.example.com", ..BASE }), (3, true));
    assert_eq!(count(Input { use_a: "true", includes: "example.net", ..BASE }), (2, false));
    assert_eq!(count(Input { use_a: "true", redirect: "example.net", ..BASE }), (2, false));
    assert_eq!(count(merge("v=spf1 ptr exists:%{i}.example.net a mx -all")), (4, true));
    let list = |n: usize| (0..n).map(|i| format!("a{i}.example.net")).collect::<Vec<_>>().join("\n");
    let ten = ok(Input { includes: &list(10), ..BASE });
    assert!(ten.lookups.count == 10 && has(&ten.warnings, "uses all 10 DNS lookups"));
    assert!(ten.summary.contains("DNS lookups: at least 10 of 10"));
    assert!(has(&ok(Input { hosts: &list(8), ..BASE }).warnings, "uses 8 of 10"));
    assert!(!has(&ok(Input { hosts: &list(7), ..BASE }).warnings, "uses 7"));
    // More than 2 lookups without an answer. pyspf 2.0.14 returns permerror for an IPv6 sender
    // and v=spf1 a mx a:relay.example.net ?all, if none of the servers has an IPv6 address.
    let three = Input { use_a: "true", use_mx: "true", hosts: "relay.example.net", ..BASE };
    assert!(has(&ok(three).warnings, "3 terms look up servers by name"));
    assert!(ok(Input { use_mx: "", ..three }).warnings.is_empty());
    assert!(err(Input { includes: &list(11), ..BASE }).contains("at least 11 DNS lookups, but only 10"));
    assert!(err(Input { includes: &list(10), use_mx: "true", ..BASE }).contains("Each of these needs one: mx, include:a0"));
}

/// RFC 1035, section 3.3 (255 characters for a string) and RFC 7208, section 3.4 (450 for the
/// name and the text).
#[test]
fn long_records() {
    let list = |n: usize| (0..n).map(|i| format!("2001:db8:aaaa:bbbb:cccc:dddd:{:x}:1", 0x1000 + i)).collect::<Vec<_>>().join(",");
    let r = ok(Input { ip_addresses: &list(30), ..BASE });
    // By hand: 6 for the version, 30 times a space, ip6: and 35 characters, and 5 for the ending.
    assert_eq!((r.length, r.value.len()), (6 + 30 * 40 + 5, 1211));
    assert!(r.zone_line.starts_with("example.com. 3600 IN TXT ( \"v=spf1 ip6:"), "{}", r.zone_line);
    assert!(r.zone_line.split('"').skip(1).step_by(2).all(|s| s.len() <= 255 && !s.starts_with(' ')));
    assert_eq!(joined(&r.zone_line), r.value);
    assert!(has(&r.warnings, "1211 characters, 1222 together with the name"));
    assert!(err(Input { ip_addresses: &list(31), ..BASE }).contains("31 terms, but this tool allows at most 30"));
    // 10 addresses: 6 + 400 + 5 = 411, and 39 characters of a name make 450.
    let name = |n: usize| format!("{}.example.com", "a".repeat(n - 12));
    assert!(ok(Input { domain: &name(39), ip_addresses: &list(10), ..BASE }).warnings.is_empty());
    assert!(has(&ok(Input { domain: &name(40), ip_addresses: &list(10), ..BASE }).warnings, "411 characters, 451 together"));
    // One include is longer than a string.
    let long = format!("{0}.{0}.{0}.{1}.com", "a".repeat(63), "b".repeat(57));
    let r = ok(Input { includes: &long, ..BASE });
    assert_eq!((long.len(), joined(&r.zone_line)), (253, r.value));
    assert!(err(Input { includes: &format!("b{long}"), ..BASE }).contains("longer than the 253") || err(Input { includes: &format!("b{long}"), ..BASE }).contains("longer than 253"));
    for (input, name) in [(Input { ip_addresses: &"1".repeat(5001), ..BASE }, "ip_addresses"), (Input { hosts: &"é".repeat(5001), ..BASE }, "hosts"), (Input { includes: &"a,".repeat(5001), ..BASE }, "includes")] {
        assert!(err(input).starts_with(&format!("{name}: more than 5000 characters")));
    }
    assert!(err(merge(&"a ".repeat(5001))).contains("more than 10000 characters"));
}

#[test]
fn merging() {
    let r = ok(Input { includes: "_spf.example.net", use_mx: "true", ip_addresses: "192.0.2.1", ..merge("\"v=spf1 +MX ip4:203.0.113.9/24 ?include:old.example.org \" \"-all\"") });
    assert_eq!(r.value, "v=spf1 mx ip4:203.0.113.0/24 ?include:old.example.org ip4:192.0.2.1 include:_spf.example.net -all");
    for text in ["Added: `ip4:192.0.2.1`, `include:_spf.example.net`.", "`mx` is already in the existing record", "-all was kept", "read as the whole network 203.0.113.0/24"] {
        assert!(has(&r.notes, text), "{text}: {:?}", r.notes);
    }
    assert!(r.where_to_publish.contains("Replace the existing record"));
    // dig output with another TXT record, and a changed ending.
    let dig = "example.com. 300 IN TXT \"site-verification=abc\"\nexample.com.\t300\tIN\tTXT\t\"v=spf1 a:example.com ~all\"";
    let r = ok(Input { use_a: "true", ending: "fail", ..merge(dig) });
    assert_eq!(r.value, "v=spf1 a:example.com -all");
    assert!(has(&r.notes, "changed from ~all to -all") && has(&r.notes, "1 other TXT record") && r.warnings.is_empty());
    // exp and unknown modifiers stay, behind all (RFC 7208, section 6).
    let r = ok(Input { use_mx: "true", ..merge("v=spf1 exp=explain.%{d} moo=x a -all") });
    assert_eq!(r.value, "v=spf1 a mx -all exp=explain.%{d} moo=x");
    assert!(has(&r.notes, "Macros such as") && has(&r.warnings, "unknown modifier"));
    assert_eq!(ok(Input { use_mx: "true", ..merge("v=spf1 a redirect=Example.org.") }).value, "v=spf1 a mx redirect=Example.org");
    let r = ok(merge("v=spf1 a redirect=example.org ~all"));
    assert!(r.value == "v=spf1 a ~all" && has(&r.notes, "redirect=example.org was left out"));
    let r = ok(merge("v=spf1 mx"));
    assert!(r.value == "v=spf1 mx ~all" && has(&r.notes, "~all was added"));
    assert!(has(&ok(merge("v=spf1 mx ptr ~all")).warnings, "uses ptr, which RFC 7208 says not to publish"));
    assert!(has(&ok(merge("example.org. IN TXT \"v=spf1 mx -all\"")).warnings, "belongs to `example.org`"));
    let r = ok(Input { ip_addresses: "192.0.2.5", ..merge("v=spf1 -ip4:192.0.2.0/24 mx ~all") });
    assert!(has(&r.warnings, "`ip4:192.0.2.5` has no effect: `-ip4:192.0.2.0/24` comes first"));
    assert!(err(Input { microsoft_365: "true", ..merge("v=spf1 ?include:spf.protection.outlook.com. ~all") }).contains("decides about these senders before"));
    for (record, message) in [
        ("v=spf1 ipv4:192.0.2.1 -all", "the record is not valid"),
        ("example.com", "does not query DNS"),
        ("v=spf1 a +all", "ends in +all"),
        ("v=spf1 ip4:0.0.0.0/0 -all", "every server in the world"),
        ("v=spf1 include:example.com -all", "loop"),
        ("\"v=spf1 exists:a\\\"b.example.com -all\"", "quotation mark"),
    ] {
        assert!(err(merge(record)).contains(message), "{record}: {}", err(merge(record)));
    }
}

/// RFC 7208, section 3.2: one record only.
#[test]
fn two_records_become_one() {
    let two = "example.com. IN TXT \"v=spf1 mx include:_spf.google.com ~all\"\nexample.com. IN TXT \"v=spf1 include:_spf.google.com include:example.net ~all\"";
    let r = ok(merge(two));
    assert_eq!(r.value, "v=spf1 mx include:_spf.google.com include:example.net ~all");
    assert!(r.where_to_publish.contains("Delete all the existing SPF records") && has(&r.notes, "2 existing records were taken over"));
    let different = "v=spf1 mx ~all\nv=spf1 a -all";
    assert!(err(merge(different)).contains("end differently (~all and -all)"));
    assert_eq!(ok(Input { ending: "softfail", ..merge(different) }).value, "v=spf1 mx a ~all");
    assert!(err(merge("example.com. TXT \"v=spf1 mx -all\"\nexample.org. TXT \"v=spf1 a -all\"")).contains("different names"));
    assert!(err(merge("v=spf1 mx -all\nv=spf1 -a -all")).contains("which record comes first"));
    assert!(err(merge("v=spf1 a -all\nv=spf1 redirect=example.org")).contains("receivers ignore as soon as"));
}

#[test]
fn endings_and_redirect() {
    let mx = Input { use_mx: "true", ..BASE };
    for (name, sign, list, text) in [("softfail", "~all", "notes", "Move to -all when DMARC reports"), ("", "~all", "notes", "safe start"), ("-all", "-all", "notes", "can be lost"), ("neutral", "?all", "warnings", "does not protect"), ("allow_everyone", "+all", "warnings", "every server in the world")] {
        let r = ok(Input { ending: name, ..mx });
        assert_eq!(r.value, format!("v=spf1 mx {sign}"));
        assert!(has(if list == "notes" { &r.notes } else { &r.warnings }, text), "{name}");
    }
    for refused in ["+all", "pass"] {
        assert!(err(Input { ending: refused, ..mx }).contains("is refused"));
    }
    assert!(err(Input { ending: "hard", ..mx }).contains("not a choice"));
    let r = ok(Input { redirect: "redirect=_spf.example.net.", ..mx });
    assert_eq!(r.value, "v=spf1 mx redirect=_spf.example.net");
    assert!(r.summary.contains("the record of _spf.example.net decides about all others"));
    assert!(err(Input { redirect: "example.net", ending: "softfail", ..BASE }).contains("either a redirect or an ending"));
    assert!(err(Input { redirect: "example.net", ..merge("v=spf1 mx -all") }).contains("the existing record ends in -all"));
    assert!(err(Input { ending: "fail", ..merge("v=spf1 mx redirect=example.net") }).contains("receivers ignore as soon as the record has -all"));
    assert!(err(Input { redirect: "example.net", ..merge("v=spf1 mx redirect=example.org") }).contains("two different ones"));
    assert!(err(Input { redirect: "Example.com", ..BASE }).contains("loop"));
    let none = ok(Input { mode: "no_mail", ..BASE });
    assert!(none.value == "v=spf1 -all" && has(&none.notes, "*.example.com") && none.summary.contains("no sender is listed, all others get fail"));
    assert!(err(Input { mode: "no_mail", ..mx }).contains("but use_mx is filled in too"));
    assert!(err(Input { mode: "no_mail", ending: "softfail", ..BASE }).contains("always ends in -all"));
    assert!(err(Input { mode: "maybe", ..BASE }).contains("sends_mail or no_mail"));
}

/// Inputs that a person could mean in two ways: refused with a way out, or read with a note.
#[test]
fn ambiguous_input() {
    for (list, message) in [
        ("192.0.2.1 - 192.0.2.9", "range"),
        ("192.0.2.1-192.0.2.9", "range"),
        ("192.0.2.0 255.255.255.0", "network mask"),
        ("192.0.2.0/255.255.255.0", "network mask"),
        ("192,0,2,1", "commas and spaces separate"),
        ("192.0.2", "not a full IP address"),
        ("192.0.2.0 /24", "on its own"),
        ("192.0.2.*", "placeholder"),
        ("192.0.2.010", "without leading zeros"),
        ("192.0.2.1:25", "port"),
        ("[2001:db8::1]:25", "port"),
        ("::ffff:192.0.2.1", "Write 192.0.2.1 instead"),
        ("-ip4:192.0.2.1", "sign in front"),
        ("0.0.0.0/0", "every address"),
        ("::/0", "every address"),
        ("192.0.2.1/33", "from 1 to 32"),
        ("192.0.2.1/", "from 1 to 32"),
        ("mail.example.com", "Use hosts"),
        ("include:example.net", "Write it into includes"),
        ("é", "is not an IP address"),
        ("224.0.0.1", "multicast"),
    ] {
        let e = ips(list).unwrap_err();
        assert!(e.starts_with("ip_addresses: `") && e.contains(message), "{list}: {e}");
    }
    let notes = |list: &str| ok(Input { ip_addresses: list, ..BASE });
    for (list, value, text) in [
        ("192.0.2.0", "ip4:192.0.2.0", "one single address, not as a network"),
        ("2001:db8::", "ip6:2001:db8::", "such as 2001:db8::/64"),
        ("ip4:2001:db8::1", "ip6:2001:db8::1", "is an IPv6 address, so it is written with ip6"),
        ("ip6:192.0.2.1", "ip4:192.0.2.1", "is an IPv4 address, so it is written with ip4"),
        ("192.0.2.1; ip4:192.0.2.1/32", "ip4:192.0.2.1", "given more than once"),
        ("192.0.2.0/24 192.0.2.7", "ip4:192.0.2.0/24 ip4:192.0.2.7", "ip4:192.0.2.7 (in ip4:192.0.2.0/24)"),
        ("[2001:db8::1]", "ip6:2001:db8::1", ""),
    ] {
        let r = notes(list);
        assert_eq!(r.value, format!("v=spf1 {value} ~all"));
        assert!(has(&r.notes, text), "{list}: {:?}", r.notes);
    }
    // Prefix length or path; server or provider.
    assert!(err(Input { hosts: "mail.example.com/24", ..BASE }).contains("has a slash"));
    assert!(err(Input { hosts: "_spf.example.net", ..BASE }).contains("Write it into includes"));
    assert!(err(Input { hosts: "192.0.2.1", ..BASE }).contains("Write it into ip_addresses"));
    assert!(err(Input { includes: "a:mail.example.com", ..BASE }).contains("not an include"));
    assert!(err(Input { includes: "Google Workspace", ..BASE }).contains("turn on google_workspace"));
    assert!(err(Input { includes: "example.com", ..BASE }).contains("loop"));
    assert!(err(Input { includes: "v=spf1 include:x.example.net", ..BASE }).contains("existing_record"));
    let r = ok(Input { includes: "mail.example.com", ..BASE });
    assert!(has(&r.notes, "If it is the name of one of your servers, write it into hosts"));
    // Does the term count or not?
    assert!(err(merge("v=spf1 mx -all include:_spf.google.com")).contains("move it in front of -all if it should"));
    assert!(err(merge("v=spf1 mx include=example.net -all")).contains("Write include:example.net if it should count"));
    assert!(err(merge("v=spf1 a v=spf1 mx -all")).contains("write each on its own line"));
    assert!(err(merge("v=spf1 mx\n-all")).contains("line"));
    // Nobody, or forgotten?
    for ending in ["", "fail"] {
        assert!(err(Input { ending, ..BASE }).contains("set mode to no_mail"));
    }
}

#[test]
fn domains() {
    let name = |d: &str| generate(&Input { domain: d, use_mx: "true", ..BASE }, false);
    for (text, domain, note) in [
        ("Example.COM.", "example.com", ""),
        ("http://example.com/", "example.com", "web address"),
        ("https://www.example.com/a?b", "www.example.com", "enter example.com"),
        ("jane@example.com", "example.com", "is an email address. Its domain"),
        ("www.example.com", "www.example.com", "usually the name of a website"),
        // RFC 3492 names as Python's idna codec writes them.
        ("münchen.de", "xn--mnchen-3ya.de", "is written as xn--mnchen-3ya.de"),
        ("straße.de", "xn--strae-oqa.de", "strasse.de, which is a different domain"),
    ] {
        let r = name(text).unwrap();
        assert!(r.name == domain && r.zone_line.starts_with(&format!("{domain}. 3600 IN TXT \"v=spf1")) && has(&r.notes, note), "{text}: {:?}", r.notes);
    }
    for (text, message) in [("example", "the ending is missing"), ("example.com, example.org", "one at a time"), ("*.example.com", "wildcard"), ("192.0.2.1", "is an IP address"), ("example.com:25", "has a colon"), ("example.com/a", "has a slash"), ("a..example.com", "empty part"), ("-a.example.com", "hyphen"), ("_dmarc.example.com", "DMARC"), ("v=spf1", "start of a record"), ("https://", "empty part"), ("@example.com", "email address")] {
        let e = name(text).unwrap_err();
        assert!(e.starts_with("domain: ") && e.contains(message), "{text}: {e}");
    }
    // An invisible character from a web page is dropped, and the note shows it.
    let r = name("\u{200b}example.com").unwrap();
    assert!(r.name == "example.com" && has(&r.notes, "\\u{200b}example.com` is written as example.com"));
    // No domain: @, or the name in front of the existing record.
    let r = name("").unwrap();
    assert_eq!((r.name.as_str(), r.zone_line.as_str()), ("@", "@ 3600 IN TXT \"v=spf1 mx ~all\""));
    assert!(has(&r.notes, "No domain was given") && r.summary.starts_with("SPF record for this domain: 1 sender"));
    let r = ok(Input { domain: "", use_a: "true", ..merge("Example.org. 300 IN TXT \"v=spf1 a:example.org -all\"") });
    assert!(r.name == "example.org" && r.value == "v=spf1 a:example.org -all" && has(&r.notes, "taken from the existing record") && r.warnings.is_empty());
    let none = ok(Input { domain: "", mode: "no_mail", ..BASE });
    assert!(none.zone_line == "@ 3600 IN TXT \"v=spf1 -all\"" && has(&none.notes, "a wildcard record at * covers"));
    let labels = generate(&Input { includes: "a:x.example.com", ..BASE }, true).unwrap_err();
    assert!(labels.contains("\"Names of other servers\"") && !labels.contains('<'), "{labels}");
}

/// Every combination of options either gives a record that the validator accepts without an error
/// and reads back the same, or a message.
#[test]
fn every_combination_passes_the_validator() {
    let lists = ["", "192.0.2.77/24, 2001:db8::1 198.51.100.7 192.0.2.9"];
    let hosts = ["", "mail.example.com example.com relay.example.net"];
    let includes = ["", "_spf.example.net, include:%{i}._spf.example.org", "a.example.net b.example.net c.example.net d.example.net e.example.net f.example.net g.example.net"];
    let olds = ["", "v=spf1 -all", "v=spf1 mx ?a:old.example.org -ip4:198.51.100.0/24 ~all", "v=spf1 a exists:%{i}.x.example.org redirect=example.org", "v=spf1 ptr exp=why.example.org moo=1 ?all", "v=spf1 mx", "v=spf1 a +all", "v=spf1 include:_spf.google.com ~all\nv=spf1 mx ~all"];
    let one = |i: usize, old: &str| {
        let (mut good, mut bad) = (0, 0);
        for bits in 0..32u32 {
            let b = |n: u32| if bits >> n & 1 == 1 { "true" } else { "false" };
            for ending in ENDINGS {
                for redirect in ["", "example.org"] {
                    for n in 0..12 {
                        let (ip_addresses, hosts, includes) = (lists[n % 2], hosts[n / 2 % 2], includes[n / 4]);
                        let input = Input { domain: "example.com", use_a: b(0), use_mx: b(1), google_workspace: b(2), microsoft_365: b(3), mode: MODES[(bits >> 4) as usize], ip_addresses, hosts, includes, redirect, ending, existing_record: old };
                        let Ok(r) = generate(&input, false) else {
                            bad += 1;
                            continue;
                        };
                        good += 1;
                        for text in [&r.value, &r.zone_line] {
                            let v = check(text, "").unwrap();
                            assert!(v.valid && v.record == r.value && v.lookups.count == r.lookups.count, "{text}: {:?}", v.findings);
                            assert!(v.terms.iter().all(|t| t.used || t.term == "moo=1"), "{text}");
                        }
                        assert_eq!(joined(&r.zone_line), r.value);
                        assert_eq!(r.value.matches("v=spf1").count(), 1);
                        let words: Vec<&str> = r.value.split(' ').collect();
                        let alls: Vec<usize> = words.iter().enumerate().filter(|(_, w)| w.ends_with("all")).map(|(i, _)| i).collect();
                        let has_redirect = r.value.contains(" redirect=");
                        assert_eq!(alls.len(), usize::from(!has_redirect), "{}", r.value);
                        assert!(words.iter().skip(alls.first().map_or(99, |a| a + 1)).all(|w| w.contains('=')), "{}", r.value);
                        assert_eq!(r.value.contains("+all"), ending == "allow_everyone");
                        // Everything asked for is there, and nothing of the existing record is lost.
                        for (on, term) in [(b(0), "a"), (b(1), "mx"), (b(2), "include:_spf.google.com"), (b(3), "include:spf.protection.outlook.com")] {
                            assert!(on == "false" || words.contains(&term) || term == "a" && words.contains(&"a:example.com"), "{term}: {}", r.value);
                        }
                        assert!(ip_addresses.is_empty() || ["ip4:192.0.2.0/24", "ip6:2001:db8::1", "ip4:198.51.100.7"].iter().all(|t| words.contains(t)));
                        for part in includes.split([',', ' ']).filter(|p| !p.is_empty()) {
                            assert!(words.contains(&format!("include:{}", part.trim_start_matches("include:")).as_str()), "{}", r.value);
                        }
                        let kept = old.split_whitespace().filter(|w| !w.ends_with("all") && *w != "v=spf1" && !(i == 3 && w.starts_with("redirect")));
                        for w in kept {
                            assert!(words.contains(&w), "{w}: {}", r.value);
                        }
                    }
                }
            }
        }
        (good, bad)
    };
    let counts: Vec<(usize, usize)> = std::thread::scope(|scope| {
        let one = &one;
        let runs: Vec<_> = olds.into_iter().enumerate().map(|(i, old)| scope.spawn(move || one(i, old))).collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let (good, bad) = counts.iter().fold((0, 0), |(a, b), (c, d)| (a + c, b + d));
    assert_eq!(good + bad, 8 * 32 * 5 * 2 * 12);
    assert!(good > 5000, "{good}");
}

/// Nothing crashes, whatever is pasted into whatever field.
#[test]
fn odd_text_everywhere() {
    for text in ["é", "%", "%{", "include:", "ip4:", "é:é/é", "=", "\"", "v=spf1 ", "ip4:é", "::/é", "a:", "redirect=", "redirect=é", "%{é}", "\u{0}", "1/1/1", "+", "-", "v=spf1 \u{a0}", "v=spf1 exp=", "://", "@", "x@", "<hosts>", "..", "ab\u{301}:x"] {
        for i in 0..8 {
            let f = |n: usize, other: &'static str| if i == n { text } else { other };
            let _ = generate(&Input { domain: f(0, "example.com"), ip_addresses: f(1, ""), hosts: f(2, ""), includes: f(3, ""), redirect: f(4, ""), ending: f(5, ""), existing_record: f(6, ""), use_a: f(7, "true"), ..BASE }, i % 2 == 0);
        }
    }
}

/// RFC 7208, section 4.6: terms are tried from left to right, and the first match decides.
#[test]
fn new_senders_behind_a_term_that_refuses_them() {
    let old = |record| merge(record);
    for (input, warning) in [
        (Input { use_mx: "true", ..old("v=spf1 -mx/24 ~all") }, "`mx` has no effect: `-mx/24` comes first"),
        (Input { use_a: "true", ..old("v=spf1 ~a/24 -all") }, "`a` has no effect: `~a/24` comes first"),
        (Input { hosts: "mail.example.com", ..old("v=spf1 -a:mail.example.com/28 ~all") }, "`a:mail.example.com` has no effect"),
        (Input { ip_addresses: "192.0.2.0/23", ..old("v=spf1 -ip4:192.0.2.0/24 ~all") }, "only counts in part: `-ip4:192.0.2.0/24` comes first"),
    ] {
        let warnings = ok(input).warnings;
        assert!(has(&warnings, warning), "{warnings:?}");
    }
    for input in [
        Input { use_mx: "true", ..old("v=spf1 -a/24 ~all") },
        Input { use_mx: "true", ..old("v=spf1 mx/24 ~all") },
        Input { ip_addresses: "192.0.2.0/23", ..old("v=spf1 ip4:192.0.2.0/24 ~all") },
        Input { ip_addresses: "198.51.100.0/24", ..old("v=spf1 -ip4:192.0.2.0/24 ~all") },
    ] {
        let warnings = ok(input).warnings;
        assert!(!has(&warnings, "comes first"), "{warnings:?}");
    }
}
