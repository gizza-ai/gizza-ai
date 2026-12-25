use super::*;

fn one(input: &str) -> Answer {
    let mut answers = lookup(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    assert_eq!(answers.len(), 1, "{input}");
    answers.remove(0)
}
fn content_type(input: &str) -> &'static str {
    one(input).content_type.unwrap_or_else(|| panic!("{input}"))
}
fn error(input: &str) -> String {
    match lookup(input) {
        Err(e) => e,
        Ok(a) => a.into_iter().find_map(|a| a.error).unwrap_or_else(|| panic!("{input} is not an error")),
    }
}
fn notes(input: &str) -> String {
    one(input).notes.join("\n")
}
/// Input and first content type (or extension, for a content type) of every entry.
fn pairs(input: &str) -> Vec<(String, String)> {
    let text = |a: &Answer| (if a.from_type { a.extension } else { a.content_type }).unwrap_or("-").to_string();
    lookup(input).unwrap().iter().map(|a| (a.input.clone(), text(a))).collect()
}

/// Every row of "Common media types" on MDN with a type in it, read 2026-12-24:
/// developer.mozilla.org/en-US/docs/Web/HTTP/Guides/MIME_types/Common_types
#[test]
fn mdn_common_types() {
    const MDN: &str = "
    aac audio/aac
    abw application/x-abiword
    apng image/apng
    arc application/x-freearc
    avif image/avif
    avi video/x-msvideo
    azw application/vnd.amazon.ebook
    bin application/octet-stream
    bmp image/bmp
    bz application/x-bzip
    bz2 application/x-bzip2
    cda application/x-cdf
    csh application/x-csh
    css text/css
    csv text/csv
    doc application/msword
    docx application/vnd.openxmlformats-officedocument.wordprocessingml.document
    eot application/vnd.ms-fontobject
    epub application/epub+zip
    gz application/gzip
    gif image/gif
    htm text/html
    html text/html
    ico image/vnd.microsoft.icon
    ics text/calendar
    jar application/java-archive
    jpeg image/jpeg
    jpg image/jpeg
    js text/javascript
    json application/json
    jsonld application/ld+json
    md text/markdown
    mid audio/midi
    midi audio/midi
    mjs text/javascript
    m4a audio/mp4
    mp3 audio/mpeg
    mp4 video/mp4
    mpeg video/mpeg
    mpkg application/vnd.apple.installer+xml
    odp application/vnd.oasis.opendocument.presentation
    ods application/vnd.oasis.opendocument.spreadsheet
    odt application/vnd.oasis.opendocument.text
    oga audio/ogg
    ogv video/ogg
    ogx application/ogg
    opus audio/ogg
    otf font/otf
    png image/png
    pdf application/pdf
    php application/x-httpd-php
    ppt application/vnd.ms-powerpoint
    pptx application/vnd.openxmlformats-officedocument.presentationml.presentation
    rar application/vnd.rar
    rtf application/rtf
    sh application/x-sh
    svg image/svg+xml
    tar application/x-tar
    tif image/tiff
    tiff image/tiff
    ts video/mp2t
    ttf font/ttf
    txt text/plain
    vsd application/vnd.visio
    wasm application/wasm
    wav audio/wav
    weba audio/webm
    webm video/webm
    webmanifest application/manifest+json
    webp image/webp
    woff font/woff
    woff2 font/woff2
    xhtml application/xhtml+xml
    xls application/vnd.ms-excel
    xlsx application/vnd.openxmlformats-officedocument.spreadsheetml.sheet
    xml application/xml
    xul application/vnd.mozilla.xul+xml
    zip application/zip
    3gp video/3gpp
    3g2 video/3gpp2
    7z application/x-7z-compressed
";
    let rows: Vec<_> = MDN.lines().filter_map(|l| l.trim().split_once(' ')).collect();
    assert_eq!(rows.len(), 81);
    for (ext, expected) in rows {
        assert_eq!(content_type(ext), expected, ".{ext}");
        assert_eq!(content_type(&format!("Some File.{}", ext.to_uppercase())), expected, "file.{ext}");
    }
}

/// Extensions named in the registration sections of the RFCs, or in the table given.
#[test]
fn rfc_registrations() {
    for (ext, expected) in [
        ("js", "text/javascript"),            // RFC 9239 section 6
        ("mjs", "text/javascript"),           // RFC 9239 section 6
        ("yaml", "application/yaml"),         // RFC 9512 section 2.1
        ("yml", "application/yaml"),          // RFC 9512 section 2.1
        ("mkv", "video/matroska"),            // RFC 9559 section 27.18
        ("mka", "audio/matroska"),            // RFC 9559 section 27.18
        ("flac", "audio/flac"),               // RFC 9639 section 12
        ("zst", "application/zstd"),          // RFC 8878 section 7.1
        ("geojson", "application/geo+json"),  // RFC 7946 section 12
        ("markdown", "text/markdown"),        // RFC 7763 section 6
        ("vcf", "text/vcard"),                // RFC 6350 section 10.1
        ("opus", "audio/ogg"),                // RFC 7845 section 9
        ("spx", "audio/ogg"),                 // RFC 5334 section 10.3
        ("p12", "application/pkcs12"),        // Debian mime.types 13.0.0
        ("woff2", "font/woff2"),              // RFC 8081 section 4.4.6
        ("ttc", "font/collection"),           // RFC 8081 section 4.4.4
        ("eml", "message/rfc822"),            // Debian mime.types 13.0.0
        ("xslt", "application/xslt+xml"),     // Debian mime.types 13.0.0
    ] {
        assert_eq!(content_type(ext), expected, ".{ext}");
        assert_eq!(one(ext).iana, Some("registered"), ".{ext}");
    }
}

/// Status and replacement as printed in the IANA registry of 2026-12-23,
/// iana.org/assignments/media-types: "application/font-woff - DEPRECATED in favor of font/woff" etc.
#[test]
fn iana_obsolete_types() {
    for (old, new) in [
        ("application/font-woff", "font/woff"),
        ("application/font-sfnt", "font/sfnt"),
        ("application/javascript", "text/javascript"),
        ("text/ecmascript", "text/javascript"),
        ("application/smil", "application/smil+xml"),
        ("application/vnd.oasis.opendocument.database", "application/vnd.oasis.opendocument.base"),
        ("application/vnd.youtube.yt", "video/vnd.youtube.yt"),
        ("audio/vnd.qcelp", "audio/qcelp"),
        ("application/vnd.geo+json", "application/geo+json"), // replaced by RFC 7946
    ] {
        let a = one(old);
        assert_eq!((a.iana, a.preferred_type), (Some("obsolete"), Some(new)), "{old}");
        assert!(a.notes[0].contains(&format!("The registered name is {new}.")), "{old}: {:?}", a.notes);
    }
}

/// Microsoft Learn, "Register the 2007 Office system file format MIME types on servers", in the
/// lowercase that mime-db uses. RFC 6838 section 4.2: names are not case-sensitive.
#[test]
fn office_types() {
    for (ext, expected) in [
        ("dotx", "application/vnd.openxmlformats-officedocument.wordprocessingml.template"),
        ("ppsx", "application/vnd.openxmlformats-officedocument.presentationml.slideshow"),
        ("xltx", "application/vnd.openxmlformats-officedocument.spreadsheetml.template"),
        ("docm", "application/vnd.ms-word.document.macroEnabled.12"),
        ("xlsm", "application/vnd.ms-excel.sheet.macroEnabled.12"),
        ("xlsb", "application/vnd.ms-excel.sheet.binary.macroEnabled.12"),
        ("pptm", "application/vnd.ms-powerpoint.presentation.macroEnabled.12"),
    ] {
        assert_eq!(content_type(ext), expected.to_lowercase(), ".{ext}");
        assert_eq!(one(expected).extension, Some(ext));
    }
}

/// npm mime-types 2.1.35, `mime.extension()`, run on 2026-12-24. For mp3, mov and jpg it returns
/// mpga, qt and jpeg; there the expected value is the extension in the MDN table.
#[test]
fn type_to_extension() {
    for (t, ext) in [
        ("text/html", "html"), ("image/png", "png"), ("application/pdf", "pdf"), ("application/zip", "zip"), ("text/plain", "txt"),
        ("application/octet-stream", "bin"), ("application/msword", "doc"), ("application/vnd.ms-excel", "xls"), ("image/svg+xml", "svg"),
        ("text/calendar", "ics"), ("application/gzip", "gz"), ("video/webm", "webm"),
        ("audio/mpeg", "mp3"), ("video/quicktime", "mov"), ("image/jpeg", "jpg"), ("video/mp4", "mp4"), ("audio/mp4", "m4a"),
    ] {
        assert_eq!(one(t).extension, Some(ext), "{t}");
    }
    // The published lists: RFC 9239 section 6, and mime-db for image/jpeg.
    assert_eq!(one("text/javascript").extensions[..2], ["js", "mjs"]);
    assert_eq!(one("image/jpeg").extensions[..3], ["jpg", "jpeg", "jpe"]);
}

#[test]
fn accepted_forms() {
    for input in ["png", "PNG", ".png", "*.png", " .PnG ", "photo.png", "my photo.png", "フォト.png", "a/b/photo.png", "./photo.png", "..\\pics\\photo.png", "C:\\pics.old\\photo.png", "/var/www/photo.png?v=2#top", "https://example.com/a.b/photo.png?x=1.zip#y.pdf", "\"photo.png\"", "'photo.png'", "photo.v2.png", "docs/*.png"] {
        assert_eq!(content_type(input), "image/png", "{input}");
        assert!(!one(input).from_type);
    }
    for input in ["image/png", "IMAGE/PNG", "Content-Type: image/png", "content-type:image/png; charset=binary", "image / png", "`image/png`", "data:image/png;base64,iVBORw0KGgo=", "DATA:image/png,x"] {
        assert_eq!(one(input).extension, Some("png"), "{input}");
        assert!(one(input).from_type);
    }
    // RFC 2397 section 2: the default is text/plain.
    assert_eq!(one("data:,hello").content_type, Some("text/plain"));
}

#[test]
fn lists() {
    let expected = |list: &[(&str, &str)]| list.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
    let three = expected(&[("jpg", "image/jpeg"), ("png", "image/png"), ("gif", "image/gif")]);
    for input in ["jpg, png, gif", "jpg png gif", "jpg\npng\r\ngif\n", "jpg;png;gif", "jpg,,png,\tgif,"] {
        assert_eq!(pairs(input), three, "{input}");
    }
    assert_eq!(pairs("*.jpg;*.png"), expected(&[("*.jpg", "image/jpeg"), ("*.png", "image/png")]));
    // The Accept header of a browser.
    let accept = pairs("Accept: text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,*/*;q=0.8");
    assert_eq!(accept.iter().map(|p| p.1.as_str()).collect::<Vec<_>>(), ["html", "xhtml", "xml", "webp", "-"]);
    // RFC 6381 section 3.6: a comma inside quotes belongs to the parameter.
    assert_eq!(one("video/mp4; codecs=\"avc1.42E01E, mp4a.40.2\"").extension, Some("mp4"));
    let mixed = lookup("jpg\nnope9\nimage/gif").unwrap();
    assert_eq!((mixed[0].error.is_some(), mixed[1].error.is_some(), mixed[2].extension), (false, true, Some("gif")));
}

/// Inputs that a person could mean in two ways: the other reading is always named.
#[test]
fn ambiguous_inputs() {
    let other = |input: &str| one(input).other_types.iter().map(|t| t.content_type).collect::<Vec<_>>();
    for (input, main, second, said) in [
        ("ts", "video/mp2t", "text/typescript", "TypeScript"),
        ("key", "application/vnd.apple.keynote", "application/pgp-keys", "cryptographic key"),
        ("stl", "model/stl", "application/vnd.ms-pki.stl", "certificate trust list"),
        ("rs", "text/rust", "application/rls-services+xml", "telephony"),
        ("dot", "application/msword", "text/vnd.graphviz", "Graphviz"),
        ("pub", "application/x-mspublisher", "application/vnd.exstream-package", "public key"),
        ("mp4", "video/mp4", "application/mp4", "audio/mp4"),
        ("aab", "application/octet-stream", "application/x-authorware-bin", "Android"),
    ] {
        assert_eq!(content_type(input), main);
        assert!(other(input).contains(&second), "{input}: {:?}", other(input));
        assert!(notes(input).contains(said), "{input}: {}", notes(input));
    }
    // One file name with a comma, or a list?
    assert_eq!(content_type("Smith, John.pdf"), "application/pdf");
    assert!(notes("Smith, John.pdf").contains("one file name"));
    assert_eq!(content_type("1,234.csv"), "text/csv");
    let list = lookup("doc, final.pdf").unwrap();
    assert_eq!(list.len(), 2);
    assert!(list[0].notes[0].contains("separate entries"));
    assert_eq!(content_type("\"doc, final.pdf\""), "application/pdf");
    // One file name with spaces, or several names?
    let list = lookup("report.pdf photo.jpg").unwrap();
    assert_eq!((list.len(), list[0].notes[0].contains("Read as 2 file names")), (2, true));
    assert_eq!(content_type("doc final.pdf"), "application/pdf");
    assert_eq!(content_type("Dr. Smith.pdf"), "application/pdf");
    // A folder called image, or a content type?
    assert_eq!(content_type("image/photo.png"), "image/png");
    assert!(notes("image/photo.png").contains("folder called image"));
    // The outer or the inner format?
    assert_eq!(content_type("backup.tar.gz"), "application/gzip");
    assert!(notes("backup.tar.gz").contains("Inside is a tar archive"));
    // TypeScript for certain.
    assert_eq!(content_type("index.d.ts"), "text/typescript");
    // An extension and a group of types.
    assert_eq!(content_type("text"), "text/plain");
    assert!(notes("text").contains("text/*"));
    assert!(error("image").contains("image/*"));
}

#[test]
fn wildcards() {
    let a = one("font/*");
    // RFC 8081 registers collection, otf, sfnt, ttf, woff and woff2; sfnt has no extension of its own here.
    for t in ["font/collection", "font/otf", "font/ttf", "font/woff", "font/woff2"] {
        assert!(a.matching_types.iter().any(|m| m.content_type == t), "{t}");
    }
    assert!(one("image/*").matching_types.iter().all(|m| m.content_type.starts_with("image/")));
    let a = one("application/*");
    assert!(a.matching_types.is_empty() && a.notes[0].contains("too many to list"));
    let twice = lookup("font/*, FONT/*").unwrap();
    assert!(!twice[0].matching_types.is_empty() && twice[1].matching_types.is_empty() && twice[1].notes[0].contains("Already listed"));
    assert!(notes("*/*").contains("every content type"));
    assert!(error("foo/*").contains("no kind of content type"));
}

#[test]
fn errors_say_what_to_do() {
    for (input, part) in [
        ("", "Enter a file extension"),
        (" \n , ", "Enter a file extension"),
        ("jpge", "Did you mean .jpeg"),
        ("notes.dcox", "Did you mean .docx"),
        ("app.log.1", "enter .log"),
        ("photo.", "no file extension"),
        ("README", "no dot"),
        ("C:\\dir.d\\README", "no file extension"),
        ("image/pngg", "Did you mean image/png?"),
        ("application/vnd.example.unknown+json", "content is JSON"),
        ("foo/bar", "starts with one of"),
        ("jpg/jpeg", "separate them with commas"),
        ("excel", "application/vnd.ms-excel (.xls)"),
        ("C#", "text/x-csharp (.cs)"),
        ("https://example.com", "server's Content-Type header"),
        ("https://example.com/download?file=a.pdf", "server's Content-Type header"),
        ("é😀", "not a known extension"),
        ("a\u{0}\u{202e}b", "\"ab\""),
    ] {
        assert!(error(input).contains(part), "{input:?}: {}", error(input));
    }
}

#[test]
fn limits() {
    let list = |n: usize| vec!["png"; n].join(",");
    assert_eq!(lookup(&list(MAX_ENTRIES)).unwrap().len(), MAX_ENTRIES);
    assert!(lookup(&list(MAX_ENTRIES + 1)).unwrap_err().contains("101 entries"));
    assert!(lookup(&format!("{}.png", "é".repeat(MAX_CHARS - 4))).is_ok());
    assert!(lookup(&format!("{}.png", "é".repeat(MAX_CHARS - 3))).unwrap_err().contains("10001 characters"));
    assert!(error(&"x".repeat(MAX_CHARS)).chars().count() < 300);
    assert_eq!((MAX_CHARS, MAX_ENTRIES, MAX_LISTED), (10_000, 100, 200));
}

/// A list is accepted as soon as one entry is known, however many are not. A list without any
/// known entry is an error, so it cannot serve as a "slowest accepted input".
/// image/png for .png: MDN "Common media types".
#[test]
fn lists_of_unknown_entries() {
    let shapes: [fn(usize) -> String; 5] = [
        |i| format!("zq{i:02}vw"),
        |i| format!("{}zzz{i:02}", "a".repeat(90)),
        |i| format!("a.zq{i:02}vw"),
        |i| format!("application/vnd.openxmlformats{i:02}q"),
        |i| format!("application/vnd.{i:02}{}+json", "İ".repeat(76)),
    ];
    for shape in shapes {
        let unknown: Vec<String> = (0..MAX_ENTRIES).map(shape).collect();
        let error = lookup(&unknown.join(",")).unwrap_err();
        assert_eq!(error.lines().count(), 6, "{error}");
        assert!(error.ends_with("And 95 more entries were not found."), "{error}");
        assert!(lookup(&unknown[..6].join(",")).unwrap_err().ends_with("And 1 more entry was not found."));
        assert_eq!(lookup(&unknown[..5].join(",")).unwrap_err().lines().count(), 5);

        let answers = lookup(&format!("{},png", unknown[1..].join(","))).unwrap();
        assert_eq!(answers.len(), MAX_ENTRIES);
        assert!(answers[..99].iter().all(|a| a.error.is_some() && a.content_type.is_none()));
        assert_eq!((answers[99].content_type, &answers[99].error), (Some("image/png"), &None));
    }
}

/// Damerau-Levenshtein distance 1, by its definition: one insertion, deletion, substitution or swap.
#[test]
fn one_edit_apart() {
    for (a, b, expected) in [
        ("jpg", "jpeg", true), ("jpeg", "jpg", true), ("jpge", "jpeg", true), ("pmg", "png", true), ("é", "", true), ("aé", "éa", true),
        ("png", "png", false), ("png", "p", false), ("p", "png", false), ("abc", "cba", false), ("jpg", "jepgx", false), ("", "", false),
    ] {
        assert_eq!(one_edit(a, b), expected, "{a} {b}");
    }
}

#[test]
fn a_query_or_fragment_is_not_the_extension() {
    for (input, expected) in [
        ("file.php?file=a.jpg", content_type("php")),
        ("file.html?download=1", "text/html"),
        ("index.html#section.two", "text/html"),
        ("notes #2.pdf", "application/pdf"),
        ("a.b#c.pdf", "application/pdf"),
    ] {
        assert_eq!(content_type(input), expected, "{input}");
    }
}

#[test]
fn an_extension_with_an_unregistered_type_names_the_preferred_one() {
    for (ext, usual) in [("mkd", "text/markdown"), ("mks", "video/matroska"), ("ecma", "text/javascript"), ("asx", "application/vnd.ms-asf")] {
        let a = one(ext);
        assert_eq!(a.preferred_type, Some(usual), "{ext}");
        assert!(a.notes.iter().any(|n| n.contains(usual)), "{ext}");
    }
    assert_eq!(one("png").preferred_type, None);
}

#[test]
fn tables_are_consistent() {
    assert!(TYPES.len() > 3000 && EXTENSIONS.len() > 1900);
    for (ext, row) in EXTENSIONS.iter() {
        assert!(!row.types.is_empty(), "{ext}");
        for t in &row.types {
            assert!(TYPES[t].extensions.contains(ext), ".{ext} {t}");
        }
    }
    for (t, row) in TYPES.iter() {
        assert!(!row.name.is_some_and(str::is_empty) && t.split('/').count() == 2, "{t}");
        assert!(row.extensions.iter().all(|e| EXTENSIONS[e].types.contains(t)), "{t}");
        if let Some(usual) = row.usual {
            assert!(TYPES[usual].usual.is_none(), "{t} {usual}");
        }
    }
}

#[test]
fn reports() {
    let text = |input: &str| report(&lookup(input).unwrap());
    assert_eq!(text("photo.JPG"), ".jpg → image/jpeg\n\n- Format: JPEG image\n- IANA registry: registered");
    assert_eq!(text("application/font-woff"), "application/font-woff → .woff\n\n- Format: WOFF web font\n- IANA registry: obsolete\n- Note: application/font-woff is obsolete. The registered name is font/woff.");
    assert_eq!(text("a.pdf, image/gif, zzz9"), "a.pdf → application/pdf\nimage/gif → .gif\nzzz9 → not found\n\nNotes\n- zzz9: \"zzz9\" is not a known extension, and it has no dot, as a file name would. For a file of unknown type, application/octet-stream is the safe choice.");
    assert!(text("font/*").contains("font/woff2 → .woff2"));
    assert!(text("key, png").contains("\nNotes\n- key: .key is an Apple"));
    assert!(text("bmp").contains("- Other names: image/x-ms-bmp (BMP image)"));
}
