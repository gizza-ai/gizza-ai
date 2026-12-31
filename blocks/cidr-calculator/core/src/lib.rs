//! cidr-calculator core — compute subnet properties for an IPv4 or IPv6 CIDR.
//! Pure compute (`std::net` only), shared by the chat skill block and the web
//! page.
//!
//! Given a CIDR like `192.168.1.130/26` it derives:
//! * **network address** — the base address with host bits cleared (so a
//!   non-aligned input is normalized: `192.168.1.130/26` -> `192.168.1.128`).
//! * **broadcast address** — host bits all set (IPv4 only).
//! * **netmask** + **wildcard mask** (IPv4 only).
//! * **usable host range** — first..last assignable host (IPv4 only; for a
//!   `/31` and `/32` the special RFC-3021 / single-host cases are handled).
//! * **host / address counts**.
//! * for IPv6: network address, prefix length, total address count, and the
//!   first/last address in the block.
//!
//! `format = "text"` (default) renders an aligned human-readable report;
//! `format = "json"` renders a machine-readable JSON object (built by hand, no
//! serde dep in core).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Compute the subnet report for `input` (a CIDR string) in the chosen
/// `format` (`"text"` | `"json"`).
pub fn calculate(input: &str, format: &str) -> Result<String, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("input is empty: provide a CIDR like 192.168.1.0/24 or 2001:db8::/48".into());
    }
    let fmt = format.trim();
    let fmt = if fmt.is_empty() { "text" } else { fmt };
    let fmt = fmt.to_ascii_lowercase();
    if fmt != "text" && fmt != "json" {
        return Err(format!("invalid format {}: expected 'text' or 'json'", quoted(format)));
    }

    let report = parse(input)?;
    Ok(match fmt.as_str() {
        "json" => report.to_json(),
        _ => report.to_text(),
    })
}

/// A computed subnet, in one of the two families.
enum Report {
    V4(V4Report),
    V6(V6Report),
}

struct V4Report {
    input: String,
    prefix: u8,
    network: Ipv4Addr,
    broadcast: Ipv4Addr,
    netmask: Ipv4Addr,
    wildcard: Ipv4Addr,
    /// First usable host, if any.
    first_host: Option<Ipv4Addr>,
    /// Last usable host, if any.
    last_host: Option<Ipv4Addr>,
    /// Total addresses in the block (2^(32-prefix)).
    total: u64,
    /// Usable host count.
    usable: u64,
    /// True if the whole block lies inside one of `PRIVATE_V4`.
    is_private: bool,
}

struct V6Report {
    input: String,
    prefix: u8,
    network: Ipv6Addr,
    first: Ipv6Addr,
    last: Ipv6Addr,
    /// Total addresses as a decimal string (2^(128-prefix) overflows u128 at /0).
    total: String,
}

fn parse(input: &str) -> Result<Report, String> {
    let Some((addr_str, prefix_str)) = input.split_once('/') else {
        return Err(missing_prefix(input));
    };
    let addr_str = addr_str.trim();
    let prefix_str = prefix_str.trim();

    if let Ok(v4) = addr_str.parse::<Ipv4Addr>() {
        if let Some(hint) = mask_hint(v4, prefix_str) {
            return Err(hint);
        }
        let prefix = parse_prefix(prefix_str)
            .ok_or_else(|| format!("invalid prefix length {}: expected 0-32 for IPv4", quoted(prefix_str)))?;
        if prefix > 32 {
            return Err(format!("IPv4 prefix length {prefix} out of range: expected 0-32"));
        }
        return Ok(Report::V4(calc_v4(&format!("{addr_str}/{prefix}"), v4, prefix)));
    }
    if let Ok(v6) = addr_str.parse::<Ipv6Addr>() {
        let prefix = parse_prefix(prefix_str)
            .ok_or_else(|| format!("invalid prefix length {}: expected 0-128 for IPv6", quoted(prefix_str)))?;
        if prefix > 128 {
            return Err(format!("IPv6 prefix length {prefix} out of range: expected 0-128"));
        }
        return Ok(Report::V6(calc_v6(&format!("{addr_str}/{prefix}"), v6, prefix)));
    }
    Err(format!("invalid IP address {}: {}", quoted(addr_str), address_hint(addr_str)))
}

/// A prefix length is digits only; `u8::from_str` alone would also take "+8".
fn parse_prefix(s: &str) -> Option<u8> {
    if s.bytes().all(|b| b.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

/// User text for an error message, quoted and cut to a readable length.
fn quoted(s: &str) -> String {
    const MAX: usize = 60;
    match s.char_indices().nth(MAX) {
        Some((end, _)) => format!("{:?}... (shortened)", &s[..end]),
        None => format!("{s:?}"),
    }
}

/// The error for input without a slash.
fn missing_prefix(input: &str) -> String {
    if let Ok(ip) = input.parse::<IpAddr>() {
        let single = if ip.is_ipv4() { 32 } else { 128 };
        return format!(
            "missing prefix length: add one after a slash, e.g. {ip}/{single} for this single address"
        );
    }
    // "192.168.1.0 255.255.255.0", as in router configurations.
    if let Some((addr, mask)) = input.split_once(char::is_whitespace) {
        if let Some(hint) = addr.parse().ok().and_then(|ip| mask_hint(ip, mask.trim())) {
            return hint;
        }
    }
    format!(
        "missing prefix length: expected ADDRESS/PREFIX (e.g. 192.168.1.0/24), got {}",
        quoted(input)
    )
}

/// If `mask` is dotted like an address, the error that names the prefix form.
fn mask_hint(ip: Ipv4Addr, mask: &str) -> Option<String> {
    let bits = u32::from(mask.parse::<Ipv4Addr>().ok()?);
    let (kind, prefix) = if bits.leading_ones() + bits.trailing_zeros() >= 32 {
        ("netmask", bits.leading_ones())
    } else if bits.leading_zeros() + bits.trailing_ones() == 32 {
        ("wildcard mask", bits.leading_zeros())
    } else {
        return Some(format!(
            "{mask} is not a valid netmask: use a prefix length from 0 to 32, e.g. {ip}/24"
        ));
    };
    Some(format!("use a prefix length instead of the {kind} {mask}: {ip}/{prefix}"))
}

/// What is wrong with an address that is neither IPv4 nor IPv6.
fn address_hint(addr: &str) -> &'static str {
    let parts = || addr.split('.');
    if addr.is_empty() || !parts().all(|p| p.bytes().all(|b| b.is_ascii_digit())) {
        "not a valid IPv4 or IPv6 address"
    } else if parts().count() != 4 || parts().any(str::is_empty) {
        "an IPv4 address needs all four numbers, e.g. 10.0.0.0"
    } else if parts().any(|p| p.len() > 1 && p.starts_with('0')) {
        "write the numbers of an IPv4 address without leading zeros"
    } else {
        "each number of an IPv4 address must be 0 to 255"
    }
}

fn calc_v4(input: &str, ip: Ipv4Addr, prefix: u8) -> V4Report {
    let bits = u32::from(ip);
    let mask: u32 = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
    let network = bits & mask;
    let broadcast = network | !mask;
    let total: u64 = 1u64 << (32 - prefix);

    // Usable host range: exclude network + broadcast for prefixes <= /30.
    // /31 (RFC 3021 point-to-point) -> both addresses usable.
    // /32 (single host) -> the address itself.
    let (first_host, last_host, usable) = match prefix {
        32 => (Some(Ipv4Addr::from(network)), Some(Ipv4Addr::from(network)), 1),
        31 => (
            Some(Ipv4Addr::from(network)),
            Some(Ipv4Addr::from(broadcast)),
            2,
        ),
        _ => {
            let first = network + 1;
            let last = broadcast - 1;
            (Some(Ipv4Addr::from(first)), Some(Ipv4Addr::from(last)), total - 2)
        }
    };

    let net_addr = Ipv4Addr::from(network);
    V4Report {
        input: input.to_string(),
        prefix,
        network: net_addr,
        broadcast: Ipv4Addr::from(broadcast),
        netmask: Ipv4Addr::from(mask),
        wildcard: Ipv4Addr::from(!mask),
        first_host,
        last_host,
        total,
        usable,
        is_private: is_private_v4(network, prefix),
    }
}

/// The ranges reported as private; page/content.md lists the same ones.
const PRIVATE_V4: [(Ipv4Addr, u8); 6] = [
    (Ipv4Addr::new(10, 0, 0, 0), 8),     // RFC 1918
    (Ipv4Addr::new(172, 16, 0, 0), 12),  // RFC 1918
    (Ipv4Addr::new(192, 168, 0, 0), 16), // RFC 1918
    (Ipv4Addr::new(127, 0, 0, 0), 8),    // loopback
    (Ipv4Addr::new(169, 254, 0, 0), 16), // link-local, RFC 3927
    (Ipv4Addr::new(100, 64, 0, 0), 10),  // carrier-grade NAT, RFC 6598
];

/// Whether the whole block is private. The network address alone does not tell:
/// 192.168.0.0/15 starts in a private range and ends outside it.
fn is_private_v4(network: u32, prefix: u8) -> bool {
    PRIVATE_V4.iter().any(|&(base, range_prefix)| {
        prefix >= range_prefix && (network ^ u32::from(base)) >> (32 - range_prefix) == 0
    })
}

fn calc_v6(input: &str, ip: Ipv6Addr, prefix: u8) -> V6Report {
    let bits = u128::from(ip);
    let mask: u128 = if prefix == 0 { 0 } else { u128::MAX << (128 - prefix) };
    let network = bits & mask;
    let last = network | !mask;

    // Total = 2^(128 - prefix). At prefix 0 that is 2^128 which overflows u128,
    // so emit that single case as a constant.
    let host_bits = 128 - prefix as u32;
    let total = if host_bits == 128 {
        "340282366920938463463374607431768211456".to_string() // 2^128
    } else {
        (1u128 << host_bits).to_string()
    };

    V6Report {
        input: input.to_string(),
        prefix,
        network: Ipv6Addr::from(network),
        first: Ipv6Addr::from(network),
        last: Ipv6Addr::from(last),
        total,
    }
}

impl Report {
    fn to_text(&self) -> String {
        match self {
            Report::V4(r) => r.to_text(),
            Report::V6(r) => r.to_text(),
        }
    }
    fn to_json(&self) -> String {
        match self {
            Report::V4(r) => r.to_json(),
            Report::V6(r) => r.to_json(),
        }
    }
}

impl V4Report {
    fn to_text(&self) -> String {
        let host_line = match (self.first_host, self.last_host) {
            (Some(f), Some(l)) if f == l => format!("{f}"),
            (Some(f), Some(l)) => format!("{f} - {l}"),
            _ => "(none)".to_string(),
        };
        let scope = if self.is_private { "Private" } else { "Public" };
        format!(
            "CIDR:               {input}\n\
             Address family:     IPv4\n\
             Network address:    {network}\n\
             Broadcast address:  {broadcast}\n\
             Netmask:            {netmask} (/{prefix})\n\
             Wildcard mask:      {wildcard}\n\
             Usable host range:  {host_line}\n\
             Total addresses:    {total}\n\
             Usable hosts:       {usable}\n\
             Scope:              {scope}",
            input = self.input,
            network = self.network,
            broadcast = self.broadcast,
            netmask = self.netmask,
            prefix = self.prefix,
            wildcard = self.wildcard,
            host_line = host_line,
            total = self.total,
            usable = self.usable,
            scope = scope,
        )
    }
    fn to_json(&self) -> String {
        let q = |v: &str| v.replace('\\', "\\\\").replace('"', "\\\"");
        let opt = |o: Option<Ipv4Addr>| match o {
            Some(a) => format!("\"{a}\""),
            None => "null".to_string(),
        };
        format!(
            "{{\n  \"input\": \"{input}\",\n  \"family\": \"IPv4\",\n  \"prefix\": {prefix},\n  \
             \"network\": \"{network}\",\n  \"broadcast\": \"{broadcast}\",\n  \
             \"netmask\": \"{netmask}\",\n  \"wildcard\": \"{wildcard}\",\n  \
             \"first_host\": {first},\n  \"last_host\": {last},\n  \
             \"total_addresses\": {total},\n  \"usable_hosts\": {usable},\n  \
             \"is_private\": {is_private}\n}}",
            input = q(&self.input),
            prefix = self.prefix,
            network = self.network,
            broadcast = self.broadcast,
            netmask = self.netmask,
            wildcard = self.wildcard,
            first = opt(self.first_host),
            last = opt(self.last_host),
            total = self.total,
            usable = self.usable,
            is_private = self.is_private,
        )
    }
}

impl V6Report {
    fn to_text(&self) -> String {
        format!(
            "CIDR:               {input}\n\
             Address family:     IPv6\n\
             Network address:    {network}\n\
             Prefix length:      /{prefix}\n\
             First address:      {first}\n\
             Last address:       {last}\n\
             Total addresses:    {total}",
            input = self.input,
            network = self.network,
            prefix = self.prefix,
            first = self.first,
            last = self.last,
            total = self.total,
        )
    }
    fn to_json(&self) -> String {
        let q = |v: &str| v.replace('\\', "\\\\").replace('"', "\\\"");
        format!(
            "{{\n  \"input\": \"{input}\",\n  \"family\": \"IPv6\",\n  \"prefix\": {prefix},\n  \
             \"network\": \"{network}\",\n  \"first_address\": \"{first}\",\n  \
             \"last_address\": \"{last}\",\n  \"total_addresses\": \"{total}\"\n}}",
            input = q(&self.input),
            prefix = self.prefix,
            network = self.network,
            first = self.first,
            last = self.last,
            total = self.total,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_24() {
        let out = calculate("192.168.1.0/24", "text").unwrap();
        assert!(out.contains("Network address:    192.168.1.0"));
        assert!(out.contains("Broadcast address:  192.168.1.255"));
        assert!(out.contains("Netmask:            255.255.255.0 (/24)"));
        assert!(out.contains("Wildcard mask:      0.0.0.255"));
        assert!(out.contains("Usable host range:  192.168.1.1 - 192.168.1.254"));
        assert!(out.contains("Total addresses:    256"));
        assert!(out.contains("Usable hosts:       254"));
        assert!(out.contains("Scope:              Private"));
    }

    #[test]
    fn non_aligned_normalized() {
        let out = calculate("192.168.1.130/26", "text").unwrap();
        assert!(out.contains("Network address:    192.168.1.128"));
        assert!(out.contains("Broadcast address:  192.168.1.191"));
        assert!(out.contains("Usable host range:  192.168.1.129 - 192.168.1.190"));
        assert!(out.contains("Total addresses:    64"));
        assert!(out.contains("Usable hosts:       62"));
    }

    #[test]
    fn slash_30() {
        let out = calculate("10.0.0.0/30", "text").unwrap();
        assert!(out.contains("Total addresses:    4"));
        assert!(out.contains("Usable hosts:       2"));
        assert!(out.contains("Usable host range:  10.0.0.1 - 10.0.0.2"));
    }

    #[test]
    fn slash_31_point_to_point() {
        let out = calculate("10.0.0.0/31", "text").unwrap();
        assert!(out.contains("Total addresses:    2"));
        assert!(out.contains("Usable hosts:       2"));
        assert!(out.contains("Usable host range:  10.0.0.0 - 10.0.0.1"));
    }

    #[test]
    fn slash_32_single_host() {
        let out = calculate("8.8.8.8/32", "text").unwrap();
        assert!(out.contains("Total addresses:    1"));
        assert!(out.contains("Usable hosts:       1"));
        assert!(out.contains("Usable host range:  8.8.8.8\n"));
        assert!(out.contains("Scope:              Public"));
    }

    #[test]
    fn slash_0_whole_space() {
        let out = calculate("0.0.0.0/0", "text").unwrap();
        assert!(out.contains("Netmask:            0.0.0.0 (/0)"));
        assert!(out.contains("Total addresses:    4294967296"));
        assert!(out.contains("Usable hosts:       4294967294"));
    }

    #[test]
    fn private_classification() {
        assert!(calculate("10.5.0.0/16", "text").unwrap().contains("Scope:              Private"));
        assert!(calculate("172.16.0.0/12", "text").unwrap().contains("Scope:              Private"));
        assert!(calculate("100.64.0.0/10", "text").unwrap().contains("Scope:              Private"));
        assert!(calculate("1.1.1.0/24", "text").unwrap().contains("Scope:              Public"));
    }

    #[test]
    fn ipv6_basic() {
        let out = calculate("2001:db8::/48", "text").unwrap();
        assert!(out.contains("Address family:     IPv6"));
        assert!(out.contains("Network address:    2001:db8::"));
        assert!(out.contains("Prefix length:      /48"));
        assert!(out.contains("Total addresses:    1208925819614629174706176")); // 2^80
    }

    #[test]
    fn ipv6_normalized_and_last() {
        let out = calculate("2001:db8::abcd/126", "text").unwrap();
        assert!(out.contains("Network address:    2001:db8::abcc"));
        assert!(out.contains("Last address:       2001:db8::abcf"));
        assert!(out.contains("Total addresses:    4"));
    }

    #[test]
    fn ipv6_slash_0() {
        let out = calculate("::/0", "text").unwrap();
        assert!(out.contains("Total addresses:    340282366920938463463374607431768211456"));
    }

    #[test]
    fn json_v4() {
        let out = calculate("192.168.1.0/24", "json").unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["family"], "IPv4");
        assert_eq!(v["network"], "192.168.1.0");
        assert_eq!(v["broadcast"], "192.168.1.255");
        assert_eq!(v["netmask"], "255.255.255.0");
        assert_eq!(v["wildcard"], "0.0.0.255");
        assert_eq!(v["first_host"], "192.168.1.1");
        assert_eq!(v["last_host"], "192.168.1.254");
        assert_eq!(v["total_addresses"], 256);
        assert_eq!(v["usable_hosts"], 254);
        assert_eq!(v["is_private"], true);
        assert_eq!(v["prefix"], 24);
    }

    #[test]
    fn json_v6() {
        let out = calculate("2001:db8::/126", "json").unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["family"], "IPv6");
        assert_eq!(v["network"], "2001:db8::");
        assert_eq!(v["last_address"], "2001:db8::3");
        assert_eq!(v["total_addresses"], "4");
    }

    #[test]
    fn errors() {
        assert!(calculate("", "text").is_err());
        assert!(calculate("192.168.1.0", "text").is_err());
        assert!(calculate("192.168.1.0/33", "text").is_err());
        assert!(calculate("2001:db8::/129", "text").is_err());
        assert!(calculate("not-an-ip/24", "text").is_err());
        assert!(calculate("192.168.1.0/abc", "text").is_err());
        assert!(calculate("192.168.1.0/24", "xml").is_err());
    }

    /// Expected values: Python's `ipaddress.ip_network(block, strict=False)
    /// .subnet_of(range)` for the six documented ranges.
    #[test]
    fn scope_is_private_only_for_a_block_wholly_inside_a_private_range() {
        for (cidr, private) in [
            // The default route and other blocks that start at 0.0.0.0.
            ("0.0.0.0/0", false),
            ("0.0.0.0/1", false),
            ("0.0.0.0/8", false),
            ("0.0.0.0/32", false),
            ("8.8.8.8/1", false),
            ("1.2.3.4/7", false),
            // Each range, and the next larger block, which is only partly private.
            ("10.0.0.0/8", true),
            ("10.0.0.0/7", false),
            ("172.16.0.0/12", true),
            ("172.16.0.0/11", false),
            ("192.168.0.0/16", true),
            ("192.168.0.0/15", false),
            ("127.0.0.0/8", true),
            ("127.0.0.0/7", false),
            ("169.254.0.0/16", true),
            ("169.254.0.0/15", false),
            ("100.64.0.0/10", true),
            ("100.64.0.0/9", false),
            // Last address inside a range, first one after it.
            ("172.31.255.255/32", true),
            ("172.32.0.0/32", false),
            ("100.127.255.255/32", true),
            ("100.128.0.0/32", false),
        ] {
            let text = calculate(cidr, "text").unwrap();
            let scope = if private { "Private" } else { "Public" };
            assert!(text.ends_with(&format!("Scope:              {scope}")), "{cidr}: {text}");
            let json: serde_json::Value =
                serde_json::from_str(&calculate(cidr, "json").unwrap()).unwrap();
            assert_eq!(json["is_private"], private, "{cidr}");
        }
    }

    /// RFC 4632 section 3.1: the prefix length is a decimal number. Python's
    /// `ipaddress` also refuses a sign and reads "08" as 8.
    #[test]
    fn prefix_is_digits_only_and_echoed_in_canonical_form() {
        for bad in ["10.0.0.0/+8", "10.0.0.0/-8", "10.0.0.0/", "2001:db8::/+48", "10.0.0.0/8.0"] {
            let err = calculate(bad, "text").unwrap_err();
            assert!(err.starts_with("invalid prefix length"), "{bad}: {err}");
        }
        for (typed, canonical) in [
            ("10.0.0.0/08", "10.0.0.0/8"),
            ("192.168.1.0 /24", "192.168.1.0/24"),
            ("192.168.1.0\n/ 24", "192.168.1.0/24"),
            ("192.168.1.130/26", "192.168.1.130/26"),
            ("2001:DB8::/048", "2001:DB8::/48"),
        ] {
            let text = calculate(typed, "text").unwrap();
            assert_eq!(text.lines().next().unwrap(), format!("CIDR:               {canonical}"));
            let json: serde_json::Value =
                serde_json::from_str(&calculate(typed, "json").unwrap()).unwrap();
            assert_eq!(json["input"], canonical);
        }
    }

    /// Mask and prefix pairs from the table in RFC 1878 (/24, /20, /25) and from
    /// Python's `ip_network(...).netmask` / `.hostmask`.
    #[test]
    fn dotted_masks_point_to_the_prefix_form() {
        for (typed, hint) in [
            ("192.168.1.0/255.255.255.0", "netmask 255.255.255.0: 192.168.1.0/24"),
            ("192.168.1.0 255.255.255.0", "netmask 255.255.255.0: 192.168.1.0/24"),
            ("172.16.0.0/255.255.240.0", "netmask 255.255.240.0: 172.16.0.0/20"),
            ("10.0.0.0/255.255.255.128", "netmask 255.255.255.128: 10.0.0.0/25"),
            ("10.0.0.1/255.255.255.255", "netmask 255.255.255.255: 10.0.0.1/32"),
            ("10.0.0.1/0.0.0.0", "netmask 0.0.0.0: 10.0.0.1/0"),
            ("10.0.0.0/0.0.0.255", "wildcard mask 0.0.0.255: 10.0.0.0/24"),
            ("10.0.0.0/255.0.255.0", "255.0.255.0 is not a valid netmask"),
        ] {
            let err = calculate(typed, "text").unwrap_err();
            assert!(err.contains(hint), "{typed}: {err}");
        }
    }

    #[test]
    fn errors_say_what_to_type_instead() {
        for (typed, hint) in [
            ("192.168.1.1", "192.168.1.1/32 for this single address"),
            ("2001:db8::1", "2001:db8::1/128 for this single address"),
            ("10.0/8", "all four numbers"),
            ("10/8", "all four numbers"),
            ("10.0.0./8", "all four numbers"),
            ("192.168.001.0/24", "without leading zeros"),
            ("192.168.256.0/24", "0 to 255"),
            ("/24", "not a valid IPv4 or IPv6 address"),
            ("example.com/24", "not a valid IPv4 or IPv6 address"),
        ] {
            let err = calculate(typed, "text").unwrap_err();
            assert!(err.contains(hint), "{typed}: {err}");
        }
    }

    #[test]
    fn errors_do_not_echo_long_input() {
        let long = "\u{e9}".repeat(50_000);
        for (input, format) in [
            (long.clone(), "text"),
            (format!("10.0.0.0/{long}"), "text"),
            (format!("2001:db8::/{long}"), "text"),
            (format!("{long}/24"), "text"),
            ("10.0.0.0/8".to_string(), long.as_str()),
        ] {
            let err = calculate(&input, format).unwrap_err();
            assert!(err.contains("(shortened)"), "{err}");
            assert!(err.chars().count() < 250, "{} characters", err.chars().count());
        }
    }
}
