use super::*;

fn build(input: Input) -> Htaccess {
    generate(&input).unwrap_or_else(|e| panic!("{e}"))
}

fn error(input: Input) -> String {
    match generate(&input) {
        Ok(r) => panic!("accepted: {}", r.htaccess),
        Err(e) => e,
    }
}

/// The directives without comments and empty lines.
fn rules(input: Input) -> Vec<String> {
    build(input).htaccess.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.trim().to_string()).collect()
}

fn moved(list: &str) -> Input<'_> {
    Input { redirects: list, ..Input::default() }
}

fn blocked(list: &str) -> Input<'_> {
    Input { block_ips: list, ..Input::default() }
}

/// The directives for some redirects, and the notes.
fn redirects(list: &str) -> (String, String) {
    let r = build(moved(list));
    (rules(moved(list)).join("\n"), r.notes.join("\n"))
}

fn refused(list: &str, message: &str) {
    let e = error(moved(list));
    assert!(e.contains(message), "{list}: {e}");
}

// ---- Known answers from outside this code: the Apache 2.4 documentation ----
// Pages under https://httpd.apache.org/docs/2.4/, read on 2026-12-31.

/// mod/mod_alias.html, Redirect: "/service" goes to "http://foo2.example.com/service" with
/// everything below it. rewrite/remapping.html: the whole site, Redirect "/" "http://www.example.com/".
#[test]
fn docs_redirect() {
    assert_eq!(redirects("/service/* http://foo2.example.com/service/* 302").0, "Redirect 302 \"/service\" \"http://foo2.example.com/service\"");
    assert_eq!(redirects("/one/* /two/*").0, "Redirect 301 \"/one\" \"/two\"");
    assert_eq!(redirects("/* http://www.example.com/* 302").0, "Redirect 302 \"/\" \"http://www.example.com/\"");
}

/// howto/access.html, "Access control by host": not only works inside RequireAll with a granted rule.
/// mod/mod_authz_host.html: Require ip with an address, a network with netmask and with a number.
#[test]
fn docs_access() {
    assert_eq!(rules(blocked("10.252.46.165")), ["<RequireAll>", "Require all granted", "Require not ip 10.252.46.165", "</RequireAll>"]);
    for same in ["10.1.0.0/255.255.0.0", "10.1.0.0/16", "10.1"] {
        // "Note that the last three examples above match exactly the same set of hosts."
        assert_eq!(rules(Input { allow_ips: same, ..Input::default() }), ["Require ip 10.1.0.0/16"], "{same}");
    }
    let v6 = "2001:db8::a00:20ff:fea7:ccea\n2001:db8:1:1::a\n2001:db8:2:1::/64\n2001:db8:3::/48";
    let want: Vec<String> = v6.lines().map(|l| format!("Require ip {l}")).collect();
    assert_eq!(rules(Input { allow_ips: v6, ..Input::default() }), want);
}

/// upgrading.html, "Authentication and IP": both in RequireAll. howto/auth.html: the login block.
#[test]
fn docs_login() {
    let login = Input { auth_file: "/usr/local/apache/passwd/passwords", auth_name: "Restricted Files", ..Input::default() };
    let head = ["AuthType Basic", "AuthName \"Restricted Files\"", "AuthBasicProvider file", "AuthUserFile \"/usr/local/apache/passwd/passwords\""];
    assert_eq!(rules(login)[..4], head);
    assert_eq!(rules(login)[4..], ["Require valid-user"]);
    assert_eq!(rules(Input { allow_ips: "127.0.0.1", ..login })[4..], ["<RequireAll>", "Require valid-user", "Require ip 127.0.0.1", "</RequireAll>"]);
}

/// mod/core.html (ErrorDocument), mod/mod_dir.html (FallbackResource), mod/mod_deflate.html,
/// mod/mod_expires.html (wildcard types, "access plus 1 month"), mod/core.html (Options).
#[test]
fn docs_other_directives() {
    let r = rules(Input { error_pages: "404 /errors/bad_urls.php", spa_fallback: "/index.php", compress: true, cache_media: "1-month", cache_code: "1-week", hide_listings: true, ..Input::default() });
    for line in [
        "ErrorDocument 404 \"/errors/bad_urls.php\"",
        "FallbackResource \"/index.php\"",
        "AddOutputFilterByType DEFLATE text/html text/plain text/xml text/css text/javascript application/javascript application/json application/xml image/svg+xml",
        "ExpiresActive On",
        "ExpiresByType image/* \"access plus 1 month\"",
        "ExpiresByType text/css \"access plus 1 week\"",
        "Options -Indexes",
    ] {
        assert!(r.iter().any(|l| l == line), "{line}: {r:?}");
    }
}

/// rewrite/remapping.html, "Forcing HTTPS" and "Behind a load balancer": the conditions are the
/// documented ones. The documented rule, "^(.*)" to "https://%{SERVER_NAME}$1", loses the slash in
/// an .htaccess (Apache 2.4.72 answers /foo with https://example.comfoo), so %{REQUEST_URI} is used.
#[test]
fn docs_https() {
    let https = Input { force_https: true, ..Input::default() };
    assert_eq!(rules(https), ["RewriteEngine On", "RewriteCond \"%{HTTPS}\" !=on", "RewriteCond \"%{HTTP_HOST}\" \"^([^:]+)\"", "RewriteRule \"^\" \"https://%1%{REQUEST_URI}\" [R=301,L]"]);
    let proxy = rules(Input { behind_proxy: true, redirect_code: "302", ..https });
    assert_eq!(proxy[1], "RewriteCond \"%{HTTP:X-Forwarded-Proto}\" =http [NC]");
    assert!(proxy[3].ends_with("[R=302,L]"));
}

// ---- Known answers from Apache 2.4.72 (Debian 13), which ran these files ----
// The answers in the comments are what Apache sent; see the notes of this tool.

/// "/a b?x=%20y" on http gave https://example.com/a%20b?x=%20y in one step, also for www.
#[test]
fn apache_https_and_www() {
    let www = Input { force_https: true, host: "www", ..Input::default() };
    assert_eq!(
        rules(www)[1..],
        [
            "RewriteCond \"%{HTTPS}\" !=on [OR]",
            "RewriteCond \"%{HTTP_HOST}\" \"!^www\\.\" [NC]",
            "RewriteCond \"%{HTTP_HOST}\" \"^(?:www\\.)?([^:]+)\" [NC]",
            "RewriteRule \"^\" \"https://www.%1%{REQUEST_URI}\" [R=301,L]",
        ]
    );
    // With a domain, shop.example.com only gets HTTPS.
    let r = rules(Input { domain: "https://www.Example.com/", ..www });
    assert_eq!(r[2], "RewriteCond \"%{HTTP_HOST}\" \"^example\\.com(?::[0-9]+)?$\" [NC]");
    assert_eq!(r[4], "RewriteRule \"^\" \"https://www.example.com%{REQUEST_URI}\" [R=301,L]");
    assert_eq!(r[7], "RewriteRule \"^\" \"https://%1%{REQUEST_URI}\" [R=301,L]");
    // Without HTTPS the scheme and port stay.
    let r = rules(Input { host: "non-www", ..Input::default() });
    assert_eq!(
        r[1..],
        ["RewriteCond \"%{HTTP_HOST}\" \"^www\\.\" [NC]", "RewriteCond \"%{REQUEST_SCHEME}://%{HTTP_HOST}\" \"^(https?://)(?:www\\.)?(.+)$\" [NC]", "RewriteRule \"^\" \"%1%2%{REQUEST_URI}\" [R=301,L]"]
    );
}

/// Redirect and RedirectMatch compare the decoded path. RedirectMatch sends "%20" as %2520, but a
/// space as %20 and ü as %c3%bc; %2F and # need RewriteRule. "/old/x" to "/" with Redirect gave "//x".
#[test]
fn apache_encoding() {
    assert_eq!(redirects("\"/my page\" /new").0, "RedirectMatch 301 \"^/my page/?$\" \"/new\"");
    assert_eq!(redirects("/my%20page /new").0, "RedirectMatch 301 \"^/my page/?$\" \"/new\"");
    assert_eq!(redirects("/%C3%BCber-uns /a.b").0, "RedirectMatch 301 \"^/über-uns/?$\" \"/a.b\"");
    assert_eq!(redirects("/old \"/über uns\"").0, "RedirectMatch 301 \"^/old/?$\" \"/über uns\"");
    assert_eq!(redirects("/old /%C3%BCber%20uns?q=%20x").0, "RedirectMatch 301 \"^/old/?$\" \"/über uns?q=%20x\"");
    assert_eq!(redirects("/old /a%2Fb").0, "RewriteEngine On\nRewriteRule \"^old/?$\" \"/a\\%2Fb\" [R=301,L,NE]");
    assert_eq!(redirects("/old /b#top").1.matches("comment").count(), 0);
    assert_eq!(redirects("/old /b#top").0, "RewriteEngine On\nRewriteRule \"^old/?$\" \"/b#top\" [R=301,L,NE,QSD]");
    refused("/old/* /b#top", "cannot have a #");
    refused("/old/* /a%2Fb", "cannot have a #");
    assert_eq!(redirects("/old/* /n%C3%BC/*").0, "Redirect 301 \"/old\" \"/n%C3%BC\"");
    assert_eq!(redirects("/old/* /*").0, "RedirectMatch 301 \"^/old(?:/+(.*))?$\" \"/$1\"");
    assert_eq!(redirects("/a+b(c) /d$e").0, "RedirectMatch 301 \"^/a\\+b\\(c\\)/?$\" \"/d\\$e\"");
}

/// Redirect cannot see the query. "RedirectMatch ^/index\.html$ /" goes in circles, because it also
/// fires when Apache looks for the index file of /; THE_REQUEST is what the browser sent.
#[test]
fn apache_query_and_index() {
    assert_eq!(redirects("/page.php?id=5 /new").0, "RewriteEngine On\nRewriteCond \"%{QUERY_STRING}\" \"^id=5$\"\nRewriteRule \"^page\\.php/?$\" \"/new\" [R=301,L,NE,QSD]");
    assert_eq!(redirects("/?p=123 /post").0, "RewriteEngine On\nRewriteCond \"%{QUERY_STRING}\" \"^p=123$\"\nRewriteRule \"^$\" \"/post\" [R=301,L,NE,QSD]");
    assert_eq!(redirects("/index.html /").0, "RewriteEngine On\nRewriteCond \"%{THE_REQUEST}\" \"^[^?]*/index\\.html/?[\\s?]\"\nRewriteRule \"^index\\.html/?$\" \"/\" [R=301,L,NE]");
}

/// Without <If> a blocked visitor gets Apache's plain message; without REDIRECT_STATUS the HTTPS
/// rule sends the error page on, so that no login window opens.
#[test]
fn apache_error_page_for_blocked() {
    let input = Input { force_https: true, auth_file: "/srv/.htpasswd", error_pages: "401 /err/401.html\n403 /403.html\n404 /404.html", ..Input::default() };
    let text = rules(input).join("\n");
    assert!(text.contains("<If \"%{REQUEST_URI} == '/err/401.html'\">\nRequire all granted\n</If>\nRewriteEngine On\nRewriteCond \"%{ENV:REDIRECT_STATUS}\" \"^$\"\n"), "{text}");
    assert!(!text.contains("== '/403.html'") && !text.contains("<Files"));
    let r = build(Input { block_ips: "192.0.2.1", error_pages: "403 /index.php", ..Input::default() });
    assert!(!r.htaccess.contains("<If") && !r.htaccess.contains("<Files"));
    assert!(r.notes.join("\n").contains("so it stays blocked"));
}

/// Apache refuses to serve the folder for any other code from 400 to 599.
#[test]
fn apache_error_codes() {
    let codes = "400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,421,422,423,424,426,428,429,431,451,500,501,502,503,504,505,506,507,508,510,511";
    let line = format!("{codes} /e.html");
    assert_eq!(rules(Input { error_pages: &line, ..Input::default() }).len(), 38);
    for bad in ["418", "499", "425", "509", "200", "301", "600", "4"] {
        let line = format!("{bad} /e.html");
        assert!(error(Input { error_pages: &line, ..Input::default() }).contains("is not an error code"), "{bad}");
    }
}

// ---- Input that a person could mean in two ways ----

#[test]
fn page_or_folder() {
    let (text, notes) = redirects("/blog /news");
    assert_eq!(text, "RedirectMatch 301 \"^/blog/?$\" \"/news\"");
    assert!(notes.contains("not pages below it: /blog. For a folder with everything in it write /old/* /new/*"), "{notes}");
    let (text, notes) = redirects("/blog/* /news");
    assert_eq!(text, "RedirectMatch 301 \"^/blog(?:/.*)?$\" \"/news\"");
    assert!(notes.contains("Every page below goes to one single address: /blog/* to /news"), "{notes}");
    refused("/blog /news/*", "Write /blog/* as the old address");
}

#[test]
fn home_page_or_whole_site() {
    refused("/ https://new.example/", "/ can be the home page or the whole site. Write /* for every page, such as \"/* https://new.example/*\", or /$");
    refused("https://old.example https://new.example", "can be the home page or the whole site");
    assert_eq!(redirects("/$ https://new.example/").0, "RedirectMatch 301 \"^/$\" \"https://new.example/\"");
    let (text, notes) = redirects("/ /home");
    assert_eq!(text, "RedirectMatch 301 \"^/$\" \"/home\"");
    assert!(notes.contains("/ is the home page only"), "{notes}");
}

#[test]
fn domain_or_path() {
    for bad in ["/a example.com", "/a example.com/b", "/a www.example.com", "example.com/a /b", "/a localhost:80/b"] {
        refused(bad, "can be a domain or a path");
    }
    let (text, notes) = redirects("old.html new.html");
    assert_eq!(text, "RedirectMatch 301 \"^/old\\.html/?$\" \"/new.html\"");
    assert!(notes.contains("A slash was added in front"), "{notes}");
    let (text, notes) = redirects("https://example.com/a /b");
    assert_eq!(text, "RedirectMatch 301 \"^/a/?$\" \"/b\"");
    assert!(notes.contains("works on every domain"), "{notes}");
}

#[test]
fn how_many_addresses() {
    refused("/my page /new", "put it in quotes or write %20");
    refused("/a,/b", "only one address found");
    refused("/a, /b", "comma or semicolon in /a,");
    refused("/a /b /c", "3 words found");
    refused("/a 301", "one address is missing");
    refused("/a", "only one address found");
    refused("/a /b 307", "307 is not supported");
    refused("\"/a /b", "not closed");
    refused("Redirect 301 /a /b", "leave out the directive");
    assert_eq!(redirects("301 /a /b").0, redirects("/a -> /b").0);
    let (text, notes) = redirects("/a /b #top");
    assert_eq!(text, "RedirectMatch 301 \"^/a/?$\" \"/b\"");
    assert!(notes.contains("read as a comment and left out: #top"), "{notes}");
}

#[test]
fn pattern_or_text() {
    for bad in ["^/a$ /b", "/a(.*) /b", "/a/.* /b", "/a$ /b"] {
        refused(bad, "looks like a regular expression");
    }
    for bad in ["/user/{id} /b", "/user/:id /b", "/a /b/$1", "/a /b?x=$1", "/a /b/{id}"] {
        refused(bad, "has a placeholder");
    }
    refused("/a*/b /c", "a * only works at the end");
    refused("/a#b /c", "the part after #");
    refused("/a/../b /c", ". or .. part");
    refused("//a /c", "two slashes");
    refused("/50% /c", "write %25");
    refused("/%FF /c", "not UTF-8");
    assert!(redirects("/go?to=https://example.com /x").0.contains("^to=https://example\\.com$"));
}

#[test]
fn ip_readings() {
    let notes = |ips: &str| build(blocked(ips)).notes.join("\n");
    assert!(notes("192.0.2").contains("Read as all addresses that begin with it: 192.0.2 as 192.0.2.0/24"));
    assert!(notes("192.0.*.*").contains("192.0.*.* as 192.0.0.0/16"));
    assert!(notes("203.0.113.77/24").contains("203.0.113.77/24 as 203.0.113.0/24"));
    assert!(notes("203.0.113.0").contains("Read as one single address: 203.0.113.0"));
    assert!(notes("192.168.1.5").contains("private or local network"));
    for (bad, message) in [
        ("10", "such as 10.0.0.0/8"),
        ("1,500", "1 is not an IP address"),
        ("203.0.113.1-203.0.113.9", "Ranges with a dash"),
        ("203.0.113.0 255.255.255.0", "looks like a netmask"),
        ("0.0.0.0/0", "means every address"),
        ("::/0", "means every address"),
        ("203.0.113.0/33", "at most 32"),
        ("203.0.113.0/255.0.255.0", "has gaps"),
        ("::ffff:1.2.3.4", "Write 1.2.3.4"),
        ("010.1.2.3", "not an IP address"),
        ("1.2.3.4:80", "without port"),
        ("256.1.1.1", "not an IP address"),
        ("example.com", "Names of hosts"),
        ("1.2.3.*.5", "not an IP address"),
        ("*", "not an IP address"),
        ("fe80::1%eth0", "not an IP address"),
        ("-1", "not an IP address"),
    ] {
        let e = error(blocked(bad));
        assert!(e.contains(message), "{bad}: {e}");
    }
}

#[test]
fn error_page_or_text() {
    let pages = |text: &'static str| Input { error_pages: text, ..Input::default() };
    let r = build(pages("404 404.html"));
    assert!(r.htaccess.contains("ErrorDocument 404 \"/404.html\"") && r.notes[0].contains("shows the name of the error page as text"));
    for same in ["404: /404.html", "404=/404.html", "404 -> /404.html", "ErrorDocument 404 /404.html"] {
        assert_eq!(rules(pages(same)), ["ErrorDocument 404 \"/404.html\""], "{same}");
    }
    assert_eq!(rules(pages("500, 502 503 \"/my page.html\"")).len(), 3);
    assert!(build(pages("500 \"/my page.html\"")).htaccess.contains("\"/my%20page.html\""));
    for (bad, message) in [
        ("404 Forbidden!", "can be a page or a text"),
        ("404 Not found here", "texts are not supported"),
        ("404", "no page found"),
        ("/404.html", "no error code found"),
        ("404.html /404.html", "no error code found"),
        ("4xx /e.html", "no error code found"),
        ("401 https://example.com/401.html", "must be on this site"),
        ("404 /my page.html", "in quotes"),
        ("404 /a.html\n404 /b.html", "already has another page"),
    ] {
        let e = error(pages(bad));
        assert!(e.contains(message), "{bad}: {e}");
    }
    assert!(build(pages("404 https://example.com/x")).notes[0].contains("instead of the error code"));
}

#[test]
fn password_file() {
    let file = |f: &'static str| Input { auth_file: f, ..Input::default() };
    for bad in [".htpasswd", "~/.htpasswd", "C:htpasswd", "home/user/.htpasswd", "\\\\server\\x"] {
        assert!(error(file(bad)).contains("is not a full path"), "{bad}");
    }
    let secret = error(file("joe:$apr1$abc$defghi"));
    assert!(secret.contains("not its path") && !secret.contains("defghi"), "{secret}");
    assert!(error(file("/home/user/")).contains("is a folder"));
    assert!(error(file("/a\"\nRequire all granted")).contains("not its path"));
    assert!(error(file("/a/${HOME}")).contains("cannot contain"));
    assert!(error(Input { auth_name: "Staff", ..Input::default() }).contains("only used with auth_file"));
    let r = build(file("C:\\Apache\\my pass\\.htpasswd"));
    assert!(r.htaccess.contains("AuthUserFile \"C:/Apache/my pass/.htpasswd\"") && r.notes[0].contains("Backslashes"));
    assert!(build(file("/.htpasswd")).notes.join("\n").contains("root of the server's disk"));
    assert!(build(file("/home/u/public_html/.htpasswd")).notes.join("\n").contains("inside the website"));
}

#[test]
fn domain_and_app() {
    for bad in ["example", "192.0.2.1", "example.com/shop", "münchen.example", "a b.com", "ftp://example.com", "-", "https://"] {
        let e = error(Input { domain: bad, ..Input::default() });
        assert!(e.starts_with("domain: "), "{bad}: {e}");
    }
    for bad in ["/", "true", "/app/", "https://example.com/index.html", "/index.html?x=1"] {
        let e = error(Input { spa_fallback: bad, ..Input::default() });
        assert!(e.contains("such as /index.html"), "{bad}: {e}");
    }
    assert!(build(Input { spa_fallback: "index.html", ..Input::default() }).htaccess.contains("FallbackResource \"/index.html\""));
}

// ---- Order, circles and the rest ----

#[test]
fn most_specific_first() {
    let (text, _) = redirects("/* https://n.example/*\n/a/* /b/*\n/a/c/* /d/*\n/a/x /y\n/a/x?q=1 /z\n/a/c/e/* /%C3%BC");
    let order: Vec<&str> = text.lines().filter(|l| l.starts_with("R") && !l.starts_with("RewriteE") && !l.starts_with("RewriteC")).collect();
    assert_eq!(
        order,
        ["RewriteRule \"^a/x/?$\" \"/z\" [R=301,L,NE,QSD]", "RedirectMatch 301 \"^/a/x/?$\" \"/y\"", "RedirectMatch 301 \"^/a/c/e(?:/.*)?$\" \"/ü\"", "Redirect 301 \"/a/c\" \"/d\"", "Redirect 301 \"/a\" \"/b\"", "Redirect 301 \"/\" \"https://n.example/\""]
    );
}

#[test]
fn circles() {
    for bad in ["/a /a", "/a /a/", "/a/ /a", "/a /b\n/b /a", "/a/* /a/b/*", "/blog/* /blog", "/a/* /b/*\n/b/* /a/*", "/* /soon.html", "/a /b\n/b /c\n/c /b", "/a /a?x=1", "/ /", "/* /*"] {
        refused(bad, "never arrives");
    }
    for good in ["/index.html /", "/a?x=1 /a", "/a?x=1 /a?x=2", "/a /ab", "/a /A", "/a/b /a", "/a/x/* /a/*"] {
        redirects(good);
    }
    let own = Input { domain: "example.com", redirects: "/a https://www.example.com/a", ..Input::default() };
    assert!(error(own).contains("never arrives"));
    let (_, notes) = redirects("/* https://example.com/*");
    assert!(notes.contains("If this .htaccess also serves example.com, the redirect there goes in circles"), "{notes}");
    assert!(redirects("/a /b\n/b /c").1.contains("/a leads to an address that is redirected again"));
    refused("/a /b\n/a/ /c", "lines 1 and 2: /a has two different targets");
    assert!(redirects("/a /b\n/a /b").1.contains("Repeated redirects were left out: 1"));
}

/// Nothing may break out of its quotes or its line.
#[test]
fn no_injection() {
    for bad in ["/a\"b /c", "/a%0Ab /c", "/a%22 /c", "/a\\b /c", "/a /c\\d", "/a javascript:alert(1)", "/a //evil.example", "/a /b%0d%0ax"] {
        error(moved(bad));
    }
    let r = build(moved("/a '/b\"c'\n"));
    assert!(!r.htaccess.contains("b\"c"), "{}", r.htaccess);
}

#[test]
fn values_and_limits() {
    assert_eq!(build(Input::default()).notes, ["No option is turned on, so this file does nothing yet."]);
    for (input, message) in [
        (Input { host: "example.com", ..Input::default() }, "host: example.com is not one of"),
        (Input { redirect_code: "307", ..Input::default() }, "redirect_code: 307"),
        (Input { cache_media: "30", ..Input::default() }, "cache_media: 30 is not one of"),
        (Input { cache_code: "1 year", ..Input::default() }, "cache_code: \"1 year\""),
        (Input { allow_ips: "10.0.0.5", block_ips: "10.0.0.0/8", ..Input::default() }, "it would never get in"),
    ] {
        assert!(error(input).contains(message), "{message}");
    }
    let lines = |n: usize| (0..n).map(|i| format!("/{i} /n{i}\n")).collect::<String>();
    assert_eq!(rules(moved(&lines(500))).len(), 500);
    refused(&lines(501), "at most 500 lines");
    let ips = |n: usize| (0..n).map(|i| format!("10.0.{}.{} ", i / 250, i % 250 + 1)).collect::<String>();
    build(blocked(&ips(500)));
    assert!(error(blocked(&ips(501))).contains("at most 500 addresses"));
    let long = format!("/{} /b", "ü".repeat(999));
    build(moved(&long));
    refused(&format!("/{} /b", "ü".repeat(1000)), "at most 2000 bytes");
    refused(&"é".repeat(25_001), "at most 50000 bytes");
    refused("/a\u{200b} /b", "U+200B");
    assert!(build(moved("\u{feff}/a /b\r\n\r\n# note\r\n/c /d")).htaccess.contains("^/c/?$"));
}

/// Behind a proxy Apache does not see the visitor's address: worth a warning.
#[test]
fn warnings() {
    let r = build(Input { force_https: true, behind_proxy: true, block_ips: "192.0.2.1", ..Input::default() }).notes.join("\n");
    assert!(r.contains("mod_remoteip") && r.contains("Test with 302 first") && r.contains("X-Forwarded-Proto: http"), "{r}");
    let r = build(Input { force_https: true, redirect_code: "302", ..Input::default() }).notes.join("\n");
    assert!(r.contains("(behind_proxy)") && !r.contains("301"), "{r}");
    let r = build(Input { spa_fallback: "/index.html", error_pages: "404 /404.html", ..Input::default() }).notes.join("\n");
    assert!(r.contains("hardly ever shown"), "{r}");
}
