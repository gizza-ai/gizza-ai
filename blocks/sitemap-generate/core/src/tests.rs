use super::*;
use crate::address::address;
use crate::value::{lastmod, priority, value, Value};

fn make(url_list: &str) -> Result<Sitemap, String> {
    generate(&Input { url_list, ..Input::default() })
}

fn xml(url_list: &str) -> String {
    let s = make(url_list).unwrap_or_else(|e| panic!("{url_list}: {e}"));
    assert_eq!(s.files.len(), 1);
    s.files.into_iter().next().unwrap().xml
}

/// The addresses in the result, unescaped.
fn locs(url_list: &str) -> Vec<String> {
    let text = xml(url_list);
    text.split("<loc>").skip(1).map(|t| t.split("</loc>").next().unwrap().replace("&apos;", "'").replace("&amp;", "&")).collect()
}

fn notes(url_list: &str) -> String {
    make(url_list).unwrap_or_else(|e| panic!("{url_list}: {e}")).notes.join("\n")
}

fn error(url_list: &str) -> String {
    match make(url_list) {
        Err(e) => e,
        Ok(s) => panic!("{url_list} gave {s:?}"),
    }
}

/// Without the white space between tags.
fn compact(xml: &str) -> String {
    xml.lines().map(str::trim).collect()
}

// Source: the sample with five addresses in sitemaps.org/protocol.html, "Sample XML Sitemap".
#[test]
fn protocol_sample() {
    let sample = r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
   <url>
      <loc>http://www.example.com/</loc>
      <lastmod>2005-01-01</lastmod>
      <changefreq>monthly</changefreq>
      <priority>0.8</priority>
   </url>
   <url>
      <loc>http://www.example.com/catalog?item=12&amp;desc=vacation_hawaii</loc>
      <changefreq>weekly</changefreq>
   </url>
   <url>
      <loc>http://www.example.com/catalog?item=73&amp;desc=vacation_new_zealand</loc>
      <lastmod>2004-12-23</lastmod>
      <changefreq>weekly</changefreq>
   </url>
   <url>
      <loc>http://www.example.com/catalog?item=74&amp;desc=vacation_newfoundland</loc>
      <lastmod>2004-12-23T18:00:15+00:00</lastmod>
      <priority>0.3</priority>
   </url>
   <url>
      <loc>http://www.example.com/catalog?item=83&amp;desc=vacation_usa</loc>
      <lastmod>2004-11-23</lastmod>
   </url>
</urlset>"#;
    let list = "http://www.example.com/ 2005-01-01 monthly 0.8
http://www.example.com/catalog?item=12&desc=vacation_hawaii weekly
http://www.example.com/catalog?item=73&desc=vacation_new_zealand,2004-12-23,weekly
http://www.example.com/catalog?item=74&desc=vacation_newfoundland\t0.3\t2004-12-23T18:00:15+00:00
\"http://www.example.com/catalog?item=83&desc=vacation_usa\";lastmod=2004-11-23";
    assert_eq!(compact(&xml(list)), compact(sample));
}

// Source: sitemaps.org/protocol.html, "Entity Escaping": the ümlat address in UTF-8, and the
// ISO-8859-1 form, which is already encoded and must stay.
#[test]
fn protocol_escaping() {
    assert!(xml("http://www.example.com/ümlat.php&q=name").contains("<loc>http://www.example.com/%C3%BCmlat.php&amp;q=name</loc>"));
    assert!(xml("http://www.example.com/%C3%BCmlat.php&q=name").contains("<loc>http://www.example.com/%C3%BCmlat.php&amp;q=name</loc>"));
    assert_eq!(locs("http://www.example.com/%FCmlat.php&q=name"), ["http://www.example.com/%FCmlat.php&q=name"]);
    // The table of the same section: ' is &apos;.
    assert!(xml("http://www.example.com/it's").contains("<loc>http://www.example.com/it&apos;s</loc>"));
}

// Source: the sample in sitemaps.org/protocol.html, "Sample XML Sitemap Index", with our file
// names and without lastmod.
#[test]
fn protocol_index() {
    let s = generate(&Input { url_list: "http://www.example.com/a\nhttp://www.example.com/b\nhttp://www.example.com/c", sitemap_url: "http://www.example.com/sitemap.xml", max_urls: 2, ..Input::default() }).unwrap();
    assert_eq!(
        compact(&s.files[0].xml),
        r#"<?xml version="1.0" encoding="UTF-8"?><sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><sitemap><loc>http://www.example.com/sitemap-1.xml</loc></sitemap><sitemap><loc>http://www.example.com/sitemap-2.xml</loc></sitemap></sitemapindex>"#
    );
    let summary: Vec<_> = s.files.iter().map(|f| (f.name.as_str(), f.kind, f.entries)).collect();
    assert_eq!(summary, [("sitemap.xml", "index", 2), ("sitemap-1.xml", "sitemap", 2), ("sitemap-2.xml", "sitemap", 1)]);
    assert!(s.files.iter().all(|f| f.bytes == f.xml.len()));
    assert!(s.files[2].xml.contains("/c</loc>") && !s.files[2].xml.contains("/b</loc>"));
}

// Source: Python 3.13, urllib.parse.quote(text, safe="/?=&%-._~!$'()*+,;:@").
#[test]
fn percent_encoding() {
    for (path, expected) in [
        ("/日本語/ページ", "/%E6%97%A5%E6%9C%AC%E8%AA%9E/%E3%83%9A%E3%83%BC%E3%82%B8"),
        ("/😀?q=ß", "/%F0%9F%98%80?q=%C3%9F"),
        ("/f?filter[]=a|b", "/f?filter%5B%5D=a%7Cb"),
        ("/a^b`c{d}", "/a%5Eb%60c%7Bd%7D"),
        ("/100%25/é", "/100%25/%C3%A9"),
    ] {
        assert_eq!(address(&format!("https://example.com{path}")).unwrap().path, expected);
    }
    assert_eq!(locs("\"https://example.com/über uns.html\" 0.5"), ["https://example.com/%C3%BCber%20uns.html"]);
}

// Source: Python 3.13, "bücher.example".encode("idna"), "例え.テスト".encode("idna") and
// "παράδειγμα.δοκιμή" from IANA's list of test domains.
#[test]
fn international_domains() {
    assert_eq!(locs("https://Bücher.example/"), ["https://xn--bcher-kva.example/"]);
    assert_eq!(locs("https://例え.テスト/"), ["https://xn--r8jz45g.xn--zckzah/"]);
    assert_eq!(locs("https://παράδειγμα.δοκιμή/"), ["https://xn--hxajbheg2az3al.xn--jxalpdlp/"]);
}

// Source: W3C NOTE-datetime, "Formats" and "Examples". The time without seconds gets :00,
// because xsd:dateTime in the official sitemap.xsd has no shorter form.
#[test]
fn w3c_datetime() {
    for (text, expected) in [
        ("1997-07-16", "1997-07-16"),
        ("1997-07-16T19:20+01:00", "1997-07-16T19:20:00+01:00"),
        ("1997-07-16T19:20:30+01:00", "1997-07-16T19:20:30+01:00"),
        ("1997-07-16T19:20:30.45+01:00", "1997-07-16T19:20:30.45+01:00"),
        ("1994-11-05T08:15:30-05:00", "1994-11-05T08:15:30-05:00"),
        ("1994-11-05t13:15:30z", "1994-11-05T13:15:30Z"),
    ] {
        assert_eq!(lastmod(text).as_deref(), Ok(expected));
    }
    // Valid there, but not for the schema.
    assert!(lastmod("1997").unwrap_err().contains("only a year"));
    assert!(lastmod("1997-07").unwrap_err().contains("has no day"));
}

// Source: the Gregorian rule in ISO 8601 (1900 is no leap year, 2000 is one).
#[test]
fn days_that_exist() {
    for ok in ["2024-02-29", "2000-02-29", "2026-02-28", "2026-04-30", "2026-12-31"] {
        assert_eq!(lastmod(ok).as_deref(), Ok(ok));
    }
    for bad in ["2026-02-29", "1900-02-29", "2100-02-29", "2026-04-31", "2026-01-00", "2026-01-32"] {
        assert!(lastmod(bad).unwrap_err().contains("does not exist"), "{bad}");
    }
    for bad in ["2026-13-01", "2026-00-10", "0026-01-01", "2026-1-5", "20260131", "31.01.2026", "01/02/2026", "2026/01/31", "", "2026-01-31T", "é", "２０２６-01-31", "today"] {
        assert!(lastmod(bad).is_err(), "{bad}");
    }
    for bad in ["14:30", "14:30:00", "24:00:00Z", "14:60Z", "14:30:60Z", "14:30:00+0100", "14:30:00+15:00", "14:30:00+14:30", "14Z", "14:30:00.Z", "14:30:00:00Z", "14:30:00Z1"] {
        assert!(lastmod(&format!("2026-01-31T{bad}")).is_err(), "{bad}");
    }
    assert!(lastmod("2026-01-31T14:30:00").unwrap_err().contains("needs its time zone"));
    assert!(lastmod("2026-01-31 14:30").unwrap_err().contains("join date and time with T"));
}

// Source: tPriority in the official sitemap.xsd: a decimal from 0.0 to 1.0.
#[test]
fn priorities() {
    for (text, expected) in [("0", "0.0"), ("1", "1.0"), ("0.0", "0.0"), ("1.00", "1.0"), (".5", "0.5"), ("0.85", "0.85"), ("0.10", "0.1"), ("0.0001", "0.0001")] {
        assert_eq!(priority(text).as_deref(), Ok(expected));
    }
    for bad in ["1.1", "-0.1", "2", "0,8", "80%", "1e-1", "0.30000000000000004", ".", "", "+0.5", "NaN", "½", "1.0001"] {
        assert!(priority(bad).is_err(), "{bad}");
    }
}

#[test]
fn values_by_form() {
    assert_eq!(value("Weekly"), Ok(Value::Changefreq("weekly")));
    assert_eq!(value("priority=1"), Ok(Value::Priority("1.0".into())));
    assert!(value("annually").unwrap_err().contains("yearly"));
    assert!(value("today").unwrap_err().contains("such as 2026-01-31"));
    assert!(value("page.html").unwrap_err().contains("%20"));
    assert!(value("1.5").unwrap_err().contains("0.0 to 1.0"));
}

#[test]
fn defaults_and_own_values() {
    let input = Input { url_list: "https://example.com/ 1.0\nhttps://example.com/a 2026-01-31 never", lastmod: "2025-12-24", changefreq: "weekly", priority: "0.5", ..Input::default() };
    let s = generate(&input).unwrap();
    assert_eq!(
        compact(&s.files[0].xml).split_once("0.9\">").unwrap().1,
        "<url><loc>https://example.com/</loc><lastmod>2025-12-24</lastmod><changefreq>weekly</changefreq><priority>1.0</priority></url><url><loc>https://example.com/a</loc><lastmod>2026-01-31</lastmod><changefreq>never</changefreq><priority>0.5</priority></url></urlset>"
    );
    assert!(s.notes[0].contains("Google ignores"));
    for bad in [Input { lastmod: "31/01/2026", ..input }, Input { changefreq: "often", ..input }, Input { priority: "0,8", ..input }, Input { max_urls: 0, ..input }, Input { max_urls: 50_001, ..input }] {
        assert!(generate(&bad).is_err());
    }
}

#[test]
fn addresses_are_normalized() {
    assert_eq!(locs("HTTPS://Example.COM\nhttps://example.com:443/Path\nhttps://example.com?x=1"), ["https://example.com/", "https://example.com/Path", "https://example.com/?x=1"]);
    assert_eq!(locs("http://localhost:8080/a"), ["http://localhost:8080/a"]);
    assert!(notes("http://localhost:8080/a").contains("not a public domain"));
}

#[test]
fn wrong_addresses() {
    for (text, message) in [
        ("", "at least one"),
        ("# only a comment", "at least one"),
        ("/about", "https://example.com/about"),
        ("example.com/about", "https://example.com/about"),
        ("//example.com/about", "https://example.com/about"),
        ("ftp://example.com/a", "only addresses with https"),
        ("mailto:me@example.com", "not a full address"),
        ("- https://example.com/", "not a full address"),
        ("[About](https://example.com/)", "not a full address"),
        ("<loc>https://example.com/</loc>", "XML or HTML"),
        ("https://example.com/?a=1&amp;b=2", "already escaped"),
        ("https://example.com/100%", "%25"),
        ("https://example.com/%zz", "%25"),
        ("https://example.com/a\\b", "instead of \\"),
        ("https://example.com/<id>", "%3C"),
        ("https://example.com/\u{200b}a", "U+200B"),
        ("https://user:pw@example.com/", "user name"),
        ("https://example.com:99999/", "not a port"),
        ("https://example.com:/", "not a port"),
        ("https://[::1]/", "IPv6"),
        ("https://example.com/a\\nhttps://example.com/b", "real line break"),
        ("https:///a", "domain is missing"),
        ("https://example/", "ending such as .com"),
        ("https://999.1.1.1/", "IP address"),
        ("https://exa mple.com/", "ending such as .com"),
        ("https://-a.com/", "is not valid"),
        ("https://a..com/", "is not valid"),
        ("https://example.com./", "ends with a dot"),
        ("https://example.com/a/../b", "/../"),
        ("https://example.com/#/about", "without #"),
        ("https://example.com/#!about", "without #"),
        ("\"https://example.com/a", "closing double quote"),
        ("\"https://example.com/a\"weekly", "after the closing"),
        ("url,title\nhttps://example.com/,Home", "column title"),
    ] {
        let e = error(text);
        assert!(e.contains(message), "{text}: {e}");
    }
}

#[test]
fn one_site_only() {
    let e = error("https://example.com/\nhttp://example.com/a\nhttps://www.example.com/b\nhttps://example.com:8443/c\nhttps://example.com/d");
    let lines: Vec<&str> = e.lines().collect();
    assert_eq!(lines.len(), 3, "{e}");
    assert!(lines[0].starts_with("url_list, line 2: http://example.com/a is not on https://example.com, the site of line 1."));
    assert!(lines[2].contains("line 4"));
    let e = generate(&Input { url_list: "https://example.com/", sitemap_url: "https://www.example.com/sitemap.xml", ..Input::default() }).unwrap_err();
    assert!(e.contains("the site of sitemap_url"), "{e}");
    let many = "https://example.com/\n".to_string() + &"http://example.com/\n".repeat(25);
    assert!(error(&many).ends_with("There are problems in 15 lines more."));
}

#[test]
fn duplicates() {
    // Equivalent by RFC 3986, 6.2.2.1 and 6.2.2.2.
    let list = "https://example.com/~joe 0.5\nhttps://example.com/%7Ejoe weekly\nhttps://EXAMPLE.com/%7ejoe#top";
    assert_eq!(locs(list), ["https://example.com/~joe"]);
    assert!(xml(list).contains("weekly") && xml(list).contains("0.5"));
    assert!(notes(list).contains("2 repeated addresses were left out"));
    assert!(notes(list).contains("lost its # part"));
    // Different pages for a server.
    assert_eq!(locs("https://example.com/a\nhttps://example.com/a/\nhttps://example.com/A\nhttps://example.com/a%2Fb\nhttps://example.com/a/b").len(), 5);
    assert!(error("https://example.com/a 0.5\nhttps://example.com/a 0.6").contains("also in line 1"));
}

/// Inputs that a person could mean in two ways: refused, or the reading is in the notes.
#[test]
fn ambiguous_input_is_refused() {
    for (text, message) in [
        // 0.8 with a decimal comma, or part of the address, or the values 0 and 8.
        ("https://example.com/a,0,8", "0.8 instead of 0,8. If the text after the comma belongs to the address"),
        ("https://example.com/a;2026-01-31;weekly;0,8", "0.8 instead of 0,8"),
        ("https://example.com/a 0,8", "0.0 to 1.0"),
        ("https://example.com/a 0,1", "two priority values"),
        // Priority 1, or an address that ends with ",1".
        ("https://example.com/news,1", "double quotes"),
        // 1 February or 2 January.
        ("https://example.com/a 01/02/2026", "year-month-day"),
        ("https://example.com/a,01/02/2026", "double quotes"),
        // A wrong date, or part of the address.
        ("https://example.com/a,2026-02-30", "double quotes"),
        ("https://example.com/a,1.5", "double quotes"),
        ("https://example.com/a,b,weekly", "double quotes"),
        ("https://example.com/a,annually", "double quotes"),
        // A space in the address, or a wrong value.
        ("https://example.com/my page.html", "%20"),
        ("https://example.com/a https://example.com/b", "two addresses"),
        ("https://example.com/a,https://example.com/b", "two addresses"),
        // A year, or an address part.
        ("https://example.com/a 2026", "only a year"),
        // Local time of which place?
        ("https://example.com/a 2026-01-31T14:30:00", "time zone"),
        ("https://example.com/a 2026-01-31 14:30:00", "join date and time"),
    ] {
        let e = error(text);
        assert!(e.contains(message), "{text}: {e}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    let list = "https://example.com/news,weekly";
    assert_eq!(locs(list), ["https://example.com/news"]);
    assert!(notes(list).contains("read as values, not as part of the address: ,weekly (line 1)"));
    let quoted = "\"https://example.com/news,weekly\"";
    assert_eq!(locs(quoted), ["https://example.com/news,weekly"]);
    assert_eq!(notes(quoted), "");
    assert_eq!(locs("\"https://example.com/news,1\", 0.5"), ["https://example.com/news,1"]);
    let kept = "https://example.com/artikel,123.html\nhttps://example.com/@52.51,13.42,17z";
    assert_eq!(locs(kept), ["https://example.com/artikel,123.html", "https://example.com/@52.51,13.42,17z"]);
    assert!(notes(kept).contains("2 addresses contain a comma"));
    assert_eq!(locs("https://example.com/a,\n\"https://example.com/b\","), ["https://example.com/a", "https://example.com/b"]);
    assert!(notes("https://example.com/a,").contains("at the end of an address was left out"));
    assert!(notes("https://example.com/a%2520b").contains("encoded twice"));
    assert!(notes("https://example.com/blog/*").contains("not a wildcard"));
    assert!(notes("# Blog\nhttps://example.com/").contains("was skipped"));
}

#[test]
fn tables() {
    for list in [
        "url,lastmod,changefreq,priority\r\nhttps://example.com/,2026-01-31,,1\r\nhttps://example.com/a,,weekly,\r\n",
        "\u{feff}Loc;LastMod;Change Freq;Priority\nhttps://example.com/;2026-01-31;;1\nhttps://example.com/a;;weekly;",
        "\"URL\"\t\"last_modified\"\t\"changefreq\"\t\"priority\"\n\"https://example.com/\"\t\"2026-01-31\"\t\"\"\t\"1\"\nhttps://example.com/a\t\tweekly",
    ] {
        let text = compact(&xml(list));
        assert!(text.ends_with("<url><loc>https://example.com/</loc><lastmod>2026-01-31</lastmod><priority>1.0</priority></url><url><loc>https://example.com/a</loc><changefreq>weekly</changefreq></url></urlset>"), "{text}");
        assert!(notes(list).contains("Line 1 was read as column names."));
    }
    assert!(error("url,priority\nhttps://example.com/a,b,0.5").contains("double quotes"));
}

#[test]
fn sitemap_place() {
    let at = |sitemap_url| generate(&Input { url_list: "https://example.com/blog/a\nhttps://example.com/about", sitemap_url, max_urls: 1, ..Input::default() });
    let s = at("https://example.com/blog/map.xml").unwrap();
    assert_eq!(s.files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["map.xml", "map-1.xml", "map-2.xml"]);
    assert!(s.files[0].xml.contains("<loc>https://example.com/blog/map-1.xml</loc>"));
    assert!(s.notes[0].contains("1 address is not under https://example.com/blog/, such as /about (line 2)"), "{:?}", s.notes);
    for root in ["", "https://example.com", "https://example.com/", "https://example.com/sitemap.xml"] {
        let s = at(root).unwrap();
        assert!(s.files[0].xml.contains("<loc>https://example.com/sitemap-1.xml</loc>"));
        assert_eq!(s.notes.join(" ").contains("Enter sitemap_url"), root.is_empty());
    }
    for bad in ["/sitemap.xml", "example.com/sitemap.xml", "https://example.com/blog", "https://example.com/sitemap.xml.gz", "https://example.com/.xml", "https://example.com/a.xml?x", "https://example.com/a.xml#x", "https://example.com/ü.xml"] {
        assert!(at(bad).unwrap_err().starts_with("sitemap_url: "), "{bad}");
    }
}

// Source of the limits: sitemaps.org/protocol.html (50,000 addresses and 52,428,800 bytes per
// file, fewer than 2,048 characters per address).
fn list(n: usize) -> String {
    (0..n).map(|i| format!("https://example.com/{i}\n")).collect()
}

#[test]
fn limit_per_file() {
    assert_eq!(make(&list(50_000)).unwrap().files.len(), 1);
    let s = make(&list(50_001)).unwrap();
    assert_eq!(s.files.iter().map(|f| f.entries).collect::<Vec<_>>(), [2, 50_000, 1]);
}

#[test]
fn limit_of_the_list() {
    assert_eq!(make(&list(100_000)).unwrap().url_count, 100_000);
}

#[test]
fn over_the_limit_of_the_list() {
    assert!(error(&list(100_001)).contains("at most 100000"));
}

#[test]
fn limit_of_files() {
    let files = |n: usize| generate(&Input { url_list: &list(n), max_urls: 1, ..Input::default() });
    assert_eq!(files(1000).unwrap().files.len(), 1001);
    assert!(files(1001).unwrap_err().contains("Raise max_urls"));
}

#[test]
fn length_limits() {
    let url = |n: usize| format!("https://example.com/{}", "a".repeat(n - 20));
    assert_eq!(locs(&url(2047))[0].len(), 2047);
    assert!(error(&url(2048)).contains("2048 characters"));
    // Counted after encoding: 700 letters of 6 characters each.
    assert!(error(&format!("https://example.com/{}", "ü".repeat(700))).contains("4220 characters"));
    let quotes = |n: usize| (0..n).map(|i| format!("https://example.com/{}{i:04}\n", "'".repeat(1600))).collect::<String>();
    let s = make(&quotes(1000)).unwrap();
    // Counted by hand. Each address: 33 bytes of tags, spaces and line ends, 24 of its own and
    // 1600 apostrophes as &apos;. The frame of the file has 39 + 61 + 10 bytes.
    assert_eq!(s.files[0].bytes, 1000 * (33 + 24 + 9600) + 110);
    assert!(make(&quotes(1035)).is_ok());
    assert!(error(&quotes(1036)).contains("the files would have 10004652 bytes; at most 10000000"));
    assert!(error(&" ".repeat(MAX_BYTES + 1)).contains("at most 5000000 bytes"));
    assert!(error(&"é,".repeat(20_000)).contains("line 1"));
}

/// Files end before the byte limit. With real lists the count comes first, because the whole
/// list has at most 5,000,000 bytes, so the rule is tested with a small limit.
#[test]
fn cut_by_bytes() {
    let empty = xml("https://example.com/").len() - "  <url>\n    <loc>https://example.com/</loc>\n  </url>\n".len();
    let lengths = |limit: usize| cut(&[10, 10, 11, 50], 9, limit).into_iter().map(|p| p.len()).collect::<Vec<_>>();
    assert_eq!(lengths(empty + 20), [2, 1, 1]);
    assert_eq!(lengths(empty + 31), [3, 1]);
    assert_eq!(lengths(empty + 81), [4]);
}

/// The size is known before the text is written, so that a list that is too long costs nothing.
#[test]
fn size_is_exact() {
    let text = xml("https://example.com/a'b&c?x='&'=é 2026-01-31T10:00Z monthly 0.25\nhttps://example.com/\nhttps://example.com/b never");
    let s = make("https://example.com/a'b&c?x='&'=é 2026-01-31T10:00Z monthly 0.25\nhttps://example.com/\nhttps://example.com/b never").unwrap();
    assert_eq!(s.files[0].bytes, text.len());
    let input = Input { url_list: "", ..Input::default() };
    let none = defaults(&input).unwrap();
    for line in ["https://example.com/a'b&c?x='&'=é 2026-01-31T10:00Z monthly 0.25", "https://example.com/", "http://a.example:8080/?&& 1"] {
        let mut notes = Vec::new();
        let page = &pages(line, None, &mut notes).unwrap()[0];
        let mut out = String::new();
        write(page, &none, &mut out);
        assert_eq!(size(page, &none), out.len(), "{line}");
    }
}
