//! gizza-ai/unit-price-compare: which of several offers has the lowest unit price. Thin wrapper:
//! the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_unit_price_compare_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    offers: String,
    #[serde(default)]
    weight_per: String,
    #[serde(default)]
    volume_per: String,
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&a.offers, &a.weight_per, &a.volume_per).map_err(SkillError::InvalidArgs)
}

const OFFERS: &str = "2 to 20 offers, one per line or separated by semicolons: \"500 g for 2.49; 750 g for 3.29\". Each has one price and one amount, in either order; between them: for, @, at, a comma, a colon, a dash or a space. Units: mg, g, kg, oz, lb; ml, cl, dl, L, fl oz, pint, quart, gallon; pieces (pcs, ct), dozen, packs, rolls, sheets, tablets, capsules, pills, eggs, cans, bottles, bags, boxes, bars, pods, washes, loads, diapers, nappies, batteries. \"oz\" is weight: for a drink write \"fl oz\". Fluid ounces, pints, quarts and gallons are US unless \"UK\" is written; with prices in £, a pint, quart or gallon needs US or UK. Multipliers: \"6 x 330 ml for 4.50\" (the price is for all; for the price of one write \"6 x 330 ml, 0.75 each\"), \"500 g, 3 for 5.00\". Pieces: \"3 for 5.00\", \"12 eggs for 3.60\", \"0.30 each\". Shelf prices: \"2.49 per kg\", \"1.99/lb\". The currency sign is optional ($, €, £, 99¢, 99p, USD, CHF and others); all offers must be in one currency. A product name may stand in front with a colon, at most 40 characters: \"Brand A: 500 g for 2.49\". Decimals with a point or a comma (2.49 or 2,49), at most 6; write thousands without a separator: 1,000 g is read as 1000 g with a note, but 1,500 kg and 1.500 g are errors. Above zero; prices and amounts up to 1000000, multipliers up to 10000, at least 0.001 g or ml in total; at most 200 characters per offer and 5000 in total. Errors: fractions (1/2 lb), 1 lb 4 oz, text in brackets, discounts such as \"buy 2 get 1 free\" (write what you get and pay: \"3 x 500 g for 5.00\"). One wrong offer fails the whole call, and the error names it.";
const WEIGHT_PER: &str = "The amount of weight that the unit prices are for. auto: per oz if all weights are in oz or lb, otherwise per 100 g. It does not change the order.";
const VOLUME_PER: &str = "The volume that the unit prices are for. auto: per US fl oz if all volumes are in US units, otherwise per litre. It does not change the order.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("offers").required().describe(OFFERS))
        .param(Param::enumv("weight_per", core::WEIGHT_PER).default("auto").describe(WEIGHT_PER))
        .param(Param::enumv("volume_per", core::VOLUME_PER).default("auto").describe(VOLUME_PER))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct UnitPriceCompare;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/unit-price-compare",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Compare the unit prices of different package sizes and find the cheapest offer",
    skill(
        description = "Compare 2 to 20 offers with different package sizes by unit price (per 100 g, kg, oz, lb; 100 ml, litre, US fl oz; piece) and find the cheapest. Returns text (the answer, a table and notes), currency, groups and notes. There is one group for weight, one for volume and one for each counted thing (pieces, rolls, sheets ...): these are never converted into each other, so each group has its own ranking. A group has kind, per (what unit_price is for), best (numbers of the cheapest offers; more than one is a tie) and offers, cheapest first: rank, offer (position in the input, from 1), name, read_as (how the line was read: check it), price, total_amount with total_unit, unit_price, and best_is_cheaper_by_percent (how much lower the best unit price is than this one). Exact fractions decide the order; unit_price is rounded to 4 decimals, or to more where that is needed. Read the notes: they say how unclear input was read. Quality, deposits, tax and exchange rates are not taken into account.",
        parameters = schema_json()
    ),
)]
impl UnitPriceCompare {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "unit-price-compare", run) {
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
                "offers": { "type": "string", "description": OFFERS },
                "weight_per": { "type": "string", "enum": ["auto", "100g", "kg", "oz", "lb"], "default": "auto", "description": WEIGHT_PER },
                "volume_per": { "type": "string", "enum": ["auto", "100ml", "litre", "us_fl_oz"], "default": "auto", "description": VOLUME_PER }
            },
            "required": ["offers"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "unit-price-compare", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// Python fractions: 2.49/5 and 3.29/7.5 per 100 g, 11.914...%.
    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "offers": "500 g for 2.49; B: 750 g for 3.29" })).unwrap(),
            json!({
                "text": "Best price: B: 750 g for 3.29, 0.4387 per 100 g.\nThat is 11.9% cheaper than 500 g for 2.49, 0.498 per 100 g.\n\nRank  Offer              Per 100 g  Best is cheaper by\n1     B: 750 g for 3.29  0.4387     best\n2     500 g for 2.49     0.498      11.9%",
                "currency": null,
                "groups": [{
                    "kind": "weight", "per": "100 g", "best": [2],
                    "offers": [
                        { "rank": 1, "offer": 2, "name": "B", "read_as": "750 g for 3.29", "price": 3.29, "total_amount": 750.0, "total_unit": "g", "unit_price": 0.4387, "best_is_cheaper_by_percent": 0.0 },
                        { "rank": 2, "offer": 1, "name": null, "read_as": "500 g for 2.49", "price": 2.49, "total_amount": 500.0, "total_unit": "g", "unit_price": 0.498, "best_is_cheaper_by_percent": 11.9 }
                    ]
                }],
                "notes": []
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        let check = |line: &str| call(json!({ "offers": format!("{line}; {line}") }));
        assert!(OFFERS.starts_with(&format!("{} to {} offers", core::MIN_OFFERS, core::MAX_OFFERS)));
        assert!(OFFERS.contains(&format!("at most {} characters per offer and {} in total", core::MAX_LINE, core::MAX_CHARS)));
        let (_, units) = OFFERS.split_once("Units: ").unwrap();
        let units = units.split(". ").next().unwrap();
        for unit in units.split([',', ';', '(', ')']).map(str::trim).filter(|u| !u.is_empty()) {
            assert!(check(&format!("2 {unit} for 2.49")).is_ok(), "{unit}");
        }
        for ok in ["500 g @ 2.49", "500 g at 2.49", "500 g, 2.49", "500 g: 2.49", "500 g - 2.49", "500 g 2.49", "6 x 330 ml for 4.50", "6 x 330 ml, 0.75 each", "500 g, 3 for 5.00", "3 for 5.00", "12 eggs for 3.60", "0.30 each", "2.49 per kg", "1.99/lb", "5 g for 99¢", "5 g for 99p", "5 g for 2 USD", "5 g for 2 CHF", "Brand A: 500 g for 2,49", "1,000 g for 2", "1 UK pint for £1", "10000 x 1000000 g for 1000000", "0.001 g for 0.000001"] {
            assert!(check(ok).is_ok(), "{ok}: {:?}", check(ok));
        }
        for wrong in ["1/2 lb for 2", "1 lb 4 oz for 2", "500 g (1 lb) for 2", "buy 2 get 1 free", "1 pint for £1", "1,500 kg for 2", "1.500 g for 2", "0.0009 g for 1", "1 g for 1000001", "10001 x 1 g for 1"] {
            assert!(check(wrong).is_err(), "{wrong}");
        }
    }

    /// The largest inputs: 20 offers of 200 characters, and numbers at the limits.
    #[test]
    fn largest_inputs_are_accepted() {
        let list: Vec<Value> = serde_json::from_str(include_str!("testdata/worst.json")).unwrap();
        for args in list {
            call(args.clone()).unwrap_or_else(|e| panic!("{args}: {e}"));
        }
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("at least 2 offers"));
        assert!(call(json!({ "offers": "1 g for 1; 2 g for 1", "per": "kg" })).unwrap_err().contains("unknown field `per`"));
        assert!(call(json!({ "offers": "1 g for 1; 2 g for 1", "weight_per": "stone" })).unwrap_err().contains("weight_per must be one of"));
    }
}
