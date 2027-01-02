//! gizza-ai/feels-like-temperature: heat index, humidex, wind chill and dew point. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_feels_like_temperature_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    temperature: String,
    humidity: Option<String>,
    dew_point: Option<String>,
    wind: Option<String>,
}

#[derive(Serialize)]
struct Index {
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    fahrenheit: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    celsius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    formula: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

#[derive(Serialize)]
struct Humidex {
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    on_fahrenheit_scale: Option<f64>,
    #[serde(flatten)]
    index: Index,
}

#[derive(Serialize)]
struct Read {
    field: &'static str,
    entered: String,
    read_as: String,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    heat_index: Index,
    humidex: Humidex,
    wind_chill: Index,
    dew_point: Index,
    #[serde(skip_serializing_if = "Option::is_none")]
    relative_humidity_percent: Option<f64>,
    inputs: Vec<Read>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn index(i: core::Index) -> Index {
    let empty = |status, reason| Index { status, fahrenheit: None, celsius: None, category: None, formula: None, reason };
    match i {
        core::Index::Defined(r) => Index { fahrenheit: Some(r.f), celsius: Some(r.c), category: r.category, formula: Some(r.formula), ..empty("defined", None) },
        core::Index::NotDefined(why) => empty("not_defined", Some(why)),
        core::Index::NotCalculated(why) => empty("missing_input", Some(why)),
    }
}

fn run(args: Args) -> Result<Resp, SkillError> {
    let o = core::calculate(&core::Input {
        temperature: &args.temperature,
        humidity: args.humidity.as_deref().unwrap_or(""),
        dew_point: args.dew_point.as_deref().unwrap_or(""),
        wind: args.wind.as_deref().unwrap_or(""),
    })
    .map_err(SkillError::InvalidArgs)?;
    // The humidex has no unit, so the °C and °F names would be wrong for it.
    let mut humidex = Humidex { value: None, on_fahrenheit_scale: None, index: index(o.humidex) };
    humidex.value = humidex.index.celsius.take();
    humidex.on_fahrenheit_scale = humidex.index.fahrenheit.take();
    Ok(Resp {
        summary: o.summary,
        heat_index: index(o.heat_index),
        humidex,
        wind_chill: index(o.wind_chill),
        dew_point: index(o.dew_point),
        relative_humidity_percent: o.relative_humidity,
        inputs: o.inputs.into_iter().map(|i| Read { field: i.field, entered: i.entered, read_as: i.read_as }).collect(),
        notes: o.notes,
    })
}

const TEMPERATURE: &str = "Air temperature in the shade with its unit: \"90 F\", \"32.5 °C\" or \"300 K\". A number without a unit is an error, because 30 can be either. One value, no range, from -130 to 140 °F (-90 to 60 °C), at most 60 characters. The unit also decides which unit comes first in the text, and which of the two published wind chill formulas is used: °F the US one, °C and K the metric one (they differ by less than 0.1 °C).";
const HUMIDITY: &str = "Relative humidity in percent, 0 to 100: \"70%\" or \"70\". A number above 0 and up to 1 needs the percent sign, because 0.7 can mean 0.7% or 70%. Needed for heat index, humidex and dew point, unless dew_point is given. If both are given, they may differ by at most 4 percentage points of humidity (rounding), and the humidity is used; otherwise it is an error.";
const DEW_POINT: &str = "Dew point with its unit, instead of humidity: \"15 °C\" or \"59 F\". It cannot be above the air temperature. To calculate the relative humidity and heat index from it, both must be from -40 to 50 °C (-40 to 122 °F). One of humidity and dew_point is enough; both only if they agree.";
const WIND: &str = "Wind speed with its unit, for wind chill: \"15 mph\", \"30 km/h\", \"8 m/s\", \"16 knots\" or \"20 ft/s\", measured at 10 m (33 ft) as in weather reports. Only 0 needs no unit. At most 500 km/h (310 mph). Leave it empty if you do not need wind chill. It does not change heat index or humidex.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("temperature").required().describe(TEMPERATURE))
        .param(Param::string("humidity").default("").describe(HUMIDITY))
        .param(Param::string("dew_point").default("").describe(DEW_POINT))
        .param(Param::string("wind").default("").describe(WIND))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct FeelsLikeTemperature;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/feels-like-temperature",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Heat index, humidex, wind chill and dew point from temperature, humidity and wind, with the official US and Canadian formulas",
    skill(
        description = "Calculate heat index, humidex, wind chill and dew point from the air temperature with relative humidity or dew point, and/or wind speed, with the formulas of the US National Weather Service (NWS) and Environment Canada. Give at least one of humidity, dew_point and wind: with the temperature alone, summary only says what is missing. Each index has status defined, not_defined (outside its published range, with the reason and no number) or missing_input. Ranges: heat index above 40 °F (4.4 °C) air temperature and up to 137 °F, the top of the NWS chart; wind chill at -50 to 10 °C (-58 to 50 °F) with wind above 3 mph (4.8 km/h) and below 110 mph, and for a temperature in °C at 0 °C or below also with lighter wind; humidex at 20 °C (68 °F) or above and if at least 1 above the air temperature, up to 58, the top of the Canadian table; the humidex has no unit, value is meant to be compared with °C, and on_fahrenheit_scale is the same converted; dew point at -40 to 50 °C, over liquid water, also below freezing. Results have one decimal; the heat index formula itself is accurate to about 1.3 °F. category is the agency's own name for the level: NWS for heat index, Environment Canada for humidex and wind chill. Name the index when you report it: the 'feels like' of weather apps is often another mix, so it can differ. Not for WBGT, UTCI or health advice.",
        parameters = schema_json()
    ),
)]
impl FeelsLikeTemperature {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "feels-like-temperature", run) {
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
                "temperature": { "type": "string", "description": TEMPERATURE },
                "humidity": { "type": "string", "default": "", "description": HUMIDITY },
                "dew_point": { "type": "string", "default": "", "description": DEW_POINT },
                "wind": { "type": "string", "default": "", "description": WIND }
            },
            "required": ["temperature"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "feels-like-temperature", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The forms and limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        use super::core::parse::{MAX_C, MAX_CHARS, MAX_KMH, MIN_C};
        assert_eq!((MIN_C, MAX_C, MAX_KMH, MAX_CHARS), (-90.0, 60.0, 500.0, 60));
        for t in ["90 F", "32.5 °C", "300 K", "-130 F", "140 F", "-90 C", "60 C"] {
            assert!(call(json!({ "temperature": t, "humidity": "70%" })).is_ok(), "{t}");
        }
        for w in ["15 mph", "30 km/h", "8 m/s", "16 knots", "20 ft/s", "0", "500 km/h", "310 mph"] {
            assert!(call(json!({ "temperature": "0 C", "wind": w })).is_ok(), "{w}");
        }
        for d in ["15 °C", "59 F"] {
            assert!(call(json!({ "temperature": "30 C", "dew_point": d })).is_ok(), "{d}");
        }
        assert!(call(json!({ "temperature": "30 C", "humidity": "0.7" })).is_err());
    }

    #[test]
    fn response() {
        // 90 °F and 70%: 105.9 °F on the NWS calculator
        let r = call(json!({ "temperature": "90 F", "humidity": "70%", "dew_point": null, "wind": null })).unwrap();
        assert_eq!((&r["heat_index"]["status"], &r["heat_index"]["fahrenheit"], &r["heat_index"]["category"]), (&json!("defined"), &json!(105.9), &json!("Danger")));
        assert_eq!((&r["humidex"]["value"], r["humidex"].get("celsius"), r["humidex"].get("fahrenheit")), (&json!(45.8), None, None));
        assert_eq!((&r["wind_chill"]["status"], r["wind_chill"].get("celsius")), (&json!("not_defined"), None));
        assert!(r["wind_chill"]["reason"].as_str().unwrap().contains("50 °F"));
        assert_eq!(r["relative_humidity_percent"], json!(70.0));
        let r = call(json!({ "temperature": "-20 C", "wind": "30 km/h" })).unwrap();
        assert_eq!((&r["wind_chill"]["celsius"], &r["dew_point"]["status"]), (&json!(-32.6), &json!("missing_input")));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "missing field `temperature`"),
            (json!({ "temperature": "30" }), "has no unit"),
            (json!({ "temperature": "30 C", "rh": "50" }), "unknown field `rh`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
