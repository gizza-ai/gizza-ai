//! What the user should know about the finished policy.

use crate::source::{kind_of, Kind, Seen, NONCE};
use crate::{Input, Policy, NGINX_MAX};
use std::collections::HashSet;

/// Ignored in a Report-Only header: CSP Level 3, 6.3.2, and Upgrade Insecure Requests, 3.
pub const NOT_REPORT_ONLY: [&str; 2] = ["sandbox", "upgrade-insecure-requests"];
/// The HTML standard removes these from a policy in a meta tag.
pub const NOT_META: [&str; 3] = ["frame-ancestors", "sandbox", "report-uri"];

pub struct Facts<'a> {
    pub input: &'a Input<'a>,
    pub policy: &'a Policy,
    pub seen: Seen,
    /// What the preset added to a directive that the user gave.
    pub kept: Vec<(&'static str, Vec<String>)>,
    pub text: &'a str,
    pub monitored: &'a str,
    pub in_meta: &'a str,
}

fn join(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

fn shorten(text: &str) -> String {
    match text.char_indices().nth(80) {
        Some((i, _)) => format!("{}...", text.get(..i).unwrap_or("")),
        None => text.to_string(),
    }
}

/// The first few, without repetition.
fn some(items: &[String]) -> String {
    let mut known = HashSet::new();
    let unique: Vec<&String> = items.iter().filter(|i| known.insert(*i)).collect();
    let mut out: Vec<String> = unique.iter().take(4).map(|i| i.to_string()).collect();
    if unique.len() > 4 {
        out.push(format!("{} more", unique.len() - 4));
    }
    join(&out)
}

fn is_wide(source: &str) -> bool {
    let rest = source.strip_prefix("https:").or_else(|| source.strip_prefix("http:")).or_else(|| source.strip_prefix("wss:")).or_else(|| source.strip_prefix("ws:"));
    let host = rest.unwrap_or(source);
    let host = host.strip_prefix("//").unwrap_or(host);
    (rest.is_some() && host.is_empty()) || host == "*" || host.starts_with("*:") || host.starts_with("*/")
}

pub fn write(f: &Facts) -> Vec<String> {
    let mut out = Vec::new();
    let policy = f.policy;
    let has = |list: &[String], s: &str| list.iter().any(|x| x == s);
    let trusted = |list: &[String]| list.iter().any(|s| matches!(kind_of(s), Kind::Nonce | Kind::Hash));
    // The directives that decide about scripts and about styles.
    let deciding = |names: [&'static str; 2]| -> Vec<&'static str> {
        let mut d: Vec<&str> = names.iter().filter_map(|n| policy.effective(n).map(|(name, _)| name)).collect();
        d.dedup();
        d
    };
    let scripts = deciding(["script-src-elem", "script-src-attr"]);
    let styles = deciding(["style-src-elem", "style-src-attr"]);

    // The nonce
    let with_nonce: Vec<String> = policy.iter().filter(|(_, v)| has(v, NONCE)).map(|(n, _)| n.to_string()).collect();
    if !with_nonce.is_empty() {
        out.push("Replace {RANDOM} with a new random value for every response: at least 16 bytes from a secure random generator, in base64. Put the same value in the nonce attribute of your script or style tags. Until then browsers ignore this source and block what depends on it.".into());
        out.push("The nginx and Apache lines and the meta tag also contain {RANDOM}. A fixed text there would give no protection, so let your application send the header if you can. In nginx, the variable $request_id (random for each request) can take its place if your pages get the same value.".into());
    }
    if f.seen.fixed_nonce {
        out.push("The nonce that you entered was replaced by {RANDOM}, because a nonce that stays the same can be copied by an attacker.".into());
    }

    // How the input was read
    let s = &f.seen;
    for (items, note) in [
        (&s.quoted, "Read as keywords or hashes of CSP, so written in single quotes: LIST."),
        (&s.unquoted, "Addresses, schemes and * must not have quotes, so they were removed: LIST."),
        (&s.words, "Read as host names, because they are no keywords: LIST. Check that this is meant."),
        (&s.schemes, "Read as schemes, because of the colon at the end: LIST."),
        (&s.encoded, "Some characters in paths were percent-encoded, which browsers treat as the same: LIST."),
        (&s.subdomains, "A wildcard covers all subdomains but not the domain itself: LIST. Add the domain without *. if you need it too."),
        (&s.exact_paths, "A path without / at the end allows only exactly this address: LIST. End it with / to allow everything below it."),
        (&s.ips, "The CSP standard does not promise that IP addresses other than 127.0.0.1 work: LIST. Use a host name."),
    ] {
        if !items.is_empty() {
            let short: Vec<String> = items.iter().map(String::as_str).map(shorten).collect();
            out.push(note.replace("LIST", &some(&short)));
        }
    }
    if !f.kept.is_empty() {
        let kept: Vec<String> = f.kept.iter().map(|(name, list)| format!("{name} ({})", list.join(" "))).collect();
        out.push(format!("Your sources were added to those of the preset {}, which stay in: {}. For only your own sources use the preset empty.", f.input.preset.trim(), some(&kept)));
    }

    // Weak spots
    let mut open = Vec::new();
    let mut ignored = Vec::new();
    let mut open_until_replaced = false;
    for name in &scripts {
        let list = policy.get(name).unwrap_or(&[]);
        let dynamic = has(list, "'strict-dynamic'");
        if has(list, "'unsafe-inline'") {
            if dynamic || trusted(list) {
                ignored.push(name.to_string());
                open_until_replaced |= !dynamic && has(list, NONCE) && !list.iter().any(|s| kind_of(s) == Kind::Hash);
            } else {
                open.push(name.to_string());
            }
        }
        if has(list, "data:") && !dynamic {
            out.push(format!("Warning: data: in {name} lets an attacker run a script that is written into the address. Leave it out."));
        }
        if has(list, "'unsafe-eval'") {
            out.push(format!("Warning: 'unsafe-eval' in {name} allows eval() and similar. Leave it out if your scripts work without it; WebAssembly needs only 'wasm-unsafe-eval'."));
        }
        if dynamic {
            if !trusted(list) {
                out.push(format!("Warning: 'strict-dynamic' in {name} without a nonce or hash blocks every script. Add 'nonce-{{RANDOM}}' or a hash."));
            } else if list.iter().any(|s| matches!(kind_of(s), Kind::Host | Kind::Scheme) || s == "'self'") {
                out.push(format!("Because of 'strict-dynamic', current browsers ignore addresses, schemes and 'self' for scripts in {name}. Scripts from there also need the nonce or a hash."));
            }
        }
    }
    if !open.is_empty() {
        out.push(format!("Warning: 'unsafe-inline' in {} lets every inline script run, also one that an attacker injects. That removes most of the protection. Use a nonce or hashes.", join(&open)));
    }
    let open_styles: Vec<String> = styles
        .iter()
        .filter(|name| !scripts.contains(name))
        .filter(|name| policy.get(name).is_some_and(|l| has(l, "'unsafe-inline'")))
        .filter(|name| {
            let blocked = policy.get(name).is_some_and(trusted);
            if blocked {
                ignored.push(name.to_string());
            }
            !blocked
        })
        .map(|name| name.to_string())
        .collect();
    if !open_styles.is_empty() {
        out.push(format!("Warning: 'unsafe-inline' in {} allows every inline style. That is a smaller risk than inline scripts, but injected styles can change the page and leak data.", join(&open_styles)));
    }
    if !ignored.is_empty() {
        out.push(format!("Current browsers ignore 'unsafe-inline' in {} because of the nonce, hash or 'strict-dynamic' next to it. It only helps very old browsers.", join(&ignored)));
    }
    if open_until_replaced {
        out.push("Warning: as long as {RANDOM} is not replaced, 'unsafe-inline' next to it does count and allows all inline scripts.".into());
    }
    let wide: Vec<String> = policy
        .iter()
        .filter_map(|(name, list)| {
            let ignored = scripts.contains(&name) && has(list, "'strict-dynamic'");
            let found = list.iter().find(|s| is_wide(s) && !ignored)?;
            Some(format!("{name} ({})", shorten(found)))
        })
        .collect();
    if !wide.is_empty() {
        out.push(format!("Warning: these allow every site: {}. Name the sites that you use instead.", join(&wide)));
    }
    let star: Vec<String> = policy.iter().filter(|(n, l)| *n != "frame-ancestors" && has(l, "*") && !has(l, "data:")).map(|(n, _)| n.to_string()).collect();
    if !star.is_empty() {
        out.push(format!("* covers http and https addresses, not data: or blob: ({}). Add those by name if you need them.", join(&star)));
    }

    // Fallbacks
    let mut lost = Vec::new();
    for (name, list) in policy.iter() {
        let Some((from, base)) = crate::fallbacks(name).iter().find_map(|n| Some((*n, policy.get(n)?))) else { continue };
        if name.ends_with("-attr") || list.iter().any(|s| kind_of(s) == Kind::None || is_wide(s)) {
            continue;
        }
        let own: HashSet<&String> = list.iter().collect();
        let missing: Vec<String> = base.iter().filter(|s| (matches!(kind_of(s), Kind::Host | Kind::Scheme) || *s == "'self'") && !own.contains(s)).map(|s| shorten(s)).collect();
        if !missing.is_empty() {
            lost.push(format!("{name} (without {} of {from})", some(&missing)));
        }
    }
    if !lost.is_empty() {
        out.push(format!("A directive replaces its fallback and does not add to it: {}. Repeat these sources if they should be allowed there too.", some(&lost)));
    }
    if scripts.is_empty() {
        out.push("This policy does not limit scripts, so it does not protect against injected ones. Add script-src or default-src for that.".into());
    } else if policy.effective("object-src").is_none() {
        out.push("Nothing limits plugins and embedded objects. Add object-src 'none'.".into());
    }
    let missing: Vec<String> = [
        ("base-uri", "base-uri (injected base tags)"),
        ("form-action", "form-action (where forms may send data)"),
        ("frame-ancestors", "frame-ancestors (which sites may embed the page)"),
    ]
    .iter()
    .filter(|(name, _)| policy.get(name).is_none())
    .map(|(_, text)| text.to_string())
    .collect();
    if !missing.is_empty() {
        out.push(format!("Not in the policy, and default-src does not cover it: {}. 'self' or 'none' fits most sites.", join(&missing)));
    }
    if policy.get("sandbox").is_some_and(|l| !has(l, "allow-scripts")) {
        out.push("sandbox without allow-scripts turns off all scripts of the page.".into());
    }

    // Reports and delivery
    if policy.get("report-to").is_some() && f.input.report_url.trim().is_empty() {
        out.push("report-to needs a second header, Reporting-Endpoints, that defines the name. The field report_url writes both.".into());
    }
    let dropped = |names: &[&str]| -> Vec<String> { names.iter().filter(|n| policy.get(n).is_some()).map(|n| n.to_string()).collect() };
    let gone = dropped(&NOT_REPORT_ONLY);
    if f.monitored.is_empty() {
        out.push(format!("There is no Report-Only header, because browsers ignore {} there.", join(&gone)));
    } else if !gone.is_empty() {
        out.push(format!("The Report-Only header is without {}, which browsers ignore there.", join(&gone)));
    }
    let gone = dropped(&NOT_META);
    if f.input.report_only {
        out.push("There is no meta tag, because a meta tag cannot be report-only.".into());
        if policy.get("report-uri").is_none() && policy.get("report-to").is_none() {
            out.push("Without report_url, you see violations only in the console of your own browser.".into());
        }
    } else if f.in_meta.is_empty() {
        out.push(format!("There is no meta tag, because browsers ignore {} there. Send the header.", join(&gone)));
    } else if !gone.is_empty() {
        out.push(format!("The meta tag is without {}, which browsers ignore there. Send the header if you need it.", join(&gone)));
    }
    if f.text.len() > NGINX_MAX {
        out.push(format!("The policy is {} bytes long. nginx refuses a configuration text of more than about 4,000 bytes, and some proxies refuse large headers. Use wildcards or fewer sources.", f.text.len()));
    }
    out
}
