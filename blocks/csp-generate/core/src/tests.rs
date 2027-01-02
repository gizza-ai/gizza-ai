use super::*;

const NONE: Input = Input {
    preset: "", default_src: "", script_src: "", style_src: "", img_src: "", font_src: "", connect_src: "", frame_src: "", frame_ancestors: "",
    form_action: "", directives: "", report_url: "", report_only: false,
};

fn ok(input: Input) -> Output {
    generate(&input).unwrap()
}
fn script(text: &str) -> Result<Output, String> {
    generate(&Input { script_src: text, ..NONE })
}
fn img(text: &str) -> Result<Output, String> {
    generate(&Input { img_src: text, ..NONE })
}
fn other(text: &str) -> Result<Output, String> {
    generate(&Input { directives: text, ..NONE })
}
/// The policy and a note that must be there.
fn read(result: Result<Output, String>, policy: &str, note: &str) {
    let r = result.unwrap();
    assert_eq!(r.policy, policy);
    assert!(r.notes.iter().any(|n| n.contains(note)), "no {note:?} in {:#?}", r.notes);
}
fn fails(result: Result<Output, String>, message: &str) {
    let error = result.unwrap_err();
    assert!(error.contains(message), "{error}");
}
fn quiet(r: &Output, word: &str) {
    assert!(!r.notes.iter().any(|n| n.contains(word)), "{word:?} in {:#?}", r.notes);
}

// ---- Expected values from outside this code ----

/// https://web.dev/articles/strict-csp, "Nonce-based strict CSP" and Step 4, "Add fallbacks to support old browser versions".
#[test]
fn web_dev_strict() {
    let strict = Input { preset: "strict", ..NONE };
    assert_eq!(ok(strict).policy, "script-src 'nonce-{RANDOM}' 'strict-dynamic'; object-src 'none'; base-uri 'none'");
    let r = ok(Input { script_src: "https: 'unsafe-inline'", ..strict });
    assert_eq!(r.policy, "script-src 'nonce-{RANDOM}' 'strict-dynamic' https: 'unsafe-inline'; object-src 'none'; base-uri 'none'");
    // "Any browser that supports strict-dynamic knows to ignore them."
    quiet(&r, "Warning");
    assert!(r.notes.iter().any(|n| n.starts_with("Current browsers ignore 'unsafe-inline' in script-src")));
}

/// OWASP Content Security Policy Cheat Sheet, "Basic non-Strict CSP Policy":
/// default-src 'self'; frame-ancestors 'self'; form-action 'self'; the second also with 'none' and single directives.
#[test]
fn owasp_basic() {
    let r = ok(Input { default_src: "'self'", frame_ancestors: "'self'", form_action: "'self'", ..NONE });
    assert_eq!(r.policy, "default-src 'self'; form-action 'self'; frame-ancestors 'self'");
    assert_eq!(ok(Input { preset: "self-only", ..NONE }).policy, "default-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'");
    let tight = other("default-src 'none'; script-src 'self'; connect-src 'self'; img-src 'self'; style-src 'self'; frame-ancestors 'self'; form-action 'self';").unwrap();
    assert_eq!(tight.policy, "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; form-action 'self'; frame-ancestors 'self'");
}

/// HTML standard, 4.2.5.3, the example of the pragma content-security-policy, and its rule that
/// report-uri, frame-ancestors and sandbox are removed from the policy of a meta element.
#[test]
fn html_standard_meta() {
    let r = ok(Input { script_src: "'self'", directives: "object-src 'none'", ..NONE });
    assert_eq!(r.meta, "<meta http-equiv=\"Content-Security-Policy\" content=\"script-src 'self'; object-src 'none'\">");
    let r = ok(Input { script_src: "'self'", frame_ancestors: "'none'", directives: "object-src 'none'; sandbox allow-scripts; report-uri /r", ..NONE });
    assert_eq!(r.meta, "<meta http-equiv=\"Content-Security-Policy\" content=\"script-src 'self'; object-src 'none'\">");
    assert_eq!(ok(Input { frame_ancestors: "'none'", ..NONE }).meta, "");
}

/// MDN, Content-Security-Policy, "Report but don't enforce violations when testing" (other paths):
/// Reporting-Endpoints: csp-endpoint="https://example.com/csp-reports"
/// Content-Security-Policy-Report-Only: default-src https:; report-uri /csp-violation-report-url/; report-to csp-endpoint
#[test]
fn mdn_reports() {
    let r = ok(Input { default_src: "https:", report_url: "https://example.com/csp-reports", report_only: true, ..NONE });
    assert_eq!(r.reporting_header, "Reporting-Endpoints: csp-endpoint=\"https://example.com/csp-reports\"");
    assert_eq!(r.report_only_header, "Content-Security-Policy-Report-Only: default-src https:; report-uri https://example.com/csp-reports; report-to csp-endpoint");
    assert_eq!(r.meta, "");
    let r = other("default-src https:; report-uri /csp-violation-report-url/; report-to csp-endpoint").unwrap();
    assert_eq!(r.report_only_header, "Content-Security-Policy-Report-Only: default-src https:; report-uri /csp-violation-report-url/; report-to csp-endpoint");
    assert!(r.notes.iter().any(|n| n.contains("Reporting-Endpoints")));
}

/// CSP Level 3: the examples of the grammar in 2.3.1, of 6.1.2, 6.7.2.8 and 8.3.
#[test]
fn csp3_sources() {
    for source in [
        "https:", "custom-scheme:", "another.custom:", "example.com", "*.example.com", "https://*.example.com:12/path/to/file.js", "https://example.com/path/to/file.js",
        "https://example.com/", "xn--tdaaaaaa.de", "* data: custom-scheme-1: custom-scheme-2:", "'self'", "example.com:*", "http://example.com:80", "127.0.0.1",
    ] {
        // A scheme with a dot is valid, but almost always a host without its port.
        if source == "another.custom:" {
            fails(img(source), "without a port");
        } else {
            assert_eq!(img(source).unwrap().policy, format!("img-src {source}"));
        }
    }
    // "üüüüüü.de MUST be represented as xn--tdaaaaaa.de"
    fails(img("üüüüüü.de"), "xn--");
    let hash = "'unsafe-hashes' 'sha256-jzgBGA4UWFFmpOBq0JpdsySukE1FrEN5bUpoK8Z29fY='";
    assert_eq!(script(hash).unwrap().policy, format!("script-src {hash}"));
    assert_eq!(ok(Input { connect_src: "https://example.com/", ..NONE }).header, "Content-Security-Policy: connect-src https://example.com/");
}

/// Trusted Types, 2.4.1 and 4.2.2, and Upgrade Insecure Requests.
#[test]
fn other_standards() {
    assert_eq!(other("require-trusted-types-for 'script'; trusted-types one two").unwrap().policy, "require-trusted-types-for 'script'; trusted-types one two");
    assert_eq!(other("trusted-types foo bar 'allow-duplicates'").unwrap().policy, "trusted-types foo bar 'allow-duplicates'");
    fails(other("trusted-types; require-trusted-types-for 'script'"), "'none'");
    let r = other("upgrade-insecure-requests").unwrap();
    assert_eq!((r.policy.as_str(), r.report_only_header.as_str()), ("upgrade-insecure-requests", ""));
}

/// The lines as nginx 1.22.1 and Apache 2.4.72 accepted them: both sent exactly `header` and
/// `reporting_header`. (Run while the tool was built; % needs doubling in Apache, $ has no escape in nginx.)
#[test]
fn server_lines() {
    let r = ok(Input { default_src: "'self' https://example.com/a%20b/", report_url: "https://example.com/r?a=1&b=%20", ..NONE });
    let value = "default-src 'self' https://example.com/a%20b/; report-uri https://example.com/r?a=1&b=%20; report-to csp-endpoint";
    assert_eq!(r.header, format!("Content-Security-Policy: {value}"));
    assert_eq!(r.nginx, format!("add_header Content-Security-Policy \"{value}\" always;\nadd_header Reporting-Endpoints 'csp-endpoint=\"https://example.com/r?a=1&b=%20\"' always;"));
    assert_eq!(
        r.apache,
        "Header always set Content-Security-Policy \"default-src 'self' https://example.com/a%%20b/; report-uri https://example.com/r?a=1&b=%%20; report-to csp-endpoint\"\nHeader always set Reporting-Endpoints \"csp-endpoint=\\\"https://example.com/r?a=1&b=%%20\\\"\""
    );
}

// ---- Input with two possible meanings ----

#[test]
fn keyword_or_host() {
    read(script("self"), "script-src 'self'", "written in single quotes: 'self'");
    read(script("\"self\" ‘unsafe-eval’ Strict_Dynamic 'nonce'"), "script-src 'self' 'unsafe-eval' 'strict-dynamic' 'nonce-{RANDOM}'", "'self', 'unsafe-eval' and 'strict-dynamic'");
    read(img("NONE"), "img-src 'none'", "single quotes");
    quiet(&img("'SELF'").unwrap(), "single quotes");
    read(img("'https://a.example' '*'"), "img-src https://a.example *", "must not have quotes");
    read(img("intranet"), "img-src intranet", "Read as host names");
    quiet(&img("localhost http://intranet intranet:80").unwrap(), "Read as host names");
    fails(script("'unsafe-inlin'"), "not a source");
    fails(script("'selv'"), "not a keyword");
    fails(img("all"), "Write *");
    fails(img("SAMEORIGIN"), "not a source");
}

#[test]
fn scheme_or_host() {
    fails(img("https"), "allows every address that starts with https:");
    fails(img("data"), "needs a colon");
    fails(img("example.com:"), "without a port");
    fails(img("localhost:"), "without a port");
    fails(img("https://"), "Write https: for");
    fails(img("https:example.com"), "Write https: alone");
    fails(img("https:/example.com"), "Write https: alone");
    fails(img("//example.com"), "write https://example.com");
    read(img("app:"), "img-src app:", "Read as schemes");
    assert_eq!(img("HTTPS: Data: LOCALHOST:3000").unwrap().policy, "img-src https: data: localhost:3000");
}

#[test]
fn one_file_or_a_folder() {
    read(img("https://example.com/js"), "img-src https://example.com/js", "allows only exactly this address");
    quiet(&img("https://example.com/js/ https://example.com/a.js example.com/").unwrap(), "exactly");
    fails(img("https://example.com/js/*"), "End the path with /");
}

#[test]
fn wildcards() {
    read(img("*.example.com"), "img-src *.example.com", "not the domain itself");
    for bad in ["*example.com", "example.*", "a.*.example.com", "*.*.example.com", "cdn*.example.com", "**"] {
        fails(img(bad), "whole first part");
    }
    assert_eq!(img("https://*").unwrap().policy, "img-src https://*");
}

#[test]
fn comma_and_semicolon() {
    fails(img("https://a.example, https://b.example"), "Separate sources with spaces");
    fails(img("https://a.example,https://b.example"), "comma");
    fails(img("'self'; script-src *"), "semicolon");
    fails(other("img-src 'self', data:"), "directives, img-src");
}

#[test]
fn added_to_the_preset_or_instead() {
    let only = Input { preset: "self-only", ..NONE };
    read(generate(&Input { img_src: "data:", ..only }), "default-src 'self'; img-src 'self' data:; base-uri 'self'; form-action 'self'; frame-ancestors 'self'", "img-src ('self')");
    let r = ok(Input { img_src: "'self' data:", frame_ancestors: "none", directives: "script-src-attr 'none'; script-src-elem https://a.example", ..only });
    assert_eq!(r.policy, "default-src 'self'; script-src-elem 'self' https://a.example; script-src-attr 'none'; img-src 'self' data:; base-uri 'self'; form-action 'self'; frame-ancestors 'none'");
    // Nothing of the strict script-src has an effect for these.
    let strict = Input { preset: "strict", ..NONE };
    let r = ok(Input { default_src: "'self'", directives: "worker-src 'self'; base-uri 'self'; object-src https://a.example; script-src-attr 'unsafe-inline'", ..strict });
    assert_eq!(r.policy, "default-src 'self'; script-src 'nonce-{RANDOM}' 'strict-dynamic'; script-src-attr 'unsafe-inline'; object-src https://a.example; worker-src 'self'; base-uri 'self'");
    let r = ok(Input { directives: "script-src-elem 'self'", ..strict });
    assert!(r.policy.contains("script-src-elem 'nonce-{RANDOM}' 'strict-dynamic' 'self'"));
}

#[test]
fn nonces() {
    for text in ["nonce", "'nonce-'", "nonce-{RANDOM}", "'nonce-{RANDOM}'", "'nonce-...'", "'nonce-$request_id'", "'nonce-{{nonce}}'", "'nonce-RANDOM'"] {
        let r = script(text).unwrap();
        assert_eq!(r.policy, "script-src 'nonce-{RANDOM}'", "{text}");
        quiet(&r, "The nonce that you entered");
    }
    read(script("'nonce-r4nd0m+/='"), "script-src 'nonce-{RANDOM}'", "The nonce that you entered was replaced");
    // A host may also start like that.
    assert_eq!(script("nonce-api.example.com sha256-x.example").unwrap().policy, "script-src nonce-api.example.com sha256-x.example");
    read(script("'nonce-{RANDOM}' 'unsafe-inline'"), "script-src 'nonce-{RANDOM}' 'unsafe-inline'", "Warning: as long as {RANDOM} is not replaced");
    quiet(&script("'nonce-{RANDOM}' 'strict-dynamic' 'unsafe-inline'").unwrap(), "Warning");
}

#[test]
fn hashes() {
    // printf %s 'doSubmit()' | openssl dgst -sha256 (-sha384, -sha512), as base64 and hexadecimal
    let sha256 = "sha256-jzgBGA4UWFFmpOBq0JpdsySukE1FrEN5bUpoK8Z29fY=";
    read(script(&sha256.replace("sha", "SHA")), &format!("script-src '{sha256}'"), "single quotes");
    fails(script(sha256.trim_end_matches('=')), "44 characters and ends in =");
    fails(script("'sha256-8f3801180e14585166a4e06ad09a5db324ae904d45ac43796d4a682bc676f5f6'"), "base64");
    fails(script("'sha256-abc'"), "The browser console shows the hash");
    fails(script("'sha1-abc'"), "Only sha256");
    let long = format!("'sha384-{}' 'sha512-{}=='", "a".repeat(64), "b".repeat(86));
    assert_eq!(script(&long).unwrap().policy, format!("script-src {long}"));
}

#[test]
fn directive_twice_or_unknown() {
    fails(generate(&Input { img_src: "'self'", directives: "img-src data:", ..NONE }), "given twice");
    fails(other("img-src 'self'\nimg-src data:"), "given twice");
    fails(other("image-src 'self'"), "is not a directive");
    fails(other("'self'"), "Each line starts with one");
    fails(other("prefetch-src 'self'"), "removed from the standard");
    fails(other("block-all-mixed-content"), "obsolete");
    fails(other("img-src"), "no value");
    fails(img("script-src 'self'"), "takes only the sources of img-src");
    fails(img("img-src"), "not the name of the directive");
    assert_eq!(img("img-src 'self'").unwrap().policy, "img-src 'self'");
    assert_eq!(other("Content-Security-Policy: IMG_SRC: 'self';\n\n;media-src data:;").unwrap().policy, "img-src 'self'; media-src data:");
}

// ---- The rest ----

#[test]
fn refused_sources() {
    fails(img("'none' https://a.example"), "'none' cannot stand next to other sources");
    fails(img("https://a.example/x?y=1"), "no ? or # part");
    fails(img("https://user@a.example"), "@");
    fails(img("[::1]"), "IPv6");
    fails(img("a_b.example.com"), "underscore");
    fails(img("https://a.example:99999"), "1 to 65535");
    fails(img("https://a.example:0"), "1 to 65535");
    fails(img("/images/"), "path without a site");
    fails(img("'self'https://a.example"), "Is a space missing");
    fails(img("''"), "empty quotes");
    fails(img("a..example"), "not a source");
    fails(img("256.1.1.1"), "not a source");
    fails(img("1.5"), "not a source");
    fails(img("https://a.example/100%"), "%25");
    fails(img("https://a.example/a\"b"), "Percent-encode");
    fails(img("https://a.example//x"), "two slashes");
    fails(img("'self'\u{200b}"), "U+200B");
    fails(img("a\u{0}b"), "U+0000");
    fails(img("é"), "xn--");
    fails(img("😀😀\u{202e}"), "invisible");
    fails(img("'unsafe-inline'"), "no effect in img-src");
    fails(img("'nonce-x'"), "no effect in img-src");
    fails(other("script-src-attr 'self'"), "code in HTML attributes");
    fails(other("style-src 'strict-dynamic'"), "no effect in style-src");
    fails(generate(&Input { frame_ancestors: "https://a.example/x", ..NONE }), "a path never matches");
    fails(other("sandbox allow-everything"), "allow-scripts");
    fails(other("upgrade-insecure-requests 1"), "has no value");
    fails(other("report-to https://a.example"), "report_url");
    fails(generate(&NONE), "The policy is empty");
    fails(generate(&Input { report_url: "/r", ..NONE }), "The policy is empty");
    fails(generate(&Input { directives: "sandbox", report_only: true, ..NONE }), "nothing is left");
    fails(generate(&Input { preset: "loose", ..NONE }), "strict, self-only, empty");
}

#[test]
fn paths() {
    read(img("https://example.com/ü$'x/"), "img-src https://example.com/%C3%BC%24%27x/", "percent-encoded");
    assert_eq!(img("https://example.com/%2C%3b/").unwrap().policy, "img-src https://example.com/%2C%3b/");
    assert_eq!(img("Example.COM/Path/ example.com/Path/ example.com/path/").unwrap().policy, "img-src example.com/Path/ example.com/path/");
    assert!(img("https://example.com/a&b/").unwrap().meta.contains("a&amp;b"));
}

#[test]
fn report_addresses() {
    let with = |url| generate(&Input { preset: "strict", report_url: url, ..NONE });
    assert!(with("/csp").unwrap().policy.ends_with("; report-uri /csp; report-to csp-endpoint"));
    assert!(with("http://localhost:3000/csp").is_ok());
    fails(with("http://example.com/csp"), "https://");
    fails(with("example.com/csp"), "whole address");
    fails(with("//example.com/csp"), "whole address");
    fails(with("https:///csp"), "no valid host");
    fails(with("https://a.example/$x"), "Percent-encode");
    fails(with("https://a.example/a https://b.example/b"), "one address");
    fails(with("https://a.example/a;b"), "%3B");
    fails(generate(&Input { directives: "img-src *; report-to x", report_url: "/r", ..NONE }), "already writes");
}

#[test]
fn warnings() {
    let r = script("* 'unsafe-inline' data: 'unsafe-eval'").unwrap();
    for word in ["every inline script", "every site: script-src (*)", "Warning: data:", "'unsafe-eval'", "object-src", "base-uri"] {
        assert!(r.notes.iter().any(|n| n.contains(word)), "{word}");
    }
    let r = ok(Input { default_src: "'self'", style_src: "'self' 'unsafe-inline'", ..NONE });
    assert!(r.notes.iter().any(|n| n.starts_with("Warning: 'unsafe-inline' in style-src allows every inline style")));
    quiet(&r, "every inline script");
    read(script("'strict-dynamic'"), "script-src 'strict-dynamic'", "blocks every script");
    for wide in ["https:", "http:", "wss:", "https://*", "*:443", "https://*/a/"] {
        assert!(img(wide).unwrap().notes.iter().any(|n| n.contains("allow every site")), "{wide}");
    }
    read(img("*"), "img-src *", "not data: or blob:");
    quiet(&ok(Input { preset: "self-only", directives: "object-src 'none'", ..NONE }), "Warning");
    assert!(ok(Input { preset: "self-only", directives: "object-src 'none'", ..NONE }).notes.len() == 1);
}

#[test]
fn fallbacks_do_not_add() {
    let r = ok(Input { default_src: "'self' https://a.example", img_src: "https://b.example", font_src: "'none'", report_url: "/r", ..NONE });
    let note = r.notes.iter().find(|n| n.starts_with("A directive replaces")).unwrap();
    assert!(note.contains(": img-src (without 'self' and https://a.example of default-src). Repeat"), "{note}");
    quiet(&ok(Input { default_src: "'none'", img_src: "'self'", ..NONE }), "A directive replaces");
}

#[test]
fn long_input() {
    let hosts = "a.example ".repeat(1000);
    assert_eq!(img(&hosts).unwrap().policy, "img-src a.example");
    fails(img(&(hosts + "b")), "At most 10000 bytes");
    let many: String = (0..700).map(|i| format!("h{i}.example ")).collect();
    let r = ok(Input { default_src: &many, img_src: "x.example", ..NONE });
    assert!(r.notes.iter().any(|n| n.contains("nginx refuses")));
    assert!(r.notes.iter().all(|n| n.len() < 800));
    fails(img(&"é".repeat(5001)), "10002 bytes");
    fails(img(&"é".repeat(5000)), "...");
}
