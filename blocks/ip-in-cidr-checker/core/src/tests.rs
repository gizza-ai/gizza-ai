use super::*;

fn run(a: &str, n: &str) -> Outcome {
    calculate(a, n, true).unwrap()
}

fn inside(a: &str, n: &str) -> bool {
    run(a, n).addresses[0].inside.unwrap()
}

/// Networks named in the matches of the first address.
fn matches(o: &Outcome) -> Vec<&str> {
    o.addresses[0].matches.iter().map(|m| m.network.as_str()).collect()
}

/// (name, label) of the networks read from one line, or the error.
fn nets(n: &str) -> Result<Vec<(String, Option<String>)>, String> {
    let o = calculate("10.0.0.1", n, true)?;
    Ok(o.networks.into_iter().map(|n| (n.network.unwrap_or_else(|| n.error.unwrap()), n.label)).collect())
}

fn net(n: &str) -> String {
    nets(n).unwrap().remove(0).0
}

fn net_note(n: &str) -> String {
    run("10.0.0.1", n).networks[0].notes.join(" ")
}

fn addr_note(a: &str) -> String {
    run(a, "0.0.0.0/0\n::/0").addresses[0].notes.join(" ")
}

fn addr_err(a: &str) -> String {
    calculate(a, "0.0.0.0/0", true).unwrap_err()
}

fn net_err(n: &str) -> String {
    nets(n).unwrap_err()
}

// ---------------------------------------------- answers from outside ------

/// (address, network, inside): Python 3 ipaddress, ip_address(a) in ip_network(n, strict=False).
const PYTHON: &[(&str, &str, bool)] = &[
    ("214.140.95.220", "213.215.224.246/0", true),
    ("251.62.38.123", "200.172.57.234/1", true),
    ("68.182.7.75", "205.65.9.225/1", false),
    ("63.83.238.0", "63.43.26.201/9", true),
    ("124.213.199.76", "124.11.14.205/9", false),
    ("193.176.30.146", "193.180.31.83/12", true),
    ("208.179.181.226", "208.161.44.173/12", false),
    ("90.134.250.207", "90.134.251.189/19", true),
    ("158.118.67.158", "158.118.100.138/19", false),
    ("66.25.10.250", "66.25.10.36/23", true),
    ("122.182.73.217", "122.182.75.9/23", false),
    ("59.175.251.110", "59.175.251.97/27", true),
    ("193.88.58.31", "193.88.58.61/27", false),
    ("153.245.236.241", "153.245.236.241/30", true),
    ("63.134.24.44", "63.134.24.43/30", false),
    ("39.220.235.22", "39.220.235.22/31", true),
    ("213.74.109.96", "213.74.109.98/31", false),
    ("232.28.148.86", "232.28.148.86/32", true),
    ("136.182.61.30", "136.182.61.31/32", false),
    ("623d:5ea:33dc:8d26:bbc5:da26:74fd:7f56", "d6e2:1a60:ddb7:6913:e4f:2013:ef23:fd54/0", true),
    ("461b:fe11:9860:b1ea:12c:4110:df8:f8d5", "27be:5bfb:d47e:319b:ace1:b7fd:80f9:fb7e/1", true),
    ("d8db:74f1:dab7:d385:7e13:a380:be56:b174", "1746:97c8:34f3:e5d5:b6f9:5730:5218:eba3/1", false),
    ("eaea:4241:cd78:f99e:ea15:c85a:a6b6:6280", "ea45:44fb:aaed:cdc3:eaa8:1846:f479:1936/7", true),
    ("6d33:3c29:bb5a:490b:9dde:aa6a:1945:930a", "6e56:87bd:c3a8:9620:24cb:8c95:2c56:ec49/7", false),
    ("b98f:4e8d:490d:10c:b53f:f9d6:8284:2442", "b98f:4e8d:27fb:8326:d2bc:b5d8:5329:bf7/29", true),
    ("eb83:3b70:cc52:f4dd:e30c:f01f:7c1e:a826", "eb83:3b7e:94ad:e7ef:29fc:d1ef:829f:de62/29", false),
    ("6ed2:a15b:ef9c:81de:98bc:9cbf:587f:cc55", "6ed2:a15b:ef9c:1e09:ef30:6254:428c:36cd/48", true),
    ("8870:e7ee:3e9d:3e91:42dd:23e7:122b:5859", "8870:e7ee:3e9c:9587:98b5:e280:b833:b03d/48", false),
    ("a2db:cd8:f6c1:c78c:c434:d8e2:345f:ac05", "a2db:cd8:f6c1:c78a:58d5:e66f:37fc:ae7d/61", true),
    ("354f:15d1:e89a:24cc:5d01:b156:f11a:c91f", "354f:15d1:e89a:24c5:41e6:e7af:8af6:5de4/61", false),
    ("af96:7536:f8f6:30d5:4894:2ca0:e2a6:3727", "af96:7536:f8f6:30d5:1708:1cc6:823e:dc4a/65", true),
    ("c18d:c138:77e4:7882:2e3:d6a5:cac:168", "c18d:c138:77e4:7882:a16b:fe3f:32df:9486/65", false),
    ("3f44:d819:901f:bc1e:84e5:a24c:8cb3:1036", "3f44:d819:901f:bc1e:84e5:a24c:8cb3:52cc/113", true),
    ("7d47:6fb7:3685:8277:9bca:38e6:3d27:66e3", "7d47:6fb7:3685:8277:9bca:38e6:3d27:8dcf/113", false),
    ("83bb:7c36:1120:48c5:6107:abaf:7038:fdf", "83bb:7c36:1120:48c5:6107:abaf:7038:fdf/127", true),
    ("3021:5ddc:1bb6:8a9f:caef:2513:9489:7b55", "3021:5ddc:1bb6:8a9f:caef:2513:9489:7b56/127", false),
    ("d043:a7fd:311:a054:bdc2:fe6f:4bc5:8375", "d043:a7fd:311:a054:bdc2:fe6f:4bc5:8375/128", true),
    ("6437:8d7a:7476:da03:f287:eb3f:7424:856c", "6437:8d7a:7476:da03:f287:eb3f:7424:856d/128", false),
];

/// Besides this table, 1,200,000 random pairs, 90,750 overlapping pairs of
/// networks and 5,766 prefixes and masks were compared with Python (see the notes).
#[test]
fn same_as_python() {
    for &(a, n, want) in PYTHON {
        assert_eq!(inside(a, n), want, "{a} in {n}");
    }
}

/// RFC 1918 section 3 gives the blocks as first and last address.
#[test]
fn rfc_1918_blocks() {
    for (block, first, last, before, after) in [
        ("10/8 prefix", "10.0.0.0", "10.255.255.255", "9.255.255.255", "11.0.0.0"),
        ("172.16/12 prefix", "172.16.0.0", "172.31.255.255", "172.15.255.255", "172.32.0.0"),
        ("192.168/16 prefix", "192.168.0.0", "192.168.255.255", "192.167.255.255", "192.169.0.0"),
    ] {
        let p = block.split(['/', ' ']).nth(1).unwrap();
        let o = run(&[first, last, before, after].join("\n"), &format!("{first}/{p}"));
        let got: Vec<_> = o.addresses.iter().map(|a| a.inside.unwrap()).collect();
        assert_eq!(got, [true, true, false, false], "{block}");
        assert_eq!(o.networks[0].last.as_deref(), Some(last));
        assert_eq!(o.unmatched, [before, after]);
    }
}

/// RFC 4632 section 3.1 (172.16.0.0 with 255.255.0.0 is /16) and its example of
/// a provider: 10.24.0.0 to 10.31.255.255 is 10.24.0.0/13, with the mask 255.248.0.0.
#[test]
fn rfc_4632_masks() {
    assert_eq!(net("172.16.0.0 255.255.0.0"), "172.16.0.0/16");
    assert_eq!(net("10.24.0.0/255.248.0.0"), "10.24.0.0/13");
    assert_eq!(net("10.24.12.0 netmask 255.255.252.0"), "10.24.12.0/22");
    let o = run("10.31.255.255", "10.24.0.0-10.31.255.255\n10.24.0.0/13");
    assert_eq!((o.networks[0].prefix, o.addresses[0].match_count, o.overlaps[0].relation), (Some(13), 2, "same"));
}

/// RFC 4291 sections 2.2 and 2.5.5.2: ::FFFF:129.144.52.38 holds the IPv4 address 129.144.52.38.
#[test]
fn rfc_4291_mapped() {
    let n = "129.144.0.0/16 v4\n::ffff:0:0/96 mapped\n::/0";
    let o = run("::FFFF:129.144.52.38", n);
    assert_eq!(matches(&o), ["129.144.0.0/16", "::ffff:0.0.0.0/96", "::/0"]);
    assert!(o.addresses[0].notes[0].contains("is the IPv4 address 129.144.52.38 in IPv6 form, so it was also tested"));
    let o = calculate("::FFFF:129.144.52.38", n, false).unwrap();
    assert_eq!(matches(&o), ["::ffff:0.0.0.0/96", "::/0"]);
    assert!(o.addresses[0].notes[0].contains("match_mapped is off"));
    // The other way round there is no match, but a note.
    let o = run("129.144.52.38", "::ffff:129.144.0.0/112\n::/0");
    assert_eq!(o.addresses[0].inside, Some(false));
    assert!(o.networks[0].notes[0].contains("those write 129.144.0.0/16"));
    assert!(net_note("::ffff:10.0.0.1-::ffff:10.0.0.3").contains("those write 10.0.0.1-10.0.0.3"));
}

/// The sure values of the assignment, each also true in Python.
#[test]
fn known_answers() {
    assert!(inside("192.168.1.130", "192.168.1.128/26"));
    assert!(!inside("192.168.1.130", "192.168.1.0/25"));
    assert!(inside("10.255.255.255", "10.0.0.0/8"));
    assert!(!inside("172.32.0.1", "172.16.0.0/12"));
    assert!(inside("2001:db8::1", "2001:db8::/32"));
    assert!(inside("8.8.8.8", "0.0.0.0/0"));
    assert!(!inside("2001:db8::1", "0.0.0.0/0"));
    assert!(!inside("8.8.8.8", "::/0"));
    // Network and broadcast address, /31, /32, /127, /128.
    for (a, n) in [("192.168.1.128", "192.168.1.128/26"), ("192.168.1.191", "192.168.1.128/26"), ("10.0.0.1", "10.0.0.0/31"), ("10.0.0.1", "10.0.0.1/32"), ("::1", "::/127"), ("::1", "::1/128")] {
        assert!(inside(a, n), "{a} in {n}");
    }
    assert!(!inside("10.0.0.2", "10.0.0.0/31") && !inside("10.0.0.2", "10.0.0.1/32") && !inside("::2", "::/127"));
}

// ------------------------------------------------------------- results -----

#[test]
fn most_specific_and_counts() {
    let o = run("10.1.2.3\n10.9.9.9\n8.8.8.8", "10.0.0.0/8 company\n10.1.2.0/24 lab\n10.1.0.0-10.1.255.255 site\n192.0.2.0/24");
    let m = o.addresses[0].most_specific.as_ref().unwrap();
    assert_eq!((m.network.as_str(), m.label.as_deref(), m.line), ("10.1.2.0/24", Some("lab"), 2));
    assert_eq!(matches(&o), ["10.1.2.0/24", "10.1.0.0-10.1.255.255", "10.0.0.0/8"]);
    assert_eq!(o.networks.iter().map(|n| n.matched_addresses.unwrap()).collect::<Vec<_>>(), [2, 1, 1, 0]);
    assert_eq!(o.networks[2].prefix, Some(16));
    assert_eq!((o.inside_count, o.outside_count, &o.unmatched[..]), (2, 1, &["8.8.8.8".to_string()][..]));
    assert_eq!(o.text, "2 of 3 addresses are inside a listed network, 1 is in none.");
}

#[test]
fn overlaps_by_kind() {
    let o = run("10.0.0.1", "10.0.0.0/8 a\n10.1.0.0/16 b\n10.0.0.0-10.255.255.255 c\n10.255.0.0-11.0.0.5\n2001:db8::/32");
    let got: Vec<_> = o.overlaps.iter().map(|x| (x.network.line, x.relation, x.other.line)).collect();
    // Sorted by start; lines 1 and 3 are the same addresses.
    assert_eq!(got, [(3, "same", 1), (2, "inside", 1), (4, "partial", 1), (2, "inside", 3), (4, "partial", 3)]);
    assert_eq!(o.overlap_count, 5);
    // Neighbours do not overlap.
    assert_eq!(run("10.0.0.1", "10.0.0.0/25\n10.0.0.128/25").overlap_count, 0);
}

#[test]
fn equal_networks() {
    let o = run("10.0.0.1", "10.0.0.0/8 b\n10.0.0.0/8 a");
    assert_eq!(o.addresses[0].most_specific.as_ref().unwrap().label.as_deref(), Some("b"));
    assert!(o.addresses[0].notes[0].contains("same size"));
    assert!(run("10.0.0.1", "10.0.0.0/8\n10.0.0.0/8").addresses[0].notes.is_empty());
}

#[test]
fn a_wrong_entry_does_not_hide_the_rest() {
    let o = run("10.0.0.1\n10.0.0.300\n8.8.8.8", "10.0.0.0/8\n8.8.8.0/33");
    assert_eq!((o.inside_count, o.outside_count, o.invalid_address_count, o.invalid_network_count), (1, 1, 1, 1));
    assert_eq!(o.text, "1 of 2 addresses is inside a listed network, 1 is in none. 1 address could not be read. 1 network could not be read and was not tested.");
    assert!(o.addresses[1].inside.is_none() && o.addresses[1].error.as_ref().unwrap().contains("300) is above 255"));
    assert!(o.networks[1].error.as_ref().unwrap().contains("/33 is too long for IPv4"));
}

#[test]
fn summaries() {
    let text = |a, n| run(a, n).text;
    assert_eq!(text("10.0.0.1", "10.0.0.0/8 office"), "10.0.0.1 is inside 10.0.0.0/8 (office).");
    assert_eq!(text("10.0.0.1", "10.0.0.0/8\n10.0.0.0/9"), "10.0.0.1 is inside 10.0.0.0/9. That is the most specific of 2 matching networks.");
    assert_eq!(text("11.0.0.1", "10.0.0.0/8 office"), "11.0.0.1 is not inside 10.0.0.0/8 (office).");
    assert_eq!(text("11.0.0.1", "10.0.0.0/8\n12.0.0.0/8"), "11.0.0.1 is in none of the 2 networks.");
    assert_eq!(text("11.0.0.1\n12.0.0.1", "10.0.0.0/8"), "Neither of the 2 addresses is inside a listed network.");
    assert_eq!(text("10.0.0.1\n10.0.0.2", "10.0.0.0/8"), "Both addresses are inside a listed network.");
    assert_eq!(text("10.0.0.1\nx", "10.0.0.0/8"), "The one readable address is inside a listed network. 1 address could not be read.");
}

#[test]
fn general_notes() {
    let notes = |a, n| run(a, n).notes.join(" ");
    assert!(notes("10.0.0.1\n10.0.0.1", "10.0.0.0/8").contains("1 address repeats one"));
    assert!(notes("2001:db8::1\n2001:0DB8:0::1\n::2", "::/0").contains("1 address repeats"));
    let s = notes("10.0.0.1\n::1", "0.0.0.0/0");
    assert!(s.contains("no readable IPv6 network, so 1 IPv6 address had") && s.contains("add ::/0"), "{s}");
    assert_eq!(notes("10.0.0.1\n::1", "0.0.0.0/0\n::/0"), "");
    // A mapped address has the IPv4 networks to match.
    assert_eq!(notes("::ffff:10.0.0.1", "10.0.0.0/8"), "");
    assert!(notes("# mine\n10.0.0.1", "; drop\n// x\n10.0.0.0/8").contains("2 comment lines in networks"));
}

#[test]
fn report_text() {
    let o = run("192.168.1.130\n8.8.8.8", "192.168.1.130/26 lan\n192.168.0.0/16");
    assert_eq!(
        o.report(),
        "1 of 2 addresses is inside a listed network, 1 is in none.\n\n\
         Addresses\n192.168.1.130: inside 192.168.1.128/26 (lan)\n   also inside 192.168.0.0/16\n8.8.8.8: in no listed network\n\n\
         In no listed network (1)\n8.8.8.8\n\n\
         Networks\n192.168.1.128/26 (lan): 1 address\n   192.168.1.130/26 has host bits set. Used the network that contains it, 192.168.1.128/26.\n192.168.0.0/16: 1 address\n\n\
         Networks that overlap (1)\n192.168.1.128/26 (lan) is inside 192.168.0.0/16"
    );
}

// -------------------------------------------------------- reading input ----

/// Inputs that a person can mean in two ways: refused, or read with a note.
#[test]
fn two_readings_in_addresses() {
    assert!(addr_err("010.1.1.1").contains("octal (8), others as decimal (10)"));
    assert!(addr_err("10.0.0.08").contains("Write it as 8"));
    assert!(addr_note("2001:db8::1:443").contains("For port 443 write [2001:db8::1]:443"));
    assert_eq!(addr_note("2001:db8::443"), "");
    assert!(addr_note("10.0.0.5/24").contains("Tested only the address 10.0.0.5"));
    assert!(addr_err("10.0.0.0/24").contains("whole network, not one address"));
    assert!(addr_err("10.0.0.5 255.255.255.0").contains("can be a netmask or an address"));
    assert!(addr_note("::192.0.2.1").contains("::ffff:192.0.2.1"));
    assert!(addr_err("3232235777").contains("would be 192.168.1.1"));
    assert!(addr_err("10.0.0.1-10.0.0.9").contains("range"));
    assert!(addr_err("10.0.0.1 - 10.0.0.9").contains("range"));
    assert!(addr_err("127.1").contains("this has 2"));
    assert!(addr_err("2001:db8::1:").contains("may be missing"));
}

#[test]
fn two_readings_in_networks() {
    assert!(net_note("10.0.0.5-20").contains("the range 10.0.0.5-10.0.0.20. For a prefix length write 10.0.0.5/20"));
    assert!(net_note("10.0.0.5-40").ends_with("10.0.0.40."));
    assert!(net_note("10.0.0.0").contains("single address 10.0.0.0/32"));
    assert!(net_err("10.0.0.0 8").contains("write 10.0.0.0/8"));
    assert!(net_err("10.0.0.0, 8").contains("write 10.0.0.0/8"));
    assert!(net_err("10.0.0.0,10.0.0.255").contains("Write 10.0.0.0-10.0.0.255 for the range"));
    assert!(net_err("10.0.0.9 10.0.0.1").contains("own line"));
    assert!(net_err("10.0.0.0,255.0.0.0").contains("write 10.0.0.0/255.0.0.0"));
    assert!(net_err("10.0.0.1 0.0.0.0").contains("as a wildcard mask it is /32"));
    assert!(net_err("0.0.0.0 255.255.255.255").contains("as a wildcard mask it is /0"));
    assert_eq!(net("0.0.0.0 0.0.0.0"), "0.0.0.0/0");
    assert!(net_note("10.0.0.0 0.0.0.255").contains("wildcard mask, which is /24"));
    assert!(net_err("10/8").contains("10.0.0.0/8"));
    assert!(net_err("172.16/12").contains("172.16.0.0/12"));
    assert!(net_err("10.1.*").contains("10.1.0.0/16"));
    assert!(net_err("10.0.0.0/8 office 10.1.0.0/16 lab").contains("one network per line"));
    assert!(net_note("10.0.0.0/8 gateway 10.0.0.1").contains("part of the label"));
    assert!(net_note("10.0.0.0/8 10/8").contains("part of the label"));
}

#[test]
fn labels() {
    let one = |n: &str, l: &str| vec![(n.to_string(), Some(l.to_string()))];
    for text in ["10.0.0.0/8 office", "10.0.0.0/8\toffice", "10.0.0.0/8, office", "\"10.0.0.0/8\",\"office\"", "10.0.0.0/8 - office", "10.0.0.0/8 # office", "10.0.0.0/8: office", "10.0.0.0 / 8 office", "10.0.0.0 255.0.0.0 office", "\u{feff}10.0.0.0/8 office\r"] {
        assert_eq!(nets(text).unwrap(), one("10.0.0.0/8", "office"), "{text}");
    }
    assert_eq!(nets("10.0.0.5 – 10.0.0.20 Drucker für Zürich").unwrap(), one("10.0.0.5-10.0.0.20", "Drucker für Zürich"));
    assert_eq!(nets("10.0.0.5 to 10.0.0.20 x").unwrap(), one("10.0.0.5-10.0.0.20", "x"));
    assert_eq!(nets("1.10.16.0/20 ; SBL256894").unwrap(), one("1.10.16.0/20", "SBL256894"));
    assert_eq!(nets("10.0.0.0/8 a, b").unwrap(), one("10.0.0.0/8", "a, b"));
    assert_eq!(nets("10.0.0.0/8 a, 11.0.0.0/8 b").unwrap().len(), 2);
    assert_eq!(nets("10.0.0.0/8 11.0.0.0/8").unwrap().len(), 2);
    assert!(net_err("office 10.0.0.0/8").contains("text before the network"));
    let long = nets(&format!("10.0.0.0/8 {}", "é".repeat(200))).unwrap();
    assert_eq!(long[0].1.as_ref().unwrap().chars().count(), MAX_LABEL + 1);
}

#[test]
fn attachments_are_named() {
    for (text, want, note) in [
        ("1.2.3.4:80", "1.2.3.4", "port 80"),
        ("[::1]:443", "::1", "port 443"),
        ("[::1]", "::1", "brackets"),
        ("fe80::1%eth0", "fe80::1", "%eth0"),
        ("10[.]0[.]0[.]1", "10.0.0.1", "10[.]0[.]0[.]1"),
        ("10.0.0.1 web server", "10.0.0.1", "\"web server\""),
        ("10.0.0.1, 日本", "10.0.0.1", "\"日本\""),
    ] {
        let o = run(text, "0.0.0.0/0\n::/0");
        assert_eq!(o.addresses[0].address.as_deref(), Some(want), "{text}");
        assert!(o.addresses[0].notes[0].contains(note), "{text}");
    }
    let o = run("10.0.0.1, 10.0.0.2 10.0.0.3;10.0.0.4\n\n\"10.0.0.5\",", "10.0.0.0/8");
    assert_eq!(o.inside_count, 5);
    assert_eq!(o.addresses[4].line, 3);
}

#[test]
fn mistakes() {
    for (text, part) in [
        ("example.com", "Names are not looked up"), ("é", "not an IP address"), ("10.0.0.300", "above 255"), ("1.2.3.4:99999", "not a port"),
        ("10.0.0.1%eth0", "only possible on an IPv6"), ("[::1", "not closed"), ("1::2::3", "only once"), ("1:2:3", "this has 3"), ("g::1", "hexadecimal"),
        ("12345::1", "more than 4"), ("1:2:3:4:5:6:7:8:443", "[address]:port"), ("web 10.0.0.1", "text before"), ("::ffff:1.2.3.256", "above 255"), ("١.1.1.1", "not a digit"),
    ] {
        assert!(addr_err(text).contains(part), "{text}: {}", addr_err(text));
    }
    for (text, part) in [
        ("10.0.0.0/33", "/33 is too long for IPv4"), ("2001:db8::/129", "/129 is too long for IPv6"), ("10.0.0.0/-1", "not a prefix"), ("10.0.0.0/", "missing"),
        ("10.0.0.0/08", "leading zero"), ("10.0.0.0/255.0.255.0", "not contiguous"), ("10.0.0.0 255.0.255.0", "not contiguous"), ("10.0.0.20-10.0.0.5", "Did you mean 10.0.0.5-10.0.0.20"),
        ("10.0.0.1-::1", "one IP version"), ("10.0.0.0/24-10.0.1.0/24", "without a prefix"), ("10.0.0.0-300", "0 to 255"), ("2001:db8::1-5", "in full"), ("2001:db8::/ffff::", "IPv6 networks have a prefix"),
    ] {
        assert!(net_err(text).contains(part), "{text}: {}", net_err(text));
    }
    assert!(calculate("", "10.0.0.0/8", true).unwrap_err().contains("No address"));
    assert!(calculate("10.0.0.1", " \n,", true).unwrap_err().contains("No network"));
}

// -------------------------------------------------------------- limits -----

#[test]
fn limits() {
    let many = |k: usize| (0..k).map(|i| format!("10.0.{}.{}", i / 256, i % 256)).collect::<Vec<_>>().join("\n");
    let nets = |k: usize| vec!["10.0.0.0/8"; k].join("\n");
    assert!(calculate(&many(MAX_ADDRESSES + 1), "10.0.0.0/8", true).unwrap_err().contains("more entries than the limit of 5000"));
    assert!(calculate("10.0.0.1", &nets(MAX_NETWORKS + 1), true).unwrap_err().contains("more entries than the limit of 2000"));
    assert!(calculate(&"1".repeat(MAX_BYTES + 1), "10.0.0.0/8", true).unwrap_err().contains("500001 bytes"));
    let o = run(&many(MAX_ADDRESSES), &nets(MAX_NETWORKS));
    assert!(o.addresses.iter().all(|a| a.match_count == 2000 && a.matches.len() == MAX_LISTED / MAX_ADDRESSES));
    assert_eq!((o.overlap_count, o.overlaps.len()), (1_999_000, MAX_OVERLAPS));
    let notes = o.notes.join(" ");
    assert!(notes.contains("10000000 matches in total, so at most the 5 most") && notes.contains("the first 500 are listed"), "{notes}");
    assert!(o.report().contains("and 1995 more"));
}

#[test]
fn a_typing_error_behind_a_comma_is_an_error() {
    for bad in ["1O.0.0.9", "2001:db8::1g", "::g", "10.0.0.l"] {
        let o = run(&format!("10.0.0.7, {bad}"), "10.0.0.0/8");
        assert_eq!((o.addresses.len(), o.invalid_address_count), (2, 1), "{bad}");
        assert!(o.addresses[1].error.is_some(), "{bad}");
    }
    for remark in ["web server", "std::string", "v1.2", "1700000000", "example.com", "12:30:45", "www.a.example.com"] {
        let o = run(&format!("10.0.0.7, {remark}"), "10.0.0.0/8");
        assert_eq!((o.addresses.len(), o.invalid_address_count), (1, 0), "{remark}");
    }
}
