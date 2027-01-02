//! Builds an .htaccess for Apache 2.4 from options.
//! Input with two possible meanings is refused, or the reading is named in the notes.

mod access;
mod redirect;
#[cfg(test)]
mod tests;
mod text;

use access::{read_auth, read_ips, Access, ErrorPages, IpSeen};
use text::{check_host, encode, is_file, local_path, no_invisible, shown, split_url};

/// Per text field.
pub const MAX_BYTES: usize = 50_000;
pub const MAX_REDIRECTS: usize = 500;
/// Per list of IP addresses.
pub const MAX_IPS: usize = 500;
pub const MAX_ERROR_LINES: usize = 50;
/// One path or address, after encoding.
pub const MAX_ADDRESS: usize = 2000;
/// Characters of auth_name.
pub const MAX_REALM: usize = 100;

#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub force_https: bool,
    pub behind_proxy: bool,
    pub host: &'a str,
    pub domain: &'a str,
    pub redirects: &'a str,
    pub redirect_code: &'a str,
    pub error_pages: &'a str,
    pub spa_fallback: &'a str,
    pub cache_media: &'a str,
    pub cache_code: &'a str,
    pub compress: bool,
    pub block_ips: &'a str,
    pub allow_ips: &'a str,
    pub auth_file: &'a str,
    pub auth_name: &'a str,
    pub hide_listings: bool,
}

#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Htaccess {
    pub htaccess: String,
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Host {
    Keep,
    Www,
    NonWww,
}

const TIMES: [(&str, &str); 6] = [("1-hour", "1 hour"), ("1-day", "1 day"), ("1-week", "1 week"), ("1-month", "1 month"), ("6-months", "6 months"), ("1-year", "1 year")];

fn time(text: &str, name: &str) -> Result<Option<&'static str>, String> {
    let text = text.trim();
    if text.is_empty() || text == "off" {
        return Ok(None);
    }
    let found = TIMES.iter().find(|(value, _)| *value == text).map(|(_, words)| *words);
    found.map(Some).ok_or_else(|| format!("{name}: {} is not one of off, 1-hour, 1-day, 1-week, 1-month, 6-months, 1-year.", shown(text)))
}

/// The domain without www.
fn read_domain(text: &str) -> Result<String, String> {
    let text = text.trim();
    no_invisible(text, "domain")?;
    let host = match split_url(text) {
        Some(url) => {
            let url = url.map_err(|e| format!("domain: {e}."))?;
            if !matches!(url.rest, "" | "/") {
                return Err(format!("domain: write only the domain, such as example.com, without the path in {}.", shown(text)));
            }
            url.host
        }
        None => text.to_ascii_lowercase(),
    };
    let name = host.strip_prefix("www.").unwrap_or(&host);
    check_host(name).map_err(|e| format!("domain: {e}. Write it such as example.com."))?;
    if !name.contains('.') || name.parse::<std::net::Ipv4Addr>().is_ok() {
        return Err(format!("domain: {} is not a full domain name such as example.com.", shown(text)));
    }
    Ok(name.to_string())
}

fn read_spa(text: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(String::new());
    }
    no_invisible(text, "spa_fallback")?;
    let mut slashed = Vec::new();
    let path = if text.contains("://") { Err(format!("{} must be a file on this site", shown(text))) } else { local_path(text, &mut slashed) }
        .and_then(|p| if !is_file(&p) || p.contains(['?', '#', '*', '{', '}', '<', '>']) { Err(format!("{} is not the path of a file", shown(text))) } else { encode(&p) })
        .map_err(|e| format!("spa_fallback: {e}. Write the page that starts your app, such as /index.html."))?;
    if path.len() > MAX_ADDRESS {
        return Err(format!("spa_fallback: at most {MAX_ADDRESS} bytes."));
    }
    if !slashed.is_empty() {
        notes.push(format!("spa_fallback was read as {path}, from the root of the site."));
    }
    notes.push(format!("{path} must exist, or missing pages end in error 500. It answers for every missing address with status 200, also for missing images and scripts."));
    Ok(path)
}

/// The rules for HTTPS and www, in one redirect where possible.
fn canonical(https: bool, proxy: bool, host: Host, domain: &str, guard: bool, out: &mut String) {
    const CATCH_HOST: &str = "RewriteCond \"%{HTTP_HOST}\" \"^([^:]+)\"\n";
    let insecure = if proxy { "RewriteCond \"%{HTTP:X-Forwarded-Proto}\" =http [NC]\n" } else { "RewriteCond \"%{HTTPS}\" !=on\n" };
    let or_insecure = if proxy { "RewriteCond \"%{HTTP:X-Forwarded-Proto}\" =http [NC,OR]\n" } else { "RewriteCond \"%{HTTPS}\" !=on [OR]\n" };
    let guard = if guard { "RewriteCond \"%{ENV:REDIRECT_STATUS}\" \"^$\"\n" } else { "" };
    let www = if host == Host::Www { "www." } else { "" };
    let regex = text::escape_regex(domain);
    if host != Host::Keep {
        let wrong = match (host, domain.is_empty()) {
            (Host::Www, true) => "RewriteCond \"%{HTTP_HOST}\" \"!^www\\.\" [NC]\n".to_string(),
            (_, true) => "RewriteCond \"%{HTTP_HOST}\" \"^www\\.\" [NC]\n".to_string(),
            (Host::Www, false) => format!("RewriteCond \"%{{HTTP_HOST}}\" \"^{regex}(?::[0-9]+)?$\" [NC]\n"),
            (_, false) => format!("RewriteCond \"%{{HTTP_HOST}}\" \"^www\\.{regex}(?::[0-9]+)?$\" [NC]\n"),
        };
        let (name, to) = if domain.is_empty() { ("([^:]+)".to_string(), "%1".to_string()) } else { (format!("{regex}(?::[0-9]+)?$"), domain.to_string()) };
        out.push_str(guard);
        if https {
            out.push_str(or_insecure);
            out.push_str(&wrong);
            out.push_str(&format!("RewriteCond \"%{{HTTP_HOST}}\" \"^(?:www\\.)?{name}\" [NC]\n"));
            out.push_str(&format!("RewriteRule \"^\" \"https://{www}{to}%{{REQUEST_URI}}\" [R=CODE,L]\n"));
        } else {
            let scheme = if proxy { "%{HTTP:X-Forwarded-Proto}" } else { "%{REQUEST_SCHEME}" };
            out.push_str(&wrong);
            out.push_str(&format!("RewriteCond \"{scheme}://%{{HTTP_HOST}}\" \"^(https?://)(?:www\\.)?(.+)$\" [NC]\n"));
            out.push_str(&format!("RewriteRule \"^\" \"%1{www}%2%{{REQUEST_URI}}\" [R=CODE,L]\n"));
        }
    }
    // Without a domain the rule above already covers every host.
    if https && (host == Host::Keep || !domain.is_empty()) {
        out.push_str(guard);
        out.push_str(insecure);
        out.push_str(CATCH_HOST);
        out.push_str("RewriteRule \"^\" \"https://%1%{REQUEST_URI}\" [R=CODE,L]\n");
    }
}

fn section(out: &mut String, title: &str, body: &str) {
    if !body.is_empty() {
        out.push_str(&format!("\n# {title}\n{body}"));
    }
}

fn expires(media: Option<&str>, code: Option<&str>) -> String {
    let mut lines = vec!["text/html \"access plus 0 seconds\"".to_string()];
    if let Some(t) = media {
        for kind in ["image/*", "font/*", "audio/*", "video/*", "application/vnd.ms-fontobject", "application/font-woff"] {
            lines.push(format!("{kind} \"access plus {t}\""));
        }
    }
    if let Some(t) = code {
        for kind in ["text/css", "text/javascript", "application/javascript"] {
            lines.push(format!("{kind} \"access plus {t}\""));
        }
    }
    let lines: String = lines.iter().map(|l| format!("    ExpiresByType {l}\n")).collect();
    format!("<IfModule mod_expires.c>\n    ExpiresActive On\n{lines}</IfModule>\n")
}

pub fn generate(input: &Input) -> Result<Htaccess, String> {
    let mut notes = Vec::new();
    let host = match input.host.trim() {
        "" | "keep" => Host::Keep,
        "www" => Host::Www,
        "non-www" => Host::NonWww,
        other => return Err(format!("host: {} is not one of keep, www, non-www. Write a domain name in domain.", shown(other))),
    };
    let code: u16 = match input.redirect_code.trim() {
        "" | "301" => 301,
        "302" => 302,
        other => return Err(format!("redirect_code: {} is not 301 (permanent) or 302 (temporary).", shown(other))),
    };
    let domain = if input.domain.trim().is_empty() { String::new() } else { read_domain(input.domain)? };
    let (media, scripts) = (time(input.cache_media, "cache_media")?, time(input.cache_code, "cache_code")?);

    let mut seen = redirect::Seen::default();
    let redirects = redirect::read(input.redirects, code, &mut seen)?;
    let mut own_hosts = seen.hosts.clone();
    if !domain.is_empty() {
        own_hosts.extend([domain.clone(), format!("www.{domain}")]);
    }

    let canonical_used = input.force_https || host != Host::Keep;
    if (canonical_used && code == 301) || redirect::has_code(&redirects, 301) {
        notes.push("Browsers remember a 301 for a long time, even after you remove it. Test with 302 first (redirect_code), then change to 301.".into());
    }
    if input.force_https {
        notes.push(if input.behind_proxy {
            "HTTPS is forced only if the proxy sends X-Forwarded-Proto: http. If it does not send this header, nothing is redirected. Visitors can fake it if they can reach the server without the proxy.".to_string()
        } else {
            "If a proxy, load balancer or CDN such as Cloudflare handles HTTPS and talks to this server over http, this goes in circles. Then also turn on the option for a proxy (behind_proxy). HTTPS must already work on the server.".to_string()
        });
    }
    if host != Host::Keep && domain.is_empty() {
        notes.push(if host == Host::Www {
            "www. is added to every host name that this file serves, also to subdomains such as shop.example.com. Enter your domain to limit it. The www name must exist in your DNS and certificate.".to_string()
        } else {
            "www. is removed from every host name that this file serves. The name without www must exist in your DNS and certificate.".to_string()
        });
    }
    if host != Host::Keep && input.behind_proxy && !input.force_https {
        notes.push("Behind a proxy the www redirect needs the header X-Forwarded-Proto to know whether the visitor uses http or https. Without it nothing is redirected.".into());
    }
    if !domain.is_empty() && host == Host::Keep && redirects.is_empty() {
        notes.push("domain changes nothing here: it is used with host www or non-www, and to find redirects that go in circles.".into());
    }
    redirect::check(&redirects, &own_hosts, &seen, &mut notes)?;

    let mut ip_seen = IpSeen::default();
    let access = Access {
        block: read_ips(input.block_ips, "block_ips", &mut ip_seen)?,
        allow: read_ips(input.allow_ips, "allow_ips", &mut ip_seen)?,
        auth: read_auth(input.auth_file, input.auth_name, &mut notes)?,
    };
    access.check(&ip_seen, input.force_https, input.behind_proxy, &mut notes)?;
    let spa = read_spa(input.spa_fallback, &mut notes)?;
    let errors = ErrorPages::read(input.error_pages)?;
    errors.check(&access, &spa, |page| redirect::covers(&redirects, page), &mut notes);
    if !spa.is_empty() && redirect::covers(&redirects, &spa) && !spa.contains("index.") {
        notes.push(format!("Your redirects also cover {spa}, so the app does not start for missing addresses."));
    }
    if scripts.is_some_and(|t| t.contains("month") || t.contains("year")) {
        notes.push("Browsers keep CSS and JavaScript for a long time. Change the file name or add a version, such as style.css?v=2, when you change a file, or visitors see the old one.".into());
    }

    // The addresses of redirects count from the root; the other rules work in any folder.
    let place = if canonical_used || !redirects.is_empty() || !spa.is_empty() { "the root folder of the website" } else { "the folder that it is for" };
    let mut out = format!("# For Apache 2.4 (not 2.2). Save as .htaccess in {place}.\n");
    let header = out.len();
    if input.hide_listings {
        section(&mut out, "No lists of files for folders without an index page", "Options -Indexes\n");
    }
    let mut body = String::new();
    access.write(&mut body);
    section(&mut out, "Who can get in", &body);
    body.clear();
    errors.write(&access, &mut body);
    section(&mut out, "Error pages", &body);

    let (rewrite, alias) = redirect::write(&redirects);
    body.clear();
    canonical(input.force_https, input.behind_proxy, host, &domain, errors.shown_without_access(&access), &mut body);
    let body = body.replace("CODE", &code.to_string());
    if !body.is_empty() || !rewrite.is_empty() {
        out.push_str("\nRewriteEngine On\n");
    }
    let title = match (input.force_https, host) {
        (true, Host::Keep) => "HTTPS",
        (true, Host::Www) => "HTTPS and www",
        (true, Host::NonWww) => "HTTPS and no www",
        (false, Host::Www) => "www",
        (false, _) => "No www",
    };
    section(&mut out, title, &body);
    section(&mut out, "Redirects that depend on the query or the index file, or need exact encoding", &rewrite);
    section(&mut out, "Redirects", &alias);
    if !spa.is_empty() {
        section(&mut out, "Missing pages are handled by the app", &format!("FallbackResource \"{spa}\"\n"));
    }
    if media.is_some() || scripts.is_some() {
        section(&mut out, "Browser caching", &expires(media, scripts));
    }
    if input.compress {
        const TYPES: &str = "text/html text/plain text/xml text/css text/javascript application/javascript application/json application/xml image/svg+xml";
        section(&mut out, "Compression", &format!("<IfModule mod_deflate.c>\n    <IfModule mod_filter.c>\n        AddOutputFilterByType DEFLATE {TYPES}\n    </IfModule>\n</IfModule>\n"));
    }
    if out.len() == header {
        notes.push("No option is turned on, so this file does nothing yet.".into());
    }
    Ok(Htaccess { htaccess: out, notes })
}
