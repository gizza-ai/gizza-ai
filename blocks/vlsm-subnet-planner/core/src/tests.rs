use super::*;

fn input<'a>(network: &'a str, hosts: &'a str) -> Input<'a> {
    Input { network, hosts, spare_percent: 0.0, use_31: false }
}

fn ok(network: &str, hosts: &str) -> Plan {
    plan(&input(network, hosts)).unwrap_or_else(|e| panic!("{network} {hosts}: {e}"))
}

fn err(network: &str, hosts: &str) -> String {
    plan(&input(network, hosts)).err().unwrap_or_else(|| panic!("{network} {hosts} was accepted"))
}

fn placed(plan: &Plan) -> Vec<String> {
    plan.subnets.iter().map(|s| format!("{} {}", s.name, s.subnet)).collect()
}

fn asked_for(hosts: &str) -> Vec<(String, Option<u64>)> {
    let mut notes = Vec::new();
    let list = parse::hosts(hosts, 1 << 24, &mut notes).unwrap_or_else(|e| panic!("{hosts}: {e}"));
    list.into_iter().map(|r| (r.name, if let Need::Hosts(h) = r.need { Some(h) } else { None })).collect()
}

// ---- Known answers ----

/// Cisco document 13788, "Configure IP Addresses and Unique Subnets for New Users", VLSM example.
#[test]
fn cisco_example() {
    let p = ok("192.168.5.0/24", "netA: 14\nnetB: 28\nnetC: 2\nnetD: 7\nnetE: 28");
    assert_eq!(placed(&p), ["netB 192.168.5.0/27", "netE 192.168.5.32/27", "netA 192.168.5.64/28", "netD 192.168.5.80/28", "netC 192.168.5.96/30"]);
    let hosts: Vec<_> = p.subnets.iter().map(|s| (s.first_host.as_str(), s.last_host.as_str())).collect();
    assert_eq!(hosts, [
        ("192.168.5.1", "192.168.5.30"), ("192.168.5.33", "192.168.5.62"), ("192.168.5.65", "192.168.5.78"),
        ("192.168.5.81", "192.168.5.94"), ("192.168.5.97", "192.168.5.98"),
    ]);
}

/// GeeksforGeeks, "Introduction of Variable Length Subnet Mask (VLSM)".
#[test]
fn geeksforgeeks_example() {
    let p = ok("192.168.1.0/24", "Sales & Purchase: 120, Development: 50, Accounts: 26, Management: 5");
    let rows: Vec<_> = p.subnets.iter().map(|s| (s.name.as_str(), s.subnet.as_str(), s.mask.as_str(), s.usable_hosts)).collect();
    assert_eq!(rows, [
        ("Sales & Purchase", "192.168.1.0/25", "255.255.255.128", 126),
        ("Development", "192.168.1.128/26", "255.255.255.192", 62),
        ("Accounts", "192.168.1.192/27", "255.255.255.224", 30),
        ("Management", "192.168.1.224/29", "255.255.255.248", 6),
    ]);
}

/// 40 random plans, solved with Python 3.13 `ipaddress` by another method: scan for the first free
/// block that is large enough, and take it out with `address_exclude`. Columns: network | hosts |
/// placed (number, subnet, mask, first, last, broadcast, usable) | not placed | free blocks.
#[test]
fn python_ipaddress() {
    let reference = include_str!("reference/python_ipaddress.txt");
    assert_eq!(reference.lines().count(), 40);
    for line in reference.lines() {
        let cells: Vec<&str> = line.split('|').collect();
        let p = ok(cells[0], cells[1]);
        let number = |name: &str| if name == "Subnet 1" && !cells[1].contains(',') { "1".into() } else { name.replace("Subnet ", "") };
        let rows: Vec<String> = p.subnets.iter()
            .map(|s| format!("{} {} {} {} {} {} {}", number(&s.name), s.subnet, s.mask, s.first_host, s.last_host, s.broadcast.as_deref().unwrap(), s.usable_hosts))
            .collect();
        assert_eq!(rows.join(";"), cells[2], "{line}");
        assert_eq!(p.not_placed.iter().map(|n| number(&n.name)).collect::<Vec<_>>().join(" "), cells[3], "{line}");
        assert_eq!(p.free_blocks.iter().map(|b| b.subnet.clone()).collect::<Vec<_>>().join(" "), cells[4], "{line}");
        assert_eq!(p.free_addresses, p.free_blocks.iter().map(|b| b.addresses).sum::<u64>());
    }
}

/// Masks and address counts: the first table of RFC 1878. Usable hosts: its tables 1-1 and 1-2
/// (/20 4094, for example), so two fewer than the addresses; /31: RFC 3021; /32: a host route.
#[test]
fn rfc_1878_table() {
    for (prefix, mask, addresses, usable) in [
        (1, "128.0.0.0", 1u64 << 31, (1u64 << 31) - 2), (8, "255.0.0.0", 16_777_216, 16_777_214), (12, "255.240.0.0", 1_048_576, 1_048_574),
        (16, "255.255.0.0", 65536, 65534), (20, "255.255.240.0", 4096, 4094), (23, "255.255.254.0", 512, 510),
        (24, "255.255.255.0", 256, 254), (25, "255.255.255.128", 128, 126), (26, "255.255.255.192", 64, 62),
        (27, "255.255.255.224", 32, 30), (28, "255.255.255.240", 16, 14), (29, "255.255.255.248", 8, 6),
        (30, "255.255.255.252", 4, 2), (31, "255.255.255.254", 2, 2), (32, "255.255.255.255", 1, 1),
    ] {
        let p = ok("0.0.0.0/0", &format!("/{prefix}"));
        let s = &p.subnets[0];
        assert_eq!((s.mask.as_str(), s.addresses, s.usable_hosts), (mask, addresses, usable));
        if prefix <= 30 {
            // Exactly full, and one host more.
            assert_eq!(ok("0.0.0.0/0", &usable.to_string()).subnets[0].subnet, format!("0.0.0.0/{prefix}"));
            assert_eq!(ok("0.0.0.0/0", &(usable + 1).to_string()).subnets[0].subnet, format!("0.0.0.0/{}", prefix - 1));
        }
    }
}

/// RFC 3021: both addresses of a /31 are hosts and it has no broadcast address.
#[test]
fn rfc_3021_point_to_point() {
    let mut i = input("10.0.0.0/29", "Link: 2, Other: 1, Three: 3");
    assert_eq!(placed(&plan(&i).unwrap()), ["Three 10.0.0.0/29"]);
    i.hosts = "Link: 2, Other: 1";
    assert_eq!(placed(&plan(&i).unwrap()), ["Link 10.0.0.0/30", "Other 10.0.0.4/30"]);
    i.use_31 = true;
    let p = plan(&i).unwrap();
    let link = &p.subnets[0];
    assert_eq!((link.subnet.as_str(), link.first_host.as_str(), link.last_host.as_str(), &link.broadcast, link.usable_hosts), ("10.0.0.0/31", "10.0.0.0", "10.0.0.1", &None, 2));
    assert_eq!(p.subnets[1].subnet, "10.0.0.2/31");
    i.hosts = "3";
    assert_eq!(plan(&i).unwrap().subnets[0].subnet, "10.0.0.0/29");
    let p = ok("10.0.0.7/32", "Loopback: /32");
    assert_eq!((p.subnets[0].first_host.as_str(), p.subnets[0].last_host.as_str(), p.free_addresses), ("10.0.0.7", "10.0.0.7", 0));
}

// ---- Behaviour ----

#[test]
fn what_does_not_fit() {
    let p = ok("192.168.1.0/24", "A: 100, B: 100, C: 100, D: 10");
    assert!(!p.all_fit);
    // 3 x 128 + 16 = 400 addresses, so a /23. D is also skipped: A and B fill the network.
    assert_eq!(p.summary, "Does not fit: 2 of 4 subnets have no room in 192.168.1.0/24. Together they need 400 addresses, so at least a /23. 256 of 256 addresses used, 0 free.");
    assert_eq!(p.smallest_network.as_deref(), Some("/23"));
    assert_eq!((placed(&p), p.free_blocks.len()), (vec!["A 192.168.1.0/25".to_string(), "B 192.168.1.128/25".into()], 0));
    assert!(p.report().contains("No room for:\n- C: 100 hosts, needs a /25\n- D: 10 hosts, needs a /28"));
    // Smaller ones still get a place.
    let p = ok("192.168.1.0/24", "255, 50");
    assert_eq!((p.not_placed[0].needs.as_str(), placed(&p)), ("/23", vec!["Subnet 2 192.168.1.0/26".to_string()]));
    let p = ok("192.168.1.0/24", "300");
    assert!(p.report().starts_with("Does not fit: the subnet has no room in 192.168.1.0/24. It needs 512 addresses, so at least a /23.") && !p.report().contains("Usable"));
    assert_eq!(ok("10.0.0.0/8", "/0, /1").smallest_network, None);
}

#[test]
fn spare_addresses() {
    let mut i = input("10.0.0.0/16", "A: 50, B: /26, C: 1");
    // 50 + 24% = 62 fills a /26; 50 + 25% = 62.5, so 63, needs a /25.
    for (percent, needed, subnet) in [(0.0, 50, "/26"), (20.0, 60, "/26"), (24.0, 62, "/26"), (25.0, 63, "/25"), (1000.0, 550, "/22")] {
        i.spare_percent = percent;
        let p = plan(&i).unwrap();
        let a = p.subnets.iter().find(|s| s.name == "A").unwrap();
        assert_eq!((a.requested_hosts, a.needed_hosts), (Some(50), Some(needed)));
        assert!(a.subnet.ends_with(subnet), "{percent}: {}", a.subnet);
        assert_eq!(p.notes.len(), usize::from(percent > 0.0));
    }
    assert!(plan(&i).unwrap().report().contains("50 → 550"));
    // Links do not grow; without the /31 option a note says how to keep the /30.
    (i.hosts, i.spare_percent) = ("Link: 2, Office: 5", 20.0);
    let p = plan(&i).unwrap();
    assert_eq!(placed(&p), ["Link 10.0.0.0/29", "Office 10.0.0.8/29"]);
    assert!(p.notes[0].contains("write /30 instead of 2"));
    i.use_31 = true;
    let p = plan(&i).unwrap();
    assert_eq!((placed(&p), p.notes.len()), (vec!["Office 10.0.0.0/29".to_string(), "Link 10.0.0.8/31".into()], 0));
    (i.hosts, i.use_31) = ("A: 50, B: /26, C: 1", false);
    for bad in [-1.0, 1001.0, 12.5, f64::NAN, f64::INFINITY] {
        i.spare_percent = bad;
        assert!(plan(&i).err().unwrap().contains("whole number from 0 to 1000"), "{bad}");
    }
    i.spare_percent = 0.2;
    assert_eq!(plan(&i).err().unwrap(), "spare_percent: 0.2 could be 0.2% or 20%. Write a whole percentage, such as 20 for 20%.");
    (i.hosts, i.spare_percent) = ("4294967294", 1.0);
    assert!(plan(&i).err().unwrap().contains("more than all of IPv4"));
}

#[test]
fn network_forms() {
    for (text, network) in [
        ("192.168.1.0/24", "192.168.1.0/24"), (" 192.168.1.0 / 24 ", "192.168.1.0/24"), ("192.168.1.0/255.255.255.0", "192.168.1.0/24"),
        ("192.168.1.0 255.255.255.0", "192.168.1.0/24"), ("0.0.0.0/0", "0.0.0.0/0"), ("255.255.255.255/32", "255.255.255.255/32"),
    ] {
        assert_eq!(ok(text, "/32").network, network);
    }
    for (text, message) in [
        ("", "network is empty"), ("192.168.1.0", "has no size. Add the prefix length, such as 192.168.1.0/24"), ("10/8", "fewer than four parts"),
        ("2001:db8::/32", "Only IPv4"), ("10.0.0.0-10.0.0.255", "looks like a range"), ("10.0.0.256/24", "above 255"),
        ("10.0.0.0/33", "above 32"), ("10.0.0.0/99999999999999999999", "above 32"), ("010.0.0.0/8", "leading zero"), ("10.0.0.0/0.0.0.255", "wildcard mask. Write /24"),
        ("10.0.0.0/255.0.255.0", "not a row of ones"), ("10.0.0.0/é", "needs a prefix length"), ("１０.0.0.0/8", "is not an IPv4 network"), ("10.0.0.0.0/8", "is not an IPv4"),
        ("10.0.0.0/8/9", "needs a prefix length"), ("10.0.0.0,8", "is not an IPv4"),
    ] {
        let error = err(text, "5");
        assert!(error.contains(message), "{text}: {error}");
    }
    assert!(err(&"é".repeat(9000), "5").len() < 200);
    assert_eq!(ok("224.0.0.0/8", "5").notes.len(), 1);
    assert_eq!(ok("127.0.0.0/8", "5").notes.len(), 1);
    assert!(ok("10.0.0.0/8", "5").notes.is_empty() && ok("0.0.0.0/0", "5").notes.is_empty());
}

#[test]
fn list_forms() {
    let sales = |n| vec![("Sales".to_string(), Some(n))];
    for text in ["Sales: 50", "Sales 50", "50 Sales", "50: Sales", "Sales\t50", "Sales,50", "Sales, 50", "Sales=50", "\"Sales\",50", "- Sales: 50 hosts", "50 hosts for Sales", "50 usable hosts Sales", "Sales: 50.", "Sales - 50", "Sales | 50", "Name,Hosts\nSales,50", "Name\tHosts\nSales\t50\n"] {
        assert_eq!(asked_for(text), sales(50), "{text}");
    }
    let numbers = |list: &[u64]| list.iter().enumerate().map(|(i, n)| (format!("Subnet {}", i + 1), Some(*n))).collect::<Vec<_>>();
    // The first is the example of the tool's own backlog entry.
    for text in ["500, 200, 50, and 10 hosts", "500, 200, 50 and 10", "500;200;50;10", "500\r\n200\r\n50\r\n10,"] {
        assert_eq!(asked_for(text), numbers(&[500, 200, 50, 10]), "{text}");
    }
    let and = [("Sales".to_string(), Some(50)), ("R and D".into(), Some(20)), ("IT".into(), Some(10))];
    for text in ["Sales: 50, R and D: 20 and IT: 10", "Sales 50 hosts and R and D 20 and IT 10"] {
        assert_eq!(asked_for(text), and, "{text}");
    }
    assert_eq!(asked_for(&"5 and ".repeat(400).trim_end_matches(" and ")).len(), 400);
    assert_eq!(asked_for("100 50 25"), numbers(&[100, 50, 25]));
    assert_eq!(asked_for("WAN: 3x 2, 5")[2..], [("WAN 3".to_string(), Some(2)), ("Subnet 4".into(), Some(5))]);
    assert_eq!(asked_for("Büro 東京: 20, 2nd shift 30, Floor2, 5"), [("Büro 東京".to_string(), Some(20)), ("2nd shift".into(), Some(30)), ("Floor2".into(), Some(5))]);
    assert_eq!(asked_for("DMZ /28, 2 x /30, VLAN 10: 50").iter().map(|r| r.1).collect::<Vec<_>>(), [None, None, None, Some(50)]);
}

#[test]
fn list_errors() {
    for (text, message) in [
        ("", "hosts is empty"), (" \n ;", "hosts is empty"), ("Sales", "no host count"), ("Sales:", "no host count"), ("Sales, HR, 50", "\"Sales\" has no host count"),
        ("0", "0 hosts"), ("-5", "negative"), ("Sales: -5", "negative"), ("12.5", "whole number"), ("50-60", "whole number"), ("50+", "whole number"), ("５０", "whole number"),
        ("/33", "/0 to /32"), ("10.0.0.0/26", "placed automatically"), ("50,,20", "nothing between"), (",50", "nothing between"), ("0x 50", "0 subnets"),
        ("501x 2", "more than 500 subnets"), ("300x 2, 300x 2", "more than 500 subnets"), ("99999999999999999999999", "more than all of IPv4"), ("4294967295", "more than all of IPv4"),
        ("a\tb\t5", "more than two columns"), ("a\u{7}b: 5", "control character"),
    ] {
        let error = err("10.0.0.0/8", text);
        assert!(error.contains(message), "{text}: {error}");
    }
    assert!(err("10.0.0.0/8", &format!("{}: 5", "é".repeat(41))).contains("longer than 40"));
    assert_eq!(asked_for(&format!("{}: 5", "é".repeat(40)))[0].1, Some(5));
    assert!(err("10.0.0.0/8", &"5,".repeat(10_001)).contains("longer than 20,000"));
    assert!(err("10.0.0.0/8", &"a 5 ".repeat(4000)).contains("too long for one subnet"));
    assert_eq!(ok("10.0.0.0/8", &"5, ".repeat(500)).subnets.len(), 500);
}

/// Inputs that a person could mean in two ways: refused with both spellings, or read with a note.
#[test]
fn two_readings() {
    for (network, text, message) in [
        ("10.0.0.0/16", "1,500", "could be 1500 hosts, or two subnets of 1 and 500"),
        ("10.0.0.0/16", "1,500,50", "could be 1500 hosts"),
        ("10.0.0.0/16", "4x1,500", "could be 1500 hosts"),
        ("192.168.1.0/24", "1,500", "could be 1500 hosts"),
        ("10.0.0.0/16", "1 500", "could be 1500 hosts"),
        ("10.0.0.0/16", "1\u{a0}500", "could be 1500 hosts"),
        ("10.0.0.0/16", "1.500", "without separators, such as 1500"),
        ("10.0.0.0/16", "VLAN 10", "Write \"VLAN: 10\" for the count, or \"VLAN 10: 50\""),
        ("10.0.0.0/16", "VLAN 10 50", "more than one number"),
        ("10.0.0.0/16", "Sales:50 HR:20", "looks like more than one subnet"),
        ("10.0.0.0/16", "3 VLANs", "a number of subnets or of hosts"),
        ("10.0.0.0/16", "3 WAN links", "a number of subnets or of hosts"),
        ("10.0.0.0/16", "3 subnets of 50 hosts", "or \"3x 50\" for three subnets"),
        ("10.0.0.0/16", "3x WAN: 2", "\"WAN: 3x 2\""),
        ("10.0.0.0/16", "64 addresses", "Write \"64 hosts\" for 64 usable addresses, or \"/26\" for 64 in all"),
        ("10.0.0.0/16", "50 IPs", "\"50 hosts\" for 50 usable addresses, or a prefix length"),
        ("10.0.0.0/16", "Servers: 1k", "k can be 1000 or 1024"),
        ("10.0.0.0/0.0.0.0", "50", "Write /0 or /32"),
    ] {
        let error = err(network, text);
        assert!(error.contains(message), "{text}: {error}");
    }
    for (network, text, first, note) in [
        ("10.0.0.0/16", "500,200,50,10", 500, "500,200,50,10 was read as 4 subnets, because 500200 hosts would not fit"),
        ("10.0.0.0/16", "Sales: 1,500, HR: 20", 1500, "1,500 was read as 1500 hosts."),
        ("10.0.0.0/16", "4x50", 50, "\"4x50\" was read as 4 subnets of 50 hosts."),
        ("10.0.0.0/16", "100 50", 100, "\"100 50\" was read as 2 subnets."),
        ("10.0.0.0/16", "10: 50", 50, "\"10: 50\" was read as one subnet with the name \"10\"."),
        ("10.0.0.0/16", "WAN links: 3", 3, "\"WAN links: 3\" was read as one subnet with the name \"WAN links\"."),
        ("10.0.0.0/16", "A 50 B: 20", 20, "one subnet with the name \"A 50 B\""),
        ("10.0.0.0/16", "a: 5, a: 5", 5, "\"a\" is used more than once"),
        ("10.0.5.7/16", "50", 50, "10.0.5.7 is not the first address of a /16, so the network 10.0.0.0/16 that contains it was used."),
    ] {
        let p = ok(network, text);
        assert_eq!(p.subnets[0].requested_hosts, Some(first), "{text}");
        assert!(p.notes.len() == 1 && p.notes[0].contains(note), "{text}: {:?}", p.notes);
    }
}

/// The text on the page.
#[test]
fn report() {
    assert_eq!(ok("192.168.1.0/24", "Sales: 100\nWi-Fi: 50\nOffice: 25\nLink: 2").report(), "\
All 4 subnets fit into 192.168.1.0/24. 228 of 256 addresses used, 28 free.

Name    Hosts  Subnet            Mask             First host     Last host      Broadcast      Usable
Sales   100    192.168.1.0/25    255.255.255.128  192.168.1.1    192.168.1.126  192.168.1.127  126
Wi-Fi   50     192.168.1.128/26  255.255.255.192  192.168.1.129  192.168.1.190  192.168.1.191  62
Office  25     192.168.1.192/27  255.255.255.224  192.168.1.193  192.168.1.222  192.168.1.223  30
Link    2      192.168.1.224/30  255.255.255.252  192.168.1.225  192.168.1.226  192.168.1.227  2

Free space:
- 192.168.1.228/30 (4 addresses)
- 192.168.1.232/29 (8 addresses)
- 192.168.1.240/28 (16 addresses)");
}

/// "Sales: 2,049" is never split into 2 and 49, which would seem to fit.
#[test]
fn a_named_number_with_a_comma_is_never_split() {
    let mut notes = Vec::new();
    for (network, hosts) in [("10.0.0.0/21", "Sales: 2,049"), ("10.0.0.0/22", "Sales: 2,500"), ("10.0.0.0/24", "Sales: 1,200")] {
        let e = err(network, hosts);
        assert!(e.contains("which do not fit into the network, or 2 subnets"), "{e}");
    }
    assert!(parse::network("192.168.1.0 255.255.255.255", &mut notes).unwrap_err().contains("wildcard"));
    assert!(parse::network("Sales: 100, Guests: 50", &mut notes).unwrap_err().contains("is not a network"));
}
