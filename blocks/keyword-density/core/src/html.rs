//! Visible text of an HTML page, with the title, meta description and H1 kept apart.
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Ends a block of text. The tokenizer never lets a phrase cross it.
pub const BLOCK: char = '\u{2029}';

/// Not shown as text. The browser reads nothing in them but the closing tag.
const RAW: &[&str] = &["script", "style", "title", "textarea", "iframe", "noscript", "noembed", "noframes"];
/// Not counted either: drawings, formulas and what is there for browsers that cannot
/// show the element. They can contain other elements, also of the same name.
const FALLBACK: &[&str] = &["template", "object", "canvas", "video", "audio", "datalist", "svg", "math"];
/// Tags that end a drawing or formula that was not closed, as the standard says, unless they
/// are in an element made for HTML.
const NOT_IN_DRAWING: &[&str] = &[
    "b", "big", "blockquote", "body", "br", "center", "code", "dd", "div", "dl", "dt", "em", "embed", "h1", "h2", "h3", "h4", "h5", "h6", "head", "hr", "i", "img", "li", "listing", "menu", "meta",
    "nobr", "ol", "p", "pre", "ruby", "s", "small", "span", "strong", "strike", "sub", "sup", "table", "tt", "u", "ul", "var",
];
const HTML_IN_DRAWING: &[&str] = &["foreignobject", "desc", "annotation-xml", "mi", "mo", "mn", "ms", "mtext"];
/// Tags without a closing tag.
const VOID: &[&str] = &["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"];
/// Tags that do not end a word or a phrase. All others start a new block.
const INLINE: &[&str] = &[
    "a", "abbr", "acronym", "b", "bdi", "bdo", "big", "cite", "code", "data", "del", "dfn", "em", "font", "i", "ins", "kbd", "label", "mark", "object", "q", "s", "samp", "small", "span", "strike", "strong", "sub",
    "sup", "time", "tt", "u", "var", "wbr",
];
/// Text that belongs to the site rather than to the article.
const SIDE: &[&str] = &["nav", "footer", "aside"];
/// The elements of the HTML Living Standard (index of elements), and older ones.
const ELEMENTS: &[&str] = &[
    "a", "abbr", "address", "area", "article", "aside", "audio", "b", "base", "bdi", "bdo", "blockquote", "body", "br", "button", "canvas", "caption", "cite", "code", "col", "colgroup", "data",
    "datalist", "dd", "del", "details", "dfn", "dialog", "div", "dl", "dt", "em", "embed", "fieldset", "figcaption", "figure", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "head", "header",
    "hgroup", "hr", "html", "i", "iframe", "img", "input", "ins", "kbd", "label", "legend", "li", "link", "main", "map", "mark", "math", "menu", "meta", "meter", "nav", "noscript", "object", "ol",
    "optgroup", "option", "output", "p", "picture", "pre", "progress", "q", "rp", "rt", "ruby", "s", "samp", "script", "search", "section", "select", "slot", "small", "source", "span", "strong", "style",
    "sub", "summary", "sup", "svg", "table", "tbody", "td", "template", "textarea", "tfoot", "th", "thead", "time", "title", "tr", "track", "u", "ul", "var", "video", "wbr",
    // No longer in the standard.
    "acronym", "big", "center", "dir", "font", "frameset", "marquee", "nobr", "noembed", "noframes", "param", "strike", "tt",
];

#[derive(Default)]
pub struct Page {
    pub text: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub h1: Option<String>,
    /// Byte ranges of `text` inside nav, footer and aside.
    pub side: Vec<(usize, usize)>,
    /// An element without its closing tag that hides the rest of the page.
    pub unclosed: Option<String>,
}

/// Elements whose content does not count.
pub fn left_out() -> impl Iterator<Item = &'static str> {
    RAW.iter().chain(FALLBACK).copied()
}

/// The name of the tag that starts at `rest`, which begins with `<`, and whether it closes.
fn tag_name(rest: &str) -> Option<(String, bool)> {
    let inner = rest.strip_prefix('<')?;
    let (inner, closing) = match inner.strip_prefix('/') {
        Some(i) => (i, true),
        None => (inner, false),
    };
    if !inner.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let name: String = inner.chars().take(40).take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    let after = inner.get(name.len()..).and_then(|r| r.chars().next());
    after.is_none_or(|c| c == '>' || c == '/' || c.is_whitespace()).then(|| (name.to_ascii_lowercase(), closing))
}

pub enum Kind {
    Html,
    /// It starts with this tag, but no element is closed, so it can also be a text about tags.
    StartsWith(String),
    Text,
    /// Plain text that mentions tags.
    TextWithTags,
}

/// HTML if the text starts with a tag, has the closing tag of an element, or has a `<br>`
/// right after a word.
pub fn detect(text: &str) -> Kind {
    let start = text.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if start.starts_with("<!--") || start.get(..9).is_some_and(|s| s.eq_ignore_ascii_case("<!doctype")) {
        return Kind::Html;
    }
    let first = tag_name(start).map(|(name, _)| name);
    let mut any = false;
    for (i, _) in text.match_indices('<') {
        let Some((name, closing)) = text.get(i..).and_then(tag_name) else { continue };
        any = true;
        // <my-card>…</my-card> at the start is markup too, although not of the standard.
        let known = ELEMENTS.contains(&name.as_str()) || first.as_ref() == Some(&name);
        let before = text.get(..i).and_then(|t| t.chars().next_back());
        // "a <br> per page" is about the tag; "one<br>two" uses it.
        let used = name == "br" && before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | ')' | '>'));
        if closing && known || used {
            return Kind::Html;
        }
    }
    match first {
        // "<title> tags are short" is a sentence about HTML. As HTML it would have no words.
        Some(name) if ELEMENTS.contains(&name.as_str()) && !left_out().any(|n| n == name) => Kind::StartsWith(name),
        _ if any => Kind::TextWithTags,
        _ => Kind::Text,
    }
}

/// Length of the tag at the start of `rest`. A `>` in quotes does not end it.
fn tag_len(rest: &str) -> usize {
    let mut quote = None;
    let mut after_equals = false;
    for (i, c) in rest.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '>' => return i + 1,
            None if (c == '"' || c == '\'') && after_equals => quote = Some(c),
            None => {}
        }
        if !c.is_whitespace() {
            after_equals = c == '=';
        }
    }
    rest.len()
}

fn attribute(tag: &str, wanted: &str) -> Option<String> {
    let mut rest = tag.trim_start_matches('<').trim_start_matches(|c: char| c.is_ascii_alphanumeric());
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
        let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '=' | '>' | '/')).unwrap_or(rest.len());
        let name = rest.get(..end)?;
        rest = rest.get(end..)?.trim_start();
        let mut value = "";
        if let Some(r) = rest.strip_prefix('=') {
            let r = r.trim_start();
            let quote = r.chars().next().filter(|c| matches!(c, '"' | '\''));
            let r = quote.and_then(|q| r.strip_prefix(q)).unwrap_or(r);
            let stop = r.find(|c: char| quote.map_or(c.is_whitespace() || c == '>', |q| c == q)).unwrap_or(r.len());
            value = r.get(..stop)?;
            rest = r.get(stop..)?;
            rest = quote.and_then(|q| rest.strip_prefix(q)).unwrap_or(rest);
        } else if name.is_empty() {
            return None;
        }
        if name.eq_ignore_ascii_case(wanted) {
            return Some(decode(value, true));
        }
    }
}

/// Names without the ampersand, with the semicolon if it is required: the table of the HTML
/// standard.
fn named(name: &str) -> Option<&'static str> {
    static NAMES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let names = NAMES.get_or_init(|| entities::ENTITIES.iter().map(|e| (e.entity.trim_start_matches('&'), e.characters)).collect());
    names.get(name).copied()
}

/// The longest name is CounterClockwiseContourIntegral with 31 letters, and without a
/// semicolon Aacute and others with 6.
const LONGEST_NAME: usize = 31;
const LONGEST_WITHOUT_SEMICOLON: usize = 6;

/// 0x80 to 0x9F are read as Windows-1252, as the standard says. A space is a code that stays.
const WINDOWS_1252: &str = "€ ‚ƒ„…†‡ˆ‰Š‹Œ Ž  ‘’“”•–—˜™š›œ žŸ";

fn numbered(code: u32) -> char {
    let windows = code.checked_sub(0x80).and_then(|i| WINDOWS_1252.chars().nth(i as usize)).filter(|c| *c != ' ');
    windows.or(char::from_u32(code)).filter(|c| *c != '\0').unwrap_or('\u{fffd}')
}

/// The character reference after an ampersand: the text for it and its length.
fn reference(body: &str, attribute: bool) -> Option<(Cow<'static, str>, usize)> {
    if let Some(number) = body.strip_prefix('#') {
        let hex = number.strip_prefix(['x', 'X']);
        let digits = hex.unwrap_or(number);
        let radix = if hex.is_some() { 16 } else { 10 };
        let length = digits.find(|c: char| !c.is_digit(radix)).unwrap_or(digits.len());
        let code = digits.chars().map_while(|c| c.to_digit(radix)).fold(0u32, |sum, d| sum.saturating_mul(radix).saturating_add(d));
        let end = body.len() - digits.len() + length;
        let semicolon = body.get(end..).is_some_and(|r| r.starts_with(';'));
        return (length > 0).then(|| (Cow::Owned(numbered(code).to_string()), end + usize::from(semicolon)));
    }
    let length = body.bytes().take(LONGEST_NAME + 1).take_while(u8::is_ascii_alphanumeric).count();
    if let Some(text) = body.get(..=length).filter(|n| n.ends_with(';')).and_then(named) {
        return Some((Cow::Borrowed(text), length + 1));
    }
    let (text, end) = (1..=length.min(LONGEST_WITHOUT_SEMICOLON)).rev().find_map(|n| Some((named(body.get(..n)?)?, n)))?;
    // In an attribute, "?a=1&copy=2" is an address.
    let goes_on = body.get(end..).is_some_and(|r| r.starts_with(|c: char| c == '=' || c.is_ascii_alphanumeric()));
    (!(attribute && goes_on)).then_some((Cow::Borrowed(text), end))
}

/// The first complete reference, such as `&rarr;`, in a text that is not read as HTML.
pub fn first_reference(text: &str) -> Option<&str> {
    text.match_indices('&').find_map(|(i, _)| {
        let (_, length) = reference(text.get(i + 1..)?, false)?;
        text.get(i..=i + length).filter(|r| r.ends_with(';'))
    })
}

/// Character references replaced, and white space, including line breaks, as plain spaces.
fn decode(text: &str, attribute: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut push = |s: &str| out.extend(s.chars().map(|c| if c.is_whitespace() { ' ' } else { c }));
    let mut rest = text;
    while let Some((before, body)) = rest.split_once('&') {
        push(before);
        rest = body;
        match reference(body, attribute) {
            Some((text, length)) => {
                push(&text);
                rest = body.get(length..).unwrap_or("");
            }
            None => push("&"),
        }
    }
    push(rest);
    out
}

/// Where the closing tag of `name` starts, or the end of the text.
fn closing_tag(source: &str, from: usize, name: &str) -> Option<usize> {
    let rest = source.get(from..)?;
    rest.match_indices("</").map(|(i, _)| i).find(|i| rest.get(*i..).and_then(tag_name).is_some_and(|(n, _)| n == name)).map(|i| from + i)
}

/// An open element of which nothing is shown.
struct Hidden {
    name: String,
    /// Elements that are open in it.
    inside: HashMap<String, usize>,
}

pub fn extract(source: &str) -> Page {
    let mut page = Page::default();
    let mut pos = 0;
    let mut side: Vec<(String, usize)> = Vec::new();
    let mut h1_start = None;
    let mut hidden: Option<Hidden> = None;
    let mut hidden_from = 0;
    let mut open: HashMap<String, usize> = HashMap::new();
    while let Some(rest) = source.get(pos..).filter(|r| !r.is_empty()) {
        let next = rest.find('<').unwrap_or(rest.len());
        if hidden.is_none() {
            page.text.push_str(&decode(rest.get(..next).unwrap_or(""), false));
        }
        pos += next;
        let Some(rest) = source.get(pos..).filter(|r| !r.is_empty()) else { break };
        if rest.starts_with("<!--") {
            pos = rest.find("-->").map_or(source.len(), |i| pos + i + 3);
            continue;
        }
        if rest.starts_with("<!") || rest.starts_with("<?") {
            pos += tag_len(rest);
            continue;
        }
        let Some((name, closing)) = tag_name(rest) else {
            if hidden.is_none() {
                page.text.push('<');
            }
            pos += 1;
            continue;
        };
        let len = tag_len(rest);
        let tag = rest.get(..len).unwrap_or("");
        pos += len;
        // <svg/> is a whole element, but <canvas/> is only an opening tag.
        let in_drawing = |n: &str| matches!(n, "svg" | "math");
        let empty = tag.ends_with("/>") && (in_drawing(&name) || hidden.as_ref().is_some_and(|h| in_drawing(&h.name)));
        if RAW.contains(&name.as_str()) {
            if !closing && !empty {
                let end = closing_tag(source, pos, &name);
                let content = source.get(pos..end.unwrap_or(source.len())).unwrap_or("");
                if end.is_none() && !content.trim().is_empty() {
                    page.unclosed = Some(name.clone());
                }
                if name == "title" && hidden.is_none() && page.title.is_none() {
                    page.title = Some(decode(content, false));
                }
                pos = end.unwrap_or(source.len());
            }
            if hidden.is_none() {
                page.text.push(if matches!(name.as_str(), "script" | "style" | "noscript") { ' ' } else { BLOCK });
            }
            continue;
        }
        if let Some(h) = &mut hidden {
            let inside = h.inside.get(&name).copied().unwrap_or(0);
            let html = HTML_IN_DRAWING.iter().any(|n| h.inside.get(*n).is_some_and(|n| *n > 0));
            let breaks_out = !closing && in_drawing(&h.name) && !html && NOT_IN_DRAWING.contains(&name.as_str());
            if !closing && !breaks_out {
                if !empty && !VOID.contains(&name.as_str()) {
                    h.inside.insert(name, inside + 1);
                }
                continue;
            }
            if closing && inside > 0 {
                h.inside.insert(name, inside - 1);
                continue;
            }
            // A missing </canvas> is made up for by the </div> around it, but nothing
            // ends an object or a template except its own closing tag.
            let around = !matches!(h.name.as_str(), "object" | "template") && open.get(&name).is_some_and(|n| *n > 0);
            if h.name != name && !around && !breaks_out {
                continue;
            }
            hidden = None;
        }
        // Without data there is nothing to show but the content.
        let shown_object = name == "object" && !closing && attribute(tag, "data").is_none();
        if FALLBACK.contains(&name.as_str()) && !shown_object {
            match name.as_str() {
                "svg" => {}
                // The end of an object that is shown.
                "object" if closing => {}
                "template" => page.text.push(' '),
                _ => page.text.push(BLOCK),
            }
            if !closing && !empty {
                hidden = Some(Hidden { name, inside: HashMap::new() });
                hidden_from = pos;
            }
            continue;
        }
        if closing {
            open.entry(name.clone()).and_modify(|n| *n = n.saturating_sub(1));
        } else if !VOID.contains(&name.as_str()) {
            *open.entry(name.clone()).or_default() += 1;
        }
        match name.as_str() {
            "br" => page.text.push('\n'),
            "img" => page.text.push(' '),
            "meta" => {
                if page.description.is_none() && attribute(tag, "name").is_some_and(|n| n.trim().eq_ignore_ascii_case("description")) {
                    page.description = attribute(tag, "content");
                }
            }
            n if INLINE.contains(&n) => {}
            n => {
                page.text.push(BLOCK);
                if n == "h1" {
                    if closing {
                        if let Some(start) = h1_start.take() {
                            let h1 = page.h1.get_or_insert_with(String::new);
                            h1.push(BLOCK);
                            h1.push_str(page.text.get(start..).unwrap_or(""));
                        }
                    } else {
                        h1_start = Some(page.text.len());
                    }
                }
                if SIDE.contains(&n) {
                    if !closing {
                        side.push((name, page.text.len()));
                    } else if let Some(at) = side.iter().rposition(|(open, _)| *open == name) {
                        let (_, start) = side.remove(at);
                        page.side.push((start, page.text.len()));
                    }
                }
            }
        }
    }
    if let Some(h) = hidden.filter(|_| source.get(hidden_from..).is_some_and(|r| !r.trim().is_empty())) {
        page.unclosed = Some(h.name);
    }
    page.side.sort_unstable();
    page
}
