//! gizza-ai/cidr-merge: the smallest list of CIDR blocks for a list of networks.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use gizza_ai_cidr_merge_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    networks: String,
    #[serde(default)]
    subtract: String,
    #[serde(default)]
    format: String,
    #[serde(default)]
    show_supernet: bool,
}

/// Like block_utils::run_skill, but the result is written directly. That one builds a
/// serde_json::Value first, which takes too much of a block's memory for the longest lists.
fn respond(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    #[derive(Serialize)]
    struct Response {
        result: core::Outcome,
    }
    let a: Args = serde_json::from_slice(body).invalid_args("cidr-merge")?;
    let result = core::calculate(&a.networks, &a.subtract, &a.format, a.show_supernet).map_err(SkillError::InvalidArgs)?;
    drop(a);
    serde_json::to_vec(&Response { result }).map_err(|e| SkillError::Serialize(format!("serialize result: {e}")))
}

const NETWORKS: &str = "The list to merge, IPv4 and IPv6 mixed, one entry per line, such as \"192.168.0.0/24\". Forms: CIDR block (10.0.0.0/8, 2001:db8::/32), single address (10.0.0.5, which is /32, or /128 for IPv6), start-end range (10.0.0.5-10.0.0.20, or 10.0.0.5-20 for the last number only; \"10.0.0.5 to 10.0.0.20\" only without other text, because in a firewall rule \"from A to B\" is a source and a destination), IPv4 address with netmask or wildcard mask (10.0.0.0 255.0.0.0, 10.0.0.0/255.0.0.0, 10.0.0.0 0.255.255.255, 10.0.0.0 netmask 0xff000000), and 10.0.0.* or 10.0.*.*. Commas, semicolons and spaces between entries also work, but a line with only two addresses in ascending order (\"10.0.0.1, 10.0.0.5\") is refused, because it can also be the start and end columns of a range: write 10.0.0.1-10.0.0.5, or one address per line, or [10.0.0.1, 10.0.0.5]. An arrow (A -> B) is not a range: both are entries, with a remark. Ports (10.0.0.1:80, 10.0.0.1:80-90) are left out, with a remark. At most 50000 entries on at most 50000 lines, and 4000000 bytes. Host bits are cleared: 10.0.0.5/24 is read as 10.0.0.0/24, with a remark. List marks, quotes, and firewall or route text around one network per line (\"deny from 10.0.0.0/8\", \"10.0.0.0/8 via 192.168.1.1\") are left out, with a note; a next hop behind via, gw or ip route is not merged. Comments behind # or //, and lines that start with #, ;, // or ! and a space, are skipped. Refused, with a reason: numbers with a leading zero (010.0.0.1, which some programs read as octal), short forms (10/8), a netmask with gaps, a range whose end is before its start, a loose number behind an entry (\"10.0.0.0 24\", \"10.0.0.0/2 4\", \"10.0.0.1-3,5\"), DNS names, an address directly after ! or -, or after except or minus (put it in subtract), and lines with several addresses and other text, except where the text only begins a list (\"allow from A B\", \"name: A, B\", \"name = A, B\", \"{ A, B }\"). A refused entry is missing from the result; the others are still merged.";
const SUBTRACT: &str = "Networks to take out of the merged list, in the same forms and with the same limits as networks, such as \"10.1.0.0/16\". Blocks that are hit are split, so the result covers exactly the rest. Default: empty. An entry that is not in networks takes nothing away, with a note. Check invalid: an entry of subtract that could not be read was not taken away.";
const FORMAT: &str = "How the result is listed. cidr (default): 10.0.0.0/23. range: first and last address, 10.0.0.0-10.0.1.255, with neighbours joined, so never longer than the CIDR list. netmask: 10.0.0.0 255.255.254.0; IPv6 blocks keep their prefix length. addresses: expands the result to every single address, network and broadcast address included, at most 65536. cidr and netmask list at most 100000 blocks. A larger result is an error, not a cut list.";
const SUPERNET: &str = "Whether to also name, for IPv4 and for IPv6, the smallest single block around the whole result (a loose summary route), with the number of addresses in it that are not in the result. It is given separately in supernets and never used in list. Default: false.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("networks").required().describe(NETWORKS))
        .param(Param::string("subtract").default("").describe(SUBTRACT))
        .param(Param::enumv("format", core::FORMATS).default("cidr").describe(FORMAT))
        .param(Param::boolean("show_supernet").default(false).describe(SUPERNET))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct CidrMerge;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/cidr-merge",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Merge IP addresses, CIDR blocks and ranges into the smallest list of CIDR blocks",
    skill(
        description = "Merge (aggregate, summarize) a list of IPv4 and IPv6 addresses, CIDR blocks and ranges into the smallest list of CIDR blocks that covers exactly the same addresses, never more. Optionally subtract a second list, or expand the result to single addresses. For firewall rules, allowlists, blocklists and route tables. Returns text (a summary) and list, the result in the chosen format, IPv4 first and in order of address; an empty list means that subtract took everything away. Also entry_count and subtract_count (entries read), block_count, ipv4_blocks, ipv6_blocks, ipv4_addresses, ipv6_addresses, removed_ipv4_addresses and removed_ipv6_addresses (the IPv6 counts are strings of digits, because they can be as large as 2^128). duplicate_count, inside_count and partial_count say how many entries of networks repeat another one, lie inside another one, or overlap one partly; overlaps names them with line, network, relation, other_line and other. Entries that only touch are not overlaps. invalid_count and invalid (list, line, input, message) are the entries that could not be read: they are not in the result, so tell the user. reading_count and readings (same fields) say how unclear entries were read, such as host bits, ports or 10.0.0.5-20; notes say what was left out or skipped. text gives only the number of these, so check readings and notes too, and tell the user about a guess that matters. supernets is filled only with show_supernet. At most 500 invalid entries, readings and overlaps are listed each; the counts are exact. 192.168.1.0/24 and 192.168.2.0/24 stay two blocks, because a /23 must start at an even third number. IPv4 and IPv6 are never merged with each other, also not ::ffff:10.0.0.0/104. Not included: next hops, AS numbers, DNS and owner lookups. To test whether addresses are in a list use ip-in-cidr-checker, for addresses in free text extract-ip-addresses, for the properties of one network cidr-calculator, for a single range ip-range-to-cidr, and to count or list the addresses of a single block or range ip-range-expand.",
        parameters = schema_json()
    ),
)]
impl CidrMerge {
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
                "networks": { "type": "string", "description": NETWORKS },
                "subtract": { "type": "string", "default": "", "description": SUBTRACT },
                "format": { "type": "string", "enum": ["cidr", "range", "netmask", "addresses"], "default": "cidr", "description": FORMAT },
                "show_supernet": { "type": "boolean", "default": false, "description": SUPERNET }
            },
            "required": ["networks"],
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
        // Python: collapse_addresses gives 10.0.0.0/23 and 10.0.2.0/24.
        assert_eq!(
            call(json!({ "networks": "10.0.0.0/24\n10.0.1.0/24\n10.0.2.0/24\n10.0.1.128/25\n10.0.0.300", "show_supernet": true })).unwrap(),
            json!({
                "text": "4 entries became 2 CIDR blocks with 768 IPv4 addresses. Found 1 entry inside another. 1 entry could not be read and is missing from the result.",
                "format": "cidr", "list": ["10.0.0.0/23", "10.0.2.0/24"],
                "entry_count": 4, "subtract_count": 0, "block_count": 2, "ipv4_blocks": 2, "ipv6_blocks": 0,
                "ipv4_addresses": 768, "ipv6_addresses": "0", "removed_ipv4_addresses": 0, "removed_ipv6_addresses": "0",
                "duplicate_count": 0, "inside_count": 1, "partial_count": 0,
                "overlaps": [{ "line": 4, "network": "10.0.1.128/25", "relation": "inside", "other_line": 2, "other": "10.0.1.0/24" }],
                "invalid_count": 1,
                "invalid": [{ "list": "networks", "line": 5, "input": "10.0.0.300", "message": "300 in the address is above 255." }],
                "reading_count": 0, "readings": [],
                "supernets": [{ "version": "IPv4", "block": "10.0.0.0/22", "extra_addresses": "256" }],
                "notes": []
            })
        );
    }

    #[test]
    fn descriptions_name_the_limits() {
        let limits = format!("At most {} entries on at most {} lines, and {} bytes", core::MAX_ENTRIES, core::MAX_LINES, core::MAX_BYTES);
        assert!(NETWORKS.contains(&limits));
        assert!(FORMAT.contains(&format!("at most {}.", core::MAX_ADDRESSES)) && FORMAT.contains(&format!("at most {} blocks", core::MAX_BLOCKS)));
        assert_eq!(core::MAX_DETAILS, 500);
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("There is no network in networks"));
        assert!(call(json!({ "networks": "10.0.0.0/8", "exclude": "10.1.0.0/16" })).unwrap_err().contains("unknown field `exclude`"));
        assert!(call(json!({ "networks": "10.0.0.0/8", "format": "json" })).unwrap_err().contains("Use one of cidr, range, netmask, addresses"));
    }
}
