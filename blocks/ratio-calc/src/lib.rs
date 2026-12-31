//! gizza-ai/ratio-calc: exact ratios and proportions. Thin wrapper: the chat schema is
//! single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_ratio_calc_core as core;
use serde::Deserialize;
use wafer_sdk::*;

/// The schema asks for text, because 0.10 and 3/4 are not JSON numbers. A plain number is clear too.
#[derive(Deserialize)]
#[serde(untagged)]
enum Amount {
    Text(String),
    Number(serde_json::Number),
}

impl Amount {
    fn text(self) -> String {
        match self {
            Amount::Text(s) => s,
            Amount::Number(n) => n.to_string(),
        }
    }
}

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    ratio: String,
    #[serde(default)]
    split: Option<Amount>,
    #[serde(default)]
    decimals: Option<f64>,
    #[serde(default)]
    scale_to: Option<Amount>,
    #[serde(default)]
    scale_term: Option<f64>,
}

fn run(a: Args) -> Result<core::Solution, SkillError> {
    let (split, scale_to) = (a.split.map(Amount::text), a.scale_to.map(Amount::text));
    core::solve(&core::Request {
        ratio: &a.ratio,
        split: split.as_deref(),
        decimals: a.decimals,
        scale_to: scale_to.as_deref(),
        scale_term: a.scale_term,
    })
    .map_err(SkillError::InvalidArgs)
}

const RATIO: &str = "One ratio with 2 to 20 terms, such as \"1920:1080\", \"4:6:8\", \"1.5:2\", \"3/4:1/2\", \"1 1/4 to 2 3/8\", \"16x9\" or \"3/4\" (3 to 4), or a proportion to solve, such as \"3:4 = 9:x\", \"x/63 = 4/7\" or \"1:2:3 = x:8:y\". The unknown can be in any place: one letter or ?. Two known ratios, \"4:9 = 12:28\", are compared. “::” or “as” can replace “=” (3 is to 4 as 9 is to x). If a side has another ratio sign, / makes a fraction; otherwise one / is the ratio sign. Decimals need a point and are exact; 0.1(6) means 0.1666... Zero and negative terms are allowed, but not only zeros. Rejected with a hint: 1,500 (write 1500; 1,234,567 is accepted), 1/2/3, 1 in 4 (part of a whole, or 1:4?), 3-4, 2x, the same letter twice, units (convert to one unit first), percent and currency signs. At most 2000 characters; a number, also above and below a fraction bar, has at most 40 digits.";
const SPLIT: &str = "Amount to split by the ratio, such as \"120\" (120 in 2:3 is 48 and 72), \"99.50\" or \"$100\". This is the whole amount; if you know one share, use scale_to. A currency sign ($ € £ and others) sets decimals to 2 (¥ ₩ ¢ to 0, ₿ to 8) unless decimals is given. No units, and no negative terms next to positive ones in the ratio. Not together with a proportion (=).";
const DECIMALS: &str = "Decimal places for the shares of split, 0 to 10, such as 2 for money. The rounded shares always add up to the amount: they are rounded down, and what is left goes to the largest remainders, first terms first if equal. The amount must not have more decimals than this. Leave out for exact shares. Not used without split.";
const SCALE_TO: &str = "Scale the ratio so that one term gets this value, such as \"1080\": 16:9 with term 2 at 1080 is 1920:1080. Also for a split where one share is known; the result has the total. Not 0, no units; a currency sign is ignored. Not together with a proportion (=).";
const SCALE_TERM: &str = "Which term gets the value of scale_to: 1 for the first (default), 2 for the second, up to the number of terms. Not used without scale_to.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("ratio").required().describe(RATIO))
        .param(Param::string("split").describe(SPLIT))
        .param(Param::integer("decimals").min(0.0).max(f64::from(core::MAX_DECIMALS)).describe(DECIMALS))
        .param(Param::string("scale_to").describe(SCALE_TO))
        .param(Param::integer("scale_term").default(1).min(1.0).max(core::MAX_TERMS as f64).describe(SCALE_TERM))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct RatioCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/ratio-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Simplify ratios, solve proportions, and split or scale amounts by a ratio, exactly",
    skill(
        description = "Simplify a ratio of 2 to 20 terms, solve a proportion such as 3:4 = 9:x, check whether two ratios are equal, split an amount by a ratio, or scale a ratio so that one term has a given value. Exact arithmetic without floating point. Returns kind (ratio, proportion or comparison), read_as (how the input was read; check it), simplified (lowest terms), steps, and notes on input that could be read in another way. A ratio also returns terms with percent of the total (6 significant digits), one_to_n and n_to_one (12 significant digits; missing if that term is 0), split.shares and scaled (ratio, terms, total) if asked. A proportion returns unknowns (name, side, term, value) and solved; a comparison returns equal and right_simplified. Each value has exact (a decimal that ends, or a fraction such as 7/3), decimal, and rounded (whether decimal is rounded). With decimals set, split.shares[].decimal are the rounded shares that add up to the amount. For screen sizes and named aspect ratios use aspect-ratio-calc.",
        parameters = schema_json()
    ),
)]
impl RatioCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "ratio-calc", run) {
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
                "ratio": { "type": "string", "description": RATIO },
                "split": { "type": "string", "description": SPLIT },
                "decimals": { "type": "integer", "minimum": 0, "maximum": 10, "description": DECIMALS },
                "scale_to": { "type": "string", "description": SCALE_TO },
                "scale_term": { "type": "integer", "minimum": 1, "maximum": 20, "default": 1, "description": SCALE_TERM }
            },
            "required": ["ratio"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        assert!(RATIO.contains(&format!("At most {} characters", core::MAX_CHARS)));
        assert!(RATIO.contains(&format!("at most {} digits", core::MAX_NUMBER_DIGITS)));
        assert!(RATIO.contains(&format!("2 to {} terms", core::MAX_TERMS)));
        assert!(DECIMALS.contains(&format!("0 to {}", core::MAX_DECIMALS)));
        assert_eq!((core::DIGITS, core::PERCENT_DIGITS), (12, 6));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "ratio-calc", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "ratio": "3:4 = 9:x" })).unwrap(),
            json!({
                "kind": "proportion",
                "read_as": "3 : 4 = 9 : x",
                "simplified": "3:4",
                "unknowns": [{ "name": "x", "side": "right", "term": 2, "value": { "exact": "12", "decimal": "12", "rounded": false } }],
                "solved": "3:4 = 9:12",
                "steps": ["Cross products: 3 × x = 4 × 9", "x = 36 ÷ 3 = 12"],
                "notes": []
            })
        );
        let split = call(json!({ "ratio": "2:1", "split": "10", "decimals": 2 })).unwrap();
        assert_eq!(
            split["split"],
            json!({ "amount": "10", "decimals": 2, "shares": [
                { "exact": "20/3", "decimal": "6.67", "rounded": true },
                { "exact": "10/3", "decimal": "3.33", "rounded": true }
            ] })
        );
        // Numbers instead of text, and null for a blank parameter.
        let v = call(json!({ "ratio": "2:3", "split": 0.5, "scale_to": 4, "decimals": null })).unwrap();
        assert_eq!(v["split"]["shares"][0]["exact"], "0.2");
        assert_eq!(v["scaled"]["ratio"], "4:6");
        assert!(call(json!({ "ratio": "2:3", "splits": "5" })).unwrap_err().contains("unknown field `splits`"));
        assert!(call(json!({ "ratio": "2:3", "split": "5", "decimals": 11 })).unwrap_err().contains("from 0 to 10"));
    }
}
