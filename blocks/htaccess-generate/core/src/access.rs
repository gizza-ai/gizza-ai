//! IP addresses, password protection and error pages.

use std::{
    collections::BTreeMap,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
};

use crate::{
    text::{encode, field_lines, is_file, list, local_path, no_invisible, shown, split_url, words},
    MAX_ADDRESS, MAX_ERROR_LINES, MAX_IPS, MAX_REALM,
};

/// An address or a network. IPv4 is kept in the low 32 bits.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Net {
    v6: bool,
    bits: u128,
    len: u32,
}

impl Net {
    fn width(self) -> u32 {
        if self.v6 { 128 } else { 32 }
    }

    fn contains(self, other: Net) -> bool {
        self.v6 == other.v6 && self.len <= other.len && self.bits == keep(other.bits, self.len, self.width())
    }

    fn is_private(self) -> bool {
        const V4: [(u32, u32); 6] = [(0x0a00_0000, 8), (0xac10_0000, 12), (0xc0a8_0000, 16), (0x7f00_0000, 8), (0xa9fe_0000, 16), (0x6440_0000, 10)];
        if self.v6 {
            return [(1, 128), (0xfc << 120, 7), (0xfe80 << 112, 10)].iter().any(|&(bits, len)| Net { v6: true, bits, len }.contains(self));
        }
        V4.iter().any(|&(bits, len)| Net { v6: false, bits: bits.into(), len }.contains(self))
    }
}

impl std::fmt::Display for Net {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.v6 {
            write!(f, "{}", Ipv6Addr::from(self.bits))?;
        } else {
            write!(f, "{}", Ipv4Addr::from(u32::try_from(self.bits).unwrap_or(0)))?;
        }
        if self.len < self.width() { write!(f, "/{}", self.len) } else { Ok(()) }
    }
}

/// The first `len` of `width` bits.
fn keep(bits: u128, len: u32, width: u32) -> u128 {
    let drop = width - len;
    if drop >= 128 { 0 } else { bits >> drop << drop }
}

#[derive(Default)]
pub(crate) struct IpSeen {
    partial: Vec<String>,
    masked: Vec<String>,
    zero: Vec<String>,
}

/// "10.1", "10.1.", "10.1.*" or "10.1.*.*" for all addresses that start with it.
fn partial(text: &str) -> Option<Net> {
    let mut parts: Vec<&str> = text.strip_suffix('.').unwrap_or(text).split('.').collect();
    let stars = parts.iter().rev().take_while(|p| **p == "*").count();
    if stars + 1 > parts.len() || parts.len() > 4 {
        return None;
    }
    parts.truncate(parts.len() - stars);
    let fixed = parts.len();
    if fixed > 3 || (fixed == 1 && stars == 0) {
        return None;
    }
    let mut whole = parts.join(".");
    whole.push_str(&".0".repeat(4 - fixed));
    let ip: Ipv4Addr = whole.parse().ok()?;
    Some(Net { v6: false, bits: u32::from(ip).into(), len: u32::try_from(fixed).ok()? * 8 })
}

fn net(text: &str, seen: &mut IpSeen) -> Result<Net, String> {
    let bad = || {
        let why = if text.contains('-') && text.starts_with(|c: char| c.is_ascii_digit()) {
            "Ranges with a dash do not work in Apache: write the network, such as 203.0.113.0/24, or each address"
        } else if text.bytes().all(|b| b.is_ascii_digit()) {
            "For all addresses that begin with one number, write it as a network, such as 10.0.0.0/8"
        } else if text.contains(|c: char| c.is_ascii_alphabetic()) && !text.contains(':') {
            "Names of hosts or countries are not supported"
        } else {
            "Write an address such as 203.0.113.7 or 2001:db8::1, or a network such as 203.0.113.0/24, without port"
        };
        format!("{} is not an IP address or network. {why}", shown(text))
    };
    let (address, mask) = text.split_once('/').map_or((text, None), |(a, m)| (a, Some(m)));
    let Ok(ip) = address.parse::<IpAddr>() else {
        if mask.is_none() {
            if let Some(net) = partial(text) {
                seen.partial.push(format!("{} as {net}", shown(text)));
                return Ok(net);
            }
        }
        return Err(bad());
    };
    let (v6, mut bits) = match ip {
        IpAddr::V4(ip) => (false, u32::from(ip).into()),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(v4) => return Err(format!("Apache does not accept {}. Write {v4}", shown(text))),
            None => (true, u128::from(ip)),
        },
    };
    let width = if v6 { 128 } else { 32 };
    let len = match mask {
        None => width,
        Some(m) if !m.is_empty() && m.len() <= 3 && m.bytes().all(|b| b.is_ascii_digit()) => {
            m.parse().ok().filter(|&l| l <= width).ok_or_else(|| format!("the number after / in {} can be at most {width}", shown(text)))?
        }
        Some(m) if !v6 => {
            let mask = u32::from(m.parse::<Ipv4Addr>().map_err(|_| bad())?);
            if mask.leading_ones() + mask.trailing_zeros() != 32 {
                return Err(format!("the netmask in {} has gaps. Use one such as 255.255.255.0", shown(text)));
            }
            mask.leading_ones()
        }
        Some(_) => return Err(bad()),
    };
    if len == 0 {
        return Err(format!("{} means every address, and Apache does not accept it", shown(text)));
    }
    let network = keep(bits, len, width);
    if network != bits {
        bits = network;
        seen.masked.push(format!("{} as {}", shown(text), Net { v6, bits, len }));
    }
    let net = Net { v6, bits, len };
    if mask.is_none() && !v6 && bits & 0xff == 0 {
        seen.zero.push(net.to_string());
    }
    Ok(net)
}

pub(crate) fn read_ips(text: &str, name: &str, seen: &mut IpSeen) -> Result<Vec<Net>, String> {
    let mut nets: Vec<Net> = Vec::new();
    for (n, line) in field_lines(text, name, MAX_IPS, &mut Vec::new())? {
        for word in line.split([',', ';', ' ', '\t']).filter(|w| !w.is_empty()) {
            if word.starts_with("255.") && word.parse::<Ipv4Addr>().is_ok() {
                return Err(format!("{name}, line {n}: {word} looks like a netmask. Write it behind the address with a slash, such as 192.0.2.0/255.255.255.0."));
            }
            let net = net(word, seen).map_err(|e| format!("{name}, line {n}: {e}."))?;
            if !nets.contains(&net) {
                nets.push(net);
            }
            if nets.len() > MAX_IPS {
                return Err(format!("{name}: at most {MAX_IPS} addresses. A network such as 203.0.113.0/24 covers many at once."));
            }
        }
    }
    Ok(nets)
}

pub(crate) struct Auth {
    pub file: String,
    pub name: String,
}

#[derive(Default)]
pub(crate) struct Access {
    pub block: Vec<Net>,
    pub allow: Vec<Net>,
    pub auth: Option<Auth>,
}

pub(crate) fn read_auth(file: &str, name: &str, notes: &mut Vec<String>) -> Result<Option<Auth>, String> {
    let (file, name) = (file.trim(), name.trim());
    if file.is_empty() {
        return if name.is_empty() { Ok(None) } else { Err("auth_name is only used with auth_file. Give the full path of your password file on the server, such as /home/user/.htpasswd.".into()) };
    }
    let mut file = file.to_string();
    for quote in ['"', '\''] {
        if let Some(inner) = file.strip_prefix(quote).and_then(|f| f.strip_suffix(quote)) {
            file = inner.to_string();
        }
    }
    let example = "Give its full path on the server's disk, such as /home/user/.htpasswd or C:/Apache/.htpasswd";
    // Do not repeat the input: it may hold a password.
    if file.contains(":$") || file.contains(":{SHA}") || file.lines().count() > 1 {
        return Err(format!("auth_file: this looks like the content of a password file, not its path. {example}."));
    }
    no_invisible(&file, "auth_file")?;
    if file.contains("://") {
        return Err(format!("auth_file: Apache cannot read the password file from a web address. {example}."));
    }
    let drive = file.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && file.get(1..2) == Some(":");
    if drive && file.contains('\\') {
        file = file.replace('\\', "/");
        notes.push("Backslashes in the path of the password file were changed to /, which Apache also uses on Windows.".into());
    }
    if !file.starts_with('/') && !(drive && file.get(2..3) == Some("/")) {
        return Err(format!("auth_file: {} is not a full path. Apache would look for it in its own folder (ServerRoot), not next to the .htaccess. {example}.", shown(&file)));
    }
    if file.len() > MAX_ADDRESS {
        return Err(format!("auth_file: at most {MAX_ADDRESS} bytes."));
    }
    if file.contains(['"', '\\']) || file.contains("${") || file.contains("%{") {
        return Err("auth_file: the path cannot contain \", \\, ${ or %{.".into());
    }
    if file.ends_with('/') {
        return Err(format!("auth_file: {} is a folder. Add the name of the file, such as {}.htpasswd.", shown(&file), shown(&file)));
    }
    if file.matches('/').count() == 1 && !drive {
        notes.push(format!("{} is at the root of the server's disk, not of the website. If it is in a folder of your hosting account, write the full path.", shown(&file)));
    }
    let lower = file.to_ascii_lowercase();
    if ["/public_html/", "/htdocs/", "/httpdocs/", "/www/", "/wwwroot/", "/html/", "/public/"].iter().any(|d| lower.contains(d)) {
        notes.push("The password file seems to be inside the website. Keep it outside the web folder, so that nobody can download it.".into());
    }
    let name = if name.is_empty() { "Restricted area" } else { name };
    no_invisible(name, "auth_name")?;
    if name.chars().count() > MAX_REALM {
        return Err(format!("auth_name: at most {MAX_REALM} characters."));
    }
    if name.contains(['"', '\\', '\t']) || name.contains("${") || name.contains("%{") {
        return Err("auth_name: the text cannot contain \", \\, tabs, ${ or %{.".into());
    }
    if !name.is_ascii() {
        notes.push("Browsers may show letters such as é in auth_name wrongly; plain ASCII is safer.".into());
    }
    Ok(Some(Auth { file, name: name.to_string() }))
}

impl Access {
    pub fn is_used(&self) -> bool {
        self.has_ips() || self.auth.is_some()
    }

    fn has_ips(&self) -> bool {
        !self.block.is_empty() || !self.allow.is_empty()
    }

    pub fn check(&self, seen: &IpSeen, https: bool, proxy: bool, notes: &mut Vec<String>) -> Result<(), String> {
        for a in &self.allow {
            if let Some(b) = self.block.iter().find(|b| b.contains(*a)) {
                return Err(format!("{a} is in allow_ips, but block_ips has {b}, so it would never get in. Remove one of them."));
            }
        }
        if self.is_used() {
            notes.push("Access rules use Require, the form for Apache 2.4. Remove old Order, Allow and Deny lines from your .htaccess: mixed with these they can decide differently. The rules cover the folder of this .htaccess and everything below it.".into());
        }
        if !self.allow.is_empty() {
            notes.push(format!("Only {} can get in. Check that your own address is among them.", list(&self.allow.iter().map(Net::to_string).collect::<Vec<_>>())));
        }
        if self.has_ips() && proxy {
            notes.push("Behind a proxy or CDN, Apache sees the address of the proxy, not of the visitor, so the IP rules hit everyone or no one. The server needs mod_remoteip in its main configuration (it cannot be set in .htaccess), or block the addresses at the proxy.".into());
        }
        let private: Vec<String> = self.allow.iter().chain(&self.block).filter(|n| n.is_private()).map(Net::to_string).collect();
        if !private.is_empty() {
            notes.push(format!("{} belongs to a private or local network. Visitors from the internet never have such an address.", list(&private)));
        }
        if !seen.partial.is_empty() {
            notes.push(format!("Read as all addresses that begin with it: {}.", list(&seen.partial)));
        }
        if !seen.masked.is_empty() {
            notes.push(format!("A network covers all its addresses, not only the one you wrote: {}.", list(&seen.masked)));
        }
        if !seen.zero.is_empty() {
            notes.push(format!("Read as one single address: {}. For the whole network add /24.", list(&seen.zero)));
        }
        if self.auth.is_some() {
            if self.has_ips() {
                notes.push("Visitors need both: an address that is let in, and the password.".into());
            }
            notes.push(if https {
                "The password is asked for before the redirect to HTTPS, so on an http:// address it is sent unencrypted once. Give people the https:// address.".into()
            } else {
                "Basic authentication sends the password unencrypted, so use it only over HTTPS.".to_string()
            });
            notes.push("The password file must already exist; Apache's htpasswd program makes one.".into());
        }
        Ok(())
    }

    pub fn write(&self, out: &mut String) {
        if let Some(auth) = &self.auth {
            out.push_str(&format!("AuthType Basic\nAuthName \"{}\"\nAuthBasicProvider file\nAuthUserFile \"{}\"\n", auth.name, auth.file));
        }
        let one = |net: &Net| format!("Require ip {net}\n");
        // Several Require lines count as "one of these"; Require not only works inside RequireAll.
        match (&self.auth, self.allow.is_empty(), self.block.is_empty()) {
            (None, true, true) => {}
            (Some(_), true, true) => out.push_str("Require valid-user\n"),
            (None, false, true) => self.allow.iter().for_each(|n| out.push_str(&one(n))),
            (auth, no_allow, _) => {
                out.push_str("<RequireAll>\n");
                if auth.is_some() {
                    out.push_str("    Require valid-user\n");
                } else if no_allow {
                    out.push_str("    Require all granted\n");
                }
                if let [only] = self.allow.as_slice() {
                    out.push_str(&format!("    {}", one(only)));
                } else if !no_allow {
                    out.push_str("    <RequireAny>\n");
                    self.allow.iter().for_each(|n| out.push_str(&format!("        {}", one(n))));
                    out.push_str("    </RequireAny>\n");
                }
                self.block.iter().for_each(|n| out.push_str(&format!("    Require not ip {n}\n")));
                out.push_str("</RequireAll>\n");
            }
        }
    }
}

/// The codes that Apache 2.4 accepts in ErrorDocument; any other one breaks the whole site.
/// Found by trying 400 to 599 with 2.4.72.
pub(crate) const ERROR_CODES: [u16; 38] = [
    400, 401, 402, 403, 404, 405, 406, 407, 408, 409, 410, 411, 412, 413, 414, 415, 416, 417, 421, 422, 423, 424, 426, 428, 429, 431, 451, 500, 501, 502, 503,
    504, 505, 506, 507, 508, 510, 511,
];

#[derive(Default)]
pub(crate) struct ErrorPages {
    /// Code to percent-encoded path or full address.
    pages: BTreeMap<u16, String>,
    slashed: Vec<String>,
}

fn error_line(line: &str, slashed: &mut Vec<String>) -> Result<(Vec<u16>, String), String> {
    const HOW: &str = "Write a code and a path on this site, such as \"404 /404.html\"";
    // "404: /x" and "404=/x"
    let mut line = line.to_string();
    if let Some(at) = line.find(|c: char| !(c.is_ascii_digit() || c == ',' || c == ' ')) {
        if at >= 3 && matches!(line.as_bytes()[at], b':' | b'=') && line.get(at..).is_some_and(|l| !l.starts_with("=>")) {
            line.replace_range(at..=at, " ");
        }
    }
    let mut parts = words(&line)?;
    if parts.first().is_some_and(|w| w.eq_ignore_ascii_case("errordocument")) {
        parts.remove(0);
    }
    parts.retain(|w| !matches!(w.as_str(), "->" | "=>" | "→"));
    let is_codes = |w: &String| w.contains(|c: char| c.is_ascii_digit()) && w.bytes().all(|b| b.is_ascii_digit() || b == b',');
    let split = parts.iter().position(|w| !is_codes(w)).unwrap_or(parts.len());
    let pages = parts.split_off(split);
    let mut codes = Vec::new();
    for code in parts.iter().flat_map(|w| w.split(',')).filter(|c| !c.is_empty()) {
        let known = code.parse().ok().filter(|c| ERROR_CODES.contains(c));
        codes.push(known.ok_or_else(|| format!("{} is not an error code that Apache accepts here. Common ones are 400, 401, 403, 404, 410, 500, 502, 503 and 504", shown(code)))?);
    }
    if codes.is_empty() {
        return Err(format!("no error code found. {HOW}"));
    }
    let page = match pages.as_slice() {
        [page] => page.as_str(),
        [] => return Err(format!("no page found. {HOW}")),
        [first, ..] if first.starts_with('/') || first.contains("://") => return Err(format!("only one page fits on a line. If its path has a space, put it in quotes. {HOW}")),
        _ => return Err(format!("texts are not supported, only pages. {HOW}")),
    };
    if page.contains(['*', '{', '}', '<', '>']) {
        return Err(format!("{} is not a path of a page. {HOW}", shown(page)));
    }
    let page = match split_url(page) {
        Some(url) => {
            url?;
            if codes.contains(&401) {
                return Err("the page for 401 must be on this site, such as /401.html, or browsers do not ask for the password".into());
            }
            page.to_string()
        }
        None => {
            if !page.starts_with('/') && !is_file(page) {
                return Err(format!("{} can be a page or a text to show; only pages are supported. {HOW}", shown(page)));
            }
            local_path(page, slashed)?
        }
    };
    let page = encode(&page)?;
    if page.len() > MAX_ADDRESS {
        return Err(format!("a page can have at most {MAX_ADDRESS} bytes, counted with its %-codes"));
    }
    Ok((codes, page))
}

impl ErrorPages {
    pub fn read(text: &str) -> Result<Self, String> {
        let mut all = Self::default();
        for (n, line) in field_lines(text, "error_pages", MAX_ERROR_LINES, &mut Vec::new())? {
            let (codes, page) = error_line(line, &mut all.slashed).map_err(|e| format!("error_pages, line {n}: {}.", e.trim_end_matches('.')))?;
            for code in codes {
                if all.pages.insert(code, page.clone()).is_some_and(|old| old != page) {
                    return Err(format!("error_pages, line {n}: {code} already has another page."));
                }
            }
        }
        Ok(all)
    }

    /// Pages that a visitor without access must see. The rules above would refuse them as well,
    /// and Apache then falls back to its plain message.
    fn open_files(&self, access: &Access) -> Vec<&str> {
        let mut files: Vec<&str> = [(401, access.auth.is_some()), (403, access.has_ips())]
            .iter()
            .filter(|(_, used)| *used)
            .filter_map(|(code, _)| self.pages.get(code))
            .filter(|p| p.starts_with('/'))
            .filter_map(|p| p.split(['?', '#']).next())
            .collect();
        files.dedup();
        files
    }

    /// Whether the HTTPS redirect must leave these pages alone.
    pub fn shown_without_access(&self, access: &Access) -> bool {
        !self.open_files(access).is_empty()
    }

    pub fn check(&self, access: &Access, spa: &str, redirected: impl Fn(&str) -> bool, notes: &mut Vec<String>) {
        if !self.slashed.is_empty() {
            notes.push(format!("Without a slash in front, Apache shows the name of the error page as text, so it was added: {}.", list(&self.slashed)));
        }
        let mut gone: Vec<&str> = self.pages.values().map(String::as_str).filter(|p| p.starts_with('/') && redirected(p)).collect();
        gone.dedup();
        if !gone.is_empty() {
            notes.push(format!("Your redirects also cover the error page {}, so visitors are sent on instead of seeing it.", list(&gone)));
        }
        let remote: Vec<String> = self.pages.iter().filter(|(_, p)| !p.starts_with('/')).map(|(c, _)| c.to_string()).collect();
        if !remote.is_empty() {
            notes.push(format!("The error page for {} is a full address, so visitors and search engines get a redirect instead of the error code. A path on this site, such as /404.html, keeps the code.", list(&remote)));
        }
        if self.pages.contains_key(&404) && !spa.is_empty() {
            notes.push(format!("The page for 404 is hardly ever shown: {spa} answers for every missing address."));
        }
        let (closed, open): (Vec<&str>, Vec<&str>) = self.open_files(access).into_iter().partition(|f| !can_open(f));
        if !open.is_empty() {
            notes.push(format!("{} can be opened by everyone, or blocked visitors could not see it. Put its styles inside the page; all other addresses stay blocked.", open.join(" and ")));
        }
        if !closed.is_empty() {
            notes.push("An error page for blocked visitors is an index file, has no file ending or has a special character in its name, so it stays blocked and they see Apache's plain message. Use a page of its own, such as /403.html.".into());
        }
    }

    pub fn write(&self, access: &Access, out: &mut String) {
        for (code, page) in &self.pages {
            out.push_str(&format!("ErrorDocument {code} \"{page}\"\n"));
        }
        for file in self.open_files(access).into_iter().filter(|f| can_open(f)) {
            out.push_str(&format!("<If \"%{{REQUEST_URI}} == '{file}'\">\n    Require all granted\n</If>\n"));
        }
    }
}

/// Whether the path can be compared in <If>, which has the exact address. <Files> would also open
/// files with the same name in all subfolders. index.php may be the whole site.
fn can_open(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    is_file(name) && !name.to_ascii_lowercase().starts_with("index.") && path.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
}
