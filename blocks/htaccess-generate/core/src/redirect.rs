//! The list of redirects: one "old new [301|302]" per line.
//!
//! Which directive is used for what was tested with Apache 2.4.72:
//! - `Redirect` covers everything below the old path and appends the rest. Its target is sent as it
//!   is written, so it must be percent-encoded.
//! - `RedirectMatch` covers what its expression matches. It encodes the path of its target (%20
//!   becomes %2520), so that is written decoded. Codes such as %2F would get lost, and with a # the
//!   query of the visitor would land behind it: these need `RewriteRule` with NE.
//! - Neither can see the query string, and both also fire when Apache looks up the index file of a
//!   folder: "/index.html /" goes in circles. Both cases need `RewriteCond`.
//!
//! mod_rewrite runs first, whatever the order in the file. So only redirects of a single address
//! may use it, or a wide rule would win over a more specific one.

use std::collections::HashMap;

use crate::{
    text::{decode, encode, escape_regex, field_lines, is_file, list, local_path, shown, split_url, words},
    MAX_ADDRESS, MAX_REDIRECTS,
};

/// More redirects in a row than this are refused; browsers give up after about 20.
const MAX_CHAIN: usize = 10;

pub(crate) struct Target {
    /// Percent-encoded; with the domain if it is on another site; without a final "*".
    text: String,
    host: Option<String>,
    /// Decoded, without query, from the root.
    path: String,
    query: Option<String>,
    /// For RedirectMatch: with a decoded path. None if that would change the address.
    plain: Option<String>,
    /// Ends in "/*": the rest of the old address is appended.
    keeps_rest: bool,
}

pub(crate) struct Redirect {
    line: usize,
    code: u16,
    /// Decoded, without a final slash; "" is the home page (or, with `below`, the whole site).
    path: String,
    /// "/path/*": this path and everything below it.
    below: bool,
    query: Option<String>,
    target: Target,
}

#[derive(Default)]
pub(crate) struct Seen {
    pub slashed: Vec<String>,
    pub cut: Vec<String>,
    /// Hosts of old addresses that were written in full.
    pub hosts: Vec<String>,
    repeated: usize,
}

impl Redirect {
    fn is_file(&self) -> bool {
        !self.below && is_file(&self.path)
    }

    fn is_index(&self) -> bool {
        !self.below && self.path.rsplit('/').next().is_some_and(|f| f.starts_with("index.") && is_file(f))
    }

    fn uses_rewrite(&self) -> bool {
        self.query.is_some() || self.is_index() || self.target.plain.is_none()
    }

    fn matches(&self, path: &str, query: Option<&str>) -> bool {
        match path.strip_prefix(self.path.as_str()) {
            Some("" | "/") => self.query.is_none() || self.query.as_deref() == query,
            Some(rest) => self.below && rest.starts_with('/'),
            None => false,
        }
    }

    fn source(&self) -> String {
        let query = self.query.as_ref().map(|q| format!("?{q}")).unwrap_or_default();
        let end = if self.below { "/*" } else if self.path.is_empty() { "/" } else { "" };
        shown(&format!("{}{end}{query}", self.path))
    }

    fn write_alias(&self, out: &mut String) {
        let (code, t) = (self.code, &self.target);
        let old = escape_regex(&self.path);
        let new = t.plain.as_ref().unwrap_or(&t.text).replace('$', "\\$");
        // Joining "/old" + "/x" to "/" would give "//x".
        let to_root = t.keeps_rest && t.path.is_empty();
        out.push_str(&if t.keeps_rest && !to_root && !self.path.is_empty() {
            format!("Redirect {code} \"{}\" \"{}\"\n", self.path, t.text)
        } else if t.keeps_rest && self.path.is_empty() {
            format!("Redirect {code} \"/\" \"{}/\"\n", t.text)
        } else if to_root {
            format!("RedirectMatch {code} \"^{old}(?:/+(.*))?$\" \"{new}/$1\"\n")
        } else if self.below && self.path.is_empty() {
            format!("RedirectMatch {code} \"^/\" \"{new}\"\n")
        } else if self.below {
            format!("RedirectMatch {code} \"^{old}(?:/.*)?$\" \"{new}\"\n")
        } else if self.path.is_empty() {
            format!("RedirectMatch {code} \"^/$\" \"{new}\"\n")
        } else {
            format!("RedirectMatch {code} \"^{old}/?$\" \"{new}\"\n")
        });
    }

    fn write_rewrite(&self, out: &mut String) {
        if let Some(q) = &self.query {
            out.push_str(&format!("RewriteCond \"%{{QUERY_STRING}}\" \"^{}$\"\n", escape_regex(q)));
        }
        if self.is_index() {
            let file = self.path.rsplit('/').next().unwrap_or("");
            out.push_str(&format!("RewriteCond \"%{{THE_REQUEST}}\" \"^[^?]*/{}/?[\\s?]\"\n", escape_regex(file)));
        }
        // In .htaccess the address is compared without its leading slash.
        let path = escape_regex(self.path.strip_prefix('/').unwrap_or(""));
        let pattern = if path.is_empty() { "^$".into() } else { format!("^{path}/?$") };
        let new = self.target.text.replace('%', "\\%").replace('$', "\\$");
        // The old query is part of the rule, or would land behind the #.
        let drop = if self.query.is_some() || self.target.text.contains('#') { ",QSD" } else { "" };
        out.push_str(&format!("RewriteRule \"{pattern}\" \"{new}\" [R={},L,NE{drop}]\n", self.code));
    }
}

struct Old {
    path: String,
    below: bool,
    query: Option<String>,
    /// "/" or only a domain: the home page or the whole site.
    root: bool,
}

fn old_address(text: &str, seen: &mut Seen) -> Result<Old, String> {
    let mut text = text;
    if let Some(url) = split_url(text) {
        let url = url?;
        text = if url.rest.is_empty() { "/" } else { url.rest };
        if !seen.hosts.contains(&url.host) {
            seen.hosts.push(url.host);
        }
    }
    if text.starts_with('^') || text.starts_with('~') || (text.ends_with('$') && text != "/$") || text.contains(".*") || text.contains("(.") {
        return Err(format!("{} looks like a regular expression. Write a plain path, or /folder/* for a folder with everything in it", shown(text)));
    }
    if text.contains('#') {
        return Err(format!("browsers do not send the part after # to the server, so {} cannot be redirected here", shown(text)));
    }
    let root = text == "/";
    let text = if text == "/$" { "/".to_string() } else { local_path(text, &mut seen.slashed)? };
    let (path, query) = match text.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (text.as_str(), None),
    };
    if query == Some("") {
        return Err("there is nothing after the ?".into());
    }
    let (path, below) = path.strip_suffix("/*").map_or((path, false), |p| (p, true));
    if path.contains('*') || query.is_some_and(|q| q.contains('*')) {
        return Err(format!("a * only works at the end after a slash, such as /folder/*, not in {}", shown(&text)));
    }
    if below && query.is_some() {
        return Err("an address with a ? cannot also cover a folder; leave out the /* or the ?".into());
    }
    if path.split('/').any(|part| part.starts_with(':')) || path.contains(['{', '}', '<', '>']) {
        return Err(format!("{} has a placeholder. Write the real path, or /folder/* for everything in a folder", shown(&text)));
    }
    let path = decode(path)?;
    if path.contains("//") {
        return Err(format!("{} has two slashes in a row, which Apache joins to one", shown(&text)));
    }
    if let Some(c) = path.chars().find(|&c| c.is_control() || "\"\\?{}".contains(c)) {
        return Err(format!("the character {} is not supported in an old path", if c.is_control() { "with a control code".into() } else { c.to_string() }));
    }
    let query = query.map(encode).transpose()?;
    Ok(Old { path: path.strip_suffix('/').unwrap_or(&path).to_string(), below, query, root })
}

fn new_address(text: &str, seen: &mut Seen) -> Result<Target, String> {
    let (host, prefix, rest) = match split_url(text) {
        Some(url) => {
            let url = url?;
            let rest = if url.rest.is_empty() || url.rest.starts_with('/') { url.rest.to_string() } else { format!("/{}", url.rest) };
            (Some(url.host.clone()), format!("{}://{}", if url.https { "https" } else { "http" }, url.host), rest)
        }
        None => (None, String::new(), local_path(text, &mut seen.slashed)?),
    };
    let (rest, keeps_rest) = rest.strip_suffix("/*").map_or((rest.as_str(), false), |r| (r, true));
    if rest.contains('*') || (keeps_rest && rest.contains(['?', '#'])) {
        return Err(format!("a * only works at the end after a slash, such as /new/*, not in {}", shown(text)));
    }
    if rest.contains(['{', '}', '<', '>']) || rest.split(['/', '=']).any(|part| part.starts_with('$') || part.starts_with(':')) {
        return Err(format!("{} has a placeholder. To keep the rest of the address, write /old/* /new/*", shown(text)));
    }
    if rest.matches('#').count() > 1 {
        return Err(format!("{} has more than one #", shown(text)));
    }
    let encoded = encode(rest)?;
    let without_fragment = rest.split('#').next().unwrap_or("");
    let (path, query) = match without_fragment.split_once('?') {
        Some((path, query)) => (path, Some(encode(query)?)),
        None => (without_fragment, None),
    };
    // Apache encodes these again in the same way.
    let safe = path.split('%').skip(1).all(|p| p.get(..2).is_some_and(|code| code == "20" || code == "25" || code.starts_with(['8', '9', 'a', 'b', 'c', 'd', 'e', 'f', 'A', 'B', 'C', 'D', 'E', 'F'])));
    let path = decode(path)?;
    if path.chars().any(char::is_control) {
        return Err(format!("{} has a control character", shown(text)));
    }
    let good = safe && !rest.contains('#') && !path.contains(['"', '\\', '[', ']', '^', '`', '|']);
    let plain = good.then(|| format!("{prefix}{path}{}", query.as_ref().map(|q| format!("?{q}")).unwrap_or_default()));
    Ok(Target { text: format!("{prefix}{encoded}"), host, path, query, plain, keeps_rest })
}

const HOW: &str = "Write one redirect per line: the old address, a space, the new address, and 301 or 302 if you like, such as \"/old-page /new-page\" or \"/blog/* https://blog.example.com/*\"";

fn read_line(line: &str, n: usize, default: u16, seen: &mut Seen) -> Result<Redirect, String> {
    let mut parts = words(line)?;
    parts.retain(|w| !matches!(w.as_str(), "->" | "=>" | "→" | "-->"));
    let first = parts.first().map(|w| w.to_ascii_lowercase()).unwrap_or_default();
    if first.starts_with("redirect") || first.starts_with("rewrite") {
        return Err(format!("leave out the directive. {HOW}. Apache's Redirect also covers everything below a path; write /old/* /new/* for that"));
    }
    let is_code = |w: &String| w.len() == 3 && w.bytes().all(|b| b.is_ascii_digit());
    let mut code = default;
    if parts.len() == 3 {
        let at = if is_code(&parts[2]) { 2 } else { 0 };
        if is_code(&parts[at]) {
            code = match parts.remove(at).as_str() {
                "301" => 301,
                "302" => 302,
                other => return Err(format!("{other} is not supported; use 301 (permanent) or 302 (temporary)")),
            };
        }
    }
    if let Some(w) = parts.iter().find(|w| w.len() > 1 && (w.ends_with(',') || w.ends_with(';') || w.starts_with(','))) {
        return Err(format!("the comma or semicolon in {} may be part of the address or not. Separate the addresses with a space only", shown(w)));
    }
    let [old, new] = parts.as_slice() else {
        return Err(match parts.len() {
            0 | 1 => format!("only one address found. {HOW}"),
            _ => format!("{} words found. If an address has a space, put it in quotes or write %20. {HOW}", parts.len()),
        });
    };
    if [old, new].iter().any(|w| w.len() > MAX_ADDRESS) {
        return Err(format!("an address can have at most {MAX_ADDRESS} bytes"));
    }
    if is_code(old) || is_code(new) {
        return Err(format!("one address is missing. {HOW}"));
    }
    let Old { path, below, query, root } = old_address(old, seen)?;
    let target = new_address(new, seen)?;
    if target.keeps_rest && !below {
        return Err(format!("the new address ends in /* but the old one does not. Write {}/* as the old address to move everything below it", shown(old.trim_end_matches('/'))));
    }
    if below && !target.keeps_rest && target.plain.is_none() {
        return Err("the new address of a /folder/* redirect cannot have a # or special %-codes such as %2F. Leave that part out, or list the old pages one by one".into());
    }
    if root && target.host.is_some() {
        return Err(format!("{} can be the home page or the whole site. Write /* for every page, such as \"/* {}/*\", or /$ for the home page only", shown(old), target.text.trim_end_matches('/')));
    }
    if target.text.len() > MAX_ADDRESS {
        return Err(format!("an address can have at most {MAX_ADDRESS} bytes, counted with its %-codes"));
    }
    Ok(Redirect { line: n, code, path, below, query, target })
}

/// Reads the list and sorts it so that the most specific address wins, whatever the order.
pub(crate) fn read(text: &str, default: u16, seen: &mut Seen) -> Result<Vec<Redirect>, String> {
    let mut all: Vec<Redirect> = Vec::new();
    let mut known: HashMap<(String, bool, Option<String>), usize> = HashMap::new();
    for (n, line) in field_lines(text, "redirects", MAX_REDIRECTS, &mut seen.cut)? {
        let new = read_line(line, n, default, seen).map_err(|e| format!("redirects, line {n}: {}.", e.trim_end_matches('.')))?;
        let key = (new.path.clone(), new.below, new.query.clone());
        if let Some(&i) = known.get(&key) {
            let old = &all[i];
            if old.target.text != new.target.text || old.target.keeps_rest != new.target.keeps_rest || old.code != new.code {
                return Err(format!("redirects, lines {} and {n}: {} has two different targets or codes. A path with and without a final slash counts as the same address.", old.line, new.source()));
            }
            seen.repeated += 1;
            continue;
        }
        known.insert(key, all.len());
        all.push(new);
    }
    all.sort_by_key(|r| (r.query.is_none(), r.below, std::cmp::Reverse(if r.below { r.path.len() } else { 0 })));
    Ok(all)
}

/// Refuses redirects that never end, and says what the rules do that may surprise.
pub(crate) fn check(all: &[Redirect], own_hosts: &[String], seen: &Seen, notes: &mut Vec<String>) -> Result<(), String> {
    let own = |t: &Target| t.host.as_ref().is_none_or(|h| own_hosts.contains(h));
    let find = |path: &str, query: Option<&str>| all.iter().find(|r| r.matches(path, query));
    let mut chains = Vec::new();
    let mut same_path = Vec::new();
    for r in all {
        // A page below stands for all of them; the slash alone would hide "/a/* /a/b/*".
        let rest = if r.target.keeps_rest { "/\u{1}" } else { "" };
        let mut path = format!("{}{rest}", r.target.path);
        let mut query = r.target.query.clone();
        let mut at = r;
        let mut steps = 0;
        while own(&at.target) {
            let Some(next) = find(&path, query.as_deref()) else { break };
            steps += 1;
            if steps >= MAX_CHAIN || std::ptr::eq(next, r) {
                return Err(format!(
                    "redirects, line {}: {} never arrives, because its new address {} is redirected again by {}. Remove one of them, or choose a target outside the old path.",
                    r.line, r.source(), shown(&r.target.text), if std::ptr::eq(next, r) && steps == 1 { "the same line".into() } else { format!("line {}", next.line) }
                ));
            }
            path = if next.target.keeps_rest {
                format!("{}{}", next.target.path, path.strip_prefix(next.path.as_str()).unwrap_or(""))
            } else {
                next.target.path.clone()
            };
            query = next.target.query.clone().or(if next.query.is_some() { None } else { query });
            at = next;
        }
        if steps > 0 {
            chains.push(r.source());
        }
        if !own(&r.target) && find(&path, query.as_deref()).is_some() {
            same_path.push(r.target.host.clone().unwrap_or_default());
        }
    }
    same_path.sort();
    same_path.dedup();
    if !same_path.is_empty() {
        notes.push(format!("If this .htaccess also serves {}, the redirect there goes in circles, because its new address is again one of the old ones. For www or HTTPS on the same site, use the options for that instead.", list(&same_path)));
    }
    if !chains.is_empty() {
        notes.push(format!("{} leads to an address that is redirected again. Point it straight at the last address to save visitors a step.", list(&chains)));
    }
    let pages: Vec<String> = all.iter().filter(|r| !r.below && !r.is_file() && !r.path.is_empty() && r.query.is_none()).map(Redirect::source).collect();
    if !pages.is_empty() {
        notes.push(format!("Only the address itself is redirected, with or without a final slash, not pages below it: {}. For a folder with everything in it write /old/* /new/*.", list(&pages)));
    }
    let home: Vec<String> = all.iter().filter(|r| !r.below && r.path.is_empty() && r.query.is_none()).map(|r| shown(&r.target.text)).collect();
    if !home.is_empty() {
        notes.push(format!("/ is the home page only, which goes to {}. Write /* for the whole site.", list(&home)));
    }
    let gathered: Vec<String> = all.iter().filter(|r| r.below && !r.target.keeps_rest).map(|r| format!("{} to {}", r.source(), shown(&r.target.text))).collect();
    if !gathered.is_empty() {
        notes.push(format!("Every page below goes to one single address: {}. To keep the rest of the path, end the new address with /* too.", list(&gathered)));
    }
    let queries: Vec<String> = all.iter().filter(|r| r.query.is_some()).map(Redirect::source).collect();
    if !queries.is_empty() {
        notes.push(format!("Matches only if the part after ? is exactly the same, in the same order and with nothing added: {}.", list(&queries)));
    }
    if !seen.slashed.is_empty() {
        notes.push(format!("A slash was added in front, because paths start at the root of the site: {}.", list(&seen.slashed)));
    }
    if !seen.hosts.is_empty() {
        notes.push(format!("The domain in an old address was left out ({}). The redirect works on every domain that this file serves.", list(&seen.hosts)));
    }
    if !seen.cut.is_empty() {
        notes.push(format!("Text after a # was read as a comment and left out: {}.", list(&seen.cut)));
    }
    if seen.repeated > 0 {
        notes.push(format!("Repeated redirects were left out: {}.", seen.repeated));
    }
    Ok(())
}

/// Whether this address, percent-encoded and with a slash in front, is redirected.
pub(crate) fn covers(all: &[Redirect], address: &str) -> bool {
    let (path, query) = address.split_once('?').map_or((address, None), |(p, q)| (p, Some(q)));
    decode(path).is_ok_and(|p| all.iter().any(|r| r.matches(&p, query)))
}

pub(crate) fn has_code(all: &[Redirect], code: u16) -> bool {
    all.iter().any(|r| r.code == code)
}

/// The rules that need mod_rewrite, and the rest.
pub(crate) fn write(all: &[Redirect]) -> (String, String) {
    let (mut rewrite, mut alias) = (String::new(), String::new());
    for r in all {
        if r.uses_rewrite() {
            r.write_rewrite(&mut rewrite);
        } else {
            r.write_alias(&mut alias);
        }
    }
    (rewrite, alias)
}
