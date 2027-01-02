//! Reads one source of a directive: keyword, nonce, hash, scheme or host (CSP Level 3, 2.3.1).

/// Not valid in a nonce on purpose: browsers ignore it, so a forgotten placeholder allows no script.
pub const NONCE: &str = "'nonce-{RANDOM}'";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    None,
    Keyword,
    Nonce,
    Hash,
    Scheme,
    Host,
}

/// How unclear input was read, for the notes.
#[derive(Default)]
pub struct Seen {
    pub quoted: Vec<String>,
    pub unquoted: Vec<String>,
    pub fixed_nonce: bool,
    pub words: Vec<String>,
    pub subdomains: Vec<String>,
    pub exact_paths: Vec<String>,
    pub encoded: Vec<String>,
    pub ips: Vec<String>,
    pub schemes: Vec<String>,
}

const KEYWORDS: [&str; 14] = [
    "none", "self", "unsafe-inline", "unsafe-eval", "strict-dynamic", "unsafe-hashes", "report-sample", "wasm-unsafe-eval", "trusted-types-eval",
    "report-sha256", "report-sha384", "report-sha512", "unsafe-webtransport-hashes", "inline-speculation-rules",
];
const SCHEMES: [&str; 8] = ["https", "http", "wss", "ws", "data", "blob", "mediastream", "filesystem"];
/// Words that people write for a keyword or a wildcard. As host names they would allow nothing.
const NOT_HOSTS: [&str; 16] =
    ["all", "any", "inline", "eval", "unsafe", "strict", "true", "false", "yes", "no", "null", "undefined", "default", "deny", "sameorigin", "allow"];
const QUOTES: [char; 8] = ['\'', '"', '`', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{b4}'];

/// For messages: short, and without characters that could disturb them.
pub fn shown(text: &str) -> String {
    let mut out: String = text.chars().take(60).map(|c| if c.is_control() || invisible(c) { '\u{fffd}' } else { c }).collect();
    if text.chars().nth(60).is_some() {
        out.push_str("...");
    }
    format!("\"{out}\"")
}

fn invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
}

/// What no value in a policy may contain.
pub fn check_characters(token: &str) -> Result<(), String> {
    if let Some(c) = token.chars().find(|c| c.is_control() || invisible(*c)) {
        return Err(format!("{} contains the invisible character U+{:04X}. Type it again", shown(token), c as u32));
    }
    if token.contains(',') {
        return Err(format!("{} contains a comma, which would end the policy. Separate sources with spaces; inside an address write %2C", shown(token)));
    }
    if token.contains(';') {
        return Err(format!("{} contains a semicolon, which would end the directive. Put other directives in the field directives; inside an address write %3B", shown(token)));
    }
    Ok(())
}

pub fn unquote(token: &str) -> &str {
    token.trim_matches(QUOTES)
}

/// Where a keyword, nonce or hash has an effect.
fn works_in(kind: Kind, text: &str, directive: &str) -> bool {
    let script = matches!(directive, "default-src" | "script-src" | "script-src-elem");
    let style = matches!(directive, "default-src" | "style-src" | "style-src-elem");
    let attr = matches!(directive, "script-src-attr" | "style-src-attr");
    match (kind, text) {
        (Kind::None, _) => true,
        (Kind::Nonce, _) => script || style,
        (Kind::Hash, _) | (_, "'unsafe-inline'" | "'unsafe-hashes'" | "'report-sample'") => script || style || attr,
        (_, "'unsafe-eval'" | "'wasm-unsafe-eval'" | "'trusted-types-eval'") => matches!(directive, "default-src" | "script-src"),
        (_, "'unsafe-webtransport-hashes'") => directive == "connect-src",
        (Kind::Keyword, text) if text != "'self'" => script,
        // The rest is about addresses, and code in attributes has none.
        _ => !attr,
    }
}

pub fn fits(source: &str, directive: &str) -> bool {
    works_in(kind_of(source), source, directive)
}

/// Of a source that has already been read.
pub fn kind_of(source: &str) -> Kind {
    match source {
        "'none'" => Kind::None,
        NONCE => Kind::Nonce,
        s if s.starts_with("'sha") => Kind::Hash,
        s if s.starts_with('\'') => Kind::Keyword,
        s if s.ends_with(':') => Kind::Scheme,
        _ => Kind::Host,
    }
}

pub fn read(token: &str, directive: &str, seen: &mut Seen) -> Result<String, String> {
    check_characters(token)?;
    let bare = unquote(token);
    if bare.is_empty() {
        return Err(format!("{} is empty quotes. Write a source such as 'self' or https://cdn.example.com", shown(token)));
    }
    let lower = bare.to_ascii_lowercase();
    let word = lower.replace('_', "-");
    let quotes = bare.len() != token.len();
    // nonce-api.example.com is a host; no nonce or hash has a dot.
    let host_like = !quotes && bare.contains('.') && check_host(&lower).is_ok();
    let source = if KEYWORDS.contains(&word.as_str()) {
        format!("'{word}'")
    } else if !host_like && (lower == "nonce" || lower.starts_with("nonce-")) {
        let given = lower.strip_prefix("nonce-").unwrap_or("");
        seen.fixed_nonce |= !given.is_empty() && given.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/-_=".contains(&b)) && !matches!(given, "random" | "value" | "nonce");
        NONCE.to_string()
    } else if !host_like && ["sha256-", "sha384-", "sha512-", "sha1-", "md5-"].iter().any(|a| lower.starts_with(a)) {
        hash(bare)?
    } else {
        let source = address(bare, quotes, directive, seen)?;
        if quotes {
            seen.unquoted.push(source.clone());
        }
        source
    };
    let kind = kind_of(&source);
    if !works_in(kind, &source, directive) {
        return Err(if directive.ends_with("-attr") {
            format!("{source} has no effect in {directive}, which is only about code in HTML attributes. Use 'none', 'unsafe-inline', or 'unsafe-hashes' with a hash")
        } else {
            format!("{source} has no effect in {directive}. Leave it out there")
        });
    }
    if matches!(kind, Kind::None | Kind::Keyword | Kind::Hash) && !token.eq_ignore_ascii_case(&source) {
        seen.quoted.push(source.clone());
    }
    Ok(source)
}

fn hash(bare: &str) -> Result<String, String> {
    let (algorithm, value) = bare.split_once('-').unwrap_or((bare, ""));
    let algorithm = algorithm.to_ascii_lowercase();
    let (length, padding, hex) = match algorithm.as_str() {
        "sha256" => (44, "=", 64),
        "sha384" => (64, "", 96),
        "sha512" => (88, "==", 128),
        _ => return Err(format!("{} cannot be used. Only sha256, sha384 and sha512 hashes work", shown(bare))),
    };
    if value.len() == hex && value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("{} has the hash as hexadecimal. The policy needs the same hash in base64", shown(bare)));
    }
    let body = value.strip_suffix(padding).unwrap_or("");
    if value.len() != length || !body.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/-_".contains(&b)) {
        let end = if padding.is_empty() { String::new() } else { format!(" and ends in {padding}") };
        return Err(format!(
            "{} is not a complete hash. A {algorithm} hash in base64 has {length} characters{end}. The browser console shows the hash of a script or style that was blocked",
            shown(bare)
        ));
    }
    Ok(format!("'{algorithm}-{value}'"))
}

fn valid_scheme(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
}

fn address(text: &str, quotes: bool, directive: &str, seen: &mut Seen) -> Result<String, String> {
    let what = shown(text);
    let lower = text.to_ascii_lowercase();
    if SCHEMES.contains(&lower.as_str()) {
        return Err(format!("{what} needs a colon: {lower}: allows every address that starts with {lower}:"));
    }
    if NOT_HOSTS.contains(&lower.as_str()) || lower.starts_with("unsafe") {
        return Err(format!("{what} is not a source. Write *, 'self', 'none', 'unsafe-inline', 'unsafe-eval' or an address such as https://cdn.example.com"));
    }
    if text == "*" {
        return Ok(text.to_string());
    }
    if let Some(scheme) = lower.strip_suffix(':') {
        if scheme.contains('.') || scheme == "localhost" || !valid_scheme(scheme) {
            return Err(format!("{what} ends in a colon without a port. Write the port, such as localhost:3000, or leave the colon out"));
        }
        if !SCHEMES.contains(&scheme) {
            seen.schemes.push(lower.clone());
        }
        return Ok(lower);
    }
    if text.starts_with("//") {
        return Err(format!("{what} needs a scheme: write https:{}", text.chars().take(60).collect::<String>()));
    }
    if text.starts_with(['/', '.', '\\']) {
        return Err(format!("{what} is a path without a site. Use 'self' for your own site, or the whole address such as https://example.com/js/"));
    }
    let (scheme, rest) = match text.split_once("://") {
        Some((scheme, rest)) if valid_scheme(scheme) => (Some(scheme.to_ascii_lowercase()), rest),
        Some(_) => return Err(format!("{what} is not a valid address. Is a space missing?")),
        None => (None, text),
    };
    if rest.is_empty() {
        return Err(format!("{what} has no host. Write {lower_scheme}: for every address with this scheme", lower_scheme = scheme.unwrap_or_default()));
    }
    if rest.contains(['?', '#']) {
        return Err(format!("{what}: a source has no ? or # part. Leave it out from there"));
    }
    let (host_port, path) = rest.find('/').and_then(|i| Some((rest.get(..i)?, rest.get(i..)?))).unwrap_or((rest, ""));
    if host_port.contains('@') {
        return Err(format!("{what} contains a user name or @. Leave out everything up to the @"));
    }
    if host_port.contains('[') {
        return Err(format!("{what} is an IPv6 address, which a policy cannot contain. Use a host name"));
    }
    let (host, port) = match host_port.split_once(':') {
        Some((host, port)) => (host.to_ascii_lowercase(), Some(port)),
        None => (host_port.to_ascii_lowercase(), None),
    };
    if let Some(port) = port {
        if SCHEMES.contains(&host.as_str()) && scheme.is_none() {
            return Err(format!("{what} is not a valid address. Write {host}: alone, or {host}:// and a host"));
        }
        if port != "*" && !(port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok_and(|p| p > 0)) {
            return Err(format!("{what} has no valid port after the colon. A port is a number from 1 to 65535, or * for all"));
        }
    }
    check_host(&host).map_err(|e| format!("{what}: {e}"))?;
    let word = !host.contains(['.', '*']) && host != "localhost";
    if word && scheme.is_none() && port.is_none() && path.is_empty() {
        if quotes {
            return Err(format!("{what} is not a keyword of CSP. In quotes only 'self', 'none', 'unsafe-inline', 'unsafe-eval', 'strict-dynamic' and the like, a nonce or a hash"));
        }
        seen.words.push(host.clone());
    }
    let path = read_path(path, &what, seen)?;
    if directive == "frame-ancestors" && path.len() > 1 {
        return Err(format!("{what}: frame-ancestors compares only the site, so a path never matches. Leave out {}", shown(&path)));
    }
    let mut out = scheme.map(|s| s + "://").unwrap_or_default() + &host;
    if let Some(port) = port {
        out = out + ":" + port;
    }
    out.push_str(&path);
    if host.starts_with("*.") {
        seen.subdomains.push(host.clone());
    }
    if host.parse::<std::net::Ipv4Addr>().is_ok_and(|ip| ip != std::net::Ipv4Addr::LOCALHOST) {
        seen.ips.push(host);
    }
    if path.len() > 1 && !path.ends_with('/') && !path.rsplit('/').next().unwrap_or("").contains('.') {
        seen.exact_paths.push(out.clone());
    }
    Ok(out)
}

/// In lower case. The grammar allows letters, digits and hyphens, and * only as the first label.
pub fn check_host(host: &str) -> Result<(), String> {
    if !host.is_ascii() {
        return Err("a policy can only contain ASCII. Write a host name with other letters in its xn-- form (Punycode)".into());
    }
    if host == "*" {
        return Ok(());
    }
    let name = host.strip_prefix("*.").unwrap_or(host);
    if name.contains('*') {
        return Err("* can only stand for the whole first part of a host, such as *.example.com, or for all hosts".into());
    }
    if name.contains('_') {
        return Err("a policy cannot name a host with an underscore. Use a wildcard such as *.example.com".into());
    }
    let labels: Vec<&str> = name.strip_suffix('.').unwrap_or(name).split('.').collect();
    let valid = host.len() <= 255 && labels.iter().all(|l| !l.is_empty() && l.len() <= 63 && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    let number = labels.last().is_some_and(|l| l.bytes().all(|b| b.is_ascii_digit()));
    if !valid || (number && name.parse::<std::net::Ipv4Addr>().is_err()) {
        return Err("this is not a source. Write a host such as cdn.example.com, an address such as https://cdn.example.com, or a scheme such as data:".into());
    }
    Ok(())
}

fn read_path(path: &str, what: &str, seen: &mut Seen) -> Result<String, String> {
    if path.contains('*') {
        return Err(format!("{what}: * has no special meaning in a path. End the path with / for everything below it"));
    }
    if path.starts_with("//") {
        return Err(format!("{what} has two slashes after the host. Leave one out"));
    }
    let mut out = String::with_capacity(path.len());
    let mut encoded = false;
    let mut rest = path.chars();
    while let Some(c) = rest.next() {
        match c {
            '%' if !rest.as_str().bytes().take(2).filter(u8::is_ascii_hexdigit).count().eq(&2) => {
                return Err(format!("{what}: % must be followed by two hexadecimal digits. Write %25 for the character itself"));
            }
            // $ starts a variable in nginx, ' looks like a CSP keyword. Browsers decode both sides.
            '$' | '\'' => {
                out.push_str(&format!("%{:02X}", c as u32));
                encoded = true;
            }
            c if c.is_ascii_alphanumeric() || "/%-._~!&()+=:@".contains(c) => out.push(c),
            c if !c.is_ascii() => {
                let mut buffer = [0; 4];
                for b in c.encode_utf8(&mut buffer).bytes() {
                    out.push_str(&format!("%{b:02X}"));
                }
                encoded = true;
            }
            _ => return Err(format!("{what}: the path contains the character {c}, which is not allowed. Percent-encode it")),
        }
    }
    if encoded {
        seen.encoded.push(out.clone());
    }
    Ok(out)
}

/// An address that reports are sent to.
pub fn report_address(text: &str) -> Result<String, String> {
    check_characters(text)?;
    let text = unquote(text);
    let what = shown(text);
    if let Some(c) = text.chars().find(|c| !(c.is_ascii_alphanumeric() || "/%-._~!&()*+=:@?".contains(*c))) {
        return Err(format!("{what} contains the character {}. Percent-encode it", shown(&c.to_string())));
    }
    if text.starts_with('/') && !text.starts_with("//") {
        return Ok(text.to_string());
    }
    let lower = text.to_ascii_lowercase();
    let Some((secure, rest)) = lower.strip_prefix("https://").map(|r| (true, r)).or_else(|| lower.strip_prefix("http://").map(|r| (false, r))) else {
        return Err(format!("{what} is not a whole address. Write it such as https://example.com/csp-reports, or /csp-reports on your own site"));
    };
    let host_port = rest.split(['/', '?']).next().unwrap_or("");
    let (host, port) = host_port.split_once(':').unwrap_or((host_port, "443"));
    if host.contains('*') || check_host(host).is_err() || !port.parse::<u16>().is_ok_and(|p| p > 0) {
        return Err(format!("{what} has no valid host. Write it such as https://example.com/csp-reports"));
    }
    if !secure && host != "localhost" && host != "127.0.0.1" {
        return Err(format!("{what} must start with https://, or browsers may not send the reports"));
    }
    Ok(text.to_string())
}
