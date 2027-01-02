//! gizza-ai/alcohol-units-calculator: pure alcohol, units and standard drinks. Thin wrapper: the
//! chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_alcohol_units_calculator_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    drinks: String,
    #[serde(default)]
    country: String,
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&a.drinks, &a.country).map_err(SkillError::InvalidArgs)
}

const DRINKS: &str = "1 to 30 lines, one kind of drink per line or separated by semicolons: \"3 x 330 ml at 4.5%; 175 ml wine, 13%\". Each has a size and a strength, and optionally a count in front (3 x, or 3 cans of) from 1 to 1000. Use x or a plural: \"20 pints\", because \"20 pint\" (20 fl oz is a pint) and \"750 bottle of wine\" are errors. Size: a number with ml, cl, dl, L or fl oz (1 ml to 100 litres for one drink), or a name: UK pint (568 ml), US pint (473 ml), half pint, single (25 ml) and double (50 ml), US shot (1.5 fl oz), small, standard or large glass of wine (125, 175, 250 ml), bottle of wine (750 ml). small, standard and large are only for a glass, single and double only for spirits: \"large bottle\" is an error. Common cans are 330, 440 and 500 ml: write the ml. \"a glass\", \"a can\" or \"a shot\" without a size is an error. Strength: % ABV with the % sign, 0 to 96 (\"5%\", not \"0.05\"; \"0.05%\" is read as 0.05%, with a note), or US proof, twice the ABV (\"80 proof\"). Without a country, a pint gives two results, for UK and US pints, and fl oz means US fluid ounces; so write \"UK pint\", \"US pint\", \"12 US fl oz\" or \"20 UK fl oz\", or set country. \"oz\" means fluid ounces. Words such as can, bottle, beer, lager, cider, wine, vodka, gin, whisky are accepted and do not change the result; any other name goes in front, best with a colon and at most 40 characters: \"Guinness: 568 ml at 4.2%\". A name with a number needs the colon (\"Heineken 0.0: 330 ml at 0%\") and the number is only shown; a name that looks like an amount (\"2 pints: ...\") is an error. Decimals with a point; a comma only in a strength (5,2%), in L or dl (1,5 L), with one digit after it in cl or ml (37,5 cl), or after a zero (0,33 L). A Markdown table with units in its cells, and a first line such as \"My drinks tonight:\", are accepted. Errors: 1,500 ml, 1.500 ml, 1 500 ml and 2,50 cl, fractions (1/2), ranges (4-5%), text in brackets, degrees (40°), strength by weight. At most 200 characters per line and 5000 in total. One wrong line fails the whole call, and the error names it.";
const COUNTRY: &str = "Which measures \"pint\", \"fl oz\", \"shot\" and \"proof\" mean when the line does not say it. not_given: two results for a pint, US fluid ounces, US proof, and \"shot\" alone is an error. uk: UK pint and fluid ounces; proof is an error. us: US pint, fluid ounces, 1.5 fl oz shot and proof; the UK names single, double and small, standard or large glass of wine are errors. australia: UK (imperial) fluid ounces; pint, shot, proof and the UK names are errors, so write ml. UK units and US and Australian standard drinks are in every result, whatever you choose.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("drinks").required().describe(DRINKS))
        .param(Param::enumv("country", core::COUNTRIES).default("not_given").describe(COUNTRY))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct AlcoholUnitsCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/alcohol-units-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert drinks into grams of pure alcohol, UK units, US and Australian standard drinks",
    skill(
        description = "Convert one or more drinks (count, size, % ABV or US proof) into pure alcohol in ml and grams, UK units, US standard drinks, Australian standard drinks and the kcal from the alcohol, for each drink and in total. Returns text, results, notes and not_covered. results has one entry, or two if a pint is given without a country: then pints_read_as says UK or US (otherwise null), and you should give both or ask which it is. Each entry has drinks (drink: position from 1, name, read_as: how the line was read, count, volume_ml of one, abv_percent, each: the amounts of one drink, all: of the whole line) and total. Amounts: alcohol_ml, alcohol_g, uk_units, us_standard_drinks, australian_standard_drinks, kcal. One UK unit is 10 ml of pure alcohol, one US standard drink is 0.6 US fl oz (14 g), one Australian standard drink is 10 g; 0.789 g per ml, 7 kcal per g. Amounts have 2 decimals and kcal none, or two digits for very small values; totals are added before rounding. Sugar and mixers are not in the kcal. Read the notes: they say how unclear input was read. Not worked out: blood alcohol, whether someone is fit to drive, and what amount is safe.",
        parameters = schema_json()
    ),
)]
impl AlcoholUnitsCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "alcohol-units-calculator", run) {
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
                "drinks": { "type": "string", "description": DRINKS },
                "country": { "type": "string", "enum": ["not_given", "uk", "us", "australia"], "default": "not_given", "description": COUNTRY }
            },
            "required": ["drinks"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "alcohol-units-calculator", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// NHS: 568 ml at 5.2% is 2.95 units. Python for the rest: 29.536 ml, 23.3039 g, 1.6646, 163.13 kcal.
    #[test]
    fn response_shape() {
        let amounts = json!({ "alcohol_ml": 29.54, "alcohol_g": 23.3, "uk_units": 2.95, "us_standard_drinks": 1.66, "australian_standard_drinks": 2.33, "kcal": 163.0 });
        assert_eq!(
            call(json!({ "drinks": "Lager: UK pint at 5.2%" })).unwrap(),
            json!({
                "text": "Lager: UK pint (568 ml) at 5.2%\n2.95 UK units, 1.66 US standard drinks, 2.33 Australian standard drinks\n29.54 ml = 23.30 g of pure alcohol, 163 kcal from the alcohol\n\nNot worked out here: blood alcohol, whether someone is fit to drive, and what amount is safe.",
                "results": [{
                    "pints_read_as": null,
                    "drinks": [{ "drink": 1, "name": "Lager", "read_as": "UK pint (568 ml) at 5.2%", "count": 1, "volume_ml": 568.0, "abv_percent": 5.2, "each": amounts, "all": amounts }],
                    "total": amounts
                }],
                "notes": [],
                "not_covered": "Not worked out here: blood alcohol, whether someone is fit to drive, and what amount is safe."
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(DRINKS.starts_with(&format!("1 to {} lines", core::MAX_DRINKS)));
        assert!(DRINKS.contains(&format!("At most {} characters per line and {} in total", core::MAX_LINE, core::MAX_CHARS)));
        let check = |line: &str, country: &str| call(json!({ "drinks": line, "country": country }));
        for ok in [
            "3 x 330 ml at 4.5%; 175 ml wine, 13%", "3 cans of 330 ml 5%", "1000 x 1 ml 5%", "100 L 5%", "2 dl 5%", "4 cl 40%", "half pint 4%", "single 40%", "double 40%", "US shot 40%", "small glass of wine 12%",
            "standard glass of wine 12%", "large glass of wine 12%", "bottle of wine 12%", "25 ml 96%", "25 ml 0%", "25 ml 80 proof", "20 UK fl oz 5%", "12 oz 5%", "1,5 L 5,2%", "0,33 L 5%", "Guinness: 568 ml at 4.2%",
            "330 ml can lager 5%", "20 pints 4%", "Guinness 568 ml at 4.2%", "Heineken 0.0: 330 ml at 0%", "37,5 cl 12%", "1,5 dl 12%", "| Beer | 330 ml | 5% |", "My drinks tonight:\n330 ml 5%", "330 ml bottle cider 5%", "25 ml vodka gin whisky 40%",
        ] {
            assert!(check(ok, "not_given").is_ok(), "{ok}: {:?}", check(ok, "not_given"));
        }
        for wrong in ["a glass 5%", "a can 5%", "a shot 40%", "1001 x 1 ml 5%", "330 ml 0.05", "25 ml 97%", "1,500 ml 5%", "1.500 ml 5%", "1/2 pint 5%", "330 ml 4-5%", "330 ml (can) 5%", "25 ml 40°", "330 ml 5% by weight", "20 pint 4%", "750 bottle of wine 13%", "large bottle of wine 13%", "wine, large bottle 13%", "single beer 5%", "Heineken 0.0 330 ml 0%", "2 pints: 568 ml 5%", "1 500 ml 5%", "2,50 cl 40%"] {
            assert!(check(wrong, "not_given").is_err(), "{wrong}");
        }
        for (country, good, wrong) in [
            ("uk", &["pint 4%", "12 fl oz 5%"][..], &["25 ml 80 proof", "shot 40%"][..]),
            ("us", &["pint 4%", "shot 40%", "25 ml 80 proof", "12 fl oz 5%"], &["single 40%", "double 40%", "small glass of wine 12%"]),
            ("australia", &["12 fl oz 5%", "375 ml 4.8%"], &["pint 4%", "shot 40%", "25 ml 80 proof", "single 40%", "large glass of wine 12%"]),
        ] {
            assert!(good.iter().all(|g| check(g, country).is_ok()), "{country}");
            assert!(wrong.iter().all(|w| check(w, country).is_err()), "{country}");
        }
    }

    /// The largest inputs: 30 lines, 5000 characters, numbers at the limits.
    #[test]
    fn largest_inputs_are_accepted() {
        let list: Vec<Value> = serde_json::from_str(include_str!("testdata/worst.json")).unwrap();
        for args in list {
            call(args.clone()).unwrap_or_else(|e| panic!("{args}: {e}"));
        }
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("at least one drink"));
        assert!(call(json!({ "drinks": "330 ml 5%", "abv": 5 })).unwrap_err().contains("unknown field `abv`"));
        assert!(call(json!({ "drinks": "330 ml 5%", "country": "france" })).unwrap_err().contains("country must be one of"));
    }
}
