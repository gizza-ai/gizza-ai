//! Builds XML sitemaps (sitemaps.org protocol 0.9) from a list of addresses.
//! Input with two possible meanings is refused, or the reading is named in the notes.

mod address;
mod line;
#[cfg(test)]
mod tests;
mod value;

use address::{address, Address};
use line::{entry, is_header, Values};
use std::collections::HashMap;
use std::ops::Range;
pub use value::FREQUENCIES;

/// Of the whole list.
pub const MAX_BYTES: usize = 5_000_000;
pub const MAX_URLS: usize = 100_000;
/// "Fewer than 2,048 characters", counted after percent-encoding.
pub const MAX_LOC: usize = 2047;
/// The protocol's limits for one file.
pub const MAX_URLS_PER_FILE: usize = 50_000;
pub const MAX_FILE: usize = 52_428_800;
pub const MAX_FILES: usize = 1000;
/// Of all entries together. The sandbox of the command line and of agents has little memory.
pub const MAX_OUTPUT: usize = 10_000_000;
/// Problems listed in one error message.
const MAX_LISTED: usize = 10;

const NAMESPACE: &str = "http://www.sitemaps.org/schemas/sitemap/0.9";

pub struct Input<'a> {
    pub url_list: &'a str,
    /// Defaults for lines without their own value; empty for none.
    pub lastmod: &'a str,
    pub changefreq: &'a str,
    pub priority: &'a str,
    pub sitemap_url: &'a str,
    pub max_urls: usize,
}

impl Default for Input<'_> {
    fn default() -> Self {
        Input { url_list: "", lastmod: "", changefreq: "none", priority: "", sitemap_url: "", max_urls: MAX_URLS_PER_FILE }
    }
}

#[derive(serde::Serialize, Debug, PartialEq)]
pub struct File {
    pub name: String,
    /// "sitemap" or "index".
    pub kind: &'static str,
    /// Addresses in a sitemap, or sitemaps in an index.
    pub entries: usize,
    pub bytes: usize,
    pub xml: String,
}

#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Sitemap {
    pub url_count: usize,
    /// The index comes first if there is one.
    pub files: Vec<File>,
    pub notes: Vec<String>,
}

struct Page {
    line: usize,
    address: Address,
    values: Values,
}

pub fn generate(input: &Input) -> Result<Sitemap, String> {
    let defaults = defaults(input)?;
    if !(1..=MAX_URLS_PER_FILE).contains(&input.max_urls) {
        return Err(format!("max_urls: use a whole number from 1 to {MAX_URLS_PER_FILE}."));
    }
    let place = place(input.sitemap_url)?;
    let mut notes = Vec::new();
    let pages = pages(input.url_list, place.as_ref(), &mut notes)?;
    let site = pages[0].address.site.clone();
    let host = site.split("://").nth(1).unwrap_or("").split(':').next().unwrap_or("");
    if host == "localhost" || host.parse::<std::net::Ipv4Addr>().is_ok() {
        notes.push(format!("{site} is not a public domain. Search engines need the addresses of the live site."));
    }

    let sizes: Vec<usize> = pages.iter().map(|p| size(p, &defaults)).collect();
    let total: usize = sizes.iter().sum();
    if total > MAX_OUTPUT {
        return Err(format!("url_list: the files would have {total} bytes; at most {MAX_OUTPUT} are possible at once. Split the list and make one sitemap per part."));
    }
    let hint = |v: &Values| v.changefreq.is_some() || v.priority.is_some();
    if hint(&defaults) || pages.iter().any(|p| hint(&p.values)) {
        notes.push("Google ignores changefreq and priority; other search engines may use them as hints.".into());
    }

    let split = place.is_none();
    let place = place.unwrap_or_else(|| Place { site, folder: "/".into(), name: "sitemap.xml".into() });
    let outside: Vec<&Page> = pages.iter().filter(|p| !p.address.path.starts_with(&place.folder)).collect();
    if let Some(first) = outside.first() {
        notes.push(format!(
            "{} not under {}{}, such as {} (line {}). A sitemap in this folder counts only for addresses under it, unless you submit it yourself, for example in Google Search Console. The safe place is the root of the site.",
            count(outside.len(), "address is", "addresses are"), place.site, place.folder, shown(&first.address.path), first.line
        ));
    }

    let parts = cut(&sizes, input.max_urls, MAX_FILE);
    if parts.len() > MAX_FILES {
        return Err(format!("This would give {} files; at most {MAX_FILES} are possible. Raise max_urls.", parts.len()));
    }
    let url_count = pages.len();
    if parts.len() == 1 {
        return Ok(Sitemap { url_count, files: vec![sitemap(place.name, &pages, &defaults, total)], notes });
    }
    let stem = place.name.strip_suffix(".xml").unwrap_or(&place.name);
    let names: Vec<String> = (1..=parts.len()).map(|n| format!("{stem}-{n}.xml")).collect();
    notes.push(format!(
        "The list was split into {} sitemaps. Upload all files to {}{} and submit only the index, {}.{}",
        parts.len(), place.site, place.folder, place.name,
        if split { " Enter sitemap_url if they will be somewhere else, because the index contains their full addresses." } else { "" }
    ));
    let mut files = vec![index(&place, &names)];
    files.extend(names.into_iter().zip(parts).map(|(name, part)| sitemap(name, &pages[part.clone()], &defaults, sizes[part].iter().sum())));
    Ok(Sitemap { url_count, files, notes })
}

fn defaults(input: &Input) -> Result<Values, String> {
    let given = |text: &str| !matches!(text.trim(), "" | "none");
    let mut values = Values::default();
    if given(input.lastmod) {
        values.lastmod = Some(value::lastmod(input.lastmod).map_err(|e| format!("lastmod: {e}."))?);
    }
    if given(input.changefreq) {
        values.changefreq = Some(value::changefreq(input.changefreq).map_err(|e| format!("changefreq: {e}."))?);
    }
    if given(input.priority) {
        values.priority = Some(value::priority(input.priority).map_err(|e| format!("priority: {e}."))?);
    }
    Ok(values)
}

/// Where the sitemap will be.
struct Place {
    site: String,
    /// Starts and ends with a slash.
    folder: String,
    name: String,
}

fn place(text: &str) -> Result<Option<Place>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let Address { site, path, fragment, .. } = address(text).map_err(|e| format!("sitemap_url: {e}."))?;
    let fail = |why: &str| Err(format!("sitemap_url: {why}, such as https://example.com/sitemap.xml."));
    if fragment || path.contains('?') {
        return fail("enter an address without ? and #");
    }
    if path.len() > 1900 {
        return fail("enter a shorter address");
    }
    let at = path.rfind('/').map_or(0, |i| i + 1);
    let (folder, name) = path.split_at(at);
    if name.to_ascii_lowercase().ends_with(".gz") {
        return fail("the files are not compressed here. Enter a name that ends with .xml");
    }
    if !name.is_empty() && (!name.ends_with(".xml") || name.len() < 5 || name.contains('%')) {
        return fail("enter the address of a folder with / at the end, or of a file with a plain name that ends with .xml");
    }
    let name = if name.is_empty() { "sitemap.xml" } else { name };
    Ok(Some(Place { site, folder: folder.into(), name: name.into() }))
}

/// Reads all lines. Reports up to ten problems at once.
fn pages(text: &str, place: Option<&Place>, notes: &mut Vec<String>) -> Result<Vec<Page>, String> {
    if text.len() > MAX_BYTES {
        return Err(format!("url_list: at most {MAX_BYTES} bytes. Split the list and make one sitemap per part."));
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut pages: Vec<Page> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut problems = Problems::default();
    let (mut table, mut first, mut total) = (false, true, 0);
    let (mut comments, mut encoded, mut fragments, mut repeated) = (Tally::default(), Tally::default(), Tally::default(), Tally::default());
    let (mut split_off, mut kept, mut trailing) = (Tally::default(), Tally::default(), Tally::default());
    let (mut double, mut star) = (Tally::default(), Tally::default());
    for (i, line) in text.lines().enumerate() {
        let (line, number) = (line.trim(), i + 1);
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') {
            comments.add(number, line);
            continue;
        }
        if std::mem::take(&mut first) {
            match is_header(line) {
                Ok(true) => {
                    table = true;
                    notes.push(format!("Line {number} was read as column names."));
                    continue;
                }
                Ok(false) => {}
                Err(e) => return Err(format!("url_list, line {number}: {e}.")),
            }
        }
        total += 1;
        if total > MAX_URLS {
            return Err(format!("url_list: at most {MAX_URLS} addresses. Split the list and make one sitemap per part."));
        }
        let found = match entry(line, table) {
            Ok(found) => found,
            Err(e) => {
                problems.add(number, &e);
                continue;
            }
        };
        let site = place.map(|p| &p.site).or(pages.first().map(|p| &p.address.site));
        if let Some(site) = site.filter(|s| **s != found.address.site) {
            let whose = if place.is_some() { "sitemap_url".into() } else { format!("line {}", pages[0].line) };
            problems.add(number, &format!("{} is not on {site}, the site of {whose}. All addresses in a sitemap must have the same scheme (https or http), domain and port. Correct it, or make a separate sitemap for the other site", shown(&found.address.full())));
            continue;
        }
        if found.address.encoded {
            encoded.add(number, &found.address.path);
        }
        if found.address.fragment {
            fragments.add(number, line);
        }
        if found.kept_comma {
            kept.add(number, line);
        }
        if found.trailing_comma {
            trailing.add(number, line);
        }
        if let Some(text) = &found.split_off {
            split_off.add(number, text);
        }
        if is_encoded_twice(&found.address.path) {
            double.add(number, &found.address.path);
        }
        if found.address.path.contains('*') {
            star.add(number, &found.address.path);
        }
        match seen.entry(found.address.key()) {
            std::collections::hash_map::Entry::Vacant(free) => {
                free.insert(pages.len());
                pages.push(Page { line: number, address: found.address, values: found.values });
            }
            std::collections::hash_map::Entry::Occupied(at) => {
                let page = &mut pages[*at.get()];
                match merge(&page.values, &found.values) {
                    Some(values) => page.values = values,
                    None => problems.add(number, &format!("{} is also in line {}, with another lastmod, changefreq or priority. Keep one of the two lines", shown(&found.address.full()), page.line)),
                }
                repeated.add(number, &found.address.path);
            }
        }
    }
    problems.finish()?;
    if pages.is_empty() {
        return Err("url_list: enter at least one full address, one per line, such as https://example.com/about.".into());
    }
    repeated.note(notes, "repeated address was left out", "repeated addresses were left out");
    fragments.note(notes, "address lost its # part, which search engines ignore", "addresses lost their # part, which search engines ignore");
    encoded.note(notes, "address was percent-encoded (as UTF-8)", "addresses were percent-encoded (as UTF-8)");
    double.note(notes, "address looks percent-encoded twice (%25 stands for a percent sign) and was kept", "addresses look percent-encoded twice (%25 stands for a percent sign) and were kept");
    star.note(notes, "address contains *, which is not a wildcard in a sitemap: list every page", "addresses contain *, which is not a wildcard in a sitemap: list every page");
    split_off.note(notes, "line has text after a comma or semicolon that was read as values, not as part of the address", "lines have text after a comma or semicolon that was read as values, not as part of the address");
    kept.note(notes, "address contains a comma or semicolon, which was kept as part of it", "addresses contain a comma or semicolon, which was kept as part of them");
    trailing.note(notes, "comma or semicolon at the end of an address was left out", "commas or semicolons at the end of an address were left out");
    comments.note(notes, "line starting with # was skipped", "lines starting with # were skipped");
    Ok(pages)
}

/// %25 before two hexadecimal digits: "%2520" is an encoded "%20".
fn is_encoded_twice(path: &str) -> bool {
    path.match_indices("%25").any(|(i, _)| path.as_bytes().get(i + 3..i + 5).is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit)))
}

/// None if both have a value and the values differ.
fn merge(a: &Values, b: &Values) -> Option<Values> {
    fn one<T: Clone + PartialEq>(a: &Option<T>, b: &Option<T>) -> Option<Option<T>> {
        match (a, b) {
            (Some(x), Some(y)) if x != y => None,
            _ => Some(a.clone().or(b.clone())),
        }
    }
    Some(Values { lastmod: one(&a.lastmod, &b.lastmod)?, changefreq: one(&a.changefreq, &b.changefreq)?, priority: one(&a.priority, &b.priority)? })
}

#[derive(Default)]
struct Problems {
    listed: Vec<String>,
    more: usize,
}

impl Problems {
    fn add(&mut self, line: usize, text: &str) {
        if self.listed.len() < MAX_LISTED {
            self.listed.push(format!("url_list, line {line}: {text}."));
        } else {
            self.more += 1;
        }
    }

    fn finish(mut self) -> Result<(), String> {
        if self.more > 0 {
            self.listed.push(format!("There are problems in {} more.", count(self.more, "line", "lines")));
        }
        if self.listed.is_empty() { Ok(()) } else { Err(self.listed.join("\n")) }
    }
}

/// Counts a kind of remark and keeps the first case as the example.
#[derive(Default)]
struct Tally {
    count: usize,
    line: usize,
    example: String,
}

impl Tally {
    fn add(&mut self, line: usize, example: &str) {
        if self.count == 0 {
            (self.line, self.example) = (line, shown(example));
        }
        self.count += 1;
    }

    fn note(&self, notes: &mut Vec<String>, one: &str, many: &str) {
        if self.count > 0 {
            let such = if self.count == 1 { "" } else { "such as " };
            notes.push(format!("{}: {such}{} (line {}).", count(self.count, one, many), self.example, self.line));
        }
    }
}

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// At most 80 characters of the user's text.
fn shown(text: &str) -> String {
    match text.char_indices().nth(80) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_string(),
    }
}

/// The five characters that the protocol wants escaped. Percent-encoding already took care of
/// the quotation mark and the angle brackets, so & and ' are left.
fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '\'' => out.push_str("&apos;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
}

/// The optional tags of an address, in the order the schema wants.
fn tags<'a>(page: &'a Page, defaults: &'a Values) -> impl Iterator<Item = (&'static str, &'a str)> {
    let (own, all) = (&page.values, defaults);
    [
        ("lastmod", own.lastmod.as_deref().or(all.lastmod.as_deref())),
        ("changefreq", own.changefreq.or(all.changefreq)),
        ("priority", own.priority.as_deref().or(all.priority.as_deref())),
    ]
    .into_iter()
    .filter_map(|(tag, value)| Some((tag, value?)))
}

const URL: [&str; 3] = ["  <url>\n    <loc>", "</loc>\n", "  </url>\n"];

fn write(page: &Page, defaults: &Values, out: &mut String) {
    out.push_str(URL[0]);
    escape(&page.address.site, out);
    escape(&page.address.path, out);
    out.push_str(URL[1]);
    for (tag, value) in tags(page, defaults) {
        for part in ["    <", tag, ">", value, "</", tag, ">\n"] {
            out.push_str(part);
        }
    }
    out.push_str(URL[2]);
}

/// The number of bytes that write() adds.
fn size(page: &Page, defaults: &Values) -> usize {
    let path = &page.address.path;
    let escapes: usize = path.bytes().map(|b| match b { b'&' => 4, b'\'' => 5, _ => 0 }).sum();
    let tags: usize = tags(page, defaults).map(|(tag, value)| 10 + 2 * tag.len() + value.len()).sum();
    URL.iter().map(|s| s.len()).sum::<usize>() + page.address.site.len() + path.len() + escapes + tags
}

fn frame(root: &str) -> (String, String) {
    (format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{root} xmlns=\"{NAMESPACE}\">\n"), format!("</{root}>\n"))
}

fn sitemap(name: String, pages: &[Page], defaults: &Values, size: usize) -> File {
    let (start, end) = frame("urlset");
    let mut xml = String::with_capacity(start.len() + size + end.len());
    xml.push_str(&start);
    for page in pages {
        write(page, defaults, &mut xml);
    }
    xml.push_str(&end);
    File { name, kind: "sitemap", entries: pages.len(), bytes: xml.len(), xml }
}

fn index(place: &Place, names: &[String]) -> File {
    let (mut xml, end) = frame("sitemapindex");
    for name in names {
        xml.push_str("  <sitemap>\n    <loc>");
        for part in [&place.site, &place.folder, name] {
            escape(part, &mut xml);
        }
        xml.push_str("</loc>\n  </sitemap>\n");
    }
    xml.push_str(&end);
    File { name: place.name.clone(), kind: "index", entries: names.len(), bytes: xml.len(), xml }
}

/// Ranges of as many addresses per file as both limits allow.
fn cut(sizes: &[usize], max_urls: usize, max_bytes: usize) -> Vec<Range<usize>> {
    let (start, end) = frame("urlset");
    let empty = start.len() + end.len();
    let (mut parts, mut from, mut total) = (Vec::new(), 0, empty);
    for (i, size) in sizes.iter().enumerate() {
        if i > from && (i - from == max_urls || total + size > max_bytes) {
            parts.push(from..i);
            (from, total) = (i, empty);
        }
        total += size;
    }
    parts.push(from..sizes.len());
    parts
}
