use super::*;

fn one(query: &str) -> Answer {
    let mut reply = lookup(query).unwrap_or_else(|e| panic!("{query}: {e}"));
    assert_eq!((reply.answers.len(), reply.list.len()), (1, 0), "{query}");
    reply.answers.remove(0)
}

fn codes(query: &str) -> Vec<u16> {
    lookup(query).unwrap_or_else(|e| panic!("{query}: {e}")).answers.iter().filter_map(|a| a.code).collect()
}

fn listed(query: &str) -> Vec<u16> {
    lookup(query).unwrap_or_else(|e| panic!("{query}: {e}")).list.iter().map(|i| i.code).collect()
}

fn fails(query: &str, message: &str) {
    match lookup(query) {
        Ok(reply) => panic!("{query:?} gave {:?}", reply.answers.iter().map(|a| a.code).collect::<Vec<_>>()),
        Err(e) => assert!(e.contains(message), "{query:?}: {e}"),
    }
}

fn retry(code: u16) -> Retry {
    one(&code.to_string()).retry.unwrap()
}

/// Source: IANA HTTP Status Code Registry, http-status-codes-1.csv, last updated 2026-12-08,
/// downloaded 2026-12-31. Every row: code, name, reference, and what is not assigned.
#[test]
fn iana_registry() {
    let mut registered = 0;
    for line in include_str!("testdata/iana-2026-12-08.csv").lines().skip(1) {
        let (code, rest) = line.split_once(',').unwrap();
        if rest.starts_with("Unassigned") {
            let (from, to) = code.split_once('-').unwrap_or((code, code));
            for code in from.parse::<u16>().unwrap()..=to.parse().unwrap() {
                let a = one(&code.to_string());
                assert!(matches!(a.registration, Some("unassigned" | "unofficial")), "{code}: {:?}", a.registration);
            }
            continue;
        }
        registered += 1;
        let a = one(code);
        let (name, reference) = if let Some(quoted) = rest.strip_prefix('"').filter(|_| code == "104") { quoted.split_once("\",").unwrap() } else { rest.split_once(',').unwrap() };
        let (name, state) = match name.split_once(" (") {
            Some((name, extra)) if extra.starts_with("TEMPORARY") => (name, "temporary"),
            Some((name, extra)) if extra.starts_with("OBSOLETED") => (name, "obsolete"),
            _ => (name, if name == "(Unused)" { "reserved" } else { "registered" }),
        };
        assert_eq!((a.name.unwrap(), a.registration.unwrap()), (name, state), "{code}");
        let title = a.reference.unwrap().title;
        if let Some(section) = reference.strip_prefix("\"[RFC 9110, Section ") {
            assert_eq!(title, format!("RFC 9110, section {}", section.trim_end_matches("]\"")), "{code}");
        } else {
            let document = reference.trim_start_matches('[').split(']').next().unwrap();
            let document = document.strip_suffix("-05").unwrap_or(document);
            assert!(title.starts_with(document), "{code}: {title}, {document}");
        }
    }
    assert_eq!(registered, 64);
    assert_eq!(listed("").len(), CODES.len());
}

/// Sources: the names in RFC 2616 section 6.1.1 and RFC 7231 section 6.1 (both older than RFC
/// 9110), and in two implementations that were run: Node.js 20.19 and Python 3.13.
#[test]
fn names_of_older_standards_and_libraries() {
    let mut count = 0;
    for line in include_str!("testdata/names.tsv").lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let code: u16 = f[1].parse().unwrap();
        assert_eq!(codes(f[2]), [code], "{line}");
        let both = one(&format!("HTTP/1.1 {} {}", f[1], f[2]));
        assert_eq!(both.code, Some(code), "{line}");
        // The name fits, so the only possible remark is that it is an older one.
        assert!(both.input_notes.iter().all(|n| n.contains("older or unofficial") || n.contains("people use")), "{line}: {:?}", both.input_notes);
        count += 1;
    }
    assert_eq!(count, 40 + 41 + 63 + 62);
}

/// Source: RFC 9110 section 15.1 (list of heuristically cacheable codes), RFC 7725 section 3
/// (451), RFC 6585 sections 3 to 6 (428, 429, 431, 511 must not be stored).
#[test]
fn cache_rules() {
    let with = |rule: &str| -> Vec<u16> { CODES.iter().map(|c| c.code).filter(|c| one(&c.to_string()).cacheable == Some(rule)).collect() };
    assert_eq!(with("by_default"), [200, 203, 204, 206, 300, 301, 308, 404, 405, 410, 414, 451, 501]);
    assert_eq!(with("never"), [428, 429, 431, 511]);
}

/// Source: the MUST and MAY rules for headers in RFC 9110 sections 15.2.2, 15.3.7.1, 15.4,
/// 15.5.2, 15.5.6, 15.5.8, 15.5.14, 15.5.22 and 15.6.4, and RFC 6585 section 4.
#[test]
fn headers_of_the_response() {
    for (header, expected) in [
        ("Location", &[104, 201, 300, 301, 302, 303, 307, 308][..]),
        ("Retry-After", &[413, 429, 503]),
        ("WWW-Authenticate", &[401]),
        ("Proxy-Authenticate", &[407]),
        ("Allow", &[405]),
        ("Upgrade", &[101, 426]),
        ("Content-Range", &[206, 416]),
    ] {
        let found: Vec<u16> = CODES.iter().map(|c| c.code).filter(|c| one(&c.to_string()).headers.iter().any(|h| h.name == header && h.sent_in == "response")).collect();
        assert_eq!(found, expected, "{header}");
    }
}

/// Source: RFC 9110 section 9.2.2 (idempotent methods), 15.5.4 (403: not automatically with the
/// same login data), 15.5.9 (408 may be repeated), 15.5.12 (411), 15.5.20 (421: "whether or not
/// the request method is idempotent"); RFC 8470 section 5.2 (425: retry automatically); RFC 6585
/// section 4 (429: Retry-After); RFC 4918 section 11.5 (507: not until the user asks again).
#[test]
fn retry_rules() {
    for code in [408, 421, 425, 429] {
        assert_eq!(retry(code), Retry::Yes, "{code}");
    }
    for code in [500, 502, 503, 504] {
        assert_eq!(retry(code), Retry::IfIdempotent, "{code}");
        assert!(one(&code.to_string()).retry_advice.unwrap().contains("GET, HEAD, OPTIONS, TRACE, PUT and DELETE. A POST"));
    }
    for code in [400, 401, 403, 405, 407, 409, 411, 412, 413, 415, 422, 428, 431, 507] {
        assert_eq!(retry(code), Retry::AfterChange, "{code}");
    }
    for code in [404, 410, 501] {
        assert_eq!(retry(code), Retry::No, "{code}");
    }
    for code in [300, 301, 302, 303, 307, 308] {
        assert_eq!(retry(code), Retry::Redirect, "{code}");
    }
    assert_eq!(retry(200), Retry::NotNeeded);
    assert_eq!(retry(304), Retry::NotNeeded);
}

/// Source: RFC 9110 sections 15.4.2, 15.4.3 ("MAY change the request method from POST to GET"),
/// 15.4.4 (303: retrieval request), 15.4.8 ("MUST NOT change"), 15.4 (308 preserves the method).
#[test]
fn redirects_and_the_method() {
    for (code, text) in [(301, "may change a POST to GET"), (302, "may change a POST to GET"), (303, "is a GET"), (307, "must not change"), (308, "does not change")] {
        assert!(one(&code.to_string()).notes[0].contains(text), "{code}");
    }
}

/// Source: RFC 9110 section 15: 471 is the example there (treat as 400); values outside 100 to
/// 599 are invalid and are treated as 5xx.
#[test]
fn unknown_codes() {
    for (code, base, registration) in [(471, 400, "unassigned"), (299, 200, "unassigned"), (199, 100, "unassigned"), (399, 300, "unassigned"), (512, 500, "unassigned"), (600, 500, "invalid"), (999, 500, "invalid")] {
        let a = one(&code.to_string());
        assert_eq!((a.treated_as.unwrap().code, a.registration.unwrap(), a.name), (base, registration, None), "{code}");
    }
    assert!(one("550").notes[0].contains("SMTP"));
    assert_eq!(one("471").class, Some("4xx Client Error"));
    assert_eq!(one("700").class, None);
}

/// Sources: nginx, src/http/ngx_http_request.h (494 to 497, 499, 444) and the page of
/// ngx_http_ssl_module; Cloudflare, "Cloudflare 5xx errors" (520 to 526, 530); AWS, "Troubleshoot
/// your Application Load Balancers" (460, 463, 464, 561, 562); Microsoft MS-WDV (449); Shopify,
/// "Response codes" (430, 540); Laravel, 419.blade.php. All read on 2026-12-31.
#[test]
fn unofficial_codes() {
    for (code, vendor, name) in [
        (444, "nginx", ""),
        (494, "nginx", "Request Header Too Large"),
        (497, "nginx", ""),
        (499, "nginx", "Client Closed Request"),
        (520, "Cloudflare", "Web Server Returned an Unknown Error"),
        (521, "Cloudflare", "Web Server Is Down"),
        (522, "Cloudflare", "Connection Timed Out"),
        (523, "Cloudflare", "Origin Is Unreachable"),
        (524, "Cloudflare", "A Timeout Occurred"),
        (525, "Cloudflare", "SSL Handshake Failed"),
        (526, "Cloudflare", "Invalid SSL Certificate"),
        (530, "Cloudflare", ""),
        (460, "AWS", ""),
        (464, "AWS", ""),
        (562, "AWS", "JWKS Request Failed"),
        (449, "Microsoft", "Retry With"),
        (430, "Shopify", "Shopify Security Rejection"),
        (540, "Shopify", "Temporarily Disabled"),
        (419, "Laravel", "Page Expired"),
    ] {
        let a = one(&code.to_string());
        assert_eq!((a.registration, a.treated_as.map(|t| t.code)), (Some("unofficial"), Some(code / 100 * 100)), "{code}");
        assert!(a.used_by.unwrap().contains(vendor), "{code}");
        assert!(name.is_empty() || a.name == Some(name), "{code}");
    }
    assert_eq!(listed("nginx"), [444, 494, 495, 496, 497, 499]);
    assert_eq!(listed("Cloudflare"), [499, 520, 521, 522, 523, 524, 525, 526, 527, 530]);
    assert!(CODES.iter().all(|c| (c.registration == Registration::Unofficial) != c.used_by.is_empty()));
}

#[test]
fn ways_to_write_a_code() {
    for query in [
        "404", " 404 ", "404 Not Found", "404 - Not Found", "404: not found", "HTTP/1.1 404", "HTTP/1.1 404 Not Found", "HTTP/2 404", "http/3 404", "HTTP 404", "HTTP404", "error 404", "404 error", "HTTP Error 404 - Not Found",
        "Status: 404 Not Found", ":status: 404", "statusCode=404", "\"status\": 404", "(404)", "“404”", "Not Found", "not-found", "NOT_FOUND", "NotFound", "StatusNotFound", "SC_NOT_FOUND", "HTTP_404_NOT_FOUND", "HttpStatusCode.NotFound",
        "404 page not found", "What does 404 mean?", "４０４", "< HTTP/2 404", "E404", "* 404", "404.", "+404", "not found error",
    ] {
        let a = one(query);
        assert_eq!(a.code, Some(404), "{query}");
        assert!(a.input_notes.is_empty(), "{query}: {:?}", a.input_notes);
    }
    for (query, code) in [("too many requests", 429), ("I’m a teapot", 418), ("teapot", 418), ("StatusTeapot", 418), ("Unauthorised", 401), ("HTTP Version Not Supported", 505), ("Internal Server Error", 500), ("rate limit exceeded", 429), ("Request Time-out", 408), ("legal reasons", 451), ("OK", 200)] {
        assert_eq!(codes(query), [code], "{query}");
    }
}

/// Inputs that a person could mean in two ways. Each is refused with a hint, or the reading is
/// stated.
#[test]
fn two_meanings() {
    let note = |query: &str, code: u16, text: &str| {
        let a = one(query);
        assert_eq!(a.code, Some(code), "{query}");
        assert!(a.input_notes.iter().any(|n| n.contains(text)), "{query}: {:?}", a.input_notes);
    };
    // Number and name do not agree.
    note("404 Gone", 404, "name of 410 Gone");
    // Older names.
    note("413 Payload Too Large", 413, "current name is \"Content Too Large\"");
    note("Unprocessable Entity", 422, "current name is \"Unprocessable Content\"");
    note("Moved Temporarily", 302, "current name is \"Found\"");
    // The same number with several vendors.
    assert_eq!(one("499").also_used_for[0].name, "Token Required");
    note("ArcGIS 499", 499, "Token Required");
    note("cPanel 508", 508, "Resource Limit Is Reached");
    assert!(one("nginx 499").input_notes.is_empty());
    // A sub-status of IIS, a CoAP code, a number with a separator.
    note("403.14", 403, ".14 after it was ignored");
    fails("4.04", "CoAP");
    fails("1.500", "three digits");
    assert_eq!(lookup("1,500").unwrap().answers[0].error.as_deref().map(|e| e.contains("A comma separates")), Some(true));
    // Words that fit several codes.
    fails("timeout", "408 Request Timeout, 504 Gateway Timeout");
    fails("not authorized", "401 Unauthorized or 403 Forbidden");
    fails("too large", "413 Content Too Large");
    fails("unused", "306 Switch Proxy or 418 I'm a teapot");
    fails("overloaded", "503 Service Unavailable or 529");
    // A class or one code.
    assert_eq!(listed("server error")[0], 500);
    assert!(lookup("server error").unwrap().notes[0].contains("enter 500"));
    fails("4", "enter 4xx");
    assert!(listed("the 500s").contains(&503));
    // A range or a code with a dash.
    assert_eq!(listed("400-404"), [400, 401, 402, 403, 404]);
    fails("404-400", "Enter 400-404");
    fails("-404", "negative");
    // Two codes, or a code and something else.
    assert_eq!(codes("404 500"), [404, 500]);
    fails("status 200 body 404", "several numbers");
    note("\"GET / HTTP/1.1\" 404 1534", 404, "only number with three digits");
    note("curl: (22) The requested URL returned error: 404", 404, "only number with three digits");
    fails("1 500", "several numbers");
    fails("error 1020", "Cloudflare");
    // No response at all.
    fails("000", "no HTTP response");
    fails("0", "no HTTP response");
}

#[test]
fn several_codes_classes_and_ranges() {
    assert_eq!(codes("301, 302; 307\n308"), [301, 302, 307, 308]);
    assert_eq!(codes("301 vs 302"), [301, 302]);
    assert_eq!(codes("401/403"), [401, 403]);
    assert_eq!(codes("Not Found or Gone"), [404, 410]);
    assert_eq!(codes("401 and 403"), [401, 403]);
    assert_eq!(codes("404, Not Found, 404"), [404]);
    assert_eq!(codes("400 Request Header Or Cookie Too Large"), [400]);
    assert_eq!(listed("1xx"), [100, 101, 102, 103, 104]);
    assert_eq!(listed("2XX"), listed("success"));
    assert_eq!(listed("3xx redirection"), [300, 301, 302, 303, 304, 305, 306, 307, 308]);
    assert_eq!(listed("52x"), [520, 521, 522, 523, 524, 525, 526, 527, 529]);
    assert_eq!(listed("520 to 526"), [520, 521, 522, 523, 524, 525, 526]);
    assert_eq!(listed("5xx, 5xx, 500-511"), listed("5xx"));
    assert_eq!(listed("all"), listed("  \n "));
    assert!(lookup("532-539").unwrap().notes[0].contains("No code"));
    assert_eq!(listed("4xx 5xx"), listed("400-599"));
    assert_eq!(listed("1xx-3xx"), listed("100-399"));
    assert_eq!(listed("http status codes"), listed(""));
    assert_eq!(listed("3xx, server errors").len(), 9 + listed("5xx").len());
    fails("6xx", "The classes are 1xx");
    let mixed = lookup("404, 1xx").unwrap();
    assert_eq!((mixed.answers.len(), mixed.list.len()), (1, 5));
}

#[test]
fn copied_responses() {
    let a = one("HTTP/1.1 404 Not Found\r\nContent-Type: text/html\r\nContent-Length: 500\r\n\r\n<h1>Error 503</h1>");
    assert_eq!(a.code, Some(404));
    assert!(a.input_notes[0].contains("copied response"));
    assert_eq!(codes("HTTP/1.1 301 Moved Permanently\nLocation: https://example.com/\n\nHTTP/2 200\ndate: Thu, 31 Dec 2026"), [301, 200]);
}

#[test]
fn errors_and_limits() {
    fails("99999", "three digits");
    fails("99", "three digits");
    fails("099", "three digits");
    fails("0404", "three digits");
    fails("192.168.1.1", "not a status code");
    fails("Not Fuond", "Did you mean 404 Not Found?");
    fails("Unathorized", "Did you mean 401 Unauthorized?");
    fails("forbidden access", "Did you mean 403 Forbidden?");
    fails("banana", "Enter a code such as 404");
    fails("HTTP/1.1", "There is no status code");
    fails(", ;", "There is no status code");
    fails("٤٠٤", "status code");
    fails("ß😀\u{202e}é", "status code");
    fails("GET /index.html", "not a known");
    // One bad entry does not spoil the others.
    let mixed = lookup("404, banana").unwrap();
    assert!(mixed.answers[0].error.is_none() && mixed.answers[1].error.is_some());
    let list = |n: usize| (0..n).map(|i| (400 + i).to_string()).collect::<Vec<_>>().join(",");
    assert_eq!(codes(&list(MAX_ENTRIES)).len(), 50);
    fails(&list(MAX_ENTRIES + 1), "51 entries");
    assert_eq!(codes(&format!("404{}", " ".repeat(MAX_CHARS - 3))), [404]);
    fails(&"é".repeat(MAX_CHARS + 1), "5001 characters");
    assert!(lookup(&"é".repeat(MAX_CHARS)).unwrap_err().chars().count() < 400);
}

/// Every text is there, and the page can show every code.
#[test]
fn table_is_complete() {
    let mut seen = std::collections::BTreeSet::new();
    for c in CODES {
        assert!(seen.insert(c.code), "{} twice", c.code);
        assert!(!c.name.is_empty() && !c.meaning.is_empty() && !c.causes.is_empty() && !c.advice.is_empty(), "{}", c.code);
        assert!(c.meaning.ends_with('.') && c.advice.ends_with('.'), "{}", c.code);
        let text = report(&lookup(&c.code.to_string()).unwrap());
        assert!(text.starts_with(&format!("{} ", c.code)) && text.contains(c.meaning) && text.contains("Try again: "), "{text}");
    }
}

#[test]
fn text_for_the_page() {
    let text = report(&lookup("404").unwrap());
    assert!(text.starts_with("404 Not Found\n- Meaning: "), "{text}");
    assert!(text.contains("\n- Usual causes:\n   • ") && text.contains("- Source: RFC 9110, section 15.5.5, https://www.rfc-editor.org/rfc/rfc9110#section-15.5.5"), "{text}");
    assert!(text.ends_with("IANA registry as of 2026-12-08."));
    assert!(report(&lookup("418").unwrap()).starts_with("418 (Unused), known as \"I'm a teapot\""));
    assert!(report(&lookup("4xx, zzzz").unwrap()).contains("zzzz: not understood"));
}
