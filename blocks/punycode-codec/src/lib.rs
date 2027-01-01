//! gizza-ai/punycode-codec: domain names between Unicode and ASCII (xn--), and raw Punycode.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_punycode_codec_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    input: String,
    #[serde(default)]
    direction: String,
    #[serde(default)]
    mode: String,
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&a.input, &a.mode, &a.direction).map_err(SkillError::InvalidArgs)
}

const INPUT: &str = "In mode idna: one domain name or a list, in Unicode or with xn-- labels, such as \"bücher.de\" or \"xn--bcher-kva.de, 例え.jp\". Separate names with new lines, commas or semicolons (also 、 ， ；); spaces separate names only if every part has a dot or starts with xn--. At most 1000 names, 10000 labels (parts between dots) and 200000 characters. In a URL (https://bücher.de/a) or e-mail address (info@bücher.de) only the host is converted; the path and the part before the @ stay as they are. Start a URL with https:// if it has a ? or # directly after the host. A comma or semicolon after the slash of a URL belongs to the URL. A name may have at most 253 bytes and a label at most 63 in ASCII form, as in the DNS. One wrong name does not stop the others: it gets valid false and a reason. In mode raw: exactly one string on one line, at most 2000 characters to encode or 10000 characters of Punycode to decode, without the xn-- prefix, such as \"bücher\" or \"bcher-kva\".";
const DIRECTION: &str = "Which form goes into result; in mode idna the output always has both forms. auto: a name with xn-- labels goes to Unicode, any other name to ASCII; a name with both xn-- and Unicode labels goes to ASCII, with a note. to_ascii: always the ASCII form (xn--). to_unicode: always the Unicode form. In mode raw, auto decodes a string that is all ASCII and encodes any other; set to_ascii to encode an ASCII string.";
const MODE: &str = "idna: domain names by UTS 46 with the tables of Unicode 18.0, non-transitional, as current browsers do; older software may refuse characters that were added recently. Each label is made lower case and normalised (NFC), and only labels with non-ASCII characters get xn--. ß, ς and zero-width joiners are kept (straße is xn--strae-oqa); idna2003_ascii has the older reading (strasse). raw: the Punycode of one string by RFC 3492, without the xn-- prefix, labels, lower case, normalisation or any check of domain rules.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("input").required().describe(INPUT))
        .param(Param::enumv("direction", ["auto", "to_ascii", "to_unicode"]).default("auto").describe(DIRECTION))
        .param(Param::enumv("mode", ["idna", "raw"]).default("idna").describe(MODE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PunycodeCodec;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/punycode-codec",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert internationalized domain names to and from Punycode (xn-- form)",
    skill(
        description = "Convert internationalized domain names (IDN) between Unicode and the ASCII form with xn-- labels (Punycode), in both directions, one name or a list, and check whether they are valid. Returns text (a summary), mode, valid_count, invalid_count and names, with one entry per name in the order given: input, kind (domain, url or email), host (the part that was converted), valid (by UTS 46 as in browsers, and within the length limits of the DNS), result (the converted host, null if not valid), direction (to_ascii, to_unicode, or none if both forms are the same), unicode, ascii, full (the whole URL or address with the host replaced), error (code and message: why a name is refused), idna2008_valid and idna2008_reason (the stricter rules that most registries follow: no emoji, symbols or underscores, no hyphen at the ends or in positions 3 and 4; also false if valid is false), idna2003_ascii (the older reading if it is another name, as for ß), labels (input, form, unicode, ascii, scripts, error) and notes. An xn-- label that does not decode, or does not encode back to itself, is refused, because such labels can imitate other names. Scripts are reported per label; mixed scripts (Latin with a Cyrillic а) are noted as a fact, not as a verdict. Mode raw returns raw (direction, result, unicode, punycode) and notes instead of names. Read the notes: they say how unclear input was read. Not covered: whether a name is registered, the character tables of each registry, lookalikes within one script, and the part of an e-mail address before the @. For percent-encoding use url-encode.",
        parameters = schema_json()
    ),
)]
impl PunycodeCodec {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "punycode-codec", run) {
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
                "input": { "type": "string", "description": INPUT },
                "direction": { "type": "string", "enum": ["auto", "to_ascii", "to_unicode"], "default": "auto", "description": DIRECTION },
                "mode": { "type": "string", "enum": ["idna", "raw"], "default": "idna", "description": MODE }
            },
            "required": ["input"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "punycode-codec", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // Python package idna 3.10: bücher.de is xn--bcher-kva.de.
        assert_eq!(
            call(json!({ "input": "info@bücher.de" })).unwrap(),
            json!({
                "text": "\"bücher.de\" in ASCII form is \"xn--bcher-kva.de\".",
                "mode": "idna",
                "names": [{
                    "input": "info@bücher.de", "kind": "email", "host": "bücher.de", "valid": true, "direction": "to_ascii",
                    "result": "xn--bcher-kva.de", "unicode": "bücher.de", "ascii": "xn--bcher-kva.de", "full": "info@xn--bcher-kva.de",
                    "error": null, "idna2008_valid": true, "idna2008_reason": null, "idna2003_ascii": null,
                    "labels": [
                        { "input": "bücher", "form": "unicode", "unicode": "bücher", "ascii": "xn--bcher-kva", "scripts": ["Latin"], "error": null },
                        { "input": "de", "form": "ascii", "unicode": "de", "ascii": "de", "scripts": ["Latin"], "error": null }
                    ],
                    "notes": ["Only the domain of the e-mail address was converted, not the part before the @."]
                }],
                "valid_count": 1, "invalid_count": 0, "notes": []
            })
        );
        // Python: "münchen".encode("punycode") is mnchen-3ya.
        assert_eq!(
            call(json!({ "input": "münchen", "mode": "raw" })).unwrap(),
            json!({
                "text": "\"münchen\" in raw Punycode is \"mnchen-3ya\".", "mode": "raw",
                "raw": { "direction": "to_ascii", "result": "mnchen-3ya", "unicode": "münchen", "punycode": "mnchen-3ya" }, "notes": []
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(INPUT.contains(&format!("At most {} names, {} labels (parts between dots) and {} characters", core::MAX_NAMES, core::MAX_LABELS, core::MAX_CHARS)));
        assert!(INPUT.contains(&format!("at most {} bytes and a label at most {}", core::MAX_NAME, core::MAX_LABEL)));
        assert!(INPUT.contains(&format!("at most {} characters to encode or {} characters of Punycode", core::MAX_TEXT, core::MAX_PUNYCODE)));
        for mode in ["idna", "raw"] {
            assert!(call(json!({ "input": "bücher", "mode": mode })).is_ok());
        }
        assert_eq!(call(json!({ "input": "xn--bcher-kva.de, 例え.jp" })).unwrap()["valid_count"], 2);
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("Enter a domain name"));
        assert!(call(json!({ "input": "a.de", "name": "a.de" })).unwrap_err().contains("unknown field `name`"));
        assert!(call(json!({ "input": "a.de", "mode": "idna2003" })).unwrap_err().contains("mode must be idna or raw"));
    }
}
