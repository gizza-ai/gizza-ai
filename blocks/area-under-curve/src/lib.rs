//! gizza-ai/area-under-curve: the definite integral of a function, or the area under pasted
//! points, with a shaded plot. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_area_under_curve_core as core;
use gizza_ai_block_utils::{build_media_envelope, Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

const MAX_OUTPUT_BYTES: usize = 2 * 1024 * 1024;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    function: String,
    #[serde(default, deserialize_with = "text")]
    from: String,
    #[serde(default, deserialize_with = "text")]
    to: String,
    #[serde(default, deserialize_with = "text")]
    breaks: String,
    #[serde(default, deserialize_with = "text")]
    data: String,
}

/// Agents often send 2 instead of "2".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("function, from, to, breaks and data must be text, such as \"x^2\", \"0\" or \"0,1\\n1,3\"")),
    }
}

const FUNCTION: &str = "The function f(x) to integrate, such as \"x^3 - x\", \"e^(-x^2)\" or \"1/sqrt(x)\". Needs from and to. Leave it out if you give data. One variable: any letter or a Greek name such as theta; write numbers for all other letters. At most 500 characters and 40 nested brackets. Write * between letters: \"xy\", \"x2\", \"xe^x\" and \"xsin(x)\" are errors, because they have more than one meaning; 2x, 2(x+1), x(x+1) and \"x sin(x)\" with a space are products. e is 2.71828... and pi is 3.14159.... Functions: sqrt, cbrt, abs or |x|, exp, ln, log10, log2, log_3 (any base), sin, cos, tan, sec, csc, cot, asin, acos, atan, sinh, cosh, tanh, sech, csch, coth, asinh, acosh, atanh. ANGLES ARE IN RADIANS; for degrees write sin(x*pi/180). \"log(x)\" is an error, because it could be ln or base 10. -x^2 is -(x^2) and x^3/2 is (x^3)/2; \"x^1/2\", \"e^-x^2/2\", \"e^2x\" and \"1/2x\" are errors, so use brackets. Decimals need a point. x^(1/3) is the real cube root, also for negative x; a decimal power such as x^0.2 has no value there. Any number of waves is fine if f repeats itself, such as sin(x) from 0 to 1e9; otherwise some thousands are possible, and far more, such as sin(x^2) from 0 to 1000 or sin(1000000/x) near 0, are an error. The result has up to 12 digits; ± gives the error if it is known less well, and a WARNING says what is not sure. On a command line write each value with its name: function=x^2 from=0 to=3. Not possible: piecewise functions, factorials, several variables.";
const FROM: &str = "Lower limit: a number or a constant such as \"0\", \"-2.5\", \"pi/2\" or \"sqrt(2)\", from -1e15 to 1e15, or \"-inf\". Required with a function; leave it out with data. If from is larger than to, the sign of the integral is reversed.";
const TO: &str = "Upper limit, such as \"3\", \"2*pi\" or \"inf\" (also \"infinity\"). Required with a function; leave it out with data.";
const BREAKS: &str = "Optional places between the limits where f has a narrow peak, a corner or a jump, such as \"0.5; 2\" or \"1, 2, pi\" (at most 50). They are not needed for most functions: poles, corners and peaks that can be seen in the formula are found without them. Something very narrow that the formula does not show can be missed, so enter its place. Only with a function. A decimal comma (\"0,5\") is an error.";
const DATA: &str = "Points to use instead of a function: one x,y pair per line, such as \"0,0\\n1,1\\n2,4\", separated by a comma, semicolon, tab or space; or \"(0,0), (1,1), (2,4)\"; or two rows, first x and then y, with at least 3 values each. At most 10,000 points and 300,000 characters. A heading is left out with a note. Points in any order are sorted by x; several y values at one x are a vertical step and need sorted data. Decimal commas are fine if x and y are separated by a semicolon or tab; there \"1,500\" is an error unless other numbers show what the comma means, and alone on a line it is x = 1, y = 500. Fractions such as 1/2 are calculated, and 1e3 is 1000. A unit (\"5 m\") is left out with a note if the same one is behind every value of the column. Anything else behind the digits is an error: write 2000, not 2k or 2_000. More than two columns are an error. The area covers the first to the last x; nothing is extrapolated.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("function").describe(FUNCTION))
        .param(Param::string("from").describe(FROM))
        .param(Param::string("to").describe(TO))
        .param(Param::string("breaks").describe(BREAKS))
        .param(Param::string("data").describe(DATA))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

fn run(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    let a: Args = serde_json::from_slice(body).invalid_args("area-under-curve")?;
    let s = core::solve(&core::Input { function: &a.function, from: &a.from, to: &a.to, breaks: &a.breaks, data: &a.data }).map_err(SkillError::InvalidArgs)?;
    build_media_envelope(s.svg.as_bytes(), "image/svg+xml", "area-under-curve.svg".into(), s.report, MAX_OUTPUT_BYTES)
}

#[cfg(target_arch = "wasm32")]
struct AreaUnderCurve;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/area-under-curve",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Integrate a function or x,y data numerically and shade the area under the curve",
    skill(
        description = "Calculate the area under a curve numerically: the definite integral of f(x) between two limits (also infinite ones), or the area under x,y data. Give either function, from and to, or data. Returns text and an SVG plot with the area shaded (blue above the x-axis, orange below). For a function: the signed integral, the total unsigned area with its parts above and below the x-axis, an error estimate, and how the input was read. \"Area\" in a question often means the total area and \"integral\" the signed value; they differ if the function goes below the x-axis, so choose the right one. Method: adaptive Gauss-Kronrod quadrature with extrapolation at poles and infinite limits; up to 12 digits. If the integral does not converge, such as 1/x from -1 to 1, the text says that it diverges and where: this is the answer, so do not replace it by a number. If it cannot be decided, or f has no real value in the interval, there is an error. A result with ± is known only to that error, and WARNING means that it is not sure. For data: trapezoid rule, and Simpson's rule from 3 points on (for uneven spacing with parabolas through three points each; with an even number of points the last interval gets its own parabola, as in SciPy). Read the notes at the end: they say how unclear input was read. Not possible: antiderivatives (no formula such as x^3/3 as the result), multiple integrals, and areas beyond the data. For the area between two curves enter their difference as the function.",
        parameters = schema_json()
    ),
)]
impl AreaUnderCurve {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run(&body) {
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
                "function": { "type": "string", "description": FUNCTION },
                "from": { "type": "string", "description": FROM },
                "to": { "type": "string", "description": TO },
                "breaks": { "type": "string", "description": BREAKS },
                "data": { "type": "string", "description": DATA }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The page form reads manifest.json, which scripts/sync-tool-manifest.py writes from the
    /// installed CLI. An old CLI writes old texts, so compare with the source itself.
    #[test]
    fn manifest_is_in_sync_with_the_source() {
        let manifest: Value = serde_json::from_str(include_str!("../manifest.json")).unwrap();
        let live: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(manifest["tool"]["parameters"], live, "run quick.sh, then sync-tool-manifest.py");
        // Both texts are literals in the attribute macro, where no test can read them as values
        let source = include_str!("lib.rs");
        for (key, text) in [("description", &manifest["tool"]["description"]), ("summary", &manifest["summary"])] {
            assert!(source.contains(&format!("{key} = {text},")), "{key} in manifest.json is not the one in src/lib.rs");
        }
        assert!(include_str!("../wafer.toml").contains(&format!("\nsummary = {}\n", manifest["summary"])));
    }

    fn call(body: Value) -> Result<String, String> {
        let bytes = run(body.to_string().as_bytes()).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!((&v["_for_ui"]["mime"], &v["_for_ui"]["filename"]), (&json!("image/svg+xml"), &json!("area-under-curve.svg")));
        Ok(v["_for_llm"].as_str().unwrap().to_string())
    }

    /// x^2 from 0 to 3 is 3^3/3 = 9; the trapezoids of (0,0), (1,1), (2,4) are 0.5 + 2.5.
    #[test]
    fn response() {
        for from in [json!(0), json!("0"), json!(0.0)] {
            assert!(call(json!({ "function": "x^2", "from": from, "to": 3, "breaks": null })).unwrap().starts_with("Integral (signed): 9\n"));
        }
        assert!(call(json!({ "data": "0,0\n1,1\n2,4" })).unwrap().starts_with("Integral (signed), trapezoid rule: 3\n"));
        assert!(call(json!({ "data": [[0, 1]] })).unwrap_err().contains("must be text"));
        assert!(call(json!({ "function": "x", "lower": 0 })).unwrap_err().contains("unknown field `lower`"));
        assert!(call(json!({})).unwrap_err().contains("Enter a function"));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_NESTING, core::MAX_BREAKS, core::MAX_POINTS, core::MAX_DATA_CHARS, core::MAX_X), (500, 40, 50, 10_000, 300_000, 1e15));
        for (f, possible) in [
            ("x^3 - x", true), ("e^(-x^2)", true), ("1/sqrt(x)", true), ("theta", true), ("2x", true), ("2(x+1)", true), ("x(x+1)", true), ("x sin(x)", true), ("|x|", true), ("log_3(x)", true),
            ("sin(x*pi/180)", true), ("-x^2", true), ("x^3/2", true), ("xy", false), ("x2", false), ("xe^x", false), ("xsin(x)", false), ("log(x)", false), ("x^1/2", false), ("e^-x^2/2", false), ("e^2x", false),
            ("1/2x", false), ("0,5x", false), ("x!", false), ("x*y", false),
        ] {
            assert_eq!(call(json!({ "function": f, "from": "0", "to": "1" })).is_ok(), possible, "{f}");
        }
        for name in core::FUNCTIONS.split([',', ' ']).filter(|f| f.len() > 1 && !["or", "|x|", "(any", "base)"].contains(f)) {
            assert!(FUNCTION.contains(name));
            let (a, b) = if name == "acosh" { (1.1, 1.3) } else { (0.1, 0.9) };
            assert!(call(json!({ "function": format!("{name}(x)"), "from": a, "to": b })).is_ok(), "{name}");
        }
        for limit in ["0", "-2.5", "pi/2", "sqrt(2)", "-inf", "1e15", "-1e15"] {
            assert!(call(json!({ "function": "e^(-x^2)", "from": limit, "to": "inf" })).is_ok(), "{limit}");
        }
        for (f, from, to, possible) in [("sin(x)", "0", "1e9", true), ("sin(x^2)", "0", "1000", false), ("sin(1000000/x)", "0", "1", false)] {
            assert_eq!(call(json!({ "function": f, "from": from, "to": to })).is_ok(), possible, "{f}");
        }
        for breaks in ["0.5; 2", "1, 2, pi"] {
            assert!(!call(json!({ "function": "x", "from": "0", "to": "4", "breaks": breaks })).unwrap().contains("not used"));
        }
        assert!(call(json!({ "function": "x", "from": "0", "to": "4", "breaks": "0,5" })).is_err());
        // "1,500 alone on a line is x = 1, y = 500": by hand, (500 + 700) / 2 * (2 - 1) = 600
        let alone = call(json!({ "data": "1,500\n2,700" })).unwrap();
        assert!(alone.starts_with("Integral (signed), trapezoid rule: 600\n") && alone.contains("from (1, 500) to (2, 700)"), "{alone}");
        for (data, possible) in [("0,0\n1,1\n2,4", true), ("(0,0), (1,1), (2,4)", true), ("0 1 2\n0 1 4", true), ("0;1,500\n1;2", false), ("0;1,500\n1;2,5", true), ("0,1,2\n1,2,3\n2,3,4", false), ("0 s, 5 m\n1 s, 6 m", true), ("0 s, 5 m\n1 s, 6", false), ("1/2,5\n1,6", true), ("0,1e3\n1,2", true), ("0,2k\n1,2k", false), ("0,2_000\n1,1", false)] {
            assert_eq!(call(json!({ "data": data })).is_ok(), possible, "{data}");
        }
    }
}
