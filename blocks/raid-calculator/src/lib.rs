//! gizza-ai/raid-calculator: usable capacity and fault tolerance of a RAID array.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_raid_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    disks: String,
    #[serde(default, deserialize_with = "text")]
    level: String,
    #[serde(default, deserialize_with = "text")]
    groups: String,
}

/// A bare number reaches core as text: level 6 is fine, and disks 6 gets the advice to add a size.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string().trim_end_matches(".0").to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("disks must be one text such as \"6x4TB\" or \"4 TB, 4 TB, 8 TB\", level a text such as \"6\", and groups a whole number")),
    }
}

#[derive(Serialize)]
#[serde(untagged)]
enum Resp {
    One {
        #[serde(flatten)]
        layout: Layout,
        #[serde(flatten)]
        array: Array,
        notes: Vec<String>,
    },
    All {
        #[serde(flatten)]
        array: Array,
        levels: Vec<Row>,
        notes: Vec<String>,
    },
}

#[derive(Serialize)]
struct Array {
    disks: u64,
    disk_sizes: String,
    counted_disk_size_tb: f64,
    raw_tb: f64,
    raw_tib: f64,
    unused_tb: f64,
}

#[derive(Serialize)]
struct Layout {
    level: String,
    valid: bool,
    usable_tb: f64,
    usable_tib: f64,
    usable_bytes: u64,
    may_fail_guaranteed: u64,
    may_fail_best_case: u64,
    may_fail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    groups: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    disks_per_group: Option<u64>,
    redundancy_tb: f64,
    usable_percent: f64,
    calculation: String,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Row {
    Valid(Layout),
    Invalid { level: String, valid: bool, reason: String },
}

impl From<core::Layout> for Layout {
    fn from(l: core::Layout) -> Self {
        let grouped = l.groups > 1;
        Layout {
            level: l.level.name(),
            valid: true,
            usable_tb: core::tb(l.usable),
            usable_tib: core::tib(l.usable),
            // At most 1000 disks of 500 TB, which fits.
            usable_bytes: l.usable as u64,
            may_fail_guaranteed: l.guaranteed,
            may_fail_best_case: l.best_case,
            may_fail: l.may_fail,
            groups: grouped.then_some(l.groups),
            disks_per_group: grouped.then_some(l.disks_per_group),
            redundancy_tb: core::tb(l.redundancy),
            usable_percent: l.efficiency,
            calculation: l.calculation,
        }
    }
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let groups = core::read_groups(&a.groups).map_err(SkillError::InvalidArgs)?;
    let core::Answer { array, outcome, notes } = core::calculate(&a.level, &a.disks, groups).map_err(SkillError::InvalidArgs)?;
    let array = Array {
        disks: array.disks,
        disk_sizes: array.description,
        counted_disk_size_tb: core::tb(array.smallest),
        raw_tb: core::tb(array.raw),
        raw_tib: core::tib(array.raw),
        unused_tb: core::tb(array.unused),
    };
    Ok(match outcome {
        core::Outcome::One(l) => Resp::One { layout: l.into(), array, notes },
        core::Outcome::All(rows) => {
            let row = |(level, r): core::Row| match r {
                Ok(l) => Row::Valid(l.into()),
                Err(reason) => Row::Invalid { level: level.name(), valid: false, reason },
            };
            Resp::All { array, levels: rows.into_iter().map(row).collect(), notes }
        }
    })
}

const DISKS: &str = "The disks of the array with their size. Forms: \"6x4TB\" (6 disks of 4 TB), \"4 TB x 6\", a list \"4 TB, 4 TB, 8 TB\", \"4, 4, 8 TB\" (the last unit counts for all; only for sizes that differ at most 50 times), \"2x4TB, 1x8TB\" or \"2x4TB + 8TB\"; also one per line. Units: MB, GB, TB (powers of 1000, as on the box) and MiB, GiB, TiB (powers of 1024); a size read in Windows is TiB, although it says TB. Mixed sizes all count as the smallest. Leave out hot spares. Errors: no unit (\"6x4\"), \"4T\" (TB or TiB?), a comma between two digits such as \"3,84 TB\" or \"1,920 GB\" (write 3.84 TB or 1920 GB; only a list of three or more small whole numbers such as \"4,4,8 TB\" is read as a list, with a note), and other words. At most 1000 disks of 1 MB to 500 TB each, and 10,000 characters.";
const LEVEL: &str = "The RAID level: 0, 1, 5, 6, 10, 50 or 60, or all (the default) to compare them. \"RAID 6\" and \"1+0\" work too. Smallest number of disks: 2 for RAID 0 and 1, 3 for RAID 5, 4 for RAID 6, 4 and even for RAID 10, 6 for RAID 50 (3 per group), 8 for RAID 60 (4 per group). RAID 1 copies the same data to all disks; for mirrored pairs use 10. Not covered: RAID 0+1, 1E, JBOD, and Synology SHR, ZFS RAID-Z and Unraid, which follow rules of their own.";
const GROUPS: &str = "For RAID 50 and 60 only: the number of equal RAID 5 or RAID 6 groups that are striped together, from 2 to 333, such as 2. The disks must divide evenly, with at least 3 (RAID 50) or 4 (RAID 60) in each group. Without it, the fewest possible groups are used, and the notes say so (with one level chosen, they also give the capacity for other numbers). For other levels it is not used.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("disks").required().describe(DISKS))
        .param(Param::enumv("level", core::Level::KEYS).default("all").describe(LEVEL))
        .param(Param::integer("groups").min(2.0).max(core::MAX_GROUPS as f64).describe(GROUPS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/raid-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the usable capacity and fault tolerance of a RAID 0, 1, 5, 6, 10, 50 or 60 array.",
    skill(
        description = "Calculate the usable capacity, redundancy and fault tolerance of a RAID 0, 1, 5, 6, 10, 50 or 60 array from its disks, or compare all these levels. Example: disks=\"6x4TB\", level=\"6\" gives 16 TB = 14.55 TiB, any 2 disks may fail. Example: disks=\"8x4TB\", level=\"50\", groups=2 gives 24 TB. Disks can differ in size (\"4, 4, 8 TB\"); all count as the smallest. The result has usable and raw capacity in TB (1000s, as on the box) and TiB (1024s, what Windows shows as TB), the disks that may fail for certain (may_fail_guaranteed) and at best (may_fail_best_case), the calculation and notes. Show both TB and TiB, and the notes that matter: they say which reading or number of groups was used. A layout that is not possible is an error that says what it needs; in the comparison it has valid = false and a reason. It does not cover rebuild times, failure probabilities, performance, hot spares, or Synology SHR, ZFS RAID-Z and Unraid.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "raid-calculator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(body: Value) -> Result<Value, String> {
        let args: Args = serde_json::from_value(body).map_err(|e| e.to_string())?;
        run(args).map(|r| serde_json::to_value(r).unwrap()).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn schema() {
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(schema["additionalProperties"], json!(false));
        assert_eq!(schema["required"], json!(["disks"]));
        assert_eq!(schema["properties"]["level"]["enum"], json!(["all", "0", "1", "5", "6", "10", "50", "60"]));
        assert_eq!(schema["properties"]["level"]["default"], json!("all"));
        assert_eq!(schema["properties"]["groups"]["type"], json!("integer"));
    }

    // Every form and every error that the descriptions promise
    #[test]
    fn described_forms() {
        for disks in ["6x4TB", "4 TB x 6", "4 TB, 4 TB, 8 TB", "4, 4, 8 TB", "2x4TB, 1x8TB", "2x4TB + 8TB", "4 TB\n4 TB", "4,4,8 TB", "2x500 GiB"] {
            assert!(call(json!({ "disks": disks })).is_ok(), "{disks}");
        }
        for disks in ["6x4", "6x4T", "3,84 TB", "1,920 GB", "6x4TB disks"] {
            assert!(call(json!({ "disks": disks })).is_err(), "{disks}");
        }
        for level in [json!("RAID 6"), json!("1+0"), json!(6), json!(6.0), json!(null), json!("")] {
            assert!(call(json!({ "disks": "6x4TB", "level": level })).is_ok(), "{level}");
        }
        for (level, disks) in [("0", 2), ("1", 2), ("5", 3), ("6", 4), ("10", 4), ("50", 6), ("60", 8)] {
            assert!(call(json!({ "disks": format!("{disks}x4TB"), "level": level })).is_ok());
            assert!(call(json!({ "disks": format!("{}x4TB", disks - 1), "level": level })).is_err());
        }
    }

    // Values of the order for this tool
    #[test]
    fn one_level() {
        let r = call(json!({ "disks": "6x4TB", "level": "10" })).unwrap();
        assert_eq!((&r["valid"], &r["usable_tb"], &r["usable_tib"]), (&json!(true), &json!(12.0), &json!(10.91393642)));
        assert_eq!((&r["may_fail_guaranteed"], &r["may_fail_best_case"]), (&json!(1), &json!(3)));
        assert!(r.get("groups").is_none());
        for groups in [json!(2), json!("2"), json!(2.0)] {
            let r = call(json!({ "disks": "8x4TB", "level": "60", "groups": groups })).unwrap();
            assert_eq!((&r["usable_bytes"], &r["groups"], &r["disks_per_group"]), (&json!(16_000_000_000_000u64), &json!(2), &json!(4)));
        }
    }

    #[test]
    fn all_levels() {
        let r = call(json!({ "disks": "4, 4, 8 TB" })).unwrap();
        assert_eq!((&r["disks"], &r["raw_tb"], &r["unused_tb"]), (&json!(3), &json!(16.0), &json!(4.0)));
        assert_eq!((&r["levels"][2]["level"], &r["levels"][2]["usable_tb"]), (&json!("RAID 5"), &json!(8.0)));
        assert_eq!(r["levels"][3], json!({ "level": "RAID 6", "valid": false, "reason": "needs at least 4 disks; there are 3" }));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "missing field `disks`"),
            (json!({ "disks": 6 }), "has no unit"),
            (json!({ "disks": ["4 TB", "4 TB"] }), "disks must be one text"),
            (json!({ "disks": "6x4TB", "level": "6", "spares": 1 }), "unknown field `spares`"),
            (json!({ "disks": "6x4TB", "level": "50", "groups": 2.5 }), "is not a whole number"),
            (json!({ "disks": "6x4TB", "level": "60" }), "RAID 60 needs at least 8 disks"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
