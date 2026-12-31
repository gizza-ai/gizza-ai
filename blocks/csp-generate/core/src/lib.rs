//! Builds a Content-Security-Policy (W3C CSP Level 3) from a preset and sources per directive.
//! Input with two possible meanings is refused, or the reading is named in the notes.

mod notes;
mod source;
#[cfg(test)]
mod tests;

use source::{check_characters, fits, kind_of, report_address, shown, unquote, Kind, Seen};
use std::collections::{BTreeMap, HashSet};

/// Per text field.
pub const MAX_BYTES: usize = 10_000;
/// Name of the endpoint that report_url defines.
pub const ENDPOINT: &str = "csp-endpoint";
/// nginx reads its configuration through a buffer of 4096 bytes, and one text must fit in it.
const NGINX_MAX: usize = 4000;

#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub preset: &'a str,
    pub default_src: &'a str,
    pub script_src: &'a str,
    pub style_src: &'a str,
    pub img_src: &'a str,
    pub font_src: &'a str,
    pub connect_src: &'a str,
    pub frame_src: &'a str,
    pub frame_ancestors: &'a str,
    pub form_action: &'a str,
    pub directives: &'a str,
    pub report_url: &'a str,
    pub report_only: bool,
}

#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Output {
    pub policy: String,
    pub header: String,
    pub report_only_header: String,
    /// Empty without report_url.
    pub reporting_header: String,
    pub nginx: String,
    pub apache: String,
    /// Empty if a meta tag cannot do it.
    pub meta: String,
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Value {
    /// Sources; default-src or another directive is the fallback.
    Fetch,
    /// Sources without a fallback.
    Sources,
    Sandbox,
    Nothing,
    TrustedTypes,
    TrustedTypesFor,
    ReportUri,
    ReportTo,
}

/// In the order of the output.
const DIRECTIVES: [(&str, Value); 25] = [
    ("default-src", Value::Fetch),
    ("script-src", Value::Fetch),
    ("script-src-elem", Value::Fetch),
    ("script-src-attr", Value::Fetch),
    ("style-src", Value::Fetch),
    ("style-src-elem", Value::Fetch),
    ("style-src-attr", Value::Fetch),
    ("img-src", Value::Fetch),
    ("font-src", Value::Fetch),
    ("connect-src", Value::Fetch),
    ("media-src", Value::Fetch),
    ("object-src", Value::Fetch),
    ("child-src", Value::Fetch),
    ("frame-src", Value::Fetch),
    ("worker-src", Value::Fetch),
    ("manifest-src", Value::Fetch),
    ("base-uri", Value::Sources),
    ("form-action", Value::Sources),
    ("frame-ancestors", Value::Sources),
    ("sandbox", Value::Sandbox),
    ("upgrade-insecure-requests", Value::Nothing),
    ("require-trusted-types-for", Value::TrustedTypesFor),
    ("trusted-types", Value::TrustedTypes),
    ("report-uri", Value::ReportUri),
    ("report-to", Value::ReportTo),
];

/// The allowed values of the iframe sandbox attribute in the HTML standard.
const SANDBOX: [&str; 13] = [
    "allow-downloads", "allow-forms", "allow-modals", "allow-orientation-lock", "allow-pointer-lock", "allow-popups", "allow-popups-to-escape-sandbox",
    "allow-presentation", "allow-same-origin", "allow-scripts", "allow-top-navigation", "allow-top-navigation-by-user-activation",
    "allow-top-navigation-to-custom-protocols",
];

/// CSP Level 3, 6.8.3, without the directive itself.
fn fallbacks(directive: &str) -> &'static [&'static str] {
    match directive {
        "script-src-elem" | "script-src-attr" => &["script-src", "default-src"],
        "style-src-elem" | "style-src-attr" => &["style-src", "default-src"],
        "worker-src" => &["child-src", "script-src", "default-src"],
        "frame-src" => &["child-src", "default-src"],
        "img-src" | "font-src" | "connect-src" | "media-src" | "object-src" | "child-src" | "manifest-src" | "script-src" | "style-src" => &["default-src"],
        _ => &[],
    }
}

fn position(name: &str) -> Option<usize> {
    DIRECTIVES.iter().position(|(n, _)| *n == name)
}

/// Directives and their values, in the order of the output.
#[derive(Default, Clone)]
struct Policy(BTreeMap<usize, Vec<String>>);

impl Policy {
    fn get(&self, name: &str) -> Option<&[String]> {
        self.0.get(&position(name)?).map(Vec::as_slice)
    }
    fn set(&mut self, name: &str, value: Vec<String>) {
        if let Some(i) = position(name) {
            self.0.insert(i, value);
        }
    }
    fn iter(&self) -> impl Iterator<Item = (&'static str, &[String])> {
        self.0.iter().map(|(i, v)| (DIRECTIVES[*i].0, v.as_slice()))
    }
    /// The directive that decides, with its value.
    fn effective(&self, name: &'static str) -> Option<(&'static str, &[String])> {
        std::iter::once(&name).chain(fallbacks(name)).find_map(|n| Some((*n, self.get(n)?)))
    }
    /// Without the directives that have no effect in this form of delivery.
    fn text(&self, without: &[&str]) -> String {
        let parts: Vec<String> = self
            .iter()
            .filter(|(name, _)| !without.contains(name))
            .map(|(name, value)| if value.is_empty() { name.to_string() } else { format!("{name} {}", value.join(" ")) })
            .collect();
        parts.join("; ")
    }
}

fn preset(name: &str) -> Result<Policy, String> {
    let lists: &[(&str, &[&str])] = match name.trim() {
        // https://web.dev/articles/strict-csp, "Nonce-based strict CSP".
        "strict" => &[("script-src", &[source::NONCE, "'strict-dynamic'"]), ("object-src", &["'none'"]), ("base-uri", &["'none'"])],
        // The basic policy of the OWASP cheat sheet, and base-uri.
        "self-only" => &[("default-src", &["'self'"]), ("base-uri", &["'self'"]), ("form-action", &["'self'"]), ("frame-ancestors", &["'self'"])],
        "" | "empty" => &[],
        other => return Err(format!("preset: {} is not one of strict, self-only, empty.", shown(other))),
    };
    let mut policy = Policy::default();
    for (name, sources) in lists {
        policy.set(name, sources.iter().map(|s| s.to_string()).collect());
    }
    Ok(policy)
}

fn read_sources(name: &str, tokens: &[&str], seen: &mut Seen) -> Result<Vec<String>, String> {
    let mut known = HashSet::new();
    let mut out = Vec::new();
    for token in tokens {
        let source = source::read(token, name, seen)?;
        if known.insert(source.clone()) {
            out.push(source);
        }
    }
    if out.len() > 1 && out.iter().any(|s| kind_of(s) == Kind::None) {
        return Err("'none' cannot stand next to other sources, browsers would ignore it. Leave out 'none' or the other sources".into());
    }
    Ok(out)
}

fn read_value(name: &str, value: Value, tokens: &[&str], seen: &mut Seen) -> Result<Vec<String>, String> {
    if tokens.is_empty() && !matches!(value, Value::Sandbox | Value::Nothing) {
        return Err("no value. Write what is allowed after the name, or 'none'".into());
    }
    for token in tokens {
        check_characters(token)?;
    }
    match value {
        Value::Fetch | Value::Sources => read_sources(name, tokens, seen),
        Value::Sandbox => tokens
            .iter()
            .map(|t| {
                let flag = unquote(t).to_ascii_lowercase();
                if SANDBOX.contains(&flag.as_str()) {
                    Ok(flag)
                } else {
                    Err(format!("{} is not a sandbox value. Write sandbox alone, or with: {}", shown(t), SANDBOX.join(", ")))
                }
            })
            .collect(),
        Value::Nothing if tokens.is_empty() => Ok(Vec::new()),
        Value::Nothing => Err("this directive has no value. Write only its name".into()),
        Value::TrustedTypesFor => match tokens {
            [one] if unquote(one).eq_ignore_ascii_case("script") => Ok(vec!["'script'".into()]),
            _ => Err("the only possible value is 'script'".into()),
        },
        Value::TrustedTypes => {
            let mut out = Vec::new();
            for token in tokens {
                let bare = unquote(token);
                let lower = bare.to_ascii_lowercase();
                if matches!(lower.as_str(), "none" | "allow-duplicates") {
                    let keyword = format!("'{lower}'");
                    if *token != keyword {
                        seen.quoted.push(keyword.clone());
                    }
                    out.push(keyword);
                } else if bare == "*" || (!bare.is_empty() && bare.bytes().all(|b| b.is_ascii_alphanumeric() || b"-#=_/@.%".contains(&b))) {
                    out.push(bare.to_string());
                } else {
                    return Err(format!("{} is not a policy name. Write names such as dompurify, or 'none', 'allow-duplicates' or *", shown(token)));
                }
            }
            if out.len() > 1 && out.iter().any(|t| t == "'none'") {
                return Err("'none' cannot stand next to other values. Leave out 'none' or the others".into());
            }
            Ok(out)
        }
        Value::ReportUri => tokens.iter().map(|t| report_address(t)).collect(),
        Value::ReportTo => match tokens {
            [one] if unquote(one).bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.*".contains(&b)) && !unquote(one).is_empty() => Ok(vec![unquote(one).to_string()]),
            _ => Err("write the name of one endpoint, such as csp-endpoint. An address goes in the field report_url".into()),
        },
    }
}

/// The directive that a word names, also written IMG_SRC or img-src:.
fn directive_name(word: &str) -> String {
    word.strip_suffix(':').unwrap_or(word).to_ascii_lowercase().replace('_', "-")
}

fn unknown_directive(word: &str, name: &str) -> String {
    match name {
        "block-all-mixed-content" => "block-all-mixed-content is obsolete. Browsers already block or upgrade mixed content. Leave it out, or use upgrade-insecure-requests.".into(),
        "prefetch-src" | "navigate-to" | "plugin-types" | "referrer" | "reflected-xss" | "require-sri-for" | "disown-opener" => format!("{name} was removed from the standard and browsers ignore it. Leave it out."),
        "x-frame-options" => "X-Frame-Options is a separate header. In a policy, use frame-ancestors.".into(),
        _ => {
            let names: Vec<&str> = DIRECTIVES.iter().map(|(n, _)| *n).collect();
            format!("{} is not a directive. Each line starts with one, followed by its sources, such as media-src https://media.example.com. Known: {}.", shown(word), names.join(", "))
        }
    }
}

/// Lines or parts between semicolons, also a whole header.
fn read_directives(text: &str, given: &mut Vec<(&'static str, Vec<String>)>, seen: &mut Seen) -> Result<(), String> {
    for part in text.split([';', '\n', '\r']) {
        let mut tokens: Vec<&str> = part.split_whitespace().collect();
        if tokens.first().is_some_and(|t| matches!(directive_name(t).as_str(), "content-security-policy" | "content-security-policy-report-only")) {
            tokens.remove(0);
        }
        let Some(word) = tokens.first() else { continue };
        let name = directive_name(word);
        let Some((name, value)) = DIRECTIVES.iter().find(|(n, _)| *n == name) else {
            return Err(format!("directives: {}", unknown_directive(word, &name)));
        };
        if given.iter().any(|(n, _)| n == name) {
            return Err(format!("{name} is given twice, and browsers use only the first. Put all its sources in one place."));
        }
        let list = read_value(name, *value, tokens.get(1..).unwrap_or(&[]), seen).map_err(|e| format!("directives, {name}: {e}."))?;
        given.push((name, list));
    }
    Ok(())
}

/// The sources of the preset that also count for this directive: its own, or those of its fallback.
fn from_preset(preset: &Policy, name: &'static str) -> Vec<String> {
    let list = preset.effective(name).map(|(_, list)| list).unwrap_or(&[]);
    list.iter().filter(|s| kind_of(s) != Kind::None && fits(s, name)).cloned().collect()
}

fn attribute(text: &str) -> String {
    text.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
}

pub fn generate(input: &Input) -> Result<Output, String> {
    let fields = [
        ("default_src", "default-src", input.default_src),
        ("script_src", "script-src", input.script_src),
        ("style_src", "style-src", input.style_src),
        ("img_src", "img-src", input.img_src),
        ("font_src", "font-src", input.font_src),
        ("connect_src", "connect-src", input.connect_src),
        ("frame_src", "frame-src", input.frame_src),
        ("frame_ancestors", "frame-ancestors", input.frame_ancestors),
        ("form_action", "form-action", input.form_action),
        ("directives", "", input.directives),
        ("report_url", "", input.report_url),
    ];
    for (field, _, text) in fields {
        if text.len() > MAX_BYTES {
            return Err(format!("{field}: {} bytes is too long. At most {MAX_BYTES} bytes.", text.len()));
        }
    }
    let start = preset(input.preset)?;
    let mut seen = Seen::default();
    let mut given: Vec<(&'static str, Vec<String>)> = Vec::new();
    for (field, name, text) in fields.into_iter().filter(|(_, name, _)| !name.is_empty()) {
        let mut tokens: Vec<&str> = text.split_whitespace().collect();
        if let Some(first) = tokens.first().map(|t| directive_name(t)) {
            if first == name {
                tokens.remove(0);
                if tokens.is_empty() {
                    return Err(format!("{field}: write the sources, such as 'self' https://cdn.example.com, not the name of the directive."));
                }
            } else if position(&first).is_some() {
                return Err(format!("{field}: takes only the sources of {name}. Put {first} in its own field or in directives."));
            }
        }
        if !tokens.is_empty() {
            given.push((name, read_sources(name, &tokens, &mut seen).map_err(|e| format!("{field}: {e}."))?));
        }
    }
    read_directives(input.directives, &mut given, &mut seen)?;

    let mut policy = start.clone();
    let mut kept: Vec<(&'static str, Vec<String>)> = Vec::new();
    for (name, list) in given {
        let mut all = if list.iter().any(|s| kind_of(s) == Kind::None) { Vec::new() } else { from_preset(&start, name) };
        let added: Vec<String> = all.iter().filter(|s| !list.contains(s)).cloned().collect();
        if !added.is_empty() {
            kept.push((name, added));
        }
        let own: Vec<String> = list.into_iter().filter(|s| !all.contains(s)).collect();
        all.extend(own);
        policy.set(name, all);
    }

    let mut endpoint = None;
    let report_url: Vec<&str> = input.report_url.split_whitespace().collect();
    match report_url[..] {
        [] => {}
        [url] => {
            if policy.get("report-uri").is_some() || policy.get("report-to").is_some() {
                return Err("report_url already writes report-uri and report-to. Leave them out of directives, or leave report_url empty.".into());
            }
            let url = report_address(url).map_err(|e| format!("report_url: {e}."))?;
            policy.set("report-uri", vec![url.clone()]);
            policy.set("report-to", vec![ENDPOINT.into()]);
            endpoint = Some(url);
        }
        _ => return Err("report_url: write one address, such as https://example.com/csp-reports.".into()),
    }
    if policy.iter().all(|(name, _)| matches!(name, "report-uri" | "report-to")) {
        return Err("The policy is empty. Choose the preset strict or self-only, or fill in at least one directive, such as default_src: 'self'.".into());
    }

    let text = policy.text(&[]);
    let monitored = policy.text(&notes::NOT_REPORT_ONLY);
    let in_meta = policy.text(&notes::NOT_META);
    if input.report_only && monitored.is_empty() {
        return Err("report_only: browsers ignore sandbox and upgrade-insecure-requests in a report-only policy, so nothing is left. Add another directive or turn report_only off.".into());
    }
    let name = if input.report_only { "Content-Security-Policy-Report-Only" } else { "Content-Security-Policy" };
    let sent = if input.report_only { &monitored } else { &text };
    let mut nginx = format!("add_header {name} \"{sent}\" always;");
    // Apache reads % as the start of a format, so it is doubled.
    let mut apache = format!("Header always set {name} \"{}\"", sent.replace('%', "%%"));
    let mut reporting_header = String::new();
    if let Some(url) = &endpoint {
        reporting_header = format!("Reporting-Endpoints: {ENDPOINT}=\"{url}\"");
        nginx.push_str(&format!("\nadd_header Reporting-Endpoints '{ENDPOINT}=\"{url}\"' always;"));
        apache.push_str(&format!("\nHeader always set Reporting-Endpoints \"{ENDPOINT}=\\\"{}\\\"\"", url.replace('%', "%%")));
    }
    let meta = if input.report_only || in_meta.is_empty() { String::new() } else { format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{}\">", attribute(&in_meta)) };
    let notes = notes::write(&notes::Facts { input, policy: &policy, seen, kept, text: &text, monitored: &monitored, in_meta: &in_meta });
    Ok(Output {
        header: format!("Content-Security-Policy: {text}"),
        report_only_header: if monitored.is_empty() { String::new() } else { format!("Content-Security-Policy-Report-Only: {monitored}") },
        policy: text,
        reporting_header,
        nginx,
        apache,
        meta,
        notes,
    })
}
