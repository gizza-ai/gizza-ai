//! mime-type-lookup core: extension to content type and back, from built-in tables.
mod report;
mod split;
mod table;
#[cfg(test)]
mod tests;

pub use report::report;
use serde::Serialize;
use split::{after_dot, starts_with_ignore_case, unquoted};
use table::{EXTENSIONS, TYPES};

pub const MAX_CHARS: usize = 10_000;
pub const MAX_ENTRIES: usize = 100;
/// A wildcard that matches more types than this is not listed.
pub const MAX_LISTED: usize = 200;
/// Top-level types of the IANA registry.
const TOP_LEVEL: [&str; 11] = ["application", "audio", "example", "font", "haptics", "image", "message", "model", "multipart", "text", "video"];

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct OtherType {
    pub content_type: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<&'static str>,
    pub iana: &'static str,
    /// Another name for the main type, rather than another format with the same extension.
    pub same_format: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct ListedType {
    pub content_type: &'static str,
    pub extensions: Vec<&'static str>,
}

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Answer {
    pub input: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iana: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_type: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub other_types: Vec<OtherType>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub matching_types: Vec<ListedType>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// True when a content type was asked about, false for an extension or file name.
    #[serde(skip)]
    pub from_type: bool,
}

/// For messages: short, and without control or text-direction characters.
fn shown(s: &str) -> String {
    let clean = |c: char| !c.is_control() && !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
    let mut out: String = s.chars().filter(|&c| clean(c)).take(61).collect();
    if out.chars().count() > 60 {
        out.pop();
        out.push('…');
    }
    out
}

/// "image / PNG; q=1" as ("image", "png").
fn type_parts(s: &str) -> Option<(String, String)> {
    let (top, sub) = s.split(';').next()?.split_once('/')?;
    Some((top.trim().to_lowercase(), sub.trim().to_lowercase()))
}

fn is_known_type(s: &str) -> bool {
    type_parts(s).is_some_and(|(top, sub)| TYPES.contains_key(format!("{top}/{sub}").as_str()) || sub == "*")
}

/// One letter missing, added, changed or swapped.
fn one_edit(a: &str, b: &str) -> bool {
    // Runs for every row of a table, so most pairs have to be ruled out without copying them.
    if a.chars().count().abs_diff(b.chars().count()) > 1 {
        return false;
    }
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a == b {
        return false;
    }
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[start..], &b[start..]);
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Less => a == &b[1..],
        std::cmp::Ordering::Greater => &a[1..] == b,
        std::cmp::Ordering::Equal => a[1..] == b[1..] || (a.len() > 1 && a[0] == b[1] && a[1] == b[0] && a[2..] == b[2..]),
    }
}

fn answer_extension(input: &str, ext: &str) -> Option<Answer> {
    let (&extension, row) = EXTENSIONS.get_key_value(ext)?;
    let main = *row.types.first()?;
    let canonical = |t: &'static str| TYPES.get(t).and_then(|r| r.usual).unwrap_or(t);
    let other_types = row.types[1..]
        .iter()
        .filter_map(|&t| TYPES.get(t).map(|r| OtherType { content_type: t, format: r.name, iana: r.status, same_format: canonical(t) == canonical(main) }))
        .collect();
    let info = TYPES.get(main)?;
    let mut notes: Vec<String> = row.note.map(String::from).into_iter().collect();
    if let Some(usual) = info.usual {
        let which = if TYPES.get(usual).is_some_and(|r| r.status == "registered") { "registered" } else { "usual" };
        notes.push(format!("The {which} name of this type is {usual}."));
    }
    Some(Answer {
        input: shown(input),
        content_type: Some(main),
        preferred_type: info.usual,
        extension: Some(extension),
        format: info.name,
        iana: Some(info.status),
        other_types,
        notes,
        ..Default::default()
    })
}

/// What the ending of a structured type such as application/ld+json says about its content.
fn suffix_hint(content_type: &str) -> Option<String> {
    let (_, suffix) = content_type.rsplit_once('+')?;
    let (syntax, ext) = match suffix {
        "json" => ("JSON", "json"),
        "xml" => ("XML", "xml"),
        "zip" => ("a ZIP archive", "zip"),
        "yaml" => ("YAML", "yaml"),
        "gzip" => ("gzip-compressed", "gz"),
        "cbor" => ("CBOR", "cbor"),
        _ => return None,
    };
    Some(format!("The ending +{suffix} means that the content is {syntax}, so .{ext} is a reasonable extension."))
}

fn answer_type(input: &str, content_type: &str) -> Option<Answer> {
    let (&content_type, row) = TYPES.get_key_value(content_type)?;
    let usual = row.usual.and_then(|u| TYPES.get_key_value(u));
    let mut notes = Vec::new();
    if let Some((usual, info)) = usual {
        let state = if row.status == "obsolete" { "obsolete" } else { "not registered" };
        let which = if info.status == "registered" { "registered" } else { "usual" };
        notes.push(format!("{content_type} is {state}. The {which} name is {usual}."));
    } else if row.status == "obsolete" {
        notes.push(format!("{content_type} is obsolete and IANA names no replacement."));
    }
    let extensions = match usual {
        Some((_, info)) if row.extensions.is_empty() => info.extensions.clone(),
        _ => row.extensions.clone(),
    };
    if let Some(note) = row.note {
        notes.push(note.into());
    }
    if extensions.is_empty() {
        notes.push("No usual file extension is known for this type.".into());
        notes.extend(suffix_hint(content_type));
    }
    if input.contains(';') {
        notes.push("Everything after the ; (such as charset, codecs or q) was ignored.".into());
    }
    Some(Answer {
        input: shown(input),
        content_type: Some(content_type),
        extension: extensions.first().copied(),
        format: row.name.or(usual.and_then(|(_, info)| info.name)),
        iana: Some(row.status),
        preferred_type: row.usual,
        extensions,
        notes,
        from_type: true,
        ..Default::default()
    })
}

fn answer_wildcard(input: &str, top: &str) -> Result<Answer, String> {
    let mut answer = Answer { input: shown(input), from_type: true, ..Default::default() };
    if top == "*" {
        answer.notes.push("*/* stands for every content type.".into());
        return Ok(answer);
    }
    let types: Vec<ListedType> = TYPES
        .iter()
        .filter(|(t, row)| !row.extensions.is_empty() && t.split_once('/').is_some_and(|(start, _)| start == top))
        .map(|(&content_type, row)| ListedType { content_type, extensions: row.extensions.clone() })
        .collect();
    if types.len() > MAX_LISTED {
        answer.notes.push(format!("{top}/* matches {} types that have an extension, too many to list. Enter an extension or a full type.", types.len()));
    } else if types.is_empty() {
        if !TOP_LEVEL.contains(&top) {
            return Err(format!("\"{}\" matches nothing: there is no kind of content type called \"{}\". The kinds are {}.", shown(input), shown(top), TOP_LEVEL.join(", ")));
        }
        answer.notes.push(format!("No type that starts with {top}/ has a usual file extension."));
    } else {
        answer.notes.push(format!("{} types with an extension. Types without one are not listed.", types.len()));
        answer.matching_types = types;
    }
    Ok(answer)
}

fn unknown_type(input: &str, content_type: &str) -> String {
    let near: Vec<&str> = TYPES.keys().copied().filter(|t| one_edit(content_type, t)).take(5).collect();
    let mut message = format!("\"{}\" is not in the table of known content types.", shown(input));
    if near.is_empty() {
        message.push_str(" Check the spelling. If it is a private or very new type, its own documentation has to name the extension.");
        if let Some(hint) = suffix_hint(content_type) {
            message = format!("{message} {hint}");
        }
    } else {
        message = format!("{message} Did you mean {}?", near.join(" or "));
    }
    message
}

/// Types whose name or description contains the word, those with a description first.
fn search(word: &str) -> Vec<String> {
    let word = word.to_lowercase();
    if word.chars().count() < 3 && word.chars().all(char::is_alphanumeric) {
        return Vec::new();
    }
    let mut found: Vec<(bool, &str, &str)> = TYPES
        .iter()
        .filter(|(t, row)| row.usual.is_none() && (t.contains(&word) || row.name.is_some_and(|n| n.to_lowercase().contains(&word))))
        .filter_map(|(&t, row)| Some((row.name.is_none(), t, *row.extensions.first()?)))
        .collect();
    found.sort();
    found.iter().take(6).map(|(_, t, e)| format!("{t} (.{e})")).collect()
}

fn unknown_extension(name: &str, ext: &str) -> String {
    let mut message = if name.contains('.') {
        format!("The extension \".{}\" is not in the table.", shown(ext))
    } else {
        format!("\"{}\" is not a known extension, and it has no dot, as a file name would.", shown(name))
    };
    // Swapped letters are the likeliest mistake, and a described format the likeliest aim.
    let mut near: Vec<(bool, bool, &str)> = if ext.chars().count() < 3 {
        Vec::new()
    } else {
        let known = |row: &table::ExtensionRow| row.types.first().and_then(|t| TYPES.get(t)).is_some_and(|t| t.name.is_some());
        EXTENSIONS.iter().filter(|(e, _)| one_edit(ext, e)).map(|(&e, row)| (!known(row), e.len() != ext.len(), e)).collect()
    };
    near.sort();
    if near.first().is_some_and(|(unknown, ..)| !unknown) {
        near.retain(|(unknown, ..)| !unknown);
    }
    let near: Vec<String> = near.iter().take(5).map(|(.., e)| format!(".{e}")).collect();
    let earlier = name.rsplit_once('.').and_then(|(rest, _)| after_dot(rest)).filter(|e| EXTENSIONS.contains_key(e.as_str()));
    if let Some(earlier) = earlier {
        message.push_str(&format!(" If the file is a .{earlier}, enter .{earlier}."));
    } else if !near.is_empty() {
        message.push_str(&format!(" Did you mean {}?", near.join(", ")));
    }
    message + " For a file of unknown type, application/octet-stream is the safe choice."
}

/// The last part of a path or URL.
fn base_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn answer_file(input: &str, name: &str) -> Result<Answer, String> {
    let name = name.trim();
    let ext = after_dot(name).filter(|e| !e.is_empty()).ok_or_else(|| format!("\"{}\" has no file extension. Enter a name such as photo.jpg, or the extension alone.", shown(input)))?;
    let mut answer = answer_extension(input, &ext).ok_or_else(|| unknown_extension(name, &ext))?;
    let inner = name.rsplit_once('.').and_then(|(rest, _)| after_dot(&format!(".{rest}")));
    match (inner.as_deref(), ext.as_str()) {
        (Some("tar"), "gz" | "bz2" | "xz" | "zst" | "lz" | "lz4" | "lzma" | "z" | "br") => {
            answer.notes.push(format!("{} names the outer .{ext} format. Inside is a tar archive (application/x-tar).", answer.content_type.unwrap_or_default()));
        }
        (Some("d"), "ts" | "mts") => {
            answer.other_types.retain(|t| t.content_type != "text/typescript");
            answer.content_type = Some("text/typescript");
            answer.format = TYPES.get("text/typescript").and_then(|t| t.name);
            answer.iana = Some("unregistered");
            answer.other_types.clear();
            answer.notes = vec![format!("A name ending in .d.{ext} is a TypeScript declaration file. TypeScript has no registered type: text/typescript is common.")];
        }
        _ => {}
    }
    Ok(answer)
}

fn answer_data_url(input: &str) -> Result<Answer, String> {
    let rest = input.get("data:".len()..).unwrap_or_default();
    let head = rest.split([',', ';']).next().unwrap_or_default().trim();
    let content_type = if head.is_empty() { "text/plain".to_string() } else { head.to_lowercase() };
    let mut answer = answer_type(&content_type, &content_type).ok_or_else(|| unknown_type(head, &content_type))?;
    answer.input = shown(input);
    if head.is_empty() {
        answer.notes.insert(0, "A data URL without a type is text/plain (RFC 2397).".into());
    }
    Ok(answer)
}

/// `index.php` for `index.php?file=a.jpg` or `index.php#top`. A file name may hold
/// a `#`, so there the text before it has to end in a known extension.
fn without_query(name: &str) -> &str {
    let known = |n: &str| after_dot(n).is_some_and(|e| EXTENSIONS.contains_key(e.as_str()));
    let name = name.split_once('?').map_or(name, |(file, _)| if file.contains('.') { file } else { name });
    match name.split_once('#') {
        Some((file, _)) if known(file) && !known(name) => file,
        _ => name,
    }
}

fn answer(input: &str) -> Result<Answer, String> {
    let quoted = unquoted(input);
    let text = quoted.unwrap_or(input).trim();
    if starts_with_ignore_case(text, "data:") {
        return answer_data_url(text);
    }
    if let Some((_, address)) = text.split_once("://") {
        let path = address.split(['?', '#']).next().unwrap_or_default();
        let name = path.split_once('/').map(|(_, p)| base_name(p)).unwrap_or_default();
        if !name.contains('.') {
            return Err(format!("The address \"{}\" does not end in a file name with an extension. Its content type can only be read from the server's Content-Type header.", shown(text)));
        }
        return answer_file(input, name);
    }
    if let Some((top, sub)) = type_parts(text).filter(|_| !text.contains('\\')) {
        let content_type = format!("{top}/{sub}");
        if sub == "*" {
            return answer_wildcard(text, &top);
        }
        if let Some(found) = answer_type(text, &content_type) {
            return Ok(found);
        }
        let vendor = ["vnd.", "prs.", "x-", "x."].iter().any(|p| sub.starts_with(p));
        let looks_like_type = TOP_LEVEL.contains(&top.as_str()) && !sub.contains('/');
        let file = base_name(text.split(['?', '#']).next().unwrap_or(text));
        let known_file = after_dot(file).is_some_and(|e| EXTENSIONS.contains_key(e.as_str()));
        if looks_like_type && (vendor || !known_file) {
            return Err(unknown_type(text, &content_type));
        }
        if !file.contains('.') {
            return Err(format!("\"{}\" is neither a content type nor a file name with an extension. A content type starts with one of {}, as in image/png. To look up several extensions, separate them with commas.", shown(text), TOP_LEVEL.join(", ")));
        }
        let mut found = answer_file(input, file)?;
        if looks_like_type {
            found.notes.push(format!("Read as a file in a folder called {top}, because there is no content type {}.", shown(&content_type)));
        }
        return Ok(found);
    }
    let name = without_query(base_name(text));
    if name.contains('.') || text.contains('\\') {
        return answer_file(input, name);
    }
    let word = name.to_lowercase();
    if let Some(found) = answer_extension(input, &word) {
        return Ok(found);
    }
    if TOP_LEVEL.contains(&word.as_str()) {
        return Err(format!("\"{word}\" is a group of content types, not an extension. Enter {word}/* for the whole group, or one type such as image/png."));
    }
    let found = search(&word);
    if found.is_empty() {
        return Err(unknown_extension(name, &word));
    }
    Err(format!("\"{}\" is not a known extension. Types that mention it: {}. Enter one of these.", shown(name), found.join(", ")))
}

/// Looks up every entry of the input: extensions, file names, paths, URLs and content types.
/// An error if no entry is found; if at least one is, the others carry their own error.
pub fn lookup(input: &str) -> Result<Vec<Answer>, String> {
    const HELP: &str = "Enter a file extension such as .pdf, a file name such as photo.jpg, or a content type such as image/png.";
    let count = input.chars().count();
    if count > MAX_CHARS {
        return Err(format!("The input has {count} characters. The limit is {MAX_CHARS}. Enter only extensions, file names or content types, not the content of a file."));
    }
    let entries = split::split(input);
    if entries.is_empty() {
        return Err(HELP.into());
    }
    if entries.len() > MAX_ENTRIES {
        return Err(format!("The input has {} entries. The limit is {MAX_ENTRIES}. Look them up in parts.", entries.len()));
    }
    let mut listed: Vec<String> = Vec::new();
    let answers: Vec<Answer> = entries
        .into_iter()
        .map(|entry| {
            let mut found = answer(&entry.text).unwrap_or_else(|error| Answer { input: shown(&entry.text), error: Some(error), ..Default::default() });
            if let Some(note) = entry.note {
                found.notes.insert(0, note);
            }
            if !found.matching_types.is_empty() {
                let group = found.input.to_lowercase();
                if listed.contains(&group) {
                    found.matching_types.clear();
                    found.notes = vec!["Already listed above.".into()];
                }
                listed.push(group);
            }
            found
        })
        .collect();
    if answers.iter().all(|a| a.error.is_some()) {
        let errors: Vec<&str> = answers.iter().filter_map(|a| a.error.as_deref()).collect();
        let more = errors.len().saturating_sub(5);
        let tail = match more {
            0 => String::new(),
            1 => "\nAnd 1 more entry was not found.".into(),
            _ => format!("\nAnd {more} more entries were not found."),
        };
        return Err(errors.iter().take(5).copied().collect::<Vec<_>>().join("\n") + &tail);
    }
    Ok(answers)
}
