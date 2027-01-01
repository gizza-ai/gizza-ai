//! gizza-ai/root-finder: real solutions of f(x) = 0 or left = right, by a scan with Brent's
//! method, bisection or Newton's method. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_root_finder_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    equation: String,
    #[serde(default, deserialize_with = "text")]
    from: String,
    #[serde(default, deserialize_with = "text")]
    to: String,
    #[serde(default, deserialize_with = "text")]
    method: String,
    #[serde(default, deserialize_with = "text")]
    start: String,
    #[serde(default, deserialize_with = "number")]
    tolerance: Option<f64>,
    #[serde(default, deserialize_with = "text")]
    angle: String,
}

/// Agents often send 2 instead of "2".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("equation, from, to, method, start and angle must be text, such as \"cos(x) = x\", \"0\" or \"2*pi\"")),
    }
}

/// Everything that is not a number becomes 0, which the core refuses with a clear message.
fn number<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(match &v {
        Value::Null => None,
        Value::String(s) if s.trim().is_empty() => None,
        _ => Some(v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())).unwrap_or(0.0)),
    })
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::solve(&core::Input { equation: &a.equation, from: &a.from, to: &a.to, method: &a.method, start: &a.start, tolerance: a.tolerance, angle: &a.angle }).map_err(SkillError::InvalidArgs)
}

const EQUATION: &str = "The equation to solve, such as \"cos(x) = x\" or \"x*e^x = 1\", or only f(x) for f(x) = 0, such as \"x^3 - 2x - 5\". Exactly one unknown: any letter, a Greek name such as theta, or a name such as x_1; write numbers for all other letters. At most 500 characters, 40 nested brackets, and 30 digits in a number. Write * between letters: \"xy\", \"x2\", \"xe^x\" and \"xsin(x)\" are errors, because they have more than one meaning; 2x, 2(x+1), x(x+1) and (x+1)(x-1) are products. e is 2.71828... and pi is 3.14159.... Functions: sqrt, cbrt, abs or |x|, exp, ln, log10, log2, log_3 (any base: log_0.5(x), log_(1/2)(x)), sin, cos, tan, sec, csc, cot, sinh, cosh, tanh, sech, csch, coth, and the inverse of each, such as asin or arcsin and asinh. \"log(x)\" is an error, because it could be ln or base 10. sin^2(x) is sin(x)^2; \"sin^-1(x)\" is an error: write asin(x) or 1/sin(x). -x^2 is -(x^2), 2^x^2 is 2^(x^2), and x^2/3 is (x^2)/3; \"x^1/2\", \"e^2x\" and \"1/2x\" are errors, so use brackets. 1e-12 is a power of ten; the largest is 1e100. Decimals need a point; \"1,500\" and \"0,5\" are errors. x^(1/3) is the real cube root, also for negative x; a decimal power such as x^0.2 has no value there. Not possible: inequalities, systems of equations, derivatives, integrals, factorials, complex numbers.";
const FROM: &str = "Left end of the interval to search, such as \"0\", \"-2.5\", \"1e-3\" or \"-pi\"; from -1e15 to 1e15. Give both from and to, or neither. Without them, a scan searches from -1e9 to 1e9, most finely from -10 to 10, and stays closer to 0 if there would be more than 20 roots; searched in the answer says which interval it was. Bisection needs both, with different signs of f at the ends.";
const TO: &str = "Right end of the interval, such as \"10\" or \"2*pi\"; from -1e15 to 1e15. A root exactly at an end is found too.";
const METHOD: &str = "scan (default) finds the roots in the interval: at least 20,000 points (fewer for a very long formula), then Brent's method at each sign change, and double roots too. bisection and newton find one root and show every step, for learning or for checking homework: bisection halves the interval from-to, newton starts at start.";
const START: &str = "First guess for Newton's method, such as \"2\"; required for newton and not used otherwise. Newton's method can miss, repeat or run away; the answer then has no root and says why. At most 100 steps.";
const TOLERANCE: &str = "Only for bisection and newton: bisection stops when half the interval is smaller than this, newton when a step is smaller. From 1e-15 to 1, default 1e-10. A scan always gives full precision.";
const ANGLE: &str = "Unit of angles in sin, cos, tan and so on, and of the results of asin, acos, atan and so on: radians (default) or degrees.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("equation").required().describe(EQUATION))
        .param(Param::string("from").describe(FROM))
        .param(Param::string("to").describe(TO))
        .param(Param::enumv("method", ["scan", "bisection", "newton"]).default("scan").describe(METHOD))
        .param(Param::string("start").describe(START))
        .param(Param::number("tolerance").default(core::TOLERANCE).min(core::MIN_TOLERANCE).max(1.0).describe(TOLERANCE))
        .param(Param::enumv("angle", ["radians", "degrees"]).default("radians").describe(ANGLE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct RootFinder;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/root-finder",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve an equation f(x) = 0 or left = right numerically, with bisection and Newton steps",
    skill(
        description = "Find the real solutions of an equation with one unknown numerically: f(x) = 0 or left = right, with powers, roots, exponential, logarithmic and trigonometric functions. Returns equation (how the input was read: check it), variable, method, searched (the interval), roots in ascending order, rejected, zero_stretches, steps and notes (read them: they say how unclear input was read and what can be missing). Each root has x (14 significant digits; fewer if rounding errors hide them, more if another root or a pole next to it would look the same), residual (left - right there, normally about 1e-15), kind, iterations, and uncertainty (how far off x can be) if x is not sure to 12 digits or needs more than 14. kind is crosses (the sign of f changes), touches (a double root, same sign on both sides), edge (where the real values of f end, such as sqrt(x) at 0) or end (an end of the interval). rejected has places where the sign changes, or f goes to 0, without a root: pole (tan(x) at pi/2, 1/x at 0), jump or hole (no value there, such as 0/0). At most 100 roots and 20 rejected places are listed; a note says if there are more. zero_stretches are ranges (at most 10) where f is zero, or cannot be told from zero because of rounding errors. No root is a normal answer, not an error. A scan cannot prove that it found everything: roots outside the interval, and pairs of roots closer together than its steps, can be missed, so do not claim that the list is complete. For bisection and newton, x is the last value of the steps and full_precision the same root without the tolerance. Not symbolic: decimals, no exact forms such as sqrt(2), and no complex roots. For all roots of a polynomial, also complex ones, use polynomial-roots.",
        parameters = schema_json()
    ),
)]
impl RootFinder {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "root-finder", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "equation": { "type": "string", "description": EQUATION },
                "from": { "type": "string", "description": FROM },
                "to": { "type": "string", "description": TO },
                "method": { "type": "string", "enum": ["scan", "bisection", "newton"], "default": "scan", "description": METHOD },
                "start": { "type": "string", "description": START },
                "tolerance": { "type": "number", "default": 1e-10, "minimum": 1e-15, "maximum": 1, "description": TOLERANCE },
                "angle": { "type": "string", "enum": ["radians", "degrees"], "default": "radians", "description": ANGLE }
            },
            "required": ["equation"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "root-finder", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Dottie number, OEIS A003957: 0.739085133215160641...
    #[test]
    fn response() {
        let r = call(json!({ "equation": "cos(x) = x", "from": 0, "to": "1" })).unwrap();
        assert_eq!(
            r,
            json!({
                "equation": "cos(x) = x",
                "variable": "x",
                "method": "scan",
                "searched": { "from": 0.0, "to": 1.0 },
                "roots": [{ "x": 0.73908513321516, "residual": r["roots"][0]["residual"], "kind": "crosses", "iterations": r["roots"][0]["iterations"] }],
                "rejected": [],
                "zero_stretches": [],
                "notes": r["notes"]
            })
        );
        assert!(r["roots"][0]["residual"].as_f64().unwrap().abs() < 1e-14);
        let r = call(json!({ "equation": "x^2 + 1 = 0" })).unwrap();
        assert_eq!(r["roots"], json!([]));
        let r = call(json!({ "equation": "x^2 - 2", "method": "newton", "start": 1, "tolerance": "1e-6" })).unwrap();
        assert_eq!((&r["steps"][1]["x"], &r["steps"][0]["slope"], &r["roots"][0]["full_precision"]), (&json!(1.5), &json!(2.0), &json!(1.4142135623731)));
    }

    #[test]
    fn other_json_types() {
        assert_eq!(call(json!({ "equation": "x = 5", "from": null, "to": null, "method": null, "tolerance": null, "angle": "" })).unwrap()["roots"][0]["x"], 5.0);
        assert!(call(json!({ "equation": "x = 5", "from": [1] })).unwrap_err().contains("must be text"));
        for t in [json!(0), json!(-1), json!(2), json!("small"), json!([1]), json!(1e-300)] {
            assert!(call(json!({ "equation": "x = 5", "tolerance": t })).unwrap_err().contains("from 1e-15 to 1"), "{t}");
        }
        assert!(call(json!({ "equation": "x = 5", "interval": "1" })).unwrap_err().contains("unknown field `interval`"));
        assert!(call(json!({})).unwrap_err().contains("equation"));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_NESTING, core::MAX_DIGITS, core::MAX_ROOTS, core::MAX_REJECTED, core::MAX_STRETCHES, core::MAX_EXPONENT, core::MAX_STEPS, core::POINTS, core::DIGITS), (500, 40, 30, 100, 20, 10, 100, 100, 20_000, 14));
        assert_eq!((core::WIDE, core::MAX_X, core::TOLERANCE, core::MIN_TOLERANCE), (1e9, 1e15, 1e-10, 1e-15));
        for (e, is_possible) in [
            ("cos(x) = x", true), ("x*e^x = 1", true), ("x^3 - 2x - 5", true), ("theta = 1", true), ("x_1 = 1", true), ("2x", true), ("2(x+1)", true), ("x(x+1)", true), ("(x+1)(x-1)", true), ("|x| = 1", true),
            ("log_3(x)", true), ("log_0.5(x)", true), ("log_(1/2)(x)", true), ("arcsin(x)", true), ("sin^2(x)", true), ("-x^2 = -4", true), ("2^x^2 = 5", true), ("x^2/3 = 1", true), ("1e-12*x = 1e-12", true),
            ("xy", false), ("x2", false), ("xe^x", false), ("xsin(x)", false), ("log(x)", false), ("sin^-1(x)", false), ("x^1/2", false), ("e^2x", false), ("1/2x", false), ("1,500 = x", false), ("0,5 = x", false),
            ("x > 0", false), ("x! = 2", false), ("a*x = 1", false),
        ] {
            assert_eq!(call(json!({ "equation": e, "from": -4, "to": 4 })).is_ok(), is_possible, "{e}");
        }
        for from in ["0", "-2.5", "1e-3", "-pi"] {
            assert!(call(json!({ "equation": "x", "from": from, "to": "10" })).is_ok(), "{from}");
        }
        for f in core::FUNCTIONS.split([',', ' ']).filter(|f| f.len() > 1 && EQUATION.contains(f)).filter(|f| !["such", "as", "and", "or", "with", "base", "the", "inverse", "of", "each", "hyperbolic", "log_b"].contains(f)) {
            assert!(call(json!({ "equation": format!("{f}(x) = 1.5"), "from": 0, "to": 5 })).is_ok(), "{f}");
        }
    }
}
