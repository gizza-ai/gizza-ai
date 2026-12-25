//! gizza-ai/vlsm-subnet-planner: split an IPv4 network into subnets sized by host count. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_vlsm_subnet_planner_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    network: String,
    #[serde(default)]
    hosts: String,
    #[serde(default)]
    spare_percent: Option<f64>,
    #[serde(default)]
    use_31: Option<bool>,
}

fn run(a: Args) -> Result<core::Plan, SkillError> {
    let input = core::Input {
        network: &a.network,
        hosts: &a.hosts,
        spare_percent: a.spare_percent.unwrap_or(0.0),
        use_31: a.use_31.unwrap_or(false),
    };
    core::plan(&input).map_err(SkillError::InvalidArgs)
}

const NETWORK: &str = "The IPv4 network to split, with its size: \"192.168.1.0/24\" or \"192.168.1.0 255.255.255.0\". The size is required. An address inside the network, such as 192.168.1.10/24, is moved to the start of its network, with a note. No IPv6, no ranges, no wildcard masks.";
const HOSTS: &str = "The hosts each subnet needs, one subnet per line or separated by commas or semicolons, with or without a name: \"Sales: 100, Guests: 50, 25\". Count every device that needs an address, including the router; the network and broadcast address are added automatically, so 30 hosts fit a /27 and 31 need a /26. \"/26\" asks for a size instead of a host count (\"Loopback: /32\"). \"WAN: 3x 2\" is three subnets of 2 hosts. Write 1500, not 1,500 (an error if it could also be two subnets), and put a space after commas. A name that ends in a number needs a colon: \"VLAN 10: 50\". At most 500 subnets, 20,000 characters, 40 characters per name; at least 1 host each.";
const SPARE: &str = "Percentage added to every host count for growth, rounded up to whole hosts: 20 turns 50 hosts into 60. Whole number from 0 (default) to 1000. Not added to sizes such as /26, nor to 1 or 2 hosts if use_31 is true. With use_31 false, 2 hosts plus spare need a /29; write /30 for a router link.";
const USE_31: &str = "true gives subnets of 1 or 2 hosts a /31, for point-to-point links between two routers (RFC 3021; both devices must support it), without spare addresses. false (default) gives them a /30.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("network").required().describe(NETWORK))
        .param(Param::string("hosts").required().describe(HOSTS))
        .param(Param::integer("spare_percent").default(0).min(0.0).max(f64::from(core::MAX_SPARE)).describe(SPARE))
        .param(Param::boolean("use_31").default(false).describe(USE_31))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct VlsmSubnetPlanner;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/vlsm-subnet-planner",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Split an IPv4 network into subnets of different sizes from the host counts you need",
    skill(
        description = "Plan variable-length subnets (VLSM): split one IPv4 network into subnets that are each just large enough for a number of hosts, without overlap. Subnets are placed largest first from the start of the network, equal sizes in the order given, so each starts at a multiple of its own size and all free space is at the end. Usable hosts are 2^n - 2 (RFC 950), except in a /31 (2) and a /32 (1). Returns summary, all_fit, subnets (name, requested_hosts, needed_hosts with spare, subnet in CIDR form, mask, first_host, last_host, broadcast, usable_hosts, addresses), not_placed, used_addresses, free_addresses, free_blocks, smallest_network (the smallest size that would hold everything) and notes, which say how unclear input was read. If all_fit is false the plan is incomplete: not_placed lists what has no room. It does not know about addresses already in use, and it always chooses the positions itself. AWS and Azure keep 5 addresses in every subnet instead of 2: add 3 to each host count there. For the details of a single network use cidr-calculator.",
        parameters = schema_json()
    ),
)]
impl VlsmSubnetPlanner {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "vlsm-subnet-planner", run) {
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
                "network": { "type": "string", "description": NETWORK },
                "hosts": { "type": "string", "description": HOSTS },
                "spare_percent": { "type": "integer", "minimum": 0, "maximum": 1000, "default": 0, "description": SPARE },
                "use_31": { "type": "boolean", "default": false, "description": USE_31 }
            },
            "required": ["network", "hosts"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "vlsm-subnet-planner", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    #[test]
    fn response() {
        let r = call(json!({ "network": "10.0.0.0/26", "hosts": "A: 25, B: 40", "spare_percent": 20 })).unwrap();
        assert_eq!(r, json!({
            "summary": "Does not fit: 1 of 2 subnets has no room in 10.0.0.0/26. Together they need 96 addresses, so at least a /25. 64 of 64 addresses used, 0 free.",
            "network": "10.0.0.0/26", "network_addresses": 64, "all_fit": false,
            "subnets": [{
                "name": "B", "requested_hosts": 40, "needed_hosts": 48, "subnet": "10.0.0.0/26", "mask": "255.255.255.192",
                "first_host": "10.0.0.1", "last_host": "10.0.0.62", "broadcast": "10.0.0.63", "usable_hosts": 62, "addresses": 64
            }],
            "not_placed": [{ "name": "A", "requested_hosts": 25, "needed_hosts": 30, "needs": "/27" }],
            "used_addresses": 64, "free_addresses": 0, "free_blocks": [], "smallest_network": "/25", "notes": []
        }));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_SUBNETS, core::MAX_NAME, core::MAX_SPARE), (20_000, 500, 40, 1000));
        let subnets = |hosts: &str, use_31: bool| -> Vec<String> {
            let r = call(json!({ "network": "192.168.1.10 255.255.255.0", "hosts": hosts, "use_31": use_31 })).unwrap();
            assert_eq!((&r["network"], r["notes"][0].is_string()), (&json!("192.168.1.0/24"), true));
            r["subnets"].as_array().unwrap().iter().map(|s| s["subnet"].as_str().unwrap().replace("192.168.1.", "")).collect()
        };
        assert_eq!(subnets("Sales: 100, Guests: 50, 25", false), ["0/25", "128/26", "192/27"]);
        assert_eq!(subnets("30; 31", false), ["0/26", "64/27"]);
        assert_eq!(subnets("WAN: 3x 2\nLoopback: /32\nVLAN 10: 50", false), ["0/26", "64/30", "68/30", "72/30", "76/32"]);
        assert_eq!(subnets("1, 2, 3", true), ["0/29", "8/31", "10/31"]);
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "network is empty"),
            (json!({ "network": "10.0.0.0/8" }), "hosts is empty"),
            (json!({ "network": "10.0.0.0/8", "hosts": "5", "spare_percent": 0.2 }), "could be 0.2% or 20%"),
            (json!({ "network": "10.0.0.0/8", "hosts": "5", "size": 3 }), "unknown field `size`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
