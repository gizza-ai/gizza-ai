use gizza_cli::args::map_args;
use serde_json::json;

fn calc_schema() -> serde_json::Value {
    json!({"type":"object","required":["expr"],"properties":{"expr":{"type":"string"}}})
}

fn resize_schema() -> serde_json::Value {
    json!({"type":"object","properties":{"url":{"type":"string"},"width":{"type":"integer"},"fit":{"type":"string"}}})
}

#[test]
fn single_required_positional() {
    assert_eq!(
        map_args(&calc_schema(), &["2*2".into()], None).unwrap(),
        json!({"expr":"2*2"})
    );
}

#[test]
fn key_value_with_type_coercion() {
    assert_eq!(
        map_args(
            &resize_schema(),
            &["url=http://x/a.png".into(), "width=640".into()],
            None
        )
        .unwrap(),
        json!({"url":"http://x/a.png","width":640})
    );
}

#[test]
fn positional_value_containing_equals_is_not_key_value() {
    // A bare positional whose VALUE contains `=` (no matching schema key
    // before it) must map to the required field, not be misread as key=value.
    assert_eq!(
        map_args(&calc_schema(), &["a=b".into()], None).unwrap(),
        json!({"expr":"a=b"})
    );
    // files-to-prompt's real input starts with the `===` separator.
    let ftp = json!({"type":"object","required":["files"],
        "properties":{"files":{"type":"string"},"format":{"type":"string"}}});
    assert_eq!(
        map_args(&ftp, &["=== a.txt\nhi".into()], None).unwrap(),
        json!({"files":"=== a.txt\nhi"})
    );
    // A real key=value still wins when the key names a property.
    assert_eq!(
        map_args(&ftp, &["=== a.txt\nhi".into(), "format=plain".into()], None).unwrap(),
        json!({"files":"=== a.txt\nhi","format":"plain"})
    );
}

#[test]
fn json_escape_hatch() {
    assert_eq!(
        map_args(&resize_schema(), &[], Some(r#"{"url":"http://x","width":10}"#)).unwrap()["width"],
        10
    );
}

#[test]
fn positional_and_json_is_error() {
    assert!(map_args(&calc_schema(), &["2*2".into()], Some("{}")).is_err());
}

#[test]
fn missing_required_is_error() {
    assert!(map_args(&calc_schema(), &[], None).is_err());
}

#[test]
fn a_mistyped_option_is_named_and_never_replaces_a_value() {
    let schema = serde_json::json!({"type":"object","properties":{"vin":{"type":"string"},"digits":{"type":"integer"}},"required":["vin"]});
    let err = map_args(&schema, &["vin=1HG".into(), "digit=3".into()], None).unwrap_err();
    assert_eq!(err.to_string(), "unknown option `digit`; this tool takes: digits, vin");
    let err = map_args(&schema, &["1HG".into(), "digit=3".into()], None).unwrap_err();
    assert!(err.to_string().contains("`digit`"), "{err}");
}

#[test]
fn bare_values_fill_only_the_fields_not_given_by_key() {
    let schema = serde_json::json!({"type":"object","properties":{"a":{"type":"string"},"b":{"type":"string"}},"required":["a","b"]});
    let v = map_args(&schema, &["a=1".into(), "2".into()], None).unwrap();
    assert_eq!(v, serde_json::json!({"a":"1","b":"2"}));
}

#[test]
fn tool_help_lists_every_option() {
    let schema = serde_json::json!({"type":"object","properties":{
        "vin":{"type":"string","description":"The VIN."},
        "mode":{"type":"string","enum":["x","y"],"default":"x"},
        "n":{"type":"integer","minimum":1,"maximum":9}},"required":["vin"]});
    let help = gizza_cli::args::tool_help("vin-decode", "Decodes.", &schema);
    for line in ["vin  (string; required)\n      The VIN.", "mode  (string; one of: x, y; default x)", "n  (integer; min 1; max 9)"] {
        assert!(help.contains(line), "{line} missing from:\n{help}");
    }
}

#[test]
fn a_number_json_cannot_hold_is_not_dropped() {
    let schema = json!({"type":"object","properties":{"confidence":{"type":"number"}}});
    for raw in ["nan", "inf", "-infinity", "1e999"] {
        let v = map_args(&schema, &[format!("confidence={raw}")], None).unwrap();
        assert_eq!(v, json!({"confidence": raw}));
    }
}

#[test]
fn a_type_error_names_the_option() {
    use gizza_cli::args::clarify_type_error;
    let schema = json!({"type":"object","properties":{
        "text":{"type":"string"},"n":{"type":"integer"},"on":{"type":"boolean"}}});
    let raw = |m: &str| json!({"error":"invalid_argument","message":m}).to_string().into_bytes();
    let clear = |args, body: Vec<u8>| {
        let v: serde_json::Value = serde_json::from_slice(&clarify_type_error(&schema, &args, body)).unwrap();
        assert_eq!(v["error"], "invalid_argument");
        v["message"].as_str().unwrap().to_string()
    };
    let serde = "invalid x args: invalid type: string, expected u32 at line 1 column 9";
    assert_eq!(clear(json!({"text":"a","n":"2.5"}), raw(serde)), "`n` must be a whole number, not the text \"2.5\".");
    assert_eq!(clear(json!({"n":2.5}), raw(serde)), "`n` must be a whole number, not 2.5.");
    assert_eq!(clear(json!({"on":"yes"}), raw(serde)), "`on` must be true or false, not the text \"yes\".");
    // The tool's own message, and an error no option explains, stay as they are.
    assert_eq!(clear(json!({"n":"x"}), raw("n: enter a number")), "n: enter a number");
    assert_eq!(clear(json!({"n":3}), raw(serde)), serde);
    // Success and binary bodies are untouched.
    assert_eq!(clarify_type_error(&schema, &json!({"n":"x"}), b"\x00raw".to_vec()), b"\x00raw");
}
