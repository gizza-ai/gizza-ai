//! gizza-ai/ip-in-cidr-checker: which IP addresses fall inside which networks.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use gizza_ai_ip_in_cidr_checker_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

fn yes() -> bool {
    true
}

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    addresses: String,
    #[serde(default)]
    networks: String,
    #[serde(default = "yes")]
    match_mapped: bool,
}

/// Like block_utils::run_skill, but the result is written directly. That one builds
/// a serde_json::Value first, which for the largest lists does not fit in the
/// memory of a block.
fn respond(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    #[derive(Serialize)]
    struct Response {
        result: core::Outcome,
    }
    let a: Args = serde_json::from_slice(body).invalid_args("ip-in-cidr-checker")?;
    let result = core::calculate(&a.addresses, &a.networks, a.match_mapped).map_err(SkillError::InvalidArgs)?;
    drop(a);
    serde_json::to_vec(&Response { result }).map_err(|e| SkillError::Serialize(format!("serialize result: {e}")))
}

const ADDRESSES: &str = "The IP addresses to test, IPv4 and IPv6 mixed, one per line, such as \"192.168.1.130\" or \"2001:db8::1\". Commas, semicolons and spaces between addresses also work. At most 5000 addresses and 500000 bytes. A port (1.2.3.4:80, [::1]:443), square brackets, a zone (%eth0), a prefix length after a host address (10.0.0.5/24) and text after the address are left out, with a note. Lines that start with #, ; or // are skipped. Refused, with a reason: numbers with a leading zero (010.1.1.1, which some programs read as octal), short forms (10.1), plain integers, DNS names, ranges and whole networks (10.0.0.0/24). One wrong entry does not stop the others.";
const NETWORKS: &str = "The networks to test against, IPv4 and IPv6 mixed, one per line, each with an optional label after it, such as \"10.0.0.0/8 office\". Forms: CIDR block (192.168.1.0/24, 2001:db8::/32), start-end range (10.0.0.5-10.0.0.20, or 10.0.0.5-20 for the last number only) and IPv4 address with netmask (10.0.0.0 255.0.0.0 or 10.0.0.0/255.0.0.0); a wildcard mask such as 0.0.0.255 works too. At most 2000 networks and 500000 bytes; a label is cut to 100 characters. An address with host bits set (192.168.1.130/26) stands for the network that contains it (192.168.1.128/26), with a note. An address without prefix length is that single address (/32 or /128), with a note. Lines that start with #, ; or // are skipped. Refused, with a reason: a prefix length above 32 (IPv4) or 128 (IPv6), a netmask that is not contiguous, a range whose end is before its start, short forms (10/8), wildcards (10.0.0.*) and two addresses on one line without a hyphen. A refused network is not tested; the others are.";
const MATCH_MAPPED: &str = "Whether an IPv4-mapped IPv6 address such as ::ffff:192.0.2.1, which is the same host as 192.0.2.1, is also tested against the IPv4 networks. true (default): against the IPv4 and the IPv6 networks, with a note. false: only against the IPv6 networks. An IPv4 address never matches an IPv6 network, whatever the setting.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("addresses").required().describe(ADDRESSES))
        .param(Param::string("networks").required().describe(NETWORKS))
        .param(Param::boolean("match_mapped").default(true).describe(MATCH_MAPPED))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct IpInCidrChecker;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/ip-in-cidr-checker",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Test whether IP addresses fall inside CIDR blocks or ranges, and which one",
    skill(
        description = "Test one or many IP addresses against one or many networks (CIDR blocks, start-end ranges, address with netmask), IPv4 and IPv6, for example to check an allowlist, a firewall rule or a log. Returns text (a summary), inside_count, outside_count, invalid_address_count, invalid_network_count and addresses, with one entry per address in the order given: line, input, address, version, inside (true, false, or null if it could not be read), most_specific (the smallest matching network, which for CIDR blocks is the one with the longest prefix; the first in the list if several have the same size), match_count, matches (every matching network, smallest first, each with line, network and label), error and notes. Also networks (line, input, network, label, version, prefix, null for a range that is not one block, first, last, matched_addresses, error, notes), unmatched (the addresses in no listed network), overlaps (pairs of networks with relation same, inside or partial: network lies inside other), overlap_count and notes. The network address and the broadcast address count as inside. 0.0.0.0/0 holds every IPv4 address but no IPv6 address; ::/0 holds every IPv6 address. If there are more than 25000 matches in total (fewer with long labels), only the most specific ones are listed per address, and a note says how many; match_count stays exact. At most 500 overlaps are listed. Read the notes: they say how unclear input was read, and if invalid_network_count is above 0, inside false covers only the networks that were read. Not included: DNS names, location or owner of an address, merging networks. To list the addresses of a network use ip-range-expand, for the properties of one network cidr-calculator, to find addresses in text extract-ip-addresses.",
        parameters = schema_json()
    ),
)]
impl IpInCidrChecker {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match respond(&body) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "addresses": { "type": "string", "description": ADDRESSES },
                "networks": { "type": "string", "description": NETWORKS },
                "match_mapped": { "type": "boolean", "default": true, "description": MATCH_MAPPED }
            },
            "required": ["addresses", "networks"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = respond(args.to_string().as_bytes()).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // Python: ip_address("192.168.1.130") in ip_network("192.168.1.130/26", strict=False) is True.
        let lan = json!({ "line": 1, "network": "192.168.1.128/26", "label": "lan" });
        assert_eq!(
            call(json!({ "addresses": "192.168.1.130\n8.8.8.8", "networks": "192.168.1.130/26 lan" })).unwrap(),
            json!({
                "text": "1 of 2 addresses is inside a listed network, 1 is in none.",
                "inside_count": 1, "outside_count": 1, "invalid_address_count": 0, "invalid_network_count": 0,
                "addresses": [
                    { "line": 1, "input": "192.168.1.130", "address": "192.168.1.130", "version": "IPv4", "inside": true,
                      "most_specific": lan, "match_count": 1, "matches": [lan], "error": null, "notes": [] },
                    { "line": 2, "input": "8.8.8.8", "address": "8.8.8.8", "version": "IPv4", "inside": false,
                      "most_specific": null, "match_count": 0, "matches": [], "error": null, "notes": [] }
                ],
                "networks": [{
                    "line": 1, "input": "192.168.1.130/26 lan", "network": "192.168.1.128/26", "label": "lan", "version": "IPv4", "prefix": 26,
                    "first": "192.168.1.128", "last": "192.168.1.191", "matched_addresses": 1, "error": null,
                    "notes": ["192.168.1.130/26 has host bits set. Used the network that contains it, 192.168.1.128/26."]
                }],
                "unmatched": ["8.8.8.8"], "overlap_count": 0, "overlaps": [], "notes": []
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(ADDRESSES.contains(&format!("At most {} addresses and {} bytes", core::MAX_ADDRESSES, core::MAX_BYTES)));
        assert!(NETWORKS.contains(&format!("At most {} networks and {} bytes; a label is cut to {} characters", core::MAX_NETWORKS, core::MAX_BYTES, core::MAX_LABEL)));
        assert_eq!((core::MAX_LISTED, core::MAX_OVERLAPS), (25_000, 500));
        let mapped = |on: bool| call(json!({ "addresses": "::ffff:192.0.2.1", "networks": "192.0.2.0/24", "match_mapped": on })).unwrap()["inside_count"].clone();
        assert_eq!((mapped(true), mapped(false)), (json!(1), json!(0)));
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("No address in addresses"));
        assert!(call(json!({ "addresses": "10.0.0.1" })).unwrap_err().contains("No network in networks"));
        assert!(call(json!({ "addresses": "10.0.0.1", "network": "10.0.0.0/8" })).unwrap_err().contains("unknown field `network`"));
    }
}
