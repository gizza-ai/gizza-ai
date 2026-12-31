//! From what somebody typed to codes: numbers, names, status lines, classes and ranges.
use crate::codes::{Code, CODES};
use crate::shown;

pub const HELP: &str = "Enter a code such as 404, a name such as Too Many Requests, a status line such as HTTP/1.1 503, or a class such as 4xx.";

pub enum Ask {
    Code { code: u16, notes: Vec<String> },
    List { from: u16, to: u16, vendor: Option<&'static str>, note: Option<String> },
}

/// Words around a code or name that say nothing about which one is meant.
const NOISE: [&str; 34] = [
    "http", "https", "status", "statuscode", "httpstatus", "httpstatuscode", "httperror", "code", "codes", "error", "errors", "err", "response", "responses", "reason", "sc", "e", "h", "class", "range", "got", "returned", "page",
    "what", "whats", "is", "does", "mean", "means", "meaning", "the", "a", "an", "of",
];

/// Names that may stand next to a code, or alone for all codes of that vendor.
const VENDORS: [&str; 17] = [
    "nginx", "cloudflare", "aws", "shopify", "laravel", "twitter", "spring", "microsoft", "exchange", "iis", "esri", "arcgis", "cpanel", "cloudlinux", "pantheon", "anthropic", "tornado",
];

/// Other ways to say it. With more than one code it is a question back.
const ALIASES: &[(&str, &[u16])] = &[
    ("nonauthoritativeinfo", &[203]),
    ("movedtemporary", &[302]),
    ("temporarilymoved", &[302]),
    ("movedpermanent", &[301]),
    ("permanentlymoved", &[301]),
    ("unauthorised", &[401]),
    ("unauthenticated", &[401]),
    ("notauthenticated", &[401]),
    ("authenticationrequired", &[401, 407, 511]),
    ("notauthorized", &[401, 403]),
    ("notauthorised", &[401, 403]),
    ("accessdenied", &[401, 403]),
    ("permissiondenied", &[401, 403]),
    ("notallowed", &[403, 405]),
    ("blocked", &[403, 430, 444, 451]),
    ("missing", &[404, 410]),
    ("timeout", &[408, 504, 522, 524, 599]),
    ("timedout", &[408, 504, 522, 524, 599]),
    ("toolarge", &[413, 414, 431, 494]),
    ("filetoolarge", &[413]),
    ("teapot", &[418]),
    ("iamateapot", &[418]),
    ("validationerror", &[400, 422]),
    ("validationfailed", &[400, 422]),
    ("toomanyrequest", &[429]),
    ("ratelimit", &[429]),
    ("ratelimited", &[429]),
    ("ratelimiting", &[429]),
    ("ratelimitexceeded", &[429]),
    ("requestheaderorcookietoolarge", &[400, 431, 494]),
    ("internalerror", &[500]),
    ("unavailable", &[503, 451]),
    ("maintenance", &[503]),
    ("overloaded", &[503, 529]),
    ("unused", &[306, 418]),
];

#[derive(Debug, PartialEq)]
enum Token {
    /// Digits, with dots inside.
    Number(String),
    /// Lowercase letters, apostrophes removed.
    Word(String),
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’' | '‘' | '`')
}

fn compact(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn tokens(s: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() {
            let mut number = String::from(c);
            while let Some(&next) = chars.peek() {
                let dot = next == '.' && chars.clone().nth(1).is_some_and(|d| d.is_ascii_digit());
                if !next.is_ascii_digit() && !dot {
                    break;
                }
                number.push(next);
                chars.next();
            }
            out.push(Token::Number(number));
        } else if c.is_alphabetic() {
            let mut word: String = c.to_lowercase().collect();
            while let Some(&next) = chars.peek() {
                if !next.is_alphabetic() && !is_apostrophe(next) {
                    break;
                }
                if !is_apostrophe(next) {
                    word.extend(next.to_lowercase());
                }
                chars.next();
            }
            out.push(Token::Word(word));
        }
    }
    out
}

/// "HTTP/2" and "HTTP/1.1" say nothing about the code.
fn without_version(tokens: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::new();
    for token in tokens {
        let after_http = matches!(out.last(), Some(Token::Word(w)) if matches!(w.as_str(), "http" | "https" | "h"));
        if after_http && matches!(&token, Token::Number(n) if matches!(n.as_str(), "0.9" | "1" | "1.0" | "1.1" | "2" | "2.0" | "3" | "3.0")) {
            continue;
        }
        out.push(token);
    }
    out
}

/// Full-width forms as ASCII, without quotes, brackets and list marks around it.
fn clean(s: &str) -> String {
    let folded: String = s.chars().map(|c| if matches!(c, '\u{ff01}'..='\u{ff5e}') { char::from_u32(c as u32 - 0xfee0).unwrap_or(c) } else { c }).collect();
    let mut s = folded.trim();
    for mark in ["- ", "* ", "• ", "< ", "> "] {
        s = s.strip_prefix(mark).unwrap_or(s).trim_start();
    }
    s.trim_matches(|c: char| c.is_whitespace() || is_apostrophe(c) || matches!(c, '"' | '“' | '”' | '„' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | ':' | '.' | '!' | '?')).into()
}

fn is_status_line(line: &str) -> bool {
    clean(line).get(..5).is_some_and(|start| start.eq_ignore_ascii_case("HTTP/"))
}

/// The entries, and a remark if part of the input was left out.
pub fn split(input: &str) -> (Vec<String>, Option<String>) {
    let mut lines: Vec<&str> = input.split(['\n', '\r', '\u{2028}', '\u{2029}']).filter(|l| !l.trim().is_empty()).collect();
    let mut note = None;
    // A copied response: numbers in its headers, such as Content-Length: 500, are not codes.
    if lines.len() > 1 && lines.iter().any(|l| is_status_line(l)) && lines.iter().any(|l| !is_status_line(l)) {
        lines.retain(|l| is_status_line(l));
        note = Some("Read as a copied response: only the status lines (HTTP/...) were used, not the headers or the body.".to_string());
    }
    let entries = lines.iter().flat_map(|l| l.split([',', ';', '|', '，', '；', '、'])).map(clean).filter(|e| !e.is_empty()).collect();
    (entries, note)
}

fn label(c: &Code) -> String {
    match (c.name, c.other_names.first()) {
        ("(Unused)", Some(other)) => format!("{} {other}", c.code),
        _ => format!("{} {}", c.code, c.name),
    }
}

fn labels(codes: &[u16]) -> String {
    let named: Vec<String> = codes.iter().filter_map(|&code| crate::codes::find(code)).map(label).collect();
    match named.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => named.join(""),
    }
}

fn alias(key: &str) -> Option<&'static [u16]> {
    ALIASES.iter().find(|(name, _)| *name == key).map(|(_, codes)| *codes)
}

fn has_name(c: &Code, key: &str) -> bool {
    compact(c.name) == key || c.other_names.iter().any(|n| compact(n) == key)
}

/// The code with exactly this name; registered codes win.
fn exact(key: &str) -> Option<&'static Code> {
    let mut found: Vec<&Code> = CODES.iter().filter(|c| c.name != "(Unused)" || key != "unused").filter(|c| has_name(c, key)).collect();
    found.sort_by_key(|c| !c.used_by.is_empty());
    found.first().copied()
}

/// Names in programs: StatusNotFound, SC_NOT_FOUND, HTTP_404_NOT_FOUND, HttpStatusCode.NotFound.
fn without_prefix(key: &str) -> &str {
    ["httpstatuscode", "httpstatus", "statuscode", "status", "https", "http", "sc"].iter().find_map(|p| key.strip_prefix(p).filter(|rest| !rest.is_empty())).unwrap_or(key)
}

/// Codes whose name contains all of these words.
fn partial(words: &[&str]) -> Vec<u16> {
    let fits = |name: &str| {
        let parts: Vec<String> = name.split(|c: char| !c.is_alphanumeric() && !is_apostrophe(c)).map(compact).collect();
        words.iter().all(|w| parts.iter().any(|p| p == w))
    };
    let mut found: Vec<u16> = CODES.iter().filter(|c| fits(c.name) || c.other_names.iter().any(|n| fits(n))).map(|c| c.code).collect();
    found.sort_unstable();
    found
}

/// Letters to insert, delete, change or swap; both strings are short.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows: Vec<Vec<usize>> = vec![(0..=b.len()).collect()];
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let same = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (rows[i - 1][j] + 1).min(row[j - 1] + 1).min(rows[i - 1][j - 1] + same);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            row.push(best);
        }
        rows.push(row);
    }
    rows[a.len()][b.len()]
}

fn similar(key: &str) -> Vec<u16> {
    let length = key.chars().count();
    if !(4..=50).contains(&length) {
        return Vec::new();
    }
    let limit = if length < 8 { 1 } else { 2 };
    let near = |name: &str| distance(key, &compact(name)) <= limit;
    let mut found: Vec<u16> = CODES.iter().filter(|c| near(c.name) || c.other_names.iter().any(|n| near(n))).map(|c| c.code).collect();
    found.sort_unstable();
    found.truncate(5);
    found
}

pub fn used_by(c: &Code, vendor: &str) -> bool {
    let names = |s: &str| s.to_lowercase().split(|x: char| !x.is_alphanumeric()).any(|w| w == vendor);
    names(c.used_by) || c.also.iter().any(|(by, ..)| names(by))
}

fn name_note(c: &Code, key: &str) -> Option<String> {
    let other = c.other_names.iter().find(|n| compact(n) == key)?;
    Some(match c.name {
        "(Unused)" => format!("\"{other}\" is a name that people use; the registry has {} as unused.", c.code),
        name => format!("\"{other}\" is an older or unofficial name of {}. The current name is \"{name}\".", c.code),
    })
}

fn by_name(entry: &str, all: &[&str], words: &[&str]) -> Result<Ask, String> {
    let full = all.concat();
    let short = words.concat();
    for key in [full.as_str(), short.as_str(), without_prefix(&full), without_prefix(&short)] {
        if let Some(c) = exact(key) {
            return Ok(Ask::Code { code: c.code, notes: name_note(c, key).into_iter().collect() });
        }
        match alias(key) {
            Some(&[code]) => return Ok(Ask::Code { code, notes: vec![format!("\"{}\" was read as {}.", shown(entry), labels(&[code]))] }),
            Some(codes) => return Err(format!("\"{}\" can mean {}. Enter the number.", shown(entry), labels(codes))),
            None => {}
        }
    }
    let found = if words.is_empty() { Vec::new() } else { partial(words) };
    match found.as_slice() {
        [] => {}
        &[code] => return Ok(Ask::Code { code, notes: vec![format!("\"{}\" was read as {}.", shown(entry), labels(&[code]))] }),
        many if many.len() <= 8 => return Err(format!("\"{}\" can mean {}. Enter the number.", shown(entry), labels(many))),
        many => return Err(format!("\"{}\" occurs in the names of {} codes. Enter the number or the full name.", shown(entry), many.len())),
    }
    let mut near = similar(&short);
    if near.is_empty() {
        near = words.iter().filter(|w| w.chars().count() > 3).flat_map(|w| partial(&[w])).collect();
        near.sort_unstable();
        near.dedup();
        if near.len() > 5 {
            near.clear();
        }
    }
    if near.is_empty() {
        return Err(format!("\"{}\" is not a known status code or name. {HELP}", shown(entry)));
    }
    Err(format!("\"{}\" is not a known name. Did you mean {}?", shown(entry), labels(&near)))
}

/// "404", or "404.3" as Microsoft IIS writes it.
fn code_of(number: &str, entry: &str) -> Result<(u16, Option<String>), String> {
    let (main, sub) = number.split_once('.').map_or((number, None), |(m, s)| (m, Some(s)));
    if sub.is_some_and(|s| s.contains('.')) {
        return Err(format!("\"{}\" is not a status code. {HELP}", shown(entry)));
    }
    if main.chars().all(|c| c == '0') {
        return Err(format!("{} is not a status code. Programs such as curl show 000 or 0 when they got no HTTP response at all: the connection failed, was blocked or timed out.", shown(main)));
    }
    if let (1, Some(2)) = (main.len(), sub.map(str::len)) {
        let http = number.replace('.', "");
        return Err(format!("\"{number}\" is how the CoAP protocol writes its codes, not HTTP. If you mean the HTTP code, enter {http}."));
    }
    let code = main.parse::<u16>().ok().filter(|code| main.len() == 3 && *code >= 100);
    let Some(code) = code else {
        let class = match main {
            "1" | "2" | "3" | "4" | "5" => format!(" For all codes that start with {main}, enter {main}xx."),
            _ if main.len() == 4 && main.starts_with('1') => " Cloudflare shows numbers such as 1016 or 1020 together with an HTTP code, often 403 or 530: they are its own error numbers.".into(),
            _ => String::new(),
        };
        let comma = if main.len() < 3 { " A comma separates two entries." } else { "" };
        return Err(format!("\"{}\" is not a status code: they have three digits, from 100 to 599.{class}{comma}", shown(number)));
    };
    let note = sub.map(|s| format!("Read as {code}. The .{} after it was ignored; Microsoft IIS writes such numbers in its log to give the exact reason.", shown(s)));
    Ok((code, note))
}

fn class_list(digit: char, note: Option<String>) -> Ask {
    let from = digit.to_digit(10).unwrap_or(0) as u16 * 100;
    Ask::List { from, to: from + 99, vendor: None, note }
}

/// "4xx", "50x", "5**", "the 500s", "4xx-5xx": from and to of each.
fn class_pattern(entry: &str) -> Option<Result<Vec<Ask>, String>> {
    let lower = entry.to_lowercase();
    let any = |c: char| matches!(c, 'x' | '*');
    let mut hits: Vec<(u16, u16)> = Vec::new();
    for word in lower.split(|c: char| !c.is_alphanumeric() && c != '*') {
        let c: Vec<char> = word.chars().collect();
        let digit = |c: char| c.to_digit(10).map_or(0, |d| d as u16);
        match c.as_slice() {
            [d, y, z] if d.is_ascii_digit() && any(*y) && any(*z) => hits.push((digit(*d) * 100, digit(*d) * 100 + 99)),
            [d, y, z] if d.is_ascii_digit() && y.is_ascii_digit() && any(*z) => hits.push((digit(*d) * 100 + digit(*y) * 10, digit(*d) * 100 + digit(*y) * 10 + 9)),
            [d, '0', '0', 's'] if d.is_ascii_digit() => hits.push((digit(*d) * 100, digit(*d) * 100 + 99)),
            _ => {}
        }
    }
    let (first, last) = (hits.first()?, hits.last()?);
    if let Some((from, _)) = hits.iter().find(|(from, _)| !(100..600).contains(from)) {
        return Some(Err(format!("There is no class {}xx. The classes are 1xx, 2xx, 3xx, 4xx and 5xx.", from / 100)));
    }
    if hits.len() == 2 && first.0 < last.0 && ["-", "–", "—", "..", " to "].iter().any(|sep| lower.contains(sep)) {
        hits = vec![(first.0, last.1)];
    }
    Some(Ok(hits.into_iter().map(|(from, to)| Ask::List { from, to, vendor: None, note: None }).collect()))
}

fn class_name(key: &str) -> Option<Ask> {
    let key = ["codes", "code", "class"].iter().fold(key, |k, end| k.strip_suffix(end).unwrap_or(k));
    let (digit, note) = match key {
        "all" | "list" | "listall" | "every" | "everything" | "allhttpstatus" | "allhttp" | "allstatus" => return Some(Ask::List { from: 100, to: 999, vendor: None, note: None }),
        "informational" => ('1', None),
        "success" | "successful" => ('2', None),
        "redirect" | "redirects" | "redirection" => ('3', None),
        "clienterror" | "clienterrors" => ('4', None),
        "servererror" | "servererrors" => ('5', Some("\"Server error\" was read as the whole class 5xx. For Internal Server Error enter 500.".to_string())),
        _ => return None,
    };
    Some(class_list(digit, note))
}

/// "400-499", "520 to 526".
fn range(entry: &str) -> Option<Result<Ask, String>> {
    let digits = |s: &str| (s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<u16>().ok()).flatten();
    let (a, b) = ["...", "..", "–", "—", "-", " to "].iter().find_map(|sep| entry.split_once(sep))?;
    let (from, to) = (digits(a.trim())?, digits(b.trim())?);
    if from > to {
        return Some(Err(format!("The range \"{}\" ends before it starts. Enter {to}-{from}.", shown(entry))));
    }
    Some(Ok(Ask::List { from, to, vendor: None, note: Some(format!("All codes from {from} to {to} that have a known meaning.")) }))
}

fn single(entry: &str) -> Result<Vec<Ask>, String> {
    let mut start = entry.chars();
    if matches!(start.next(), Some('-' | '−' | '–')) && start.next().is_some_and(|c| c.is_ascii_digit()) {
        return Err(format!("\"{}\" is negative. Status codes go from 100 to 599. {HELP}", shown(entry)));
    }
    if let Some(found) = range(entry) {
        return found.map(|ask| vec![ask]);
    }
    if let Some(found) = class_pattern(entry) {
        return found;
    }
    let tokens = without_version(tokens(entry));
    let numbers: Vec<&str> = tokens.iter().filter_map(|t| if let Token::Number(n) = t { Some(n.as_str()) } else { None }).collect();
    let all: Vec<&str> = tokens.iter().filter_map(|t| if let Token::Word(w) = t { Some(w.as_str()) } else { None }).collect();
    let words: Vec<&str> = all.iter().copied().filter(|w| !NOISE.contains(w)).collect();
    match numbers.as_slice() {
        [] => {
            if let Some(ask) = class_name(&all.concat()).or_else(|| class_name(&words.concat())) {
                return Ok(vec![ask]);
            }
            if let [word] = words.as_slice() {
                if let Some(vendor) = VENDORS.iter().find(|v| *v == word) {
                    return Ok(vec![Ask::List { from: 100, to: 999, vendor: Some(vendor), note: Some(format!("Codes to which {vendor} gives a meaning of its own. It also uses the registered ones.")) }]);
                }
            }
            if words.is_empty() && matches!(all.last(), Some(&"codes")) {
                return Ok(vec![Ask::List { from: 100, to: 999, vendor: None, note: None }]);
            }
            if words.is_empty() && exact(&all.concat()).is_none() {
                return Err(format!("There is no status code in \"{}\". {HELP}", shown(entry)));
            }
            by_name(entry, &all, &words).map(|ask| vec![ask])
        }
        &[number] => {
            let (code, sub) = code_of(number, entry)?;
            let mut notes: Vec<String> = sub.into_iter().collect();
            notes.extend(text_note(code, &all, &words));
            Ok(vec![Ask::Code { code, notes }])
        }
        many if words.is_empty() && many.iter().all(|n| n.len() == 3) => many.iter().map(|n| code_of(n, entry).map(|(code, _)| Ask::Code { code, notes: Vec::new() })).collect(),
        // A message such as "curl: (22) The requested URL returned error: 404", or a log line.
        many if !all.is_empty() && words != ["to"] => {
            let mut likely = many.iter().filter(|n| n.len() == 3).filter_map(|n| code_of(n, entry).ok());
            match (likely.next(), likely.next()) {
                (Some((code, _)), None) if code < 600 => Ok(vec![Ask::Code { code, notes: vec![format!("Read as {code}, the only number with three digits.")] }]),
                _ => Err(several_numbers(entry)),
            }
        }
        _ => Err(several_numbers(entry)),
    }
}

fn several_numbers(entry: &str) -> String {
    format!("\"{}\" contains several numbers, so it is not clear which one is the status code. Enter only the code, or separate several codes with commas.", shown(entry))
}

/// What to say about the text next to a number.
fn text_note(code: u16, all: &[&str], words: &[&str]) -> Vec<String> {
    let known = crate::codes::find(code);
    let mut notes = Vec::new();
    for vendor in words.iter().filter(|w| VENDORS.contains(w)) {
        let has = |by: &str| by.to_lowercase().split(|x: char| !x.is_alphanumeric()).any(|w| w == *vendor);
        if let Some((by, name, meaning)) = known.and_then(|c| c.also.iter().find(|(by, ..)| has(by))) {
            notes.push(format!("With {by}, {code} means \"{name}\": {meaning}."));
        }
    }
    let redirect = |w: &str| code / 100 == 3 && matches!(w, "redirect" | "redirects" | "redirection");
    let words: Vec<&str> = words.iter().copied().filter(|w| !VENDORS.contains(w) && !redirect(w)).collect();
    let (full, short) = (all.concat(), words.concat());
    if words.is_empty() {
        return notes;
    }
    // "client error 404"
    if [&full, &short].iter().any(|key| matches!(class_name(key), Some(Ask::List { from, to, .. }) if (from..=to).contains(&code) && to - from < 100)) {
        return notes;
    }
    if let Some(c) = known {
        for key in [&full, &short] {
            if has_name(c, key) {
                notes.extend(name_note(c, key));
                return notes;
            }
            if alias(key).is_some_and(|codes| codes.contains(&code)) || c.also.iter().any(|(_, name, _)| compact(name) == **key) {
                return notes;
            }
        }
        if partial(&words).contains(&code) {
            return notes;
        }
    }
    let other = [&full, &short].into_iter().find_map(|key| exact(key));
    notes.push(match other {
        Some(c) => format!("The text next to {code} is the name of {}. The number counts: the text after a code has no effect in HTTP (RFC 9110, section 15.1). If you mean the name, enter {}.", label(c), c.code),
        None => format!("Read as {code}. The text next to it is not a known name of this code and was ignored."),
    });
    notes
}

/// "301 vs 302", "404 or 410", "301/302": several codes, if every part can be read.
fn several(entry: &str) -> Option<Vec<Ask>> {
    let mut parts: Vec<String> = vec![String::new()];
    for word in entry.split_whitespace() {
        if matches!(word.to_lowercase().as_str(), "or" | "and" | "vs" | "vs." | "versus" | "&" | "/" | "+") {
            parts.push(String::new());
        } else if let Some(part) = parts.last_mut() {
            let joined = word.split('/').count() > 1 && word.split('/').all(|w| w.len() == 3 && w.bytes().all(|b| b.is_ascii_digit()));
            part.push_str(&if joined { word.replace('/', " ") } else { word.into() });
            part.push(' ');
        }
    }
    if parts.len() < 2 && !entry.contains('/') {
        return None;
    }
    let mut asks = Vec::new();
    for part in parts {
        asks.extend(single(&clean(&part)).ok()?);
    }
    Some(asks)
}

pub fn read(entry: &str) -> Result<Vec<Ask>, String> {
    several(entry).map_or_else(|| single(entry), Ok)
}
