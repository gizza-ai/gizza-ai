//! csv-json-convert core — pure compute, shared by the chat skill block and the
//! web page. No wafer/wasm-bindgen deps. Converts tabular data between CSV and
//! JSON in either direction, with auto-detection of the input format.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::io;

use serde::ser::{SerializeSeq, Serializer};
use serde_json::{value::RawValue, Map, Number, Value};

/// Conversion direction. `auto` sniffs the input: a payload whose first
/// non-space char is `[` or `{` is treated as JSON (→ CSV), else CSV (→ JSON).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Auto,
    CsvToJson,
    JsonToCsv,
}

impl Direction {
    pub fn parse(s: &str) -> Result<Direction, String> {
        match s.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "" | "auto" => Ok(Direction::Auto),
            "csv-to-json" | "csv2json" | "csv" => Ok(Direction::CsvToJson),
            "json-to-csv" | "json2csv" | "json" => Ok(Direction::JsonToCsv),
            other => Err(format!(
                "unknown direction '{other}' (use auto, csv-to-json, or json-to-csv)"
            )),
        }
    }
}

/// Resolve a delimiter string to a single byte. Accepts a literal char or the
/// words `tab` / `comma` / `semicolon` / `pipe` for convenience.
fn delimiter_byte(delimiter: &str) -> Result<u8, String> {
    let d = match delimiter {
        "" | "," | "comma" => b',',
        "\t" | "tab" | "\\t" => b'\t',
        ";" | "semicolon" => b';',
        "|" | "pipe" => b'|',
        other => {
            let bytes = other.as_bytes();
            if bytes.len() == 1 && !matches!(bytes[0], b'"' | b'\n' | b'\r') {
                bytes[0]
            } else {
                return Err(format!(
                    "delimiter must be a single ASCII character other than a double quote or line break (or tab/comma/semicolon/pipe), got '{other}'"
                ));
            }
        }
    };
    Ok(d)
}

/// Convert CSV/JSON. `headers` controls whether a CSV's first row is treated as
/// field names (csv→json: array of objects vs array of arrays; json→csv: emit a
/// header row from object keys). `pretty` pretty-prints JSON output. `flatten`
/// (json→csv only) expands nested objects/arrays into dot-notation columns
/// (`{"a":{"b":1}}` → column `a.b`) instead of writing them as JSON strings.
/// `max_output` is the largest result in bytes (see `Capped`): output can grow as rows ×
/// columns, so a small input could otherwise exhaust memory.
pub fn convert(
    data: &str,
    direction: Direction,
    delimiter: &str,
    headers: bool,
    pretty: bool,
    flatten: bool,
    max_output: usize,
) -> Result<String, String> {
    // Before direction detection: a BOM would hide the `[` or `{` of JSON.
    let data = data.strip_prefix('\u{feff}').unwrap_or(data);
    if data.trim().is_empty() {
        return Err("input is empty".into());
    }
    let dir = match direction {
        Direction::Auto => {
            let first = data.trim_start().chars().next().unwrap_or(' ');
            if first == '[' || first == '{' {
                Direction::JsonToCsv
            } else {
                Direction::CsvToJson
            }
        }
        d => d,
    };
    let delim = delimiter_byte(delimiter)?;
    match dir {
        Direction::CsvToJson => csv_to_json(data, delim, headers, pretty, max_output),
        Direction::JsonToCsv => {
            let hint = if direction == Direction::Auto {
                "The input starts with '[' or '{', so it was read as JSON; if it is CSV, set direction to csv-to-json."
            } else {
                "If the input is CSV, set direction to csv-to-json."
            };
            json_to_csv(data, delim, headers, flatten, max_output, hint)
        }
        Direction::Auto => unreachable!(),
    }
}

/// Output buffer that refuses to grow past `max` bytes, counted as the result
/// is sent to the caller: inside a JSON string, so a quote or newline takes two.
struct Capped {
    buf: Vec<u8>,
    size: usize,
    max: usize,
}

impl Capped {
    fn new(max: usize) -> Capped {
        Capped {
            buf: Vec::new(),
            size: 0,
            max,
        }
    }

    fn into_string(mut self) -> Result<String, String> {
        self.buf.shrink_to_fit();
        String::from_utf8(self.buf).map_err(|e| format!("output is not UTF-8: {e}"))
    }
}

impl io::Write for Capped {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let escapes: usize = bytes
            .iter()
            .map(|b| match b {
                b'"' | b'\\' | b'\n' | b'\r' | b'\t' => 1,
                0..=0x1f => 5,
                _ => 0,
            })
            .sum();
        self.size += bytes.len() + escapes;
        if self.size > self.max {
            return Err(io::Error::other("output too large"));
        }
        self.buf.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Largest JSON input (bytes) whose parsed rows are kept in memory.
const KEEP_PARSED: usize = 1024 * 1024;

fn too_large(columns: usize, rows: usize, max: usize) -> String {
    format!(
        "output too large ({columns} columns x {rows} rows): the result would be over {} MB. Split the input into smaller parts.",
        max / (1024 * 1024)
    )
}

fn csv_to_json(
    data: &str,
    delim: u8,
    headers: bool,
    pretty: bool,
    max: usize,
) -> Result<String, String> {
    let data = check_csv(data, delim)?;
    let rdr = csv::ReaderBuilder::new()
        .delimiter(delim)
        .has_headers(headers)
        .flexible(true)
        .from_reader(data.as_bytes());
    let mut out = Capped::new(max);
    if pretty {
        write_json(rdr, headers, serde_json::Serializer::pretty(&mut out), max)?;
    } else {
        write_json(rdr, headers, serde_json::Serializer::new(&mut out), max)?;
    }
    out.into_string()
}

/// Write the CSV records as a JSON array, one row at a time.
fn write_json<F: serde_json::ser::Formatter>(
    mut rdr: csv::Reader<&[u8]>,
    headers: bool,
    mut ser: serde_json::Serializer<&mut Capped, F>,
    max: usize,
) -> Result<(), String> {
    let mut keys = if headers {
        let hdr = rdr.headers().map_err(|e| format!("CSV parse error: {e}"))?;
        Some((Keys::new(hdr), hdr.len()))
    } else {
        None
    };
    // Writing to memory fails only when the cap is reached.
    let too_large = |row: usize| {
        format!(
            "output too large: the result passes {} MB at row {row}. Split the input into smaller parts.",
            max / (1024 * 1024)
        )
    };
    let mut seq = ser.serialize_seq(None).map_err(|_| too_large(0))?;
    for (n, rec) in rdr.records().enumerate() {
        let rec = rec.map_err(|e| format!("CSV parse error: {e}"))?;
        let mut columns = rec.len();
        let row = match &mut keys {
            Some((keys, header_len)) => {
                // A short row gets null for its missing columns; cells beyond the
                // header go under blank names, de-duplicated like any other.
                columns = columns.max(*header_len);
                while keys.names.len() < columns {
                    keys.push("");
                }
                let mut obj = Map::new();
                for (i, key) in keys.names[..columns].iter().enumerate() {
                    obj.insert(key.clone(), infer_scalar(rec.get(i).unwrap_or("")));
                }
                Value::Object(obj)
            }
            None => Value::Array(rec.iter().map(infer_scalar).collect()),
        };
        seq.serialize_element(&row).map_err(|_| too_large(n + 1))?;
    }
    seq.end()
        .map_err(|_| too_large(rdr.position().record() as usize))
}

/// Unique JSON keys for the CSV columns: a repeated header `a` becomes `a_2`,
/// `a_3`, … so that no column overwrites another.
struct Keys {
    names: Vec<String>,
    /// Every name in use, including headers that come later in the row.
    used: HashSet<String>,
    /// Next suffix to try for a repeated name.
    next: HashMap<String, usize>,
}

impl Keys {
    fn new(hdr: &csv::StringRecord) -> Keys {
        let mut keys = Keys {
            names: Vec::with_capacity(hdr.len()),
            used: hdr.iter().map(str::to_string).collect(),
            next: HashMap::new(),
        };
        let mut seen = HashSet::new();
        for name in hdr {
            if seen.insert(name) {
                keys.names.push(name.to_string());
            } else {
                keys.push(name);
            }
        }
        keys
    }

    /// Add a column called `name`, or `name_2`, `name_3`, … if that is taken.
    fn push(&mut self, name: &str) {
        let mut key = name.to_string();
        if !self.used.insert(key.clone()) {
            let n = self.next.entry(key.clone()).or_insert(2);
            while !self.used.insert(key.clone()) {
                key = format!("{name}_{n}");
                *n += 1;
            }
        }
        self.names.push(key);
    }
}

/// Reject a quoted field that never closes (the CSV reader would swallow the
/// rest of the file into it) and blank out lines of only spaces/tabs, which the
/// reader then skips like any other empty line. Follows the reader's rules: a
/// quote is special only as the first character of a field.
fn check_csv(data: &str, delim: u8) -> Result<Cow<'_, str>, String> {
    let data = data.strip_prefix('\u{feff}').unwrap_or(data);
    let bytes = data.as_bytes();
    let find = |from: usize, stop: &dyn Fn(u8) -> bool| {
        bytes[from..]
            .iter()
            .position(|&b| stop(b))
            .map_or(bytes.len(), |i| from + i)
    };
    let eol = |b: u8| b == b'\n' || b == b'\r';

    let mut kept = String::new();
    let mut copied = 0;
    let mut pos = 0;
    while pos < bytes.len() {
        let blank_end = find(pos, &|b| b == delim || (b != b' ' && b != b'\t'));
        if blank_end > pos && bytes.get(blank_end).is_none_or(|&b| eol(b)) {
            kept.push_str(&data[copied..pos]);
            copied = blank_end;
            pos = blank_end + 1;
            continue;
        }
        // One record.
        loop {
            if bytes.get(pos) == Some(&b'"') {
                let open = pos;
                pos += 1;
                loop {
                    pos = find(pos, &|b| b == b'"') + 1;
                    if pos > bytes.len() {
                        let line = data[..open].matches('\n').count() + 1;
                        return Err(format!(
                            "CSV parse error: the quoted field that starts on line {line} is never closed. Add the closing quote; if the quote is part of the text, wrap the cell in quotes and double the inner one: \"\"\"x\"."
                        ));
                    }
                    if bytes.get(pos) != Some(&b'"') {
                        break;
                    }
                    pos += 1;
                }
            }
            pos = find(pos, &|b| b == delim || eol(b)) + 1;
            if bytes.get(pos - 1) != Some(&delim) {
                break;
            }
        }
    }
    if copied == 0 {
        return Ok(Cow::Borrowed(data));
    }
    kept.push_str(&data[copied..]);
    Ok(Cow::Owned(kept))
}

/// Infer a JSON scalar from a CSV cell: numbers, booleans, and empty → null;
/// everything else stays a string. Leading-zero / `+`-prefixed strings (e.g. zip
/// codes, phone numbers) are kept as strings, not coerced to numbers.
fn infer_scalar(s: &str) -> Value {
    match s {
        "" => return Value::Null,
        "true" => return Value::Bool(true),
        "false" => return Value::Bool(false),
        _ => {}
    }
    if let Ok(i) = s.parse::<i64>() {
        // Reject re-serialization mismatches (e.g. "007", "+1", "-0").
        if i.to_string() == s {
            return Value::from(i);
        }
    }
    match infer_decimal(s) {
        Some(n) => Value::Number(n),
        None => Value::String(s.to_string()),
    }
}

/// Read a plain decimal: optional `-`, digits with an optional point (`5.00`,
/// `.5`, `5.`) and an optional exponent. Decided by how the text is written, not
/// by whether it is the shortest spelling, so a column of prices gets one type.
/// None for leading zeros, integers too long for 64 bits (usually IDs), values
/// outside the range of a 64-bit float, and a whole number followed by a bare
/// exponent (`1E5`, `12e3`): that is how product codes look, while software that
/// exports numbers writes a point or a sign (`1.5e3`, `1E+05`).
fn infer_decimal(s: &str) -> Option<Number> {
    let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    let unsigned = s.strip_prefix('-').unwrap_or(s);
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(i) => unsigned.split_at(i),
        None => (unsigned, ""),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if !digits(int) || !digits(frac) || (int.is_empty() && frac.is_empty()) {
        return None;
    }
    if int.len() > 1 && int.starts_with('0') {
        return None;
    }
    if !exponent.is_empty() {
        let e = &exponent[1..];
        let unsigned_e = e.strip_prefix(['+', '-']).unwrap_or(e);
        if unsigned_e.is_empty() || !digits(unsigned_e) {
            return None;
        }
        if unsigned_e == e && !mantissa.contains('.') {
            return None;
        }
    } else if !mantissa.contains('.') && int.len() > 18 {
        // The caller has already taken every integer that fits in 64 bits.
        return None;
    }

    if is_shortest(s) {
        return s.parse().ok();
    }
    let f: f64 = s.parse().ok()?;
    let underflow = f == 0.0 && mantissa.bytes().any(|b| matches!(b, b'1'..=b'9'));
    if !f.is_finite() || underflow {
        return None;
    }
    let shortest = Number::from_f64(f)?;
    if same_decimal(s, shortest.as_str()) {
        return Some(shortest);
    }
    // More digits than a 64-bit float holds: keep them all, as valid JSON.
    let sign = if s.starts_with('-') { "-" } else { "" };
    let int = if int.is_empty() { "0" } else { int };
    let point = if frac.is_empty() { "" } else { "." };
    format!("{sign}{int}{point}{frac}{exponent}").parse().ok()
}

/// Whether `text` is certainly how serde_json writes that number, so it needs no
/// round trip through a float: up to 15 digits, no exponent, no spare zeros.
fn is_shortest(text: &str) -> bool {
    text.len() <= 15
        && text.split_once('.').is_some_and(|(int, frac)| {
            let int = int.strip_prefix('-').unwrap_or(int);
            !int.is_empty()
                && !text.contains(['e', 'E'])
                && (frac == "0" || (!frac.is_empty() && !frac.ends_with('0')))
                && (int != "0" || !frac.starts_with("000"))
        })
}

/// Whether two decimal texts are exactly the same number (`5.00` and `5.0`).
fn same_decimal(a: &str, b: &str) -> bool {
    /// Sign, significant digits, and power of ten of the last digit.
    fn parts(s: &str) -> Option<(bool, String, i64)> {
        let unsigned = s.strip_prefix('-').unwrap_or(s);
        let (mantissa, exp) = unsigned.split_once(['e', 'E']).unwrap_or((unsigned, "0"));
        let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let all = format!("{int}{frac}");
        let digits = all.trim_end_matches('0');
        let dropped = all.len() - digits.len();
        let digits = digits.trim_start_matches('0');
        let exp = if digits.is_empty() {
            0
        } else {
            exp.parse::<i64>()
                .ok()?
                .checked_sub(frac.len() as i64)?
                .checked_add(dropped as i64)?
        };
        Some((s.starts_with('-'), digits.to_string(), exp))
    }
    matches!((parts(a), parts(b)), (Some(a), Some(b)) if a == b)
}

/// Numbers are parsed as their source text (serde_json `arbitrary_precision`).
/// Give each one its usual 64-bit float spelling (`1.50` → `1.5`), except where
/// that would change the value: long integers and decimals keep their digits.
fn normalize_numbers(v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(normalize_numbers),
        Value::Object(m) => m.values_mut().for_each(normalize_numbers),
        Value::Number(n) if n.as_str().contains(['.', 'e', 'E']) && !is_shortest(n.as_str()) => {
            let shortest = n.as_str().parse().ok().and_then(Number::from_f64);
            if let Some(shortest) = shortest {
                if same_decimal(n.as_str(), shortest.as_str()) {
                    *n = shortest;
                }
            }
        }
        _ => {}
    }
}

/// Split JSON text into its rows without parsing them: the items of a top-level
/// array, or a single object as a 1-row table.
fn json_rows<'a>(data: &'a str, hint: &str) -> Result<Vec<&'a RawValue>, String> {
    let bad = |e: serde_json::Error| format!("JSON parse error: {e}. {hint}");
    match data.trim_start().chars().next() {
        Some('[') => serde_json::from_str(data).map_err(bad),
        Some('{') => Ok(vec![serde_json::from_str(data).map_err(bad)?]),
        _ => {
            serde_json::from_str::<&RawValue>(data).map_err(bad)?;
            Err(format!(
                "JSON must be an array of rows (or a single object). {hint}"
            ))
        }
    }
}

/// Parse one row. `index` is its position, for error messages.
fn parse_row(raw: &RawValue, index: usize) -> Result<Value, String> {
    let mut row: Value = serde_json::from_str(raw.get())
        .map_err(|e| format!("JSON parse error in row {}: {e}", index + 1))?;
    normalize_numbers(&mut row);
    Ok(row)
}

/// Flatten an object row to dot-notation names; other rows are left alone.
fn flatten_row(row: &Value, index: usize, max: usize) -> Result<Value, String> {
    if !row.is_object() {
        return Ok(row.clone());
    }
    let mut flat = Map::new();
    let mut budget = max;
    match flatten_into(&mut flat, "", row, &mut budget) {
        Ok(()) => Ok(Value::Object(flat)),
        Err(FlattenError::Duplicate(key)) => Err(format!(
            "flatten gives two columns named '{key}' in row {}. Rename one of the keys, or turn flatten off.",
            index + 1
        )),
        Err(FlattenError::TooLarge) => Err(too_large(flat.len(), index + 1, max)),
    }
}

fn json_to_csv(
    data: &str,
    delim: u8,
    headers: bool,
    flatten: bool,
    max: usize,
    hint: &str,
) -> Result<String, String> {
    let rows = json_rows(data, hint)?;
    if rows.is_empty() {
        return Ok(String::new());
    }
    let is_object = |r: &&RawValue| r.get().starts_with('{');
    let all_objects = rows.iter().all(is_object);

    // Parsed rows take many times the memory of their text, so keep them only for
    // ordinary sizes; a larger input is parsed again in the second pass.
    let parsed: Option<Vec<Value>> = if data.len() <= KEEP_PARSED {
        let all = rows.iter().enumerate().map(|(i, raw)| parse_row(raw, i));
        Some(all.collect::<Result<_, _>>()?)
    } else {
        None
    };
    let row = |i: usize| -> Result<Cow<'_, Value>, String> {
        let row = match &parsed {
            Some(all) => Cow::Borrowed(&all[i]),
            None => Cow::Owned(parse_row(rows[i], i)?),
        };
        if flatten {
            return flatten_row(&row, i, max).map(Cow::Owned);
        }
        Ok(row)
    };

    // First pass: the columns. For objects, the union of keys in first-seen
    // order; otherwise the longest row.
    let mut keys: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut key_bytes = 0;
    let (mut narrowest, mut widest) = (usize::MAX, 0);
    for i in 0..rows.len() {
        match &*row(i)? {
            Value::Object(m) if all_objects => {
                for k in m.keys() {
                    if !seen.contains(k) {
                        key_bytes += k.len();
                        seen.insert(k.clone());
                        keys.push(k.clone());
                    }
                }
                if key_bytes > max {
                    return Err(too_large(keys.len(), rows.len(), max));
                }
            }
            other => {
                let width = other.as_array().map_or(1, Vec::len);
                narrowest = narrowest.min(width);
                widest = widest.max(width);
            }
        }
    }
    if let (false, Some(i)) = (all_objects, rows.iter().position(is_object)) {
        if narrowest != widest {
            let j = rows.iter().position(|r| !is_object(r)).unwrap_or(0);
            return Err(format!(
                "JSON rows are mixed: row {} is an object but row {} is not. Make every row an object, or every row an array.",
                i + 1,
                j + 1
            ));
        }
    }

    let columns = if all_objects { keys.len() } else { widest };
    let err = || too_large(columns, rows.len(), max);
    // Every cell takes at least its separator, so this cannot fit.
    if columns.saturating_mul(rows.len()) > max {
        return Err(err());
    }

    // Second pass: the cells. A row without a column gets a blank cell.
    let mut wtr = csv::WriterBuilder::new()
        .delimiter(delim)
        .from_writer(Capped::new(max));
    if all_objects && headers {
        wtr.write_record(&keys).map_err(|_| err())?;
    }
    for i in 0..rows.len() {
        let text = |v: Option<&Value>| v.map(cell_to_string).unwrap_or_default();
        match &*row(i)? {
            Value::Object(m) if all_objects => {
                wtr.write_record(keys.iter().map(|k| text(m.get(k))))
            }
            Value::Array(a) => wtr.write_record((0..columns).map(|c| text(a.get(c)))),
            v => wtr.write_record((0..columns).map(|c| text((c == 0).then_some(v)))),
        }
        .map_err(|_| err())?;
    }
    let out = wtr.into_inner().map_err(|_| err())?;
    out.into_string()
}

enum FlattenError {
    Duplicate(String),
    TooLarge,
}

/// Recursively flatten a JSON value into `out` with dot-notation keys. Objects
/// recurse by key (`a.b`), arrays by index (`a.0`), scalars are inserted as-is.
/// An empty object/array flattens to its own cell so the column still appears.
/// `budget` is the bytes of column names still allowed.
fn flatten_into(
    out: &mut Map<String, Value>,
    prefix: &str,
    v: &Value,
    budget: &mut usize,
) -> Result<(), FlattenError> {
    let join = |k: &str| {
        if prefix.is_empty() {
            k.to_string()
        } else {
            format!("{prefix}.{k}")
        }
    };
    match v {
        Value::Object(m) if !m.is_empty() => {
            for (k, val) in m {
                flatten_into(out, &join(k), val, budget)?;
            }
        }
        Value::Array(a) if !a.is_empty() => {
            for (i, val) in a.iter().enumerate() {
                flatten_into(out, &join(&i.to_string()), val, budget)?;
            }
        }
        // scalar, or empty object/array → leaf
        leaf => {
            *budget = budget
                .checked_sub(prefix.len())
                .ok_or(FlattenError::TooLarge)?;
            if out.insert(prefix.to_string(), leaf.clone()).is_some() {
                return Err(FlattenError::Duplicate(prefix.to_string()));
            }
        }
    }
    Ok(())
}

/// Stringify a JSON value for a CSV cell. Scalars become their plain text;
/// nested arrays/objects become compact JSON so no data is silently dropped.
fn cell_to_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX: usize = 12 * 1024 * 1024;

    fn convert(
        data: &str,
        direction: Direction,
        delimiter: &str,
        headers: bool,
        pretty: bool,
        flatten: bool,
    ) -> Result<String, String> {
        super::convert(data, direction, delimiter, headers, pretty, flatten, MAX)
    }

    /// CSV → compact JSON with headers and a comma.
    fn to_json(data: &str) -> Result<String, String> {
        convert(data, Direction::CsvToJson, ",", true, false, false)
    }

    /// JSON → CSV with headers and a comma.
    fn to_csv(data: &str, flatten: bool) -> Result<String, String> {
        convert(data, Direction::JsonToCsv, ",", true, false, flatten)
    }

    /// The JSON for one cell.
    fn cell(text: &str) -> String {
        let out = to_json(&format!("v,end\n{text},x")).unwrap();
        out.strip_prefix(r#"[{"v":"#)
            .and_then(|o| o.strip_suffix(r#","end":"x"}]"#))
            .unwrap()
            .to_string()
    }

    #[test]
    fn csv_to_json_objects_with_type_inference() {
        let out = convert(
            "name,age,active\nAlice,30,true\nBob,25,false",
            Direction::CsvToJson,
            ",",
            true,
            false,
            false,
        )
        .unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v[0]["name"], "Alice");
        assert_eq!(v[0]["age"], 30);
        assert_eq!(v[0]["active"], true);
        assert_eq!(v[1]["age"], 25);
    }

    #[test]
    fn csv_to_json_no_headers_is_arrays() {
        let out = convert("a,b\nc,d", Direction::CsvToJson, ",", false, false, false).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v, serde_json::json!([["a", "b"], ["c", "d"]]));
    }

    #[test]
    fn json_to_csv_objects_unions_keys() {
        let out = convert(
            r#"[{"a":1,"b":2},{"a":3,"c":4}]"#,
            Direction::JsonToCsv,
            ",",
            true,
            false,
            false,
        )
        .unwrap();
        assert_eq!(out, "a,b,c\n1,2,\n3,,4\n");
    }

    #[test]
    fn json_to_csv_flatten_dot_notation() {
        let out = convert(
            r#"[{"name":"Al","addr":{"city":"NYC","zip":"10001"}}]"#,
            Direction::JsonToCsv,
            ",",
            true,
            false,
            true,
        )
        .unwrap();
        assert_eq!(out, "name,addr.city,addr.zip\nAl,NYC,10001\n");
    }

    #[test]
    fn json_to_csv_without_flatten_keeps_nested_json() {
        let out = convert(
            r#"[{"addr":{"city":"NYC"}}]"#,
            Direction::JsonToCsv,
            ",",
            true,
            false,
            false,
        )
        .unwrap();
        assert_eq!(out, "addr\n\"{\"\"city\"\":\"\"NYC\"\"}\"\n");
    }

    #[test]
    fn auto_detects_json_input() {
        for bom in ["", "\u{feff}"] {
            let data = format!(r#"{bom}[{{"x":"1"}}]"#);
            let out = convert(&data, Direction::Auto, ",", true, false, false).unwrap();
            assert_eq!(out, "x\n1\n");
        }
        let out = convert(r#"[{"x":"1"}]"#, Direction::Auto, ",", true, false, false).unwrap();
        assert_eq!(out, "x\n1\n");
    }

    #[test]
    fn auto_detects_csv_input() {
        let out = convert("x\n1", Direction::Auto, ",", true, false, false).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v[0]["x"], 1);
    }

    #[test]
    fn round_trip_preserves_quoted_commas() {
        let csv = "name,note\nAlice,\"hi, there\"";
        let json = convert(csv, Direction::CsvToJson, ",", true, false, false).unwrap();
        let v: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v[0]["note"], "hi, there");
        // and back to CSV re-quotes the embedded comma
        let back = convert(&json, Direction::JsonToCsv, ",", true, false, false).unwrap();
        assert_eq!(back, "name,note\nAlice,\"hi, there\"\n");
    }

    #[test]
    fn tab_delimiter_word() {
        let out = convert(
            "a\tb\n1\t2",
            Direction::CsvToJson,
            "tab",
            true,
            false,
            false,
        )
        .unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v[0]["a"], 1);
        assert_eq!(v[0]["b"], 2);
    }

    #[test]
    fn leading_zero_stays_string() {
        let out = convert("zip\n007", Direction::CsvToJson, ",", true, false, false).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v[0]["zip"], "007");
    }

    #[test]
    fn empty_input_errors() {
        assert!(convert("   ", Direction::Auto, ",", true, false, false).is_err());
    }

    #[test]
    fn bad_json_errors() {
        assert!(convert("{not json", Direction::JsonToCsv, ",", true, false, false).is_err());
    }

    #[test]
    fn bad_delimiter_errors() {
        assert!(convert("a,b\n1,2", Direction::CsvToJson, "xx", true, false, false).is_err());
    }

    #[test]
    fn plain_decimals_are_numbers_however_they_are_written() {
        // Expected values: Python 3.13 `repr(float(text))`.
        for (text, want) in [
            ("5.00", "5.0"),
            ("12.50", "12.5"),
            ("19.99", "19.99"),
            ("0.10", "0.1"),
            ("-3.20", "-3.2"),
            ("1.5e3", "1500.0"),
            (".5", "0.5"),
            ("-.5", "-0.5"),
            ("5.", "5.0"),
            ("1E+05", "100000.0"),
            ("1e-7", "1e-7"),
            ("1.50E+03", "1500.0"),
            ("-0", "-0.0"),
            ("100.0", "100.0"),
            ("0.000", "0.0"),
        ] {
            assert_eq!(cell(text), want, "{text}");
        }
        assert_eq!(
            to_json("item,price\nWidget,5.00\nThing,19.99").unwrap(),
            r#"[{"item":"Widget","price":5.0},{"item":"Thing","price":19.99}]"#
        );
    }

    #[test]
    fn text_that_is_not_a_plain_number_stays_text() {
        // Leading zeros and `+` per the page; the rest is outside both the JSON
        // number grammar (RFC 8259 section 6) and the forms the page lists.
        for text in [
            "007",
            "00.5",
            "-01",
            "+1",
            "+1.50",
            "1_000",
            "1.2.3",
            "1e5",
            "1E5",
            "12e3",
            "-5e3",
            "1e",
            "1e+",
            "e5",
            ".",
            "-",
            "-.",
            ".e5",
            "--1",
            "0x10",
            "inf",
            "NaN",
            "infinity",
            "1 000",
            "5%",
            "$5.00",
            "1-2",
            "١٢",
            "2024-01-31",
        ] {
            assert_eq!(cell(text), format!("\"{text}\""));
        }
    }

    #[test]
    fn number_digits_are_never_lost() {
        // Too long for a 64-bit integer: an ID more often than a quantity.
        assert_eq!(cell("12345678901234567890"), r#""12345678901234567890""#);
        // The same when a float could hold the value exactly.
        for text in ["10000000000000000000", "20000000000000000000000"] {
            assert_eq!(cell(text), format!("\"{text}\""));
        }
        // Decimals keep their type and all their digits.
        assert_eq!(cell("3.14159265358979323846"), "3.14159265358979323846");
        assert_eq!(cell("-.12345678901234567890"), "-0.12345678901234567890");
        // Outside binary64 (max 1.797...e308, min 4.94e-324; IEEE 754).
        assert_eq!(cell("1e+400"), r#""1e+400""#);
        assert_eq!(cell("1e-400"), r#""1e-400""#);
        assert_eq!(cell("0e+99999999999999999999"), "0.0");
        assert_eq!(
            cell("1.0e99999999999999999999"),
            r#""1.0e99999999999999999999""#
        );
    }

    #[test]
    fn type_inference_limits_described_on_the_page() {
        assert_eq!(cell("TRUE"), r#""TRUE""#);
        assert_eq!(cell("False"), r#""False""#);
        assert_eq!(cell("null"), r#""null""#);
        assert_eq!(cell(" 2"), r#"" 2""#);
        assert_eq!(cell("\"123\""), "123");
        assert_eq!(cell("\"true\""), "true");
        assert_eq!(to_json("a, b\n1, 2").unwrap(), r#"[{"a":1," b":" 2"}]"#);
    }

    #[test]
    fn repeated_headers_keep_every_column() {
        // Input cells are 1, 2, 3 …: each must be present exactly once.
        assert_eq!(
            to_json("a,a,b\n1,2,3").unwrap(),
            r#"[{"a":1,"a_2":2,"b":3}]"#
        );
        // A suffix never takes the name of a real column.
        assert_eq!(
            to_json("a,a,a_2,a\n1,2,3,4").unwrap(),
            r#"[{"a":1,"a_3":2,"a_2":3,"a_4":4}]"#
        );
        assert_eq!(to_json(",x,\n1,2,3").unwrap(), r#"[{"":1,"x":2,"_2":3}]"#);
    }

    #[test]
    fn long_rows_keep_every_cell() {
        assert_eq!(
            to_json("a,b\n1,2,3,4\n5,6\n7,8,9").unwrap(),
            r#"[{"a":1,"b":2,"":3,"_2":4},{"a":5,"b":6},{"a":7,"b":8,"":9}]"#
        );
    }

    #[test]
    fn short_rows_are_padded_with_null() {
        // Same as Python 3.13 csv.DictReader: {'a': '1', 'b': '2', 'c': None}.
        assert_eq!(
            to_json("a,b,c\n1,2\n3").unwrap(),
            r#"[{"a":1,"b":2,"c":null},{"a":3,"b":null,"c":null}]"#
        );
    }

    #[test]
    fn blank_lines_are_skipped() {
        let want = r#"[{"a":1,"b":2},{"a":3,"b":4}]"#;
        assert_eq!(to_json("a,b\n1,2\n   \n3,4\n \t \n").unwrap(), want);
        assert_eq!(
            to_json("  \r\na,b\r\n1,2\r\n \r\n\r\n3,4\r\n ").unwrap(),
            want
        );
        // Not blank: quoted spaces, spaces inside a quoted cell, and a row whose
        // separators are themselves whitespace.
        assert_eq!(to_json("a\n\"  \"").unwrap(), r#"[{"a":"  "}]"#);
        assert_eq!(to_json("a\n\"x\n  \ny\"").unwrap(), r#"[{"a":"x\n  \ny"}]"#);
        assert_eq!(
            convert("a\tb\n\t", Direction::CsvToJson, "tab", true, false, false).unwrap(),
            r#"[{"a":null,"b":null}]"#
        );
    }

    #[test]
    fn unterminated_quote_is_an_error() {
        // Python 3.13 csv.reader(strict=True): "unexpected end of data".
        let err = to_json("a,b\n\"x,2\n3,4").unwrap_err();
        assert!(err.contains("starts on line 2 is never closed"), "{err}");
        for bad in [
            "\"",
            "a,\"",
            "a\n\"x\"\"",
            "\u{feff}\"a,b\n1,2",
            "é\n1\n\"é",
        ] {
            assert!(to_json(bad).is_err(), "{bad:?}");
        }
        // Balanced or literal quotes; values as Python csv.reader(strict=True).
        assert_eq!(
            to_json("k\n5\" pipe\n\"say \"\"hi\"\"\nbye\"").unwrap(),
            r#"[{"k":"5\" pipe"},{"k":"say \"hi\"\nbye"}]"#
        );
        assert_eq!(
            to_json("a,b\n\"\",\"\"\"\"").unwrap(),
            r#"[{"a":null,"b":"\""}]"#
        );
    }

    #[test]
    fn sparse_or_repetitive_input_hits_the_cap_not_memory() {
        // 5,000 rows with a key each: 25,000,000 cells, 1 separator per cell.
        let sparse = |n: usize| {
            let rows: Vec<String> = (0..n).map(|i| format!("{{\"k{i}\":{i}}}")).collect();
            format!("[{}]", rows.join(","))
        };
        let err = to_csv(&sparse(5000), false).unwrap_err();
        assert!(
            err.contains("output too large (5000 columns x 5000 rows)"),
            "{err}"
        );
        // Used to work, still does: 3,000 rows x 3,000 one-byte separators, the
        // digits of 0..2999 (10 + 180 + 2700 + 8000), and the header with a "k"
        // on each name (digits + 3000 + 3000 separators).
        let digits = 10 + 180 + 2700 + 8000;
        assert_eq!(
            to_csv(&sparse(3000), false).unwrap().len(),
            3000 * 3000 + digits + digits + 6000
        );
        // CSV → JSON repeats the header on every row: 12 * 1024 * 1024 / 50,008
        // (header, 4 quotes with their escapes, `:1`, braces, comma) = 251.6.
        let long_header = format!("{}\n{}", "h".repeat(50_000), "1\n".repeat(400));
        let err = to_json(&long_header).unwrap_err();
        assert!(err.contains("the result passes 12 MB at row 252"), "{err}");
        // ... and pads short rows.
        let wide = format!("{}\n{}", "c,".repeat(20_000), "1\n".repeat(20_000));
        assert!(to_json(&wide).unwrap_err().contains("output too large"));
        // Flatten repeats the outer name in every column.
        let flat = format!("{{\"{}\":[{}0]}}", "p".repeat(50_000), "0,".repeat(20_000));
        assert!(to_csv(&flat, true)
            .unwrap_err()
            .contains("output too large"));
        assert!(to_csv(&flat, false).is_ok());
    }

    #[test]
    fn flatten_name_clash_is_an_error() {
        let err = to_csv(r#"[{"x":1},{"a.b":1,"a":{"b":2}}]"#, true).unwrap_err();
        assert!(err.contains("two columns named 'a.b' in row 2"), "{err}");
        // The same name from different rows is one column, nothing lost.
        assert_eq!(
            to_csv(r#"[{"a.b":1},{"a":{"b":2}}]"#, true).unwrap(),
            "a.b\n1\n2\n"
        );
    }

    #[test]
    fn short_json_rows_are_padded_and_mixed_rows_explained() {
        // RFC 4180 section 2.4: each line should have the same number of fields.
        assert_eq!(to_csv("[[1,2],[3]]", false).unwrap(), "1,2\n3,\n");
        assert_eq!(
            to_csv("[[1],[2,3,4],5]", false).unwrap(),
            "1,,\n2,3,4\n5,,\n"
        );
        // Mixed rows of one cell each always worked; the object is still flattened.
        assert_eq!(
            to_csv(r#"[{"a":{"b":1}},[2],3]"#, true).unwrap(),
            "\"{\"\"a.b\"\":1}\"\n2\n3\n"
        );
        let err = to_csv(r#"[{"a":1},[1,2],3]"#, false).unwrap_err();
        assert!(err.contains("row 1 is an object but row 2 is not"), "{err}");
    }

    #[test]
    fn json_errors_say_how_to_read_the_input_as_csv() {
        let auto = convert("[x],y\n1,2", Direction::Auto, ",", true, false, false).unwrap_err();
        let forced = to_csv("a,b\n1,2", false).unwrap_err();
        let scalar = to_csv("5", false).unwrap_err();
        for err in [auto, forced, scalar] {
            assert!(err.contains("set direction to csv-to-json"), "{err}");
        }
        assert_eq!(to_json("[x],y\n1,2").unwrap(), r#"[{"[x]":1,"y":2}]"#);
    }

    #[test]
    fn delimiter_must_be_one_usable_ascii_character() {
        for bad in ["§", "\"", "\n", "\r", "xx"] {
            let err = convert("a,b\n1,2", Direction::CsvToJson, bad, true, false, false);
            assert!(
                err.unwrap_err().contains("single ASCII character"),
                "{bad:?}"
            );
        }
        assert_eq!(
            convert("a:b\n1:2", Direction::CsvToJson, ":", true, false, false).unwrap(),
            r#"[{"a":1,"b":2}]"#
        );
    }

    #[test]
    fn number_shortcut_agrees_with_the_float_round_trip() {
        for int in ["0", "-0", "7", "-12", "100", "123456789"] {
            for frac in [
                "0", "1", "01", "001", "0001", "00001", "10", "25", "99999", "000",
            ] {
                let text = format!("{int}.{frac}");
                if is_shortest(&text) {
                    let f: f64 = text.parse().unwrap();
                    assert_eq!(Value::from(f).to_string(), text);
                }
            }
        }
        assert!(is_shortest("19.99") && !is_shortest("0.0001") && !is_shortest("5.00"));
    }

    #[test]
    fn large_input_gives_the_same_rows() {
        // Past KEEP_PARSED the rows are parsed twice instead of kept.
        let n = KEEP_PARSED / 16;
        let rows = vec![r#"{"a":1.50,"b":{"c":"x"}}"#; n].join(",");
        assert_eq!(
            to_csv(&format!("[{rows}]"), true).unwrap(),
            format!("a,b.c\n{}", "1.5,x\n".repeat(n))
        );
    }

    #[test]
    fn json_syntax_is_checked_in_every_row() {
        for bad in [
            "[{\"a\":1},{\"a\":}]",
            "[1,2",
            "[1] x",
            "{\"a\":1}{",
            "[\"\\ud800\"]",
            "[01]",
        ] {
            let err = to_csv(bad, false).unwrap_err();
            assert!(err.starts_with("JSON parse error"), "{bad}: {err}");
        }
        assert_eq!(to_csv(" \n{\"a\":1} ", false).unwrap(), "a\n1\n");
        assert_eq!(to_csv("[]", false).unwrap(), "");
    }

    #[test]
    fn long_json_numbers_keep_their_digits() {
        // First two: Python 3.13 json.loads + csv.writer.
        assert_eq!(
            to_csv(
                r#"[{"f":123456789012345678901234567890,"n":-9223372036854775809,"d":0.12345678901234567890,"o":{"x":[123456789012345678901234567890]}}]"#,
                false
            )
            .unwrap(),
            "f,n,d,o\n123456789012345678901234567890,-9223372036854775809,0.12345678901234567890,\"{\"\"x\"\":[123456789012345678901234567890]}\"\n"
        );
        // Values that fit are written as before.
        assert_eq!(
            to_csv(
                r#"[[1.50,1e3,1E100,2.0,18446744073709551615,[1.50]]]"#,
                false
            )
            .unwrap(),
            "1.5,1000.0,1e+100,2.0,18446744073709551615,[1.5]\n"
        );
    }
}
