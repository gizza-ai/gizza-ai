//! gizza-ai/modular-arithmetic: mod, modular power and inverse, GCD, LCM and Bezout coefficients.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_modular_arithmetic_core as core;
use serde::{Deserialize, Deserializer};
use wafer_sdk::*;

/// Agents send 48 as often as "48", and [48, 36] for a list. A JSON number that was stored as
/// a float has lost digits above 2^53, so it is not used.
fn plain(value: serde_json::Value) -> Result<String, String> {
    use serde_json::Value;
    match value {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) => match n.as_f64() {
            Some(x) if n.is_f64() && x.abs() > 9_007_199_254_740_992.0 => {
                Err("a number is too large for a JSON number, which changes its digits. Send it as text, in quotes".into())
            }
            Some(x) if n.is_f64() && x.fract() == 0.0 => Ok(format!("{x:.0}")),
            _ => Ok(n.to_string()),
        },
        _ => Err("expected whole numbers as text, such as \"48, 36\"".into()),
    }
}

fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    plain(serde_json::Value::deserialize(d)?).map_err(serde::de::Error::custom)
}

fn list<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let read = |value| match value {
        serde_json::Value::Array(items) => {
            let items: Result<Vec<String>, String> = items.into_iter().map(plain).collect();
            Ok(items?.join("; "))
        }
        value => plain(value),
    };
    read(serde_json::Value::deserialize(d)?).map_err(serde::de::Error::custom)
}

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    operation: String,
    #[serde(deserialize_with = "list")]
    numbers: String,
    #[serde(default, deserialize_with = "text")]
    exponent: String,
    #[serde(default, deserialize_with = "text")]
    modulus: String,
}

fn run(a: Args) -> Result<core::Solution, SkillError> {
    core::solve(&core::Request { operation: &a.operation, numbers: &a.numbers, exponent: &a.exponent, modulus: &a.modulus })
        .map_err(SkillError::InvalidArgs)
}

const OPERATION: &str = "What to calculate. gcd_lcm: greatest common divisor and least common multiple of the list in numbers. extended_gcd: gcd of a and b with Bezout coefficients x and y, so that a*x + b*y = gcd (numbers holds a and b). power: a^b mod m. inverse: the x with a*x = 1 modulo m. mod: a mod m, with the quotient. For power, inverse and mod, a goes in numbers and m in modulus.";
const NUMBERS: &str = "Whole numbers as text. For gcd_lcm 2 to 1000 numbers, such as \"48, 36, 120\"; for extended_gcd two, such as \"240, 46\"; for power, inverse and mod only a, such as \"7\". Negative numbers and 0 are allowed (on the command line write numbers=-7). Separate a list with commas, semicolons, spaces or new lines. In a list \"1,500\" is 1 and 500, and a note says so; \"1,500, 2,000\" and \"1,500; 2,000\" are rejected as unclear, so write 1500, 2000. Where one number is expected, 1,500 is 1500, with a note. Also accepted: hexadecimal with 0x, and the forms 2^64, 2^255-19, 1e9 and 1e9+7. Rejected: decimals such as 2.5 or 1.500, fractions and other calculations. At most 1250 digits per number (enough for 4096 bits), 20000 digits in a list and 30000 characters. Send large numbers as text: JSON numbers lose digits above 9007199254740992.";
const EXPONENT: &str = "The exponent b of a^b mod m, such as \"128\". Required for power, and an error for mod; the other operations ignore it, with a note. A whole number with at most 1250 digits, written as in numbers. A negative exponent uses the inverse of a, which exists only if gcd(a, m) = 1. 0^0 is taken as 1.";
const MODULUS: &str = "The modulus m, such as \"13\". Required for power, inverse and mod; gcd_lcm and extended_gcd ignore it, with a note. A whole number with at most 1250 digits, written as in numbers. 0 is an error. Modulo 1 every result is 0. A negative modulus gives the same result as |m|, from 0 to |m| - 1, and a note gives the value that Python shows.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("operation", core::OPERATIONS).required().describe(OPERATION))
        .param(Param::string("numbers").required().describe(NUMBERS))
        .param(Param::string("exponent").describe(EXPONENT))
        .param(Param::string("modulus").describe(MODULUS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ModularArithmetic;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/modular-arithmetic",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "GCD, LCM, Bezout coefficients, modular power, modular inverse and remainder, exactly",
    skill(
        description = "Exact number theory with whole numbers of up to 1250 digits: GCD (GCF, HCF) and LCM of a list, extended Euclidean algorithm with Bezout coefficients, modular exponentiation a^b mod m, modular inverse, and a mod m. Results modulo m are never negative: -7 mod 3 is 2, while % in C or JavaScript gives -1. All numbers in the result are text. Every result has operation, read_as (how the input was read; check it), answer (one line; numbers over 50 digits are shortened there, the other fields have them in full), steps and notes. gcd_lcm returns gcd and lcm, never negative; gcd(0, 0) = 0, and the lcm of a list with 0 is 0. extended_gcd returns gcd, x, y and check (a × x + b × y = gcd); x and y are not unique, this is the pair from the standard algorithm, and all others are x + k*x_step, y + k*y_step. power, inverse and mod return result, from 0 to |m| - 1; mod also returns quotient. If an inverse is needed and gcd(a, m) is not 1, there is none: result is null, gcd gives the common divisor and answer explains it. Steps are left out for numbers over 50 digits or more than 20 numbers. For prime factors, divisors and Euler's totient use prime-factorization; to convert bases use number-base-convert.",
        parameters = schema_json()
    ),
)]
impl ModularArithmetic {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "modular-arithmetic", run) {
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
                "operation": { "type": "string", "enum": ["gcd_lcm", "extended_gcd", "power", "inverse", "mod"], "description": OPERATION },
                "numbers": { "type": "string", "description": NUMBERS },
                "exponent": { "type": "string", "description": EXPONENT },
                "modulus": { "type": "string", "description": MODULUS }
            },
            "required": ["operation", "numbers"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        assert!(NUMBERS.contains(&format!("2 to {} numbers", core::MAX_NUMBERS)));
        assert!(NUMBERS.contains(&format!("At most {} digits per number", core::MAX_DIGITS)));
        assert!(NUMBERS.contains(&format!("{} digits in a list and {} characters", core::MAX_TOTAL_DIGITS, core::MAX_CHARS)));
        for text in [EXPONENT, MODULUS] {
            assert!(text.contains(&format!("at most {} digits", core::MAX_DIGITS)));
        }
        assert_eq!((core::STEP_DIGITS, core::STEP_NUMBERS), (50, 20));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "modular-arithmetic", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "operation": "mod", "numbers": "-7", "modulus": "3" })).unwrap(),
            json!({
                "operation": "mod",
                "read_as": "-7 mod 3",
                "answer": "-7 mod 3 = 2",
                "result": "2",
                "quotient": "-3",
                "check": "3 × (-3) + 2 = -7",
                "steps": [],
                "notes": ["The result of mod is never negative here. The % operator of C, C++, Java, JavaScript, Go and Rust gives -1, with the sign of the first number."]
            })
        );
        let v = call(json!({ "operation": "inverse", "numbers": 3, "modulus": 6, "exponent": null })).unwrap();
        assert!(v.as_object().unwrap().contains_key("result") && v["result"].is_null());
        assert_eq!(v["gcd"], "3");
        let v = call(json!({ "operation": "extended_gcd", "numbers": [240, "46"] })).unwrap();
        assert_eq!((&v["x"], &v["y"], &v["x_step"], &v["y_step"]), (&json!("-9"), &json!("47"), &json!("23"), &json!("-120")));
        assert!(v.get("result").is_none());
    }

    #[test]
    fn numbers_as_json() {
        assert_eq!(call(json!({ "operation": "gcd_lcm", "numbers": [48.0, 36] })).unwrap()["lcm"], "144");
        // An item with a comma is as unclear as in a list written as text.
        assert!(call(json!({ "operation": "gcd_lcm", "numbers": ["1,500", "2,000"] })).unwrap_err().contains("“2,000”"));
        assert!(call(json!({ "operation": "gcd_lcm", "numbers": [1e20, 36] })).unwrap_err().contains("as text"));
        assert!(call(json!({ "operation": "gcd_lcm", "numbers": [2.5, 36] })).unwrap_err().contains("not a whole number"));
        assert!(call(json!({ "operation": "gcd_lcm", "numbers": { "a": 1 } })).unwrap_err().contains("expected whole numbers"));
        assert!(call(json!({ "operation": "mod", "numbers": "7", "mod": "5" })).unwrap_err().contains("unknown field `mod`"));
    }
}
