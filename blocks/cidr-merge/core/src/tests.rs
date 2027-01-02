use super::*;

fn run(networks: &str) -> Outcome {
    calculate(networks, "", "cidr", false).unwrap()
}
fn list(networks: &str) -> Vec<String> {
    run(networks).list
}
fn minus(networks: &str, subtract: &str) -> Vec<String> {
    calculate(networks, subtract, "cidr", false).unwrap().list
}
/// The reason why the line after a valid one is refused.
fn refused(line: &str) -> String {
    let o = run(&format!("203.0.113.9\n{line}"));
    assert_eq!((o.list, o.invalid_count), (vec!["203.0.113.9/32".to_string()], 1), "{line}");
    o.invalid[0].message.clone()
}
/// The list and the remarks on how it was read.
fn reading(line: &str) -> (String, String) {
    let o = run(line);
    assert_eq!(o.invalid_count, 0, "{line}: {:?}", o.invalid);
    (o.list.join(" "), o.readings.iter().map(|r| r.message.clone()).collect::<Vec<_>>().join(" | "))
}

// ------------------------------------------------------ known answers ---
// Expected values: Python 3 ipaddress (collapse_addresses, summarize_address_range,
// address_exclude). The same module agreed on 100,000 random lists, see the notes.

#[test]
fn python_merges() {
    assert_eq!(list("192.168.0.0/24\n192.168.1.0/24"), ["192.168.0.0/23"]);
    assert_eq!(list("192.168.1.0/24\n192.168.2.0/24"), ["192.168.1.0/24", "192.168.2.0/24"]);
    assert_eq!(list("10.0.0.0/24\n10.0.1.0/24\n10.0.2.0/24\n10.0.1.128/25"), ["10.0.0.0/23", "10.0.2.0/24"]);
    assert_eq!(list("2001:db8::/33\n2001:db8:8000::/33"), ["2001:db8::/32"]);
    assert_eq!(list("8000::/1\n::/1"), ["::/0"]);
}

#[test]
fn python_ranges() {
    assert_eq!(list("10.0.0.5-10.0.0.20"), ["10.0.0.5/32", "10.0.0.6/31", "10.0.0.8/29", "10.0.0.16/30", "10.0.0.20/32"]);
    assert_eq!(list("255.255.255.250-255.255.255.255"), ["255.255.255.250/31", "255.255.255.252/30"]);
    let almost_all = list("0.0.0.0-255.255.255.254");
    assert_eq!((almost_all.len(), &almost_all[29..]), (32, &["255.255.255.248/30".to_string(), "255.255.255.252/31".into(), "255.255.255.254/32".into()][..]));
    assert_eq!(list("2001:db8::1-2001:db8::ffff").len(), 16);
    // The most blocks that one range can need.
    assert_eq!(list("::1-ffff:ffff:ffff:ffff:ffff:ffff:ffff:fffe").len(), 254);
}

#[test]
fn python_subtract() {
    let rest = ["10.0.0.0/16", "10.2.0.0/15", "10.4.0.0/14", "10.8.0.0/13", "10.16.0.0/12", "10.32.0.0/11", "10.64.0.0/10", "10.128.0.0/9"];
    assert_eq!(minus("10.0.0.0/8", "10.1.0.0/16"), rest);
    assert_eq!(minus("2001:db8::/126", "2001:db8::1"), ["2001:db8::/128", "2001:db8::2/127"]);
    // Everything except the private networks.
    let public = "0.0.0.0/5 8.0.0.0/7 11.0.0.0/8 12.0.0.0/6 16.0.0.0/4 32.0.0.0/3 64.0.0.0/2 128.0.0.0/3 160.0.0.0/5 168.0.0.0/6 172.0.0.0/12 172.32.0.0/11 172.64.0.0/10 172.128.0.0/9 173.0.0.0/8 174.0.0.0/7 176.0.0.0/4 192.0.0.0/9 192.128.0.0/11 192.160.0.0/13 192.169.0.0/16 192.170.0.0/15 192.172.0.0/14 192.176.0.0/12 192.192.0.0/10 193.0.0.0/8 194.0.0.0/7 196.0.0.0/6 200.0.0.0/5 208.0.0.0/4 224.0.0.0/3";
    assert_eq!(minus("0.0.0.0/0", "10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16").join(" "), public);
}

#[test]
fn python_counts() {
    // num_addresses of the blocks above, and of ::/0.
    let o = calculate("10.0.0.0/8", "10.1.0.0/16", "cidr", false).unwrap();
    assert_eq!((o.block_count, o.ipv4_addresses, o.removed_ipv4_addresses), (8, 16_711_680, 65_536));
    let o = run("::/0");
    assert_eq!((o.ipv6_addresses.as_str(), o.ipv4_addresses), ("340282366920938463463374607431768211456", 0));
    assert!(o.text.contains("(2^128) IPv6 addresses"), "{}", o.text);
}

// ------------------------------------------------------------- results ---

#[test]
fn families_stay_apart() {
    assert_eq!(list("::ffff:10.0.0.0/104\n11.0.0.0/8\n10.0.0.0/8"), ["10.0.0.0/7", "::ffff:10.0.0.0/104"]);
    assert_eq!(list("255.255.255.255\n::"), ["255.255.255.255/32", "::/128"]);
    assert_eq!(minus("0.0.0.0/0", "::/0"), ["0.0.0.0/0"]);
}

#[test]
fn nothing_left() {
    let o = calculate("10.0.0.0/24", "0.0.0.0/0", "cidr", true).unwrap();
    assert!(o.list.is_empty() && o.supernets.is_empty());
    assert_eq!(o.text, "1 entry minus 1 entry: nothing is left. Taken away: 256 IPv4 addresses.");
    assert!(calculate("::/0", "::/0", "addresses", false).unwrap().list.is_empty());
}

#[test]
fn formats() {
    let f = |format: &str| calculate("10.0.0.0/23\n10.0.2.0/30\n2001:db8::/127\n2001:db8::9", "10.0.0.0-10.0.1.255, 10.0.2.0", format, false).unwrap().list;
    assert_eq!(f("range"), ["10.0.2.1-10.0.2.3", "2001:db8::-2001:db8::1", "2001:db8::9"]);
    assert_eq!(f("netmask"), ["10.0.2.1 255.255.255.255", "10.0.2.2 255.255.255.254", "2001:db8::/127", "2001:db8::9/128"]);
    assert_eq!(f("addresses"), ["10.0.2.1", "10.0.2.2", "10.0.2.3", "2001:db8::", "2001:db8::1", "2001:db8::9"]);
    assert_eq!(f(" CIDR "), f(""));
    assert_eq!(calculate("0.0.0.0/0", "", "netmask", false).unwrap().list, ["0.0.0.0 0.0.0.0"]);
    assert!(calculate("10.0.0.0/8", "", "json", false).unwrap_err().contains("cidr, range, netmask, addresses"));
}

#[test]
fn every_result_can_be_read_again() {
    for format in FORMATS {
        let o = calculate("10.0.0.3-10.0.0.77\n2001:db8::3-2001:db8::4d", "10.0.0.9", format, false).unwrap();
        let again = calculate(&o.list.join("\n"), "", "cidr", false).unwrap();
        assert_eq!((again.ipv4_addresses, again.ipv6_addresses.as_str(), again.block_count), (74, "75", o.block_count), "{format}");
    }
}

#[test]
fn overlaps_are_named() {
    let o = run("10.0.0.0/24\n10.0.0.128/25\n10.0.0.0-10.0.0.255\n10.0.0.200-10.0.1.9\n10.0.1.10");
    assert_eq!((o.duplicate_count, o.inside_count, o.partial_count), (1, 1, 1));
    let rows: Vec<_> = o.overlaps.iter().map(|x| (x.line, x.relation, x.other_line)).collect();
    assert_eq!(rows, [(2, "inside", 1), (3, "duplicate", 1), (4, "partial", 1)]);
}

#[test]
fn supernet_is_separate() {
    let o = calculate("192.168.1.0/24\n192.168.2.0/24\n2001:db8::1", "", "cidr", true).unwrap();
    assert_eq!(o.list, ["192.168.1.0/24", "192.168.2.0/24", "2001:db8::1/128"]);
    let rows: Vec<_> = o.supernets.iter().map(|s| (s.version, s.block.as_str(), s.extra_addresses.as_str())).collect();
    // Python: 192.168.0.0/22 has 1024 addresses, 512 of them are given.
    assert_eq!(rows, [("IPv4", "192.168.0.0/22", "512"), ("IPv6", "2001:db8::1/128", "0")]);
    assert!(o.details().contains("192.168.0.0/22: also covers 512 addresses that are not in the result"));
}

#[test]
fn notes_on_the_whole() {
    let note = |a: &str, b: &str| calculate(a, b, "cidr", false).unwrap().notes.join(" | ");
    assert_eq!(note("10.0.0.0/8\n0.0.0.0/0\n::1", ""), "0.0.0.0/0 on line 2 of networks covers every IPv4 address and no IPv6 address, so the other IPv4 entry changes nothing.");
    assert_eq!(note("10.0.0.0/8", "11.0.0.0/8 x"), "Left out the other text on 1 line of subtract: line 1, \"x\". | 11.0.0.0/8 on line 1 of subtract is not in networks, so it took nothing away.");
    assert!(note("allow 10.0.0.0/8\ndeny 10.1.0.0/16", "").contains("move them to subtract"));
    assert!(calculate("10.0.0.0/24", "10.0.0.300\n10.0.0.1", "cidr", false).unwrap().text.ends_with("1 entry of subtract could not be read and was not taken away."));
}

// ------------------------------------------------------------- reading ---

#[test]
fn forms_of_one_network() {
    for text in [
        "10.0.0.0/8", "10.0.0.0 / 8", "10.0.0.0/ 8", "10.0.0.0 /8", "10.0.0.0 255.0.0.0", "10.0.0.0/255.0.0.0", "10.0.0.0 0.255.255.255", "10.0.0.0 netmask 255.0.0.0", "10.0.0.0 mask 8",
        "10.0.0.0-10.255.255.255", "10.0.0.0 - 10.255.255.255", "10.0.0.0 – 10.255.255.255", "10.0.0.0- 10.255.255.255", "10.0.0.0 -10.255.255.255", "10.0.0.0 to 10.255.255.255", "10.*.*.*",
        "- 10.0.0.0/8", "* 10.0.0.0/8", "1. 10.0.0.0/8", "  \"10.0.0.0/8\",", "[10.0.0.0/8]", "10.0.0.0/8 office", "office,10.0.0.0/8,HQ", "10.0.0.0/8 # not 11.0.0.0/8", "10.0.0.0/8; lab", "\u{feff}10.0.0.0/8\r\n",
        "deny from 10.0.0.0/8", "allow 10.0.0.0/8;", "iptables -A INPUT -s 10.0.0.0/8 -j DROP", "access-list 10 permit 10.0.0.0 0.255.255.255", "src=10.0.0.0/8", "ip4:10.0.0.0/8",
        "10.0.0.0/8 via 192.168.1.1 dev eth0 src 192.168.1.5", "ip route 10.0.0.0 255.0.0.0 192.168.1.1 200", "route add -net 10.0.0.0 netmask 255.0.0.0 gw 192.168.1.1", "O 10.0.0.0/8 [110/20] via 10.0.0.2, 00:12:34, Gi0/1",
        "{\"ip_prefix\": \"10.0.0.0/8\", \"region\": \"eu-west-1\"}", "inetnum: 10.0.0.0 - 10.255.255.255",
    ] {
        assert_eq!(reading(text).0, "10.0.0.0/8", "{text}");
    }
}

#[test]
fn several_on_a_line() {
    for text in ["10.0.0.0/8, 192.0.2.0/24", "10.0.0.0/8 192.0.2.0/24", "[\"10.0.0.0/8\",\"192.0.2.0/24\"]", "Deny from 10.0.0.0/8 192.0.2.0/24", "AllowedIPs = 10.0.0.0/8, 192.0.2.0/24", "ip saddr { 10.0.0.0/8, 192.0.2.0/24 } drop", "v=spf1 ip4:10.0.0.0/8 ip4:192.0.2.0/24 ~all", "10.0.0.0/8 and 192.0.2.0/24", "10.0.0.0/8\\n192.0.2.0/24"] {
        assert_eq!(reading(text).0, "10.0.0.0/8 192.0.2.0/24", "{text}");
    }
    // One wrong entry does not take the others with it.
    let o = run("10.0.0.0/8, 192.0.2.0/33, 192.0.3.0/24");
    assert_eq!((o.list.join(" ").as_str(), o.invalid_count), ("10.0.0.0/8 192.0.3.0/24", 1));
}

/// Input that can be meant in two ways and is read in one, with a remark.
#[test]
fn two_meanings_read_with_a_remark() {
    for (text, want, remark) in [
        ("10.0.0.5/24", "10.0.0.0/24", "has host bits set"),
        ("10.0.0.0-7", "10.0.0.0/29", "If 7 is a prefix length, write 10.0.0.0/7"),
        ("10.0.0.0 - 7", "10.0.0.0/29", "was read as the range 10.0.0.0-10.0.0.7"),
        ("10.0.0.0", "10.0.0.0/32", "For a network add its prefix length"),
        ("255.255.255.0", "255.255.255.0/32", "If it is the netmask of the line above"),
        ("10.0.0.1 and 10.0.0.5", "10.0.0.1/32 10.0.0.5/32", "For all addresses between them write 10.0.0.1-10.0.0.5"),
        ("10.0.0.0,255.0.0.0", "10.0.0.0/8", "was read as the netmask"),
        ("10.0.0.0 0.0.0.255", "10.0.0.0/24", "was read as a wildcard mask"),
        ("224.0.0.0 240.0.0.0", "224.0.0.0/4", "was read as its mask, which is /4"),
        ("0.0.0.0 0.0.0.0", "0.0.0.0/0", "For the one address write 0.0.0.0/32"),
        ("10.0.0.0/8 192.168.1.1", "10.0.0.0/8 192.168.1.1/32", "If it is the next hop"),
        ("10.0.0.1:22", "10.0.0.1/32", "The port 22 was left out"),
        ("::ffff:10.0.0.0/104", "::ffff:10.0.0.0/104", "for IPv4 write 10.0.0.0/8"),
    ] {
        let (got, remarks) = reading(text);
        assert_eq!(got, want, "{text}");
        assert!(remarks.contains(remark), "{text}: {remarks}");
    }
}

/// Input that can be meant in two ways and is refused, with advice.
#[test]
fn two_meanings_refused() {
    for (text, reason) in [
        ("010.0.0.1", "octal"),
        ("10/8", "such as 10.0.0.0/8"),
        ("10.0.0.0 24", "write 10.0.0.0/24"),
        ("10.0.0.0,24", "write 10.0.0.0/24"),
        ("10.0.0.0, 10.0.0.255", "write 10.0.0.0/24 or 10.0.0.0-10.0.0.255"),
        ("10.0.0.0,0.0.0.255", "can be a mask or an address"),
        ("130.0.0.1 192.0.0.0", "can be a mask or an address"),
        ("10.0.0.1 0.0.0.0", "as a wildcard mask"),
        ("-10.0.0.0/8", "list mark or a minus"),
        ("!10.0.0.0/8", "Put 10.0.0.0/8 in subtract"),
        ("10.0.0.0/8 - 10.1.0.0/16", "put it in subtract"),
        ("10.0.0.0/8 except 10.1.0.0/16", "in subtract"),
        ("-A INPUT ! -s 10.0.0.0/8 -j DROP", "in subtract"),
        ("10.0.0.5 - 20 printers", "write 10.0.0.5-20"),
        ("2001:db8::1-5", "in full"),
        ("permit ip 10.0.0.0 0.255.255.255 192.168.0.0 0.0.255.255", "on its own line"),
        ("10.0.0.0/8 was 11.0.0.0/8", "on its own line"),
        ("10.0.0.0 192.168.1.1 255.0.0.0", "next hop"),
        ("1.0.0.0,1.0.0.255,AU", "on its own line"),
        ("default via 192.168.1.1", "write 0.0.0.0/0"),
        ("no ip route 10.0.0.0 255.0.0.0", "removes a rule"),
    ] {
        let got = refused(text);
        assert!(got.contains(reason), "{text}: {got}");
    }
}

/// A typing error is an error and not a remark behind an entry.
#[test]
fn typing_errors() {
    for (text, reason) in [
        ("10.0.0.256", "256 in the address is above 255"),
        ("10.0.0.0/33", "/33 is too long for IPv4"),
        ("2001:db8::/129", "/129 is too long for IPv6"),
        ("1O.0.0.9", "contains \"O\""),
        ("n10.0.0.1", "text directly before 10.0.0.1"),
        ("10.0.0", "has 3"),
        ("10.0.0. 1", "a number is missing"),
        ("10,0,0,0/8", "4 numbers with dots"),
        ("2001:db8::1g", "contains \"g\""),
        ("2001:db8:::1", "only once"),
        ("10.0.0.20-10.0.0.5", "10.0.0.5-10.0.0.20"),
        ("10.0.0.5-", "no end"),
        ("10.0.0.5-300", "0 to 255"),
        ("10.0.0.0 255.0.255.0", "has gaps"),
        ("10.0.0.1-::1", "one IP version"),
        ("example.com", "Names are not looked up"),
        ("http://10.0.0.1/", "web address"),
        ("167772160", "plain number"),
        ("10.0.0.0/8日本", "not a prefix length"),
        ("１0.0.0.1", "other text directly before"),
    ] {
        let got = refused(text);
        assert!(got.to_lowercase().contains(&reason.to_lowercase()), "{text}: {got}");
    }
}

#[test]
fn headings_and_comments() {
    let o = run("Network;Comment\n# 9.9.9.9\n; 9.9.9.9\n// 9.9.9.9\n! 9.9.9.9\n\n10.0.0.0/8;10 servers\n办公室 10.1.0.0/16 日本");
    assert_eq!((o.list, o.invalid_count), (vec!["10.0.0.0/8".to_string()], 0));
    assert_eq!(o.notes, [
        "Skipped 1 line of networks without an address: line 1, \"Network;Comment\".",
        "Skipped 4 comments in networks.",
        "Left out the other text on 2 lines of networks, the first is line 7, \"10 servers\".",
    ]);
}

#[test]
fn empty_and_useless_input() {
    let err = |a: &str, b: &str| calculate(a, b, "cidr", false).unwrap_err();
    assert!(err("", "").contains("no network in networks"));
    assert!(err(" \n# only a comment", "").contains("no network in networks"));
    assert!(err("Network,Comment", "").contains("Line 1 is \"Network,Comment\""));
    assert!(err("10.0.0.256", "").starts_with("Line 1 of networks cannot be read, \"10.0.0.256\": 256 in"));
    assert!(err("10.0.0.0/8", "10.1/16\nx.y").starts_with("None of the 2 entries of subtract can be read."));
    assert!(err("10.0.0.0/8", "guests").contains("no address in subtract"));
    assert!(calculate("10.0.0.0/8", " \n# none", "cidr", false).is_ok());
}

#[test]
fn limits() {
    let hosts = |n: usize| (0..n).map(|i| format!("10.{}.{}.{}", i >> 15, (i >> 7) & 255, (i & 127) * 2)).collect::<Vec<_>>();
    assert_eq!(run(&hosts(MAX_ENTRIES).join("\n")).block_count, MAX_ENTRIES);
    let err = |a: &str, f: &str| calculate(a, "", f, false).unwrap_err();
    assert!(err(&hosts(MAX_ENTRIES + 1).join("\n"), "cidr").contains("more than 50000 lines"));
    assert!(err(&hosts(MAX_ENTRIES + 1).join(" "), "cidr").contains("more than 50000 entries"));
    assert!(err(&" ".repeat(MAX_BYTES + 1), "cidr").contains("limit is 4000000"));
    assert!(err("10.0.0.0/15", "addresses").contains("limit is 65536"));
    assert!(err("0.0.0.0/0\n::/0", "addresses").contains("limit is 65536"));
    assert_eq!(calculate("10.0.0.0/16", "", "addresses", false).unwrap().list.len(), 65_536);
    // 254 blocks each.
    let wide: String = (0..600).map(|i| format!("{i:x}::1-{i:x}:ffff:ffff:ffff:ffff:ffff:ffff:fffe\n")).collect();
    assert!(err(&wide, "cidr").contains("Use the format range"));
    assert_eq!(calculate(&wide, "", "range", false).unwrap().list.len(), 600);
    let bad = format!("10.0.0.1\n{}", "10.0.0.256\n".repeat(700));
    let o = run(&bad);
    assert_eq!((o.invalid_count, o.invalid.len(), o.notes.len()), (700, MAX_DETAILS, 1));
    // Very long words and lines.
    assert!(err(&"1.".repeat(1_000_000), "cidr").contains("has"));
    assert!(err(&"1 ".repeat(300_000), "cidr").contains("more than 200000 words"));
    assert_eq!(run(&format!("10.0.0.1\n{}", "é:".repeat(100_000))).list, ["10.0.0.1/32"]);
}

// ----------------------------------------------- findings of a review ---

/// ufw(8) and pf.conf(5): `from A to B` is a source and a destination.
#[test]
fn from_to_is_no_range() {
    for text in ["ufw allow from 10.0.0.1 to 10.0.0.9 port 22", "pass in from 10.0.0.1 to 10.0.0.9", "allow from 10.0.0.1 TO 10.0.0.9", "from 10.0.0.1 to 10.0.0.9", "10.0.0.1 to 10.0.0.9 port 22", "nat 10.0.0.1 to 10.0.0.9", "from 10.0.0.1, 10.0.0.3 to 10.0.0.9"] {
        let got = refused(text);
        assert!(got.contains("a source and a destination") && got.contains("-10.0.0.9"), "{text}: {got}");
    }
    // The advice must work, so no range of blocks.
    assert!(!refused("pass from 10.0.0.0/8 to 10.1.0.0/16").contains("range"));
    assert!(refused("10.0.0.1 to 10.0.0.9:80").contains("ends of a connection"));
    assert!(refused("10.0.0.1 to 9").contains("write 10.0.0.1-9"));
    // One side only, and ranges that are named or marked as such. pf.conf(5) writes a range with a dash.
    assert_eq!(reading("ufw allow from 10.0.0.0/8 to any port 22").0, "10.0.0.0/8");
    for text in ["10.0.0.1 to 10.0.0.9", "range 10.0.0.1 to 10.0.0.9", "pass in from 10.0.0.1 - 10.0.0.9"] {
        // Python: summarize_address_range
        assert_eq!(reading(text).0, "10.0.0.1/32 10.0.0.2/31 10.0.0.4/30 10.0.0.8/31", "{text}");
    }
}

/// tcpdump(1): `src > dst`. Two hosts, whatever the arrow looks like.
#[test]
fn arrows_are_no_ranges() {
    for sign in ["->", "-->", "=>", ">", "<-", "<->", "<=>", "→", "⇒", "➜", "–>"] {
        for text in [format!("10.0.0.1 {sign} 10.0.0.9"), format!("10.0.0.1{sign}10.0.0.9"), format!("10.0.0.9 {sign} 10.0.0.1"), format!("10.0.0.1:443 {sign} 10.0.0.9:51000")] {
            let (got, remarks) = reading(&text);
            assert_eq!(got, "10.0.0.1/32 10.0.0.9/32", "{text}");
            assert!(remarks.contains("was not read as a range"), "{text}: {remarks}");
        }
    }
    // A mask is never behind an arrow.
    assert_eq!(reading("10.0.0.1 -> 224.0.0.0").0, "10.0.0.1/32 224.0.0.0/32");
    assert!(refused("10.0.0.1 -> 10.0.0.9: ok").contains("on its own line"));
    // The marks of a quoted mail and of a comment are no arrows.
    for text in ["> 10.0.0.1", "<10.0.0.1>", "<!-- 10.0.0.1 -->"] {
        assert_eq!(reading(text), ("10.0.0.1/32".into(), String::new()), "{text}");
    }
}

/// Docker and nmap: host:80-90 is one host with ports 80 to 90.
#[test]
fn port_ranges() {
    for (text, ports) in [("10.0.0.1:80-90", "80-90"), ("10.0.0.1:443-445", "443-445"), ("10.0.0.1:8000-8100", "8000-8100"), ("10.0.0.1:80 - 90", "80-90"), ("10.0.0.1:1-65535", "1-65535")] {
        assert_eq!(reading(text), ("10.0.0.1/32".into(), format!("The ports {ports} were left out.")), "{text}");
    }
    assert_eq!(reading("[2001:db8::1]:80-90").0, "2001:db8::1/128");
    for text in ["10.0.0.1:90-80", "10.0.0.1:80-65536", "10.0.0.1:80-http"] {
        assert!(refused(text).contains("not a range of ports"), "{text}");
    }
    for text in ["10.0.0.1:80-10.0.0.9:80", "10.0.0.1:80 - 10.0.0.9", "10.0.0.1:80 to 10.0.0.9:80"] {
        assert!(refused(text).contains("without ports"), "{text}");
    }
}

/// ifconfig(8) of BSD and macOS. Python: ip_network("192.168.1.10/255.255.255.0", strict=False).
#[test]
fn masks_behind_a_word() {
    for text in [
        "192.168.1.10 netmask 0xffffff00", "inet 192.168.1.10 netmask 0xFFFFFF00", "192.168.1.10 0xffffff00", "192.168.1.10/0xffffff00", "192.168.1.10 netmask:0xffffff00", "192.168.1.10 netmask 24",
        "192.168.1.10 subnet mask 255.255.255.0", "192.168.1.10 prefixlen 24", "{\"ip\": \"192.168.1.10\", \"netmask\": \"255.255.255.0\"}", "192.168.1.10 wildcard 0x000000ff",
    ] {
        assert_eq!(reading(text).0, "192.168.1.0/24", "{text}");
    }
    assert!(reading("192.168.1.10 netmask 0xffffff00").1.contains("the netmask 255.255.255.0, which is /24"));
    assert_eq!(reading("fe80::1 prefixlen 64").0, "fe80::/64");
    for (text, reason) in [
        ("10.0.0.0 netmask 0xffffff0", "0x and 8 digits"),
        ("10.0.0.0 netmask 0xff00ff00", "255.0.255.0 has gaps"),
        ("10.0.0.0 netmask none", "is not a netmask"),
        ("10.0.0.0 netmask", "is missing"),
        ("10.0.0.5 eth0 netmask 0xffffff00", "not directly behind its address"),
        ("2001:db8::1 netmask ffff:ffff::", "such as 2001:db8::1/64"),
    ] {
        let got = refused(text);
        assert!(got.contains(reason), "{text}: {got}");
    }
}

/// nmap: 192.168.3-5,7.1 lists numbers of one octet, so 10.0.0.1-3,5 includes 10.0.0.5.
#[test]
fn loose_numbers() {
    for (text, advice) in [
        ("10.0.0.1-3,5", "such as 10.0.0.5."),
        ("10.0.0.1-3,5-7", "such as 10.0.0.5-7."),
        ("10.0.0.1,2,3", "such as 10.0.0.2."),
        ("10.0.0.5,200", "such as 10.0.0.200."),
        ("10.0.0.5 50", "such as 10.0.0.50."),
        ("10.0.1.0/2 4", "write 10.0.1.0/24."),
        ("2001:db8::/3 2", "write 2001:db8::/32."),
        ("10.0.0.0/24 5", "Remove it"),
        ("10.0.0.0 255.0.0.0 5", "Remove it"),
        ("10.0.0.1-10.0.0.2 5", "Remove it"),
    ] {
        let got = refused(text);
        assert!(got.contains("unclear") && got.contains(advice), "{text}: {got}");
    }
    // Another column or a remark.
    for text in ["10.0.0.0/24,256,office", "10.0.0.0/24 (5 hosts)", "10.0.0.0/24;10 servers", "10.0.0.0-10.0.0.255,256"] {
        assert_eq!(reading(text).0, "10.0.0.0/24", "{text}");
    }
}

/// Start and end columns: refused, on block borders or not. Lists that are marked as one are read.
#[test]
fn two_columns_of_addresses() {
    for (text, range) in [
        ("1.0.1.0,1.0.3.255", "1.0.1.0-1.0.3.255"),
        ("1.0.1.0\t1.0.3.255", "1.0.1.0-1.0.3.255"),
        ("\"1.0.1.0\",\"1.0.3.255\"", "1.0.1.0-1.0.3.255"),
        ("10.0.0.10 10.0.0.50", "10.0.0.10-10.0.0.50"),
        ("10.0.0.0 10.0.0.255", "10.0.0.0/24 or 10.0.0.0-10.0.0.255"),
        ("2001:db8::1, 2001:db8::9", "2001:db8::1-2001:db8::9"),
    ] {
        let got = refused(text);
        assert!(got.contains(&format!("For the range write {range}; for two single addresses put each on its own line")), "{text}: {got}");
    }
    for text in ["allow from 10.0.0.1 10.0.0.5", "hosts: 10.0.0.1, 10.0.0.5", "[10.0.0.1, 10.0.0.5]", "[\"10.0.0.1\", \"10.0.0.5\"]", "{ 10.0.0.1, 10.0.0.5 }", "ip4:10.0.0.1 ip4:10.0.0.5", "10.0.0.5, 10.0.0.1", "10.0.0.1:80, 10.0.0.5:80"] {
        assert_eq!(reading(text).0, "10.0.0.1/32 10.0.0.5/32", "{text}");
    }
    // The same addresses either way.
    assert_eq!(reading("10.0.0.1, 10.0.0.2"), ("10.0.0.1/32 10.0.0.2/32".into(), String::new()));
}

#[test]
fn errors_fit_the_mistake() {
    for (text, reason) in [("10.0.0.0/-1", "number from 0 to 32"), ("10.0.0.0/ -1", "number from 0 to 32"), ("2001:db8::/-1", "number from 0 to 128"), ("10.0.0.0/8-16", "/8-16 is not a prefix length, which is one number from 0 to 32")] {
        let got = refused(text);
        assert!(got.contains(reason) && !got.contains("start and the end"), "{text}: {got}");
    }
    // No advice to put something in subtract that is there already.
    for (text, advice) in [("!10.0.0.1", "Write 10.0.0.1 without the !"), ("-10.0.0.1", "Write 10.0.0.1 without it."), ("10.0.0.0/8 - 10.1.0.0/16", "single addresses"), ("10.0.0.0/8 not 10.1.0.0/16", "remove that word")] {
        let got = calculate("10.0.0.0/8", text, "cidr", false).unwrap_err();
        assert!(got.contains(advice) && !got.to_lowercase().contains("put "), "{text}: {got}");
    }
    let o = calculate("10.0.0.0/8", "allow 10.0.0.1\ndeny 10.0.0.2", "cidr", false).unwrap();
    assert!(!o.notes.join(" ").contains("move them"), "{:?}", o.notes);
}

/// Whoever shows only the text must see that something was interpreted or left out.
#[test]
fn text_names_remarks() {
    let text = |a: &str, b: &str| calculate(a, b, "cidr", false).unwrap().text;
    assert_eq!(text("10.0.0.1:80-90", ""), "1 entry became 1 CIDR block with 1 IPv4 address. Check 1 remark on how entries were read.");
    assert_eq!(text("Network\n10.0.0.0/8 office\n11.0.0.0/8 via 10.0.0.1", ""), "2 entries became 1 CIDR block with 33,554,432 IPv4 addresses. Left out other text on 2 lines and a next hop or source address on 1 line. Skipped 1 line without an address.");
    assert!(text("10.0.0.0/8", "10.0.0.5/24 x").ends_with("Check 1 remark on how entries were read. Left out other text on 1 line."));
    assert_eq!(text("10.0.0.0/8", ""), "1 entry became 1 CIDR block with 16,777,216 IPv4 addresses.");
}
