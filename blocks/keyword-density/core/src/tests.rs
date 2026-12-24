use super::*;

const GETTYSBURG: &str = include_str!("gettysburg.txt");
const PAGE: &str = include_str!("page.html");

fn run(text: &str, keyword: &str) -> Analysis {
    analyze(text, keyword, &Options::default()).unwrap()
}

fn error(text: &str, keyword: &str, o: Options) -> String {
    analyze(text, keyword, &o).unwrap_err()
}

/// Uses of each keyword.
fn counts(text: &str, keyword: &str) -> Vec<usize> {
    run(text, keyword).keywords.iter().map(|t| t.count).collect()
}

/// `uses` times "keyword", spread over a text of `total` words.
fn filler(uses: usize, total: usize) -> String {
    let mut words = vec!["filler"; total - uses];
    for i in 0..uses {
        words.insert(i * 8, "keyword");
    }
    words.join(" ")
}

fn terms(a: &Analysis, words: usize) -> Vec<(&str, usize)> {
    a.tables[words - 1].terms.iter().map(|t| (t.term.as_str(), t.count)).collect()
}

// ---- Known answers from other sources ----

/// npm yoastseo 3.7.0 (getKeyphraseCount, getKeyphraseDensity) on the Gettysburg Address, Bliss
/// copy. Its 272 words are also the published length of the speech.
#[test]
fn gettysburg_like_yoast() {
    let a = run(GETTYSBURG, "nation, great, war, liberty, can not, the people, dedicated to the, we can not, new nation");
    assert_eq!(a.total_words, 272);
    let expected = [(5, 1.8382), (3, 1.1029), (2, 0.7353), (1, 0.3676), (3, 1.1029), (3, 1.1029), (2, 0.7353), (3, 1.1029), (1, 0.3676)];
    assert_eq!(a.keywords.len(), expected.len());
    for (t, (count, density)) in a.keywords.iter().zip(expected) {
        assert_eq!(t.count, count, "{}", t.keyword);
        assert!((t.density_percent - density).abs() < 0.0051, "{} {}", t.keyword, t.density_percent);
        // Yoast rates one use of a keyword as too few and the others as good.
        assert_eq!(t.status, if count == 1 { Status::Under } else { Status::Within }, "{}", t.keyword);
    }
}

/// Words: Intl.Segmenter in Node.js. Phrases: npm natural 8 (NGrams.ngrams) on the parts
/// between punctuation marks. All that are used twice or more.
#[test]
fn gettysburg_tables() {
    let o = Options { language: "none", top: 17.0, ..Default::default() };
    let a = analyze(GETTYSBURG, "", &o).unwrap();
    assert_eq!(a.different_words, 138);
    let words = "that:13 the:11 we:10 to:8 here:8 a:7 and:6 nation:5 can:5 of:5 have:5 for:5 it:5 not:5 this:4 in:4 dedicated:4";
    let phrases = "to the:3, it is:3, we can:3, can not:3, the people:3, a new:2, dedicated to:2, we are:2, in a:2, a great:2, that nation:2, of that:2, that we:2, for us:2, to be:2, which they:2, shall not:2";
    let parse = |s: &'static str, sep: &str| {
        let mut v: Vec<(&str, usize)> = s.split(sep).map(|x| x.split_once(':').unwrap()).map(|(t, n)| (t, n.parse().unwrap())).collect();
        v.sort();
        v
    };
    let sorted = |n| {
        let mut v = terms(&a, n);
        v.sort();
        v
    };
    assert_eq!(sorted(1), parse(words, " "));
    assert_eq!(sorted(2), parse(phrases, ", "));
    assert_eq!(a.tables[1].found, 17);
    assert_eq!(sorted(3), [("dedicated to the", 2), ("we can not", 3)]);
}

/// npm yoastseo 3.7.0 on the same HTML: 54 words, "standing desk" 4 times, "desk" 6 times,
/// "home office" twice. The script, the comment and "Standing, desk" do not count.
#[test]
fn html_like_yoast() {
    let a = run(PAGE, "standing desk, desk, home office");
    assert_eq!((a.read_as, a.total_words), ("html", 54));
    let found: Vec<_> = a.keywords.iter().map(|t| (t.count, t.density_percent)).collect();
    assert_eq!(found, [(4, 7.41), (6, 11.11), (2, 3.7)]);
    assert_eq!(a.keywords[0].in_h1, Some(true));
    assert_eq!(a.keywords[2].in_h1, Some(false));
}

/// en.wikipedia.org/wiki/Keyword_density: "search engine optimization" 4 times on a page of
/// 400 words is (4 × 3 ÷ 400) × 100 = 3%, here the share of all words.
#[test]
fn wikipedia_example() {
    let text = format!("{} {}", "search engine optimization works. ".repeat(4), "filler ".repeat(384));
    let a = run(&text, "search engine optimization");
    assert_eq!((a.total_words, a.keywords[0].count), (400, 4));
    assert_eq!((a.keywords[0].density_percent, a.keywords[0].share_of_words_percent), (1.0, 3.0));
}

/// Worked examples of elitecontentmarketer.com (10 in 1,000 is 1%), abacktools.com (10 in 500
/// is 2%), explodingtopics.com (12 in 800 is 1.5%) and yoast.com (5 in 100 is 5%).
#[test]
fn published_examples() {
    for (uses, total, density) in [(10, 1000, 1.0), (10, 500, 2.0), (12, 800, 1.5), (5, 100, 5.0)] {
        assert_eq!(run(&filler(uses, total), "keyword").keywords[0].density_percent, density);
    }
}

/// The free Yoast plugin and elitecontentmarketer.com use 0.5% to 3%, both ends included.
#[test]
fn limits_are_inclusive() {
    for (uses, total, status) in [
        (0, 1000, Status::NotFound),
        (4, 1000, Status::Under),
        (5, 1000, Status::Within),
        (30, 1000, Status::Within),
        (31, 1000, Status::Over),
        (1, 400, Status::Under),
        (2, 400, Status::Within),
        (9, 300, Status::Within),
        (10, 300, Status::Over),
    ] {
        assert_eq!(run(&filler(uses, total), "keyword").keywords[0].status, status, "{uses} in {total}");
    }
}

/// Values from Python's html.unescape.
#[test]
fn entities() {
    let a = run("<p>caf&eacute; caf&#233; caf&#xE9; na&iuml;ve&nbsp;AT&amp;T stra&szlig;e co&shy;op &euro;5 &bogus;</p>", "café, naïve at&t, straße, coop");
    assert_eq!(a.keywords.iter().map(|t| t.count).collect::<Vec<_>>(), [3, 1, 1, 1]);
}

/// Python: re.findall(r"\bwin[ -]win\b", text.lower()) and the same for the others. A place
/// with punctuation must not hide the use that starts inside it.
#[test]
fn use_that_starts_in_a_rejected_place() {
    assert_eq!(counts("It is a win. Win-win deals are good for all.", "win-win"), [1]);
    assert_eq!(counts("go. go go", "go go"), [1]);
    assert_eq!(counts("Bye, bye bye baby. New York, New York New York", "bye bye, new york new york"), [1, 1]);
    assert_eq!(counts("cha, cha cha, cha cha cha", "cha cha"), [2]);
    // "win. Win" shares a word with the use, so it is no place that was left out.
    let note = |text| run(text, "go go").keywords[0].notes.iter().find(|n| n.starts_with("Not counted")).cloned();
    assert_eq!(note("go. go go"), None);
    assert!(note("go. go. go. go").unwrap().starts_with("Not counted: 2 places"));
}

/// document.body.innerText of these fragments in Chromium, as words.
#[test]
fn html_words_like_chromium() {
    let german = Options { language: "german", ..Default::default() };
    let a = analyze("<p>Mehr lesen &rarr;</p><p>Weiter &rarr;</p><p>Alle Schuhe &rarr;</p><p>&bdquo;Schuhe&ldquo; sind gut.</p>", "schuhe", &german).unwrap();
    assert_eq!((a.total_words, a.keywords[0].count, a.keywords[0].density_percent), (8, 2, 25.0));
    assert_eq!(terms(&a, 1), [("schuhe", 2)]);
    for (html, words) in [
        ("<p>&lsaquo;one&rsaquo; &alpha; 5&minus;3 &check; don&#146;t &#0; &#x110000; &copy 2024 &notit;</p>", "one α 5 3 don't 2024 it"),
        // Elements that are not shown, also nested, not closed or closed like an empty tag.
        ("<p>one <textarea>x</textarea><noscript>x</noscript><template>x</template><iframe>x</iframe>two</p>", "one two"),
        ("<video>x</video><audio>x</audio><datalist><option>x</option></datalist>one", "one"),
        ("<svg><title>x</title><style>x</style></svg>one", "one"),
        ("<div>one <canvas> x</div><p>two</p>", "one two"),
        ("<canvas/>x</canvas>one", "one"),
        ("<div>one <svg> x <path><p>two</p></div>", "one two"),
        ("<div>one <object data='data:text/plain,x'> x</div><p>x</p>", "one"),
        ("<object data='data:text/plain,x'>x <object>x </object>x </object>one", "one"),
        ("<div>one <object> two</div><p>three</p>", "one two three"),
    ] {
        let o = Options { language: "none", format: "html", min_count: 1.0, ..Default::default() };
        let a = analyze(html, "", &o).unwrap();
        assert_eq!(terms(&a, 1).iter().map(|t| t.0).collect::<Vec<_>>().join(" "), words, "{html}");
    }
    let title = "<svg><title>icon</title></svg><title>Page</title><p>text</p>";
    assert_eq!(run(title, "icon, page").keywords.iter().map(|t| t.in_title).collect::<Vec<_>>(), [Some(false), Some(true)]);
    // Everything after it is lost, so say so.
    let a = run("<p>one</p><object data=a.pdf>two <p>three</p>", "");
    assert!(a.total_words == 1 && a.notes.iter().any(|n| n.contains("</object> is missing")), "{:?}", a.notes);
    assert!(error("<!-- x --><textarea>one", "", Options::default()).contains("</textarea> is missing"));
}

/// Values from Python's html.unescape. An attribute differs: there the standard keeps
/// "&copy" before a letter, a digit or "=", because it is part of an address.
#[test]
fn references_without_a_semicolon() {
    let page = "<meta name=description content='a?b=1&copy=2 &copy 3'><p>&copy2 &eacutex &Aacute &#233 &#xe9 AT&T &bull x";
    let a = analyze(page, "2, éx, á, é, at&t, bull x, copy 2, copy 3", &Options { format: "html", ..Default::default() }).unwrap();
    assert_eq!(a.keywords.iter().map(|t| t.count).collect::<Vec<_>>(), [1, 1, 1, 2, 1, 1, 0, 0]);
    assert_eq!((a.keywords[6].in_meta_description, a.keywords[7].in_meta_description), (Some(true), Some(false)));
}

/// The names h1 to h6, blockquote, header, nav, footer, br, pre and form are in the index of
/// elements of the HTML Living Standard. Words are those of innerText in Chromium.
#[test]
fn every_element_is_a_tag() {
    let a = run("<h5>Apple pie</h5><h6>apple</h6>", "apple");
    assert_eq!((a.read_as, a.total_words, a.keywords[0].count), ("html", 3, 2));
    for tag in ["h1", "h6", "blockquote", "header", "nav", "footer", "pre", "form", "details", "center", "my-card"] {
        for text in [format!("<{tag}>Apple pie</{tag}>"), format!("Apple <{tag}>pie</{tag}>")] {
            let a = run(&text, "");
            // A name of its own only counts at the start.
            let html = tag != "my-card" || text.starts_with('<');
            assert_eq!((a.read_as, a.total_words == 2), if html { ("html", true) } else { ("text", false) }, "{text}");
        }
    }
    for text in ["Apple pie<br>apple<br>pear", "Apple pie,<br />apple pear", "<br>Apple pie apple pear"] {
        assert_eq!((run(text, "").read_as, run(text, "").total_words), ("html", 4), "{text}");
    }
    // About tags: text, or HTML with a note.
    for text in ["Use a <br> per line.", "<title> tags are short", "<script> tags slow a page down", "Hello <name>, welcome", "a < b"] {
        assert_eq!(run(text, "").read_as, "text", "{text}");
    }
    for text in ["<h5> is a small heading", "<head> comes before the body"] {
        assert!(run(text, "").notes[0].contains("Set format to text"), "{text}");
    }
    // HTML codes without a tag.
    let a = run("Mehr lesen &rarr;", "");
    assert!(a.read_as == "text" && a.notes[0].contains("HTML codes such as &rarr;"));
    assert!(!run("AT&T, R&D; Q&A", "").notes[0].contains("HTML codes"));
}

/// One use in 201 words is 100 ÷ 201 = 0.4975…%, below 0.5%.
#[test]
fn one_figure_for_one_quantity() {
    let a = analyze(&filler(1, 201), "keyword", &Options { min_count: 1.0, ..Default::default() }).unwrap();
    let t = &a.keywords[0];
    assert_eq!((t.density_percent, t.share_of_words_percent, t.status), (0.498, 0.498, Status::Under));
    let row = a.tables[0].terms.iter().find(|t| t.term == "keyword").unwrap();
    assert_eq!(row.density_percent, 0.498);
    let report = a.report();
    assert!(report.contains("    1   0.498%  keyword") && !report.contains("Share of all words"), "{report}");
}

/// The words before the apostrophe are the elisions of Lucene's FrenchAnalyzer and
/// ItalianAnalyzer. "aujourd'hui", "quelqu'un" and "prud'homme" are entries of
/// the French Wiktionary.
#[test]
fn elision() {
    let words = |text: &str, language| {
        let a = analyze(text, "", &Options { language, min_count: 1.0, ..Default::default() }).unwrap();
        (a.total_words, terms(&a, 1).iter().map(|t| t.0.to_string()).collect::<Vec<_>>().join(" "))
    };
    assert_eq!(words("Aujourd'hui aujourd’hui quelqu'un prud'homme", "french"), (4, "aujourd'hui quelqu'un prud'homme".into()));
    assert_eq!(words("l'arbre d'aujourd’hui jusqu'ici Qu'Alice L'ONU", "french"), (10, "arbre aujourd'hui ici alice onu".into()));
    assert_eq!(words("dell'arte quest'anno l'80 dell'XI don't", "italian").0, 9);
    let a = analyze("Aujourd'hui il pleut", "aujourd'hui", &Options { language: "french", ..Default::default() }).unwrap();
    assert_eq!((a.keywords[0].count, a.keywords[0].share_of_words_percent), (1, 33.33));
}

/// Unicode UAX #29 (Intl.Segmenter in Node.js) has "+" and "#" as signs of their own. The names
/// of languages and grades are the exception of this tool.
#[test]
fn signs_after_a_word() {
    assert_eq!(counts("apple+ apple# Apple. apple++", "apple, apple++"), [3, 1]);
    assert_eq!(counts("Disney+ and Disney", "Disney+"), [2]);
    assert_eq!(counts("C C+ C++ C# C## F# Notepad++ C++, a+b", "c, c+, c++, c#, f#, notepad++, notepad, a, b"), [2, 1, 2, 1, 1, 1, 0, 1, 1]);
}

/// Groups of thousands as Python's format(n, ",") and the Unicode CLDR patterns for German
/// (1.234,56) and Indian English (1,00,000) write them.
#[test]
fn comma_between_digits() {
    let read = |text: &str, keyword: &str| {
        let a = run(text, keyword);
        (a.keywords.iter().map(|t| (t.keyword.clone(), t.count)).collect::<Vec<_>>(), a.notes.join(" "))
    };
    let own = |v: &[(&str, usize)]| v.iter().map(|(k, n)| (k.to_string(), *n)).collect::<Vec<_>>();
    let (found, notes) = read("Results of 2024 and 2025.", "2024,2025");
    assert_eq!(found, own(&[("2024", 1), ("2025", 1)]));
    assert!(notes.contains("\"2024,2025\" was read as several keywords"));
    assert_eq!(read("iPhone 14 or 15", "iphone 14,15,16").0, own(&[("iphone 14", 1), ("15", 1), ("16", 0)]));
    // The text decides whether 1,5 is one number.
    assert_eq!(read("Nimm 1,5 Liter.", "1,5 liter,2,5").0, own(&[("1,5 liter", 1), ("2", 0), ("5", 0)]));
    for number in ["1,500", "1,234,567", "12,345.67", "1.234,56", "1,00,000"] {
        let (found, notes) = read("one 1 two", number);
        assert_eq!(found, own(&[(number, 0)]));
        assert!(notes.contains("read as one number"), "{notes}");
        let (found, notes) = read(&format!("a {number} b"), number);
        assert!(found == own(&[(number, 1)]) && !notes.contains("one number"), "{notes}");
    }
    assert_eq!(read("1,500 and 5", "1,500,, 5").0, own(&[("1,500", 1), ("5", 1)]));
    // 1,5 is not another form of 15.
    assert!(run("1,5 and 15", "15").keywords[0].other_forms.is_empty());
}

#[test]
fn quotation_marks() {
    for keyword in ["\"New York, NY", "New York, NY\"", "\"a, b\", \"c, d", "“New York, NY", "a\", b", "\"1,500 calories"] {
        let result = analyze("New York", keyword, &Options::default());
        assert!(result.is_err_and(|e| e.contains("quotation mark without a partner")), "{keyword}");
    }
    for keyword in ["\"New York, NY\"", "“New York, NY”", "„New York, NY“", "« New York, NY »"] {
        assert_eq!(counts("In New York, NY.", keyword), [1], "{keyword}");
    }
    // Inches, and a mark that changes nothing.
    assert_eq!(counts("A 27\" monitor or a 32\" monitor", "27\" monitor, 32\" monitor"), [1, 1]);
    assert_eq!(counts("New York", "\"new york"), [1]);
    assert!(run("New York, NY", "'New York, NY'").notes[0].contains("Single quotes do not join"));
    assert!(!run("a b", "'90s music, rock 'n' roll, don't").notes[0].contains("Single quotes"));
}

// ---- Inputs with two meanings ----

#[test]
fn ambiguous_input() {
    let notes = |a: &Analysis| format!("{:?} {:?}", a.notes, a.keywords.iter().map(|t| &t.notes).collect::<Vec<_>>());
    // 1. A comma: two keywords or one phrase.
    let a = run("Pizza in New York, NY. More of New York, NY.", "New York, NY");
    assert_eq!(a.keywords.len(), 2);
    assert!(notes(&a).contains(r#"put it in quotes: \"New York, NY\""#), "{}", notes(&a));
    assert_eq!(counts("Pizza in New York, NY. More of New York NY.", "\"New York, NY\""), [2]);
    // 2. 1,500 is one number, not two words or two keywords.
    let a = run("A 1,500 calorie diet, or 1500 calories. Not 1, 500.", "1,500 calorie, 1,500");
    assert_eq!((a.keywords.len(), a.keywords[1].count), (2, 1));
    assert_eq!(a.keywords[1].other_forms, [Form { text: "1500".into(), count: 1 }]);
    // 3. A hyphen is a space; one word is another form.
    let a = run("E-commerce, e commerce and ecommerce.", "e-commerce");
    assert_eq!(a.keywords[0].count, 2);
    assert_eq!(a.keywords[0].other_forms, [Form { text: "ecommerce".into(), count: 1 }]);
    assert!(notes(&a).contains(r#"Read as the words \"e commerce\""#));
    assert_eq!(run("drop shipping and dropshipping", "dropshipping").keywords[0].other_forms, [Form { text: "drop shipping".into(), count: 1 }]);
    // 4. Singular or plural.
    let a = run("Running shoes. One running shoe. The running shoe's sole. Strategies.", "running shoe, strategy");
    assert_eq!(a.keywords[0].count, 1);
    assert_eq!(a.keywords[0].other_forms, [Form { text: "running shoes".into(), count: 1 }, Form { text: "running shoe's".into(), count: 1 }]);
    assert_eq!(a.keywords[1].other_forms, [Form { text: "strategies".into(), count: 1 }]);
    // 5. Punctuation between the words: the same phrase or not.
    let a = run("Running, shoes are off. Running shoes.", "running shoes");
    assert_eq!(a.keywords[0].count, 1);
    assert!(notes(&a).contains("Not counted: 1 place where punctuation"));
    // 6. A line break: wrapped text or a new block. An empty line or a list item is a new block.
    let a = run("running\nshoes\n\nrunning\n\nshoes\n- running\n- shoes\n* running\n* shoes", "running shoes");
    assert_eq!(a.keywords[0].count, 1);
    assert!(notes(&a).contains("goes over a line break"));
    // 7. A dot: the end of a sentence or an abbreviation.
    assert_eq!(counts("Visit St. Louis. St Louis is big. Node.js and node js. We went. Louis too. U.S. news", "st louis, node.js, went louis, u.s. news"), [2, 2, 0, 1]);
    // 8. US, the country, or "us".
    assert!(notes(&run("The US told us about US trade.", "US")).contains("\\\"us\\\", without capitals, is 1 of the 3 uses"));
    // 9. C, C++ and C# are three words.
    assert_eq!(counts("C, C++ and C#. A c++17 a+b.", "C++, C#, C"), [1, 1, 2]);
    // 10. Text about HTML or the source of a page.
    let a = run("Use one <title> tag and a <br> per page.", "title");
    assert!(a.read_as == "text" && notes(&a).contains("Set format to html"));
    assert_eq!(run("<title> tags are short", "title").keywords[0].count, 1);
    // 11. The words of a page or its address.
    assert!(error("https://example.com/running-shoes", "", Options::default()).contains("only a web address"));
    let a = run("Shoes [here](https://example.com/shoes) and www.shoes.example.", "shoes");
    assert!(a.keywords[0].count == 1 && notes(&a).contains("2 web addresses were left out"));
    // 12. A density as a fraction.
    let a = analyze("a b c", "", &Options { min_density: 0.005, max_density: 0.03, ..Default::default() }).unwrap();
    assert!(notes(&a).contains("0.03 means 0.03%, not 3%"));
    // 13. An accent that was left out.
    assert_eq!(run("Café and cafe", "cafe").keywords[0].other_forms, [Form { text: "café".into(), count: 1 }]);
}

// ---- Rules of this tool ----

#[test]
fn non_ascii() {
    // Composed and decomposed é, curly apostrophe, soft hyphen, Greek final sigma, Hindi vowel signs.
    assert_eq!(counts("cafe\u{301} caf\u{e9} CAFÉ", "café"), [3]);
    assert_eq!(counts("Don’t don't", "don’t"), [2]);
    assert_eq!(counts("Schiff\u{ad}fahrt", "schifffahrt"), [1]);
    assert_eq!(counts("ΟΔΟΣ οδός οδος", "οδος"), [2]);
    assert_eq!(run("हिन्दी हिन्दी", "हिन्दी").total_words, 2);
    assert_eq!(counts("İstanbul 😀 İSTANBUL", "İstanbul"), [2]);
    assert!(error("我喜欢喝咖啡。咖啡很好喝。", "咖啡", Options::default()).contains("Put spaces between the words"));
    // One character is a word there, not an initial as in "J. Smith".
    assert_eq!(counts("日. 本 J. Smith", "日 本, J Smith"), [0, 1]);
    assert_eq!(counts("我 喜欢 喝 咖啡 。 咖啡 很 好喝 。", "咖啡"), [2]);
    assert!(run("The word 我喜欢喝咖啡 is Chinese for I like coffee", "coffee").notes[0].contains("one word here"));
}

#[test]
fn french_and_italian_articles() {
    let french = Options { language: "french", min_count: 1.0, ..Default::default() };
    let a = analyze("L'eau de l’eau", "eau, l'eau", &french).unwrap();
    assert_eq!((a.keywords[0].count, a.keywords[1].count), (2, 2));
    assert_eq!(terms(&a, 1), [("eau", 2)]);
}

#[test]
fn tables() {
    // Stop words are hidden at the ends of phrases, not in them. "ha ha ha" has "ha ha" once.
    let a = run("The cost of living. The cost of living. ha ha ha ha", "");
    assert_eq!(terms(&a, 1), [("ha", 4), ("cost", 2), ("living", 2)]);
    assert_eq!(terms(&a, 2), [("ha ha", 2)]);
    assert_eq!(terms(&a, 3), [("cost of living", 2)]);
    assert_eq!(counts("ha ha ha", "ha ha"), [1]);
    let a = analyze("a1 b1 c1", "", &Options { min_count: 1.0, top: 2.0, max_phrase: 5.0, ..Default::default() }).unwrap();
    assert_eq!((a.tables[0].found, a.tables[0].terms.len(), a.tables.len(), a.tables[4].found), (3, 2, 5, 0));
}

#[test]
fn html_rules() {
    let page = "<!DOCTYPE html><title>Blue Widgets</title><meta content='Buy blue widgets &amp; more' name=description><nav>blue widgets</nav>\
        <H1 class=\"a>b\">Blue\n\n <b>wid</b>gets</H1><style>blue widgets</style><p>Blue<br>widgets</p><p>blue</p><p>widgets 1 < 2</p>";
    let a = run(page, "blue widgets");
    let t = &a.keywords[0];
    assert_eq!((t.count, t.in_title, t.in_meta_description, t.in_h1), (3, Some(true), Some(true), Some(true)));
    assert!(a.notes.iter().any(|n| n.starts_with("2 of the 10 words are in nav")), "{:?}", a.notes);
    assert_eq!(analyze(page, "h1", &Options { format: "text", ..Default::default() }).unwrap().keywords[0].count, 2);
    assert!(error("<script>x</script>", "", Options { format: "html", ..Default::default() }).contains("no visible words"));
    // Broken HTML neither panics nor hangs.
    for text in ["<", "</", "<p", "<p a=\"", "<!--", "<!", "<title>", "<script>é", "&#xffffffff; &#0; &é;", "<meta name=description content", "<h1></h1></h1><h1>é"] {
        let _ = analyze(text, "é", &Options { format: "html", ..Default::default() });
    }
}

#[test]
fn numbers_shown() {
    // 5 of 32 is 15.625%.
    assert_eq!(run(&filler(4, 32), "").tables[0].terms[1].density_percent, 12.5);
    assert_eq!(percent(5, 32, &[]), "15.63");
    // Never 0% for a word that is there, and never "3%, above 3%".
    assert_eq!(percent(1, 100_000, &[]), "0.001");
    assert_eq!(percent(3001, 100_000, &[3.0]), "3.001");
    // 0.7 × 1000 ÷ 100 is 6.999999999999999 or 7.000000000000001 in floating point, depending on the order.
    assert_eq!(uses(1000, 0.7, 0.7), (7, 7));
    // One use is never too many; no whole number fits 2.1% to 2.9% of 100 words.
    let a = run("Only one keyword here", "keyword");
    assert_eq!((a.keywords[0].status, a.keywords[0].uses_in_range), (Status::Within, Some((1, 1))));
    let a = analyze(&filler(2, 100), "keyword", &Options { min_density: 2.1, max_density: 2.9, ..Default::default() }).unwrap();
    assert_eq!((a.keywords[0].status, a.keywords[0].uses_in_range), (Status::Under, None));
}

#[test]
fn wrong_input() {
    assert_eq!(LANGUAGES, *gizza_ai_stopword_filter_core::LANGUAGES);
    let d = Options::default;
    for (text, keyword, o, message) in [
        ("", "", d(), "text is empty"),
        ("...", "", d(), "no words"),
        ("a b", "!?", d(), "no letters or digits"),
        ("a b", " , ;", d(), "no letters or digits"),
        ("a b", "https://example.com", d(), "is a web address"),
        ("a b", "a b c d e f g h i j k", d(), "at most 10 are possible"),
        ("a b", "a,b,c,d,e,f,g,h,i,j,k", d(), "at most 10 keywords; there are 11"),
        ("a b", "", Options { min_density: 4.0, ..d() }, "larger than max_density"),
        ("a b", "", Options { min_density: -1.0, ..d() }, "min_density must be"),
        ("a b", "", Options { max_density: f64::NAN, ..d() }, "max_density must be"),
        ("a b", "", Options { max_density: 0.0, ..d() }, "from 0.01 to 100"),
        ("a b", "", Options { max_phrase: 6.0, ..d() }, "from 1 to 5"),
        ("a b", "", Options { min_count: 0.0, ..d() }, "from 1 to 1000"),
        ("a b", "", Options { top: 1.5, ..d() }, "whole number from 1 to 100"),
        ("a b", "", Options { format: "pdf", ..d() }, "auto, text, html"),
        ("a b", "", Options { language: "klingon", ..d() }, "english"),
    ] {
        let e = error(text, keyword, o);
        assert!(e.contains(message), "{e}");
    }
    assert!(error("a", &"k".repeat(1001), d()).contains("at most 1000 characters"));
    for (name, text, message) in [
        ("max_density", "abc", "max_density must be a percentage such as 3 or 3%, with a dot for decimals. Got \"abc\"."),
        ("max_density", "0,5", "dot for decimals"),
        ("max_density", "3%%", "Got \"3%%\""),
        ("max_density", "inf", "must be a percentage"),
        ("top", "3%", "top must be a whole number such as 3. Got \"3%\"."),
    ] {
        let e = number(name, text, 3.0).unwrap_err();
        assert!(e.contains(message), "{e}");
    }
    assert_eq!((number("max_density", " 3 % ", 1.0), number("x", "", 1.0)), (Ok(3.0), Ok(1.0)));
    assert_eq!(run("a b", "SEO, seo").keywords.len(), 1);
}

#[test]
fn size_limit() {
    let all = "é ".repeat(MAX_CHARS / 2);
    assert_eq!(run(&all, "é").total_words, MAX_CHARS / 2);
    assert!(error(&format!("{all}é"), "", Options::default()).contains("500001 characters; the limit is 500000"));
    let long = "x".repeat(MAX_CHARS);
    assert!(run(&long, "").report().len() < 1000);
}

/// Input that could take quadratic time, or panic. Returns the slowest run in seconds.
fn hostile(units: &[&str]) -> f64 {
    let mut slowest: f64 = 0.0;
    for unit in units {
        let text = unit.repeat(100_000 / unit.chars().count());
        for format in ["text", "html"] {
            let start = std::time::Instant::now();
            let _ = analyze(&text, "a a a a a a a a a a, a+, www", &Options { format, max_phrase: 5.0, min_count: 1.0, ..Default::default() });
            let seconds = start.elapsed().as_secs_f64();
            println!("{seconds:.2} s {format} {unit:?}");
            slowest = slowest.max(seconds);
        }
    }
    slowest
}

// Two tests, so that they run side by side.
#[test]
fn hostile_markup() {
    assert!(hostile(&["<", "<a ", "<!--", "<title>", "<nav>", "&", "&#1", "&#", "\"", "</", "<canvas><p>", "</canvas>", "<svg><b>", "<object data=1></p>", "<br"]) < 10.0);
}

#[test]
fn hostile_words() {
    assert!(hostile(&["a+", "+", "www.", "a'", "http://a ", "a\u{301}", "1,", "a ", "l'", "A'a", "C+", "a. "]) < 10.0);
}

#[test]
fn report() {
    let text = format!("Standing desks. {} A standing desk. The standing desk.", "filler ".repeat(193));
    assert_eq!(
        analyze(&text, "standing desk", &Options { max_phrase: 2.0, top: 1.0, ..Default::default() }).unwrap().report(),
        "Keyword: standing desk\nVerdict: within 0.5% to 3%\nDensity: 1% (2 uses in 201 words)\nShare of all words: 1.99%\nIn range at this length: 2 to 6 uses\nFirst use: word 197\nOther forms, not counted: standing desks (1)\n\n\
         Words: 201 (6 different), read as plain text\n\nWords (top 1 of 3)\n  193   96.02%  filler\n\n2-word phrases (top 1 of 2)\n   96   47.76%  filler filler"
    );
}
