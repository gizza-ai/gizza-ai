//! Map CLI args to a JSON body using the tool's JSON schema.
use anyhow::{bail, Result};
use serde_json::{Map, Value};

/// Map positional/key=value CLI arguments (and an optional `--json` escape
/// hatch) into a JSON object suitable for passing to `run_tool`.
///
/// Rules:
/// - `json` and `positional` are mutually exclusive.
/// - Bare positionals (no `=`) are matched left-to-right against the schema's
///   `required` scalar fields.
/// - `key=value` positionals are inserted directly, with type coercion from the
///   schema's `properties`.
/// - All `required` fields must be present after construction or an error is
///   returned.
pub fn map_args(schema: &Value, positional: &[String], json: Option<&str>) -> Result<Value> {
    if json.is_some() && !positional.is_empty() {
        bail!("pass either positional/key=value args or --json, not both");
    }
    if let Some(s) = json {
        let v: Value =
            serde_json::from_str(s).map_err(|e| anyhow::anyhow!("invalid --json: {e}"))?;
        validate_required(schema, &v)?;
        return Ok(v);
    }
    let props = schema.get("properties").and_then(|p| p.as_object());
    let required: Vec<&str> = schema
        .get("required")
        .and_then(|r| r.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    let mut body = Map::new();
    let mut bare: Vec<&String> = Vec::new();
    for arg in positional.iter() {
        // Treat an arg as `key=value` ONLY when the part before the first `=`
        // names a real schema property. Otherwise it's a bare positional whose
        // VALUE merely contains `=` — e.g. files-to-prompt's `=== path` header
        // input, or url-encoding a query string like `a=b`. (With an unknown
        // schema, `props` is None → keep the legacy "any `=` is key=value".)
        match arg.split_once('=') {
            Some((k, v)) if props.is_none_or(|p| p.contains_key(k)) => {
                body.insert(k.to_string(), coerce(props, k, v));
            }
            _ => bare.push(arg),
        }
    }
    // Fields already given as `key=value` are taken: a bare value must never
    // replace them (`vin=1HG… foo=bar` used to decode "foo=bar").
    let scalar_required: Vec<&str> = required
        .iter()
        .copied()
        .filter(|k| is_scalar(props, k) && !body.contains_key(*k))
        .collect();
    if !bare.is_empty() {
        if bare.len() > scalar_required.len() {
            if let Some(key) = bare.iter().find_map(|arg| option_like(arg)) {
                let known: Vec<&str> = props
                    .map(|p| p.keys().map(String::as_str).collect())
                    .unwrap_or_default();
                bail!("unknown option `{key}`; this tool takes: {}", known.join(", "));
            }
            bail!(
                "too many positional args; expected at most {} ({:?}). Use key=value.",
                scalar_required.len(),
                scalar_required
            );
        }
        for (k, val) in scalar_required.iter().zip(bare.iter()) {
            body.insert((*k).to_string(), coerce(props, k, val));
        }
    }
    let v = Value::Object(body);
    validate_required(schema, &v)?;
    Ok(v)
}

/// The key of an argument that reads as `key=value`, as opposed to a value that
/// happens to contain `=`.
fn option_like(arg: &str) -> Option<&str> {
    let (key, _) = arg.split_once('=')?;
    let mut chars = key.chars();
    let named = chars.next()?.is_ascii_alphabetic()
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'));
    named.then_some(key)
}

/// Help text for one tool: its description and every option in its schema.
pub fn tool_help(name: &str, description: &str, schema: &Value) -> String {
    let required: Vec<&str> = schema["required"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut out = format!("{description}\n\nUsage: gizza tool {name} [VALUE]... [KEY=VALUE]...\n");
    let props = schema["properties"].as_object();
    if let Some(props) = props.filter(|p| !p.is_empty()) {
        out.push_str("\nOptions:\n");
        for (key, prop) in props {
            let mut facts: Vec<String> = Vec::new();
            facts.extend(prop["type"].as_str().map(str::to_string));
            if required.contains(&key.as_str()) {
                facts.push("required".into());
            }
            if let Some(values) = prop["enum"].as_array() {
                let values: Vec<String> = values.iter().map(plain).collect();
                facts.push(format!("one of: {}", values.join(", ")));
            }
            for (label, field) in [("min", "minimum"), ("max", "maximum"), ("default", "default")] {
                if let Some(v) = prop.get(field) {
                    facts.push(format!("{label} {}", plain(v)));
                }
            }
            out.push_str(&format!("  {key}  ({})\n", facts.join("; ")));
            if let Some(text) = prop["description"].as_str() {
                out.push_str(&format!("      {text}\n"));
            }
        }
    }
    out.push_str(
        "\nValues without a key fill the required options in order.\n\
         Also: --json BODY, --json-out, --out FILE (see `gizza tool --help`).",
    );
    out
}

fn plain(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), str::to_string)
}

fn is_scalar(props: Option<&Map<String, Value>>, key: &str) -> bool {
    matches!(
        props
            .and_then(|p| p.get(key))
            .and_then(|s| s.get("type"))
            .and_then(|t| t.as_str()),
        Some("string") | Some("integer") | Some("number") | Some("boolean")
    )
}

fn coerce(props: Option<&Map<String, Value>>, key: &str, raw: &str) -> Value {
    match props
        .and_then(|p| p.get(key))
        .and_then(|s| s.get("type"))
        .and_then(|t| t.as_str())
    {
        Some("integer") => raw
            .parse::<i64>()
            .map(Value::from)
            .unwrap_or_else(|_| Value::from(raw)),
        Some("number") => raw
            .parse::<f64>()
            .map(Value::from)
            .unwrap_or_else(|_| Value::from(raw)),
        Some("boolean") => match raw {
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            _ => Value::from(raw),
        },
        _ => Value::from(raw),
    }
}

fn validate_required(schema: &Value, body: &Value) -> Result<()> {
    if let Some(req) = schema.get("required").and_then(|r| r.as_array()) {
        for k in req.iter().filter_map(|v| v.as_str()) {
            if body.get(k).is_none() {
                bail!("missing required arg `{k}`");
            }
        }
    }
    Ok(())
}
