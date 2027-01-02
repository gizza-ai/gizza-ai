use crate::*;

fn ok(paper: &str, dpi: &str) -> Lookup {
    lookup(paper, dpi).unwrap_or_else(|e| panic!("{paper}: {e}"))
}

fn size(paper: &str) -> Sheet {
    ok(paper, "").size.unwrap()
}

fn refused(paper: &str, part: &str) {
    match lookup(paper, "") {
        Err(e) => assert!(e.contains(part), "{paper}: {e}"),
        Ok(r) => panic!("{paper}: {}", r.summary),
    }
}

/// Markus Kuhn, "International standard paper sizes", cl.cam.ac.uk/~mgk25/iso-paper.html, the
/// table of ISO 216 and ISO 269 in mm, and iso-paper-ps.txt on the same site for the points.
const KUHN: &str = "
A0 841 1189 2384 3370
A1 594 841 1684 2384
A2 420 594 1191 1684
A3 297 420 842 1191
A4 210 297 595 842
A5 148 210 420 595
A6 105 148 298 420
A7 74 105 210 298
A8 52 74 147 210
A9 37 52 105 147
A10 26 37 74 105
B0 1000 1414 2835 4008
B1 707 1000 2004 2835
B2 500 707 1417 2004
B3 353 500 1001 1417
B4 250 353 709 1001
B5 176 250 499 709
B6 125 176 354 499
B7 88 125 249 354
B8 62 88 176 249
B9 44 62 125 176
B10 31 44 88 125
C0 917 1297 2599 3677
C1 648 917 1837 2599
C2 458 648 1298 1837
C3 324 458 918 1298
C4 229 324 649 918
C5 162 229 459 649
C6 114 162 323 459
C7 81 114 230 323
C8 57 81 162 230
C9 40 57 113 162
C10 28 40 79 113";

#[test]
fn kuhn_table() {
    let mut rows = 0;
    for line in KUHN.lines().filter(|l| !l.is_empty()) {
        let row: Vec<&str> = line.split(' ').collect();
        let s = size(row[0]);
        let got = [s.width_mm.to_string(), s.height_mm.to_string(), s.width_pt.to_string(), s.height_pt.to_string()];
        assert_eq!(got, row[1..], "{}", row[0]);
        // The same sides find the name again, in mm and in the points of that table.
        let back = ok(&format!("{} x {} mm", row[1], row[2]), "");
        assert_eq!((back.size.unwrap().name.unwrap().as_str(), back.matched), (row[0], Some(Match::Exact)));
        let back = ok(&format!("{}x{}pt", row[3], row[4]), "");
        assert_eq!(back.size.unwrap().name.unwrap(), row[0], "{line}");
        rows += 1;
    }
    assert_eq!((rows, all().len()), (33, 37));
}

/// DL is 110 x 220 mm in ISO 269 (Kuhn's table of envelopes). Letter 8.5 x 11, Legal 8.5 x 14
/// and Tabloid 11 x 17 in (ANSI/ASME Y14.1 sizes A and B; papersizes.org), at 25.4 mm and 72 pt per inch.
#[test]
fn dl_and_north_american() {
    for (name, mm, inch, pt) in [
        ("DL", (110.0, 220.0), (4.33, 8.66), (312, 624)),
        ("Letter", (215.9, 279.4), (8.5, 11.0), (612, 792)),
        ("Legal", (215.9, 355.6), (8.5, 14.0), (612, 1008)),
        ("Tabloid", (279.4, 431.8), (11.0, 17.0), (792, 1224)),
        ("Ledger", (279.4, 431.8), (11.0, 17.0), (792, 1224)),
    ] {
        let s = size(name);
        assert_eq!(((s.width_mm, s.height_mm), (s.width_in, s.height_in), (s.width_pt, s.height_pt)), (mm, inch, pt), "{name}");
    }
}

/// Values that are widely published: A4 2480 x 3508 at 300 DPI, 794 x 1123 at 96 (the CSS pixel), and so on.
#[test]
fn published_pixels() {
    for (name, dpi, w, h) in [
        ("A4", "300", 2480, 3508),
        ("A4", "", 2480, 3508),
        ("A4", "96", 794, 1123),
        ("A4", "72", 595, 842),
        ("A4", "150", 1240, 1754),
        ("A4", "600", 4961, 7016),
        ("A3", "300", 3508, 4961),
        ("A0", "300", 9933, 14043),
        ("A5", "300", 1748, 2480),
        ("Letter", "300", 2550, 3300),
        ("Letter", "96", 816, 1056),
        ("Legal", "300", 2550, 4200),
        ("Tabloid", "300", 3300, 5100),
        // 8.5 x 75 = 637.5: a half goes up
        ("Letter", "75", 638, 825),
    ] {
        let s = ok(name, dpi).size.unwrap();
        assert_eq!((s.width_px, s.height_px), (w, h), "{name} {dpi}");
    }
    let s = size("A4");
    // 210 x 297 = 62370 mm2; / 645.16 = 96.67; 297 / 210 = 1.41429
    assert_eq!((s.width_in, s.height_in, s.area_cm2, s.area_m2, s.area_sq_in, s.aspect_ratio), (8.27, 11.69, 623.7, 0.06237, 96.67, 1.4143));
    assert_eq!((s.width_pt_exact, s.height_pt_exact), (595.28, 841.89));
    let list: Vec<_> = s.pixels_by_dpi.iter().map(|p| (p.dpi, p.width, p.height)).collect();
    assert_eq!(list[..3], [(72.0, 595, 842), (96.0, 794, 1123), (150.0, 1240, 1754)]);
    assert_eq!(ok("A4", "250").size.unwrap().pixels_by_dpi.len(), 7);
}

#[test]
fn names() {
    for text in ["A4", "a4", " A4 ", "DIN A4", "din-a4", "DINA4", "ISO A4", "ISO 216 A4", "DIN EN ISO 216 A4", "DIN 476 A4", "A 4", "A-4", "A4 paper", "a4 paper size", "paper size A4", "А4", "Ａ４", "A4 (portrait)", "ISO A4, portrait"] {
        let s = size(text);
        assert_eq!((s.name.as_deref(), s.width_mm), (Some("A4"), 210.0), "{text}");
    }
    for text in ["letter", "US Letter", "us-letter", "Letter size", "letter paper"] {
        assert_eq!(size(text).name.unwrap(), "Letter", "{text}");
    }
    for text in ["DL", "dl envelope", "DIN lang", "ISO 269 DL", "DL size"] {
        assert_eq!(size(text).name.unwrap(), "DL", "{text}");
    }
    for text in ["tabloid", "Ledger", "Tabloid/Ledger", "US Tabloid"] {
        assert_eq!(size(text).name.unwrap(), "Tabloid/Ledger", "{text}");
    }
    assert_eq!(size("C4 envelope").name.unwrap(), "C4");
    assert_eq!(size("B5 envelope").name.unwrap(), "B5");
    for text in ["A4 landscape", "landscape A4", "A4 Landscape paper"] {
        let s = size(text);
        assert_eq!((s.width_mm, s.height_mm, s.width_px, s.height_px, s.orientation), (297.0, 210.0, 3508, 2480, "landscape"), "{text}");
    }
    // Every name in the results is accepted again.
    for n in all() {
        assert_eq!(size(&n.name).name.unwrap(), n.name);
    }
}

#[test]
fn sides_in_many_forms() {
    for text in [
        "8.5x11", "8.5 x 11 in", "8.5in x 11in", "8.5\" x 11\"", "8½ × 11", "8½ x 11 in", "8 1/2 x 11", "8-1/2 x 11 inches", "8 ½ x 11\"", "8,5 x 11 in", "8.5 by 11", "8.5 X 11 IN",
        "11x8.5", "215.9 x 279.4 mm", "215.9x279.4", "21.59 x 27.94 cm", "612 x 792 pt", "8.5″ × 11″", "8.5'' x 11''", "８.５×１１", "8.5 in. x 11 in.", "8.500 x 11.000 in", "279.4 mm x 8.5 in",
    ] {
        let r = ok(text, "");
        assert_eq!((r.size.unwrap().name.as_deref(), r.matched), (Some("Letter"), Some(Match::Exact)), "{text}");
    }
    for text in ["210x297mm", "210 mm x 297 mm", "210mmx297mm", "210 * 297 mm", "210 × 297 MM", "210x297", "21 x 29.7 cm", "21,0 x 29,7 cm", "0.21 x 0.297 m", "297x210mm", "297 x 210 mm landscape", "210 х 297 mm", "210 millimeters by 297 millimeters"] {
        let r = ok(text, "");
        assert_eq!((r.size.unwrap().name.as_deref(), r.matched), (Some("A4"), Some(Match::Exact)), "{text}");
    }
    // The approximations in inches and points that people use; Kuhn lists A4 as 8 1/4 x 11 3/4 in and Letter as 216 x 279 mm.
    for (text, name) in [("8.27 x 11.69 in", "A4"), ("8.3 x 11.7", "A4"), ("8 1/4 x 11 3/4 in", "A4"), ("595 x 842 pt", "A4"), ("216 x 279 mm", "Letter"), ("216 x 356 mm", "Legal"), ("279 x 432 mm", "Tabloid/Ledger"), ("21.6 x 27.9 cm", "Letter")] {
        let r = ok(text, "");
        assert_eq!((r.size.unwrap().name.as_deref(), r.matched), (Some(name), Some(Match::Rounded)), "{text}");
    }
    for text in ["2480x3508px", "2480px x 3508px", "2480pxx3508px", "2480 pixels x 3508 pixels", "3508 x 2480 px", "2,480 x 3,508 px", "2480 x 3507 px"] {
        let r = ok(text, "300 dpi");
        assert_eq!((r.size.unwrap().name.as_deref(), r.matched), (Some("A4"), Some(Match::Rounded)), "{text}");
    }
}

/// 11 x 8.5 is the same sheet as 8.5 x 11, and the result keeps the order that was given.
#[test]
fn landscape() {
    let r = ok("11x8.5", "");
    let s = r.size.unwrap();
    assert_eq!((s.width_mm, s.height_mm, s.width_px, s.height_px), (279.4, 215.9, 3300, 2550));
    assert!(r.notes.iter().any(|n| n.contains("landscape. 8.5 × 11 in is the same sheet")), "{:?}", r.notes);
}

/// By hand from the table: 182 x 257 is 6 and 7 mm more than B5 (176 x 250).
#[test]
fn nearest_and_difference() {
    let r = ok("182 x 257 mm", "");
    assert_eq!((r.matched, r.nearest[0].name.as_str(), r.nearest[0].difference_width_mm, r.nearest[0].difference_height_mm), (Some(Match::Nearest), "B5", 6.0, 7.0));
    assert_eq!(r.summary, "182 × 257 mm is not a named size here. The nearest is B5 (176 × 250 mm): yours is 6 mm wider and 7 mm taller");
    assert!(r.notes.iter().any(|n| n.contains("JIS B")));
    let given = r.given.unwrap();
    // 182 / 25.4 x 300 = 2149.6
    assert_eq!((given.width_mm, given.width_px, given.name), (182.0, 2150, None));
    let r = ok("257 x 182 mm", "");
    assert_eq!((r.nearest[0].width_mm, r.nearest[0].difference_width_mm, r.nearest[0].difference_height_mm), (250.0, 7.0, 6.0));
    // ISO 216 allows 2 mm between 150 and 600 mm, and 1.5 mm up to 150 mm.
    assert_eq!(ok("212 x 295 mm", "").matched, Some(Match::WithinTolerance));
    assert_eq!(ok("212 x 295 mm", "").summary, "212 × 295 mm is not exactly a named size, but it is within the ISO 216 tolerance of A4 (210 × 297 mm): yours is 2 mm wider and 2 mm shorter");
    // A whole inch is too coarse for Letter, and one pixel is too coarse at 1 DPI.
    assert_eq!((ok("9 x 11 in", "").matched, ok("10 x 12 px", "1").matched), (Some(Match::Nearest), Some(Match::Nearest)));
    assert_eq!(ok("212.1 x 297 mm", "").matched, Some(Match::Nearest));
    assert_eq!(ok("106.5 x 148 mm", "").matched, Some(Match::WithinTolerance));
    assert_eq!(ok("107 x 148 mm", "").matched, Some(Match::Nearest));
    let r = ok("210 x 210 mm", "");
    assert_eq!((r.given.unwrap().orientation, r.matched), ("square", Some(Match::Nearest)));
}

#[test]
fn two_readings() {
    // Pixels without a DPI: 2480 x 3508 is A4 at 300 and A2 (420 x 594 mm) at 150.
    let r = ok("2480 x 3508 px", "");
    assert_eq!((r.summary.as_str(), r.size.is_none(), r.dpi, r.readings.len()), ("2480 × 3508 px is A2 at 150 DPI or A4 at 300 DPI", true, None, 6));
    // mm and px are different things.
    assert_eq!(ok("297x210mm", "").size.unwrap().name.unwrap(), "A4");
    let r = ok("297x210 px", "");
    assert!(r.size.is_none() && r.readings[0].nearest.name == "A7", "{r:?}");
    // No unit: one reading is used and named, two are refused.
    assert!(ok("210x297", "").notes[0].contains("read in mm, because that gives A4"));
    assert!(ok("8.5x11", "").notes[0].contains("read in inches, because that gives Letter"));
    refused("74x105", "A7 in mm or A10 in pt");
    refused("2480x3508", "A2 in px at 150 DPI or A4 in px at 300 DPI");
    refused("595x842", "A4 in pt");
    refused("200x300", "has no unit");
    refused("9x11", "has no unit");
    // ISO or JIS
    assert!(ok("B5", "").notes[0].contains("JIS"));
    for text in ["JIS B5", "B5 (JIS)", "JB5", "Japanese B5"] {
        refused(text, "JIS");
    }
    // 8 1/2 without the space
    refused("81/2 x 11 in", "not a fraction");
    refused("A4 envelope", "C4");
    refused("DL paper", "99 x 210 mm");
    assert!(ok("DL", "").notes[0].contains("99 × 210"));
    assert!(ok("Ledger", "").notes[0].contains("17 × 11 in"));
    refused("AO", "digit zero");
    refused("A1O", "digit zero");
    // Thousands or decimals: only one of them is a sheet.
    assert_eq!(ok("1,000 x 1,414 mm", "").size.unwrap().name.unwrap(), "B0");
    let r = ok("1.000 x 1.414 mm", "");
    assert_eq!(r.size.unwrap().name.unwrap(), "B0");
    assert!(r.notes[0].contains("\"1.000\" was read as 1000"), "{:?}", r.notes);
    assert_eq!(ok("0.841 x 1,189 m", "").size.unwrap().name.unwrap(), "A0");
    refused("10,000 x 14,000 px", "could be 10000 or 10");
    // DPI
    assert!(lookup("A4", "1,200").unwrap_err().contains("could be 1200 or 1.2"));
    assert_eq!(ok("A4", "1200").dpi, Some(1200.0));
    refused("8.5 x 11 in landscape", "contradicts itself");
}

#[test]
fn errors() {
    for (text, part) in [
        ("", "missing"),
        ("  ", "missing"),
        ("A11", "from 0 to 10"),
        ("2A0", "ISO A0 to A10"),
        ("A", "needs a number"),
        ("A04", "not a size"),
        ("A4+", "not a size"),
        ("Executive", "not a size"),
        ("RA4", "not a size"),
        ("A4 A3", "more than one"),
        ("A4, A3", "more than one"),
        ("A4 (210 x 297 mm)", "more than one"),
        ("A4 at 300 dpi", "the number in dpi"),
        ("A4 in mm", "contains a unit"),
        ("about 210 x 297 mm", "not a size"),
        ("x 297 mm", "not a size"),
        ("ISO Letter", "does not have this size"),
        ("US A4", "does not have this size"),
        ("B0 envelope", "not an ISO 269 envelope"),
        ("Letter envelope", "not in this tool"),
        ("iso 216", "not a size"),
        ("paper 3", "not a size"),
        ("()", "not a size"),
        ("A4 landscape portrait", "twice"),
        ("210 mm", "exactly two sides"),
        ("210 x 297 x 3 mm", "exactly two sides"),
        ("210 x mm", "no number"),
        ("210 x 297 mm (net)", "not a unit"),
        ("210 x 297 mm A4", "not a unit"),
        ("8 x 10 ft", "feet"),
        ("8' x 10'", "feet"),
        ("-210 x 297 mm", "negative"),
        ("0 x 297 mm", "out of range"),
        ("9 x 297 mm", "out of range"),
        ("210 x 5001 mm", "out of range"),
        ("2480.5 x 3508 px", "whole number"),
        ("2480 px x 297 mm", "pixels for one side"),
        ("1 189 x 841 mm", "without spaces"),
        ("8 1/2 x 11 mm", "only read in inches"),
        ("8 1/3 x 11 in", "not a fraction"),
        ("2e2 x 297 mm", "not a unit"),
        ("1/0 x 1/2 in", "not a fraction"),
        ("размер", "not a size"),
        ("½½½ x 11", "not a fraction"),
        ("210 x 297 µm", "not a unit"),
    ] {
        refused(text, part);
    }
    refused(&"é".repeat(MAX_CHARS + 1), "longer than 200");
    assert!(lookup(&"9".repeat(MAX_CHARS), "").is_err());
    for dpi in ["0", "-300", "300x600", "10001", "abc", "300 dots", "3 00", "1e2"] {
        assert!(lookup("A4", dpi).unwrap_err().starts_with("DPI: "), "{dpi}");
    }
}

/// Nothing panics, whatever is put together.
#[test]
fn no_panics() {
    let pieces = ["a4", "b", "dl", "iso", "216", "x", "×", "8½", "1/2", "-", "'", "\"", "mm", "px", "p", "by", " ", "é", "𝟜", "1,189", ".", "/", "landscape", "0", "envelope", "İ"];
    for a in pieces {
        for b in pieces {
            for c in pieces {
                if let Ok(r) = lookup(&format!("{a}{b}{c}"), "") {
                    r.report();
                }
            }
        }
    }
}

/// The table on the page is the one in the code.
#[test]
fn page_table() {
    let page = include_str!("../../page/content.md");
    for n in all() {
        let s = size(&n.name);
        let row = format!("| {} | {} × {} | {} × {} | {} × {} |", n.name, s.width_mm, s.height_mm, s.width_in, s.height_in, s.width_px, s.height_px);
        assert!(page.contains(&row), "{row}");
    }
}

#[test]
fn report_text() {
    let text = ok("A4", "96").report();
    assert!(text.starts_with("A4: 210 × 297 mm\n\nA4, portrait (ISO 216)\nMillimeters: 210 × 297 mm\n"), "{text}");
    assert!(text.contains("\nInches: 8.27 × 11.69 in\nPixels at 96 DPI: 794 × 1123 px\nPoints (1/72 in): 595 × 842 pt"), "{text}");
    assert_eq!(ok("A4", "96").summary, "A4 portrait: 210 × 297 mm = 8.27 × 11.69 in = 794 × 1123 px at 96 DPI");
    assert!(ok("2480 x 3508 px", "").report().contains("
- 300 DPI: 209.97 × 297.01 mm (A4, rounded)
"));
    assert!(ok("182 x 257 mm", "").report().contains("
Your size
Millimeters: 182 × 257 mm
"));
}

/// Every mm size without a unit: one reading, or an error that lists them. Never another size.
#[test]
fn without_a_unit() {
    let mut refused = Vec::new();
    for n in all() {
        match lookup(&format!("{}x{}", n.short_mm(), n.long_mm()), "") {
            Ok(r) => assert_eq!(r.size.unwrap().name.unwrap(), n.name),
            Err(e) => {
                assert!(e.contains(&format!("{} in mm", n.name)), "{e}");
                refused.push(n.name);
            }
        }
    }
    assert_eq!(refused, ["A7", "B6", "B7"]);
}
