//! One line of the list: an address, then its values in any order.

use crate::address::{address, check_not_escaped, Address};
use crate::shown;
use crate::value::{looks_like_value, value, Value, TWO_ADDRESSES};

const SEPARATORS: [char; 2] = [',', ';'];

#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Values {
    pub lastmod: Option<String>,
    pub changefreq: Option<&'static str>,
    pub priority: Option<String>,
}

#[derive(Debug)]
pub(crate) struct Entry {
    pub address: Address,
    pub values: Values,
    /// The text after a comma or semicolon that was read as a value.
    pub split_off: Option<String>,
    /// A comma or semicolon was kept as part of the address.
    pub kept_comma: bool,
    pub trailing_comma: bool,
}

/// A header row such as "url,lastmod,priority". An unknown column is an error.
pub(crate) fn is_header(line: &str) -> Result<bool, String> {
    if line.contains("://") || line.contains('<') || line.len() > 1000 {
        return Ok(false);
    }
    let by_column = line.contains(['\t', ',', ';']);
    let cells: Vec<String> = line
        .split(|c: char| if by_column { matches!(c, '\t' | ',' | ';') } else { c.is_whitespace() })
        .map(|c| c.trim().trim_matches('"').to_lowercase().replace([' ', '-', '_'], ""))
        .filter(|c| !c.is_empty())
        .collect();
    if !matches!(cells.first().map(String::as_str), Some("url" | "urls" | "loc" | "address" | "link" | "page")) {
        return Ok(false);
    }
    for cell in &cells[1..] {
        if !matches!(cell.as_str(), "lastmod" | "lastmodified" | "changefreq" | "changefrequency" | "frequency" | "priority") {
            return Err(format!("the column {} cannot be used. Keep only url, lastmod, changefreq and priority, with url first", shown(cell)));
        }
    }
    Ok(true)
}

pub(crate) fn entry(line: &str, table: bool) -> Result<Entry, String> {
    let line = line.trim();
    if line.len() > 20_000 {
        return Err(format!("{} is too long for an address", shown(line)));
    }
    if line.contains("\\n") && line.to_ascii_lowercase().contains("\\nhttp") {
        return Err("\\n was entered as two characters. Put each address on its own line with a real line break".into());
    }
    let mut found = Entry { address: Address { site: String::new(), path: String::new(), encoded: false, fragment: false }, values: Values::default(), split_off: None, kept_comma: false, trailing_comma: false };
    let (url, rest) = if let Some(quoted) = line.strip_prefix('"') {
        let Some((url, rest)) = quoted.split_once('"') else {
            return Err(format!("{}: the closing double quote is missing", shown(line)));
        };
        if !rest.is_empty() && !rest.starts_with(|c: char| c.is_whitespace() || SEPARATORS.contains(&c)) {
            return Err(format!("{}: put a comma or space after the closing double quote", shown(line)));
        }
        (url.trim(), rest.to_string())
    } else {
        let end = line.find(char::is_whitespace).unwrap_or(line.len());
        let (word, rest) = line.split_at(end);
        // Report an escaped or incomplete address as such, not its semicolons and commas.
        check_not_escaped(word)?;
        if !word.contains("://") {
            address(word)?;
        }
        let (url, values) = split_commas(word, table, &mut found)?;
        (url, format!("{values} {rest}"))
    };
    found.address = address(url)?;
    let tokens = rest.split(|c: char| c.is_whitespace() || SEPARATORS.contains(&c)).map(|t| t.trim_matches('"')).filter(|t| !t.is_empty());
    for token in tokens {
        let twice = |name: &str| Err(format!("there are two {name} values. Keep one. Write decimals with a point (0.8), and put an address with a comma in double quotes"));
        match value(token)? {
            Value::Lastmod(_) if found.values.lastmod.is_some() => return twice("lastmod"),
            Value::Changefreq(_) if found.values.changefreq.is_some() => return twice("changefreq"),
            Value::Priority(_) if found.values.priority.is_some() => return twice("priority"),
            Value::Lastmod(v) => found.values.lastmod = Some(v),
            Value::Changefreq(v) => found.values.changefreq = Some(v),
            Value::Priority(v) => found.values.priority = Some(v),
        }
    }
    Ok(found)
}

/// "0,8" at the end of "https://example.com/a;weekly;0,8".
fn decimal_comma(word: &str) -> Option<&str> {
    let (before, decimals) = word.rsplit_once(',')?;
    let start = before.rfind(SEPARATORS)?;
    let ok = matches!(&before[start + 1..], "0" | "1") && (1..=4).contains(&decimals.len()) && decimals.bytes().all(|b| b.is_ascii_digit());
    ok.then(|| &word[start + 1..])
}

/// Commas and semicolons may be part of an address ("/news,123.html") or stand before a
/// value ("/news,weekly"). Whatever could be both is refused.
fn split_commas<'a>(word: &'a str, table: bool, found: &mut Entry) -> Result<(&'a str, &'a str), String> {
    let mut url = word;
    let mut values = 0;
    let mut single = "";
    while let Some(at) = url.rfind(SEPARATORS) {
        let last = &url[at + 1..];
        let bare = last.trim_matches('"');
        if !bare.is_empty() && value(bare).is_err() {
            break;
        }
        if !bare.is_empty() {
            values += 1;
            single = bare;
        }
        url = &url[..at];
    }
    let tail = &word[url.len()..];
    let unclear = |part: &str| {
        if let Some(decimal) = decimal_comma(word) {
            return Err(format!("{}: write a priority with a point, {} instead of {decimal}. If the text after the comma belongs to the address, put the address in double quotes", shown(word), decimal.replace(',', ".")));
        }
        Err(format!(
            "{}: it is not clear whether {} belongs to the address or is a value. Put the address in double quotes, then the values: \"https://example.com/a,b\", 2026-01-31, weekly, 0.8 (decimals with a point)",
            shown(word),
            shown(part)
        ))
    };
    let kept: Vec<&str> = url.split(SEPARATORS).skip(1).collect();
    if let Some(part) = kept.iter().find(|p| table || values > 0 || looks_like_value(p.trim_matches('"'))) {
        let lower = part.to_ascii_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") {
            return Err(TWO_ADDRESSES.into());
        }
        return unclear(part);
    }
    if kept.iter().any(|p| p.to_ascii_lowercase().starts_with("http")) && url.matches("://").count() > 1 {
        return Err(TWO_ADDRESSES.into());
    }
    if !table && values == 1 && matches!(single, "0" | "1") && tail.matches(SEPARATORS).count() == 1 {
        return unclear(single);
    }
    found.kept_comma = !kept.is_empty();
    if values > 0 {
        found.split_off = Some(tail.to_string());
    } else {
        found.trailing_comma = !tail.is_empty();
    }
    Ok((url, tail))
}
