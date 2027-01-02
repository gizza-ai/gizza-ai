use super::*;

fn ok(colors: &str, space: &str) -> Mixed {
    mix(colors, space, 0).unwrap_or_else(|e| panic!("{colors}: {e}"))
}

fn err(colors: &str) -> String {
    match mix(colors, "", 0) {
        Err(e) => e,
        Ok(m) => panic!("{colors} gave {}", m.hex),
    }
}

/// The mix before any rounding.
fn exact(colors: &str, space: &str) -> Color {
    let (mut notes, space) = (Vec::new(), space_named(space).unwrap());
    let items = parse::items(colors, &mut notes).unwrap();
    let (p, sum) = normalize(&items, &mut notes).unwrap();
    let converted: Vec<Color> = items.iter().map(|i| i.color.to(space)).collect();
    let mut c = blend(&converted, &p, &mut notes).without_none();
    c.alpha = c.alpha.map(|a| a * sum / 100.0);
    c
}

/// Same color and alpha, as far as the reference gives digits.
fn check(colors: &str, space: &str, expected: &str) {
    let got = exact(colors, space);
    let want = parse::items(&format!("{expected}, red"), &mut Vec::new()).unwrap()[0].color.without_none();
    let near = |a: f64, b: f64, by: f64| (a - b).abs() <= by;
    assert!(near(got.alpha.unwrap(), want.alpha.unwrap(), 1e-4), "{space}: {colors}: alpha {:?}", got.alpha);
    let (a, b) = (got.to(Space::Oklab).values(), want.to(Space::Oklab).values());
    assert!((0..3).all(|i| near(a[i], b[i], 1e-4)), "{space}: {colors}: {a:?}, not {b:?}");
}

/// web-platform-tests, css/css-color/parsing/color-computed-color-mix-function.html (2026-12-31).
/// 253 of its cases were run once; these are some of each kind. Left out: calc(), other hue rules, a
/// single color, and OKLCH chroma over 1. `lch(0.1 ...)` is written as `lch(0.1% ...)`.
#[test]
fn web_platform_tests() {
    for (space, colors, expected) in include!("wpt.rs") {
        check(colors, space, expected);
    }
}

/// The worked examples in CSS Color 5, sections 3.2 and 3.3 (drafts.csswg.org/css-color-5).
#[test]
fn css_color_5_examples() {
    for shares in ["purple 50%, plum 50%", "purple 50%, plum", "purple, plum 50%", "purple, plum", "plum, purple", "purple 80%, plum 80%"] {
        let c = exact(shares, "lch").values();
        assert!((c[0] - 51.51).abs() < 0.01 && (c[1] - 52.21).abs() < 0.01 && (c[2] - 325.8).abs() < 0.05, "{shares}: {c:?}");
    }
    assert_eq!(ok("purple 30%, plum 30%", "lch").alpha, 0.6);
    for (colors, space, want) in [
        ("peru 40%, palegoldenrod", "lch", [79.7256, 40.448, 84.771]),
        ("teal 65%, olive", "lch", [49.4429, 40.4830, 162.5452]),
        ("teal 0%, olive 0%", "oklch", [0.5619, 0.10965, 152.3]),
    ] {
        let c = exact(colors, space).values();
        assert!((0..3).all(|i| (c[i] - want[i]).abs() < want[i] * 1e-3), "{colors}: {c:?}");
    }
    let m = ok("teal 0%, olive 0%", "oklch");
    assert_eq!(m.alpha, 0.0);
    assert!(m.notes[0].contains("fully transparent"));
}

/// Chromium 161, getComputedStyle() of color-mix() with the same text.
#[test]
fn chromium() {
    check("red, blue", "", "oklab(0.539974 0.0962086 -0.0928316)");
    check("red 30%, blue 30%", "oklab", "oklab(0.539974 0.0962086 -0.0928316 / 0.6)");
    check("white, blue", "lch", "lch(64.7821 65.6161 301.368)");
    check("red, blue", "hwb", "color(srgb 1 0 1)");
    check("oklch(0.5 none 0), red", "oklch", "oklch(0.563983 0.257704 14.6173)");
    // color-mix(in oklab, color-mix(in oklab, red, blue 33.3%), lime 25%), because browsers take two colors.
    check("red 50.025%, blue 24.975%, lime 25%", "oklab", "oklab(0.643631 0.0459286 0.0300338)");
    check("red 1, lime 1, blue 1", "lch", "lch(57.2244 117.13 38.8677)");
    check("blue, yellow", "srgb-linear", "color(srgb-linear 0.5 0.5 0.5)");
    check("#3498db 30%, #e74c3c", "oklab", "oklab(0.637406 0.0997482 0.0308618)");
    // Outside of sRGB, HSL has to work with values over 100%.
    check("color(display-p3 0 1 0) 100%, black 0%", "hsl", "color(srgb -0.511788 1.0183 -0.310674)");
}

/// color.js 0.7.1: toGamut({ space: "srgb", method: "css" }).
#[test]
fn gamut_mapping() {
    for (color, want) in [("oklch(0.07 0.23 252.52)", "#000012"), ("oklch(60% 0.2 230)", "#008ec4"), ("oklch(70.75% 0.2701 66.99)", "#e78600")] {
        let m = ok(&format!("{color}, white 0%"), "oklch");
        assert_eq!((m.hex.as_str(), m.gamut_mapped), (want, true));
        assert!(m.notes[0].contains("outside of sRGB"));
    }
    assert!(!ok("red, blue", "oklab").gamut_mapped);
    assert!(!ok("red 100%, blue 0%", "oklch").gamut_mapped);
}

/// Chromium 161 for the mix, color.js 0.7.1 for the formats, and for all of the last one.
#[test]
fn all_formats() {
    let m = ok("red, blue", "srgb");
    assert_eq!((m.hex.as_str(), m.rgb.as_str(), m.hsl.as_str()), ("#800080", "rgb(128 0 128)", "hsl(300 100% 25%)"));
    assert_eq!((m.oklch.as_str(), m.css.as_str()), ("oklch(41.97% 0.1929 328.36)", "color-mix(in srgb, red, blue)"));
    let m = ok("white, black", "oklch");
    assert_eq!((m.hex.as_str(), m.oklch.as_str(), m.hsl.as_str()), ("#636363", "oklch(50% 0 0)", "hsl(0 0% 38.86%)"));
    let m = ok("#ff000080, transparent", "srgb");
    assert_eq!((m.hex.as_str(), m.rgb.as_str()), ("#ff000040", "rgb(255 0 0 / 0.251)"));
    let m = ok("#3498db 30%, #e74c3c", "");
    assert_eq!((m.hex.as_str(), m.hsl.as_str(), m.oklch.as_str()), ("#c27074", "hsl(356.95 40.49% 60.09%)", "oklch(63.74% 0.1044 17.19)"));
}

/// Mixing red with gray keeps the red hue: gray has none.
#[test]
fn gray_has_no_hue() {
    for space in ["oklch", "lch", "hsl", "hwb"] {
        let gray = exact("blue, #808080", space).values();
        let blue = exact("blue, blue", space).values();
        let i = space_named(space).unwrap().hue().unwrap();
        assert!((gray[i] - blue[i]).abs() < 1e-9, "{space}");
    }
}

#[test]
fn css_text() {
    let css = |c, s| ok(c, s).css;
    assert_eq!(css("red 30%, blue", ""), "color-mix(in oklab, red 30%, blue)");
    assert_eq!(css("red 30%, blue 20%", "lab"), "color-mix(in lab, red 30%, blue 20%)");
    assert_eq!(css("red 2, blue 1", ""), "color-mix(in oklab, red 66.666667%, blue)");
    assert_eq!(css("red, lime, blue", ""), "color-mix(in oklab, color-mix(in oklab, red, lime), blue 33.333333%)");
    assert_eq!(css("red 20%, lime 20%, blue 10%", ""), "color-mix(in oklab, color-mix(in oklab, red, lime) 40%, blue 10%)");
    // Old and short forms become CSS that color-mix() takes.
    assert_eq!(css("ff0000, rgba(1, 2, 3, 0.5)", ""), "color-mix(in oklab, #ff0000, rgb(1 2 3 / 0.5))");
    assert_eq!(css("hsl(120°, 50, 40%), COLOR(display-p3 1 0 0)", ""), "color-mix(in oklab, hsl(120deg 50% 40%), color(display-p3 1 0 0))");
}

#[test]
fn steps() {
    let m = mix("white, black", "srgb", 5).unwrap();
    let got: Vec<_> = m.steps.iter().map(|s| (s.percent, s.hex.as_str())).collect();
    assert_eq!(got, [(0.0, "#ffffff"), (25.0, "#bfbfbf"), (50.0, "#808080"), (75.0, "#404040"), (100.0, "#000000")]);
    assert_eq!(m.steps[1].css, "color-mix(in srgb, white, black 25%)");
    let m = mix("red 10%, blue", "oklch", 32).unwrap();
    assert_eq!((m.steps.len(), m.steps[0].hex.as_str(), m.steps[31].hex.as_str()), (32, "#ff0000", "#0000ff"));
    assert!(m.notes.iter().any(|n| n.contains("do not use the shares")));
    assert!(mix("red, blue, lime", "", 3).unwrap_err().contains("there are 3 colors"));
    for n in [-1, 1, 33, i64::MAX, i64::MIN] {
        assert!(mix("red, blue", "", n).unwrap_err().contains("from 2 to 32"));
    }
    assert_eq!((steps_field(" "), steps_field("5")), (Ok(0), Ok(5)));
    assert!(steps_field("2.5").is_err() && steps_field("1,000").is_err());
}

/// Input that a person could mean in two ways: an error with the fix, or a note with the reading.
#[test]
fn ambiguous_input() {
    let note = |c: &str, s: &str, part: &str| {
        let m = ok(c, s);
        assert!(m.notes.iter().any(|n| n.contains(part)), "{c}: {:?}", m.notes);
        m
    };
    // Parts or percent?
    let m = note("red 30, blue 30", "", "read as parts of 60: red 50%, blue 50%");
    assert_eq!(m.alpha, 1.0);
    assert!(err("red 30, blue").contains("Give every color a %"));
    assert!(err("red 30%, blue 70").contains("Give every color a %"));
    assert!(err("red 200%, blue 100%").contains("red 200, blue 100"));
    // A transparent mix, or a mistake in the sum?
    note("red 30%, blue 30%", "", "alpha is multiplied by 0.6");
    note("red 80%, blue 40%", "", "scaled to 100%: red 66.67%, blue 33.33%");
    note("red 60%, blue 40%, lime", "", "without one got 0%");
    // Decimal commas and thousands separators.
    assert!(err("red 33,3%, blue 66,7%").contains("decimals need a point"));
    assert!(err("red 1,500, blue 500").contains("without a color"));
    assert!(err("rgba(52,152,219,0,5), red").contains("It has 5"));
    // Hex or number?
    assert!(err("808080, red").contains("needs a # (#808080)"));
    assert!(err("1e3 50%, red").contains("needs a #"));
    assert!(err("red 000000").contains("only"));
    assert!(err("red 000000, blue 1").contains("write #000000"));
    assert!(err("0xff112233, red").contains("alpha may come first or last"));
    // Three numbers or three colors?
    assert!(err("255, 0, 0").contains("rgb(255 0 0)"));
    // One name or two?
    assert!(err("light blue, red").contains("as one word, lightblue"));
    assert!(err("red blue").contains("only"));
    assert!(err("red blue, lime").contains("more than one color"));
    assert!(err("dusty rose, lime").contains("\"dusty\" is not a color"));
    // 0 to 1, or 0 to 255 and 0% to 100%?
    assert!(err("rgb(0.2 0.6 0.86), red").contains("color(srgb 0.2 0.6 0.86)"));
    note("rgb(1, 1, 1), red", "", "almost black");
    assert!(err("hsl(120, 1, 0.5), red").contains("could mean 1% or 100%"));
    assert!(err("rgb(255 0 0 / 50), red").contains("0% to 100%"));
    assert!(err("oklch(62.8 0.25 29), red").contains("0% to 100%"));
    assert!(err("lch(0.6 50 30), red").contains("from 0 to 100"));
    // Which way around the circle?
    note("red, cyan", "hsl", "exactly opposite");
    note("red, lime, blue", "hsl", "order of three or more");
    // Two ways to name the space.
    assert!(err("color-mix(in lch, red, blue)").contains("set the space to lch"));
}

#[test]
fn wrong_input() {
    for (input, part) in [
        ("", "There is none"),
        (" \n,; ", "There is none"),
        ("red", "There is only \"red\""),
        ("rood, blue", "\"rood\" is not a color"),
        ("#12345, blue", "has 5 hex digits"),
        ("#gg0000, blue", "is not a color"),
        ("rgb(1 2, blue", "The ) is missing"),
        ("red), blue", "without a ("),
        ("rgb(calc(1) 2 3), blue", "calc()"),
        ("rgb(1 2), blue", "needs 3 values"),
        ("rgb(1 2 3 4), blue", "needs 3 values"),
        ("rgb(300 0 0), blue", "Use 0 to 255"),
        ("rgb(nan 0 0), blue", "is not a number"),
        ("cmyk(0 0 0 0), blue", "not known here"),
        ("color(rec2020 1 0 0), blue", "color() can be used with"),
        ("currentcolor, blue", "is not a color"),
        ("red -5%, blue", "cannot be negative"),
        ("red 0, blue 0", "All the parts are 0"),
        ("red 50% 20%, blue", "more than one share"),
        ("röd 50%, 😀", "\"röd\" is not a color"),
        ("ééé, blue", "is not a color"),
        ("red inf%, blue", "is not a color"),
        ("hsl(1e9 50% 50%), blue", "too large"),
    ] {
        assert!(err(input).contains(part), "{input}: {}", err(input));
    }
    assert!(mix("red, blue", "cmyk", 0).unwrap_err().contains("Use one of oklab"));
}

#[test]
fn limits() {
    assert_eq!(ok(&vec!["red"; MAX_COLORS].join(","), "lch").hex, "#ff0000");
    assert!(err(&vec!["red"; MAX_COLORS + 1].join(",")).contains("The limit is 16"));
    let pad = |n: usize| format!("red,blue{}", " ".repeat(n - 8));
    assert_eq!(ok(&pad(MAX_CHARS), "").hex, "#8c53a2");
    assert!(err(&pad(MAX_CHARS + 1)).contains("too long"));
}

#[test]
fn separators() {
    let want = ok("red 25%, blue 75%", "").hex;
    for same in ["red 25%\nblue 75%", "25% red; 75% blue", "RED 25 %,\r\n#00F 75%,", "rgb(100% 0 0)25%, hsl(240 100% 50%)", "red 1, blue 3", "red 0.25, blue 0.75"] {
        assert_eq!(ok(same, " OKLab ").hex, want, "{same}");
    }
}

#[test]
fn text_output() {
    let t = text(&mix("red 2, blue 2", "srgb", 3).unwrap());
    assert!(t.starts_with("HEX    #800080\nRGB    rgb(128 0 128)\nHSL    hsl(300 100% 25%)\nOKLCH  oklch("), "{t}");
    assert!(t.contains("\n     50%  #ff0000    red\n") && t.contains("\nSteps from red to blue\n      0%  #ff0000\n     50%  #800080\n"), "{t}");
}
