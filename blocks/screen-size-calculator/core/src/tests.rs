use super::*;

fn input<'a>(pairs: &[(&str, &'a str)]) -> Input<'a> {
    let mut i = Input::default();
    for (k, v) in pairs {
        let field = match *k {
            "d" => &mut i.diagonal,
            "a" => &mut i.aspect_ratio,
            "r" => &mut i.resolution,
            "w" => &mut i.width,
            "h" => &mut i.height,
            "d2" => &mut i.diagonal_2,
            "a2" => &mut i.aspect_ratio_2,
            "r2" => &mut i.resolution_2,
            _ => panic!("{k}"),
        };
        *field = v;
    }
    i
}
fn ok(pairs: &[(&str, &str)]) -> Outcome {
    calculate(&input(pairs)).unwrap_or_else(|e| panic!("{pairs:?}: {e}"))
}
fn err(pairs: &[(&str, &str)]) -> String {
    match calculate(&input(pairs)) {
        Ok(o) => panic!("{pairs:?}: {}", o.summary),
        Err(e) => e,
    }
}
fn sides(o: &Outcome) -> (f64, f64) {
    (o.screens[0].width_in.value, o.screens[0].height_in.value)
}
fn noted(o: &Outcome, text: &str) -> bool {
    o.notes.iter().any(|n| n.contains(text))
}

// python_cases.txt: 120 screens calculated with mpmath (50 digits), formulas and seed in the notes.
#[test]
fn against_python() {
    let mut count = 0;
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split(' ').collect();
        let diagonal = format!("{} in", f[1]);
        let o = ok(&[("d", &diagonal), (if f[0] == "R" { "a" } else { "r" }, f[2])]);
        let s = &o.screens[0];
        let close = |got: &Shown, want: &str| {
            let want: f64 = want.parse().unwrap();
            let decimals = got.text.split_once('.').map_or(0, |p| p.1.len()) as i32;
            assert!((got.value - want).abs() <= 0.5001 * 10f64.powi(-decimals), "{line}: {} {want}", got.text);
            assert!((got.value / want - 1.0).abs() < 0.0051, "{line}: {} {want}", got.text);
        };
        close(&s.width_in, f[3]);
        close(&s.height_in, f[4]);
        close(&s.area_sq_in, f[5]);
        if let Some(p) = &s.pixels {
            close(&p.ppi, f[6]);
            close(&p.dot_pitch_mm, f[7]);
        }
        count += 1;
    }
    assert_eq!(count, 120);
}

// Python: 55 × 16 ÷ hypot(16, 9) = 47.9367, 26.9644; area 1292.5816; × 2.54 = 121.759, 68.489.
#[test]
fn tv_55() {
    let o = ok(&[("d", "55 in"), ("a", "16:9")]);
    assert_eq!(o.summary, "55 in, 16:9: 47.94 × 26.96 in (121.8 × 68.5 cm)");
    let s = &o.screens[0];
    assert_eq!((s.area_sq_in.text.as_str(), s.area_sq_cm.text.as_str(), s.diagonal_cm.text.as_str()), ("1292.6", "8339.2", "139.7"));
    assert!(o.notes.is_empty(), "{:?}", o.notes);
}

// Python: (65 ÷ 55)² − 1 = 39.669 %, 65 ÷ 55 − 1 = 18.18 %; the other way 28.402 % and 15.38 %.
#[test]
fn two_tvs() {
    let o = ok(&[("d", "55\""), ("a", "16:9"), ("d2", "65\"")]);
    assert_eq!(o.summary, "Screen 2 has 39.7% more area than screen 1 and is 18.2% wider");
    assert!(noted(&o, "given for screen 2, so 16:9"));
    let o = ok(&[("d", "65 in"), ("d2", "55 in")]);
    assert_eq!(o.summary, "Screen 2 has 28.4% less area than screen 1 and is 15.4% narrower");
    assert!(noted(&o, "given for the two screens"));
    let o = ok(&[("d", "27 in"), ("r", "2560x1440"), ("d2", "68.58 cm"), ("r2", "4K")]);
    assert_eq!(o.summary, "Screen 2 has the same area as screen 1 and is equally wide");
    // Python: 163.178 ÷ 108.786 = 1.5
    assert_eq!(o.comparison.unwrap().ppi.unwrap().text, "50.0");
}

// Published values. Apple, technical specifications: Studio Display 27 in, 5120 × 2880, 218 ppi;
// MacBook Air 13.6 in, 2560 × 1664, 224 ppi; iPhone 15 Pro 6.1 in (6.12 measured), 2556 × 1179, 460 ppi.
// Dot pitch of a 27 in 2560 × 1440 monitor: 0.2335 mm and 108.79 PPI on a published PPI calculator.
#[test]
fn published_densities() {
    for (d, r, ppi, tolerance) in [("27 in", "5120x2880", 218.0, 0.5), ("13.6 in", "2560x1664", 224.0, 1.0), ("6.12 in", "2556x1179", 460.0, 0.5)] {
        let o = ok(&[("d", d), ("r", r)]);
        let got = o.screens[0].pixels.as_ref().unwrap().ppi.value;
        assert!((got - ppi).abs() <= tolerance, "{d} {r}: {got}");
    }
    let p = ok(&[("d", "27 in"), ("r", "2560x1440")]).screens[0].pixels.clone().unwrap();
    assert_eq!((p.ppi.text.as_str(), p.dot_pitch_mm.text.as_str(), p.megapixels.text.as_str()), ("108.79", "0.2335", "3.69"));
    let p = ok(&[("d", "27 in"), ("r", "3840x2160")]).screens[0].pixels.clone().unwrap();
    assert_eq!(p.ppi.text, "163.18");
    let o = ok(&[("d", "6.1 in"), ("r", "2556x1179")]);
    assert_eq!(o.screens[0].pixels.as_ref().unwrap().ppi.text, "461.44");
    assert!(noted(&o, "Makers round the diagonal"));
    assert!(noted(&o, "Held upright it is 2.56 in wide and 5.54 in high"));
}

// Python, hypot as above. 3-4-5 triangle: 10 in at 4:3 is 8 × 6 in.
#[test]
fn other_shapes_and_reverse() {
    assert_eq!(sides(&ok(&[("d", "13.3 in"), ("a", "16:10")])), (11.28, 7.05));
    assert_eq!(sides(&ok(&[("d", "10 in"), ("a", "4:3")])), (8.0, 6.0));
    let o = ok(&[("w", "47.94 in"), ("a", "16:9")]);
    assert_eq!(o.summary, "47.94 in wide, 16:9: diagonal 55.00 in (139.7 cm)");
    assert_eq!(ok(&[("h", "68.5 cm")]).screens[0].diagonal_in.text, "55.01");
    let o = ok(&[("w", "122 cm"), ("h", "69 cm")]);
    assert_eq!(o.summary, "122 cm × 69 cm: diagonal 55.18 in (140.2 cm)");
    assert_eq!(o.screens[0].ratio, "1.768:1");
    // 23.5325 in wide with 2560 pixels: 108.79
    assert_eq!(ok(&[("w", "23.5325 in"), ("r", "2560x1440")]).screens[0].pixels.as_ref().unwrap().ppi.text, "108.79");
}

// The ratio of the pixels, not the trade name. Python: 31.363 and 31.251 in wide.
#[test]
fn trade_name_21_9() {
    let o = ok(&[("d", "34 in"), ("a", "21:9"), ("r", "3440x1440")]);
    assert_eq!(sides(&o), (31.36, 13.13));
    assert!(noted(&o, "3440 × 1440 is 43:18 (2.389:1), not exactly 21:9"));
    assert_eq!(ok(&[("d", "34 in"), ("r", "2560x1080")]).screens[0].ratio, "64:27");
    let o = ok(&[("d", "34 in"), ("a", "21:9")]);
    assert_eq!(sides(&o).0, 31.25);
    assert!(noted(&o, "21:9 is a trade name"));
    assert_eq!(ok(&[("d", "16 in"), ("r", "2560x1600")]).screens[0].ratio, "16:10");
    assert!(err(&[("d", "34 in"), ("a", "16:9"), ("r", "3440x1440")]).contains("do not fit together"));
    assert!(err(&[("d", "6 in"), ("a", "16:9"), ("r", "1080x1920")]).contains("upright"));
}

#[test]
fn accepted_lengths() {
    for d in ["55", "55 in", "55in", "55\"", "55 \"", "55″", "55”", "55''", "55-inch", "55 - inch", "55-in", "55 INCHES", "55.0 in", "139.7 cm", "139.7cm", "139,7 cm", "1397 mm", "1397 Mm", "1,397 mm", "\"55 in\"", "'55\"'", "55 in.", "55 in,", "Diagonal: 55 in", "Size: 55\"", "about 55 in", "~55 in", "139.7 centimetres"] {
        let o = ok(&[("d", d), ("a", "16:9")]);
        assert_eq!(sides(&o), (47.94, 26.96), "{d}");
        assert_eq!(noted(&o, "was read as inches"), d == "55", "{d}");
        assert_eq!(noted(&o, "was left out"), d.contains("about") || d.contains('~'), "{d}");
    }
}

#[test]
fn ambiguous_or_wrong_lengths() {
    // Bare numbers: inches with a note, from 100 up a question, and next to centimeters a question.
    assert!(noted(&ok(&[("d", "80")]), "For centimeters write 80 cm"));
    for d in ["100", "139", "1397", "2540"] {
        assert!(err(&[("d", d)]).contains(&format!("write {d} cm, {d} mm or {d} in")), "{d}");
    }
    assert!(err(&[("d", "139 cm"), ("d2", "65")]).contains("Write 65 cm or 65 in"));
    assert!(err(&[("w", "122 cm"), ("h", "69")]).contains("Write 69 cm or 69 in"));
    for d in [
        "1 100 mm", "15 6 in", "55 65", "55-65 in", "55/65", "15 1/2\"", "1/2", "0x10", "5e1 in", "1O in", "55 in (139 cm)", "55 in 139 cm", "55 in TV",
        "level 55 in", "5'5\"", "5 ft", "1.4 m", "55'", "55-", "+55 in", "５５", "in", "éé", "55 дюймов", "55..5 in", "1,2,3 in", "55 in²", "\"", "55 in: 16:9",
    ] {
        assert!(err(&[("d", d)]).contains("diagonal"), "{d}");
    }
    assert!(err(&[("d", "-55 in")]).contains("below zero"));
    assert!(err(&[("d", "−55")]).contains("below zero"));
    assert!(err(&[("d", "0")]).contains("above zero"));
    assert!(err(&[("d", "55\" class")]).contains("size class"));
    assert!(err(&[("d", "15,625 in")]).contains("read as 15625"));
    assert!(err(&[("d", "0.05 in")]).contains("limits"));
    assert!(err(&[("d", &"5".repeat(101))]).contains("longer than 100"));
    // Both readings are possible here.
    assert!(noted(&ok(&[("d", "1,500 in")]), "If you mean 1.5"));
    assert!(noted(&ok(&[("d", "1.500 in")]), "If you mean 1500"));
}

#[test]
fn ratios() {
    for (a, w) in [("16:9", 47.94), ("16/9", 47.94), ("16x9", 47.94), ("16 : 9", 47.94), ("16：9", 47.94), ("Aspect ratio: 16:9", 47.94), ("16:9.", 47.94), ("1.7777777778:1", 47.94)] {
        assert_eq!(sides(&ok(&[("d", "55 in"), ("a", a)])).0, w, "{a}");
    }
    assert_eq!(ok(&[("d", "6 in"), ("a", "19,5:9")]).screens[0].ratio, "19.5:9");
    assert!(sides(&ok(&[("d", "6 in"), ("a", "9:16")])).0 < 3.0);
    // 16.9 is 16:9 or a number, 1.85 can be 1.85:1; 1:1.85 is used for cinema screens.
    for (a, part) in [
        ("16.9", "Write 16:9 and not 16.9"), ("1.85", "1.85:1 and not 1.85"), ("4,3", "one number"), ("169", "one number"),
        ("1:1.85", "1.85:1 for a wide screen or 10:18.5"), ("1920x1080", "Put it in resolution"), ("16:9:1", "could not be read"), ("16 9", "could not be read"),
        ("16-9", "could not be read"), ("16:9 or 21:9", "could not be read"), ("widescreen", "could not be read"), ("0:9", "above zero"), ("-16:9", "could not be read"),
        ("16:1", "more than 10 times"), ("1,778:1", "more than 10 times"), ("16:9 (TV)", "could not be read"), ("ｘ", "could not be read"),
    ] {
        assert!(err(&[("d", "55 in"), ("a", a)]).contains(part), "{a}: {}", err(&[("d", "55 in"), ("a", a)]));
    }
    // The advice works.
    assert_eq!(ok(&[("d", "9 in"), ("a", "10:18.5")]).screens[0].ratio, "10:18.5");
}

#[test]
fn resolutions() {
    for r in ["3840x2160", "3840 x 2160", "3840X2160", "3840×2160", "3840*2160", "3840 by 2160", "3,840 x 2,160", "3840x2160 px", "3840 px x 2160 px", "Resolution: 3840x2160", "4K", "4k uhd", "UHD"] {
        let o = ok(&[("d", "27 in"), ("r", r)]);
        assert_eq!(o.screens[0].pixels.as_ref().unwrap().ppi.text, "163.18", "{r}");
        assert_eq!(noted(&o, "4096 × 2160"), r.len() < 7, "{r}");
    }
    assert!(noted(&ok(&[("d", "24 in"), ("r", "1080p")]), "1080p was read as 1920 × 1080"));
    for (r, part) in [
        ("2K", "2560x1440 (monitors) or 2048x1080"), ("1440p", "2560x1440 or 3440x1440"), ("qhd", "960x540"), ("QHD", "960x540"), ("720p", "1366x768"), ("2160p", "5120x2160"), ("5K", "5120x2880"),
        ("16:9", "goes in aspect_ratio"), ("2560x1440@144Hz", "could not be read"), ("2560 1440", "could not be read"), ("2560,1440", "could not be read"), ("2560", "could not be read"),
        ("3.840x2.160", "without separators"), ("1920x1080x60", "could not be read"), ("1920x1080 (1080p)", "could not be read"), ("1920px x 1080", "could not be read"), ("1920px1080", "could not be read"), ("1920\u{1}x1080\u{1}", "could not be read"),
        ("16x9", "limits"), ("0x0", "limits"), ("-1920x1080", "could not be read"), ("200000x100000", "limits"), ("99999999999999999999x1", "could not be read"), ("19200x1080", "more than 10 times"), ("高清", "could not be read"),
    ] {
        assert!(err(&[("d", "27 in"), ("r", r)]).contains(part), "{r}: {}", err(&[("d", "27 in"), ("r", r)]));
    }
}

#[test]
fn what_is_missing_or_too_much() {
    assert!(err(&[]).contains("size of the screen is missing"));
    assert!(err(&[("a", "16:9")]).contains("aspect-ratio-calc"));
    // A side next to the diagonal must fit it: 47.94 x 26.96 in, or 121.76 x 68.49 cm (Python, above).
    let o = ok(&[("d", "55 in"), ("a", "16:9"), ("r", "4K"), ("w", "121.8 cm"), ("h", "68.5 cm")]);
    assert!(noted(&o, "width 121.8 cm fits the diagonal") && noted(&o, "height 68.5 cm fits"));
    assert_eq!(sides(&o), (47.94, 26.96));
    assert!(err(&[("d", "55 in"), ("w", "46 in")]).contains("with 55 in and 16:9 the width is 47.94 in (121.8 cm)"));
    assert!(err(&[("d", "55 in"), ("w", "68.5 cm"), ("h", "121.8 cm")]).contains("width 68.5 cm does not fit"));
    assert!(err(&[("d", "55"), ("w", "121.8 cm")]).contains("Write 55 cm or 55 in"));
    assert!(err(&[("w", "48 in"), ("h", "27 in"), ("a", "16:9")]).contains("leave out height"));
    assert!(err(&[("w", "48 in"), ("h", "27 in"), ("r", "4K")]).contains("leave out height"));
    assert!(err(&[("w", "48 in"), ("h", "27 mm")]).contains("more than 10 times"));
    assert!(err(&[("d", "55 in"), ("r2", "4K")]).contains("diagonal_2 is missing"));
    // The second screen has the shape of the first, or 16:9?
    assert!(err(&[("d", "34 in"), ("a", "21:9"), ("d2", "27 in")]).contains("Give aspect_ratio_2"));
    assert!(noted(&ok(&[("d", "55 in")]), "16:9 was used"));
}

#[test]
fn extremes_are_shown() {
    let o = ok(&[("d", "0.1 in"), ("a", "10:1"), ("d2", "2000 in"), ("a2", "1:10")]);
    assert_eq!(o.screens[0].height_in.text, "0.0100");
    assert_eq!(o.comparison.as_ref().unwrap().area.text, "39999999900.0");
    assert!(!o.report().contains("NaN"));
    let c = ok(&[("d", "2000 in"), ("d2", "0.1 in")]).comparison.unwrap();
    assert!(c.area.value > -100.0 && c.area.value < -99.9, "{}", c.area.text);
    let p = ok(&[("d", "0.1 in"), ("r", "100000x100000")]).screens[0].pixels.clone().unwrap();
    assert_eq!(p.dot_pitch_mm.text, "0.0000180");
}
