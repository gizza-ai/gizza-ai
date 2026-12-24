//! gizza-ai/json-beautify core — pretty-print (or minify) JSON with configurable
//! indentation, validating it in the process. Keys, numbers and strings are
//! kept exactly as written. Pure-Rust.

use serde::de::IgnoredAny;

/// Format `json`. `indent` spaces per level (clamped 0..=8); `indent == 0`
/// produces compact single-line output (minify). Returns a validation error with
/// line/column if the input isn't valid JSON.
///
/// Only the whitespace between tokens changes. Going through a parsed value
/// instead would rewrite large and high-precision numbers (`1.10`, 20-digit
/// IDs) and silently drop repeated keys.
pub fn format(json: &str, indent: usize) -> Result<String, String> {
    if json.trim().is_empty() {
        return Err("no JSON input".into());
    }
    serde_json::from_str::<IgnoredAny>(json).map_err(|e| format!("invalid JSON: {e}"))?;
    respace(json, indent.min(8))
}

/// Deepest nesting accepted. Each level widens every line inside it, so
/// without a limit a few KB of brackets grow into gigabytes of spaces.
const MAX_DEPTH: usize = 128;

/// Re-space already validated JSON.
fn respace(json: &str, indent: usize) -> Result<String, String> {
    let mut out = String::with_capacity(json.len());
    let mut depth = 0usize;
    let newline = |out: &mut String, depth: usize| {
        if indent > 0 {
            out.push('\n');
            out.extend(std::iter::repeat_n(' ', indent * depth));
        }
    };
    let mut chars = json.chars().filter(|c| !matches!(c, '\r')).peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            match c {
                '\\' => out.extend(chars.next()),
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            ' ' | '\t' | '\n' => {}
            '"' => {
                in_string = true;
                out.push(c);
            }
            '{' | '[' => {
                out.push(c);
                while chars.next_if(|c| c.is_ascii_whitespace()).is_some() {}
                // An empty container stays on one line.
                if let Some(close) = chars.next_if(|c| matches!(c, '}' | ']')) {
                    out.push(close);
                } else {
                    depth += 1;
                    if depth > MAX_DEPTH {
                        return Err(format!("JSON is nested more than {MAX_DEPTH} levels deep"));
                    }
                    newline(&mut out, depth);
                }
            }
            '}' | ']' => {
                depth -= 1;
                newline(&mut out, depth);
                out.push(c);
            }
            ',' => {
                out.push(c);
                newline(&mut out, depth);
            }
            ':' => {
                out.push(c);
                if indent > 0 {
                    out.push(' ');
                }
            }
            c => out.push(c),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pretty_default() {
        let out = format(r#"{"b":1,"a":[1,2]}"#, 2).unwrap();
        assert_eq!(out, "{\n  \"b\": 1,\n  \"a\": [\n    1,\n    2\n  ]\n}");
    }

    #[test]
    fn preserves_key_order() {
        // b before a in the input → b before a in the output (not sorted).
        let out = format(r#"{"b":1,"a":2}"#, 2).unwrap();
        assert!(out.find("\"b\"").unwrap() < out.find("\"a\"").unwrap());
    }

    #[test]
    fn indent_four() {
        let out = format(r#"{"a":1}"#, 4).unwrap();
        assert_eq!(out, "{\n    \"a\": 1\n}");
    }

    #[test]
    fn minify_with_zero() {
        let out = format("{\n  \"a\" : 1,\n  \"b\":[1, 2]\n}", 0).unwrap();
        assert_eq!(out, r#"{"a":1,"b":[1,2]}"#);
    }

    #[test]
    fn validates() {
        assert!(format("{bad}", 2).is_err());
        assert!(format("", 2).is_err());
        assert!(format("[1,2,]", 2).is_err()); // trailing comma is invalid JSON
    }

    #[test]
    fn scalars_and_nesting() {
        assert_eq!(format("42", 2).unwrap(), "42");
        let out = format(r#"{"x":{"y":[true,null,"z"]}}"#, 2).unwrap();
        assert!(out.contains("\"y\": [") && out.contains("null"));
    }

    #[test]
    fn repeated_keys_strings_and_empty_containers_survive() {
        let src = r#"{"a":1,"a":2,"s":"x, {y}: \"[z]\" \\","e":[ ],"o":{ }}"#;
        assert_eq!(
            format(src, 2).unwrap(),
            "{\n  \"a\": 1,\n  \"a\": 2,\n  \"s\": \"x, {y}: \\\"[z]\\\" \\\\\",\n  \"e\": [],\n  \"o\": {}\n}"
        );
        assert!(format("[1,2", 2).is_err() && format("[1] x", 2).is_err());
    }

    #[test]
    fn deep_nesting_is_refused() {
        let nested = |n: usize| "[".repeat(n) + "1" + &"]".repeat(n);
        assert!(format(&nested(MAX_DEPTH), 2).is_ok());
        for n in [MAX_DEPTH + 1, 100_000] {
            assert!(format(&nested(n), 2).unwrap_err().contains("128 levels"));
        }
    }

    #[test]
    fn number_literals_survive() {
        let out = format(r#"{"b":100000000000000000000000.5,"c":-0,"d":1.10,"e":12345678901234567890123}"#, 0).unwrap();
        assert_eq!(out, r#"{"b":100000000000000000000000.5,"c":-0,"d":1.10,"e":12345678901234567890123}"#);
    }
}
