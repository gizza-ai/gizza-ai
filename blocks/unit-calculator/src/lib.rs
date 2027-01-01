//! gizza-ai/unit-calculator: expressions that mix units, with a check of the dimensions.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_unit_calculator_core as core;
use serde::{Deserialize, Deserializer};
use wafer_sdk::*;

/// Agents may send 5 for "5", and null for a field that is left out.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("expected text, such as \"5 km + 3 mi in m\"")),
    }
}

/// A whole number, also as 6.0 or "6"; empty means automatic.
fn digits<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    let given = text(d)?;
    if given.trim().is_empty() {
        return Ok(None);
    }
    let whole = given.trim().parse::<f64>().ok().filter(|x| x.fract() == 0.0 && (1.0..=f64::from(core::MAX_DIGITS)).contains(x));
    whole.map(|x| Some(x as u32)).ok_or_else(|| serde::de::Error::custom(format!("digits must be a whole number from 1 to {}", core::MAX_DIGITS)))
}

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    expression: String,
    #[serde(default, deserialize_with = "text")]
    to: String,
    #[serde(default, deserialize_with = "text")]
    measures: String,
    #[serde(default, deserialize_with = "digits")]
    digits: Option<u32>,
}

fn run(a: Args) -> Result<core::Solution, SkillError> {
    core::solve(&core::Request { expression: &a.expression, to: &a.to, measures: &a.measures, digits: a.digits }).map_err(SkillError::InvalidArgs)
}

const EXPRESSION: &str = "Expression with units, such as \"5 km + 3 mi in m\", \"60 mph * 2.5 h\" or \"1 kWh / 230 V in Ah\". At most 2000 characters, and 40 levels of brackets, ^ and signs inside each other. Operators: + - * / ^ ( ), \"per\", and \"in\", \"to\" or \"->\" before the target unit at the end. Functions: sqrt, cbrt, abs, sin, cos, tan, asin, acos, atan, exp, ln, log10; angles need a unit, as in sin(30 deg). Units: symbols with SI prefixes, where case matters (mW is milliwatt, MW megawatt, m metre, min minute; a wrong case is accepted, with a note, only if one unit fits), or English names. A target can have several units: \"1.75 m in ft + in\". How it is read: a number and the units after it belong together, so 10 m / 2 s is 10 m / (2 s); 1/2 m is half a metre and 1/2 pi is half of pi, while \"1 / 2 m\" and \"1 / 2 pi\" with spaces are refused as unclear; 100 km / 50 km/h divides by the speed, and is refused if the spaces do not show that; J/kg*K is (J/kg)*K, so write J/(kg*K), but W/m^2 K is W/(m^2*K); 5 ft 3 in is a sum; 5 in cm is 5 inches in cm. lb, oz and kg are masses and lbf, ozf and kgf forces; ft lb is a product with a mass, ft-lb the energy ft*lbf; oz is a mass and fl oz a volume. Refused as ambiguous: ton (write short ton, long ton or tonne), cwt, kt, 1,5 (write 1.5). 1,500 is 1500. Temperatures: write degC and degF (C is coulomb, F farad). They are converted, but sums, differences and multiples of them are refused; write differences as delta_degC, delta_degF or K. In compound units such as J/(g*degC) they are differences. Taken as: year 365.25 days, month 30.4375 days, cal 4.184 J, Btu International Table, hp mechanical (metric: PS), therm US, foot international. Not supported: currencies, decibels, pH, gauge pressure, variables.";
const TO: &str = "Target unit, such as \"m\", \"km/h\", \"L/100 km\", \"ft + in\" or \"SI\", if the expression does not name one with \"in\" or \"to\"; giving both is an error. At most 200 characters. Without a target the result keeps the units used if they combine to one (60 mph * 2.5 h is 150 mi); if not, it is in N, Pa, J, W, C, V, F, ohm, S, Wb, T, H, lm or lx, or in an SI base unit such as A or kg, if one of them fits (100 W / 12 V is 8.33 A), and otherwise in the units used (50 km/h), or in SI base units if these are more than four.";
const MEASURES: &str = "Which gallon, quart, pint, gill, fluid ounce, bushel, peck, mpg and gpm are meant when the expression does not say: us (default; 1 gal = 3.785411784 L) or imperial (1 gal = 4.54609 L). A note names the size used. To mix them, write \"US gal\" or \"imp gal\". cup, tbsp and tsp are US sizes; with imperial they are an error, so write \"US cup\" or \"metric cup\".";
const DIGITS: &str = "Significant digits of the result, a whole number from 1 to 30. Without it, 12 digits are shown, whole numbers up to 21 digits in full, and numbers below 1e15 are rounded to a whole number at most, never to tens or hundreds. Roots and functions such as ln are calculated with several hundred digits, so all shown digits are right; if large terms cancel and no digit is certain, there is an error.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("expression").required().describe(EXPRESSION))
        .param(Param::string("to").describe(TO))
        .param(Param::enumv("measures", core::MEASURES).default("us").describe(MEASURES))
        .param(Param::integer("digits").min(1.0).max(f64::from(core::MAX_DIGITS)).describe(DIGITS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct UnitCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/unit-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate with units: add, multiply and convert km, mi, kWh, psi and more, with a dimension check",
    skill(
        description = "Calculates expressions in which numbers have units, and converts the result: 5 km + 3 mi in m, 60 mph * 2.5 h, 1 kWh / 230 V in Ah, 30 mpg in L/100 km, 25 degC in degF. The dimensions are tracked on the SI base units, so adding km and kg is an error that names both. Factors are exact definitions (NIST SP 811, SI Brochure) and the arithmetic is done with fractions, so there is no rounding noise; roots and functions are calculated with several hundred digits. Returns result (number and unit), value (the number, null for a result in several units), unit, exact (false if result is rounded), read_as (the expression with the brackets that show how it was understood; check it), quantity (what is measured, with SI base units), si (the result in SI units, if different), units (each unit used, with its name and size) and notes (choices between two readings, such as the US gallon). Unclear input is refused with a message that says what to write instead. For a single value and a fixed list of units there is unit-converter, for numbers without units scientific-calculator, for money currency-converter.",
        parameters = schema_json()
    ),
)]
impl UnitCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "unit-calculator", run) {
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
                "expression": { "type": "string", "description": EXPRESSION },
                "to": { "type": "string", "description": TO },
                "measures": { "type": "string", "enum": ["us", "imperial"], "default": "us", "description": MEASURES },
                "digits": { "type": "integer", "minimum": 1, "maximum": 30, "description": DIGITS }
            },
            "required": ["expression"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        assert!(EXPRESSION.contains(&format!("At most {} characters", core::MAX_CHARS)));
        assert!(TO.contains(&format!("At most {} characters", core::MAX_TARGET_CHARS)));
        assert!(DIGITS.contains(&format!("from 1 to {}", core::MAX_DIGITS)));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "unit-calculator", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "expression": "5 km + 3 mi in ft", "digits": 6 })).unwrap(),
            json!({
                "result": "32244.2 ft",
                "value": 32244.2,
                "unit": "ft",
                "exact": false,
                "read_as": "(5 km + 3 mi) → ft",
                "quantity": "length, m",
                "si": "9828.03 m",
                "units": [
                    { "symbol": "km", "name": "kilometre", "equals": "1000 m" },
                    { "symbol": "mi", "name": "mile", "equals": "1609.344 m" },
                    { "symbol": "ft", "name": "foot", "equals": "0.3048 m" }
                ],
                "notes": []
            })
        );
        assert!(call(json!({ "expression": "1.75 m in ft + in" })).unwrap()["value"].is_null());
    }

    #[test]
    fn values_as_json() {
        let ok = |body: Value| call(body).unwrap()["result"].clone();
        assert_eq!(ok(json!({ "expression": "1 mi", "to": "km", "digits": "3", "measures": null })), "1.61 km");
        assert_eq!(ok(json!({ "expression": 5, "digits": 3.0 })), "5");
        assert_eq!(ok(json!({ "expression": "1 gal", "to": "L", "measures": "imperial", "digits": null })), "4.54609 L");
        for digits in [json!(0), json!(31), json!(2.5), json!("x"), json!(1e30)] {
            assert!(call(json!({ "expression": "5 m", "digits": digits })).unwrap_err().contains("from 1 to 30"));
        }
        assert!(call(json!({ "expression": ["5 m"] })).unwrap_err().contains("expected text"));
        assert!(call(json!({ "expression": "5 m", "unit": "km" })).unwrap_err().contains("unknown field `unit`"));
        assert!(call(json!({ "to": "km" })).unwrap_err().contains("expression"));
    }
}
