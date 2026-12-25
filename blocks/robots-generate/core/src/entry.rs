//! Reads single lines: paths, crawler names, sitemap addresses, delays.

use crate::{Seen, MAX_BYTES, MAX_DELAY, MAX_ENTRIES, MAX_NAME, MAX_PATH};

const FIELDS: [&str; 5] = ["user-agent", "disallow", "allow", "sitemap", "crawl-delay"];

/// Names that people use for a crawler but that no crawler listens to.
const NOT_CRAWLERS: [(&str, &str); 29] = [
    ("google", "Googlebot (search), Googlebot-Image or Google-Extended (AI)"),
    ("bing", "bingbot"),
    ("msn", "bingbot"),
    ("microsoft", "bingbot"),
    ("yahoo", "Slurp"),
    ("baidu", "Baiduspider"),
    ("duckduckgo", "DuckDuckBot"),
    ("openai", "GPTBot (training), OAI-SearchBot (search) or ChatGPT-User"),
    ("chatgpt", "GPTBot (training), OAI-SearchBot (search) or ChatGPT-User"),
    ("gpt", "GPTBot (training), OAI-SearchBot (search) or ChatGPT-User"),
    ("anthropic", "ClaudeBot (training), Claude-SearchBot (search) or Claude-User"),
    ("claude", "ClaudeBot (training), Claude-SearchBot (search) or Claude-User"),
    ("gemini", "Google-Extended"),
    ("perplexity", "PerplexityBot"),
    ("facebook", "facebookexternalhit (link previews) or meta-externalagent (AI)"),
    ("meta", "facebookexternalhit (link previews) or meta-externalagent (AI)"),
    ("apple", "Applebot (search) or Applebot-Extended (AI)"),
    ("amazon", "Amazonbot"),
    ("bytedance", "Bytespider"),
    ("tiktok", "Bytespider"),
    ("commoncrawl", "CCBot"),
    ("ahrefs", "AhrefsBot"),
    ("semrush", "SemrushBot"),
    ("all", "* (all crawlers)"),
    ("any", "* (all crawlers)"),
    ("everyone", "* (all crawlers)"),
    ("bot", "Googlebot, or * for all crawlers"),
    ("bots", "* (all crawlers), or names such as Googlebot"),
    ("mozilla", "Googlebot; Mozilla is in the identification of nearly every browser and crawler"),
];

/// User text for a message: in quotes if it has spaces, at most 60 characters.
pub(crate) fn shown(text: &str) -> String {
    let mut s: String = text.chars().take(60).map(|c| if c.is_control() || invisible(c) { '\u{fffd}' } else { c }).collect();
    if text.chars().nth(60).is_some() {
        s.push_str("...");
    }
    if s.contains(char::is_whitespace) { format!("\"{s}\"") } else { s }
}

fn invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
}

/// "\r\n", "\n" and "\r" all end a line (RFC 9309, 2.2).
fn raw_lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n').flat_map(|l| l.strip_suffix('\r').unwrap_or(l).split('\r'))
}

/// Is there an empty line between these two? A comment line is not empty.
pub(crate) fn gap_between(text: &str, from: usize, to: usize) -> bool {
    raw_lines(text).take(to.saturating_sub(1)).skip(from).any(|l| l.trim().is_empty())
}

/// The lines with content, without comments, numbered from 1.
pub(crate) fn field_lines<'a>(text: &'a str, name: &str, seen: &mut Seen) -> Result<Vec<(usize, &'a str)>, String> {
    if text.len() > MAX_BYTES {
        return Err(format!("{name}: at most {MAX_BYTES} bytes, this has {}.", text.len()));
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = Vec::new();
    for (i, whole) in raw_lines(text).enumerate() {
        let mut before = ' ';
        let comment = whole.char_indices().find(|&(_, c)| {
            let starts = c == '#' && before.is_whitespace();
            before = c;
            starts
        });
        let line = match comment {
            Some((at, _)) => {
                seen.comments += 1;
                &whole[..at]
            }
            None => whole,
        }
        .trim();
        if let Some(c) = line.chars().find(|&c| (c.is_control() && c != '\t') || invisible(c)) {
            return Err(format!("{name}, line {}: contains an invisible character (U+{:04X}), often from copying. Type the line again.", i + 1, u32::from(c)));
        }
        if !line.is_empty() {
            lines.push((i + 1, line));
        }
        if lines.len() > MAX_ENTRIES {
            return Err(format!("{name}: at most {MAX_ENTRIES} lines."));
        }
    }
    Ok(lines)
}

/// "Disallow: /a" as ("disallow", "/a").
pub(crate) fn split_directive(line: &str) -> Option<(String, &str)> {
    let (key, value) = line.split_once(':')?;
    let key = key.trim().to_ascii_lowercase();
    Some((if key == "useragent" || key == "user agent" { "user-agent".into() } else { key }, value.trim()))
}

/// Host and rest ("" or from the first / or ?) of an http or https address.
fn split_url(url: &str) -> Option<Result<(String, &str), String>> {
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return Some(Err("the address must start with https:// or http://".into()));
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    if host.contains('@') {
        return Some(Err("leave out the user name and password; anyone can read robots.txt".into()));
    }
    if !host.is_ascii() {
        return Some(Err("write the domain in its ASCII form, which starts with xn--".into()));
    }
    let (name, port) = host.split_once(':').unwrap_or((host, "443"));
    let good_name = name.len() <= 253 && name.split('.').all(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    if !good_name || !port.bytes().all(|b| b.is_ascii_digit()) || !port.parse::<u16>().is_ok_and(|p| p > 0) {
        return Some(Err(format!("{} is not a valid domain", if host.is_empty() { "(nothing)".into() } else { shown(host) })));
    }
    Some(Ok((host.to_ascii_lowercase(), path)))
}

/// Percent-encodes spaces and everything outside ASCII, and writes escapes in one way: capital
/// hex digits, and no escapes for letters, digits and -._~ (RFC 9309, figure 4).
fn encode(text: &str) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        i += 1;
        if b == b'%' {
            let hex = |at: usize| bytes.get(at).and_then(|&h| char::from(h).to_digit(16));
            let (Some(high), Some(low)) = (hex(i), hex(i + 1)) else {
                return Err("% must be followed by two hex digits. For a percent sign itself write %25".into());
            };
            i += 2;
            let value = (high * 16 + low) as u8;
            if value.is_ascii_alphanumeric() || b"-._~".contains(&value) {
                out.push(char::from(value));
            } else {
                out.push_str(&format!("%{value:02X}"));
            }
        } else if b.is_ascii_graphic() {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    Ok(out)
}

/// The paths in one line: normally one, none for an empty value.
pub(crate) fn rule_paths(line: &str, allow: bool, at: &str, seen: &mut Seen) -> Result<Vec<String>, String> {
    let own = if allow { "allow" } else { "disallow" };
    let mut line = line;
    if let Some((key, value)) = split_directive(line).filter(|(key, _)| FIELDS.contains(&key.as_str())) {
        if key != own {
            return Err(format!("{at}: this line starts with {key}:, but only paths to {own} belong here. Use the field for {key}, or paste complete groups into groups."));
        }
        line = value;
    }
    let mut parts = vec![line];
    if line.contains(',') {
        let pieces: Vec<&str> = line.split(',').map(str::trim).filter(|p| !p.is_empty()).collect();
        let starts = |p: &str| p.starts_with(['/', '*']) || p.contains("://");
        let spaced = line.split(',').skip(1).all(|p| p.is_empty() || p.starts_with(char::is_whitespace));
        if pieces.len() > 1 && spaced && pieces.iter().all(|p| starts(p)) {
            seen.split.push(shown(line));
            parts = pieces;
        } else if !starts(line) || line.split(',').skip(1).any(|p| starts(p) || p.starts_with(char::is_whitespace)) {
            return Err(format!("{at}: {} could be several paths or one path with a comma. Enter one path per line; if the comma is part of the path, write * in its place.", shown(line)));
        }
    }
    parts.into_iter().filter(|p| !p.is_empty()).map(|p| rule_path(p, allow, at, seen)).collect()
}

fn rule_path(entry: &str, allow: bool, at: &str, seen: &mut Seen) -> Result<String, String> {
    let name = shown(entry);
    let fail = |text: String| Err(format!("{at}: {text}"));
    if let Some(c) = entry.chars().find(|c| "\"`<>{}\\|^".contains(*c)).or_else(|| entry.chars().next().filter(|&c| c == '\'' && entry.ends_with('\''))) {
        return fail(match c {
            '\\' => format!("{name} contains a backslash. Use / in paths and a real line break between several paths."),
            '{' | '}' | '<' | '>' => format!("{name}: use * for a part that varies, such as /user/*/edit."),
            '|' | '^' => format!("{name}: rules are not regular expressions. Only * (any characters) and $ at the end (end of the address) have a meaning."),
            _ => format!("{name}: leave out the quotation marks. For one inside a path write %22."),
        });
    }
    if entry.split_whitespace().skip(1).any(|w| w.contains("://") || w.starts_with(['/', '*'])) {
        return fail(format!("{name} looks like several paths. Enter one path per line; for a space inside a path write %20."));
    }

    let first = entry.split('/').next().unwrap_or("");
    let mut path = if entry.contains("://") && !entry.starts_with('/') {
        let (host, rest) = match split_url(entry) {
            Some(Ok(parts)) => parts,
            Some(Err(e)) => return fail(format!("{name}: {e}. A path such as /admin/ is enough.")),
            None => return fail(format!("{name} is not a path. Enter one such as /admin/.")),
        };
        if rest.is_empty() || rest == "/" {
            return fail(format!("{name} could be the home page or the whole site. Enter / for the whole site or /$ for the home page only."));
        }
        match &seen.host {
            Some(other) if *other != host => {
                return fail(format!("the rules name two sites, {other} and {host}. Each domain and subdomain needs its own robots.txt, so make one file per site."));
            }
            _ => seen.host = Some(host),
        }
        if rest.starts_with('/') { rest.to_string() } else { format!("/{rest}") }
    } else if entry.starts_with("//") {
        return fail(format!("{name}: use one slash for a path, or a full address with https://."));
    } else if entry.starts_with('/') {
        entry.to_string()
    } else if entry.starts_with('*') {
        seen.slash.push(format!("{name} is {}", shown(&format!("/{entry}"))));
        format!("/{entry}")
    } else if entry.starts_with("./") || entry.starts_with("../") {
        return fail(format!("{name}: start with / and write the path from the root of the site."));
    } else if entry.starts_with('.') {
        return fail(format!("{name}: write /{entry} for that name at the root of the site, or /*{entry}$ for every address that ends in it."));
    } else if entry.starts_with(['?', '&']) {
        let rest = &entry[1..];
        return fail(format!("{name}: write /*?{rest} and on another line /*&{rest} for this parameter on every page, or /?{rest} for the home page only."));
    } else if !entry.starts_with(|c: char| c.is_alphanumeric() || "_-~(%@+".contains(c)) {
        return fail(format!("{name}: a path starts with /, such as /admin/ or /*.pdf$."));
    } else if ["all", "everything", "any", "none", "nothing", "site", "root", "home", "homepage"].contains(&entry.to_ascii_lowercase().as_str()) {
        return fail(format!("{name} could be a page or a wish. Enter / for the whole site, /$ for the home page, /{entry} for the page with that name, or leave the field empty for no rule."));
    } else if (first.contains('.') && first != entry) || is_domain(entry) {
        return fail(format!("{name} could be an address or a path. Enter the path only, such as /admin/, or write https://{entry} for an address and /{entry} for a path."));
    } else {
        seen.slash.push(format!("{name} is {}", shown(&format!("/{entry}"))));
        format!("/{entry}")
    };

    if path.contains('#') {
        return fail(format!("{name}: crawlers never see the part after #, and in robots.txt # starts a comment. Leave it out, or write %23 if it is part of a file name."));
    }
    if path.contains("**") {
        seen.stars.push(name.clone());
        while path.contains("**") {
            path = path.replace("**", "*");
        }
    }
    if path.chars().any(|c| ('\u{300}'..='\u{36f}').contains(&c)) {
        seen.accents.push(shown(&path));
    }
    let encoded = match encode(&path) {
        Ok(encoded) => encoded,
        Err(e) => return fail(format!("{name}: {e}.")),
    };
    for segment in encoded.split(['/', '?']) {
        if segment == ".." || segment == "." {
            return fail(format!("{name}: write the path without . and .. parts, because crawlers resolve them first."));
        }
        let variable = segment.strip_prefix(':').is_some_and(|s| s.starts_with(|c: char| c.is_ascii_alphabetic()));
        if variable || (segment.starts_with('[') && segment.ends_with(']')) {
            return fail(format!("{name}: {} looks like a placeholder. Write * for a part that varies, such as /user/*/edit.", shown(segment)));
        }
    }
    if encoded != path {
        seen.encoded.push(format!("{} is {}", shown(&path), shown(&encoded)));
    }
    if encoded.len() > MAX_PATH {
        return fail(format!("{name}: at most {MAX_PATH} characters per path, counted after percent-encoding."));
    }
    if encoded.trim_end_matches('$').contains('$') || encoded.ends_with("$$") {
        seen.dollars.push(shown(&encoded));
    }
    if !allow && encoded.ends_with("/.*") && encoded != "/.*" {
        seen.dots.push(shown(&encoded));
    }
    Ok(encoded)
}

fn is_domain(entry: &str) -> bool {
    let e = entry.to_ascii_lowercase();
    e.starts_with("www.") || [".com", ".org", ".net"].iter().any(|end| e.ends_with(end))
}

/// The crawler names in one line, separated by commas or semicolons.
pub(crate) fn crawler_names(line: &str, at: &str, seen: &mut Seen) -> Result<Vec<String>, String> {
    let line = match split_directive(line) {
        Some((key, value)) if key == "user-agent" => value,
        Some((key, _)) if FIELDS.contains(&key.as_str()) => return Err(format!("{at}: only crawler names belong here, not a {key} line. Paste complete groups into groups.")),
        _ => line,
    };
    if line.contains('(') {
        return Err(format!("{at}: this looks like the full identification of a crawler or browser. Enter only the name, such as Googlebot."));
    }
    line.split([',', ';']).map(str::trim).filter(|n| !n.is_empty()).map(|n| crawler_name(n, at, seen)).collect()
}

fn crawler_name(entry: &str, at: &str, seen: &mut Seen) -> Result<String, String> {
    let shown_name = shown(entry);
    let mut name = entry;
    if let Some((before, version)) = entry.split_once('/') {
        if before.is_empty() || version.is_empty() || !version.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
            return Err(format!("{at}: {shown_name} is not a crawler name. Enter a name such as Googlebot; paths belong in disallow or allow."));
        }
        name = before;
    }
    if name == "*" {
        return Ok("*".into());
    }
    if name.contains(char::is_whitespace) {
        return Err(format!("{at}: {shown_name} contains a space, which crawler names never have. Separate several names with commas."));
    }
    if name.contains('*') {
        return Err(format!("{at}: {shown_name}: * cannot stand for a part of a name. Write each name in full, or * alone for all crawlers."));
    }
    let good = name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) && name.bytes().any(|b| b.is_ascii_alphabetic());
    if !good || name.len() > MAX_NAME {
        return Err(format!("{at}: {shown_name} is not a crawler name. Use letters, - and _, at most {MAX_NAME} characters, such as Googlebot-Image."));
    }
    if let Some((_, real)) = NOT_CRAWLERS.iter().find(|(wrong, _)| name.eq_ignore_ascii_case(wrong)) {
        return Err(format!("{at}: no crawler answers to the name {shown_name}. Use {real}."));
    }
    if name != entry {
        seen.versions.push(shown_name);
    }
    if !name.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-' || b == b'_') {
        seen.odd_names.push(shown(name));
    }
    Ok(name.to_string())
}

/// The addresses in one line, separated by spaces.
pub(crate) fn sitemap_urls(line: &str, at: &str) -> Result<Vec<String>, String> {
    let mut urls = Vec::new();
    for url in line.split_whitespace().map(|u| u.trim_matches(',')).filter(|u| !u.is_empty()) {
        let name = shown(url);
        let fail = |text: String| Err(format!("{at}: {text}"));
        if url.contains(['"', '\'', '`', '<', '>', '\\', '*', '{', '}']) {
            return fail(format!("{name}: enter the plain address of one sitemap per line, without quotes, * or placeholders."));
        }
        let lower = url.to_ascii_lowercase();
        if [",http://", ",https://", ";http://", ";https://"].iter().any(|s| lower.contains(s)) {
            return fail(format!("{name}: enter one address per line."));
        }
        let (_, path) = match split_url(url) {
            Some(Ok(parts)) => parts,
            Some(Err(e)) => return fail(format!("{name}: {e}.")),
            None if url.starts_with('/') => return fail(format!("{name}: a sitemap needs its full address, such as https://example.com{url}.")),
            None if url.contains('/') => return fail(format!("{name}: a sitemap needs its full address with https:// or http:// in front.")),
            None => return fail(format!("{name}: a sitemap needs its full address, such as https://example.com/sitemap.xml. For a space inside an address write %20.")),
        };
        if path.is_empty() || path == "/" {
            return fail(format!("{name} is a home page. Enter the address of the sitemap file, such as https://example.com/sitemap.xml."));
        }
        if path.contains('#') {
            return fail(format!("{name}: leave out # and what follows; it starts a comment in robots.txt."));
        }
        let encoded = match encode(path) {
            Ok(encoded) => encoded,
            Err(e) => return fail(format!("{name}: {e}.")),
        };
        let slash = if path.starts_with('?') { "/" } else { "" };
        let full = format!("{}{slash}{encoded}", &url[..url.len() - path.len()]);
        if full.len() > MAX_PATH {
            return fail(format!("{name}: at most {MAX_PATH} characters per address."));
        }
        urls.push(full);
    }
    Ok(urls)
}

/// Whole seconds. None for nothing or 0.
pub(crate) fn delay(text: &str, at: &str) -> Result<Option<u32>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let lower = text.to_ascii_lowercase();
    let number = ["seconds", "second", "secs", "sec", "s"].iter().find_map(|unit| lower.strip_suffix(unit)).unwrap_or(&lower).trim_end();
    let value = number.parse::<u32>().ok().filter(|_| number.bytes().all(|b| b.is_ascii_digit()));
    match value {
        Some(0) => Ok(None),
        Some(v) if v <= MAX_DELAY => Ok(Some(v)),
        _ => Err(format!("{at}: {} is not a delay. Enter whole seconds from 1 to {MAX_DELAY}, such as 10, without separators or other units.", shown(text))),
    }
}
