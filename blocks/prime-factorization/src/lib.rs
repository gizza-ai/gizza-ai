//! gizza-ai/prime-factorization: prime powers and divisors of a whole number.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_prime_factorization_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    number: String,
    #[serde(default, deserialize_with = "count")]
    max_divisors: Option<f64>,
}

/// The CLI passes `max_divisors=2.5` or `=abc` through as text, because neither is an
/// integer, and agents send "20" as often as 20. Text is read as a number here, and
/// anything that is not one becomes NaN, so that core gives its own message about the
/// allowed range instead of serde's "invalid type".
fn count<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    use serde_json::Value;
    Ok(match Value::deserialize(d)? {
        Value::Null => None,
        Value::Number(n) => n.as_f64(),
        Value::String(s) if s.trim().is_empty() => None,
        Value::String(s) => Some(s.trim().parse().unwrap_or(f64::NAN)),
        _ => Some(f64::NAN),
    })
}

/// Agents sometimes send 360 instead of "360". A JSON number that was stored as a
/// float has lost digits above 2^53, so it is not used.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde::de::Error;
    use serde_json::Value;
    const EXACT: f64 = 9_007_199_254_740_992.0;
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => match n.as_f64() {
            Some(x) if n.is_f64() && x.abs() > EXACT => {
                Err(D::Error::custom("number is too large for a JSON number, which would change its digits. Send it as text, in quotes"))
            }
            Some(x) if n.is_f64() && x.fract() == 0.0 => Ok(format!("{x:.0}")),
            _ => Ok(n.to_string()),
        },
        _ => Err(D::Error::custom("number must be one whole number as text, for example \"360\"")),
    }
}

#[derive(Serialize)]
struct Factor {
    prime: String,
    exponent: u32,
}

#[derive(Serialize)]
struct Resp {
    number: String,
    factorization: String,
    factors: Vec<Factor>,
    is_prime: bool,
    divisor_count: u64,
    divisor_sum: String,
    proper_divisor_sum: String,
    totient: String,
    divisors: Vec<String>,
    divisors_complete: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::factorize(&a.number, a.max_divisors.unwrap_or(core::DEFAULT_DIVISORS))
        .map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        number: r.number(),
        factorization: r.plain(),
        factors: r.powers.iter().map(|(p, e)| Factor { prime: p.to_string(), exponent: *e }).collect(),
        is_prime: r.is_prime,
        divisor_count: r.divisor_count,
        divisor_sum: r.divisor_sum,
        proper_divisor_sum: r.proper_divisor_sum,
        totient: r.totient.to_string(),
        divisors_complete: r.divisors.len() as u64 == r.divisor_count,
        divisors: r.divisors.iter().map(u128::to_string).collect(),
        notes: r.notes,
    })
}

const NUMBER: &str = "The whole number to factor, in decimal digits, such as \"360\" or \"600851475143\". One number per call, not a list. From 1 to 2^128 - 1 = 340282366920938463463374607431768211455 (39 digits), or the same with a minus sign (on the command line write number=-12, as a bare -12 is read as an option); 0 has no factorization and is rejected. Send it as text: a JSON number loses digits above 9007199254740992. Digits grouped in threes, as in 1,500 or 1 234 567, are read as one number, and so is 1e6; a note says so. A point followed only by zeros, as in 360.0 or 1,500.00, is read as a whole number, with a note. 1.500 is rejected because it could be 1500 or 1.5, and so are 12,34,567, other decimals such as 2.5, fractions, hexadecimal and calculations such as 2^64-1: work out the value first. At most 200 characters. Most numbers take well under a second; the hardest, products of two primes of about 19 digits each, take up to about 2 seconds in a browser and up to about 30 seconds, rarely more, in the command-line tool. Results are exact; a prime factor of 25 digits or more is identified by the Baillie-PSW test, which has no known exception but is not a proof, and a note says so.";
const MAX_DIVISORS: &str = "How many divisors to list at most, smallest first, a whole number from 1 to 10000. Default 1000. If the number has more, a note says so and divisors_complete is false; the count and the sum always cover all divisors. Use a small value if you do not need the list.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("number").required().describe(NUMBER))
        .param(
            Param::integer("max_divisors")
                .default(1000)
                .min(1.0)
                .max(core::MAX_DIVISORS as f64)
                .describe(MAX_DIVISORS),
        )
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PrimeFactorization;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/prime-factorization",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Factor a whole number into prime powers and list its divisors",
    skill(
        description = "Factor a whole number of up to 39 digits into prime powers, test whether it is prime, and list its divisors: 360 = 2^3 × 3^2 × 5 with 24 divisors. Returns number (as it was read), factorization (text), factors (prime and exponent, smallest prime first), is_prime, divisor_count, divisor_sum (all divisors including the number itself), proper_divisor_sum (without the number itself, the aliquot sum; equal to the number for a perfect number), totient (Euler's phi), divisors (sorted, including 1 and the number, cut off at max_divisors), divisors_complete and notes. Numbers that can be large are text, so no digits are lost. Read the notes if there are any: they say how grouped digits were read or that the divisor list was cut off. For a negative number the factorization starts with -1 and is_prime is false; the divisors, sum and totient are those of the number without its sign. 1 has no prime factors and is not prime. Results are exact. Primes from 3317044064679887385961981 (25 digits) up are identified with the Baillie-PSW test, which has no known exception but is not a proof; a note says so.",
        parameters = schema_json()
    ),
)]
impl PrimeFactorization {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "prime-factorization", run) {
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
                "number": { "type": "string", "description": NUMBER },
                "max_divisors": { "type": "integer", "default": 1000, "minimum": 1, "maximum": 10000, "description": MAX_DIVISORS }
            },
            "required": ["number"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: &str) -> Result<Value, String> {
        let bytes = run_skill(body.as_bytes(), "prime-factorization", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    // OEIS: A000005(12) = 6, A000203(12) = 28, A000010(12) = 4.
    #[test]
    fn response_shape() {
        assert_eq!(
            call(r#"{"number": "12"}"#).unwrap(),
            json!({
                "number": "12", "factorization": "2^2 × 3",
                "factors": [{ "prime": "2", "exponent": 2 }, { "prime": "3", "exponent": 1 }],
                "is_prime": false, "divisor_count": 6, "divisor_sum": "28", "proper_divisor_sum": "16", "totient": "4",
                "divisors": ["1", "2", "3", "4", "6", "12"], "divisors_complete": true
            })
        );
        let cut = call(r#"{"number": "-12", "max_divisors": 2}"#).unwrap();
        assert_eq!(cut["factorization"], "-1 × 2^2 × 3");
        assert_eq!(cut["divisors"], json!(["1", "2"]));
        assert_eq!(cut["divisors_complete"], false);
        assert_eq!(cut["notes"].as_array().unwrap().len(), 2);
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(NUMBER.contains("products of two primes of about 19 digits"));
        assert_eq!(core::PROVEN_BELOW.to_string().len(), 25);
        assert!(NUMBER.contains("25 digits or more is identified by the Baillie-PSW test"));
        assert!(NUMBER.contains(&u128::MAX.to_string()) && NUMBER.contains(&format!("At most {} char", core::MAX_CHARS)));
        assert!(MAX_DIVISORS.contains(&format!("to {}. Default {}.", core::MAX_DIVISORS, core::DEFAULT_DIVISORS)));
        for (text, number) in [("1,500", "1500"), ("1 234 567", "1234567"), ("1e6", "1000000")] {
            assert!(NUMBER.contains(text));
            let result = call(&json!({ "number": text }).to_string()).unwrap();
            assert_eq!((result["number"].as_str(), result["notes"].is_array()), (Some(number), true));
        }
        // Review: 360.0 is accepted, and the description has to say so.
        assert!(NUMBER.contains("360.0 or 1,500.00, is read as a whole number"));
        for (text, number) in [("360.0", "360"), ("1,500.00", "1500")] {
            let result = call(&json!({ "number": text }).to_string()).unwrap();
            assert_eq!(result["number"], number);
            assert!(result["notes"][0].as_str().unwrap().contains("followed only by zeros"));
        }
        for text in ["1.500", "12,34,567", "2^64-1", "0", "2.5", "3/4", "0x1F"] {
            assert!(call(&json!({ "number": text }).to_string()).is_err(), "{text}");
        }
    }

    #[test]
    fn json_numbers_and_wrong_types() {
        for (json, number) in [("360", "360"), ("-7", "-7"), ("360.0", "360"), ("18446744073709551615", "18446744073709551615")] {
            assert_eq!(call(&format!(r#"{{"number": {json}}}"#)).unwrap()["number"], number);
        }
        // Would be read as 340282366920938460000000000000000000000.
        let error = call(r#"{"number": 340282366920938463463374607431768211455}"#).unwrap_err();
        assert!(error.contains("Send it as text"), "{error}");
        assert!(call(r#"{"number": 2.5}"#).unwrap_err().contains("not a whole number"));
        assert!(call(r#"{"number": [12, 18]}"#).unwrap_err().contains("must be one whole number"));
        assert!(call(r#"{"number": "12", "max_divisors": 0}"#).unwrap_err().contains("from 1 to 10000"));
        // Review: `max_divisors=2.5` and `=abc` on the command line, and "3" in --json, gave
        // serde's "invalid type: string". The CLI sends a value that is not an integer as text.
        for bad in [r#""2.5""#, r#""abc""#, r#""1e9""#, r#""0""#, "true", "[3]"] {
            let error = call(&format!(r#"{{"number": "360", "max_divisors": {bad}}}"#)).unwrap_err();
            assert!(error.contains("must be a whole number from 1 to 10000") && !error.contains("invalid type"), "{bad}: {error}");
        }
        // 360 has 24 divisors (OEIS A000005); the smallest three are 1, 2, 3.
        for good in [r#""3""#, r#"" 3 ""#, "3", "3.0"] {
            let result = call(&format!(r#"{{"number": "360", "max_divisors": {good}}}"#)).unwrap();
            assert_eq!(result["divisors"], json!(["1", "2", "3"]), "{good}");
        }
        for default in ["null", r#""""#] {
            let result = call(&format!(r#"{{"number": "360", "max_divisors": {default}}}"#)).unwrap();
            assert_eq!(result["divisors"].as_array().unwrap().len(), 24, "{default}");
        }
        assert!(call(r#"{"number": "12", "limit": 5}"#).unwrap_err().contains("unknown field `limit`"));
        assert!(call("{}").unwrap_err().contains("missing field `number`"));
    }
}
