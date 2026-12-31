//! gizza-ai/color-format-convert core — parse a color in any common notation and
//! convert it between HEX, RGB(A), HSL, HSV and CMYK. Pure-Rust, dependency-free
//! (besides serde for the output struct).

use serde::Serialize;

/// All representations of a parsed color.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Color {
    /// `#rrggbb`, or `#rrggbbaa` when the color is not fully opaque.
    pub hex: String,
    pub rgb: String,
    pub rgba: String,
    pub hsl: String,
    pub hsv: String,
    pub cmyk: String,
    /// Alpha 0.0–1.0.
    pub alpha: f64,
}

fn round(v: f64) -> i64 {
    v.round() as i64
}

/// Parse a color string. Accepts `#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb(...)`,
/// `rgba(...)`, `hsl(...)`, `hsla(...)`. Returns (r, g, b, a) with r/g/b 0–255 and
/// a 0.0–1.0.
fn parse(input: &str) -> Result<(u8, u8, u8, f64), String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("no color given".into());
    }
    if s.ends_with(';') {
        return Err("remove the \";\" at the end: give only the color, such as #ff8800".into());
    }
    let lower = s.to_ascii_lowercase();

    if let Some(hex) = lower.strip_prefix('#') {
        return parse_hex(hex);
    }
    if let Some(rest) = lower.strip_prefix("rgba").and_then(|r| paren(r)) {
        return parse_rgb(&rest);
    }
    if let Some(rest) = lower.strip_prefix("rgb").and_then(|r| paren(r)) {
        return parse_rgb(&rest);
    }
    if let Some(rest) = lower.strip_prefix("hsla").and_then(|r| paren(r)) {
        return parse_hsl(&rest);
    }
    if let Some(rest) = lower.strip_prefix("hsl").and_then(|r| paren(r)) {
        return parse_hsl(&rest);
    }
    // Bare hex without '#'.
    if lower.chars().all(|c| c.is_ascii_hexdigit()) {
        return parse_hex(&lower);
    }
    Err("unrecognized color format (use #hex, rgb(), rgba(), hsl(), or hsla(); \
         color names such as red, HSV and CMYK are not accepted as input)"
        .into())
}

fn paren(s: &str) -> Option<String> {
    let s = s.trim();
    let inner = s.strip_prefix('(')?.strip_suffix(')')?;
    Some(inner.to_string())
}

/// Quote a piece of the input for an error message, shortened if it is long.
fn quote(x: &str) -> String {
    if x.chars().count() > 24 {
        format!("{:?}", x.chars().take(24).chain(['…']).collect::<String>())
    } else {
        format!("{x:?}")
    }
}

fn parse_hex(hex: &str) -> Result<(u8, u8, u8, f64), String> {
    let mut digits = Vec::with_capacity(8);
    let mut count = 0usize;
    for ch in hex.trim().chars() {
        let d = ch
            .to_digit(16)
            .ok_or_else(|| format!("invalid hex digit {}: use only 0-9 and a-f", quote(&ch.to_string())))?;
        count += 1;
        if count <= 8 {
            digits.push(d as u8);
        }
    }
    let bytes: Vec<u8> = match count {
        3 | 4 => digits.iter().map(|d| d * 17).collect(),
        6 | 8 => digits.chunks(2).map(|p| p[0] * 16 + p[1]).collect(),
        n => return Err(format!("hex color must be 3, 4, 6, or 8 digits, but this has {n}")),
    };
    let a = bytes.get(3).map_or(1.0, |&a| a as f64 / 255.0);
    Ok((bytes[0], bytes[1], bytes[2], a))
}

/// The values inside `rgb(...)` or `hsl(...)`.
struct Components<'a> {
    values: [&'a str; 3],
    alpha: Option<&'a str>,
    /// Comma-separated, the form in which CSS forbids mixing numbers and percentages.
    commas: bool,
}

/// Split the inside of a color function: three values separated by commas or by
/// spaces, then an optional alpha after a slash (or after a comma, if commas are used).
fn split_components<'a>(inner: &'a str, example: &str) -> Result<Components<'a>, String> {
    let (main, mut alpha) = match inner.split_once('/') {
        Some((main, alpha)) => (main, Some(alpha.trim())),
        None => (inner, None),
    };
    if alpha.is_some_and(|a| a.contains('/')) {
        return Err(format!("use a slash only once, before the alpha, such as {example}"));
    }
    let commas = main.contains(',');
    let mut parts: Vec<&str> = if commas {
        main.split(',').map(str::trim).collect()
    } else {
        main.split_whitespace().collect()
    };
    if parts.iter().any(|p| p.is_empty()) || alpha == Some("") {
        return Err(format!("a value is missing next to a comma or slash; write it like {example}"));
    }
    if parts.len() == 4 && alpha.is_none() {
        if !commas {
            return Err(format!("put a slash before the alpha when using spaces, such as {example}"));
        }
        alpha = parts.pop();
    }
    match parts[..] {
        [x, y, z] => Ok(Components { values: [x, y, z], alpha, commas }),
        _ => Err(format!(
            "expected 3 values and an optional alpha, separated by commas or spaces, such as {example}, but found {}",
            parts.len() + usize::from(alpha.is_some())
        )),
    }
}

/// Parse a number or percentage; the flag says whether it had a `%`.
fn number(x: &str, what: &str, hint: &str) -> Result<(f64, bool), String> {
    let (digits, percent) = match x.strip_suffix('%') {
        Some(p) => (p.trim(), true),
        None => (x, false),
    };
    match digits.parse::<f64>() {
        // f64 also parses "nan" and "inf", which are not CSS numbers.
        Ok(v) if v.is_finite() => Ok((v, percent)),
        _ => Err(format!("bad {what} {}: use {hint}", quote(x))),
    }
}

fn parse_rgb(inner: &str) -> Result<(u8, u8, u8, f64), String> {
    let c = split_components(inner, "rgb(52 152 219 / 0.5) or rgba(52, 152, 219, 0.5)")?;
    let hint = "a number from 0 to 255 or a percentage";
    let v = [
        number(c.values[0], "red value", hint)?,
        number(c.values[1], "green value", hint)?,
        number(c.values[2], "blue value", hint)?,
    ];
    if c.commas && v.iter().any(|x| x.1 != v[0].1) {
        return Err("rgb() with commas needs three numbers or three percentages, not a mix".into());
    }
    // 0-1 fractions, as graphics code writes them, would silently become near black.
    if v.iter().all(|x| !x.1 && (0.0..=1.0).contains(&x.0))
        && v.iter().any(|x| x.0 > 0.0)
        && c.values.iter().any(|x| x.contains('.'))
    {
        return Err("these rgb() values look like fractions from 0 to 1: \
                    write them as percentages (50% for 0.5) or as numbers from 0 to 255"
            .into());
    }
    let channel = |(v, percent): (f64, bool)| {
        round(if percent { v / 100.0 * 255.0 } else { v }).clamp(0, 255) as u8
    };
    Ok((channel(v[0]), channel(v[1]), channel(v[2]), parse_alpha(c.alpha)?))
}

fn parse_alpha(alpha: Option<&str>) -> Result<f64, String> {
    let Some(x) = alpha else { return Ok(1.0) };
    let (v, percent) = number(x, "alpha", "a number from 0 to 1 or a percentage")?;
    // Adding 0 turns -0 into 0.
    Ok((if percent { v / 100.0 } else { v }).clamp(0.0, 1.0) + 0.0)
}

fn parse_hsl(inner: &str) -> Result<(u8, u8, u8, f64), String> {
    let c = split_components(inner, "hsl(204 70% 53% / 0.5) or hsla(204, 70%, 53%, 0.5)")?;
    let hue = c.values[0];
    let h = match hue.strip_suffix("deg").unwrap_or(hue).trim().parse::<f64>() {
        Ok(h) if h.is_finite() => h,
        _ => {
            return Err(format!(
                "bad hue {}: use degrees, such as 204 or 204deg (a full circle is 360deg = 1turn = 400grad = 6.2832rad)",
                quote(hue)
            ))
        }
    };
    let s = number(c.values[1], "saturation", "a percentage such as 70%")?;
    let l = number(c.values[2], "lightness", "a percentage such as 53%")?;
    if c.commas && s.1 != l.1 {
        return Err("hsl() with commas needs a % on both saturation and lightness, such as hsl(204, 70%, 53%)".into());
    }
    // Without a % sign, 0.5 could be 0.5% or the fraction that means 50%.
    let bare = || [s, l].into_iter().filter(|x| !x.1).map(|x| x.0);
    if bare().all(|v| v <= 1.0) && bare().any(|v| v > 0.0) {
        return Err("saturation and lightness of 1 or less are ambiguous without a % sign: \
                    write 50% for the fraction 0.5, or 0.5% for half a percent"
            .into());
    }
    let (r, g, b) = hsl_to_rgb(
        h.rem_euclid(360.0),
        (s.0 / 100.0).clamp(0.0, 1.0),
        (l.0 / 100.0).clamp(0.0, 1.0),
    );
    Ok((r, g, b, parse_alpha(c.alpha)?))
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = match (h / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        round((r1 + m) * 255.0).clamp(0, 255) as u8,
        round((g1 + m) * 255.0).clamp(0, 255) as u8,
        round((b1 + m) * 255.0).clamp(0, 255) as u8,
    )
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let (rf, gf, bf) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    let l = (max + min) / 2.0;
    if d == 0.0 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == rf {
        60.0 * (((gf - bf) / d).rem_euclid(6.0))
    } else if max == gf {
        60.0 * ((bf - rf) / d + 2.0)
    } else {
        60.0 * ((rf - gf) / d + 4.0)
    };
    (h.rem_euclid(360.0), s, l)
}

fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let (rf, gf, bf) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    let v = max;
    let s = if max == 0.0 { 0.0 } else { d / max };
    let h = if d == 0.0 {
        0.0
    } else if max == rf {
        60.0 * (((gf - bf) / d).rem_euclid(6.0))
    } else if max == gf {
        60.0 * ((bf - rf) / d + 2.0)
    } else {
        60.0 * ((rf - gf) / d + 4.0)
    };
    (h.rem_euclid(360.0), s, v)
}

fn rgb_to_cmyk(r: u8, g: u8, b: u8) -> (f64, f64, f64, f64) {
    let (rf, gf, bf) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let k = 1.0 - rf.max(gf).max(bf);
    if (1.0 - k).abs() < 1e-9 {
        return (0.0, 0.0, 0.0, 1.0);
    }
    let c = (1.0 - rf - k) / (1.0 - k);
    let m = (1.0 - gf - k) / (1.0 - k);
    let y = (1.0 - bf - k) / (1.0 - k);
    (c, m, y, k)
}

/// Parse a color and return all representations.
pub fn convert(input: &str) -> Result<Color, String> {
    let (r, g, b, a) = parse(input)?;
    let (h, s, l) = rgb_to_hsl(r, g, b);
    let (hv, sv, vv) = rgb_to_hsv(r, g, b);
    let (c, m, y, k) = rgb_to_cmyk(r, g, b);
    let pct = |x: f64| round(x * 100.0);
    // 359.5 and up rounds to 360, which is reported as 0.
    let deg = |x: f64| round(x) % 360;
    let mut hex = format!("#{r:02x}{g:02x}{b:02x}");
    if a < 1.0 {
        hex.push_str(&format!("{:02x}", round(a * 255.0)));
    }

    Ok(Color {
        hex,
        rgb: format!("rgb({r}, {g}, {b})"),
        rgba: format!("rgba({r}, {g}, {b}, {})", trim_f(a)),
        hsl: format!("hsl({}, {}%, {}%)", deg(h), pct(s), pct(l)),
        hsv: format!("hsv({}, {}%, {}%)", deg(hv), pct(sv), pct(vv)),
        cmyk: format!("cmyk({}%, {}%, {}%, {}%)", pct(c), pct(m), pct(y), pct(k)),
        alpha: a,
    })
}

fn trim_f(a: f64) -> String {
    let s = format!("{a:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_hex() {
        let c = convert("#ff0000").unwrap();
        assert_eq!(c.rgb, "rgb(255, 0, 0)");
        assert_eq!(c.hsl, "hsl(0, 100%, 50%)");
        assert_eq!(c.hsv, "hsv(0, 100%, 100%)");
        assert_eq!(c.cmyk, "cmyk(0%, 100%, 100%, 0%)");
        assert_eq!(c.hex, "#ff0000");
        assert_eq!(c.alpha, 1.0);
    }

    #[test]
    fn short_hex_and_alpha() {
        let c = convert("#0f0").unwrap();
        assert_eq!(c.hex, "#00ff00");
        assert_eq!(c.rgb, "rgb(0, 255, 0)");
        let d = convert("#ff000080").unwrap();
        assert!((d.alpha - 0.502).abs() < 0.01);
    }

    #[test]
    fn rgb_and_rgba_input() {
        let c = convert("rgb(0, 0, 255)").unwrap();
        assert_eq!(c.hex, "#0000ff");
        assert_eq!(c.hsl, "hsl(240, 100%, 50%)");
        let d = convert("rgba(255,255,255,0.5)").unwrap();
        assert_eq!(d.hex, "#ffffff80");
        assert!((d.alpha - 0.5).abs() < 1e-9);
    }

    #[test]
    fn hsl_input_roundtrips() {
        let c = convert("hsl(120, 100%, 50%)").unwrap();
        assert_eq!(c.hex, "#00ff00");
    }

    #[test]
    fn gray_cmyk() {
        let c = convert("#808080").unwrap();
        // mid gray -> k ~50%, no chroma
        assert_eq!(c.cmyk, "cmyk(0%, 0%, 0%, 50%)");
    }

    #[test]
    fn errors() {
        assert!(convert("").is_err());
        assert!(convert("#12345").is_err()); // bad length
        assert!(convert("notacolor").is_err());
        assert!(convert("rgb(1,2)").is_err());
    }

    fn err(input: &str) -> String {
        convert(input).expect_err(input)
    }

    // Expected values: CSS Color Module Level 4 (https://www.w3.org/TR/css-color-4/).
    // Section 5.2 gives #0000ffcc as the same color as rgb(0 0 100% / 80%). The others
    // are what Chromium computes for the same text; see the note in `chromium_values`.
    #[test]
    fn space_separated_css4_syntax() {
        assert_eq!(convert("rgb(0 0 100% / 80%)").unwrap().hex, "#0000ffcc");
        let c = convert("rgb(52 152 219 / 0.5)").unwrap();
        assert_eq!((c.rgb.as_str(), c.alpha), ("rgb(52, 152, 219)", 0.5));
    }

    /// The `color` that Chromium 161 computes (`getComputedStyle`) for the same text,
    /// with alpha 1 written out for opaque colors.
    #[test]
    fn chromium_values() {
        for (input, rgba) in CHROMIUM {
            assert_eq!(convert(input).expect(input).rgba, *rgba, "{input}");
        }
    }

    const CHROMIUM: &[(&str, &str)] = &[
        ("rgb(52 152 219 / 0.5)", "rgba(52, 152, 219, 0.5)"),
        ("rgb(255 136 0)", "rgba(255, 136, 0, 1)"),
        ("rgb(20% 60% 86% / 25%)", "rgba(51, 153, 219, 0.25)"),
        ("rgb(50% 136 0)", "rgba(128, 136, 0, 1)"),
        ("RGB( 255\t136  0 )", "rgba(255, 136, 0, 1)"),
        ("rgba(52 152 219/.5)", "rgba(52, 152, 219, 0.5)"),
        ("rgb(300 -5 0)", "rgba(255, 0, 0, 1)"),
        ("hsl(180deg 50% 50%)", "rgba(64, 191, 191, 1)"),
        ("hsl(210 50% 40% / 25%)", "rgba(51, 102, 153, 0.25)"),
        ("hsl(210 50 40)", "rgba(51, 102, 153, 1)"),
        ("hsla(-30, 100%, 50%, 0.3)", "rgba(255, 0, 128, 0.3)"),
        ("hsl(210,150%,40%)", "rgba(0, 102, 204, 1)"),
        ("rgb(52, 152, 219, 1.5)", "rgba(52, 152, 219, 1)"),
    ];

    // Hex pairs per opacity: the usual Android/design-tool table (100% = FF, 90% = E6,
    // 70% = B3, 50% = 80, 30% = 4D, 10% = 1A, 0% = 00).
    #[test]
    fn hex_carries_alpha() {
        for (alpha, pair) in [
            ("0.9", "e6"), ("0.7", "b3"), ("0.5", "80"), ("0.3", "4d"), ("0.1", "1a"), ("0", "00"),
            ("90%", "e6"), ("70%", "b3"), ("50%", "80"), ("30%", "4d"), ("10%", "1a"), ("-0", "00"),
        ] {
            let c = convert(&format!("rgba(52,152,219,{alpha})")).unwrap();
            assert_eq!(c.hex, format!("#3498db{pair}"), "{alpha}");
        }
        // Every 8-digit hex comes back unchanged; an opaque color stays at 6 digits.
        for a in 0..255 {
            let hex = format!("#3498db{a:02x}");
            assert_eq!(convert(&hex).unwrap().hex, hex);
        }
        assert_eq!(convert("#38d8").unwrap().hex, "#3388dd88");
        for opaque in ["#3498dbff", "rgb(52,152,219)", "rgba(52,152,219,1)", "rgba(52,152,219,100%)"] {
            assert_eq!(convert(opaque).unwrap().hex, "#3498db", "{opaque}");
        }
        assert_eq!(convert("rgba(0,0,0,-0)").unwrap().rgba, "rgba(0, 0, 0, 0)");
    }

    #[test]
    fn non_ascii_and_signs_in_hex_are_errors() {
        for bad in ["#€", "#aé", "#1é234", "#1é2345", "#😀", "#３３３", "#ggg", "#+f+f+f"] {
            assert!(err(bad).contains("invalid hex digit"), "{bad}");
        }
        assert!(err("#12345").contains("but this has 5"));
    }

    // CSS numbers have no NaN or infinity token (CSS Syntax Level 3, section 4.3.3).
    #[test]
    fn non_finite_numbers_are_errors() {
        for x in ["NaN", "inf", "-inf", "infinity", "1e999", "NaN%", "inf%"] {
            for text in [
                format!("rgb({x},0,0)"),
                format!("rgb(0 0 {x})"),
                format!("rgba(0,0,0,{x})"),
                format!("hsl({x},50%,50%)"),
                format!("hsl(0,{x},50%)"),
                format!("hsl(0 50% {x})"),
                format!("hsl(0 50% 50% / {x})"),
            ] {
                assert!(err(&text).starts_with("bad "), "{text}");
            }
        }
    }

    // None of these match the rgb() or hsl() grammar in CSS Color 4, sections 5.1 and 7.
    #[test]
    fn malformed_functions_are_errors() {
        for (text, part) in [
            ("rgb(1,2,3,4,5)", "found 5"),
            ("rgba(52,152,219,0,5)", "found 5"),
            ("rgb(1,2,3,4/5)", "found 5"),
            ("rgb(1,2)", "found 2"),
            ("rgb(255 136)", "found 2"),
            ("rgb()", "found 0"),
            ("rgb(1/2/3)", "slash only once"),
            ("rgb(1 2 3 0.5)", "put a slash before the alpha"),
            ("hsl(210,50%,40%,)", "missing"),
            ("rgb(1,,2,3)", "missing"),
            ("rgb(1 2 3 /)", "missing"),
            ("rgb(1 2 3, 0.5)", "separated by commas or spaces"),
            ("rgb(50%,136,0)", "not a mix"),
            ("hsl(204,5,70%,53%)", "both saturation and lightness"),
            ("hsl(210,50%%,40%)", "bad saturation"),
        ] {
            let e = err(text);
            assert!(e.contains(part), "{text}: {e}");
        }
    }

    // CSS Color 4, sections 5.1 and 7: three values and an optional alpha, whatever the
    // length of the text. CSS allows any number of digits and any amount of whitespace.
    #[test]
    fn long_input_follows_the_same_grammar() {
        for text in [
            format!("rgb(1{})", ",1".repeat(49_500)),
            format!("rgb(1{})", " 1".repeat(49_500)),
        ] {
            assert!(err(&text).contains("found 49501"));
        }
        assert!(err(&"a".repeat(99_000)).contains("but this has 99000"));

        // rgb(52 152 219 / 0.5) in Chromium, as in `CHROMIUM`.
        let (zeros, spaces) = ("0".repeat(24_000), " ".repeat(24_000));
        for text in [
            format!("rgba(52.{zeros},152.{zeros},219.{zeros},0.5{zeros})"),
            format!("rgb({zeros}52 {zeros}152 {zeros}219 / {zeros}0.5)"),
            format!("{spaces}rgb({spaces}52 152{spaces}219 / 0.5{spaces})"),
        ] {
            assert_eq!(convert(&text).unwrap().rgba, "rgba(52, 152, 219, 0.5)");
        }
    }

    #[test]
    fn fractions_are_not_read_as_tiny_values() {
        for text in ["hsl(210, 0.5, 0.4)", "hsl(210 0.5 0.4)", "hsl(210, 1, 1)", "hsl(210, 0, 0.5)", "hsl(210 0.5 40%)"] {
            assert!(err(text).contains("ambiguous"), "{text}");
        }
        for text in ["rgb(0.2, 0.6, 0.86)", "rgb(1.0, 0.0, 0.0)", "rgb(0.5 0.5 0.5)"] {
            assert!(err(text).contains("fractions"), "{text}");
        }
        // Not ambiguous: the documented hsl() without %, and ordinary small numbers.
        assert_eq!(convert("hsl(210, 50, 40)").unwrap().hex, "#336699");
        assert_eq!(convert("hsl(0, 0, 0)").unwrap().hex, "#000000");
        assert_eq!(convert("rgb(1,1,1)").unwrap().hex, "#010101");
        assert_eq!(convert("rgb(0, 0.5, 200)").unwrap().hex, "#0001c8");
    }

    #[test]
    fn hue_stays_below_360() {
        // Python: colorsys.rgb_to_hls(1, 0, 1/255)[0] * 360 = 359.76, i.e. 0 on the circle.
        let c = convert("rgb(255,0,1)").unwrap();
        assert_eq!(c.hsl, "hsl(0, 100%, 50%)");
        assert_eq!(c.hsv, "hsv(0, 100%, 100%)");
        // 359.29 still rounds to 359.
        assert_eq!(convert("rgb(255,0,3)").unwrap().hsl, "hsl(359, 100%, 50%)");
        for g in 0..=255u8 {
            for b in 0..=255u8 {
                let c = convert(&format!("rgb(255,{g},{b})")).unwrap();
                assert!(!c.hsl.contains("(360") && !c.hsv.contains("(360"), "{g} {b}");
            }
        }
    }

    #[test]
    fn errors_say_what_to_do() {
        for unit in ["0.5turn", "3.14rad", "200grad", "180°", "50%", "180degdeg"] {
            assert!(err(&format!("hsl({unit}, 50%, 50%)")).contains("use degrees"), "{unit}");
        }
        for text in ["#ff8800;", "rgb(255, 136, 0);", "ff8800 ;"] {
            assert!(err(text).contains("remove the \";\""), "{text}");
        }
        for text in ["red", "hsv(204, 76%, 86%)", "cmyk(76%, 31%, 0%, 14%)"] {
            assert!(err(text).contains("not accepted as input"), "{text}");
        }
        assert!(err("rgb(a,2,3)").contains("bad red value \"a\": use a number from 0 to 255"));
        // Long input is not echoed in full.
        assert!(err(&format!("rgb({},2,3)", "é".repeat(50_000))).len() < 200);
    }
}
