use super::*;

fn file(input: Input) -> String {
    match generate(&input) {
        Ok(r) => r.robots_txt,
        Err(e) => panic!("{e}"),
    }
}

fn error(input: Input) -> String {
    match generate(&input) {
        Ok(r) => panic!("accepted: {}", r.robots_txt),
        Err(e) => e,
    }
}

fn blocked(paths: &str) -> Input<'_> {
    Input { disallow: paths, ..Input::default() }
}

/// The only path that comes out, and the notes.
fn one(path: &str) -> (String, String) {
    let r = generate(&blocked(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    let text = r.robots_txt.strip_prefix("User-agent: *\nDisallow: ").and_then(|t| t.strip_suffix('\n')).unwrap_or("").to_string();
    assert!(!text.contains('\n'), "{path}: {text}");
    (text, r.notes.join("\n"))
}

// ---- Known answers from outside this code ----

/// Google, "Create and submit a robots.txt file", first example and "disallow for several
/// crawlers" (developers.google.com/search/docs/crawling-indexing/robots/create-robots-txt).
#[test]
fn google_guide() {
    let input = Input { user_agent: "Googlebot", disallow: "/nogooglebot/", groups: "User-agent: *\nAllow: /", sitemaps: "https://www.example.com/sitemap.xml", ..Input::default() };
    assert_eq!(file(input), "User-agent: Googlebot\nDisallow: /nogooglebot/\n\nUser-agent: *\nAllow: /\n\nSitemap: https://www.example.com/sitemap.xml\n");
    let input = Input { block_crawlers: "Googlebot, AdsBot-Google", ..Input::default() };
    assert_eq!(file(input), "User-agent: Googlebot\nUser-agent: AdsBot-Google\nDisallow: /\n");
    assert_eq!(file(blocked("/")), "User-agent: *\nDisallow: /\n");
}

/// RFC 9309, 5.1. "*.gif$" gets the slash that the grammar in 2.2 demands, and the empty
/// group at the end gets its rule written out.
#[test]
fn rfc_simple_example() {
    let groups = "User-Agent: *\nDisallow: *.gif$\nDisallow: /example/\nAllow: /publications/\n\nUser-Agent: foobot\nDisallow:/\nAllow:/example/page.html\nAllow:/example/allowed.gif\n\nUser-Agent: barbot\nUser-Agent: bazbot\nDisallow: /example/page.html\n\nUser-Agent: quxbot\n";
    let expected = "User-agent: *\nDisallow: /*.gif$\nDisallow: /example/\nAllow: /publications/\n\nUser-agent: foobot\nDisallow: /\nAllow: /example/page.html\nAllow: /example/allowed.gif\n\nUser-agent: barbot\nUser-agent: bazbot\nDisallow: /example/page.html\n\nUser-agent: quxbot\nDisallow:\n";
    assert_eq!(file(Input { groups, ..Input::default() }), expected);
}

/// RFC 9309, 5.2.
#[test]
fn rfc_longest_match() {
    let input = Input { user_agent: "foobot", allow: "/example/page/", disallow: "/example/page/disallowed.gif", ..Input::default() };
    let lines: HashSet<String> = file(input).lines().map(String::from).collect();
    assert_eq!(lines, ["User-agent: foobot", "Allow: /example/page/", "Disallow: /example/page/disallowed.gif"].map(String::from).into());
}

/// RFC 9309, figure 4, column "Path to Match", and figures 5 and 6.
#[test]
fn rfc_percent_encoding() {
    for (path, expected) in [
        ("/foo/bar?baz=quz", "/foo/bar?baz=quz"),
        ("/foo/bar/ツ", "/foo/bar/%E3%83%84"),
        ("/foo/bar/%E3%83%84", "/foo/bar/%E3%83%84"),
        ("/foo/bar/%62%61%7A", "/foo/bar/baz"),
        ("/this/path/exactly$", "/this/path/exactly$"),
        ("/this/*/exactly", "/this/*/exactly"),
        ("/path/file-with-a-%2A.html", "/path/file-with-a-%2A.html"),
        ("/path/foo-%24", "/path/foo-%24"),
    ] {
        assert_eq!(one(path).0, expected);
    }
}

/// Computed with Python 3.13, urllib.parse.quote(path, safe="/").
#[test]
fn python_quote() {
    for (path, expected) in [
        ("/über uns/", "/%C3%BCber%20uns/"),
        ("/crème brûlée", "/cr%C3%A8me%20br%C3%BBl%C3%A9e"),
        ("/новости/", "/%D0%BD%D0%BE%D0%B2%D0%BE%D1%81%D1%82%D0%B8/"),
        ("/製品/一覧", "/%E8%A3%BD%E5%93%81/%E4%B8%80%E8%A6%A7"),
        ("/🎄/", "/%F0%9F%8E%84/"),
        ("/İstanbul/ß", "/%C4%B0stanbul/%C3%9F"),
    ] {
        let (text, notes) = one(path);
        assert_eq!(text, expected);
        assert!(notes.contains(expected), "{notes}");
    }
}

/// WordPress core writes these rules (do_robots() in wp-includes/functions.php).
#[test]
fn wordpress() {
    let input = Input { disallow: "/wp-admin/", allow: "/wp-admin/admin-ajax.php", sitemaps: "https://example.com/wp-sitemap.xml", ..Input::default() };
    let text = file(input);
    let mut lines: Vec<&str> = text.lines().collect();
    lines.sort_unstable();
    assert_eq!(lines, ["", "Allow: /wp-admin/admin-ajax.php", "Disallow: /wp-admin/", "Sitemap: https://example.com/wp-sitemap.xml", "User-agent: *"]);
}

/// Paths from the table "URL matching based on path values" in Google's robots.txt
/// specification: every form is written as it is there.
#[test]
fn google_path_table() {
    for path in ["/", "/*", "/$", "/fish", "/fish*", "/fish/", "/*.php", "/*.php$", "/fish*.php"] {
        assert_eq!(one(path).0, path);
    }
}

/// Python 3.13's urllib.robotparser and other old crawlers take the first rule that
/// matches: an exception has to come first, whichever way round.
#[test]
fn order_for_old_crawlers() {
    let input = Input { disallow: "/shop/", allow: "/shop/offers/", ..Input::default() };
    assert_eq!(file(input), "User-agent: *\nAllow: /shop/offers/\nDisallow: /shop/\n");
    let input = Input { disallow: "/shop/private/", allow: "/shop/", ..Input::default() };
    assert_eq!(file(input), "User-agent: *\nDisallow: /shop/private/\nAllow: /shop/\n");
}

// ---- Input that a person could mean in two ways ----

#[test]
fn ambiguous_input_is_refused() {
    for (path, message) in [
        ("/a,/b", "several paths or one path with a comma"),
        ("admin, private", "several paths or one path with a comma"),
        ("admin,private", "several paths or one path with a comma"),
        ("/a /b", "looks like several paths"),
        ("- /a", "looks like several paths"),
        ("/a; /b", "looks like several paths"),
        ("/a\\n/b", "a real line break"),
        ("https://example.com", "home page or the whole site"),
        ("https://example.com/", "home page or the whole site"),
        ("example.com/admin", "could be an address or a path"),
        ("www.example.com", "could be an address or a path"),
        (".pdf", "or /*.pdf$ for every address"),
        ("?sort=", "write /*?sort= and on another line /*&sort="),
        ("all", "/all for the page"),
        ("None", "leave the field empty"),
        ("/user/:id/edit", "placeholder"),
        ("/user/[id]", "placeholder"),
        ("/user/{id}", "use * for a part that varies"),
        ("/(a|b)/", "not regular expressions"),
        ("/page#top", "# starts a comment"),
        ("/100%/", "write %25"),
        ("\"/admin/\"", "quotation marks"),
        ("'/admin/'", "quotation marks"),
        ("//cdn/x", "one slash"),
        ("../x", "start with /"),
        ("/a/../b", "crawlers resolve them"),
        ("ftp://example.com/a", "must start with https://"),
        ("/a\u{200b}b", "U+200B"),
        ("Allow: /a", "this line starts with allow:"),
        ("https://a.example.com/x\nhttps://b.example.com/x", "one file per site"),
    ] {
        let e = error(blocked(path));
        assert!(e.contains(message), "{path}: {e}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    for (path, expected, note) in [
        ("admin", "/admin", "a slash was added"),
        ("*.pdf$", "/*.pdf$", "a slash was added"),
        ("/admin", "/admin", "also blocks /admin.html"),
        ("/my folder/", "/my%20folder/", "percent-encoding"),
        ("https://Shop.example.com/cart/", "/cart/", "for shop.example.com alone"),
        ("https://example.com?x=1", "/?x=1", "for example.com alone"),
        ("/admin/ # old", "/admin/", "Comments"),
        ("Disallow: /admin/", "/admin/", ""),
        ("/admin/.*", "/admin/.*", "not regular expressions"),
        ("/a/**/b/", "/a/*/b/", "Several *"),
        ("/a$b/", "/a$b/", "only as the last character"),
        ("/cafe\u{301}/", "/cafe%CC%81/", "separate character"),
        ("/", "/", "blocks the whole site"),
        ("/products,list/", "/products,list/", ""),
        ("/don't/", "/don't/", ""),
        ("/x/\n/x/", "/x/", "Entered twice"),
    ] {
        let (text, notes) = one(path);
        assert_eq!(text, expected);
        assert!(notes.contains(note), "{path}: {notes}");
        assert!(!note.is_empty() || notes.is_empty(), "{path}: {notes}");
    }
    let r = generate(&blocked("/a/, /b/")).unwrap();
    assert_eq!(r.robots_txt, "User-agent: *\nDisallow: /a/\nDisallow: /b/\n");
    assert!(r.notes[0].contains("several paths, separated by commas"), "{:?}", r.notes);
}

#[test]
fn crawler_name_readings() {
    let with = |user_agent| Input { user_agent, disallow: "/a/", ..Input::default() };
    for (name, message) in [
        ("Google", "Use Googlebot"),
        ("ChatGPT", "GPTBot"),
        ("all", "* (all crawlers)"),
        ("Googlebot bingbot", "contains a space"),
        ("Google*", "cannot stand for a part"),
        ("Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)", "full identification"),
        ("/admin/", "paths belong in disallow"),
        ("Gööglebot", "not a crawler name"),
        ("123", "not a crawler name"),
        ("Disallow: /a", "only crawler names"),
    ] {
        let e = error(with(name));
        assert!(e.contains(message), "{name}: {e}");
    }
    let r = generate(&with("Googlebot/2.1; MJ12bot\nUser-agent: googlebot")).unwrap();
    assert_eq!(r.robots_txt, "User-agent: Googlebot\nUser-agent: MJ12bot\nDisallow: /a/\n");
    let notes = r.notes.join("\n");
    for part in ["version was left out", "documentation gives it: MJ12bot", "written once: googlebot"] {
        assert!(notes.contains(part), "{notes}");
    }
}

#[test]
fn sitemaps() {
    let with = |sitemaps| Input { sitemaps, ..Input::default() };
    assert_eq!(
        file(with("Sitemap: https://example.com/a.xml, http://example.com:8080/b.xml?x=1&y=2\nHTTPS://Example.com/ü.xml")),
        "User-agent: *\nDisallow:\n\nSitemap: https://example.com/a.xml\nSitemap: http://example.com:8080/b.xml?x=1&y=2\nSitemap: HTTPS://Example.com/%C3%BC.xml\n"
    );
    assert!(file(with("https://example.com?sitemap=1")).ends_with("Sitemap: https://example.com/?sitemap=1\n"));
    for (url, message) in [
        ("/sitemap.xml", "https://example.com/sitemap.xml"),
        ("sitemap.xml", "full address"),
        ("example.com/sitemap.xml", "https:// or http:// in front"),
        ("https://example.com", "home page"),
        ("https://sitemap.xml", "home page"),
        ("https://example.com/", "home page"),
        ("https://example.com/a.xml,https://example.com/b.xml", "one address per line"),
        ("https://user:pw@example.com/a.xml", "user name and password"),
        ("https://müller.de/a.xml", "xn--"),
        ("https:///a.xml", "not a valid domain"),
        ("https://exam_ple..com/a.xml", "not a valid domain"),
        ("https://example.com:0/a.xml", "not a valid domain"),
        ("https://example.com/*.xml", "without quotes, *"),
        ("ftp://example.com/a.xml", "must start with https://"),
        ("https://example.com/a.xml#b", "starts a comment"),
    ] {
        let e = error(with(url));
        assert!(e.contains(message), "{url}: {e}");
    }
}

#[test]
fn delays() {
    let with = |crawl_delay| Input { crawl_delay, ..Input::default() };
    assert_eq!(file(with("10")), "User-agent: *\nDisallow:\nCrawl-delay: 10\n");
    assert_eq!(file(with("5 seconds")), file(with("5s")));
    assert_eq!(file(with("0")), "User-agent: *\nDisallow:\n");
    assert!(generate(&with("3600")).unwrap().notes.join("\n").contains("at most 24 pages a day"));
    for bad in ["3601", "1.5", "1,5", "1,000", "-1", "+5", "5 min", "500ms", "1e3", "ten", "٥"] {
        assert!(error(with(bad)).contains("whole seconds from 1 to 3600"), "{bad}");
    }
}

#[test]
fn group_text() {
    let with = |groups| Input { groups, ..Input::default() };
    for (groups, message) in [
        ("Disallow: /a", "above the first User-agent line"),
        ("GPTBot: /", "not a known field"),
        ("GPTBot", "not a robots.txt line"),
        ("User-agent: a\nDisalow: /a", "not a known field"),
        ("User-agent: a\nNoindex: /a", "robots meta tag"),
        ("User-agent:\nDisallow: /a", "name is missing"),
        ("User-agent: a\nAllow:", "write a path after Allow"),
        // A person sees an empty group for a, crawlers see one group for both.
        ("User-agent: a\n\nUser-agent: b\nDisallow: /x", "groups, line 3: a has no Allow or Disallow line"),
        ("User-agent: a\nCrawl-delay: 5\nUser-agent: b\nDisallow: /x", "a has no Allow or Disallow line"),
        ("User-agent: a\nDisallow: /x\nUser-agent: A\nDisallow: /y", "is in two groups"),
        ("User-agent: a\nDisallow: /x\nAllow: /x*", "both allowed and disallowed"),
        ("User-agent: a\nCrawl-delay: 5\nCrawl-delay: 6", "already has a Crawl-delay"),
        ("User-agent: a\nDisallow: /x\r\nbad", "groups, line 3"),
    ] {
        let e = error(with(groups));
        assert!(e.contains(message), "{groups}: {e}");
    }
    // Comments between the names are no gap; CR alone ends a line.
    let text = "\u{feff}# my file\rUSER-AGENT : a # first\r\n# and\nuser-agent: b\n\nDisallow : /x/\nCrawl-delay: 5\nSitemap: https://example.com/s.xml\nDisallow: /y/\n";
    assert_eq!(file(with(text)), "User-agent: a\nUser-agent: b\nDisallow: /x/\nDisallow: /y/\nCrawl-delay: 5\n\nSitemap: https://example.com/s.xml\n");
    assert_eq!(file(with("User-agent: a\nDisallow:\n\nUser-agent: b\nDisallow: /x/")), "User-agent: a\nDisallow:\n\nUser-agent: b\nDisallow: /x/\n");
}

#[test]
fn conflicts() {
    for (allow, disallow) in [("/a", "/a"), ("/a*", "/a"), ("/a*$", "/a"), ("/", "/*"), ("a", "/a"), ("/%61", "/a")] {
        let e = error(Input { allow, disallow, ..Input::default() });
        assert!(e.contains("both allowed and disallowed"), "{e}");
    }
    file(Input { allow: "/a$", disallow: "/a", ..Input::default() });
    for input in [
        Input { disallow: "/a", groups: "User-agent: *\nDisallow: /b", ..Input::default() },
        Input { user_agent: "GPTBot", disallow: "/a", block_crawlers: "gptbot", ..Input::default() },
        Input { groups: "User-agent: GPTBot\nDisallow: /b", block_crawlers: "gptbot", ..Input::default() },
    ] {
        assert!(error(input).contains("is in two groups"));
    }
    assert!(error(Input { block_crawlers: "*", ..Input::default() }).contains("enter / in disallow"));
}

#[test]
fn notes_on_effects() {
    let notes = |i: Input| generate(&i).unwrap().notes.join("\n");
    let own_group = Input { disallow: "/admin/\n/tmp/", groups: "User-agent: Googlebot\nDisallow: /tmp/\nDisallow: /x/", ..Input::default() };
    assert!(notes(own_group).contains("Not blocked for Googlebot: /admin/."), "{}", notes(own_group));
    // Complete, blocked, or opened on purpose: nothing to say.
    for groups in ["User-agent: a\nDisallow: /x/\nDisallow: /admin/", "User-agent: a\nDisallow: /", "User-agent: a\nAllow: /", "User-agent: a\nDisallow:"] {
        assert_eq!(notes(Input { disallow: "/admin/", groups, ..Input::default() }), "");
    }
    assert!(notes(Input { allow: "/public/", ..Input::default() }).contains("also disallow /"));
    assert!(notes(Input { allow: "/public/", disallow: "/", ..Input::default() }).contains("home page is blocked too"));
    assert!(!notes(Input { allow: "/$", disallow: "/", ..Input::default() }).contains("home page is blocked"));
    assert!(notes(blocked("/")).contains("AdsBot-Google"));
    assert!(notes(Input::default()).contains("Nothing is blocked"));
}

#[test]
fn limits() {
    let paths = |n: usize| (0..n).map(|i| format!("/{i}/\n")).collect::<String>();
    assert_eq!(file(blocked(&paths(MAX_ENTRIES))).lines().count(), MAX_ENTRIES + 1);
    assert!(error(blocked(&paths(MAX_ENTRIES + 1))).contains("at most 1000"));
    assert!(error(blocked(&vec!["/a/"; MAX_ENTRIES + 1].join(", "))).contains("at most 1000"));
    let long = |n: usize| format!("/{}", "a".repeat(n - 1));
    assert_eq!(one(&long(MAX_PATH)).0.len(), MAX_PATH);
    assert!(error(blocked(&long(MAX_PATH + 1))).contains("at most 2000"));
    assert!(error(blocked(&format!("/{}", "é".repeat(334)))).contains("at most 2000"));
    assert!(error(blocked(&"/a".repeat(MAX_BYTES))).contains("at most 50000 bytes"));
    let names = |n: usize| vec!["ab"; n].join(",");
    assert!(error(Input { user_agent: &names(MAX_ENTRIES + 1), ..Input::default() }).contains("at most 1000"));
    assert!(error(Input { user_agent: &"a".repeat(MAX_NAME + 1), ..Input::default() }).contains("at most 100"));
    // Everything at its largest, in letters that grow when encoded.
    let line = format!("/{}/\n", "é".repeat(300));
    let many = |key: &str| (0..80).map(|i| format!("{key}/{i}{line}")).collect::<String>();
    let groups = format!("User-agent: a\n{}", many("Disallow: "));
    let e = error(Input { disallow: &many(""), allow: &many("/x"), sitemaps: &many("https://example.com"), groups: &groups, ..Input::default() });
    assert!(e.contains("500 KiB"), "{e}");
}

fn notes_of(input: Input) -> String {
    generate(&input).unwrap_or_else(|e| panic!("{e}")).notes.join("\n")
}

/// RFC 9309, section 2.2.3 and 5.2.
#[test]
fn rules_match_like_the_standard() {
    for (rule, address, want) in [
        ("/a", "/abc", true), ("/a/", "/a", false), ("/a$", "/a", true), ("/a$", "/ab", false), ("/*.gif$", "/x/y.gif", true),
        ("/*.gif$", "/x.gif?1", false), ("/this/*/exactly", "/this/a/b/exactly/1", true), ("/a*b*c", "/a1c2b", false), ("/a*a$", "/a", false), ("/*", "/", true),
    ] {
        assert_eq!(matches(rule, address), want, "{rule} {address}");
    }
}

#[test]
fn not_blocked_names_only_open_paths() {
    let of = |disallow: &str, groups: &str| notes_of(Input { disallow, groups, ..Input::default() });
    // Covered by the crawler's own, wider rule.
    let n = of("/admin/private/", "User-agent: Googlebot\nDisallow: /admin/");
    assert!(!n.contains("Not blocked"), "{n}");
    let n = of("/admin/private/", "User-agent: Googlebot\nDisallow: /admin/\nAllow: /admin/private/");
    assert!(n.contains("Not blocked for Googlebot: /admin/private/."), "{n}");
    let n = of("/a/\n/b/", "User-agent: Googlebot\nDisallow: /a/\n\nUser-agent: bingbot\nDisallow: /b/");
    assert!(n.contains("Not blocked for Googlebot: /b/. Not blocked for bingbot: /a/."), "{n}");
}

#[test]
fn a_dollar_before_a_star_is_another_rule() {
    let r = generate(&Input { disallow: "/a$\n/a$*", ..Input::default() }).unwrap();
    assert!(r.robots_txt.contains("Disallow: /a$\nDisallow: /a$*\n"), "{}", r.robots_txt);
    let n = notes_of(Input { disallow: "/blog", allow: "/*.html$", ..Input::default() });
    assert!(n.contains("unless an allowed path opens them"), "{n}");
}

#[test]
fn many_rules_stay_fast() {
    let disallow: String = (0..15_000).map(|i| format!("/*a*b{i}\n")).collect();
    let groups: String = (0..150).map(|g| format!("User-agent: bot{}\nDisallow: /*a*c\nDisallow: /x\n\n", "x".repeat(g + 1))).collect();
    let start = std::time::Instant::now();
    let _ = generate(&Input { disallow: &disallow, groups: &groups, ..Input::default() });
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}
